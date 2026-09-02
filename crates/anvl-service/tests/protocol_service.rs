use std::io::Cursor;
use std::time::Instant;

use anvl_service::{
    ApprovalGrantV2, HostAuthority, ServiceLimits, approval_grant_id, content_hash,
    current_context, serve, serve_with_authority,
};
use serde_json::{Value, json};

fn frame(value: &Value) -> Vec<u8> {
    let body = serde_json::to_vec(value).unwrap();
    let mut framed = format!("Content-Length: {}\r\n\r\n", body.len()).into_bytes();
    framed.extend(body);
    framed
}

fn frames(values: &[Value]) -> Vec<u8> {
    values.iter().flat_map(frame).collect()
}

fn read_frames(mut bytes: &[u8]) -> Vec<Value> {
    let mut values = Vec::new();
    while !bytes.is_empty() {
        let header_end = bytes
            .windows(4)
            .position(|window| window == b"\r\n\r\n")
            .unwrap();
        let headers = std::str::from_utf8(&bytes[..header_end]).unwrap();
        let length = headers
            .strip_prefix("Content-Length: ")
            .unwrap()
            .parse::<usize>()
            .unwrap();
        let body_start = header_end + 4;
        let body_end = body_start + length;
        values.push(serde_json::from_slice(&bytes[body_start..body_end]).unwrap());
        bytes = &bytes[body_end..];
    }
    values
}

fn initialize(context: &Value) -> Value {
    initialize_with_encodings(context, &["utf-8", "utf-16"])
}

fn initialize_with_encodings(context: &Value, encodings: &[&str]) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "processId": null,
            "capabilities": {
                "general": { "positionEncodings": encodings }
            },
            "initializationOptions": {
                "anvl": {
                    "context": context,
                    "required_schemas": ["anvl-protocol-payloads/1"],
                    "requested_limits": ServiceLimits::default()
                }
            }
        }
    })
}

fn open_notification(document: &str, version: u64, text: &str) -> Value {
    json!({
        "jsonrpc":"2.0",
        "method":"textDocument/didOpen",
        "params":{
            "textDocument":{
                "uri":document,
                "languageId":"anvl",
                "version":version,
                "text":text
            },
            "anvl":{"content_hash":content_hash(text.as_bytes())}
        }
    })
}

fn query_request(
    id: u64,
    method: &str,
    context: &Value,
    document: &str,
    version: u64,
    hash: &str,
) -> Value {
    let mut request = parse_request(id, context, document, version, hash);
    request["method"] = json!(method);
    if method != "anvl/parse" {
        request["params"].as_object_mut().unwrap().remove("view");
    }
    request
}

fn run(values: &[Value]) -> Vec<Value> {
    let mut output = Vec::new();
    serve(
        &mut Cursor::new(frames(values)),
        &mut output,
        ServiceLimits::default(),
    )
    .unwrap();
    read_frames(&output)
}

fn run_authorized(values: &[Value]) -> Vec<Value> {
    let mut output = Vec::new();
    serve_with_authority(
        &mut Cursor::new(frames(values)),
        &mut output,
        ServiceLimits::default(),
        HostAuthority::new("host:test", "owner:test", "anvl-service", 0).unwrap(),
    )
    .unwrap();
    read_frames(&output)
}

fn parse_request(id: u64, context: &Value, document: &str, version: u64, hash: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": "anvl/parse",
        "params": {
            "context": context,
            "snapshot": {
                "schema": "anvl-protocol-snapshot/1",
                "document": document,
                "version": version,
                "content_hash": hash
            },
            "limits": ServiceLimits::default(),
            "completeness_policy": "allow_approximate",
            "scope": "document",
            "view": "full_fidelity"
        }
    })
}

#[test]
fn transcript_initializes_syncs_quarantines_and_recovers_exact_snapshots() {
    let context = serde_json::to_value(current_context()).unwrap();
    let uri = "untitled:anvl/conformance";
    let first = "module test; pub fn answer() -> u8 !{} { 1 }";
    let second = "module test; pub fn answer() -> u8 !{} { 2 }";
    let first_hash = content_hash(first.as_bytes());
    let second_hash = content_hash(second.as_bytes());

    let input = frames(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        json!({
            "jsonrpc":"2.0",
            "method":"textDocument/didOpen",
            "params":{
                "textDocument":{"uri":uri,"languageId":"anvl","version":1,"text":first},
                "anvl":{"content_hash":first_hash}
            }
        }),
        parse_request(2, &context, uri, 1, &first_hash),
        json!({
            "jsonrpc":"2.0",
            "method":"textDocument/didChange",
            "params":{
                "textDocument":{"uri":uri,"version":2},
                "contentChanges":[{"text":second}],
                "anvl":{
                    "base_version":0,
                    "base_content_hash":first_hash,
                    "result_content_hash":second_hash
                }
            }
        }),
        parse_request(3, &context, uri, 1, &first_hash),
        json!({
            "jsonrpc":"2.0",
            "method":"textDocument/didChange",
            "params":{
                "textDocument":{"uri":uri,"version":2},
                "contentChanges":[{"text":second}],
                "anvl":{
                    "base_version":1,
                    "base_content_hash":first_hash,
                    "result_content_hash":second_hash
                }
            }
        }),
        parse_request(4, &context, uri, 2, &second_hash),
        json!({"jsonrpc":"2.0","id":5,"method":"shutdown","params":null}),
        json!({"jsonrpc":"2.0","method":"exit","params":null}),
    ]);

    let mut output = Vec::new();
    serve(
        &mut Cursor::new(input),
        &mut output,
        ServiceLimits::default(),
    )
    .unwrap();
    let responses = read_frames(&output);

    assert_eq!(
        responses.len(),
        5,
        "notifications must not receive responses"
    );
    assert_eq!(responses[0]["id"], 1);
    assert_eq!(
        responses[0]["result"]["capabilities"]["positionEncoding"],
        "utf-8"
    );
    assert_eq!(
        responses[0]["result"]["capabilities"]["experimental"]["anvl"]["context"],
        context
    );
    assert_eq!(responses[1]["id"], 2);
    assert_eq!(
        responses[1]["result"]["snapshot"]["content_hash"],
        first_hash
    );
    assert_eq!(responses[1]["result"]["result"]["build_accepted"], true);
    assert_eq!(responses[2]["id"], 3);
    assert_eq!(responses[2]["error"]["code"], -32801);
    assert_eq!(
        responses[2]["error"]["data"]["code"],
        "quarantined_document"
    );
    assert_eq!(responses[3]["id"], 4);
    assert_eq!(
        responses[3]["result"]["snapshot"]["content_hash"],
        second_hash
    );
    assert_eq!(responses[3]["result"]["result"]["build_accepted"], true);
    assert_eq!(responses[4], json!({"jsonrpc":"2.0","id":5,"result":null}));
}

