use anvl_host::{AUDIENCE, Grant, ISSUER, POLICY, SCOPE, module_sha256};
use base64::Engine as _;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};
use wasm_encoder::{
    CodeSection, EntityType, ExportKind, ExportSection, Function, FunctionSection, ImportSection,
    Instruction, MemArg, MemorySection, MemoryType, Module, TypeSection, ValType,
};

fn module(calls: usize) -> Vec<u8> {
    let mut types = TypeSection::new();
    types.ty().function([ValType::I32], [ValType::I32]);
    types.ty().function([ValType::I64], [ValType::I64]);
    let mut imports = ImportSection::new();
    imports.import(
        anvl_wasm::TRACE_CAPABILITY,
        anvl_wasm::TRACE_OPERATION,
        EntityType::Function(0),
    );
    let mut functions = FunctionSection::new();
    functions.function(1);
    let mut memories = MemorySection::new();
    memories.memory(MemoryType {
        minimum: 1,
        maximum: Some(1),
        memory64: false,
        shared: false,
        page_size_log2: None,
    });
    let mut exports = ExportSection::new();
    exports.export(anvl_wasm::COMPONENT_CORE_EXPORT, ExportKind::Func, 1);
    exports.export(anvl_wasm::COMPONENT_CORE_MEMORY, ExportKind::Memory, 0);
    let mut function = Function::new([]);
    for _ in 0..calls {
        function
            .instruction(&Instruction::LocalGet(0))
            .instruction(&Instruction::I32WrapI64)
            .instruction(&Instruction::Call(0))
            .instruction(&Instruction::Drop);
    }
    function
        .instruction(&Instruction::I32Const(0))
        .instruction(&Instruction::LocalGet(0))
        .instruction(&Instruction::I64Store(MemArg {
            offset: 0,
            align: 3,
            memory_index: 0,
        }))
        .instruction(&Instruction::LocalGet(0))
        .instruction(&Instruction::End);
    let mut code = CodeSection::new();
    code.function(&function);
    let mut module = Module::new();
    module
        .section(&types)
        .section(&imports)
        .section(&functions)
        .section(&memories)
        .section(&exports)
        .section(&code);
    module.finish()
}

fn start(id: &str, engine: &str, calls: usize) -> (Child, BufReader<std::process::ChildStdout>) {
    start_module(id, engine, module(calls))
}

fn start_module(
    id: &str,
    engine: &str,
    module: Vec<u8>,
) -> (Child, BufReader<std::process::ChildStdout>) {
    let grant = Grant {
        schema: "anvl-capability-grant/0.1".into(),
        id: format!("grant-{id}"),
        issuer: ISSUER.into(),
        subject_sha256: module_sha256(&module),
        audience: AUDIENCE.into(),
        resource: anvl_wasm::TRACE_CAPABILITY.into(),
        action: anvl_wasm::TRACE_OPERATION.into(),
        scope: SCOPE.into(),
        policy: POLICY.into(),
        not_before: 10,
        not_after: 20,
        lineage: format!("lineage-{id}"),
        generation: 1,
    };
    let request = json!({"schema":"anvl-host-request/0.1","invocation_id":id,"engine":engine,"module_base64":base64::engine::general_purpose::STANDARD.encode(module),"arguments":[42],"inout_offset":0,"inout_count":1,"now":15,"grant":grant,"revocations":[]});
    let mut child = Command::new(env!("CARGO_BIN_EXE_anvl-host"))
        .arg("--sealed-worker")
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    writeln!(child.stdin.as_mut().unwrap(), "{}", request).unwrap();
    child.stdin.as_mut().unwrap().flush().unwrap();
    let stdout = child.stdout.take().unwrap();
    (child, BufReader::new(stdout))
}

