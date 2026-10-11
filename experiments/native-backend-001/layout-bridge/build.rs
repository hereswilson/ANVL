//! Requalified reuse of the M1F adapter; frozen campaign inputs stay separate.
use sha2::{Digest, Sha256};
use std::{env, fs, path::PathBuf};

fn replace_once(source: String, old: &str, new: &str) -> String {
    assert_eq!(
        source.matches(old).count(),
        1,
        "changed layout extraction seam"
    );
    source.replacen(old, new, 1)
}

fn main() {
    let package = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let root = package.ancestors().nth(3).unwrap();
    let contract_path = package.join("../p03-layout-contract.json");
    println!("cargo:rerun-if-changed={}", contract_path.display());
    let contract_bytes = fs::read(contract_path).unwrap();
    let contract: serde_json::Value = serde_json::from_slice(&contract_bytes).unwrap();
    let live_path = package.join("../layout-live-inputs.json");
    println!("cargo:rerun-if-changed={}", live_path.display());
    let live: serde_json::Value = serde_json::from_slice(&fs::read(live_path).unwrap()).unwrap();
    let contract_hash: String = Sha256::digest(contract_bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(live["schema"], "anvl-layout-live-inputs/1");
    assert_eq!(live["frozen_contract_sha256"], contract_hash);
    assert_eq!(
        live["origin"]
            .as_object()
            .unwrap()
            .keys()
            .collect::<Vec<_>>(),
        contract["origin"]
            .as_object()
            .unwrap()
            .keys()
            .collect::<Vec<_>>()
    );
    for (base, inputs) in [
        (root, &live["origin"]),
        (package.parent().unwrap(), &live["producer_inputs"]),
    ] {
        for (path, expected) in inputs.as_object().unwrap() {
            let path = base.join(path);
            println!("cargo:rerun-if-changed={}", path.display());
            let actual: String = Sha256::digest(fs::read(path).unwrap())
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            assert_eq!(
                actual,
                expected.as_str().unwrap(),
                "changed live layout input"
            );
        }
    }
    // ponytail: the existing input adapter already builds and independently
    // executes the supported graphs. Replace this bounded hook by a shared API
    // only if a later approved production boundary needs it.
    let source = fs::read_to_string(root.join("crates/anvl-ssa/tests/m1f_adapter.rs")).unwrap();
    let source = replace_once(source, "#![allow(dead_code)]", "");
    let source = replace_once(
        source,
        "pub struct CaseObservations {",
        "pub struct CaseObservations {\n    pub native: Value,",
    );
    let source = replace_once(
        source,
        "Ok(CaseObservations {",
        "Ok(CaseObservations {\n        native: crate::export(&ssa, &adapter.names)?,",
    );
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("adapter.rs"),
        source,
    )
    .unwrap();
}