#[test]
fn framing_is_strict_and_bounded() {
    let duplicate_length = b"Content-Length: 2\r\nContent-Length: 2\r\n\r\n{}";
    let error = serve(
        &mut Cursor::new(duplicate_length),
        &mut Vec::new(),
        ServiceLimits::default(),
    )
    .unwrap_err();
    assert_eq!(error.code(), "invalid_content_length");

    let duplicate_type = b"Content-Length: 2\r\nContent-Type: application/vscode-jsonrpc; charset=utf-8\r\nContent-Type: application/vscode-jsonrpc; charset=utf-8\r\n\r\n{}";
    let error = serve(
        &mut Cursor::new(duplicate_type),
        &mut Vec::new(),
        ServiceLimits::default(),
    )
    .unwrap_err();
    assert_eq!(error.code(), "duplicate_content_type");

    let oversized = b"Content-Length: 1048577\r\n\r\n";
    let error = serve(
        &mut Cursor::new(oversized),
        &mut Vec::new(),
        ServiceLimits::default(),
    )
    .unwrap_err();
    assert_eq!(error.code(), "message_limit");
}

#[test]
fn invalid_jsonrpc_batches_duplicates_and_cancelled_requests_do_not_dispatch() {
    fn framed(body: &[u8]) -> Vec<u8> {
        let mut result = format!("Content-Length: {}\r\n\r\n", body.len()).into_bytes();
        result.extend(body);
        result
    }

    for body in [
        br#"[{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}]"#.as_slice(),
        br#"{"jsonrpc":"2.0","jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#.as_slice(),
    ] {
        let mut output = Vec::new();
        serve(
            &mut Cursor::new(framed(body)),
            &mut output,
            ServiceLimits::default(),
        )
        .unwrap();
        let response = read_frames(&output);
        assert_eq!(response.len(), 1);
        assert!(matches!(
            response[0]["error"]["code"].as_i64(),
            Some(-32600 | -32602)
        ));
    }

    let context = serde_json::to_value(current_context()).unwrap();
    let responses = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        json!({"jsonrpc":"2.0","method":"$/cancelRequest","params":{"id":9}}),
        parse_request(9, &context, "untitled:cancelled", 1, &content_hash(b"")),
    ]);
    assert_eq!(responses[1]["error"]["code"], -32800);
    assert_eq!(responses[1]["error"]["data"]["code"], "request_cancelled");
}

#[test]
fn lifecycle_and_authority_negotiation_fail_closed() {
    let context = serde_json::to_value(current_context()).unwrap();
    let before_initialize = run(&[parse_request(
        1,
        &context,
        "untitled:missing",
        1,
        &content_hash(b""),
    )]);
    assert_eq!(before_initialize[0]["error"]["code"], -32002);

    let mut stale_context = context.clone();
    stale_context["rule_set_hash"] = json!(content_hash(b"stale"));
    let response = run(&[initialize(&stale_context)]);
    assert_eq!(
        response[0]["error"]["data"]["code"],
        "unsupported_authority_context"
    );

    let mut unknown = initialize(&context);
    unknown["params"]["initializationOptions"]["anvl"]["surprise"] = json!(true);
    let response = run(&[unknown]);
    assert_eq!(response[0]["error"]["data"]["code"], "invalid_params");
}

#[test]
fn utf16_incremental_changes_use_scalar_boundaries() {
    let context = serde_json::to_value(current_context()).unwrap();
    let uri = "untitled:anvl/utf16";
    let first = "module test; // 😀x\npub fn answer() -> u8 !{} { 1 }";
    let second = "module test; // 😀y\npub fn answer() -> u8 !{} { 1 }";
    let first_hash = content_hash(first.as_bytes());
    let second_hash = content_hash(second.as_bytes());
    let responses = run(&[
        initialize_with_encodings(&context, &["utf-16"]),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, first),
        json!({
            "jsonrpc":"2.0",
            "method":"textDocument/didChange",
            "params":{
                "textDocument":{"uri":uri,"version":2},
                "contentChanges":[{
                    "range":{"start":{"line":0,"character":18},"end":{"line":0,"character":19}},
                    "rangeLength":1,
                    "text":"y"
                }],
                "anvl":{
                    "base_version":1,
                    "base_content_hash":first_hash,
                    "result_content_hash":second_hash
                }
            }
        }),
        parse_request(2, &context, uri, 2, &second_hash),
    ]);
    assert_eq!(
        responses[0]["result"]["capabilities"]["positionEncoding"],
        "utf-16"
    );
    assert_eq!(
        responses[1]["result"]["snapshot"]["content_hash"],
        second_hash
    );
}

#[test]
fn analysis_exposes_holes_without_accepting_a_build_and_cost_is_attributed() {
    let context = serde_json::to_value(current_context()).unwrap();
    let uri = "untitled:anvl/hole";
    let source = "module test; fn incomplete() -> u8 !{} { ?answer }";
    let hash = content_hash(source.as_bytes());
    let responses = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        query_request(2, "anvl/analyze", &context, uri, 1, &hash),
        query_request(3, "anvl/cost", &context, uri, 1, &hash),
    ]);
    assert_eq!(
        responses[1]["result"]["completeness"]["status"], "approximate",
        "unexpected analysis response: {}",
        responses[1]
    );
    assert_eq!(responses[1]["result"]["result"]["build_accepted"], false);
    assert_eq!(
        responses[1]["result"]["result"]["holes"][0]["name"],
        "answer"
    );
    assert_eq!(
        responses[2]["result"]["result"]["source_bytes"],
        source.len()
    );
    assert!(
        responses[2]["result"]["work_used"]["operations"]
            .as_u64()
            .unwrap()
            > 0
    );
}

