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
                    "required_schemas": ["anvl-protocol-payloads/2"],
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

fn assert_successful_parse(response: &Value, id: u64, document: &str, version: u64, hash: &str) {
    assert_eq!(response["id"], id, "{response}");
    assert!(response.get("error").is_none(), "{response}");
    let result = response.get("result").expect("successful parse response");
    assert_eq!(result["snapshot"]["document"], document);
    assert_eq!(result["snapshot"]["version"], version);
    assert_eq!(result["snapshot"]["content_hash"], hash);
    assert_eq!(result["snapshot"]["state"], "operational");
    assert_eq!(result["completeness"]["status"], "complete");
    assert_eq!(result["result"]["schema"], "anvl-parse-result/1");
    assert_eq!(result["result"]["build_accepted"], true);
    assert!(!result["result"]["elements"].as_array().unwrap().is_empty());
    assert_eq!(result["result"]["diagnostics"], json!([]));
}

#[test]
fn recovery_host_ceilings_intersect_and_reject_zero() {
    let context = serde_json::to_value(current_context()).unwrap();
    for requested in [1, 2, 3] {
        let limits = ServiceLimits {
            max_retained_cancellations: 2,
            max_applied_transactions: 2,
            ..ServiceLimits::default()
        };
        let mut init = initialize(&context);
        for field in ["max_retained_cancellations", "max_applied_transactions"] {
            init["params"]["initializationOptions"]["anvl"]["requested_limits"][field] =
                json!(requested);
        }
        let mut output = Vec::new();
        serve(&mut Cursor::new(frame(&init)), &mut output, limits).unwrap();
        let frames = read_frames(&output);
        for field in ["max_retained_cancellations", "max_applied_transactions"] {
            assert_eq!(
                frames[0]["result"]["capabilities"]["experimental"]["anvl"]["limits"][field],
                requested.min(2)
            );
        }
    }
    for limits in [
        ServiceLimits {
            max_retained_cancellations: 0,
            ..ServiceLimits::default()
        },
        ServiceLimits {
            max_applied_transactions: 0,
            ..ServiceLimits::default()
        },
    ] {
        let mut output = Vec::new();
        assert!(
            serve(
                &mut Cursor::new(frame(&initialize(&context))),
                &mut output,
                limits
            )
            .is_err()
        );
        assert!(output.is_empty());
    }
}

#[test]
fn recovery_missing_zero_and_stale_limits_fail_closed() {
    let context = serde_json::to_value(current_context()).unwrap();
    let mut cases = Vec::new();
    for field in ["max_retained_cancellations", "max_applied_transactions"] {
        for value in [Value::Null, json!(0), json!(-1), json!("2")] {
            let mut init = initialize(&context);
            let limits = &mut init["params"]["initializationOptions"]["anvl"]["requested_limits"];
            if value.is_null() {
                limits.as_object_mut().unwrap().remove(field);
            } else {
                limits[field] = value;
            }
            cases.push(init);
        }
    }
    let mut stale_context = initialize(&context);
    stale_context["params"]["initializationOptions"]["anvl"]["context"]["protocol_version"] =
        json!("0.4.1");
    cases.push(stale_context);
    let mut stale_family = initialize(&context);
    stale_family["params"]["initializationOptions"]["anvl"]["required_schemas"] =
        json!(["anvl-protocol-payloads/1"]);
    cases.push(stale_family);
    for invalid in cases {
        let output = run(&[invalid, initialize(&context)]);
        assert!(output[0].get("error").is_some(), "{}", output[0]);
        assert_eq!(
            output[1]["result"]["capabilities"]["experimental"]["anvl"]["context"],
            context
        );
    }
}

#[test]
fn recovery_active_cancellation_overflow_rejects_late_work() {
    let context = serde_json::to_value(current_context()).unwrap();
    let uri = "untitled:anvl/active-overflow";
    let source = "module test; pub fn answer() -> u8 !{} { 1 }";
    let hash = content_hash(source.as_bytes());
    let mut init = initialize(&context);
    init["params"]["initializationOptions"]["anvl"]["requested_limits"]["max_retained_cancellations"] =
        json!(2);
    let cancel = |id| json!({"jsonrpc":"2.0","method":"$/cancelRequest","params":{"id":id}});
    let mut input = vec![
        init,
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        cancel(100),
        cancel(100),
        cancel(101),
        parse_request(2, &context, uri, 1, &hash),
        cancel(102),
        open_notification(uri, 2, "module test;"),
        json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{"textDocument":{"uri":uri},"contentChanges":7}}),
        cancel(103),
    ];
    for (id, method) in [
        (100, "anvl/parse"),
        (101, "anvl/analyze"),
        (102, "anvl/patch/approval/check"),
        (103, "anvl/patch/apply"),
        (104, "initialize"),
    ] {
        // Even malformed request params cannot dispatch or consume retained IDs after quarantine.
        input.push(json!({"jsonrpc":"2.0","id":id,"method":method,"params":{}}));
    }
    let output = run(&input);
    assert_eq!(output.len(), 7, "notifications have no responses");
    assert_eq!(output[1]["result"]["result"]["build_accepted"], true);
    for response in &output[2..] {
        assert_eq!(
            response["error"]["data"]["code"], "budget_limited",
            "{response}"
        );
        assert_eq!(
            response["error"]["data"]["reason"],
            "retained_cancellations_exhausted"
        );
        assert_eq!(response["error"]["data"]["retryable"], false);
    }
}

#[test]
fn recovery_retained_limits_negotiate_without_forgetting_cancellations() {
    let context = serde_json::to_value(current_context()).unwrap();
    let mut init = initialize(&context);
    init["params"]["initializationOptions"]["anvl"]["requested_limits"]["max_retained_cancellations"] =
        json!(2);
    init["params"]["initializationOptions"]["anvl"]["requested_limits"]["max_applied_transactions"] =
        json!(3);
    let cancel = |id| json!({"jsonrpc":"2.0","method":"$/cancelRequest","params":{"id":id}});
    let request = |id| json!({"jsonrpc":"2.0","id":id,"method":"anvl/schema"});
    let output = run(&[
        cancel(100),
        cancel(101),
        cancel(102),
        init.clone(),
        request(100),
        init,
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        request(101),
        request(102),
    ]);
    assert_eq!(output.len(), 5);
    assert!(
        output[0].get("error").is_some(),
        "cannot negotiate below retained state"
    );
    assert_eq!(output[1]["error"]["data"]["code"], "request_cancelled");
    let limits = &output[2]["result"]["capabilities"]["experimental"]["anvl"]["limits"];
    assert_eq!(limits["max_retained_cancellations"], 2);
    assert_eq!(limits["max_applied_transactions"], 3);
    for response in &output[3..] {
        assert_eq!(response["error"]["data"]["code"], "request_cancelled");
    }
}

#[test]
fn recovery_cancellation_overflow_latches_before_initialization() {
    let context = serde_json::to_value(current_context()).unwrap();
    let cancel = |id| json!({"jsonrpc":"2.0","method":"$/cancelRequest","params":{"id":id}});
    let mut input = (100..4196).map(cancel).collect::<Vec<_>>();
    // A duplicate at capacity must not poison the session.
    input.push(cancel(100));
    input.push(json!({"jsonrpc":"2.0","id":100,"method":"anvl/schema"}));
    input.push(cancel(5000)); // Reuse the consumed slot.
    input.push(cancel(5001)); // Distinct cap+1: never silently drop or evict.
    input.push(initialize(&context));
    input.push(json!({"jsonrpc":"2.0","id":101,"method":"anvl/schema"}));
    input.push(json!({"jsonrpc":"2.0","method":"initialized","params":{}}));
    input.push(json!({"jsonrpc":"2.0","id":5001,"method":"anvl/schema"}));
    let output = run(&input);
    assert_eq!(output.len(), 4, "notifications must not produce responses");
    assert_eq!(output[0]["error"]["data"]["code"], "request_cancelled");
    for response in &output[1..] {
        assert_eq!(
            response["error"]["data"]["code"], "budget_limited",
            "{response}"
        );
        assert_eq!(response["error"]["data"]["retryable"], false);
        assert!(response.get("result").is_none());
    }
}

