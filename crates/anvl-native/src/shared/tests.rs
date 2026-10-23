use super::*;
use anvl_runtime::{IntegerWidth, Outcome, PanicPayload, RuntimeValue, TargetPointerWidth};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use std::num::NonZeroUsize;

fn compile(source: &str) -> anvl_ssa::VerifiedProgram {
    let mut budget =
        AdmissionBudget::new(AdmissionLimits::new(10_000_000, 1_000_000, 256).unwrap());
    anvl_elaborate::compile_source_with_admission(
        source.as_bytes(),
        TargetPointerWidth::W64,
        &mut budget,
    )
    .unwrap()
    .program
}
fn draft(source: &anvl_ssa::VerifiedProgram) -> LoweredProgram {
    lower(
        source,
        Target::WindowsX64V2,
        Limits::default(),
        NonZeroUsize::MIN,
    )
    .unwrap()
}
fn reject(source: &anvl_ssa::VerifiedProgram, mutant: LoweredProgram) {
    assert!(verify(source, mutant, Limits::default(), NonZeroUsize::MIN).is_err());
}

#[test]
fn scalar_mutations_remove_invert_and_misattribute_guards() {
    let source = compile("module main; fn main(x:u8)->u8 !{panic} {x+1_u8}");
    let original = draft(&source);
    let mut mutant = original.clone();
    let block = mutant
        .functions
        .iter_mut()
        .flat_map(|f| &mut f.blocks)
        .find(|b| matches!(b.end, End::Guard { .. }))
        .unwrap();
    let End::Guard { yes, .. } = block.end.clone() else {
        unreachable!()
    };
    block.end = End::Jump(yes);
    reject(&source, mutant);
    let mut mutant = original.clone();
    let block = mutant
        .functions
        .iter_mut()
        .flat_map(|f| &mut f.blocks)
        .find(|b| matches!(b.end, End::Guard { .. }))
        .unwrap();
    if let End::Guard { yes, no, .. } = &mut block.end {
        std::mem::swap(yes, no);
    }
    reject(&source, mutant);
    let mut mutant = original;
    let site = mutant
        .functions
        .iter_mut()
        .flat_map(|f| &mut f.sites)
        .find(|s| s.payload.is_some())
        .unwrap();
    site.payload = Some(PanicPayload::DivideByZero);
    reject(&source, mutant);
}

#[test]
fn source_binding_rejects_the_wrong_assertion_operand_and_aliased_inout() {
    let source = compile("module main; fn main(x:bool,y:bool)->u8 !{panic} {assert(x);7_u8}");
    let mut mutant = draft(&source);
    let f = &mut mutant.functions[0];
    let other = f.blocks[0].parameters[1];
    f.checks[0].predicate = Predicate::True(other);
    assert_eq!(
        verify(&source, mutant, Limits::default(), NonZeroUsize::MIN),
        Err(Error::Invalid("source check coverage"))
    );
    let source = compile(
        "module main; fn set(inout x:u8,inout y:u8){x=3_u8;y=5_u8;} fn main()->u8 !{panic} {var x=1_u8;var y=2_u8;set(inout x,inout y);x+y}",
    );
    let mut mutant = draft(&source);
    let mut changed = false;
    for op in mutant.functions.iter_mut().flat_map(|f| &mut f.operations) {
        if let Op::Call { arguments, .. } = op {
            arguments[1] = arguments[0].clone();
            changed = true;
        }
    }
    assert!(changed);
    assert_eq!(
        verify(&source, mutant, Limits::default(), NonZeroUsize::MIN),
        Err(Error::Invalid("overlapping inout arguments"))
    );
}

#[test]
fn source_value_types_cannot_be_relabelled_even_for_unused_results() {
    let source = compile("module main; fn main()->u8 !{panic} {assert(true);7_u8}");
    let mut mutant = draft(&source);
    let f = &mut mutant.functions[0];
    let Predicate::True(reg) = f.checks[0].predicate else {
        unreachable!()
    };
    f.types[reg as usize] = Some(Ty::Scalar(ScalarType::Unsigned(8)));
    assert_eq!(
        verify(&source, mutant, Limits::default(), NonZeroUsize::MIN),
        Err(Error::Invalid("source value type binding"))
    );
}