#[test]
fn m1e_003_queries_are_bounded_deterministic_and_read_only() {
    let context = serde_json::to_value(current_context()).unwrap();
    assert_eq!(context["protocol_version"], "0.4.1");
    let uri = "untitled:anvl/m1e-003-queries";
    let source = "module test; pub fn answer() -> u8 !{} { 1 }";
    let hash = content_hash(source.as_bytes());
    let analyzed = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        query_request(1, "anvl/analyze", &context, uri, 1, &hash),
    ]);
    let root = analyzed[1]["result"]["result"]["semantic_facts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|fact| fact["kind"] == "declaration")
        .unwrap()["symbol"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(root.starts_with("s:sha256:"));
    let mut slice = query_request(2, "anvl/slice", &context, uri, 1, &hash);
    slice["params"]["roots"] = json!([root]);
    slice["params"]["completeness_policy"] = json!("complete_only");
    let mut explain = query_request(3, "anvl/explain", &context, uri, 1, &hash);
    explain["params"]["subject"] = json!("rule:PRO-001");
    let responses = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        slice,
        explain,
        parse_request(4, &context, uri, 1, &hash),
    ]);

    let methods = responses[0]["result"]["capabilities"]["experimental"]["anvl"]["methods"]
        .as_array()
        .unwrap();
    assert_eq!(methods.len(), 14);
    for name in ["anvl/slice", "anvl/explain", "anvl/hole/complete"] {
        assert_eq!(
            methods
                .iter()
                .find(|method| method["method"] == name)
                .unwrap()["status"],
            "enabled"
        );
    }
    let hole_method = methods
        .iter()
        .find(|method| method["method"] == "anvl/hole/complete")
        .unwrap();
    assert_eq!(hole_method["version"], "2");
    assert_eq!(hole_method["result_schema"], "anvl-hole-complete-result/2");
    assert_eq!(
        responses[1]["result"]["result"]["schema"],
        "anvl-slice-result/1"
    );
    assert_eq!(responses[1]["result"]["completeness"]["status"], "complete");
    assert_eq!(
        responses[1]["result"]["completeness"]["minimality"],
        "not_claimed"
    );
    assert_eq!(responses[1]["result"]["result"]["symbols"], json!([root]));
    assert_eq!(
        responses[2]["result"]["result"]["schema"],
        "anvl-explain-result/1"
    );
    assert_eq!(responses[2]["result"]["result"]["subject"], "rule:PRO-001");
    assert_eq!(responses[2]["result"]["result"]["rule"]["id"], "PRO-001");
    assert_eq!(responses[3]["result"]["snapshot"]["version"], 1);
    assert_eq!(responses[3]["result"]["snapshot"]["content_hash"], hash);
}

#[test]
fn typed_hole_candidates_are_individually_checked_and_remain_ambiguous() {
    let context = serde_json::to_value(current_context()).unwrap();
    assert_eq!(context["protocol_version"], "0.4.1");
    let uri = "untitled:anvl/m1e-003-hole";
    let source = "module test; fn incomplete() -> u8 !{} { ?answer }";
    let hash = content_hash(source.as_bytes());
    let cursor = source.find("?answer").unwrap() as u64;
    let mut request = query_request(2, "anvl/hole/complete", &context, uri, 1, &hash);
    request["params"]["cursor"] = json!(cursor);
    request["params"]["completeness_policy"] = json!("allow_approximate");
    let responses = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        request,
        parse_request(3, &context, uri, 1, &hash),
    ]);

    let result = &responses[1]["result"]["result"];
    assert_eq!(responses[1]["result"]["method_version"], "2");
    assert_eq!(result["schema"], "anvl-hole-complete-result/2");
    assert_eq!(
        result["valid_next_syntactic_categories"],
        json!(["expression"])
    );
    assert_eq!(result["hole"]["name"], "answer");
    assert_eq!(result["ambiguity"], "explicit_unranked_frontier");
    let candidates = result["candidates"].as_array().unwrap();
    assert!(!candidates.is_empty());
    assert!(
        candidates
            .iter()
            .all(|candidate| candidate["build_accepted"] == true)
    );
    assert!(
        candidates
            .iter()
            .any(|candidate| candidate["replacement_utf8"] == "0_u8")
    );
    assert_eq!(responses[2]["result"]["snapshot"]["version"], 1);
    assert_eq!(responses[2]["result"]["snapshot"]["content_hash"], hash);
}

#[test]
fn semantic_queries_reject_unknown_or_ambiguous_subjects_without_guessing() {
    let context = serde_json::to_value(current_context()).unwrap();
    let uri = "untitled:anvl/m1e-003-query-rejection";
    let source = "module test; pub fn answer() -> u8 !{} { 1 }";
    let hash = content_hash(source.as_bytes());
    let mut slice = query_request(2, "anvl/slice", &context, uri, 1, &hash);
    slice["params"]["roots"] =
        json!(["s:sha256:0000000000000000000000000000000000000000000000000000000000000000"]);
    let mut explain = query_request(3, "anvl/explain", &context, uri, 1, &hash);
    explain["params"]["subject"] = json!("rule:DOES-NOT-EXIST");
    let responses = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        slice,
        explain,
        parse_request(4, &context, uri, 1, &hash),
    ]);
    assert_eq!(responses[1]["error"]["data"]["code"], "unknown_slice_root");
    assert_eq!(
        responses[2]["error"]["data"]["code"],
        "unknown_explanation_subject"
    );
    assert_eq!(responses[3]["result"]["snapshot"]["version"], 1);

    let hole_uri = "untitled:anvl/m1e-003-ambiguous-hole-query";
    let hole_source = "module test; fn incomplete() -> u8 !{} { ?answer }";
    let hole_hash = content_hash(hole_source.as_bytes());
    let cursor = hole_source.find("?answer").unwrap() as u64;
    let mut hole = query_request(2, "anvl/hole/complete", &context, hole_uri, 1, &hole_hash);
    hole["params"]["cursor"] = json!(cursor);
    hole["params"]["subject"] = json!("hole:answer");
    let responses = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(hole_uri, 1, hole_source),
        hole,
        parse_request(3, &context, hole_uri, 1, &hole_hash),
    ]);
    assert_eq!(responses[1]["error"]["data"]["code"], "invalid_hole_query");
    assert_eq!(responses[2]["result"]["snapshot"]["version"], 1);
}

#[allow(clippy::too_many_arguments)]
fn propose_request(
    id: u64,
    context: &Value,
    document: &str,
    version: u64,
    hash: &str,
    byte_start: usize,
    byte_end: usize,
    replacement: &str,
) -> Value {
    json!({
        "jsonrpc":"2.0",
        "id":id,
        "method":"anvl/patch/propose",
        "params":{
            "context":context,
            "snapshot":{
                "schema":"anvl-protocol-snapshot/1",
                "document":document,
                "version":version,
                "content_hash":hash
            },
            "limits":ServiceLimits::default(),
            "proposer":"agent:test",
            "intent":"replace_checked_node",
            "edits":[{
                "operation":"replace_node",
                "anchor_kind":"semantic",
                "byte_start":byte_start,
                "byte_end":byte_end,
                "replacement_utf8":replacement
            }],
            "claimed_impact":[],
            "rollback":"validated_inverse_transaction"
        }
    })
}

