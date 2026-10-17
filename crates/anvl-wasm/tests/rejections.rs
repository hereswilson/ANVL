use anvl_runtime::TargetPointerWidth;
use anvl_semantic::DigestDescriptor;
use anvl_ssa::{
    Block, BlockId, Constant, Edge, EdgeId, Function, FunctionSignature, Instruction, Operation,
    Ownership, ResultDef, SsaLimits, Terminator, ValueId, link_program, verify,
};
use anvl_type::Effect;
use anvl_wasm::{EXPORT, emit, validate};
use wasm_encoder::{
    CodeSection, ExportKind, ExportSection, Function as WasmFunction, FunctionSection,
    Instruction as W, MemorySection, MemoryType, Module, TypeSection, ValType,
};

fn verified(
    constant: Constant,
    effects: &[Effect],
    count: u32,
    cycle: bool,
) -> anvl_ssa::VerifiedProgram {
    let subject =
        DigestDescriptor::parse("anvl-digest/1", "definition-v2", "sha256", &"11".repeat(32))
            .unwrap();
    let ty = constant.ssa_type();
    let function = Function::new(
        subject.clone(),
        FunctionSignature::new([], ty.clone()),
        effects.iter().copied(),
    )
    .blocks((0..count).map(|id| {
        let instructions = if id == 0 {
            vec![Instruction::new(
                [ResultDef::new(ValueId::new(0), ty.clone(), Ownership::Copy)],
                Operation::Constant(constant.clone()),
                None,
                None,
            )]
        } else {
            vec![]
        };
        let term = if id + 1 == count && !cycle {
            Terminator::Return(ValueId::new(0))
        } else {
            Terminator::Jump(Edge::new(
                EdgeId::new(id),
                BlockId::new(if id + 1 == count { id } else { id + 1 }),
                [],
            ))
        };
        Block::new(BlockId::new(id), [], instructions, term)
    }));
    let limits = SsaLimits::new(512, 512, 4096, 4096, 4096, 4096, 8192, 65536, 4096, 128).unwrap();
    link_program(
        subject,
        TargetPointerWidth::W32,
        None,
        [verify(function, limits).unwrap()],
    )
    .unwrap()
}

#[test]
fn checked_shifts_remain_outside_the_scalar_emitter_profile() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for operator in ["<<", ">>"] {
            let source = format!(
                "module main; fn main() -> u8 !{{panic}} {{ let value = 128_u8; value {operator} 1_u8 }}"
            );
            let compiled = anvl_elaborate::compile_source(source.as_bytes(), target).unwrap();
            assert!(
                compiled
                    .program
                    .functions()
                    .iter()
                    .flat_map(|f| f.function().blocks_ref())
                    .flat_map(|b| b.instructions())
                    .any(|i| matches!(
                        i.operation(),
                        Operation::Checked {
                            operation: anvl_ssa::CheckedOperation::Binary(
                                anvl_runtime::BinaryOperator::ShiftLeft
                                    | anvl_runtime::BinaryOperator::ShiftRight
                            ),
                            ..
                        }
                    ))
            );
            assert_eq!(
                emit(&compiled.program).err().as_deref(),
                Some(match target {
                    TargetPointerWidth::W32 => "unsupported checked operator",
                    TargetPointerWidth::W64 =>
                        "requires wasm32, one function and no runtime nominals",
                })
            );
        }
    }
}

#[test]
fn indexed_array_update_is_rejected_by_the_scalar_backend() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = anvl_elaborate::compile_source(b"module main; fn main() -> u8 !{} { var bytes = [1_u8, 2_u8]; bytes[0_usize] = 7_u8; 0_u8 }", target).unwrap();
        assert!(
            compiled
                .program
                .functions()
                .iter()
                .flat_map(|f| f.function().blocks_ref())
                .flat_map(|b| b.instructions())
                .any(|i| matches!(
                    i.operation(),
                    Operation::Checked {
                        operation: anvl_ssa::CheckedOperation::ArrayUpdate,
                        ..
                    }
                ))
        );
        assert!(emit(&compiled.program).is_err());
    }
}

