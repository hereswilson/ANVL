//! Bounded reuse of immutable experiment/test helpers, not a production API.
use sha2::{Digest, Sha256};
use std::{env, fs, path::PathBuf};

const P03: &str = "experiments/native-backend-001/bridge/src/bin/p03.rs";

fn replace_once(text: String, old: &str, new: &str) -> String {
    assert_eq!(
        text.matches(old).count(),
        1,
        "changed extraction seam: {old}"
    );
    text.replacen(old, new, 1)
}

fn between<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
    assert_eq!(text.matches(start).count(), 1);
    assert_eq!(text.matches(end).count(), 1);
    let start = text.find(start).unwrap();
    let end = text.find(end).unwrap();
    assert!(start < end);
    &text[start..end]
}

fn main() {
    let package = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let root = package.ancestors().nth(3).unwrap();
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let contract_path = package.join("../p03-host-contract.json");
    println!("cargo:rerun-if-changed={}", contract_path.display());
    let contract: serde_json::Value =
        serde_json::from_slice(&fs::read(contract_path).unwrap()).unwrap();
    let live_path = package.join("../host-live-inputs.json");
    println!("cargo:rerun-if-changed={}", live_path.display());
    let live: serde_json::Value = serde_json::from_slice(&fs::read(live_path).unwrap()).unwrap();
    assert_eq!(live["schema"], "anvl-host-live-inputs/1");
    assert_eq!(
        live["origin"]
            .as_object()
            .unwrap()
            .keys()
            .collect::<Vec<_>>(),
        contract["fixture_origin"]
            .as_object()
            .unwrap()
            .keys()
            .collect::<Vec<_>>()
    );
    for (path, expected) in live["origin"].as_object().unwrap() {
        // Reviewed live fixture/model pins do not replace the frozen campaign inputs.
        if path == P03 {
            assert_eq!(
                contract["fixture_origin"][P03],
                "5a555a9ea172b3caa020b817abfdad84b435d8da3bb802ce6cecd07ac5a71437"
            );
            assert_eq!(
                expected.as_str().unwrap(),
                "f3486319bf143485b14b4ff2500f4e0fe26eb6ca8f15be4d384520c32e9dd0a7",
                "unreviewed P03 reader change"
            );
        } else if path != "crates/anvl-wasm/tests/component_host.rs"
            && path != "semantics/independent/m1f_model.py"
        {
            assert_eq!(
                expected, &contract["fixture_origin"][path],
                "unreviewed origin change"
            );
        }
        let path = root.join(path);
        println!("cargo:rerun-if-changed={}", path.display());
        let actual: String = Sha256::digest(fs::read(path).unwrap())
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(
            actual,
            expected.as_str().unwrap(),
            "live host input changed"
        );
    }
    let builder =
        fs::read_to_string(root.join("crates/anvl-wasm/tests/component_host.rs")).unwrap();
    // The only reviewed component_host.rs change is the definition-domain migration.
    // Reversing that exact single delta must reproduce the frozen input hash.
    let historical = replace_once(builder.clone(), "\"definition-v2\"", "\"definition-v1\"");
    let historical_hash: String = Sha256::digest(historical.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(
        historical_hash,
        contract["fixture_origin"]["crates/anvl-wasm/tests/component_host.rs"]
    );
    let builder = between(
        &builder,
        "use anvl_runtime::{",
        "\n#[test]\nfn actual_host_calls",
    );
    fs::write(
        out.join("fixture.rs"),
        replace_once(builder.to_owned(), "fn fixture(", "pub(super) fn fixture("),
    )
    .unwrap();

    // ponytail: hash-guarded extraction avoids changing historical producers.
    // If this outgrows this bounded probe, replace it with an approved shared API.
    let source = fs::read_to_string(root.join(P03)).unwrap();
    let mut helpers = between(&source, "fn scalar_type(", "\nfn run_request(").to_owned();
    helpers = replace_once(helpers, "fn export(", "pub(super) fn export(");
    helpers = replace_once(
        helpers,
        "*effect != Effect::Panic",
        "!matches!(*effect, Effect::Panic | Effect::Io)",
    );
    helpers = replace_once(
        helpers,
        "_ => return Err(\"unsupported P03 graph operation\".into()),",
        r#"SemanticOp::HostCall { capability, operation, arguments }
            if capability.as_ref() == "anvl:test/trace@0.1.0" && operation.as_ref() == "echo"
                && arguments.len() == 1
                && compiled.graph.nodes()[arguments[0].get() as usize].facts().canonical_type()
                    == &CanonicalType::Primitive(PrimitiveType::U8) => (),
        _ => return Err("unsupported host graph operation/interface".into()),"#,
    );
    helpers = replace_once(
        helpers,
        "_ => return Err(\"unsupported P03 SSA operation\".into()),",
        r#"
        Operation::HostCall { capability, operation, arguments, result_type, effect }
            if capability.as_ref() == "anvl:test/trace@0.1.0" && operation.as_ref() == "echo"
                && arguments.len() == 1 && ssa_type(result_type)? == "u8" && *effect == Effect::Io => {
            json!({"kind":"host_call","capability":capability,"operation":operation,
                   "arguments":ids(arguments),"result_type":"u8","effect":"io"})
        }
        _ => return Err("unsupported host SSA operation".into()),"#,
    );
    helpers = replace_once(helpers, "anvl-native-calls-ssa/1", "anvl-native-host-ssa/1");
    let imports = between(&source, "use anvl_runtime::{", "\nfn hash(");
    fs::write(out.join("export.rs"), format!("{imports}\n{helpers}")).unwrap();
}
