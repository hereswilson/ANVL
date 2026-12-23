#![forbid(unsafe_code)]

use anvl_elaborate::compile_source_with_admission;
use anvl_runtime::{Interpreter, MachineInput, MachineLimits, TargetPointerWidth};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_spec::{EDITION, SEMANTIC_CONFIGURATION_HASH, SPECIFICATION_GRAPH_HASH};
use anvl_ssa::SsaInterpreter;
use anvl_wasm::{ComponentResources, OBSERVATION_ENCODING, admit_component, emit, emit_component};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{env, fs, io::Read, path::Path, process::ExitCode};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("anvl-wasm: {error}");
            ExitCode::FAILURE
        }
    }
}

fn read(path: &Path, limit: usize) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    fs::File::open(path)
        .and_then(|file| file.take(limit as u64 + 1).read_to_end(&mut bytes))
        .map_err(|e| e.to_string())?;
    if bytes.len() > limit {
        return Err(format!("input exceeds {limit} bytes: {}", path.display()));
    }
    Ok(bytes)
}

fn digest(bytes: &[u8]) -> String {
    "sha256:".to_owned()
        + &Sha256::digest(bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
}
fn encode(value: serde_json::Value) -> Vec<u8> {
    value.to_string().into_bytes()
}

fn run() -> Result<(), String> {
    let args = env::args_os().skip(1).take(6).collect::<Vec<_>>();
    if args.len() == 2 && args[0] == "admit-component" {
        return admit_component_directory(Path::new(&args[1]));
    }
    if args.len() != 5
        || !matches!(args[0].to_str(), Some("build" | "observe" | "component"))
        || args[3] != "--admission-budget"
    {
        return Err(usage());
    }
    let parts = args[4]
        .to_str()
        .ok_or_else(usage)?
        .splitn(4, ',')
        .collect::<Vec<_>>();
    if parts.len() != 3 {
        return Err(usage());
    }
    let mut requested = [0_usize; 3];
    for (limit, text) in requested.iter_mut().zip(parts) {
        if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(usage());
        }
        *limit = text.parse().map_err(|_| usage())?;
    }
    let mut budget = AdmissionBudget::new(
        AdmissionLimits::new(requested[0], requested[1], requested[2]).ok_or_else(usage)?,
    );
    let source = read(Path::new(&args[1]), 65_536)?;
    let compiled = compile_source_with_admission(&source, TargetPointerWidth::W32, &mut budget)
        .map_err(|error| format!("source admission failed: {error:?}"))?;
    if args[0] == "component" {
        return build_component_directory(source, &compiled, Path::new(&args[2]), requested);
    }
    let artifact = emit(&compiled.program)?;
    if args[0] == "observe" {
        let encoded = args[2]
            .to_str()
            .ok_or("invalid observation")?
            .parse::<i64>()
            .map_err(|e| e.to_string())?;
        let input = MachineInput::from_typed(
            vec![],
            [],
            [],
            MachineLimits::generous(),
            compiled
                .program
                .nominal_context()
                .ok_or("missing checked context")?,
            compiled.program.entry(),
            TargetPointerWidth::W32,
            &mut budget,
        )
        .map_err(|e| format!("{e:?}"))?;
        let lowered = SsaInterpreter::new_with_admitted_input(&compiled.program, input.clone())
            .map_err(|e| format!("{e:?}"))?
            .run_with_typed_output(&mut budget)
            .map_err(|e| match e {
                anvl_ssa::TypedExecutionError::BeforeExecution(reason) => {
                    format!("SSA admission failed: {reason:?}")
                }
                anvl_ssa::TypedExecutionError::AfterExecution(failure) => {
                    format!("SSA post-execution validation failed: {:?}", failure.reason)
                }
            })?
            .into_output();
        let reference = Interpreter::new_with_admitted_input(&compiled.graph, input)
            .map_err(|e| format!("{e:?}"))?
            .run()
            .into_semantic_observation()
            .validate_structure(
                compiled
                    .program
                    .nominal_context()
                    .ok_or("missing checked context")?,
                compiled.program.entry(),
                TargetPointerWidth::W32,
                &mut budget,
            )
            .map_err(|failure| {
                format!(
                    "reference post-execution validation failed: {:?}",
                    failure.reason
                )
            })?;
        let recover = |output| match output {
            anvl_runtime::StructurallyValidatedOutput::Complete(typed) => typed.into_observation(),
            anvl_runtime::StructurallyValidatedOutput::Stopped(observation) => observation,
        };
        let reference = recover(reference);
        if reference != recover(lowered) || reference != artifact.decode(encoded)? {
            return Err("reference/SSA/Wasm observations disagree".into());
        }
        println!("complete observation agrees");
        return Ok(());
    }
    // Exact build inputs are embedded, not rediscovered from a caller's directory.
    // The SSA/debug records are compiler-private inspection snapshots, not reloadable IR.
    let producer = read(&env::current_exe().map_err(|e| e.to_string())?, 8_388_608)?;
    let mut blobs = std::collections::BTreeMap::<&str, Vec<u8>>::new();
    blobs.insert("source", source);
    blobs.insert(
        "semantic_graph",
        compiled
            .semantic
            .inspection_json()
            .map_err(|e| format!("{e:?}"))?
            .into_bytes(),
    );
    blobs.insert(
        "interface",
        compiled
            .interface
            .inspection_json()
            .map_err(|e| format!("{e:?}"))?
            .into_bytes(),
    );
    blobs.insert(
        "core_ssa",
        format!("anvl-private-ssa-inspection/1\n{:#?}", compiled.program).into_bytes(),
    );
    blobs.insert(
        "dependency_lock",
        include_bytes!("../../../Cargo.lock").to_vec(),
    );
    blobs.insert(
        "target",
        include_bytes!("../../../examples/m2-core.target.json").to_vec(),
    );
    blobs.insert(
        "profile",
        include_bytes!("../../../examples/m2-core.profile.json").to_vec(),
    );
    blobs.insert("compiler_configuration", encode(json!({"schema":"anvl-private-wasm-config/1", "pointer_width":32, "admission_budget":{"nodes":requested[0],"instantiations":requested[1],"depth":requested[2]}, "observation_encoding":OBSERVATION_ENCODING, "encoder":"wasm-encoder=0.259.0", "validator":"wasmparser=0.259.0", "wasm_features":"WASM1", "configuration":SEMANTIC_CONFIGURATION_HASH, "specification_graph":SPECIFICATION_GRAPH_HASH})));
    blobs.insert("environment", encode(json!({"schema":"anvl-private-build-environment/1", "source_semantic_environment_inputs":[], "codegen_environment_inputs":[], "hermetic_producer_build_claim":false})));
    blobs.insert("debug", encode(json!({"schema":"anvl-private-wasm-debug/1", "encoding":OBSERVATION_ENCODING, "panic_sites":artifact.panic_sites().iter().map(|p| format!("{p:?}")).collect::<Vec<_>>(), "source_positions":"semantic_graph.provenance"})));
    blobs.insert("provenance", encode(json!({"schema":"anvl-private-wasm-provenance/1", "producer":digest(&producer), "source":digest(&blobs["source"]), "payload":digest(artifact.bytes()), "dependency_lock":digest(&blobs["dependency_lock"]), "stages":["parse", "resolve", "type-check", "materialize", "elaborate", "verify-ssa", "emit-core-wasm", "independent-validate"], "authenticated":false, "execution_authorized":false})));
    blobs.insert("producer", producer);
    blobs.insert("payload", artifact.bytes().to_vec());
    if blobs.iter().any(|(role, b)| {
        b.len()
            > if *role == "producer" {
                8_388_608
            } else {
                4_194_304
            }
    }) || blobs.values().map(Vec::len).sum::<usize>() > 16_777_216
    {
        return Err("artifact input budgets exceeded".into());
    }
    let bindings = blobs
        .iter()
        .map(|(role, bytes)| {
            (
                (*role).to_owned(),
                json!({"sha256":digest(bytes), "bytes":bytes.len()}),
            )
        })
        .collect::<serde_json::Map<_, _>>();
    let manifest = encode(
        json!({"schema":"anvl-m2-artifact/0.1", "edition":EDITION, "projection":"restricted-core", "specification_graph_hash":SPECIFICATION_GRAPH_HASH, "semantic_configuration_hash":SEMANTIC_CONFIGURATION_HASH, "target":"wasm32-core1-experimental", "profile":"core0-wasm-no-capabilities", "pointer_width":32, "producer":{"name":"anvl-stage0", "version":env!("CARGO_PKG_VERSION")}, "capabilities":[], "imports":[], "optional_features":[], "bindings":bindings, "predecessor":null, "rollback":null}),
    );
    let directory = Path::new(&args[2]);
    fs::create_dir(directory).map_err(|e| format!("output directory must be new: {e}"))?;
    for (role, bytes) in blobs {
        fs::write(directory.join(role), bytes)
            .map_err(|e| format!("incomplete artifact directory (no manifest): {e}"))?;
    }
    // Manifest is the completion marker; existing output directories are never overwritten.
    fs::write(directory.join("manifest.json"), manifest)
        .map_err(|e| format!("cannot finish artifact: {e}"))?;
    println!(
        "validated experimental Core Wasm: {} bytes; execution not authorized",
        artifact.bytes().len()
    );
    Ok(())
}

