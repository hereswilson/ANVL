use anvl_wasm::{EXPORT, validate};
use wasm_encoder::{
    BlockType, CodeSection, ExportKind, ExportSection, Function, FunctionSection, Instruction as W,
    Module, TypeSection, ValType,
};

fn module(body: Function) -> Vec<u8> {
    let mut module = Module::new();
    let mut types = TypeSection::new();
    types.ty().function([], [ValType::I64]);
    let mut functions = FunctionSection::new();
    functions.function(0);
    let mut exports = ExportSection::new();
    exports.export(EXPORT, ExportKind::Func, 0);
    let mut code = CodeSection::new();
    code.function(&body);
    module
        .section(&types)
        .section(&functions)
        .section(&exports)
        .section(&code);
    module.finish()
}

fn nesting(depth: usize, unreachable: bool) -> Vec<u8> {
    let mut body = Function::new([]);
    if unreachable {
        body.instruction(&W::Unreachable);
    }
    for _ in 0..depth {
        body.instruction(&W::Loop(BlockType::Empty));
    }
    for _ in 0..depth {
        body.instruction(&W::End);
    }
    body.instruction(&W::I64Const(42)).instruction(&W::End);
    module(body)
}

fn operands(count: usize, unreachable: bool) -> Vec<u8> {
    let mut body = Function::new([(1, ValType::I64)]);
    if unreachable {
        body.instruction(&W::Unreachable);
    }
    for _ in 0..count {
        body.instruction(&W::I64Const(42));
    }
    for _ in 0..count {
        body.instruction(&W::LocalSet(0));
    }
    body.instruction(&W::I64Const(42)).instruction(&W::End);
    module(body)
}

#[test]
fn bounds_control_depth_including_implicit_function_frame() {
    for unreachable in [false, true] {
        validate(&nesting(63, unreachable)).unwrap();
        let hostile = nesting(64, unreachable);
        wasmparser::validate(&hostile).unwrap();
        assert!(validate(&hostile).is_err(), "65 control frames must reject");
    }
}

#[test]
fn bounds_operand_stack_even_in_unreachable_code() {
    for unreachable in [false, true] {
        validate(&operands(4096, unreachable)).unwrap();
        let hostile = operands(4097, unreachable);
        wasmparser::validate(&hostile).unwrap();
        assert!(validate(&hostile).is_err(), "4097 operands must reject");
    }
}

#[test]
fn bounds_local_groups_even_when_they_declare_zero_locals() {
    for (groups, accepted) in [(4096, true), (4097, false)] {
        let mut body = Function::new(vec![(0, ValType::I64); groups]);
        body.instruction(&W::I64Const(42)).instruction(&W::End);
        let bytes = module(body);
        wasmparser::validate(&bytes).unwrap();
        assert_eq!(validate(&bytes).is_ok(), accepted, "local groups {groups}");
    }
}

#[test]
fn retains_exact_operator_budget_and_type_validation() {
    for (count, accepted) in [(100_000, true), (100_001, false)] {
        let mut body = Function::new([]);
        for _ in 1..count {
            body.instruction(&W::Unreachable);
        }
        body.instruction(&W::End);
        let bytes = module(body);
        wasmparser::validate(&bytes).unwrap();
        assert_eq!(validate(&bytes).is_ok(), accepted, "operators {count}");
    }
    for instructions in [
        vec![W::I32Const(42), W::End],
        vec![W::LocalGet(0), W::End],
        vec![W::Br(1), W::End],
        vec![W::Else, W::End],
        vec![W::I64Const(42)],
        vec![W::I64Const(42), W::End, W::End],
    ] {
        let mut body = Function::new([]);
        for instruction in instructions {
            body.instruction(&instruction);
        }
        assert!(validate(&module(body)).is_err());
    }
}

