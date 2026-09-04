use anvl_host::{
    AUDIENCE, Control, EngineKind, Failure, Grant, ISSUER, Invocation, POLICY, SCOPE,
    execute_worker, module_sha256,
};
use serde_json::Value;

fn scalar(value: &Value) -> i64 {
    value["value"].as_u64().expect("bounded unsigned scalar") as i64
}

#[test]
#[ignore = "run by the M2-005 experiment with ANVL_HOST_CORPUS"]
fn compiler_emitted_primary_ssa_corpus_agrees_with_both_engines() {
    let path = std::env::var_os("ANVL_HOST_CORPUS").expect("ANVL_HOST_CORPUS");
    let rows: Vec<Value> = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let mut completed = 0;
    let mut exhausted = 0;
    for row in rows
        .iter()
        .filter(|row| row["program"]["target_width"] == 32)
    {
        let bytes = row["core"]["wasm"]
            .as_array()
            .unwrap()
            .iter()
            .map(|byte| byte.as_u64().unwrap() as u8)
            .collect::<Vec<_>>();
        let argument = scalar(&row["program"]["arguments"][0]);
        let invocation = Invocation {
            id: row["id"].as_str().unwrap().to_owned(),
            arguments: vec![argument],
            inout_offset: row["core"]["inout_offset"].as_u64().unwrap() as u32,
            inout_count: row["core"]["inout_count"].as_u64().unwrap() as usize,
            now: 15,
            grant: Grant {
                schema: "anvl-capability-grant/0.1".into(),
                id: format!("grant-{}", row["id"].as_str().unwrap()),
                issuer: ISSUER.into(),
                subject_sha256: module_sha256(&bytes),
                audience: AUDIENCE.into(),
                resource: anvl_wasm::TRACE_CAPABILITY.into(),
                action: anvl_wasm::TRACE_OPERATION.into(),
                scope: SCOPE.into(),
                policy: POLICY.into(),
                not_before: 10,
                not_after: 20,
                lineage: format!("lineage-{}", row["id"].as_str().unwrap()),
                generation: 1,
            },
            module: bytes,
            revocations: vec![],
        };
        let expected_trace = row["expected"]["host_events"]
            .as_array()
            .unwrap()
            .iter()
            .map(|event| scalar(&event["response"]) as u8)
            .collect::<Vec<_>>();
        for engine in [EngineKind::Wasmtime, EngineKind::Wasmi] {
            let control = Control::default();
            if let Some(encoded) = row["core"]["encoded"].as_str() {
                let result = execute_worker(engine, &invocation, control)
                    .unwrap_or_else(|failure| panic!("{} {engine:?}: {failure:?}", invocation.id));
                let expected_inout = row["expected"]["inout_outputs"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(scalar)
                    .collect::<Vec<_>>();
                assert_eq!(
                    (result.encoded, result.inout, result.trace),
                    (
                        encoded.parse().unwrap(),
                        expected_inout,
                        expected_trace.clone()
                    ),
                    "{} {engine:?}",
                    invocation.id
                );
                completed += 1;
            } else {
                assert_eq!(
                    execute_worker(engine, &invocation, control.clone()),
                    Err(Failure::ResourceExhausted),
                    "{} {engine:?}",
                    invocation.id
                );
                assert_eq!(
                    control.trace(),
                    expected_trace[..128],
                    "{} {engine:?}",
                    invocation.id
                );
                exhausted += 1;
            }
        }
    }
    assert_eq!((completed, exhausted), (1026, 2));
}