fn compute_forever_module() -> Vec<u8> {
    let mut types = TypeSection::new();
    types.ty().function([ValType::I32], [ValType::I32]);
    types.ty().function([ValType::I64], [ValType::I64]);
    let mut imports = ImportSection::new();
    imports.import(
        anvl_wasm::TRACE_CAPABILITY,
        anvl_wasm::TRACE_OPERATION,
        EntityType::Function(0),
    );
    let mut functions = FunctionSection::new();
    functions.function(1);
    let mut memories = MemorySection::new();
    memories.memory(MemoryType {
        minimum: 1,
        maximum: Some(1),
        memory64: false,
        shared: false,
        page_size_log2: None,
    });
    let mut exports = ExportSection::new();
    exports.export(anvl_wasm::COMPONENT_CORE_EXPORT, ExportKind::Func, 1);
    exports.export(anvl_wasm::COMPONENT_CORE_MEMORY, ExportKind::Memory, 0);
    let mut function = Function::new([]);
    function
        .instruction(&Instruction::Loop(wasm_encoder::BlockType::Empty))
        .instruction(&Instruction::Br(0))
        .instruction(&Instruction::End)
        .instruction(&Instruction::LocalGet(0))
        .instruction(&Instruction::End);
    let mut code = CodeSection::new();
    code.function(&function);
    let mut module = Module::new();
    module
        .section(&types)
        .section(&imports)
        .section(&functions)
        .section(&memories)
        .section(&exports)
        .section(&code);
    module.finish()
}

fn read(reader: &mut BufReader<std::process::ChildStdout>) -> Value {
    let mut line = String::new();
    assert!(reader.read_line(&mut line).unwrap() > 0);
    serde_json::from_str(&line).unwrap()
}

fn control(child: &mut Child, id: &str, kind: &str, sequence: u64) {
    writeln!(
        child.stdin.as_mut().unwrap(),
        "{}",
        json!({"schema":"anvl-host-control/0.1","invocation_id":id,"kind":kind,"sequence":sequence})
    )
    .unwrap();
    child.stdin.as_mut().unwrap().flush().unwrap();
}

#[test]
fn fresh_workers_use_bounded_acknowledged_effect_protocol() {
    let mut pids = Vec::new();
    for (index, engine) in ["wasmtime", "wasmi"].into_iter().enumerate() {
        let id = format!("normal-{index}");
        let (mut child, mut reader) = start(&id, engine, 1);
        let ready = read(&mut reader);
        pids.push(ready["pid"].as_u64().unwrap());
        assert_eq!(ready["kind"], "ready");
        let effect = read(&mut reader);
        assert_eq!(
            (
                effect["kind"].as_str(),
                effect["sequence"].as_u64(),
                effect["value"].as_u64()
            ),
            (Some("effect"), Some(1), Some(42))
        );
        control(&mut child, &id, "continue", 1);
        let final_record = read(&mut reader);
        assert_eq!(final_record["class"], "success");
        assert_eq!(final_record["sequence"], 2);
        assert_eq!(final_record["execution"]["trace"], json!([42]));
        assert!(child.wait().unwrap().success());
    }
    assert_ne!(pids[0], pids[1]);
}

#[test]
fn revocation_after_first_committed_effect_preserves_exact_prefix() {
    let id = "revoke-after-one";
    let (mut child, mut reader) = start(id, "wasmtime", 2);
    assert_eq!(read(&mut reader)["kind"], "ready");
    let effect = read(&mut reader);
    assert_eq!(
        (effect["sequence"].as_u64(), effect["value"].as_u64()),
        (Some(1), Some(42))
    );
    control(&mut child, id, "revoke", 1);
    let final_record = read(&mut reader);
    assert_eq!(final_record["class"], "capability_revoked");
    assert_eq!(final_record["sequence"], 2);
    assert!(!child.wait().unwrap().success());
    let mut extra = String::new();
    assert_eq!(
        reader.read_line(&mut extra).unwrap(),
        0,
        "no second effect or duplicate final"
    );
}

#[test]
fn cancellation_and_malformed_control_preserve_one_effect_and_one_final() {
    for (kind, expected) in [("cancel", "cancelled"), ("unknown", "protocol_violation")] {
        let id = format!("{kind}-after-one");
        let (mut child, mut reader) = start(&id, "wasmi", 2);
        assert_eq!(read(&mut reader)["kind"], "ready");
        let effect = read(&mut reader);
        assert_eq!(
            (effect["sequence"].as_u64(), effect["value"].as_u64()),
            (Some(1), Some(42))
        );
        control(&mut child, &id, kind, 1);
        let final_record = read(&mut reader);
        assert_eq!(final_record["class"], expected);
        assert_eq!(final_record["sequence"], 2);
        assert!(!child.wait().unwrap().success());
        let mut extra = String::new();
        assert_eq!(
            reader.read_line(&mut extra).unwrap(),
            0,
            "no second effect or duplicate final"
        );
    }
}