#[test]
fn source_binding_catches_an_entirely_omitted_assertion() {
    let source = compile("module main; fn main(x:bool)->u8 !{panic} {assert(x);7_u8}");
    let mut mutant = draft(&source);
    let function = &mut mutant.functions[0];
    // Remove the entire check and its metadata, then remove its dead block.
    // The remaining CFG is valid but always returns 7, even for false.
    for block in &mut function.blocks {
        if let End::Guard { yes, no, .. } = block.end.clone() {
            let _ = no;
            block.end = End::Jump(yes);
        }
    }
    function.checks.clear();
    let mut live = vec![false; function.blocks.len()];
    let mut todo = vec![0];
    while let Some(i) = todo.pop() {
        if live[i] {
            continue;
        }
        live[i] = true;
        match &function.blocks[i].end {
            End::Jump(e) => todo.push(e.target as usize),
            End::Branch { yes, no, .. } => {
                todo.push(yes.target as usize);
                todo.push(no.target as usize);
            }
            _ => {}
        }
    }
    let mut map = vec![0; live.len()];
    let mut next = 0;
    for (i, active) in live.iter().enumerate() {
        if *active {
            map[i] = next;
            next += 1;
        }
    }
    function.blocks = std::mem::take(&mut function.blocks)
        .into_iter()
        .enumerate()
        .filter(|(i, _)| live[*i])
        .map(|(_, mut b)| {
            if let End::Jump(e) = &mut b.end {
                e.target = map[e.target as usize];
            }
            b
        })
        .collect();
    assert_eq!(
        verify(&source, mutant, Limits::default(), NonZeroUsize::MIN),
        Err(Error::Invalid("source check coverage"))
    );
}

#[test]
fn nan_and_narrow_call_extension_mutations_are_rejected() {
    let source = compile("module main; fn main(x:f32)->f32 {x/x}");
    let mut mutant = draft(&source);
    for op in mutant.functions.iter_mut().flat_map(|f| &mut f.operations) {
        if let Op::CanonicalNaN { result, source } = *op {
            *op = Op::Copy { result, source };
        }
    }
    reject(&source, mutant);
    let source = compile("module main; fn id(x:i8)->i8 {x} fn main(x:i8)->i8 {id(x)}");
    let mut mutant = draft(&source);
    let mut changed = false;
    for op in mutant.functions.iter_mut().flat_map(|f| &mut f.operations) {
        if let Op::Call { arguments, .. } = op {
            arguments[0].extension = Extension::None;
            changed = true;
        }
    }
    assert!(changed);
    reject(&source, mutant);
}

#[test]
fn release_mutations_fail_verification_and_the_independent_memory_oracle() {
    let source = compile(
        "module main; fn bump(inout x:u8){x=5_u8;} fn main()->u8 {var x=1_u8;bump(inout x);x}",
    );
    let original = draft(&source);
    for duplicate in [false, true] {
        let mut mutant = original.clone();
        let mut changed = false;
        for function in &mut mutant.functions {
            if let Some(index) = function
                .operations
                .iter()
                .position(|op| matches!(op, Op::Release { .. }))
            {
                changed = true;
                let owner = function
                    .blocks
                    .iter()
                    .position(|b| b.operations.contains(&index))
                    .unwrap();
                let op = function.operations[index].clone();
                let origin = function.origins[index];
                let count = if duplicate { 2 } else { 0 };
                function
                    .operations
                    .splice(index..index + 1, std::iter::repeat_n(op, count));
                function
                    .origins
                    .splice(index..index + 1, std::iter::repeat_n(origin, count));
                let delta = count as isize - 1;
                for (i, block) in function.blocks.iter_mut().enumerate() {
                    if i == owner {
                        block.operations.end =
                            block.operations.end.checked_add_signed(delta).unwrap();
                    } else if block.operations.start > index {
                        block.operations.start =
                            block.operations.start.checked_add_signed(delta).unwrap();
                        block.operations.end =
                            block.operations.end.checked_add_signed(delta).unwrap();
                    }
                }
            }
        }
        assert!(changed);
        reject(&source, mutant.clone());
        // Test-only constructor bypass proves that observation equality cannot
        // substitute for the storage oracle, even if the verifier regresses.
        let invalid = VerifiedLoweredProgram { program: mutant };
        let result = interpret(&invalid, &[], ExecutionLimits::default());
        assert_eq!(
            result,
            Err(InterpretError::Memory(if duplicate {
                MemoryFault::DoubleFree
            } else {
                MemoryFault::Leak
            }))
        );
    }
}

