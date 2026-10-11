use anvl_host::{
    AUDIENCE, Control, EngineKind, Failure, Grant, ISSUER, Invocation, POLICY, Revocation, SCOPE,
    authorize, execute_worker, module_sha256, preflight,
};
use wasm_encoder::{
    BlockType, CodeSection, EntityType, ExportKind, ExportSection, Function, FunctionSection,
    ImportSection, Instruction, MemArg, MemorySection, MemoryType, Module, TypeSection, ValType,
};

fn module() -> Vec<u8> {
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
        .instruction(&Instruction::I32Const(0))
        .instruction(&Instruction::LocalGet(0))
        .instruction(&Instruction::I32WrapI64)
        .instruction(&Instruction::Call(0))
        .instruction(&Instruction::I64ExtendI32U)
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

fn invocation() -> Invocation {
    invocation_for(module())
}

fn invocation_for(module: Vec<u8>) -> Invocation {
    Invocation {
        id: "invocation-1".into(),
        grant: Grant {
            schema: "anvl-capability-grant/0.1".into(),
            id: "grant-1".into(),
            issuer: ISSUER.into(),
            subject_sha256: module_sha256(&module),
            audience: AUDIENCE.into(),
            resource: anvl_wasm::TRACE_CAPABILITY.into(),
            action: anvl_wasm::TRACE_OPERATION.into(),
            scope: SCOPE.into(),
            policy: POLICY.into(),
            not_before: 10,
            not_after: 20,
            lineage: "lineage-1".into(),
            generation: 7,
        },
        module,
        arguments: vec![42],
        inout_offset: 0,
        inout_count: 1,
        now: 15,
        revocations: vec![],
    }
}

fn structural_module(functions: Vec<Function>) -> Vec<u8> {
    let mut types = TypeSection::new();
    types.ty().function([ValType::I32], [ValType::I32]);
    types.ty().function([ValType::I64], [ValType::I64]);
    let mut imports = ImportSection::new();
    imports.import(
        anvl_wasm::TRACE_CAPABILITY,
        anvl_wasm::TRACE_OPERATION,
        EntityType::Function(0),
    );
    let mut function_section = FunctionSection::new();
    for _ in &functions {
        function_section.function(1);
    }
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
    let mut code = CodeSection::new();
    for function in &functions {
        code.function(function);
    }
    let mut module = Module::new();
    module
        .section(&types)
        .section(&imports)
        .section(&function_section)
        .section(&memories)
        .section(&exports)
        .section(&code);
    module.finish()
}

fn append_u32_leb(output: &mut Vec<u8>, mut value: u32) {
    loop {
        let mut byte = (value & 0x7f) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        output.push(byte);
        if value == 0 {
            break;
        }
    }
}

fn max_profile_module() -> Vec<u8> {
    let mut functions = Vec::with_capacity(256);
    let mut entry = Function::new([(15, ValType::I64)]);
    for _ in 0..99_992 {
        entry.instruction(&Instruction::Nop);
    }
    entry
        .instruction(&Instruction::I32Const(0))
        .instruction(&Instruction::LocalGet(0))
        .instruction(&Instruction::I32WrapI64)
        .instruction(&Instruction::Call(0))
        .instruction(&Instruction::I64ExtendI32U)
        .instruction(&Instruction::I64Store(MemArg {
            offset: 0,
            align: 3,
            memory_index: 0,
        }))
        .instruction(&Instruction::LocalGet(0))
        .instruction(&Instruction::End);
    functions.push(entry);
    for _ in 1..256 {
        let mut helper = Function::new([(15, ValType::I64)]);
        helper
            .instruction(&Instruction::LocalGet(0))
            .instruction(&Instruction::End);
        functions.push(helper);
    }
    let mut bytes = structural_module(functions);
    let remaining = 1_048_576usize
        .checked_sub(bytes.len())
        .expect("base module below profile maximum");
    let payload_len = (1..remaining)
        .find(|length| {
            let mut encoded = Vec::new();
            append_u32_leb(&mut encoded, *length as u32);
            1 + encoded.len() + length == remaining
        })
        .expect("custom section can fill exact module budget");
    bytes.push(0);
    append_u32_leb(&mut bytes, payload_len as u32);
    bytes.resize(1_048_576, 0);
    bytes
}

#[test]
fn admission_distinguishes_fixed_private_bridge_from_guest_memory() {
    let resources = anvl_wasm::admit_restricted_host_core(&module()).unwrap();
    assert_eq!(resources.compiler_private_memory_pages, 1);
    assert_eq!(resources.host_imports, 1);
    let mut bytes = module();
    bytes.push(0);
    assert!(anvl_wasm::admit_restricted_host_core(&bytes).is_err());
}

#[test]
fn admission_enforces_aggregate_locals_and_all_control_frames() {
    let mut first = Function::new([(2_100, ValType::I64)]);
    first
        .instruction(&Instruction::LocalGet(0))
        .instruction(&Instruction::End);
    let mut second = Function::new([(2_100, ValType::I64)]);
    second
        .instruction(&Instruction::LocalGet(0))
        .instruction(&Instruction::End);
    assert!(
        anvl_wasm::admit_restricted_host_core(&structural_module(vec![first, second])).is_err()
    );

    let mut nested = Function::new([]);
    for _ in 0..65 {
        nested.instruction(&Instruction::Block(BlockType::Empty));
    }
    for _ in 0..65 {
        nested.instruction(&Instruction::End);
    }
    nested
        .instruction(&Instruction::LocalGet(0))
        .instruction(&Instruction::End);
    assert!(anvl_wasm::admit_restricted_host_core(&structural_module(vec![nested])).is_err());
}

#[test]
fn exact_external_grant_is_required() {
    let baseline = invocation();
    authorize(&baseline).unwrap();
    for mutate in 0..16 {
        let mut denied = baseline.clone();
        match mutate {
            0 => denied.grant.schema.push('x'),
            1 => denied.grant.id.clear(),
            2 => denied.grant.subject_sha256.push('0'),
            3 => denied.grant.issuer.push('x'),
            4 => denied.grant.audience.push('x'),
            5 => denied.grant.resource.push('x'),
            6 => denied.grant.action.push('x'),
            7 => denied.grant.scope.push('x'),
            8 => denied.grant.policy.push('x'),
            9 => denied.now = 9,
            10 => denied.now = 21,
            11 => denied.grant.not_after = denied.grant.not_before - 1,
            12 => denied.grant.lineage.clear(),
            13 => denied.grant.generation = 0,
            14 => denied.revocations.push(Revocation {
                lineage: "lineage-1".into(),
                through_generation: 7,
            }),
            15 => denied.module.push(0),
            _ => unreachable!(),
        }
        let expected = if mutate == 14 {
            Failure::CapabilityRevoked
        } else {
            Failure::CapabilityDenied
        };
        assert_eq!(authorize(&denied), Err(expected), "mutation {mutate}");
    }
}

#[test]
fn revocation_and_cancellation_are_monotone_and_distinct() {
    let revoked = Control::default();
    revoked.revoke();
    revoked.cancel();
    assert_eq!(
        execute_worker(EngineKind::Wasmtime, &invocation(), revoked),
        Err(Failure::CapabilityRevoked)
    );
    let cancelled = Control::default();
    cancelled.cancel();
    cancelled.revoke();
    assert_eq!(
        execute_worker(EngineKind::Wasmi, &invocation(), cancelled),
        Err(Failure::Cancelled)
    );
}

#[test]
fn independent_engines_agree_on_value_inout_effect_prefix() {
    let expected = (42, vec![42], vec![42]);
    for engine in [EngineKind::Wasmtime, EngineKind::Wasmi] {
        let execution = execute_worker(engine, &invocation(), Control::default()).unwrap();
        assert_eq!(
            (execution.encoded, execution.inout, execution.trace),
            expected,
            "{engine:?}"
        );
        assert!(execution.fuel_consumed > 0 && execution.fuel_consumed < anvl_host::MAX_FUEL);
    }
}

#[test]
fn wasmi_runs_admitted_local_and_host_call_boundary() {
    let mut function = Function::new([(393, ValType::I64)]);
    for _ in 0..128 {
        function
            .instruction(&Instruction::LocalGet(0))
            .instruction(&Instruction::I32WrapI64)
            .instruction(&Instruction::Call(0))
            .instruction(&Instruction::Drop);
    }
    function
        .instruction(&Instruction::LocalGet(0))
        .instruction(&Instruction::End);
    let module = structural_module(vec![function]);
    anvl_wasm::admit_restricted_host_core(&module).unwrap();

    let execution = execute_worker(
        EngineKind::Wasmi,
        &invocation_for(module),
        Control::default(),
    )
    .unwrap();
    assert_eq!(execution.encoded, 42);
    assert_eq!(execution.trace, vec![42; 128]);
}

#[test]
fn fuel_traps_request_limit_and_inout_bounds_keep_their_classes() {
    let mut infinite = Function::new([]);
    infinite
        .instruction(&Instruction::Loop(BlockType::Empty))
        .instruction(&Instruction::Br(0))
        .instruction(&Instruction::End)
        .instruction(&Instruction::LocalGet(0))
        .instruction(&Instruction::End);
    let mut trap = Function::new([]);
    trap.instruction(&Instruction::Unreachable)
        .instruction(&Instruction::LocalGet(0))
        .instruction(&Instruction::End);
    let mut divide_by_zero = Function::new([]);
    divide_by_zero
        .instruction(&Instruction::LocalGet(0))
        .instruction(&Instruction::I64Const(0))
        .instruction(&Instruction::I64DivS)
        .instruction(&Instruction::End);
    let mut out_of_bounds_load = Function::new([]);
    out_of_bounds_load
        .instruction(&Instruction::I32Const(65_536))
        .instruction(&Instruction::I64Load(MemArg {
            offset: 0,
            align: 3,
            memory_index: 0,
        }))
        .instruction(&Instruction::End);
    let mut bad_conversion = Function::new([]);
    bad_conversion
        .instruction(&Instruction::F32Const(wasm_encoder::Ieee32::new(
            0x7fc0_0000,
        )))
        .instruction(&Instruction::I64TruncF32S)
        .instruction(&Instruction::End);
    let mut requests = Function::new([]);
    for _ in 0..129 {
        requests
            .instruction(&Instruction::LocalGet(0))
            .instruction(&Instruction::I32WrapI64)
            .instruction(&Instruction::Call(0))
            .instruction(&Instruction::Drop);
    }
    requests
        .instruction(&Instruction::LocalGet(0))
        .instruction(&Instruction::End);

    for engine in [EngineKind::Wasmtime, EngineKind::Wasmi] {
        assert_eq!(
            execute_worker(
                engine,
                &invocation_for(structural_module(vec![infinite.clone()])),
                Control::default()
            ),
            Err(Failure::FuelExhausted)
        );
        for (name, guest_trap) in [
            ("unreachable", trap.clone()),
            ("divide-by-zero", divide_by_zero.clone()),
            ("out-of-bounds", out_of_bounds_load.clone()),
            ("bad-conversion", bad_conversion.clone()),
        ] {
            let module = structural_module(vec![guest_trap]);
            anvl_wasm::admit_restricted_host_core(&module)
                .unwrap_or_else(|error| panic!("{name}: {error}"));
            assert_eq!(
                execute_worker(engine, &invocation_for(module), Control::default()),
                Err(Failure::GuestTrap),
                "{name} {engine:?}"
            );
        }
        let request_control = Control::default();
        assert_eq!(
            execute_worker(
                engine,
                &invocation_for(structural_module(vec![requests.clone()])),
                request_control.clone()
            ),
            Err(Failure::ResourceExhausted)
        );
        assert_eq!(
            request_control.trace().len(),
            128,
            "completed effect prefix for {engine:?}"
        );
        let mut out_of_bounds = invocation();
        out_of_bounds.inout_offset = 65_532;
        assert_eq!(
            execute_worker(engine, &out_of_bounds, Control::default()),
            Err(Failure::ProtocolViolation)
        );
    }
}

#[test]
fn unused_trace_import_still_requires_the_exact_host_signature() {
    let mut body = Function::new([]);
    body.instruction(&Instruction::I64Const(42))
        .instruction(&Instruction::End);
    let valid = structural_module(vec![body]);
    let type_start = wasmparser::Parser::new(0)
        .parse_all(&valid)
        .find_map(|payload| match payload.unwrap() {
            wasmparser::Payload::TypeSection(reader) => Some(reader.original_position() as usize),
            _ => None,
        })
        .unwrap();
    assert_eq!(
        &valid[type_start..type_start + 5],
        &[0x60, 1, 0x7f, 1, 0x7f]
    );
    for index in [2, 4] {
        let mut changed = valid.clone();
        changed[type_start + index] = 0x7e;
        wasmparser::Validator::new_with_features(wasmparser::WasmFeatures::WASM1)
            .validate_all(&changed)
            .unwrap();
        let request = invocation_for(changed);
        assert_eq!(preflight(&request), Err(Failure::ProtocolViolation));
        for engine in [EngineKind::Wasmtime, EngineKind::Wasmi] {
            let control = Control::default();
            assert_eq!(
                execute_worker(engine, &request, control.clone()),
                Err(Failure::ProtocolViolation)
            );
            assert!(control.trace().is_empty());
        }
    }
    for engine in [EngineKind::Wasmtime, EngineKind::Wasmi] {
        let result =
            execute_worker(engine, &invocation_for(valid.clone()), Control::default()).unwrap();
        assert_eq!(
            (result.encoded, result.inout, result.trace),
            (42, vec![0], vec![])
        );
    }
}

#[test]
fn entry_value_type_mismatch_is_protocol_failure_not_a_guest_trap() {
    for wrong_argument in [true, false] {
        let mut body = Function::new([]);
        body.instruction(&if wrong_argument {
            Instruction::I64Const(42)
        } else {
            Instruction::I32Const(42)
        })
        .instruction(&Instruction::End);
        let mut bytes = structural_module(vec![body]);
        let type_start = wasmparser::Parser::new(0)
            .parse_all(&bytes)
            .find_map(|payload| match payload.unwrap() {
                wasmparser::Payload::TypeSection(reader) => {
                    Some(reader.original_position() as usize)
                }
                _ => None,
            })
            .unwrap();
        assert_eq!(
            &bytes[type_start + 5..type_start + 10],
            &[0x60, 1, 0x7e, 1, 0x7e]
        );
        bytes[type_start + if wrong_argument { 7 } else { 9 }] = 0x7f;
        wasmparser::Validator::new_with_features(wasmparser::WasmFeatures::WASM1)
            .validate_all(&bytes)
            .unwrap();
        for engine in [EngineKind::Wasmtime, EngineKind::Wasmi] {
            let control = Control::default();
            assert_eq!(
                execute_worker(engine, &invocation_for(bytes.clone()), control.clone()),
                Err(Failure::ProtocolViolation)
            );
            assert!(control.trace().is_empty());
        }
    }
}

#[test]
fn invocation_transport_is_bounded_and_cannot_select_unaligned_memory() {
    for engine in [EngineKind::Wasmtime, EngineKind::Wasmi] {
        let mut too_many_arguments = invocation();
        too_many_arguments.arguments = vec![0; 129];
        assert_eq!(
            execute_worker(engine, &too_many_arguments, Control::default()),
            Err(Failure::ResourceExhausted)
        );
        let mut too_many_updates = invocation();
        too_many_updates.inout_count = 129;
        assert_eq!(
            execute_worker(engine, &too_many_updates, Control::default()),
            Err(Failure::ResourceExhausted)
        );
        let mut unaligned = invocation();
        unaligned.inout_offset = 1;
        assert_eq!(
            execute_worker(engine, &unaligned, Control::default()),
            Err(Failure::ProtocolViolation)
        );
        let mut wrong_arity = invocation();
        wrong_arity.arguments.clear();
        assert_eq!(
            execute_worker(engine, &wrong_arity, Control::default()),
            Err(Failure::ProtocolViolation)
        );
    }
}

#[test]
fn runtime_preflight_enforces_public_identifier_and_revocation_bounds() {
    let mut invalid_invocation_id = invocation();
    invalid_invocation_id.id = "contains space".into();
    assert_eq!(
        preflight(&invalid_invocation_id),
        Err(Failure::ProtocolViolation)
    );

    let mut oversized_grant_id = invocation();
    oversized_grant_id.grant.id = "x".repeat(129);
    assert_eq!(
        preflight(&oversized_grant_id),
        Err(Failure::CapabilityDenied)
    );

    let mut too_many_revocations = invocation();
    too_many_revocations.revocations = (0..129)
        .map(|index| Revocation {
            lineage: format!("lineage-{index}"),
            through_generation: 1,
        })
        .collect();
    assert_eq!(
        preflight(&too_many_revocations),
        Err(Failure::ResourceExhausted)
    );

    let mut malformed_revocation = invocation();
    malformed_revocation.revocations.push(Revocation {
        lineage: "bad lineage".into(),
        through_generation: 0,
    });
    assert_eq!(
        preflight(&malformed_revocation),
        Err(Failure::ProtocolViolation)
    );
}

#[test]
fn exact_maximum_profile_artifact_is_admitted_and_runs_on_both_engines() {
    let module = max_profile_module();
    let resources = anvl_wasm::admit_restricted_host_core(&module).unwrap();
    assert_eq!(resources.module_bytes, 1_048_576);
    assert_eq!(resources.functions, 256);
    assert_eq!(resources.total_function_locals, 4_096);
    assert_eq!(resources.max_function_operators, 100_000);
    for engine in [EngineKind::Wasmtime, EngineKind::Wasmi] {
        let execution =
            execute_worker(engine, &invocation_for(module.clone()), Control::default()).unwrap();
        assert_eq!(
            (execution.encoded, execution.inout, execution.trace),
            (42, vec![42], vec![42])
        );
    }
}