fn proposed_literal_change() -> (Value, Value, &'static str, &'static str, usize) {
    let context = serde_json::to_value(current_context()).unwrap();
    let uri = "untitled:anvl/m1e-003-transaction";
    let source = "module test; pub fn answer() -> u8 !{} { 1 }";
    let hash = content_hash(source.as_bytes());
    let start = source.rfind(" 1").unwrap();
    let responses = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        propose_request(2, &context, uri, 1, &hash, start, start + 2, " 2"),
    ]);
    assert_eq!(
        responses[1]["result"]["schema"], "anvl-patch-propose-result/1",
        "unexpected propose response: {}",
        responses[1]
    );
    (
        context,
        responses[1]["result"]["proposal"].clone(),
        uri,
        source,
        start,
    )
}

#[test]
fn proposal_and_validation_bind_an_exact_semantic_anchor_without_mutation() {
    let (context, proposal, uri, source, _) = proposed_literal_change();
    let hash = content_hash(source.as_bytes());
    assert_eq!(proposal["schema"], "anvl-transaction-proposal/2");
    assert_eq!(proposal["bases"][0]["generation"], 1);
    assert_eq!(proposal["payload"]["edits"][0]["operation"], "replace_node");
    assert_eq!(
        proposal["payload"]["edits"][0]["anchor"]["kind"],
        "semantic"
    );
    assert_eq!(
        proposal["rollback"]["strategy"],
        "validated_inverse_transaction"
    );
    assert_eq!(proposal["rollback"]["preimage_hash"], hash);

    let responses = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        json!({
            "jsonrpc":"2.0",
            "id":2,
            "method":"anvl/patch/validate",
            "params":{
                "context":context,
                "snapshot":proposal["bases"][0],
                "limits":ServiceLimits::default(),
                "proposal":proposal
            }
        }),
        parse_request(3, &context, uri, 1, &hash),
    ]);
    let validation = &responses[1]["result"]["validation"];
    assert_eq!(
        responses[1]["result"]["schema"], "anvl-patch-validate-result/1",
        "unexpected validation response: {}",
        responses[1]
    );
    assert_eq!(
        validation["schema"],
        "anvl-transaction-validation-receipt/2"
    );
    assert_eq!(validation["status"], "accepted");
    assert_eq!(validation["complete"], true);
    assert_eq!(validation["validator"], "anvl-service:complete-compiler");
    assert_ne!(validation["validator"], proposal["proposer"]);
    assert_eq!(validation["base"]["content_hash"], hash);
    assert_eq!(
        validation["candidate"]["content_hash"],
        content_hash(source.replace('1', "2").as_bytes())
    );
    assert!(
        validation["capability_delta"]["requirements"]
            .as_array()
            .unwrap()
            .iter()
            .any(|requirement| requirement["actions"] == json!(["document:write"]))
    );
    assert_eq!(responses[2]["result"]["snapshot"]["version"], 1);
    assert_eq!(responses[2]["result"]["snapshot"]["content_hash"], hash);
}

#[test]
fn missing_authenticated_host_and_tampered_proposals_fail_closed() {
    let (context, mut proposal, uri, source, _) = proposed_literal_change();
    let hash = content_hash(source.as_bytes());
    proposal["payload"]["edits"][0]["anchor"]["original_hash"] = json!(content_hash(b"tampered"));
    let responses = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        json!({
            "jsonrpc":"2.0",
            "id":2,
            "method":"anvl/patch/validate",
            "params":{
                "context":context,
                "snapshot":proposal["bases"][0],
                "limits":ServiceLimits::default(),
                "proposal":proposal
            }
        }),
        parse_request(3, &context, uri, 1, &hash),
    ]);
    assert_eq!(
        responses[1]["error"]["data"]["code"],
        "invalid_transaction_identity"
    );
    assert_eq!(responses[2]["result"]["snapshot"]["version"], 1);
    assert_eq!(responses[2]["result"]["snapshot"]["content_hash"], hash);

    let (context, proposal, validation, uri, source) = validated_literal_change();
    let approval = approved_grant(&proposal, &validation);
    let responses = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        json!({
            "jsonrpc":"2.0",
            "id":2,
            "method":"anvl/patch/approval/check",
            "params":{
                "context":context,
                "snapshot":proposal["bases"][0],
                "limits":ServiceLimits::default(),
                "proposal":proposal,
                "validation":validation,
                "approval":approval,
                "revocations":[],
                "current_revocation_epoch":0
            }
        }),
    ]);
    assert_eq!(
        responses[1]["error"]["data"]["code"],
        "authenticated_host_required"
    );
}

fn validated_literal_change() -> (Value, Value, Value, &'static str, &'static str) {
    let (context, proposal, uri, source, _) = proposed_literal_change();
    let responses = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        json!({
            "jsonrpc":"2.0",
            "id":2,
            "method":"anvl/patch/validate",
            "params":{
                "context":context,
                "snapshot":proposal["bases"][0],
                "limits":ServiceLimits::default(),
                "proposal":proposal
            }
        }),
    ]);
    assert_eq!(responses[1]["result"]["validation"]["status"], "accepted");
    (
        context,
        proposal,
        responses[1]["result"]["validation"].clone(),
        uri,
        source,
    )
}

fn approved_grant(proposal: &Value, validation: &Value) -> Value {
    let mut actions = validation["capability_delta"]["requirements"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|requirement| requirement["actions"].as_array().unwrap())
        .map(|action| action.as_str().unwrap().to_owned())
        .collect::<Vec<_>>();
    actions.sort();
    actions.dedup();
    let mut grant = json!({
        "schema":"anvl-transaction-approval-grant/2",
        "id":content_hash(b"pending-external-grant"),
        "proposal":proposal["id"],
        "validation":validation["id"],
        "capability_delta":validation["capability_delta"]["id"],
        "issuer":"host:test",
        "approver":"owner:test",
        "subject":proposal["proposer"],
        "audience":"anvl-service",
        "resource":proposal["bases"][0]["document"],
        "actions":actions,
        "scope":proposal["id"],
        "policy":"owner-approved",
        "valid_from_generation":1,
        "valid_through_generation":1,
        "parent":null,
        "attenuation_depth":0,
        "revocation_epoch":0
    });
    let typed: ApprovalGrantV2 = serde_json::from_value(grant.clone()).unwrap();
    grant["id"] = json!(approval_grant_id(&typed));
    grant
}