#[test]
fn accepted_repeat_source_is_rejected_by_every_emitter() {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = anvl_elaborate::compile_source(
            b"module main; fn main() -> u8 !{} { let bytes = [7_u8; 3]; 0_u8 }",
            target,
        )
        .unwrap();
        assert!(
            compiled
                .program
                .functions()
                .iter()
                .flat_map(|f| f.function().blocks_ref())
                .flat_map(|b| b.instructions())
                .any(|i| matches!(
                    i.operation(),
                    Operation::Pure {
                        operation: anvl_ssa::PureOperation::ArrayRepeat { .. },
                        ..
                    }
                ))
        );
        assert!(emit(&compiled.program).is_err());
        assert!(anvl_wasm::emit_component_core(&compiled.program).is_err());
        assert!(anvl_wasm::emit_component(&compiled.program).is_err());
    }
}

#[test]
fn verified_does_not_mean_supported_by_this_backend() {
    let rejected = anvl_elaborate::compile_source(
        b"module main; fn main() -> u8 { let x = 1_u8; let x = 2_u8; x }",
        TargetPointerWidth::W32,
    );
    assert!(
        rejected.err().unwrap().contains("N2002"),
        "existing no-shadowing semantics must remain authoritative"
    );
    assert!(
        emit(&verified(
            Constant::Unsigned {
                width: 8,
                value: 42
            },
            &[],
            256,
            false
        ))
        .is_ok()
    );
    assert!(
        emit(&verified(
            Constant::Unsigned {
                width: 8,
                value: 42
            },
            &[],
            257,
            false
        ))
        .is_err()
    );
    assert!(
        emit(&verified(
            Constant::Unsigned {
                width: 8,
                value: 42
            },
            &[],
            2,
            true
        ))
        .is_err()
    );
    assert!(
        emit(&verified(
            Constant::Unsigned {
                width: 16,
                value: 42
            },
            &[],
            1,
            false
        ))
        .is_err()
    );
    assert!(
        emit(&verified(
            Constant::Unsigned {
                width: 8,
                value: 42
            },
            &[Effect::Alloc],
            1,
            false
        ))
        .is_err()
    );
    let boolean = emit(&verified(Constant::Bool(false), &[], 1, false)).unwrap();
    assert!(boolean.decode(2).is_err());
    assert!(boolean.decode((1 << 32) | 1).is_err());
}

fn module(params: &[ValType], locals: u32, op: W<'static>, memory: bool) -> Vec<u8> {
    let mut module = Module::new();
    let mut types = TypeSection::new();
    types.ty().function(params.iter().copied(), [ValType::I64]);
    let mut functions = FunctionSection::new();
    functions.function(0);
    module.section(&types).section(&functions);
    if memory {
        let mut section = MemorySection::new();
        section.memory(MemoryType {
            minimum: 0,
            maximum: Some(1),
            memory64: false,
            shared: false,
            page_size_log2: None,
        });
        module.section(&section);
    }
    let mut exports = ExportSection::new();
    exports.export(EXPORT, ExportKind::Func, 0);
    let mut body = WasmFunction::new([(locals, ValType::I64)]);
    body.instruction(&W::I64Const(42))
        .instruction(&op)
        .instruction(&W::End);
    let mut code = CodeSection::new();
    code.function(&body);
    module.section(&exports).section(&code);
    module.finish()
}

#[test]
fn valid_wasm_can_still_violate_the_emitter_profile() {
    for bytes in [
        module(&[ValType::I64], 0, W::Return, false),
        module(&[], 4097, W::Return, false),
        module(&[], 0, W::I64Extend8S, false),
        module(&[], 0, W::Return, true),
    ] {
        wasmparser::validate(&bytes).unwrap();
        assert!(validate(&bytes).is_err());
    }
    let valid = module(&[], 0, W::Return, false);
    validate(&valid).unwrap();
    for length in 0..valid.len() {
        assert!(validate(&valid[..length]).is_err(), "truncation {length}");
    }
}