#[test]
fn exact_empty_import_closure_and_section_allowlist() {
    let base = nesting(0, false);
    // Insert after the sole type section. Every import kind is forbidden,
    // including a function named like an approved-looking runtime capability.
    let insertion = 8 + 2 + usize::from(base[9]);
    let forbidden = [
        (2, vec![1, 1, b'x', 1, b'y', 0, 0]),          // function
        (2, vec![1, 1, b'x', 1, b'y', 1, 0x70, 0, 0]), // table
        (2, vec![1, 1, b'x', 1, b'y', 2, 0, 0]),       // memory
        (2, vec![1, 1, b'x', 1, b'y', 3, 0x7f, 0]),    // global
        (2, vec![0]),             // even empty, non-emitted import sections fail closed
        (4, vec![1, 0x70, 0, 0]), // table
        (5, vec![1, 0, 0]),       // memory without maximum
        (5, vec![1, 1, 0, 1]),    // bounded memory is still forbidden
        (6, vec![1, 0x7f, 0, 0x41, 0, 0x0b]), // global
        (8, vec![0]),             // start
        (9, vec![0]),             // element
        (11, vec![0]),            // data
        (12, vec![0]),            // data count
        (0, vec![1, b'x']),       // custom
        (42, vec![]),             // unknown section
    ];
    for (id, contents) in forbidden {
        let mut changed = base[..insertion].to_vec();
        changed.extend([id, contents.len() as u8]);
        changed.extend(contents);
        changed.extend_from_slice(&base[insertion..]);
        assert!(
            validate(&changed)
                .unwrap_err()
                .contains("out-of-profile section"),
            "section {id}"
        );
    }
    let mut duplicate = base[..insertion].to_vec();
    duplicate.extend_from_slice(&base[8..]);
    assert!(validate(&duplicate).is_err());
    let mut component = base;
    component[4..8].copy_from_slice(&[0x0d, 0, 1, 0]);
    assert!(validate(&component).is_err());
}

#[test]
fn rejects_non_core_type_tags_before_decoding_their_payloads() {
    // The default parser understands GC groups and reserves from their declared
    // count. Reject the tag before that parser, not only at final WASM1 validation.
    for contents in [
        vec![1, 0x4e, 1, 0x60, 0, 1, 0x7e],
        vec![1, 0x4e, 0xc0, 0x84, 0x3d], // forged million-type group, no bodies
        vec![1, 0x4f, 0],                // subtype
        vec![1, 0x5f, 0],                // struct
    ] {
        let mut bytes = Module::HEADER.to_vec();
        bytes.extend([1, contents.len() as u8]);
        bytes.extend(contents);
        assert_eq!(validate(&bytes).unwrap_err(), "non-Core-1 type form");
    }
}

#[test]
fn all_core_profiles_reject_non_core_type_forms_before_general_decoding() {
    for contents in [
        vec![1, 0x4e, 1, 0x60, 0, 1, 0x7e],
        vec![1, 0x4e, 0xc0, 0x84, 0x3d],
        vec![1, 0x4f, 0],
        vec![1, 0x5f, 0],
    ] {
        let mut hostile = Module::HEADER.to_vec();
        hostile.extend([1, contents.len() as u8]);
        hostile.extend(contents);
        assert_eq!(
            anvl_wasm::admit_restricted_host_core(&hostile).unwrap_err(),
            "non-Core-1 type form"
        );
        let empty = Module::new().finish();
        let mut component = wasm_encoder::ComponentBuilder::default();
        component.core_module_raw(None, &hostile);
        component.core_module_raw(None, &empty);
        assert_eq!(
            anvl_wasm::admit_component(&component.finish(), &hostile, &empty, "unused", false)
                .unwrap_err(),
            "non-Core-1 type form"
        );
    }
}

#[test]
fn core_type_arity_limits_precede_decoding_the_declared_values() {
    for contents in [
        vec![1, 0x60, 0x81, 1], // 129 parameters, no values
        vec![1, 0x60, 0, 2],    // two results, no values
    ] {
        let mut hostile = Module::HEADER.to_vec();
        hostile.extend([1, contents.len() as u8]);
        hostile.extend(contents);
        assert_eq!(
            validate(&hostile).unwrap_err(),
            "Core function type arity budget exceeded"
        );
        assert_eq!(
            anvl_wasm::admit_restricted_host_core(&hostile).unwrap_err(),
            "Core function type arity budget exceeded"
        );
        let empty = Module::new().finish();
        let mut component = wasm_encoder::ComponentBuilder::default();
        component.core_module_raw(None, &hostile);
        component.core_module_raw(None, &empty);
        assert_eq!(
            anvl_wasm::admit_component(&component.finish(), &hostile, &empty, "unused", false)
                .unwrap_err(),
            "Core function type arity budget exceeded"
        );
    }
}