fn reidentify_grant(grant: &mut Value) {
    let typed: ApprovalGrantV2 = serde_json::from_value(grant.clone()).unwrap();
    grant["id"] = json!(approval_grant_id(&typed));
}

fn approval_check_request(
    id: u64,
    context: &Value,
    proposal: &Value,
    validation: &Value,
    approval: &Value,
    revocations: &[Value],
    current_revocation_epoch: u64,
) -> Value {
    json!({
        "jsonrpc":"2.0",
        "id":id,
        "method":"anvl/patch/approval/check",
        "params":{
            "context":context,
            "snapshot":proposal["bases"][0],
            "limits":ServiceLimits::default(),
            "proposal":proposal,
            "validation":validation,
            "approval":approval,
            "revocations":revocations,
            "current_revocation_epoch":current_revocation_epoch
        }
    })
}

#[test]
fn approval_scope_lineage_time_and_revocation_mutations_fail_closed() {
    let (context, proposal, validation, uri, source) = validated_literal_change();
    let approved = approved_grant(&proposal, &validation);
    let hash = content_hash(source.as_bytes());
    let mut cases = Vec::new();
    for (name, pointer, replacement) in [
        (
            "proposal",
            "/proposal",
            json!(content_hash(b"other-proposal")),
        ),
        (
            "validation",
            "/validation",
            json!(content_hash(b"other-validation")),
        ),
        (
            "delta",
            "/capability_delta",
            json!(content_hash(b"other-delta")),
        ),
        ("issuer", "/issuer", json!("host:other")),
        ("self_approval", "/approver", proposal["proposer"].clone()),
        ("subject", "/subject", json!("agent:other")),
        ("audience", "/audience", json!("other-service")),
        ("resource", "/resource", json!("untitled:anvl/other")),
        (
            "actions",
            "/actions",
            json!(["document:write", "program:effect:io"]),
        ),
        ("scope", "/scope", json!("workspace:*")),
        ("policy", "/policy", json!("unreviewed")),
        ("not_before", "/valid_from_generation", json!(2)),
        ("expiry", "/valid_through_generation", json!(0)),
        ("lineage", "/parent", json!(content_hash(b"parent"))),
        ("attenuation", "/attenuation_depth", json!(1)),
        ("epoch", "/revocation_epoch", json!(1)),
    ] {
        let mut grant = approved.clone();
        *grant.pointer_mut(pointer).unwrap() = replacement;
        reidentify_grant(&mut grant);
        cases.push((name, grant, Vec::new(), 0));
    }
    let revocation = json!({
        "schema":"anvl-capability-revocation/1",
        "id":content_hash(b"revocation"),
        "grant":approved["id"],
        "lineage":content_hash(b"root-lineage"),
        "issuer":"host:test",
        "generation":1,
        "reason":"owner_revoked"
    });
    cases.push(("revocation", approved.clone(), vec![revocation], 0));
    cases.push(("host_epoch", approved, Vec::new(), 1));

    for (name, grant, revocations, epoch) in cases {
        let responses = run_authorized(&[
            initialize(&context),
            json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
            open_notification(uri, 1, source),
            approval_check_request(
                2,
                &context,
                &proposal,
                &validation,
                &grant,
                &revocations,
                epoch,
            ),
            parse_request(3, &context, uri, 1, &hash),
        ]);
        assert!(
            responses[1].get("error").is_some(),
            "{name}: {}",
            responses[1]
        );
        assert_eq!(responses[2]["result"]["snapshot"]["version"], 1, "{name}");
        assert_eq!(
            responses[2]["result"]["snapshot"]["generation"], 1,
            "{name}"
        );
        assert_eq!(
            responses[2]["result"]["snapshot"]["content_hash"], hash,
            "{name}"
        );
    }
}

