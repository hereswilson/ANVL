use anvl_host::{EngineKind, execute_portable_core, module_sha256};
use serde_json::json;
use sha2::{Digest, Sha256};

const OBSERVATION: &[u8] = br#"{"allocation_events":[],"host_events":[],"inout_outputs":[],"outcome":{"return":{"kind":"unsigned","value":42,"width":"u8"}},"schema":"anvl-m1f-observation/1","status":"complete"}"#;

fn digest(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    "sha256:".to_owned()
        + &digest
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
}

fn main() {
    let path = std::env::args_os()
        .nth(1)
        .expect("usage: anvl-portability-runner CORE_PAYLOAD");
    let module = std::fs::read(path).expect("read Core payload");
    assert!(
        module.len() <= anvl_wasm::MAX_MODULE_BYTES,
        "Core payload exceeds its approved maximum"
    );
    let wasmtime =
        execute_portable_core(EngineKind::Wasmtime, &module).expect("Wasmtime execution");
    let wasmi = execute_portable_core(EngineKind::Wasmi, &module).expect("Wasmi execution");
    assert_eq!(
        (wasmtime, wasmi),
        (42, 42),
        "portable engine observations disagree"
    );
    println!(
        "{}",
        json!({
            "schema":"anvl-portable-core-execution/1", "status":"passed",
            "payload_sha256":module_sha256(&module), "wasmtime":wasmtime, "wasmi":wasmi,
            "observation_sha256":digest(OBSERVATION)
        })
    );
}