#[test]
fn ties_even_mutation_is_detected_by_full_observation_comparison() {
    let source = compile("module main; fn main(x:f64)->i64 !{panic} {i64::round_from(x)}");
    let verified = verify(
        &source,
        draft(&source),
        Limits::default(),
        NonZeroUsize::MIN,
    )
    .unwrap();
    let arguments = [RuntimeValue::Float64(0.5_f64.to_bits())];
    let expected = anvl_ssa::SsaInterpreter::new(
        &source,
        anvl_runtime::MachineInput::new(
            arguments.iter().cloned(),
            [],
            [],
            anvl_runtime::MachineLimits::generous(),
        )
        .unwrap(),
    )
    .run();
    assert_eq!(
        expected.outcome(),
        Some(&Outcome::Return(RuntimeValue::Signed {
            width: IntegerWidth::W64,
            value: 1
        }))
    );
    scalar::round_even_mutation(true);
    let mutant = interpret(&verified, &arguments, ExecutionLimits::default());
    scalar::round_even_mutation(false);
    assert_ne!(mutant.unwrap(), expected);
}

#[test]
fn source_panic_cleanup_rejects_host_and_allocator_effect_mutations() {
    use anvl_ssa::{Instruction, Operation, Terminator};
    let p = compile("module main; fn main(x:u8)->u8 !{panic} {x+1_u8}");
    let original = p.functions()[0].function();
    let edge = original
        .blocks_ref()
        .iter()
        .find_map(|b| {
            if let Terminator::CheckedSwitch { panic, .. } = b.terminator() {
                Some(panic.clone())
            } else {
                None
            }
        })
        .unwrap();
    for effect in [
        Operation::HostCall {
            capability: "mutation".into(),
            operation: "forbidden".into(),
            arguments: Box::new([]),
            result_type: anvl_ssa::SsaType::Language(anvl_type::CanonicalType::Primitive(
                anvl_type::PrimitiveType::Unit,
            )),
            effect: anvl_type::Effect::Io,
        },
        Operation::Allocate {
            operation: anvl_runtime::AllocationOperation::Box,
            arguments: Box::new([]),
            result_type: anvl_ssa::SsaType::PanicInfo,
        },
    ] {
        let mut function = original.clone();
        let block = &function.blocks_ref()[edge.target().get() as usize];
        let bad = anvl_ssa::Block::new(
            block.id(),
            block.parameters().iter().cloned(),
            block
                .instructions()
                .iter()
                .cloned()
                .chain([Instruction::new([], effect, None, None)]),
            block.terminator().clone(),
        );
        function.blocks_mut()[edge.target().get() as usize] = bad;
        assert_eq!(
            source::panic_path(&function, &edge, &[], &mut Fuel(10_000)),
            Err(Error::Invalid("effect on discarded panic path"))
        );
    }
}

#[test]
fn workers_and_limit_exhaustion_are_deterministic() {
    let mut code = String::from("module main;\n");
    for i in 0..40 {
        code.push_str(&format!("fn func{i}(x:u8)->u8 !{{panic}} {{x+1_u8}}\n"));
    }
    code.push_str("fn main()->u8 !{panic} {");
    for i in 0..40 {
        code.push_str(&format!("let x{i}=func{i}(1_u8);"));
    }
    code.push_str("2_u8}");
    let source = compile(&code);
    let expected = draft(&source);
    let verified = verify(
        &source,
        expected.clone(),
        Limits::default(),
        NonZeroUsize::MIN,
    )
    .unwrap();
    for workers in [1, 2, 3, 7, 22] {
        let workers = NonZeroUsize::new(workers).unwrap();
        assert_eq!(
            lower(&source, Target::WindowsX64V2, Limits::default(), workers).unwrap(),
            expected
        );
        assert_eq!(
            verify(&source, expected.clone(), Limits::default(), workers).unwrap(),
            verified
        );
        for work in [0, 1, 40, 200, 1000, 5000] {
            let limits = Limits {
                work,
                ..Limits::default()
            };
            assert_eq!(
                lower(&source, Target::WindowsX64V2, limits, workers),
                lower(&source, Target::WindowsX64V2, limits, NonZeroUsize::MIN)
            );
            assert_eq!(
                verify(&source, expected.clone(), limits, workers),
                verify(&source, expected.clone(), limits, NonZeroUsize::MIN)
            );
        }
        for limits in [
            Limits {
                functions: 0,
                ..Limits::default()
            },
            Limits {
                blocks: 1,
                ..Limits::default()
            },
            Limits {
                values: 1,
                ..Limits::default()
            },
            Limits {
                instructions: 1,
                ..Limits::default()
            },
        ] {
            assert_eq!(
                lower(&source, Target::WindowsX64V2, limits, workers),
                lower(&source, Target::WindowsX64V2, limits, NonZeroUsize::MIN)
            );
            assert_eq!(
                verify(&source, expected.clone(), limits, workers),
                verify(&source, expected.clone(), limits, NonZeroUsize::MIN)
            );
        }
    }
}