#[test]
#[ignore = "historical pre-0045 retention characterization; within-cap behavior only, not an overflow safety proof"]
fn recovery_unmatched_cancellation_retention_probe() {
    // Decision 0045 added retained-state limits. These original counts are all
    // within the current default cap; overflow/quarantine is covered separately
    // by recovery_cancellation_overflow_latches_before_initialization and the
    // reduced-limit recovery regressions. Preserve this historical probe's cases.
    // Exercise the real wire path; do not populate the private set artificially.
    // No initialization, document, compiler request or authority is needed.
    for count in [1024_u64, 2048, 4096] {
        let mut events = Vec::new();
        for id in 100..100 + count {
            events.push(json!({"jsonrpc":"2.0","method":"$/cancelRequest","params":{"id":id}}));
        }
        // A duplicate cancellation must not consume the cancellation early.
        events.push(json!({"jsonrpc":"2.0","method":"$/cancelRequest","params":{"id":100}}));
        for id in 100..100 + count {
            events.push(json!({"jsonrpc":"2.0","id":id,"method":"not-a-method"}));
        }
        // Consumption is one-shot; a repeated ID reaches the lifecycle guard.
        events.push(json!({"jsonrpc":"2.0","id":100,"method":"not-a-method"}));
        let limits = ServiceLimits {
            max_json_items: 32,
            max_operations: 16,
            max_nodes: 16,
            max_documents: 1,
            max_edits: 1,
            ..ServiceLimits::default()
        };
        let mut output = Vec::new();
        serve(&mut Cursor::new(frames(&events)), &mut output, limits).unwrap();
        let responses = read_frames(&output);
        assert_eq!(responses.len(), count as usize + 1);
        for (ordinal, response) in responses[..count as usize].iter().enumerate() {
            assert_eq!(response["id"], 100 + ordinal as u64);
            assert_eq!(response["error"]["data"]["code"], "request_cancelled");
            assert!(response.get("result").is_none());
        }
        assert_eq!(
            responses[count as usize]["error"]["data"]["code"],
            "server_not_initialized"
        );
        println!(
            "RECOVERY_RETENTION unmatched_ids={count} cancelled_responses={count} json_items=32 operations=16 nodes=16 documents=1 initialization=false"
        );
    }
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
fn json_container_items_are_bounded_before_request_deserialization() {
    for (body, expected) in [
        (json!([[]]), "invalid_request"),
        (json!([[[]]]), "json_item_limit"),
        (json!([{}]), "invalid_request"),
        (json!([[{}]]), "json_item_limit"),
    ] {
        let mut output = Vec::new();
        serve(
            &mut Cursor::new(frame(&body)),
            &mut output,
            ServiceLimits {
                max_json_items: 2,
                ..ServiceLimits::default()
            },
        )
        .unwrap();
        let responses = read_frames(&output);
        assert_eq!(responses.len(), 1);
        assert_eq!(responses[0]["error"]["data"]["code"], expected);
    }
}

#[test]
fn negotiated_wire_byte_limits_apply_after_initialization() {
    let context = serde_json::to_value(current_context()).unwrap();
    for (field, error_code) in [
        ("max_message_bytes", "message_limit"),
        ("max_header_bytes", "header_limit"),
    ] {
        for extra in [0, 1] {
            let mut init = initialize(&context);
            init["params"]["initializationOptions"]["anvl"]["requested_limits"][field] = json!(64);
            let mut body = serde_json::to_vec(&json!({
                "jsonrpc":"2.0", "id":2, "method":"unknown"
            }))
            .unwrap();
            if field == "max_message_bytes" {
                body.resize(64 + extra, b' ');
            }
            let mut header = format!("Content-Length: {}\r\n\r\n", body.len());
            if field == "max_header_bytes" {
                header = format!(
                    "Content-Length: {}{}\r\n\r\n",
                    "0".repeat(64 + extra - header.len()),
                    body.len()
                );
                assert_eq!(header.len(), 64 + extra);
            }
            let mut input = frames(&[
                init,
                json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
            ]);
            input.extend_from_slice(header.as_bytes());
            input.extend(body);
            let mut output = Vec::new();
            let result = serve(
                &mut Cursor::new(input),
                &mut output,
                ServiceLimits::default(),
            );
            let responses = read_frames(&output);
            assert_eq!(
                responses[0]["result"]["capabilities"]["experimental"]["anvl"]["limits"][field],
                64
            );
            if extra == 0 {
                result.unwrap();
                assert_eq!(responses.len(), 2);
                assert_eq!(responses[1]["id"], 2);
                assert_eq!(responses[1]["error"]["code"], -32601);
            } else {
                assert_eq!(result.unwrap_err().code(), error_code);
                assert_eq!(responses.len(), 1);
            }
        }
    }
}

#[test]
fn negotiated_json_limits_apply_after_initialization() {
    let context = serde_json::to_value(current_context()).unwrap();
    for (field, error_code) in [
        ("max_json_items", "json_item_limit"),
        ("max_json_depth", "json_depth_limit"),
    ] {
        for (body, expected) in [
            (json!([[]]), "invalid_request"),
            (json!([[[]]]), error_code),
        ] {
            let mut init = initialize(&context);
            init["params"]["initializationOptions"]["anvl"]["requested_limits"][field] = json!(2);
            let mut output = Vec::new();
            serve(
                &mut Cursor::new(frames(&[init, body])),
                &mut output,
                ServiceLimits::default(),
            )
            .unwrap();
            let responses = read_frames(&output);
            assert_eq!(responses.len(), 2);
            assert_eq!(
                responses[0]["result"]["capabilities"]["experimental"]["anvl"]["limits"][field],
                2
            );
            assert_eq!(responses[1]["error"]["data"]["code"], expected);
        }
    }
}

#[test]
fn recovery_fault_sequences_preserve_other_documents_and_require_full_resync() {
    let context = serde_json::to_value(current_context()).unwrap();
    let uri = "untitled:anvl/recovery-a";
    let other = "untitled:anvl/recovery-b";
    let source = include_str!("../../../examples/telemetry-validation/validator.anvl");
    let candidate = source.replace(" 3_u8", " 5_u8");
    let hash = content_hash(source.as_bytes());
    let next_hash = content_hash(candidate.as_bytes());
    let full = json!({
        "jsonrpc":"2.0", "method":"textDocument/didChange",
        "params":{
            "textDocument":{"uri":uri,"version":2},
            "contentChanges":[{"text":candidate}],
            "anvl":{"base_version":1,"base_content_hash":hash,"result_content_hash":next_hash}
        }
    });
    let mutations = [
        ("wrong_base_version", "/params/anvl/base_version", json!(0)),
        (
            "wrong_base_hash",
            "/params/anvl/base_content_hash",
            json!(content_hash(b"wrong")),
        ),
        ("future_version", "/params/textDocument/version", json!(3)),
        ("stale_version", "/params/textDocument/version", json!(1)),
        ("empty_changes", "/params/contentChanges", json!([])),
        (
            "wrong_result_hash",
            "/params/anvl/result_content_hash",
            json!(content_hash(b"wrong")),
        ),
        (
            "invalid_range",
            "/params/contentChanges",
            json!([{"range":{"start":{"line":999,"character":0},"end":{"line":999,"character":1}},"text":"x"}]),
        ),
        (
            "malformed_change",
            "/params/contentChanges",
            json!([{"text":5}]),
        ),
        (
            "other_method_shape",
            "/params",
            json!({"textDocument":{"uri":uri}}),
        ),
        (
            "malformed_version",
            "/params/textDocument/version",
            json!("two"),
        ),
    ];
    for (label, path, value) in mutations {
        let mut fault = full.clone();
        *fault.pointer_mut(path).unwrap() = value;
        let mut partial = full.clone();
        partial["params"]["contentChanges"] = json!([{
            "range":{"start":{"line":0,"character":0},"end":{"line":0,"character":0}},"text":""
        }]);
        partial["params"]["anvl"]["result_content_hash"] = json!(hash);
        let mut recover_again = full.clone();
        recover_again["params"]["textDocument"]["version"] = json!(3);
        recover_again["params"]["anvl"]["base_version"] = json!(2);
        recover_again["params"]["anvl"]["base_content_hash"] = json!(next_hash);
        let transcript = [
            initialize(&context),
            json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
            open_notification(uri, 1, source),
            open_notification(other, 1, source),
            parse_request(2, &context, other, 1, &hash),
            fault,
            parse_request(3, &context, uri, 1, &hash),
            parse_request(4, &context, other, 1, &hash),
            partial,
            parse_request(5, &context, uri, 1, &hash),
            full.clone(),
            parse_request(6, &context, uri, 2, &next_hash),
            full.clone(), // Duplicate stale replacement must not rewind the source.
            parse_request(7, &context, uri, 2, &next_hash),
            recover_again,
            parse_request(8, &context, uri, 3, &next_hash),
            open_notification(other, 1, source), // Exact duplicate open is a no-op.
            parse_request(9, &context, other, 1, &hash),
            query_request(10, "anvl/analyze", &context, uri, 3, &next_hash),
        ];
        let responses = run(&transcript);
        assert_eq!(responses.len(), 10, "{label}: no notification responses");
        for index in [2, 4, 6] {
            assert_eq!(
                responses[index]["error"]["data"]["code"], "quarantined_document",
                "{label}"
            );
        }
        for (index, generation) in [(5, 2), (7, 3)] {
            assert_eq!(
                responses[index]["result"]["snapshot"]["content_hash"], next_hash,
                "{label}"
            );
            assert_eq!(
                responses[index]["result"]["snapshot"]["generation"], generation,
                "{label}"
            );
            assert_eq!(
                responses[index]["result"]["result"]["build_accepted"], true,
                "{label}"
            );
        }
        for (index, id) in [(1, 2), (3, 4), (8, 9)] {
            assert_successful_parse(&responses[index], id, other, 1, &hash);
            assert_eq!(
                responses[index]["result"]["snapshot"]["generation"], 1,
                "{label}"
            );
        }
        assert_eq!(
            responses[1]["result"], responses[3]["result"],
            "{label}: other document after fault"
        );
        assert_eq!(
            responses[1]["result"], responses[8]["result"],
            "{label}: other document after recovery"
        );
        assert_eq!(
            responses[9]["result"]["completeness"]["status"], "complete",
            "{label}"
        );
        assert_eq!(
            responses,
            run(&transcript),
            "{label}: clean restart with the same inputs"
        );
    }
    println!(
        "RECOVERY_SEQUENCES fault_classes=10 fresh_runs_per_class=2 responses_per_run=10 other_document_unchanged=true"
    );
}

#[test]
fn recovery_malformed_document_notifications_quarantine_only_identified_documents() {
    let context = serde_json::to_value(current_context()).unwrap();
    let uri = "untitled:anvl/malformed-notification";
    let other = "untitled:anvl/untouched";
    let source = "module test; fn answer() -> u8 !{} { 1_u8 }";
    let hash = content_hash(source.as_bytes());
    for method in [
        "textDocument/didOpen",
        "textDocument/didChange",
        "textDocument/didClose",
    ] {
        for params in [
            json!({"textDocument":{"uri":uri,"version":"bad"},"contentChanges":[{"text":5}]}),
            json!({"textDocument":{"uri":uri,"version":2},"contentChanges":[{"text":source}],"anvl":{"base_version":1,"base_content_hash":hash,"result_content_hash":hash}}),
        ] {
            // A correctly shaped didChange is not a malformed cross-method payload.
            if method == "textDocument/didChange" && params["textDocument"]["version"] == 2 {
                continue;
            }
            let responses = run(&[
                initialize(&context),
                json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
                open_notification(uri, 1, source),
                open_notification(other, 1, source),
                parse_request(2, &context, other, 1, &hash),
                json!({"jsonrpc":"2.0","method":method,"params":params}),
                parse_request(3, &context, uri, 1, &hash),
                parse_request(4, &context, other, 1, &hash),
            ]);
            assert_eq!(responses.len(), 4, "{method}");
            assert_eq!(
                responses[2]["error"]["data"]["code"], "quarantined_document",
                "{method}"
            );
            assert_successful_parse(&responses[1], 2, other, 1, &hash);
            assert_successful_parse(&responses[3], 4, other, 1, &hash);
            assert_eq!(responses[1]["result"], responses[3]["result"], "{method}");
        }
    }
    // Unidentifiable or missing URIs cannot target an unrelated document or open one.
    for params in [
        json!({}),
        json!({"textDocument":{"uri":7}}),
        json!({"textDocument":{"uri":"untitled:missing","version":"bad"}}),
    ] {
        let responses = run(&[
            initialize(&context),
            json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
            open_notification(uri, 1, source),
            parse_request(2, &context, uri, 1, &hash),
            json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":params}),
            parse_request(3, &context, uri, 1, &hash),
        ]);
        assert_eq!(responses.len(), 3);
        assert_successful_parse(&responses[1], 2, uri, 1, &hash);
        assert_successful_parse(&responses[2], 3, uri, 1, &hash);
        assert_eq!(responses[1]["result"], responses[2]["result"]);
    }
}

#[test]
fn recovery_disconnect_and_truncated_transport_never_continue_the_stream() {
    use std::io::{self, Write};
    struct Disconnect {
        remaining: usize,
        bytes: Vec<u8>,
        failed: bool,
    }
    impl Write for Disconnect {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            assert!(
                !self.failed,
                "service must stop after its first failed write"
            );
            if self.remaining == 0 {
                self.failed = true;
                return Err(io::ErrorKind::BrokenPipe.into());
            }
            let count = bytes.len().min(self.remaining);
            self.bytes.extend_from_slice(&bytes[..count]);
            self.remaining -= count;
            Ok(count)
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let context = serde_json::to_value(current_context()).unwrap();
    let uri = "untitled:anvl/disconnect";
    let source = include_str!("../../../examples/telemetry-validation/validator.anvl");
    let hash = content_hash(source.as_bytes());
    let prefix = [
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
    ];
    let mut baseline = Vec::new();
    serve(
        &mut Cursor::new(frames(&prefix)),
        &mut baseline,
        ServiceLimits::default(),
    )
    .unwrap();
    let mut transcript = prefix.to_vec();
    transcript.push(query_request(2, "anvl/analyze", &context, uri, 1, &hash));
    transcript.push(parse_request(3, &context, uri, 1, &hash));
    for partial_response_bytes in [0, 1, 32, 128] {
        let mut writer = Disconnect {
            remaining: baseline.len() + partial_response_bytes,
            bytes: Vec::new(),
            failed: false,
        };
        let error = serve(
            &mut Cursor::new(frames(&transcript)),
            &mut writer,
            ServiceLimits::default(),
        )
        .unwrap_err();
        assert_eq!(error.code(), "io_error");
        assert!(writer.failed);
        assert_eq!(&writer.bytes[..baseline.len()], baseline);
        assert_eq!(writer.bytes.len(), baseline.len() + partial_response_bytes);
        // Prefix contains only initialization. No complete read-only success was published.
        assert_eq!(read_frames(&writer.bytes[..baseline.len()]).len(), 1);
        let fragment = &writer.bytes[baseline.len()..];
        if let Some(end) = fragment.windows(4).position(|bytes| bytes == b"\r\n\r\n") {
            let header = std::str::from_utf8(&fragment[..end]).unwrap();
            let length = header
                .strip_prefix("Content-Length: ")
                .unwrap()
                .parse::<usize>()
                .unwrap();
            assert!(
                fragment.len() < end + 4 + length,
                "no complete success frame after initialization"
            );
        }
    }
    for (bytes, code) in [
        (b"Content-Length: 2\r\n".as_slice(), "truncated_header"),
        (b"Content-Length: 10\r\n\r\n{}".as_slice(), "truncated_body"),
    ] {
        let mut input = frames(&prefix);
        input.extend_from_slice(bytes);
        let mut output = Vec::new();
        let error = serve(
            &mut Cursor::new(input),
            &mut output,
            ServiceLimits::default(),
        )
        .unwrap_err();
        assert_eq!(error.code(), code);
        assert_eq!(output, baseline);
    }
    // A client/operator supplies ordinary authoritative inputs to a clean instance.
    let first = run(&transcript);
    assert_eq!(first, run(&transcript));
    assert_eq!(first[1]["result"]["completeness"]["status"], "complete");
    assert_eq!(first[2]["result"]["snapshot"]["content_hash"], hash);
    println!(
        "RECOVERY_TRANSPORT write_failures=4 truncations=2 clean_restarts=2 automatic_retry=false"
    );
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
fn incremental_changes_apply_in_notification_order() {
    let context = serde_json::to_value(current_context()).unwrap();
    let uri = "untitled:anvl/ordered-edits";
    let first = "module test; // ab\npub fn answer() -> u8 !{} { 1 }";
    let hash = content_hash(first.as_bytes());
    let edit = |start, end, text: &str| {
        json!({
            "range":{"start":{"line":0,"character":start},"end":{"line":0,"character":end}},
            "text":text
        })
    };
    for encoding in ["utf-8", "utf-16"] {
        let after_emoji = if encoding == "utf-8" { 21 } else { 19 };
        for (label, changes, expected) in [
            (
                "shifted_range",
                json!([edit(16, 16, "XYZ"), edit(20, 21, "!")]),
                "module test; // XYZa!\npub fn answer() -> u8 !{} { 1 }",
            ),
            (
                "overlapping_successive_ranges",
                json!([edit(16, 17, "xyz"), edit(16, 19, "!")]),
                "module test; // !b\npub fn answer() -> u8 !{} { 1 }",
            ),
            (
                "reverse_position_order",
                json!([edit(17, 18, "!"), edit(16, 17, "X")]),
                "module test; // X!\npub fn answer() -> u8 !{} { 1 }",
            ),
            (
                "whole_then_range",
                json!([{"text":first}, edit(16, 17, "!")]),
                "module test; // !b\npub fn answer() -> u8 !{} { 1 }",
            ),
            (
                "range_then_whole",
                json!([edit(16, 17, "!"), {"text":first}]),
                first,
            ),
            (
                "two_whole_changes",
                json!([{"text":""}, {"text":first}]),
                first,
            ),
            (
                "unicode_shift",
                json!([edit(16, 16, "😀"), edit(after_emoji, after_emoji + 1, "!")]),
                "module test; // 😀a!\npub fn answer() -> u8 !{} { 1 }",
            ),
            (
                "range_length_after_unicode",
                json!([edit(16, 16, "😀"), {
                    "range":{"start":{"line":0,"character":16},"end":{"line":0,"character":after_emoji - 1}},
                    "rangeLength":after_emoji - 17,"text":"!"
                }]),
                "module test; // !ab\npub fn answer() -> u8 !{} { 1 }",
            ),
        ] {
            let expected_hash = content_hash(expected.as_bytes());
            let responses = run(&[
                initialize_with_encodings(&context, &[encoding]),
                json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
                open_notification(uri, 1, first),
                json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{
                    "textDocument":{"uri":uri,"version":2}, "contentChanges":changes,
                    "anvl":{"base_version":1,"base_content_hash":hash,"result_content_hash":expected_hash}
                }}),
                parse_request(2, &context, uri, 2, &expected_hash),
            ]);
            assert_eq!(responses.len(), 2, "{label}/{encoding}");
            assert_successful_parse(&responses[1], 2, uri, 2, &expected_hash);
            assert_eq!(responses[1]["result"]["snapshot"]["generation"], 2);
        }
    }
}

#[test]
fn incremental_change_failure_keeps_the_base_for_full_resync() {
    let context = serde_json::to_value(current_context()).unwrap();
    let uri = "untitled:anvl/ordered-edit-failure";
    let first = "module test; // ab\npub fn answer() -> u8 !{} { 1 }";
    let hash = content_hash(first.as_bytes());
    let insert = json!({"range":{"start":{"line":0,"character":16},"end":{"line":0,"character":16}},"text":"XX"});
    for (label, changes, cap) in [
        (
            "invalid_later_range",
            json!([insert, {
                "range":{"start":{"line":999,"character":0},"end":{"line":999,"character":0}},"text":""
            }]),
            1024,
        ),
        (
            "intermediate_source_limit",
            json!([insert, {
                "range":{"start":{"line":0,"character":16},"end":{"line":0,"character":18}},"text":""
            }]),
            first.len(),
        ),
    ] {
        let messages = [
            initialize(&context),
            json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
            open_notification(uri, 1, first),
            json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{
                "textDocument":{"uri":uri,"version":2},"contentChanges":changes,
                "anvl":{"base_version":1,"base_content_hash":hash,"result_content_hash":hash}
            }}),
            parse_request(2, &context, uri, 1, &hash),
            json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{
                "textDocument":{"uri":uri,"version":2},"contentChanges":[{"text":first}],
                "anvl":{"base_version":1,"base_content_hash":hash,"result_content_hash":hash}
            }}),
            parse_request(3, &context, uri, 2, &hash),
        ];
        let mut output = Vec::new();
        serve(
            &mut Cursor::new(frames(&messages)),
            &mut output,
            ServiceLimits {
                max_source_bytes: cap,
                ..ServiceLimits::default()
            },
        )
        .unwrap();
        let responses = read_frames(&output);
        assert_eq!(responses.len(), 3, "{label}");
        assert_eq!(
            responses[1]["error"]["data"]["code"], "quarantined_document",
            "{label}"
        );
        assert_successful_parse(&responses[2], 3, uri, 2, &hash);
        assert_eq!(
            responses[2]["result"]["snapshot"]["generation"], 2,
            "{label}"
        );
    }
}