#[test]
fn malformed_claimed_or_incomplete_changes_never_mutate_the_base() {
    let context = serde_json::to_value(current_context()).unwrap();
    let uri = "untitled:anvl/m1e-003-invalid-candidates";
    let source = "module test; pub fn answer() -> u8 !{} { 1 }";
    let hash = content_hash(source.as_bytes());
    let start = source.rfind(" 1").unwrap();

    let mut overlap = propose_request(2, &context, uri, 1, &hash, start, start + 2, " 2");
    overlap["params"]["edits"] = json!([
        overlap["params"]["edits"][0].clone(),
        overlap["params"]["edits"][0].clone()
    ]);
    let mut unknown = propose_request(3, &context, uri, 1, &hash, start, start + 2, " 2");
    unknown["params"]["edits"][0]["operation"] = json!("search_and_replace");
    let mut oversized = propose_request(4, &context, uri, 1, &hash, start, start + 2, source);
    oversized["params"]["limits"]["max_source_bytes"] = json!(source.len());
    let rejected = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        overlap,
        unknown,
        oversized,
        parse_request(5, &context, uri, 1, &hash),
    ]);
    for response in &rejected[1..4] {
        assert!(
            response.get("error").is_some(),
            "unexpected proposal: {response}"
        );
    }
    assert_eq!(rejected[4]["result"]["snapshot"]["generation"], 1);

    let mut invalid = propose_request(2, &context, uri, 1, &hash, start, start + 2, " +");
    invalid["params"]["claimed_impact"] = json!(["claim:complete"]);
    let proposed = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        invalid,
    ]);
    let proposal = proposed[1]["result"]["proposal"].clone();
    let validated = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        json!({
            "jsonrpc":"2.0","id":2,"method":"anvl/patch/validate",
            "params":{"context":context,"snapshot":proposal["bases"][0],"limits":ServiceLimits::default(),"proposal":proposal}
        }),
        parse_request(3, &context, uri, 1, &hash),
    ]);
    assert_eq!(validated[1]["result"]["validation"]["status"], "rejected");
    assert_eq!(validated[1]["result"]["validation"]["complete"], true);
    assert!(
        validated[1]["result"]["validation"]["obligations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item == "candidate:complete_syntax_required")
    );
    assert_eq!(validated[2]["result"]["snapshot"]["content_hash"], hash);
    let rejected_validation = validated[1]["result"]["validation"].clone();
    let rejected_approval = approved_grant(&proposal, &rejected_validation);
    let not_applied = run_authorized(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        json!({
            "jsonrpc":"2.0","id":2,"method":"anvl/patch/apply",
            "params":{
                "context":context,"snapshot":proposal["bases"][0],"limits":ServiceLimits::default(),
                "proposal":proposal,"validation":rejected_validation,"approval":rejected_approval,
                "revocations":[],"current_revocation_epoch":0
            }
        }),
        parse_request(3, &context, uri, 1, &hash),
    ]);
    assert_eq!(
        not_applied[1]["error"]["data"]["code"],
        "invalid_transaction_validation"
    );
    assert_eq!(not_applied[2]["result"]["snapshot"]["generation"], 1);

    let mut excess_claim = propose_request(2, &context, uri, 1, &hash, start, start + 2, " 2");
    excess_claim["params"]["declared_actions"] = json!(["program:effect:io"]);
    let proposed = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        excess_claim,
    ]);
    let proposal = proposed[1]["result"]["proposal"].clone();
    let validated = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        json!({
            "jsonrpc":"2.0","id":2,"method":"anvl/patch/validate",
            "params":{"context":context,"snapshot":proposal["bases"][0],"limits":ServiceLimits::default(),"proposal":proposal}
        }),
    ]);
    assert_eq!(validated[1]["result"]["validation"]["status"], "rejected");
    assert!(
        validated[1]["result"]["validation"]["obligations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item == "capability:declaration_mismatch")
    );

    let mut untrusted_impact = propose_request(2, &context, uri, 1, &hash, start, start + 2, " 2");
    untrusted_impact["params"]["claimed_impact"] = json!(["claim:no_interface_change"]);
    let proposed = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        untrusted_impact,
    ]);
    let proposal = proposed[1]["result"]["proposal"].clone();
    let validated = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        json!({
            "jsonrpc":"2.0","id":2,"method":"anvl/patch/validate",
            "params":{"context":context,"snapshot":proposal["bases"][0],"limits":ServiceLimits::default(),"proposal":proposal}
        }),
    ]);
    assert_eq!(validated[1]["result"]["validation"]["status"], "accepted");
    assert!(
        !validated[1]["result"]["validation"]["interface_after"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(
        !validated[1]["result"]
            .to_string()
            .contains("claim:no_interface_change")
    );
}

#[test]
fn capability_delta_is_derived_from_checked_effects_not_annotations() {
    let context = serde_json::to_value(current_context()).unwrap();
    let uri = "untitled:anvl/m1e-003-effect-delta";
    let source = "module test; fn pure() -> unit !{} { () } fn impure() -> unit !{io} { () } pub fn host() -> unit !{io} { pure() }";
    let replacement = " impure()";
    let hash = content_hash(source.as_bytes());
    let start = source.rfind(" pure()").unwrap();
    let end = start + " pure()".len();

    let proposed = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        propose_request(2, &context, uri, 1, &hash, start, end, replacement),
    ]);
    assert!(proposed[1].get("result").is_some(), "{}", proposed[1]);
    let proposal = proposed[1]["result"]["proposal"].clone();
    let validated = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        json!({
            "jsonrpc":"2.0","id":2,"method":"anvl/patch/validate",
            "params":{"context":context,"snapshot":proposal["bases"][0],"limits":ServiceLimits::default(),"proposal":proposal}
        }),
    ]);
    let validation = &validated[1]["result"]["validation"];
    assert_eq!(validation["status"], "rejected", "{}", validated[1]);
    assert_eq!(
        validation["capability_delta"]["added"],
        json!(["program:effect:io"])
    );
    assert!(
        validation["obligations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item == "capability:declaration_mismatch")
    );

    let mut declared = propose_request(2, &context, uri, 1, &hash, start, end, replacement);
    declared["params"]["declared_actions"] = json!(["program:effect:io"]);
    let proposed = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        declared,
    ]);
    let proposal = proposed[1]["result"]["proposal"].clone();
    let validated = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        json!({
            "jsonrpc":"2.0","id":2,"method":"anvl/patch/validate",
            "params":{"context":context,"snapshot":proposal["bases"][0],"limits":ServiceLimits::default(),"proposal":proposal}
        }),
    ]);
    assert_eq!(validated[1]["result"]["validation"]["status"], "accepted");
    assert_eq!(
        validated[1]["result"]["validation"]["capability_delta"]["added"],
        json!(["program:effect:io"])
    );
}

#[test]
fn authorized_apply_is_atomic_single_use_and_replay_is_read_only() {
    let (context, proposal, validation, uri, source) = validated_literal_change();
    let approval = approved_grant(&proposal, &validation);
    let base_hash = content_hash(source.as_bytes());
    let candidate = source.replace('1', "2");
    let candidate_hash = content_hash(candidate.as_bytes());
    let apply = json!({
        "jsonrpc":"2.0",
        "id":3,
        "method":"anvl/patch/apply",
        "params":{
            "context":context,
            "snapshot":proposal["bases"][0],
            "limits":ServiceLimits::default(),
            "proposal":proposal,
            "validation":validation,
            "approval":approval,
            "revocations":[],
            "current_revocation_epoch":0
        }
    });
    let responses = run_authorized(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        json!({
            "jsonrpc":"2.0",
            "id":2,
            "method":"anvl/patch/approval/check",
            "params":apply["params"]
        }),
        apply.clone(),
        parse_request(4, &context, uri, 2, &candidate_hash),
        apply,
        parse_request(5, &context, uri, 2, &candidate_hash),
    ]);
    assert_eq!(
        responses[1]["result"]["applicable"], true,
        "unexpected approval response: {}",
        responses[1]
    );
    let application = responses[2]["result"]["application"].clone();
    assert_eq!(
        application["schema"],
        "anvl-transaction-application-receipt/2"
    );
    assert_eq!(application["outcome"], "committed");
    assert_eq!(application["pre"]["content_hash"], base_hash);
    assert_eq!(application["post"]["content_hash"], candidate_hash);
    assert_eq!(application["post"]["generation"], 2);
    assert_eq!(responses[3]["result"]["result"]["build_accepted"], true);
    assert!(
        responses[4]["error"]["data"]["code"] == "stale_transaction_snapshot"
            || responses[4]["error"]["data"]["code"] == "transaction_already_applied"
            || responses[4]["error"]["data"]["code"] == "stale_snapshot",
        "unexpected repeated apply response: {}",
        responses[4]
    );
    assert_eq!(responses[5]["result"]["snapshot"]["generation"], 2);

    let mut substituted_application = application.clone();
    substituted_application["post"]["content_hash"] = json!(content_hash(b"substituted"));
    let replay = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        json!({
            "jsonrpc":"2.0",
            "id":2,
            "method":"anvl/patch/replay",
            "params":{
                "context":context,
                "limits":ServiceLimits::default(),
                "base_source":source,
                "proposal":proposal,
                "validation":validation,
                "approval":approval,
                "application":application
            }
        }),
        json!({
            "jsonrpc":"2.0",
            "id":3,
            "method":"anvl/patch/replay",
            "params":{
                "context":context,
                "limits":ServiceLimits::default(),
                "base_source":source,
                "proposal":proposal,
                "validation":validation,
                "approval":approval,
                "application":substituted_application
            }
        }),
        json!({
            "jsonrpc":"2.0",
            "id":4,
            "method":"anvl/patch/replay",
            "params":{
                "context":context,
                "limits":ServiceLimits::default(),
                "base_source":source.replace('1', "9"),
                "proposal":proposal,
                "validation":validation,
                "approval":approval,
                "application":application
            }
        }),
    ]);
    assert_eq!(replay[1]["result"]["verified"], true);
    assert_eq!(replay[1]["result"]["mutation_performed"], false);
    assert_eq!(replay[1]["result"]["application"], application["id"]);
    assert_eq!(
        replay[2]["error"]["data"]["code"],
        "replay_application_mismatch"
    );
    assert_eq!(replay[3]["error"]["data"]["code"], "replay_base_mismatch");
}