#[test]
fn restricted_and_component_local_budgets_precede_upstream_local_expansion() {
    let mut body = Function::new([(1_000_000, ValType::I64)]);
    body.instruction(&W::I64Const(0)).instruction(&W::End);
    let hostile = module(body);
    assert_eq!(
        anvl_wasm::admit_restricted_host_core(&hostile).unwrap_err(),
        "restricted Core local budget exceeded"
    );
    let empty = Module::new().finish();
    let mut component = wasm_encoder::ComponentBuilder::default();
    component.core_module_raw(None, &hostile);
    component.core_module_raw(None, &empty);
    assert_eq!(
        anvl_wasm::admit_component(&component.finish(), &hostile, &empty, "unused", false)
            .unwrap_err(),
        "Component local budget exceeded"
    );
}

#[test]
#[ignore = "out-of-process diagnosis of the pinned Component decoder's physical stack boundary"]
fn diagnose_deep_component_type_admission() {
    const CHILD: &str = "ANVL_COMPONENT_TYPE_DEPTH_PROBE";
    if std::env::var_os(CHILD).is_some() {
        let mut contents = vec![1]; // one Component type
        for _ in 0..10_000 {
            contents.extend([0x42, 1, 1]); // instance with one nested type declaration
        }
        contents.extend([0x40, 0, 1, 0]); // synchronous () -> () function type
        let mut component = wasm_encoder::Component::HEADER.to_vec();
        component.push(7); // Component type section
        let mut length = contents.len() as u32;
        while length >= 128 {
            component.push((length as u8 & 0x7f) | 0x80);
            length >>= 7;
        }
        component.push(length as u8);
        component.extend(contents);
        assert!(anvl_wasm::admit_component(&component, &[], &[], "unused", false).is_err());
        return;
    }
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "diagnose_deep_component_type_admission",
            "--ignored",
            "--nocapture",
        ])
        .env(CHILD, "1")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while child.try_wait().unwrap().is_none() {
        if std::time::Instant::now() >= deadline {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("nested-type admission exceeded the five-second probe deadline");
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "child status {:?}: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn deterministic_hostile_byte_campaign_is_total() {
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    let mut accepted = Vec::new();
    let mut tried = 0;
    let mut check = |bytes: &[u8]| {
        let first = validate(bytes);
        assert_eq!(first, validate(bytes), "validation is deterministic");
        tried += 1;
        hash.update((bytes.len() as u64).to_le_bytes());
        hash.update(bytes);
        hash.update([u8::from(first.is_ok())]);
        if first.is_ok() {
            wasmparser::Validator::new_with_features(wasmparser::WasmFeatures::WASM1)
                .validate_all(bytes)
                .unwrap();
            accepted.push(bytes.to_vec());
        }
    };
    for base in [nesting(0, false), nesting(3, true), operands(4, false)] {
        check(&base);
        for length in 0..base.len() {
            check(&base[..length]);
        }
        for index in 0..base.len() {
            for bit in 0..8 {
                let mut changed = base.clone();
                changed[index] ^= 1 << bit;
                check(&changed);
            }
            let mut removed = base.clone();
            removed.remove(index);
            check(&removed);
        }
    }
    let mut seed = 0x2003_0001_u32;
    for size in 0..4096 {
        let mut bytes = Vec::with_capacity(size % 257);
        for _ in 0..size % 257 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            bytes.push((seed >> 24) as u8);
        }
        check(&bytes);
    }
    assert!(!accepted.is_empty());
    let digest = hash
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    if let Some(directory) = std::env::var_os("ANVL_WASM_VALIDATION_CORPUS") {
        std::fs::write(
            std::path::PathBuf::from(directory).join("accepted-mutations.json"),
            serde_json::to_vec(&accepted).unwrap(),
        )
        .unwrap();
    }
    println!(
        "hostile bytes: {tried} cases; {} accepted; sha256:{digest}",
        accepted.len()
    );
}