#[test]
fn incremental_positions_follow_accepted_line_endings() {
    let context = serde_json::to_value(current_context()).unwrap();
    let uri = "untitled:anvl/line-endings";
    for (first_eol, second_eol) in [
        ("\r", "\r"),
        ("\n", "\n"),
        ("\r\n", "\r\n"),
        ("\r\n", "\r"),
        ("\r", "\n"),
    ] {
        let first =
            format!("module test;{first_eol}// 😀x{second_eol}pub fn answer() -> u8 !{{}} {{ 1 }}");
        let expected =
            format!("module test;{first_eol}// 😀y{second_eol}pub fn answer() -> u8 !{{}} {{ 1 }}");
        let hash = content_hash(first.as_bytes());
        let expected_hash = content_hash(expected.as_bytes());
        for (encoding, column) in [("utf-8", 7), ("utf-16", 5)] {
            let responses = run(&[
                initialize_with_encodings(&context, &[encoding]),
                json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
                open_notification(uri, 1, &first),
                json!({"jsonrpc":"2.0","method":"textDocument/didChange","params":{
                    "textDocument":{"uri":uri,"version":2},"contentChanges":[{
                        "range":{"start":{"line":1,"character":column},"end":{"line":1,"character":column+1}},
                        "rangeLength":1,"text":"y"
                    }],
                    "anvl":{"base_version":1,"base_content_hash":hash,"result_content_hash":expected_hash}
                }}),
                parse_request(2, &context, uri, 2, &expected_hash),
            ]);
            assert_eq!(responses.len(), 2);
            assert!(
                responses[1].get("error").is_none(),
                "{encoding}/{first_eol:?}/{second_eol:?}: {}",
                responses[1]
            );
            assert_eq!(
                responses[1]["result"]["snapshot"]["content_hash"],
                expected_hash
            );
            assert_eq!(responses[1]["result"]["snapshot"]["version"], 2);
            assert_eq!(responses[1]["result"]["snapshot"]["generation"], 2);
            assert_eq!(responses[1]["result"]["result"]["build_accepted"], true);
        }
    }
}