fn usage() -> String {
    "usage: anvl-wasm build FILE.anvl NEW_OUTPUT_DIRECTORY --admission-budget NODES,INSTANTIATIONS,DEPTH | component FILE.anvl NEW_OUTPUT_DIRECTORY --admission-budget NODES,INSTANTIATIONS,DEPTH | observe FILE.anvl ENCODED_I64 --admission-budget NODES,INSTANTIATIONS,DEPTH | admit-component ARTIFACT_DIRECTORY (budget values must be positive)".into()
}

#[derive(Clone, Copy)]
struct ComponentFormat {
    version: &'static str,
    profile: &'static str,
    adapter: &'static str,
}

const SCALAR: ComponentFormat = ComponentFormat {
    version: "0.1",
    profile: "core0-component-scalar-test",
    adapter: "anvl-component-adapter/0.1",
};
const SIGNED: ComponentFormat = ComponentFormat {
    version: "0.2",
    profile: "core0-component-signed-test",
    adapter: "anvl-component-adapter/0.2",
};
const MISMATCH: &str = "Component profile/version mismatch";

impl ComponentFormat {
    fn schema(self, kind: &str) -> String {
        format!("anvl-m2-component-{kind}/{}", self.version)
    }
}

fn component_descriptors(format: ComponentFormat) -> [(&'static str, Vec<u8>); 3] {
    let target = encode(json!({
        "schema":format.schema("target"), "name":"wasm32-component-sync-experimental",
        "architecture":"wasm32", "pointer_width":32, "endianness":"little",
        "operating_system":"none", "environment":"freestanding", "object_format":"wasm-component",
        "core_version":"1.0", "optional_features":[], "atomic_widths":[],
        "calling_convention":format.adapter, "portability_tier":"experimental"
    }));
    let profile = encode(json!({
        "schema":format.schema("profile"), "name":format.profile,
        "edition":EDITION, "projection":"component", "capabilities":[], "imports":[],
        "optional_features":[], "limits":{
            "component_bytes":1048576, "core_functions":256, "function_locals":4096,
            "function_operators":100000, "control_depth":64, "operand_stack":4096,
            "memory_pages":2, "core_instances":4, "tables":0, "handles":0,
            "fuel":1000000, "deadline_ms":1000, "host_requests":0, "host_trace_bytes":0
        },
        "required_enforcement":["independent-validation","structural-limits","fuel","deadline","cancellation","revocation","trap-containment"],
        "component_adapter":format.adapter, "wasi":null,
        "guest_memory_growth":false, "reentrant":false, "asynchronous":false
    }));
    let adapter_configuration = encode(json!({
        "schema":format.schema("adapter"), "name":format.adapter,
        "canonical_abi_revision":"7c676115e93cd7d54c1732d95c54c6a3de7c5ae0",
        "canonical_abi_subset":format!("synchronous-scalars-records-results/{}", format.version),
        "digest_word_order":"little-endian-u64",
        "updates":"parameter-order-on-normal-and-anvl-panic",
        "wasm_tools":{"version":"1.258.0","sha256":"sha256:c04da4981b66aa92f56d71a5f033f86265273b42f27724fb5a3c3638306fe991"},
        "wasmtime":{"version":"48.0.1","windows_sha256":"sha256:330d446f804341e3c3614c871b928ddb2813a37c37f78039ad10de87c16138c4","linux_sha256":"sha256:5a61e28214e31c2a52154103407bae5265a36732b3af502609e5ffe19f249463"},
        "wasi":null
    }));
    [
        ("target", target),
        ("profile", profile),
        ("adapter_configuration", adapter_configuration),
    ]
}

fn component_configuration(requested: [usize; 3]) -> Vec<u8> {
    encode(json!({
        "schema":"anvl-private-component-config/1", "pointer_width":32,
        "admission_budget":{"nodes":requested[0],"instantiations":requested[1],"depth":requested[2]},
        "encoder":"wasm-encoder=0.259.0", "validator":"wasmparser=0.259.0",
        "wasm_features":"WASM1|COMPONENT_MODEL", "configuration":SEMANTIC_CONFIGURATION_HASH,
        "specification_graph":SPECIFICATION_GRAPH_HASH
    }))
}

fn component_environment() -> Vec<u8> {
    encode(json!({
        "schema":"anvl-private-build-environment/1", "source_semantic_environment_inputs":[],
        "codegen_environment_inputs":[], "hermetic_producer_build_claim":false
    }))
}

fn component_provenance(hash: impl Fn(&str) -> String) -> Vec<u8> {
    encode(json!({
        "schema":"anvl-private-component-provenance/1", "producer":hash("producer"),
        "source":hash("source"), "payload":hash("payload"),
        "semantic_core":hash("semantic_core"), "adapter":hash("adapter"),
        "wit":hash("wit"), "dependency_lock":hash("dependency_lock"),
        "stages":["parse","resolve","type-check","materialize","elaborate","verify-ssa","emit-core-wasm","emit-component-adapter","independent-nested-admission"],
        "authenticated":false, "execution_authorized":false
    }))
}

fn build_component_directory(
    source: Vec<u8>,
    compiled: &anvl_elaborate::Compilation,
    directory: &Path,
    requested: [usize; 3],
) -> Result<(), String> {
    let artifact = emit_component(&compiled.program)?;
    let format = if artifact.core().signed_profile() {
        if artifact.core().requires_trace() || artifact.core().inout_count() != 0 {
            return Err("signed Component cannot import trace or update parameters".into());
        }
        SIGNED
    } else {
        SCALAR
    };
    let package = format!("anvl:artifact-h{}", compiled.program.entry().digest());
    if artifact.export_name() != format!("{package}/entry@{}.0", format.version)
        || !artifact
            .wit()
            .starts_with(&format!("package {package}@{}.0;\n", format.version))
    {
        return Err(MISMATCH.into());
    }
    let producer = read(&env::current_exe().map_err(|e| e.to_string())?, 8_388_608)?;
    let resources = artifact.resources();
    let mut blobs = std::collections::BTreeMap::<&str, Vec<u8>>::new();
    blobs.insert("source", source);
    blobs.insert(
        "semantic_graph",
        compiled
            .semantic
            .inspection_json()
            .map_err(|e| format!("{e:?}"))?
            .into_bytes(),
    );
    blobs.insert(
        "interface",
        compiled
            .interface
            .inspection_json()
            .map_err(|e| format!("{e:?}"))?
            .into_bytes(),
    );
    blobs.insert(
        "core_ssa",
        format!("anvl-private-ssa-inspection/1\n{:#?}", compiled.program).into_bytes(),
    );
    blobs.extend(component_descriptors(format));
    blobs.insert(
        "dependency_lock",
        include_bytes!("../../../Cargo.lock").to_vec(),
    );
    blobs.insert("compiler_configuration", component_configuration(requested));
    blobs.insert("environment", component_environment());
    blobs.insert("debug", encode(json!({
        "schema":"anvl-private-component-debug/1", "export_name":artifact.export_name(),
        "panic_sites":artifact.core().panic_sites().iter().map(|site| format!("{site:?}")).collect::<Vec<_>>(),
        "source_positions":"semantic_graph.provenance", "nested_core_modules":resources.core_modules,
        "nested_start_functions":resources.start_functions
    })));
    blobs.insert("producer", producer);
    blobs.insert("semantic_core", artifact.core().bytes().to_vec());
    blobs.insert("wit", artifact.wit().as_bytes().to_vec());
    blobs.insert("adapter", artifact.adapter().to_vec());
    blobs.insert("payload", artifact.bytes().to_vec());
    let provenance = component_provenance(|role| digest(&blobs[role]));
    blobs.insert("provenance", provenance);
    check_blob_budgets(&blobs)?;
    let bindings = bindings(&blobs);
    let manifest = encode(json!({
        "schema":format.schema("artifact"), "edition":EDITION, "projection":"component",
        "specification_graph_hash":SPECIFICATION_GRAPH_HASH,
        "semantic_configuration_hash":SEMANTIC_CONFIGURATION_HASH,
        "target":"wasm32-component-sync-experimental", "profile":format.profile,
        "pointer_width":32, "producer":{"name":"anvl-stage0","version":env!("CARGO_PKG_VERSION")},
        "component_adapter":format.adapter, "capabilities":[], "imports":[],
        "optional_features":[], "bindings":bindings, "resources":manifest_resources(resources),
        "predecessor":null, "rollback":null
    }));
    write_directory(directory, blobs, manifest)?;
    println!(
        "validated experimental Component: {} bytes; metadata and resources valid; execution not authorized",
        resources.component_bytes
    );
    Ok(())
}

fn bindings(
    blobs: &std::collections::BTreeMap<&str, Vec<u8>>,
) -> serde_json::Map<String, serde_json::Value> {
    blobs
        .iter()
        .map(|(role, bytes)| {
            (
                (*role).to_owned(),
                json!({"sha256":digest(bytes), "bytes":bytes.len()}),
            )
        })
        .collect()
}

fn manifest_resources(resources: &ComponentResources) -> serde_json::Value {
    json!({
        "component_bytes":resources.component_bytes, "core_functions":resources.core_functions,
        "function_locals":resources.function_locals, "function_operators":resources.function_operators,
        "control_depth":resources.control_depth, "operand_stack":resources.operand_stack,
        "memory_pages":resources.memory_pages, "core_instances":resources.core_instances,
        "tables":resources.tables, "handles":resources.handles
    })
}

fn check_blob_budgets(blobs: &std::collections::BTreeMap<&str, Vec<u8>>) -> Result<(), String> {
    if blobs.iter().any(|(role, bytes)| {
        bytes.len()
            > if *role == "producer" {
                8_388_608
            } else {
                4_194_304
            }
    }) || blobs.values().map(Vec::len).sum::<usize>() > 16_777_216
    {
        return Err("artifact input budgets exceeded".into());
    }
    Ok(())
}

fn write_directory(
    directory: &Path,
    blobs: std::collections::BTreeMap<&str, Vec<u8>>,
    manifest: Vec<u8>,
) -> Result<(), String> {
    fs::create_dir(directory).map_err(|e| format!("output directory must be new: {e}"))?;
    for (role, bytes) in blobs {
        fs::write(directory.join(role), bytes)
            .map_err(|e| format!("incomplete artifact directory (no manifest): {e}"))?;
    }
    fs::write(directory.join("manifest.json"), manifest)
        .map_err(|e| format!("cannot finish artifact: {e}"))?;
    Ok(())
}

fn admit_component_directory(directory: &Path) -> Result<(), String> {
    let payload = read(&directory.join("payload"), 1_048_576)?;
    let semantic_core = read(&directory.join("semantic_core"), 1_048_576)?;
    let adapter = read(&directory.join("adapter"), 1_048_576)?;
    let debug_bytes = read(&directory.join("debug"), 65_536)?;
    let debug: serde_json::Value =
        serde_json::from_slice(&debug_bytes).map_err(|e| format!("invalid debug record: {e}"))?;
    let export_name = debug
        .get("export_name")
        .and_then(serde_json::Value::as_str)
        .ok_or("missing expected Component export name")?;
    let manifest: serde_json::Value =
        serde_json::from_slice(&read(&directory.join("manifest.json"), 65_536)?)
            .map_err(|e| format!("invalid manifest: {e}"))?;
    // The nested validator below independently requires this exact exported instance.
    let (package, version) = export_name.split_once("/entry@").ok_or(MISMATCH)?;
    let format = match version {
        "0.1.0" => SCALAR,
        "0.2.0" => SIGNED,
        _ => return Err(MISMATCH.into()),
    };
    if manifest["schema"] != format.schema("artifact")
        || manifest["profile"] != format.profile
        || manifest["component_adapter"] != format.adapter
    {
        return Err(MISMATCH.into());
    }
    let observed = if version == "0.2.0" {
        if ["capabilities", "imports", "optional_features"]
            .iter()
            .any(|&field| manifest[field] != json!([]))
        {
            return Err(
                "signed Component requires empty capabilities, imports and optional features"
                    .into(),
            );
        }
        let hash = package.strip_prefix("anvl:artifact-h").ok_or(MISMATCH)?;
        if hash.len() != 64
            || !hash.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
            || manifest["target"] != "wasm32-component-sync-experimental"
            || manifest["projection"] != "component"
            || manifest["edition"] != EDITION
            || manifest["pointer_width"] != 32
            || manifest["specification_graph_hash"] != SPECIFICATION_GRAPH_HASH
            || manifest["semantic_configuration_hash"] != SEMANTIC_CONFIGURATION_HASH
            || debug["schema"] != "anvl-private-component-debug/1"
        {
            return Err(MISMATCH.into());
        }
        // Open only the fixed compiler roles, never user-supplied manifest paths.
        let bindings = manifest["bindings"]
            .as_object()
            .ok_or("signed Component binding set mismatch")?;
        let descriptors = component_descriptors(format);
        let existing = [
            ("debug", &debug_bytes),
            ("semantic_core", &semantic_core),
            ("adapter", &adapter),
            ("payload", &payload),
        ];
        let remaining = [
            ("source", 65_536),
            ("semantic_graph", 4_194_304),
            ("interface", 4_194_304),
            ("core_ssa", 4_194_304),
            ("producer", 8_388_608),
            ("dependency_lock", 4_194_304),
            ("environment", 65_536),
            ("compiler_configuration", 65_536),
            ("provenance", 65_536),
            ("wit", 1_048_576),
        ];
        let mut roles = existing
            .iter()
            .map(|p| p.0)
            .chain(descriptors.iter().map(|p| p.0))
            .chain(remaining.iter().map(|p| p.0));
        if bindings.len() != 17 || !roles.all(|key| bindings.contains_key(key)) {
            return Err("signed Component binding set mismatch".into());
        }
        let check_binding = |role: &str, bytes: &[u8]| -> Result<(), String> {
            if bindings[role] != json!({"sha256":digest(bytes), "bytes":bytes.len()}) {
                return Err(format!("signed Component binding mismatch: {role}"));
            }
            Ok(())
        };
        let mut budget = 16_777_216usize;
        for (role, bytes) in existing {
            check_binding(role, bytes)?;
            budget -= bytes.len();
        }
        for (role, expected) in descriptors {
            let bytes = read(&directory.join(role), 65_536)?;
            if bytes != expected {
                return Err(MISMATCH.into());
            }
            check_binding(role, &bytes)?;
            budget -= bytes.len();
        }
        let mut blobs = std::collections::BTreeMap::new();
        for (role, limit) in remaining {
            let bytes = read(&directory.join(role), limit.min(budget))?;
            check_binding(role, &bytes)?;
            budget -= bytes.len();
            blobs.insert(role, bytes);
        }
        let wit = &blobs["wit"];
        if !wit.starts_with(format!("package {package}@{version};\n").as_bytes()) {
            return Err(MISMATCH.into());
        }
        let config: serde_json::Value =
            serde_json::from_slice(&blobs["compiler_configuration"]).map_err(|_| MISMATCH)?;
        let mut requested = [0; 3];
        for (out, key) in requested
            .iter_mut()
            .zip(["nodes", "instantiations", "depth"])
        {
            *out = config["admission_budget"][key]
                .as_u64()
                .and_then(|n| usize::try_from(n).ok())
                .ok_or(MISMATCH)?;
        }
        if AdmissionLimits::new(requested[0], requested[1], requested[2]).is_none()
            || blobs["compiler_configuration"] != component_configuration(requested)
            || blobs["environment"] != component_environment()
            || blobs["dependency_lock"] != include_bytes!("../../../Cargo.lock").as_slice()
        {
            return Err(MISMATCH.into());
        }
        let observed = anvl_wasm::admit_signed_component(
            &payload,
            &semantic_core,
            &adapter,
            export_name,
            wit,
        )?;
        let provenance = component_provenance(|role| {
            bindings[role]["sha256"]
                .as_str()
                .expect("binding verified")
                .to_owned()
        });
        if blobs["provenance"] != provenance {
            return Err("signed Component provenance mismatch".into());
        }
        observed
    } else {
        let trace = manifest
            .get("capabilities")
            .and_then(serde_json::Value::as_array)
            .is_some_and(|items| !items.is_empty());
        admit_component(&payload, &semantic_core, &adapter, export_name, trace)?
    };
    let declared = manifest
        .get("resources")
        .ok_or("missing declared resources")?;
    if &manifest_resources(&observed) != declared {
        return Err("declared resources do not equal independently recomputed resources".into());
    }
    println!(
        "{}",
        json!({"status":"nested-bytes-and-resources-valid","component_bytes":observed.component_bytes,"execution_authorized":false})
    );
    Ok(())
}
