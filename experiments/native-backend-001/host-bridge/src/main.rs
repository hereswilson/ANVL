#![forbid(unsafe_code)]
//! Frozen graph-only host export. Never claims source host syntax.
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};

#[path = "../../../../crates/anvl-wasm/tests/common/mod.rs"]
mod common;
#[allow(unused_imports, dead_code)]
mod fixtures {
    include!(concat!(env!("OUT_DIR"), "/fixture.rs"));
}
#[allow(unused_imports)]
mod exporter {
    use super::common;
    pub(super) struct Compilation {
        pub graph: anvl_runtime::ExecutableGraph,
        pub program: anvl_ssa::VerifiedProgram,
    }
    include!(concat!(env!("OUT_DIR"), "/export.rs"));
}
use anvl_runtime::{
    HostResponse, HostTranscriptEntry, IntegerWidth, Interpreter, MachineInput, MachineLimits,
    RuntimeValue, TargetPointerWidth,
};
use anvl_ssa::SsaInterpreter;
use anvl_type::PrimitiveType;

fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn contract() -> Value {
    serde_json::from_str(include_str!("../../p03-host-contract.json")).unwrap()
}

fn byte(value: u64) -> RuntimeValue {
    RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value: value.into(),
    }
}

fn run_request(request: &Value) -> Result<Value, String> {
    let object = request.as_object().ok_or("host request object")?;
    let fields = ["schema", "id", "target_width", "inputs", "inputs_sha256"];
    if object.len() != fields.len()
        || fields.iter().any(|k| !object.contains_key(*k))
        || request["schema"] != "anvl-native-host-request/1"
    {
        return Err("closed host request schema".into());
    }
    let frozen = contract();
    let case = frozen["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == request["id"])
        .ok_or("unregistered host fixture")?;
    let target = match request["target_width"].as_u64() {
        Some(32) => TargetPointerWidth::W32,
        Some(64) => TargetPointerWidth::W64,
        _ => return Err("unsupported host source width".into()),
    };
    let inputs = request["inputs"].as_array().ok_or("host input array")?;
    if inputs.is_empty()
        || inputs.len() > 256
        || request["inputs_sha256"] != hash(&serde_json::to_vec(inputs).unwrap())
        || inputs.iter().any(|v| v.as_u64().is_none_or(|n| n > 255))
    {
        return Err("host input type/count/digest".into());
    }
    let requests = case["requests"].as_u64().unwrap() as usize;
    let (graph, program) = fixtures::fixture(
        target,
        case["panic"].as_bool().unwrap(),
        case["nested"].as_bool().unwrap(),
        requests,
        "anvl:test/trace@0.1.0",
        "echo",
        PrimitiveType::U8,
    );
    let compiled = exporter::Compilation { graph, program };
    let (ssa, mut program, ordinals) = exporter::export(&compiled)?;
    program["id"] = request["id"].clone();
    let mut observations = Vec::new();
    for (ordinal, argument) in inputs.iter().enumerate() {
        let argument = argument.as_u64().unwrap();
        let host = (0..requests)
            .map(|n| {
                let value = if n == 0 { argument } else { n as u64 };
                HostTranscriptEntry::new(
                    n as u64,
                    "anvl:test/trace@0.1.0",
                    "echo",
                    [byte(value)],
                    HostResponse::Value(byte(value)),
                )
            })
            .collect::<Vec<_>>();
        let host_input = host.iter().map(|entry| {
            let r = entry.request();
            let HostResponse::Value(RuntimeValue::Unsigned { value, .. }) = entry.response() else { unreachable!() };
            json!({"ordinal":r.ordinal(),"capability":r.capability(),"operation":r.operation(),"arguments":[{"type":"u8","value":value}],"response":{"type":"u8","value":value}})
        }).collect::<Vec<_>>();
        let limits = MachineLimits::generous()
            .with_transitions(8192)
            .with_frames(16)
            .with_continuations(4096)
            .with_locals(4096)
            .with_heap_objects(0)
            .with_value_bytes(262144)
            .with_value_elements(4096)
            .with_trace_events(129)
            .with_allocator_requests(0)
            .with_host_requests(129)
            .with_report_frames(256);
        let input =
            MachineInput::new([byte(argument)], [], host, limits).map_err(|e| format!("{e:?}"))?;
        let primary = Interpreter::new(&compiled.graph, input.clone())
            .run()
            .semantic_observation();
        let checked = SsaInterpreter::new(&compiled.program, input).run();
        if !primary.complete() || primary != checked {
            return Err(format!(
                "incomplete graph/SSA host observation {ordinal}: primary={primary:?}; SSA={checked:?}"
            ));
        }
        let id = request["id"].as_str().unwrap();
        observations.push(json!({"ordinal":ordinal,"argument":argument,"host":host_input,"primary":common::observation(id,&primary),"ssa":common::observation(id,&checked)}));
    }
    Ok(
        json!({"schema":"anvl-native-host-response/1","id":request["id"],"target_width":target.bits(),"inputs_sha256":request["inputs_sha256"],
        "fixture_sha256":hash(&serde_json::to_vec(&json!({"ssa":ssa,"program":program,"ordinal_maps":ordinals})).unwrap()),
        "ssa_sha256":hash(&serde_json::to_vec(&ssa).unwrap()),"ssa":ssa,"program":program,"ordinal_maps":ordinals,"observations":observations}),
    )
}

fn main() {
    let output = (|| {
        let mut bytes = Vec::new();
        std::io::stdin()
            .take(1048577)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        if bytes.len() > 1048576 {
            return Err("host request byte limit".into());
        }
        run_request(&serde_json::from_slice(&bytes).map_err(|e| e.to_string())?)
    })();
    let (output, code) = match output {
        Ok(value) => (value, 0),
        Err(error) => (
            json!({"schema":"anvl-native-host-error/1","error":error}),
            2,
        ),
    };
    if serde_json::to_writer(std::io::stdout().lock(), &output).is_err()
        || std::io::stdout().write_all(b"\n").is_err()
    {
        std::process::exit(2);
    }
    std::process::exit(code);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn host_export_rejects_unapproved_graph_interfaces() {
        for (capability, operation, ty) in [
            ("clock", "echo", PrimitiveType::U8),
            ("anvl:test/trace@0.2.0", "echo", PrimitiveType::U8),
            ("anvl:test/trace@0.1.0", "write", PrimitiveType::U8),
            ("anvl:test/trace@0.1.0", "echo", PrimitiveType::Bool),
        ] {
            let (graph, program) = fixtures::fixture(
                TargetPointerWidth::W32,
                false,
                false,
                1,
                capability,
                operation,
                ty,
            );
            assert!(
                exporter::export(&exporter::Compilation { graph, program }).is_err(),
                "accepted unapproved {capability}/{operation}/{ty:?}"
            );
        }
    }

    fn request(case: &Value, width: u16) -> Value {
        json!({"schema":"anvl-native-host-request/1","id":case["id"],"target_width":width,
               "inputs":case["inputs"],"inputs_sha256":hash(&serde_json::to_vec(&case["inputs"]).unwrap())})
    }

    #[test]
    fn frozen_graph_host_exports_preserve_calls_effects_and_request_boundaries() {
        let mut count = 0;
        for case in contract()["cases"].as_array().unwrap() {
            for width in [32, 64] {
                let sent = request(case, width);
                let output = run_request(&sent).expect("actual host graph and SSA must export");
                assert_eq!(output["schema"], "anvl-native-host-response/1");
                assert_eq!(output["ssa"]["schema"], "anvl-native-host-ssa/1");
                assert_eq!(output["ssa"]["target_width"], width);
                assert_eq!(
                    output,
                    run_request(&sent).unwrap(),
                    "deterministic complete replay"
                );
                let requests = case["requests"].as_u64().unwrap() as usize;
                let host_ops = output["ssa"]["functions"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .flat_map(|f| f["blocks"].as_array().unwrap())
                    .flat_map(|b| b["instructions"].as_array().unwrap())
                    .filter(|i| i["operation"]["kind"] == "host_call")
                    .count();
                assert_eq!(
                    host_ops,
                    requests + 1 + usize::from(case["panic"].as_bool().unwrap())
                );
                for row in output["observations"].as_array().unwrap() {
                    assert_eq!(row["primary"], row["ssa"]);
                    assert_eq!(row["ssa"]["status"], "complete");
                    assert_eq!(
                        row["ssa"]["host_events"].as_array().unwrap().len(),
                        requests
                    );
                    assert_eq!(row["ssa"]["inout_outputs"][0]["value"], requests - 1);
                    count += 1;
                }
            }
        }
        assert_eq!(count, 2052);
    }

    #[test]
    fn host_export_rejects_unregistered_and_malformed_requests() {
        let good = request(&contract()["cases"][0], 32);
        for (key, value) in [
            ("schema", json!("unknown")),
            ("id", json!("other")),
            ("target_width", json!(16)),
            ("target_width", json!(true)),
            ("inputs_sha256", json!("wrong")),
            ("extra", json!(0)),
        ] {
            let mut bad = good.clone();
            bad[key] = value;
            assert!(run_request(&bad).is_err(), "accepted {key}");
        }
        for inputs in [
            json!([]),
            json!([true]),
            json!([256]),
            json!([-1]),
            json!([[1]]),
            json!(vec![0; 257]),
        ] {
            let mut bad = good.clone();
            bad["inputs"] = inputs;
            bad["inputs_sha256"] = json!(hash(&serde_json::to_vec(&bad["inputs"]).unwrap()));
            assert!(run_request(&bad).is_err());
        }
    }
}