#[test]
fn terminal_controls_reject_stale_or_future_effect_sequences() {
    for (index, (kind, sequence)) in [("revoke", 0), ("cancel", 2)].into_iter().enumerate() {
        let id = format!("ordered-terminal-{index}");
        let (mut child, mut reader) = start(&id, "wasmi", 2);
        assert_eq!(read(&mut reader)["kind"], "ready");
        assert_eq!(read(&mut reader)["sequence"], 1);
        control(&mut child, &id, kind, sequence);
        let final_record = read(&mut reader);
        assert_eq!(final_record["class"], "protocol_violation");
        assert_eq!(final_record["sequence"], 2);
        assert!(!child.wait().unwrap().success());
    }
}

#[test]
fn cancellation_during_guest_computation_uses_the_last_observed_sequence() {
    for (index, engine) in ["wasmtime", "wasmi"].into_iter().enumerate() {
        let id = format!("cancel-compute-{index}");
        let (mut child, mut reader) = start_module(&id, engine, compute_forever_module());
        assert_eq!(read(&mut reader)["kind"], "ready");
        control(&mut child, &id, "cancel", 0);
        let final_record = read(&mut reader);
        assert_eq!(final_record["class"], "cancelled");
        assert_eq!(final_record["sequence"], 1);
        assert!(!child.wait().unwrap().success());
    }
}

#[test]
fn revoked_grant_fails_preflight_without_a_worker_record() {
    let id = "revoked-before-worker";
    let module = module(1);
    let lineage = format!("lineage-{id}");
    let grant = Grant {
        schema: "anvl-capability-grant/0.1".into(),
        id: format!("grant-{id}"),
        issuer: ISSUER.into(),
        subject_sha256: module_sha256(&module),
        audience: AUDIENCE.into(),
        resource: anvl_wasm::TRACE_CAPABILITY.into(),
        action: anvl_wasm::TRACE_OPERATION.into(),
        scope: SCOPE.into(),
        policy: POLICY.into(),
        not_before: 10,
        not_after: 20,
        lineage: lineage.clone(),
        generation: 1,
    };
    let request = json!({"schema":"anvl-host-request/0.1","invocation_id":id,"engine":"wasmi","module_base64":base64::engine::general_purpose::STANDARD.encode(module),"arguments":[42],"inout_offset":0,"inout_count":1,"now":15,"grant":grant,"revocations":[{"lineage":lineage,"through_generation":1}]});
    let mut child = Command::new(env!("CARGO_BIN_EXE_anvl-host"))
        .arg("--preflight")
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    writeln!(child.stdin.as_mut().unwrap(), "{request}").unwrap();
    drop(child.stdin.take());
    let output = child.wait_with_output().unwrap();
    assert!(!output.status.success());
    let lines = String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(serde_json::from_str::<Value>)
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(lines.len(), 1);
    assert_eq!(
        lines[0],
        json!({"schema":"anvl-host-preflight/0.1","invocation_id":id,"class":"capability_revoked"})
    );
    assert!(output.stderr.is_empty());
}

#[test]
fn sealed_worker_rejects_truncated_or_oversized_initial_frames_without_protocol_output() {
    for input in [b"{}".to_vec(), vec![b'x'; 2 * 1024 * 1024 + 1]] {
        let mut child = Command::new(env!("CARGO_BIN_EXE_anvl-host"))
            .arg("--sealed-worker")
            .env_clear()
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.as_mut().unwrap().write_all(&input).unwrap();
        drop(child.stdin.take());
        let output = child.wait_with_output().unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert_eq!(
            output.stderr,
            b"restricted worker setup failed: protocol_violation\n"
        );
    }
}