#[test]
fn exact_sealed_hole_may_transition_only_to_a_complete_candidate() {
    let context = serde_json::to_value(current_context()).unwrap();
    let uri = "untitled:anvl/m1e-003-sealed-hole";
    let source = "module test; fn incomplete() -> u8 !{} { ?answer }";
    let hash = content_hash(source.as_bytes());
    let cursor = source.find("?answer").unwrap() as u64;
    let mut completion = query_request(2, "anvl/hole/complete", &context, uri, 1, &hash);
    completion["params"]["cursor"] = json!(cursor);
    let completed = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        completion,
    ]);
    let anchor = &completed[1]["result"]["result"]["hole"]["anchor"];
    let mut propose = propose_request(
        2,
        &context,
        uri,
        1,
        &hash,
        anchor["byte_start"].as_u64().unwrap() as usize,
        anchor["byte_end"].as_u64().unwrap() as usize,
        "0_u8",
    );
    propose["params"]["edits"][0]["anchor_kind"] = json!("syntax");
    let proposed = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        propose,
    ]);
    let proposal = proposed[1]["result"]["proposal"].clone();
    assert_eq!(proposal["payload"]["edits"][0]["anchor"]["kind"], "syntax");
    let validated = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        json!({
            "jsonrpc":"2.0",
            "id":2,
            "method":"anvl/patch/validate",
            "params":{
                "context":context,
                "snapshot":proposal["bases"][0],
                "limits":ServiceLimits::default(),
                "proposal":proposal
            }
        }),
    ]);
    let validation = validated[1]["result"]["validation"].clone();
    assert_eq!(validation["status"], "accepted", "{validation}");
    assert_eq!(validation["complete"], true);
    assert!(validation["obligations"].as_array().unwrap().is_empty());
    let approval = approved_grant(&proposal, &validation);
    let applied = run_authorized(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        json!({
            "jsonrpc":"2.0",
            "id":2,
            "method":"anvl/patch/apply",
            "params":{
                "context":context,
                "snapshot":proposal["bases"][0],
                "limits":ServiceLimits::default(),
                "proposal":proposal,
                "validation":validation,
                "approval":approval,
                "revocations":[],
                "current_revocation_epoch":0
            }
        }),
        parse_request(
            3,
            &context,
            uri,
            2,
            validation["candidate"]["content_hash"].as_str().unwrap(),
        ),
    ]);
    assert_eq!(applied[1]["result"]["application"]["outcome"], "committed");
    assert_eq!(applied[2]["result"]["result"]["build_accepted"], true);
}

#[test]
fn hostile_json_is_bounded_without_panicking() {
    let limits = ServiceLimits {
        max_json_depth: 4,
        ..ServiceLimits::default()
    };
    let body = br#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"a":{"b":{"c":{}}}}}"#;
    let mut input = format!("Content-Length: {}\r\n\r\n", body.len()).into_bytes();
    input.extend(body);
    let observed = std::panic::catch_unwind(|| {
        let mut output = Vec::new();
        serve(&mut Cursor::new(input), &mut output, limits).map(|()| read_frames(&output))
    });
    let responses = observed.expect("public input must not panic").unwrap();
    assert_eq!(responses[0]["error"]["code"], -32700);
    assert_eq!(responses[0]["error"]["data"]["code"], "json_depth_limit");
}

#[test]
fn canonical_transcripts_and_context_are_deterministic() {
    let context = serde_json::to_value(current_context()).unwrap();
    let uri = "untitled:anvl/determinism";
    let source = "module test; pub fn answer() -> u8 !{} { 1 }";
    let hash = content_hash(source.as_bytes());
    let transcript = [
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        parse_request(2, &context, uri, 1, &hash),
    ];
    let mut first = Vec::new();
    let mut second = Vec::new();
    serve(
        &mut Cursor::new(frames(&transcript)),
        &mut first,
        ServiceLimits::default(),
    )
    .unwrap();
    serve(
        &mut Cursor::new(frames(&transcript)),
        &mut second,
        ServiceLimits::default(),
    )
    .unwrap();
    assert_eq!(first, second);
    assert_eq!(current_context(), current_context());
    println!(
        "canonical_transcript_sha256={} canonical_transcript_bytes={}",
        content_hash(&first),
        first.len()
    );
}

#[test]
fn transaction_and_capability_types_reject_unknown_fields() {
    let invalid_requirement = json!({
        "schema":"anvl-capability-requirement/1",
        "id":content_hash(b"requirement"),
        "source":"proposal",
        "resource":"workspace",
        "actions":["write"],
        "scope":"document",
        "policy":"owner",
        "transitive":[],
        "untrusted_authority":true
    });
    assert!(
        serde_json::from_value::<anvl_service::CapabilityRequirement>(invalid_requirement).is_err()
    );

    let invalid_proposal = json!({
        "schema":"anvl-transaction-proposal/1",
        "id":content_hash(b"proposal"),
        "proposer":"agent",
        "intent":"edit",
        "context":current_context(),
        "bases":[],
        "payload":{
            "schema":"anvl-source-edit-payload/1",
            "id":content_hash(b"payload"),
            "document":"untitled:anvl/transaction",
            "base_version":1,
            "base_content_hash":content_hash(b"source"),
            "edits":[]
        },
        "declared_requirements":[],
        "claimed_impact":[],
        "rollback_preimage_hash":content_hash(b"source"),
        "approval":true
    });
    assert!(serde_json::from_value::<anvl_service::TransactionProposal>(invalid_proposal).is_err());
}