#[test]
fn per_request_response_limit_prevents_oversized_success() {
    let context = serde_json::to_value(current_context()).unwrap();
    let uri = "untitled:anvl/response-limit";
    let source = "module test; pub fn answer() -> u8 !{} { 1 }";
    let hash = content_hash(source.as_bytes());
    for method in ["anvl/parse", "anvl/cost"] {
        let prefix = [
            initialize(&context),
            json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
            open_notification(uri, 1, source),
        ];
        let mut baseline = Vec::new();
        serve(
            &mut Cursor::new(frames(&prefix)),
            &mut baseline,
            ServiceLimits::default(),
        )
        .unwrap();
        let mut request = query_request(2, method, &context, uri, 1, &hash);
        request["params"]["limits"]["max_response_bytes"] = json!(1);
        let mut messages = prefix.to_vec();
        messages.push(request);
        let mut output = Vec::new();
        let result = serve(
            &mut Cursor::new(frames(&messages)),
            &mut output,
            ServiceLimits::default(),
        );
        assert_eq!(
            result.err().map(|error| error.code()),
            Some("response_limit"),
            "{method}"
        );
        assert_eq!(
            output, baseline,
            "{method}: oversized success must not be partially written"
        );
    }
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
fn analysis_preserves_lexical_errors_without_publishing_semantic_facts() {
    let context = serde_json::to_value(current_context()).unwrap();
    let uri = "untitled:anvl/lexical-error";
    for (source, code) in [
        (r#"module test; fn value() -> text !{} { "\q" }"#, "L1010"),
        ("module test; fn value() -> u8 !{} { 256_u8 }", "L1012"),
    ] {
        let hash = content_hash(source.as_bytes());
        let responses = run(&[
            initialize(&context),
            json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
            open_notification(uri, 1, source),
            query_request(2, "anvl/analyze", &context, uri, 1, &hash),
        ]);
        assert!(responses[1].get("error").is_none(), "{}", responses[1]);
        let result = &responses[1]["result"]["result"];
        assert_eq!(result["build_accepted"], false, "{result}");
        assert_eq!(result["semantic_facts"], json!([]), "{result}");
        assert!(
            result["diagnostics"]
                .as_array()
                .unwrap()
                .iter()
                .any(|d| d["code"] == code),
            "{result}"
        );
    }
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
    assert_eq!(context["protocol_version"], "0.4.2");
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
    assert_eq!(context["protocol_version"], "0.4.2");
    let uri = "untitled:anvl/m1e-003-hole";
    // Use the source runner's entry module so candidates can also be independently
    // admitted through that executable pipeline, not just the service checker.
    let source = "module main; fn main() -> u8 !{} { ?answer }";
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
    assert_eq!(responses.len(), 3);
    assert_eq!(responses[1]["id"], 2);
    assert!(responses[1].get("error").is_none(), "{}", responses[1]);
    let result = &responses[1]["result"]["result"];
    assert_eq!(responses[1]["result"]["method_version"], "2");
    assert_eq!(result["schema"], "anvl-hole-complete-result/2");
    assert_eq!(
        result["valid_next_syntactic_categories"],
        json!(["expression"])
    );
    assert_eq!(result["hole"]["name"], "answer");
    // The full-fidelity syntax node owns the space preceding the hole token.
    assert_eq!(result["hole"]["anchor"]["byte_start"], 34);
    assert_eq!(result["hole"]["anchor"]["byte_end"], 42);
    assert_eq!(
        result["hole"]["anchor"]["original_hash"],
        content_hash(b" ?answer")
    );
    assert_eq!(result["ambiguity"], "explicit_unranked_frontier");
    let candidates = result["candidates"].as_array().unwrap();
    assert!(!candidates.is_empty());
    for candidate in candidates {
        assert_eq!(candidate["build_accepted"], true);
        let replacement = candidate["replacement_utf8"].as_str().unwrap();
        let mut completed = source.to_owned();
        completed.replace_range(34..42, replacement);
        assert_eq!(
            candidate["candidate_content_hash"],
            content_hash(completed.as_bytes())
        );
        // Reconstruct the edit ourselves and use the executable build path, not
        // the candidate's self-reported acceptance flag or service helper.
        for width in [
            anvl_runtime::TargetPointerWidth::W32,
            anvl_runtime::TargetPointerWidth::W64,
        ] {
            anvl_elaborate::compile_source(completed.as_bytes(), width)
                .unwrap_or_else(|error| panic!("candidate {replacement:?} at {width:?}: {error}"));
        }
    }
    assert!(
        candidates
            .iter()
            .any(|candidate| candidate["replacement_utf8"] == "0_u8")
    );
    assert_eq!(responses[2]["result"]["snapshot"]["version"], 1);
    assert_eq!(responses[2]["result"]["snapshot"]["content_hash"], hash);

    // Filling the selected hole cannot make a different unresolved hole buildable.
    let incomplete =
        "module main; fn main() -> u8 !{} { ?answer } fn other() -> u8 !{} { ?remaining }";
    let incomplete_hash = content_hash(incomplete.as_bytes());
    let mut request = query_request(2, "anvl/hole/complete", &context, uri, 1, &incomplete_hash);
    request["params"]["cursor"] = json!(incomplete.find("?answer").unwrap());
    let rejected = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, incomplete),
        request,
    ]);
    assert_eq!(rejected.len(), 2);
    assert_eq!(rejected[1]["id"], 2);
    assert!(rejected[1].get("error").is_none(), "{}", rejected[1]);
    assert_eq!(rejected[1]["result"]["completeness"]["status"], "complete");
    assert_eq!(rejected[1]["result"]["result"]["hole"]["name"], "answer");
    assert_eq!(rejected[1]["result"]["result"]["candidates"], json!([]));
    let still_incomplete = incomplete.replacen("?answer", "0_u8", 1);
    let error = anvl_elaborate::compile_source(
        still_incomplete.as_bytes(),
        anvl_runtime::TargetPointerWidth::W32,
    )
    .err()
    .expect("the remaining hole must reject the build");
    // This adapter rejects unresolved syntax holes before type checking.
    assert_eq!(error, "source rejected: []");
    let complete = still_incomplete.replace("?remaining", "1_u8");
    anvl_elaborate::compile_source(complete.as_bytes(), anvl_runtime::TargetPointerWidth::W32)
        .unwrap_or_else(|error| panic!("filling only the remaining hole must build: {error}"));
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
        responses[1]["result"]["schema"], "anvl-patch-propose-result/2",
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
    assert_eq!(proposal["schema"], "anvl-transaction-proposal/3");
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
        responses[1]["result"]["schema"], "anvl-patch-validate-result/2",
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
        assert_eq!(responses.len(), 3, "{name}");
        assert_eq!(responses[1]["id"], 2, "{name}");
        assert_eq!(
            responses[1]["error"]["data"]["code"],
            if name == "revocation" {
                "approval_revoked"
            } else {
                "approval_scope_mismatch"
            },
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

fn validate_edit(source: &str, original: &str, replacement: &str, actions: &[&str]) -> Value {
    let context = serde_json::to_value(current_context()).unwrap();
    let uri = "untitled:anvl/m1e-003-effect-delta";
    let hash = content_hash(source.as_bytes());
    let start = source.rfind(original).unwrap();
    let end = start + original.len();
    let mut request = propose_request(2, &context, uri, 1, &hash, start, end, replacement);
    if !actions.is_empty() {
        request["params"]["declared_actions"] = json!(actions);
    }
    let proposed = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        request,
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
    assert!(validation.is_object(), "{}", validated[1]);
    assert_eq!(validation["base"]["content_hash"], hash);
    let mut candidate = source.to_owned();
    candidate.replace_range(start..end, replacement);
    assert_eq!(
        validation["candidate"]["content_hash"],
        content_hash(candidate.as_bytes())
    );
    validation.clone()
}

#[test]
fn failed_build_has_no_comparison_but_a_checked_removal_does() {
    let source = "module test; pub fn plus(x: u8) -> u8 !{panic} { x + 1 }";
    for (replacement, reason, actions) in [
        (" false", "candidate:complete_build_required", &[][..]),
        (
            " +",
            "candidate:complete_syntax_required",
            &["program:effect:io"][..],
        ),
    ] {
        let validation = validate_edit(source, " 1", replacement, actions);
        assert_eq!(validation["status"], "rejected");
        assert_eq!(validation["complete"], true);
        let delta = &validation["capability_delta"];
        assert_eq!(delta["removed"], json!([]), "{validation}");
        assert_eq!(delta["added"], json!([]));
        assert_eq!(delta["before"], json!([]));
        assert_eq!(delta["after"], json!([]));
        assert_eq!(validation["interface_before"], json!([]));
        assert_eq!(validation["interface_after"], json!([]));
        assert_eq!(
            validation["obligations"],
            json!([reason, "comparison:unavailable"])
        );
        assert_eq!(delta["requirements"].as_array().unwrap().len(), 1);
        assert_eq!(
            delta["requirements"][0]["actions"],
            json!(["document:write"])
        );
    }

    // The annotation stays the same. Only removing the checked addition
    // removes the expression's panic effect.
    for (replacement, after, removed) in [
        (" x + 2", json!(["program:effect:panic"]), json!([])),
        (" x", json!([]), json!(["program:effect:panic"])),
    ] {
        let validation = validate_edit(source, " x + 1", replacement, &[]);
        assert_eq!(validation["status"], "accepted", "{validation}");
        assert_eq!(validation["obligations"], json!([]));
        assert_eq!(validation["interface_before"].as_array().unwrap().len(), 1);
        assert_eq!(
            validation["interface_after"],
            validation["interface_before"]
        );
        let delta = &validation["capability_delta"];
        assert_eq!(delta["before"], json!(["program:effect:panic"]));
        assert_eq!(delta["after"], after);
        assert_eq!(delta["removed"], removed);
        assert_eq!(delta["added"], json!([]));
    }
}

#[test]
fn capability_delta_is_derived_from_checked_effects_not_annotations() {
    let source = "module test; fn pure() -> unit !{} { () } fn impure() -> unit !{io} { () } pub fn host() -> unit !{io} { pure() }";
    let validation = validate_edit(source, " pure()", " impure()", &[]);
    assert_eq!(validation["status"], "rejected", "{validation}");
    assert_eq!(
        validation["capability_delta"]["added"],
        json!(["program:effect:io"])
    );
    assert_eq!(
        validation["obligations"],
        json!(["capability:declaration_mismatch"])
    );
    assert!(!validation["interface_after"].as_array().unwrap().is_empty());
    let declared = validate_edit(source, " pure()", " impure()", &["program:effect:io"]);
    assert_eq!(declared["status"], "accepted");
    assert_eq!(
        declared["capability_delta"]["added"],
        json!(["program:effect:io"])
    );
    assert_eq!(declared["capability_delta"], validation["capability_delta"]);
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
fn recovery_retained_limits_are_bound_into_proposal_identity() {
    let (context, proposal, _validation, uri, source) = validated_literal_change();
    for field in ["max_retained_cancellations", "max_applied_transactions"] {
        let mut substituted = proposal.clone();
        substituted["limits"][field] = json!(1);
        let output = run(&[
            initialize(&context),
            json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
            open_notification(uri, 1, source),
            json!({"jsonrpc":"2.0","id":2,"method":"anvl/patch/validate","params":{
                "context":context,"snapshot":substituted["bases"][0],
                "limits":substituted["limits"],"proposal":substituted
            }}),
        ]);
        assert_eq!(
            output[1]["error"]["data"]["code"], "invalid_transaction_identity",
            "{field}: {}",
            output[1]
        );
    }
}

#[test]
fn recovery_applied_limit_preserves_used_ids_and_read_only_access() {
    let context = serde_json::to_value(current_context()).unwrap();
    let limits = ServiceLimits {
        max_applied_transactions: 2,
        ..ServiceLimits::default()
    };
    let execute = |values: &[Value]| {
        let mut values = values.to_vec();
        for value in &mut values {
            if value["method"] == "initialize" {
                value["params"]["initializationOptions"]["anvl"]["requested_limits"] =
                    json!(limits);
            } else if value["params"].get("limits").is_some() {
                value["params"]["limits"] = json!(limits);
            }
        }
        let mut output = Vec::new();
        serve_with_authority(
            &mut Cursor::new(frames(&values)),
            &mut output,
            limits,
            HostAuthority::new("host:test", "owner:test", "anvl-service", 0).unwrap(),
        )
        .unwrap();
        read_frames(&output)
    };
    let source = "module test; pub fn answer() -> u8 !{} { 1 }";
    let hash = content_hash(source.as_bytes());
    let start = source.rfind(" 1").unwrap();
    let mut transcript = vec![
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
    ];
    for ordinal in 0..3 {
        let uri = format!("untitled:anvl/apply-cap-{ordinal}");
        let mut prepare = vec![
            initialize(&context),
            json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
            open_notification(&uri, 1, source),
        ];
        prepare.push(propose_request(
            2,
            &context,
            &uri,
            1,
            &hash,
            start,
            start + 2,
            " 2",
        ));
        let proposed = execute(&prepare);
        let proposal = proposed[1]["result"]["proposal"].clone();
        prepare.pop();
        let validate = json!({"jsonrpc":"2.0","id":3,"method":"anvl/patch/validate","params":{
            "context":context,"snapshot":proposal["bases"][0],"limits":limits,"proposal":proposal
        }});
        prepare.push(validate.clone());
        let validated = execute(&prepare);
        let validation = validated[1]["result"]["validation"].clone();
        assert_eq!(validation["status"], "accepted");
        let approval = approved_grant(&proposal, &validation);
        let apply = json!({"jsonrpc":"2.0","id":4,"method":"anvl/patch/apply","params":{
            "context":context,"snapshot":proposal["bases"][0],"limits":limits,
            "proposal":proposal,"validation":validation,"approval":approval,"revocations":[],"current_revocation_epoch":0
        }});
        let mut check = apply.clone();
        check["method"] = json!("anvl/patch/approval/check");
        transcript.push(open_notification(&uri, 1, source));
        transcript.push(validate);
        transcript.push(check.clone());
        transcript.push(apply.clone());
        transcript.push(parse_request(
            6,
            &context,
            &uri,
            if ordinal < 2 { 2 } else { 1 },
            if ordinal < 2 {
                validation["candidate"]["content_hash"].as_str().unwrap()
            } else {
                &hash
            },
        ));
        transcript.push(json!({"jsonrpc":"2.0","method":"textDocument/didClose","params":{"textDocument":{"uri":uri}}}));
        transcript.push(open_notification(&uri, 1, source));
        transcript.push(check);
        transcript.push(apply);
        transcript.push(parse_request(5, &context, &uri, 1, &hash));
        transcript.push(json!({"jsonrpc":"2.0","method":"textDocument/didClose","params":{"textDocument":{"uri":uri}}}));
    }
    let output = execute(&transcript);
    assert_eq!(output.len(), 22);
    for (ordinal, responses) in output[1..].as_chunks::<7>().0.iter().enumerate() {
        assert_eq!(responses[0]["result"]["validation"]["status"], "accepted");
        if ordinal < 2 {
            assert_eq!(responses[1]["result"]["applicable"], true);
            assert_eq!(
                responses[2]["result"]["application"]["outcome"],
                "committed"
            );
        } else {
            for response in &responses[1..3] {
                assert_eq!(
                    response["error"]["data"]["code"], "budget_limited",
                    "{response}"
                );
                assert_eq!(response["error"]["data"]["retryable"], false);
            }
        }
        assert_eq!(
            responses[3]["result"]["snapshot"]["generation"],
            if ordinal < 2 { 2 } else { 1 }
        );
        if ordinal == 2 {
            assert_eq!(
                responses[3]["result"]["snapshot"]["content_hash"], hash,
                "rejected apply must not mutate before close/reopen"
            );
        }
        for response in &responses[4..6] {
            assert_eq!(
                response["error"]["data"]["code"],
                if ordinal < 2 {
                    "transaction_already_applied"
                } else {
                    "budget_limited"
                }
            );
        }
        assert_eq!(responses[6]["result"]["snapshot"]["content_hash"], hash);
        assert_eq!(responses[6]["result"]["snapshot"]["generation"], 1);
    }
}

#[test]
fn recovery_used_grants_survive_document_close_and_reopen() {
    let context = serde_json::to_value(current_context()).unwrap();
    let source = "module test; pub fn answer() -> u8 !{} { 1 }";
    let hash = content_hash(source.as_bytes());
    let start = source.rfind(" 1").unwrap();
    let mut transcript = vec![
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
    ];
    let mut used = Vec::new();
    for ordinal in 0..65 {
        let uri = format!("untitled:anvl/retained-grant-{ordinal}");
        let proposed = run(&[
            initialize(&context),
            json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
            open_notification(&uri, 1, source),
            propose_request(2, &context, &uri, 1, &hash, start, start + 2, " 2"),
        ]);
        let proposal = proposed[1]["result"]["proposal"].clone();
        let validated = run(&[
            initialize(&context),
            json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
            open_notification(&uri, 1, source),
            json!({"jsonrpc":"2.0","id":2,"method":"anvl/patch/validate","params":{
                "context":context,"snapshot":proposal["bases"][0],"limits":ServiceLimits::default(),"proposal":proposal
            }}),
        ]);
        let validation = validated[1]["result"]["validation"].clone();
        assert_eq!(validation["status"], "accepted");
        let approval = approved_grant(&proposal, &validation);
        let apply = json!({"jsonrpc":"2.0","id":100 + ordinal,"method":"anvl/patch/apply","params":{
            "context":context,"snapshot":proposal["bases"][0],"limits":ServiceLimits::default(),
            "proposal":proposal,"validation":validation,"approval":approval,
            "revocations":[],"current_revocation_epoch":0
        }});
        transcript.push(open_notification(&uri, 1, source));
        transcript.push(apply.clone());
        transcript.push(json!({"jsonrpc":"2.0","method":"textDocument/didClose","params":{"textDocument":{"uri":uri}}}));
        used.push((uri, apply));
    }
    for (ordinal, (uri, apply)) in used.iter().enumerate() {
        transcript.push(open_notification(uri, 1, source));
        let mut approval_check = apply.clone();
        approval_check["method"] = json!("anvl/patch/approval/check");
        approval_check["id"] = json!(200 + ordinal);
        transcript.push(approval_check);
        transcript.push(apply.clone());
        transcript.push(parse_request(300 + ordinal as u64, &context, uri, 1, &hash));
        transcript.push(json!({"jsonrpc":"2.0","method":"textDocument/didClose","params":{"textDocument":{"uri":uri}}}));
    }
    let responses = run_authorized(&transcript);
    assert_eq!(responses.len(), 261);
    for response in &responses[1..66] {
        assert_eq!(response["result"]["application"]["outcome"], "committed");
    }
    for pair in responses[66..].as_chunks::<3>().0.iter() {
        assert_eq!(
            pair[0]["error"]["data"]["code"],
            "transaction_already_applied"
        );
        assert_eq!(
            pair[1]["error"]["data"]["code"],
            "transaction_already_applied"
        );
        assert_eq!(pair[2]["result"]["snapshot"]["content_hash"], hash);
        assert_eq!(pair[2]["result"]["snapshot"]["generation"], 1);
    }
    println!(
        "RECOVERY_USED_GRANTS distinct_commits=65 repeated_grants_rejected=65 used_approval_checks_rejected=65 maximum_simultaneously_open_documents=1 restarted_process=false"
    );
}

#[test]
fn recovery_restart_with_new_host_epoch_rejects_old_approvals() {
    let (context, proposal, validation, uri, source) = validated_literal_change();
    let approval = approved_grant(&proposal, &validation); // Old test-host epoch 0.
    let hash = content_hash(source.as_bytes());
    for claimed_epoch in [0, 1] {
        let transcript = [
            initialize(&context),
            json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
            open_notification(uri, 1, source),
            json!({"jsonrpc":"2.0","id":2,"method":"anvl/patch/apply","params":{
                "context":context,"snapshot":proposal["bases"][0],"limits":ServiceLimits::default(),
                "proposal":proposal,"validation":validation,"approval":approval,
                "revocations":[],"current_revocation_epoch":claimed_epoch
            }}),
            parse_request(3, &context, uri, 1, &hash),
        ];
        let mut output = Vec::new();
        serve_with_authority(
            &mut Cursor::new(frames(&transcript)),
            &mut output,
            ServiceLimits::default(),
            HostAuthority::new("host:test", "owner:test", "anvl-service", 1).unwrap(),
        )
        .unwrap();
        let responses = read_frames(&output);
        assert_eq!(
            responses[1]["error"]["data"]["code"],
            "approval_scope_mismatch"
        );
        assert_eq!(responses[2]["result"]["snapshot"]["content_hash"], hash);
        assert_eq!(responses[2]["result"]["snapshot"]["generation"], 1);
    }
    println!(
        "RECOVERY_RESTART_AUTHORITY old_epoch_grants_rejected=2 epoch_advanced_by_trusted_host=true service_minted_authority=false"
    );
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

fn assert_telemetry_result(
    compiled: &anvl_elaborate::Compilation,
    reading: u8,
    low: u8,
    high: u8,
    valid: bool,
    enabled: bool,
    expected: u8,
) {
    use anvl_runtime::{
        IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue,
        SemanticObservation,
    };
    let byte = |v: u8| RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value: v.into(),
    };
    let input = MachineInput::new(
        [
            byte(reading),
            byte(low),
            byte(high),
            RuntimeValue::Bool(valid),
            RuntimeValue::Bool(enabled),
        ],
        [],
        [],
        MachineLimits::generous(),
    )
    .unwrap();
    let observation = Interpreter::new(&compiled.graph, input.clone())
        .run()
        .semantic_observation();
    assert_eq!(
        observation,
        anvl_ssa::SsaInterpreter::new(&compiled.program, input).run()
    );
    assert_eq!(
        observation,
        SemanticObservation::new(
            true,
            Some(Outcome::Return(byte(expected))),
            None,
            None,
            [],
            [],
            []
        ),
        "main({reading}, {low}, {high}, {valid}, {enabled})"
    );
}

#[test]
fn telemetry_caller_changes_without_an_interface_or_effect_delta() {
    use anvl_runtime::TargetPointerWidth;
    let source = include_str!("../../../examples/telemetry-validation/validator.anvl");
    let original = "\n    reading >= low";
    let replacement = "\n    reading > low";
    let candidate = source.replacen(original, replacement, 1);
    let validation = validate_edit(source, original, replacement, &[]);
    assert_eq!(validation["status"], "accepted", "{validation}");
    assert_eq!(
        validation["candidate"]["content_hash"],
        content_hash(candidate.as_bytes())
    );
    assert_eq!(validation["obligations"], json!([]));
    assert_eq!(validation["interface_before"].as_array().unwrap().len(), 2);
    assert_eq!(
        validation["interface_after"],
        validation["interface_before"]
    );
    assert_eq!(validation["capability_delta"]["added"], json!([]));
    assert_eq!(validation["capability_delta"]["removed"], json!([]));

    for width in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for (text, at_low) in [(source, 0), (candidate.as_str(), 4)] {
            let compiled = anvl_elaborate::compile_source(text.as_bytes(), width).unwrap();
            // Only the enabled, valid reading exactly at the lower bound changes.
            for (reading, valid, expected) in [
                (10, true, at_low),
                (10, false, 1),
                (11, true, 0),
                (9, true, 3),
            ] {
                assert_telemetry_result(&compiled, reading, 10, 20, valid, true, expected);
            }
        }
    }
}

#[test]
fn delivery_telemetry_change_has_checked_stages_and_no_implicit_approval() {
    // Count actual framed bytes for this five-session test workflow, not token proxies.
    let measured = |values: &[Value], authorized: bool| {
        let input = frames(values);
        let mut output = Vec::new();
        if authorized {
            serve_with_authority(
                &mut Cursor::new(&input),
                &mut output,
                ServiceLimits::default(),
                HostAuthority::new("host:test", "owner:test", "anvl-service", 0).unwrap(),
            )
            .unwrap();
        } else {
            serve(
                &mut Cursor::new(&input),
                &mut output,
                ServiceLimits::default(),
            )
            .unwrap();
        }
        println!(
            "DELIVERY_WIRE authorized={authorized} input_bytes={} output_bytes={} input_hash={} output_hash={}",
            input.len(),
            output.len(),
            content_hash(&input),
            content_hash(&output)
        );
        read_frames(&output)
    };
    let run = |values: &[Value]| measured(values, false);
    let run_authorized = |values: &[Value]| measured(values, true);
    // This is a trusted test-host grant, not a claim of authenticating a human.
    // Existing stage helpers are reused; production service semantics are unchanged.
    let context = serde_json::to_value(current_context()).unwrap();
    let uri = "untitled:anvl/delivery-telemetry";
    let source = include_str!("../../../examples/telemetry-validation/validator.anvl");
    let start = source.find(" 3_u8").unwrap();
    let candidate = source.replacen(" 3_u8", " 5_u8", 1);
    let base_hash = content_hash(source.as_bytes());
    let candidate_hash = content_hash(candidate.as_bytes());
    let proposed = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        propose_request(2, &context, uri, 1, &base_hash, start, start + 5, " 5_u8"),
    ]);
    let proposal = proposed[1]["result"]["proposal"].clone();
    assert_eq!(
        proposal["payload"]["edits"][0]["anchor"]["kind"], "semantic",
        "{}",
        proposed[1]
    );
    let validate = json!({
        "jsonrpc":"2.0","id":2,"method":"anvl/patch/validate",
        "params":{"context":context,"snapshot":proposal["bases"][0],"limits":ServiceLimits::default(),"proposal":proposal}
    });
    let validated = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        validate,
        parse_request(3, &context, uri, 1, &base_hash),
        query_request(4, "anvl/analyze", &context, uri, 1, &base_hash),
    ]);
    let validation = validated[1]["result"]["validation"].clone();
    assert_eq!(validation["status"], "accepted", "{}", validated[1]);
    assert_eq!(validation["complete"], true);
    assert_eq!(validation["validator"], "anvl-service:complete-compiler");
    assert_eq!(validation["candidate"]["content_hash"], candidate_hash);
    assert_eq!(validation["capability_delta"]["added"], json!([]));
    assert_eq!(validated[2]["result"]["snapshot"]["generation"], 1);

    let approval = approved_grant(&proposal, &validation);
    assert_eq!(approval["actions"], json!(["document:write"]));
    let apply_params = json!({
        "context":context,"snapshot":proposal["bases"][0],"limits":ServiceLimits::default(),
        "proposal":proposal,"validation":validation,"approval":approval,
        "revocations":[],"current_revocation_epoch":0
    });
    let apply = json!({"jsonrpc":"2.0","id":3,"method":"anvl/patch/apply","params":apply_params});
    let unauthenticated = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        apply.clone(),
        parse_request(4, &context, uri, 1, &base_hash),
    ]);
    assert_eq!(
        unauthenticated[1]["error"]["data"]["code"],
        "authenticated_host_required"
    );
    assert_eq!(
        unauthenticated[2]["result"]["snapshot"]["content_hash"],
        base_hash
    );
    let applied = run_authorized(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        json!({"jsonrpc":"2.0","id":2,"method":"anvl/patch/approval/check","params":apply_params}),
        apply.clone(),
        parse_request(4, &context, uri, 2, &candidate_hash),
        apply,
        parse_request(5, &context, uri, 2, &candidate_hash),
        query_request(6, "anvl/analyze", &context, uri, 2, &candidate_hash),
    ]);
    assert_eq!(applied[1]["result"]["applicable"], true, "{}", applied[1]);
    let application = applied[2]["result"]["application"].clone();
    assert_eq!(application["outcome"], "committed", "{}", applied[2]);
    assert_eq!(application["pre"]["content_hash"], base_hash);
    assert_eq!(application["post"]["content_hash"], candidate_hash);
    assert_eq!(applied[3]["result"]["result"]["build_accepted"], true);
    assert!(applied[4].get("error").is_some());
    assert_eq!(applied[5]["result"]["snapshot"]["generation"], 2);
    let replay = json!({
        "jsonrpc":"2.0","id":2,"method":"anvl/patch/replay",
        "params":{"context":context,"limits":ServiceLimits::default(),"base_source":source,
            "proposal":proposal,"validation":validation,"approval":approval,"application":application}
    });
    let mut substituted = replay.clone();
    substituted["id"] = json!(3);
    substituted["params"]["base_source"] = json!(candidate);
    let replayed = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        replay,
        substituted,
    ]);
    assert_eq!(replayed[1]["result"]["verified"], true, "{}", replayed[1]);
    assert_eq!(replayed[1]["result"]["mutation_performed"], false);
    assert_eq!(replayed[2]["error"]["data"]["code"], "replay_base_mismatch");

    // Execute bytes projected from the committed snapshot, not the proposed text.
    let committed_source = applied[3]["result"]["result"]["elements"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["kind"] == "leaf")
        .map(|e| e["text"].as_str().unwrap())
        .collect::<String>();
    assert_eq!(committed_source, candidate);
    assert_eq!(
        content_hash(committed_source.as_bytes()),
        application["post"]["content_hash"]
    );
    for analysis in [&validated[3], &applied[6]] {
        assert_eq!(
            analysis["result"]["completeness"]["status"], "complete",
            "{analysis}"
        );
        let facts = analysis["result"]["result"]["semantic_facts"]
            .as_array()
            .unwrap();
        assert!(!facts.is_empty());
        let effects = facts
            .iter()
            .filter_map(|f| f.get("effects"))
            .collect::<Vec<_>>();
        assert!(
            !effects.is_empty(),
            "checked expression facts must be present"
        );
        assert!(effects.iter().all(|effects| *effects == &json!([])));
        // Analysis is intentionally not a build-acceptance receipt.
        assert_eq!(analysis["result"]["result"]["build_accepted"], false);
    }
    let mut changed = 0;
    let mut observations = 0;
    use anvl_runtime::TargetPointerWidth;
    for width in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for (text, below_code) in [(source, 3), (committed_source.as_str(), 5)] {
            let compiled = anvl_elaborate::compile_source(text.as_bytes(), width).unwrap();
            for reading in [0, 1, 10, 42, 100, 254, 255] {
                for low in [0, 1, 10, 42, 100, 254, 255] {
                    for high in [0, 1, 10, 42, 100, 254, 255] {
                        for valid in [false, true] {
                            for enabled in [false, true] {
                                let expected = if low > high {
                                    2
                                } else if !valid || !enabled {
                                    1
                                } else if reading < low {
                                    below_code
                                } else if reading > high {
                                    4
                                } else {
                                    0
                                };
                                assert_telemetry_result(
                                    &compiled, reading, low, high, valid, enabled, expected,
                                );
                                observations += 1;
                                if expected == 5 {
                                    changed += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert_eq!(observations, 5488);
    assert!(changed > 0);
    println!(
        "DELIVERY_REVIEW {}",
        json!({"subject":"main::main", "build_accepted":validation["status"] == "accepted", "result_changed":changed > 0,
        "effects_added":[], "effects_removed":[], "blocking_facts":[], "u8_range":null})
    );
    println!(
        "DELIVERY_EXECUTION observations={observations} changed_witnesses={changed} source={candidate_hash}"
    );
}

#[test]
fn delivery_type_invalid_base_cannot_be_rebranded_as_a_sealed_hole() {
    let context = serde_json::to_value(current_context()).unwrap();
    let uri = "untitled:anvl/delivery-invalid";
    let source = "module task; fn main() -> u8 !{} { true }";
    let hash = content_hash(source.as_bytes());
    let start = source.find(" true").unwrap();
    let semantic = propose_request(2, &context, uri, 1, &hash, start, start + 5, " 1_u8");
    let mut syntax = semantic.clone();
    syntax["id"] = json!(3);
    syntax["params"]["edits"][0]["anchor_kind"] = json!("syntax");
    let responses = run(&[
        initialize(&context),
        json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
        open_notification(uri, 1, source),
        semantic,
        syntax,
        parse_request(4, &context, uri, 1, &hash),
    ]);
    assert_eq!(
        responses[1]["error"]["data"]["code"],
        "complete_build_required"
    );
    assert!(responses[2].get("error").is_some(), "{}", responses[2]);
    assert_eq!(responses[3]["result"]["snapshot"]["content_hash"], hash);
    assert_eq!(responses[3]["result"]["snapshot"]["generation"], 1);
}

#[test]
fn delivery_grouping_failure_is_tree_budget_not_invalid_source() {
    use anvl_syntax::{
        LexLimits, ParseError, ParseLimits, SourceText, TreeError, TreeLimit, TreeLimits, lex,
        parse,
    };
    let limits = ServiceLimits::default();
    let context = serde_json::to_value(current_context()).unwrap();
    for groups in 0..=4 {
        let text = format!(
            "module task; fn main() -> u8 !{{}} {{ {}3_u8{} }}",
            "(".repeat(groups),
            ")".repeat(groups)
        );
        let source = SourceText::new(text.as_bytes());
        let lexed = lex(&source, LexLimits::new(limits.max_source_bytes)).unwrap();
        let parse_at = |depth| {
            parse(
                &source,
                &lexed,
                ParseLimits::new(
                    limits.max_operations,
                    limits.max_nodes,
                    limits.max_json_depth,
                    TreeLimits::new(limits.max_source_bytes, limits.max_nodes * 4, depth),
                ),
            )
        };
        // Change only tree depth in this diagnostic control, not grammar/recursion.
        let generous_tree = parse_at(256).unwrap();
        assert!(generous_tree.is_build_accepted());
        let actual_depth = generous_tree.root().green().node_depth();
        let bounded = parse_at(limits.max_json_depth);
        if actual_depth > limits.max_json_depth {
            assert_eq!(
                bounded.unwrap_err(),
                ParseError::Tree(TreeError::LimitExceeded(TreeLimit::OpenNodeDepth))
            );
        } else {
            assert!(bounded.unwrap().is_build_accepted());
        }
        println!(
            "DELIVERY_GROUPING groups={groups} tree_depth={actual_depth} default_budget={}",
            limits.max_json_depth
        );
        if groups == 3 {
            assert!(
                actual_depth > limits.max_json_depth,
                "revisit the recorded diagnosis if tree shape changes"
            );
            let uri = "untitled:anvl/grouped";
            let hash = content_hash(text.as_bytes());
            let mut requested = parse_request(2, &context, uri, 1, &hash);
            requested["params"]["limits"]["max_json_depth"] = json!(256);
            let responses = run(&[
                initialize(&context),
                json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
                open_notification(uri, 1, &text),
                requested,
            ]);
            assert_eq!(responses[1]["error"]["data"]["code"], "parse_failed");
        }
    }
}

#[test]
fn delivery_malformed_and_header_repairs_require_the_ordinary_source_route() {
    let context = serde_json::to_value(current_context()).unwrap();
    let uri = "untitled:anvl/repair-boundary";
    for (source, old, replacement, error) in [
        (
            "module main; fn main() -> u8 !{} { 1_u8 + }",
            " 1_u8 +",
            " 3_u8",
            "complete_syntax_required",
        ),
        (
            "module main; fn main() -> u8 !{panic} { 1_u8 + 2_u8 }",
            " !{panic} { 1_u8 + 2_u8 }",
            " !{} { 3_u8 }",
            "semantic_anchor_missing",
        ),
    ] {
        let start = source.find(old).unwrap();
        let hash = content_hash(source.as_bytes());
        let response = run(&[
            initialize(&context),
            json!({"jsonrpc":"2.0","method":"initialized","params":{}}),
            open_notification(uri, 1, source),
            propose_request(
                2,
                &context,
                uri,
                1,
                &hash,
                start,
                start + old.len(),
                replacement,
            ),
            parse_request(3, &context, uri, 1, &hash),
        ]);
        assert_eq!(
            response[1]["error"]["data"]["code"], error,
            "{}",
            response[1]
        );
        assert_eq!(response[2]["result"]["snapshot"]["content_hash"], hash);
        assert_eq!(response[2]["result"]["snapshot"]["generation"], 1);
        // Read-only candidate checking neither edits the base nor mints approval.
        let candidate = source.replacen(old, replacement, 1);
        assert!(
            anvl_elaborate::compile_source(
                candidate.as_bytes(),
                anvl_runtime::TargetPointerWidth::W32
            )
            .is_ok()
        );
    }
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
    // Equal empty/error transcripts are deterministic but not a successful parse.
    let responses = read_frames(&first);
    assert_eq!(responses.len(), 2);
    assert_eq!(responses[0]["id"], 1);
    assert!(responses[0].get("error").is_none());
    assert_eq!(responses[1]["id"], 2);
    assert_eq!(responses[1]["result"]["result"]["build_accepted"], true);
    assert_eq!(responses[1]["result"]["snapshot"]["version"], 1);
    assert_eq!(responses[1]["result"]["snapshot"]["content_hash"], hash);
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
