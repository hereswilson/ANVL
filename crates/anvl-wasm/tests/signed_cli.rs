//! Run with --profile wasm-package --test signed_cli -- --include-ignored.
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    path::Path,
    process::{Command, Output},
    time::{SystemTime, UNIX_EPOCH},
};

fn success(output: Output) -> Vec<u8> {
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    output.stdout
}

fn record(directory: &Path, role: &str) -> Value {
    serde_json::from_slice(&fs::read(directory.join(role)).unwrap()).unwrap()
}

fn admit(directory: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_anvl-wasm"))
        .arg("admit-component")
        .arg(directory)
        .output()
        .unwrap()
}

fn reject(directory: &Path, manifest: &Value, reason: &str) {
    fs::write(directory.join("manifest.json"), manifest.to_string()).unwrap();
    let output = admit(directory);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(output.stdout.is_empty());
    assert_eq!(
        String::from_utf8(output.stderr).unwrap().trim_end(),
        format!("anvl-wasm: {reason}")
    );
}

#[test]
#[ignore = "the embedded producer must fit the 8 MiB limit, use --profile wasm-package"]
fn signed_component_binds_version_to_profile_export_and_descriptors() {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = env::temp_dir().join(format!("anvl-signed-{}-{nonce}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let signed = root.join("signed");
    let scalar = root.join("scalar");
    for (dir, ty, version, profile) in [
        (&scalar, "u8", "0.1", "core0-component-scalar-test"),
        (&signed, "i64", "0.2", "core0-component-signed-test"),
    ] {
        let source = root.join(format!("{ty}.anvl"));
        fs::write(
            &source,
            format!("module main; fn main(x: {ty}) -> {ty} !{{}} {{ x }}"),
        )
        .unwrap();
        success(
            Command::new(env!("CARGO_BIN_EXE_anvl-wasm"))
                .arg("component")
                .arg(source)
                .arg(dir)
                .args(["--admission-budget", "100000,10000,128"])
                .output()
                .unwrap(),
        );
        let manifest = record(dir, "manifest.json");
        assert_eq!(
            manifest["schema"],
            format!("anvl-m2-component-artifact/{version}")
        );
        assert_eq!(manifest["profile"], profile);
        assert_eq!(
            manifest["component_adapter"],
            format!("anvl-component-adapter/{version}")
        );
        assert_eq!(manifest["imports"], json!([]));
        assert_eq!(manifest["capabilities"], json!([]));
        for (role, kind) in [
            ("target", "target"),
            ("profile", "profile"),
            ("adapter_configuration", "adapter"),
        ] {
            assert_eq!(
                record(dir, role)["schema"],
                format!("anvl-m2-component-{kind}/{version}")
            );
        }
        assert_eq!(record(dir, "profile")["limits"]["host_requests"], 0);
        assert_eq!(
            record(dir, "adapter_configuration")["canonical_abi_subset"],
            format!("synchronous-scalars-records-results/{version}")
        );
        let debug = record(dir, "debug");
        assert!(
            debug["export_name"]
                .as_str()
                .unwrap()
                .ends_with(&format!("/entry@{version}.0"))
        );
        assert_eq!(record(dir, "provenance")["execution_authorized"], false);
        let result: Value = serde_json::from_slice(&success(admit(dir))).unwrap();
        assert_eq!(result["status"], "nested-bytes-and-resources-valid");
        assert_eq!(result["execution_authorized"], false);
    }

    let valid = record(&signed, "manifest.json");
    let old = record(&scalar, "manifest.json");
    let mismatch = "Component profile/version mismatch";
    let mut missing = valid.clone();
    missing["bindings"]
        .as_object_mut()
        .unwrap()
        .remove("source")
        .unwrap();
    let mut results = Vec::new();
    fs::write(signed.join("manifest.json"), missing.to_string()).unwrap();
    results.push(("signed Component binding set mismatch", admit(&signed)));
    let mut provenance = record(&signed, "provenance");
    provenance["execution_authorized"] = json!(true);
    let wit = fs::read_to_string(signed.join("wit")).unwrap();
    assert!(wit.contains("s64"));
    for (role, bytes, reason) in [
        (
            "provenance",
            provenance.to_string().into_bytes(),
            "signed Component provenance mismatch",
        ),
        (
            "wit",
            wit.replace("s64", "u64").into_bytes(),
            "signed Component WIT mismatch",
        ),
    ] {
        let path = signed.join(role);
        let original = fs::read(&path).unwrap();
        let mut rebound = valid.clone();
        rebound["bindings"][role] = json!({
            "sha256": "sha256:".to_owned() + &Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect::<String>(), "bytes": bytes.len()
        });
        fs::write(&path, bytes).unwrap();
        fs::write(signed.join("manifest.json"), rebound.to_string()).unwrap();
        results.push((reason, admit(&signed)));
        fs::write(path, original).unwrap();
    }
    assert!(
        results.iter().all(|(reason, output)| {
            output.status.code() == Some(1)
                && output.stdout.is_empty()
                && String::from_utf8_lossy(&output.stderr).trim_end()
                    == format!("anvl-wasm: {reason}")
        }),
        "{results:?}"
    );
    for field in ["schema", "profile", "component_adapter"] {
        let mut mixed = valid.clone();
        mixed[field] = old[field].clone();
        reject(&signed, &mixed, mismatch);
    }
    let mut downgrade = valid.clone();
    for field in ["schema", "profile", "component_adapter"] {
        downgrade[field] = old[field].clone();
    }
    reject(&signed, &downgrade, mismatch);
    for (field, item) in [
        ("imports", "anvl:test/trace@0.1.0#echo"),
        ("capabilities", "anvl:test/trace@0.1.0"),
        ("optional_features", "simd"),
    ] {
        let mut imported = valid.clone();
        imported[field] = json!([item]);
        reject(
            &signed,
            &imported,
            "signed Component requires empty capabilities, imports and optional features",
        );
    }
    let mut unbound = valid.clone();
    unbound["bindings"]["profile"] = old["bindings"]["profile"].clone();
    reject(
        &signed,
        &unbound,
        "signed Component binding mismatch: profile",
    );

    // Swap each role with its matching binding to rule out a stale-hash rejection.
    for role in ["target", "profile", "adapter_configuration", "wit", "debug"] {
        let path = signed.join(role);
        let original = fs::read(&path).unwrap();
        fs::copy(scalar.join(role), &path).unwrap();
        let mut mixed = valid.clone();
        mixed["bindings"][role] = old["bindings"][role].clone();
        reject(&signed, &mixed, mismatch);
        fs::write(path, original).unwrap();
    }
    fs::write(signed.join("manifest.json"), valid.to_string()).unwrap();
    success(admit(&signed));
    fs::remove_dir_all(root).unwrap();
}