#[test]
#[ignore = "explicit release-profile measurement"]
fn measure_representative_transcript() {
    let context = serde_json::to_value(current_context()).unwrap();
    let uri = "untitled:anvl/measurement";
    let source = "module measure; pub fn answer() -> u8 !{} { 1 }";
    let hash = content_hash(source.as_bytes());
    let input = frames(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        parse_request(2, &context, uri, 1, &hash),
    ]);
    let context_bytes = serde_json::to_vec(&context).unwrap();
    let repeated_context_occurrences = input
        .windows(context_bytes.len())
        .filter(|window| *window == context_bytes)
        .count();
    let mut elapsed_ns = Vec::new();
    let mut output_hash = None;
    let mut output_bytes = 0;
    let mut retained_transport_bytes = 0;
    for _ in 0..100 {
        let mut output = Vec::new();
        let started = Instant::now();
        serve(
            &mut Cursor::new(input.as_slice()),
            &mut output,
            ServiceLimits::default(),
        )
        .unwrap();
        elapsed_ns.push(started.elapsed().as_nanos());
        let observed = content_hash(&output);
        assert_eq!(
            output_hash.get_or_insert_with(|| observed.clone()),
            &observed
        );
        output_bytes = output.len();
        retained_transport_bytes = retained_transport_bytes.max(input.len() + output.capacity());
    }
    elapsed_ns.sort_unstable();
    println!(
        "measurement iterations=100 minimum_ns={} median_ns={} maximum_ns={} input_bytes={} output_bytes={} retained_transport_bytes={} repeated_context_occurrences={} canonical_transcript_sha256={}",
        elapsed_ns[0],
        elapsed_ns[elapsed_ns.len() / 2],
        elapsed_ns[elapsed_ns.len() - 1],
        input.len(),
        output_bytes,
        retained_transport_bytes,
        repeated_context_occurrences,
        output_hash.unwrap()
    );
}

#[test]
#[ignore = "explicit release-profile measurement"]
fn measure_representative_transaction() {
    let (context, proposal, validation, uri, source) = validated_literal_change();
    let approval = approved_grant(&proposal, &validation);
    let hash = content_hash(source.as_bytes());
    let start = source.rfind(" 1").unwrap();
    let candidate_hash = validation["candidate"]["content_hash"].as_str().unwrap();
    let propose_values = vec![
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        propose_request(2, &context, uri, 1, &hash, start, start + 2, " 2"),
    ];
    let validate_values = vec![
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        json!({
            "jsonrpc":"2.0","id":2,"method":"anvl/patch/validate",
            "params":{"context":context,"snapshot":proposal["bases"][0],"limits":ServiceLimits::default(),"proposal":proposal}
        }),
    ];
    let apply_params = json!({
        "context":context,"snapshot":proposal["bases"][0],"limits":ServiceLimits::default(),
        "proposal":proposal,"validation":validation,"approval":approval,
        "revocations":[],"current_revocation_epoch":0
    });
    let apply_values = vec![
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        json!({"jsonrpc":"2.0","id":2,"method":"anvl/patch/approval/check","params":apply_params}),
        json!({"jsonrpc":"2.0","id":3,"method":"anvl/patch/apply","params":apply_params}),
        parse_request(4, &context, uri, 2, candidate_hash),
    ];
    let applied = run_authorized(&apply_values);
    let application = applied[2]["result"]["application"].clone();
    let replay_values = vec![
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        json!({
            "jsonrpc":"2.0","id":2,"method":"anvl/patch/replay",
            "params":{"context":context,"limits":ServiceLimits::default(),"base_source":source,"proposal":proposal,"validation":validation,"approval":approval,"application":application}
        }),
    ];
    let inputs = [
        (frames(&propose_values), false),
        (frames(&validate_values), false),
        (frames(&apply_values), true),
        (frames(&replay_values), false),
    ];
    let input_bytes = inputs.iter().map(|(input, _)| input.len()).sum::<usize>();
    let context_bytes = serde_json::to_vec(&context).unwrap();
    let repeated_context_occurrences = inputs
        .iter()
        .flat_map(|(input, _)| input.windows(context_bytes.len()))
        .filter(|window| *window == context_bytes)
        .count();
    let mut elapsed_ns = Vec::new();
    let mut output_hash = None;
    let mut output_bytes = 0;
    let mut retained_transport_bytes = 0;
    for _ in 0..50 {
        let started = Instant::now();
        let mut combined = Vec::new();
        let mut capacity = input_bytes;
        for (input, authorized) in &inputs {
            let mut output = Vec::new();
            if *authorized {
                serve_with_authority(
                    &mut Cursor::new(input),
                    &mut output,
                    ServiceLimits::default(),
                    HostAuthority::new("host:test", "owner:test", "anvl-service", 0).unwrap(),
                )
                .unwrap();
            } else {
                serve(
                    &mut Cursor::new(input),
                    &mut output,
                    ServiceLimits::default(),
                )
                .unwrap();
            }
            capacity += output.capacity();
            combined.extend(output);
        }
        elapsed_ns.push(started.elapsed().as_nanos());
        let observed = content_hash(&combined);
        assert_eq!(
            output_hash.get_or_insert_with(|| observed.clone()),
            &observed
        );
        output_bytes = combined.len();
        retained_transport_bytes = retained_transport_bytes.max(capacity);
    }
    elapsed_ns.sort_unstable();
    println!(
        "transaction_measurement iterations=50 services_per_iteration=4 transaction_methods=5 minimum_ns={} median_ns={} maximum_ns={} input_bytes={} output_bytes={} retained_transport_bytes={} repeated_context_occurrences={} canonical_transaction_sha256={}",
        elapsed_ns[0],
        elapsed_ns[elapsed_ns.len() / 2],
        elapsed_ns[elapsed_ns.len() - 1],
        input_bytes,
        output_bytes,
        retained_transport_bytes,
        repeated_context_occurrences,
        output_hash.unwrap()
    );
}
