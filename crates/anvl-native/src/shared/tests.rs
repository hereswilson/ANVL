use super::*;
use anvl_runtime::{IntegerWidth, Outcome, PanicPayload, RuntimeValue, TargetPointerWidth};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use std::num::NonZeroUsize;

pub(super) fn compile(source: &str) -> anvl_ssa::VerifiedProgram {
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
pub(super) fn draft(source: &anvl_ssa::VerifiedProgram) -> LoweredProgram {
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
fn freestanding_width_and_backend_are_separate_admission_boundaries() {
    let source = compile("module main; fn main(x:u8)->u8 !{} { x }");
    let workers = NonZeroUsize::MIN;
    let limits = Limits::default();
    for triple in ["thumbv7m-none-eabi", "riscv32-unknown-elf"] {
        let target = llvm::target(triple).unwrap();
        assert_eq!(
            lower_and_verify(&source, target, limits, workers),
            Err(Error::Unsupported("target width"))
        );
        let mut mutant = draft(&source);
        mutant.target = target;
        reject(&source, mutant);
    }
    let hosted = verify(&source, draft(&source), limits, workers).unwrap();
    assert!(matches!(llvm::emit(&hosted), Err(Error::Unsupported(_))));
    let target = llvm::target("x86_64-pc-windows-msvc").unwrap();
    let portable = lower_and_verify(&source, target, limits, workers).unwrap();
    assert_eq!(
        portable,
        verify(
            &source,
            lower(&source, target, limits, workers).unwrap(),
            limits,
            workers
        )
        .unwrap()
    );
    #[cfg(feature = "native-dev")]
    assert!(matches!(
        native::compile(&portable, &native::Options::default()),
        Err(native::NativeError::Unsupported("LLVM-only target"))
    ));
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
    let other = f.operands(f.blocks[0].parameters).unwrap()[1];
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
    for function in &mut mutant.functions {
        for op in &function.operations {
            if let Op::Call { arguments, .. } = op {
                let start = arguments.start as usize;
                function.call_argument_data[start + 1] = function.call_argument_data[start].clone();
                changed = true;
            }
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
    f.types[reg as usize] = Some(Ty::scalar(ScalarType::Unsigned(8)));
    assert_eq!(
        verify(&source, mutant, Limits::default(), NonZeroUsize::MIN),
        Err(Error::Invalid("source value type binding"))
    );
}

#[test]
fn aggregate_layout_wire_and_origin_mutations_are_rejected() {
    let source = compile(
        "module main; struct R {a:u8,b:u64,c:u16,} fn id(x:R)->R !{} {x} fn main()->bool !{} {id(R {a:1_u8,b:2_u64,c:3_u16}).b==2_u64}",
    );
    let original = draft(&source);
    let layout = original
        .layouts
        .iter()
        .find(|l| l.definition.is_some())
        .unwrap();
    assert_eq!(
        (layout.size, layout.alignment, layout.wire),
        (24, 8, WireClass::Address)
    );
    assert_eq!(
        layout.fields.iter().map(|f| f.offset).collect::<Vec<_>>(),
        [0, 8, 16]
    );
    let mut mutant = original.clone();
    mutant
        .layouts
        .iter_mut()
        .find(|l| l.definition.is_some())
        .unwrap()
        .fields[1]
        .offset = 1;
    reject(&source, mutant);
    let mut mutant = original.clone();
    let function = mutant
        .functions
        .iter_mut()
        .find(|f| f.signature.result_wire.class == WireClass::Address)
        .unwrap();
    std::sync::Arc::make_mut(&mut function.signature)
        .result_wire
        .class = WireClass::ScalarPair;
    reject(&source, mutant);
    let mut mutant = original;
    // Functions are ordered by identity, so every rule change moves them.
    let main = mutant.entry as usize;
    mutant.functions[main].origins[0] = u32::MAX;
    reject(&source, mutant);
    assert_eq!(std::mem::size_of::<Option<Ty>>(), 4);
    assert!(std::mem::size_of::<Op>() <= 32);
}

#[test]
fn aggregate_inout_stores_precede_later_panics_and_preserve_rhs_atomicity() {
    let source = compile(
        "module main; struct R {a:u8,b:u8,} fn fail(inout x:R) !{panic} {x.a=7_u8;x.b=1_u8/0_u8;} fn main(inout x:R) !{panic} {fail(inout x);}",
    );
    let entry = source
        .functions()
        .iter()
        .find(|f| f.function().subject() == source.entry())
        .unwrap()
        .function();
    let anvl_ssa::SsaType::Language(anvl_type::CanonicalType::Nominal { symbol, .. }) =
        &entry.signature().parameters()[0]
    else {
        unreachable!()
    };
    let definition = source
        .nominal_context()
        .unwrap()
        .declaration(symbol)
        .unwrap()
        .subject()
        .clone();
    let byte = |value| RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value,
    };
    let argument = RuntimeValue::Record {
        definition: definition.clone(),
        fields: Box::new([byte(1), byte(2)]),
    };
    let expected = anvl_ssa::SsaInterpreter::new(
        &source,
        anvl_runtime::MachineInput::new(
            [argument.clone()],
            [],
            [],
            anvl_runtime::MachineLimits::generous(),
        )
        .unwrap(),
    )
    .run();
    assert_eq!(
        expected.inout_outputs(),
        &[RuntimeValue::Record {
            definition,
            fields: Box::new([byte(7), byte(2)])
        }]
    );
    assert!(
        matches!(expected.outcome(), Some(Outcome::Panic(info)) if info.payload()==&PanicPayload::DivideByZero)
    );
    let verified = verify(
        &source,
        draft(&source),
        Limits::default(),
        NonZeroUsize::MIN,
    )
    .unwrap();
    assert_eq!(
        interpret(&verified, &[argument], ExecutionLimits::default()).unwrap(),
        expected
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
    for function in &mut mutant.functions {
        for op in &function.operations {
            if let Op::Call { arguments, .. } = op {
                function.call_argument_data[arguments.start as usize].extension = Extension::None;
                changed = true;
            }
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
        let values = function
            .blocks_ref()
            .iter()
            .flat_map(|b| {
                b.parameters()
                    .iter()
                    .chain(b.instructions().iter().flat_map(|i| i.results()))
            })
            .map(|d| d.id().get() as usize + 1)
            .max()
            .unwrap_or(0);
        let mut paths = source::PanicPaths::new(values, function.blocks_ref().len());
        assert_eq!(
            paths.check(&function, &edge, &[], &mut Fuel(10_000)),
            Err(Error::Invalid("effect on discarded panic path"))
        );
    }
}

#[test]
fn workers_and_limit_exhaustion_are_deterministic() {
    for family in 0..4 {
        let records = family == 1;
        let enums = family == 2;
        let arrays = family == 3;
        let mut code = String::from("module main;\n");
        if records {
            code.push_str("struct R {n:u8,}\n");
        }
        if enums {
            code.push_str("enum E {A(u8),B,}\n");
        }
        for i in 0..if arrays { 20 } else { 40 } {
            code.push_str(&if enums {format!("fn func{i}(x:E)->E !{{panic}} {{match x {{E::A(n)=>E::A(n+1_u8),E::B=>E::B,}}}}\n")} else if records {
                format!("fn func{i}(x:R)->R !{{panic}} {{R {{n:x.n+1_u8}}}}\n")
            } else if arrays {format!("fn func{i}(x:[u8;2])->[u8;2] !{{panic}} {{[x[0]+1_u8,x[1]]}}\n")} else {
                format!("fn func{i}(x:u8)->u8 !{{panic}} {{x+1_u8}}\n")
            });
        }
        code.push_str("fn main()->u8 !{panic} {");
        for i in 0..if arrays { 20 } else { 40 } {
            code.push_str(&if enums {
                format!("let x{i}=func{i}(E::A(1_u8));")
            } else if records {
                format!("let x{i}=func{i}(R {{n:1_u8}});")
            } else if arrays {
                format!("let x{i}=func{i}([1_u8,2_u8]);")
            } else {
                format!("let x{i}=func{i}(1_u8);")
            });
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
            assert_eq!(
                lower_and_verify(&source, Target::WindowsX64V2, Limits::default(), workers)
                    .unwrap(),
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
                assert_eq!(
                    lower_and_verify(&source, Target::WindowsX64V2, limits, workers),
                    lower_and_verify(&source, Target::WindowsX64V2, limits, NonZeroUsize::MIN)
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
                assert_eq!(
                    lower_and_verify(&source, Target::WindowsX64V2, limits, workers),
                    lower_and_verify(&source, Target::WindowsX64V2, limits, NonZeroUsize::MIN)
                );
            }
        }
    }
}

#[test]
fn compact_origins_preserve_all_optional_field_states() {
    let values = [None, Some(0), Some(1), Some(u32::MAX)];
    for node in values {
        for provenance in values {
            for other_node in values {
                for other_provenance in values {
                    assert_eq!(
                        Origin::new(node, provenance) == Origin::new(other_node, other_provenance),
                        (node, provenance) == (other_node, other_provenance)
                    );
                }
            }
        }
    }
    assert_eq!(std::mem::size_of::<Origin>(), 12);
    assert_eq!(Origin::default(), Origin::new(None, None));
}

#[test]
fn dense_call_sites_reject_a_different_same_shape_callee() {
    let source = compile(
        "module main; fn first(x:u8)->u8 {x} fn second(x:u8)->u8 {7_u8} fn main()->u8 !{panic} {first(3_u8)+second(5_u8)}",
    );
    let mut mutant = draft(&source);
    let f = mutant
        .functions
        .iter_mut()
        .find(|f| f.subject == *source.entry())
        .unwrap();
    let targets = f
        .operations
        .iter()
        .filter_map(|op| {
            if let Op::Call { function, .. } = op {
                Some(*function)
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    assert_eq!(targets.len(), 2);
    assert_ne!(targets[0], targets[1]);
    let Op::Call { function, .. } = f
        .operations
        .iter_mut()
        .find(|op| matches!(op, Op::Call { .. }))
        .unwrap()
    else {
        unreachable!()
    };
    *function = targets[1];
    assert_eq!(
        verify(&source, mutant, Limits::default(), NonZeroUsize::MIN),
        Err(Error::Invalid("call source binding"))
    );
}

#[test]
fn explicit_enum_layout_facts_and_guard_mutations_are_discriminated() {
    let source = compile(
        "module main; enum Wide {Empty,Data(u128),} fn main()->bool {let o:Option<u64> =Option::Some(1_u64);let r:Result<u32,u32> =Result::Err(2_u32);let e=Wide::Empty;o==Option::Some(1_u64) && r==Result::Err(2_u32) && e==Wide::Empty}",
    );
    let program = draft(&source);
    for layout in &program.layouts {
        if let Some(schema) = &layout.enum_schema {
            match schema.variants[0].name.as_ref() {
                "None" | "Some" => {
                    assert_eq!(
                        (layout.size, layout.alignment, schema.payload_offset),
                        (16, 8, 8)
                    );
                    assert_eq!(layout.wire, WireClass::ScalarPair);
                }
                "Ok" => {
                    assert_eq!(
                        (layout.size, layout.alignment, schema.payload_offset),
                        (8, 4, 4)
                    );
                    assert_eq!(layout.wire, WireClass::ScalarPair);
                }
                "Empty" => {
                    assert_eq!(
                        (layout.size, layout.alignment, schema.payload_offset),
                        (32, 16, 16)
                    );
                    assert_eq!(layout.wire, WireClass::Address);
                }
                _ => {}
            }
        }
    }
    let source = compile(
        "module main; enum E {A(u8),B(u8),} fn main()->u8 !{panic} {match E::A(7_u8) {E::A(n)=>n,E::B(n)=>n+1_u8,}}",
    );
    let original = draft(&source);
    let mut mutant = original.clone();
    let f = &mut mutant.functions[0];
    let guard = f
        .operations
        .iter()
        .find_map(|op| {
            if let Op::Payload { guard, .. } = op {
                Some(*guard)
            } else {
                None
            }
        })
        .unwrap();
    let block = f
        .blocks
        .iter_mut()
        .find(|b| matches!(b.end,End::Branch {condition,..} if condition==guard))
        .unwrap();
    let End::Branch { yes, no, .. } = &mut block.end else {
        unreachable!()
    };
    std::mem::swap(yes, no);
    assert_eq!(
        verify(&source, mutant, Limits::default(), NonZeroUsize::MIN),
        Err(Error::Invalid("payload guard premises"))
    );
    let mut mutant = original.clone();
    let Op::Variant { ordinal, .. } = mutant.functions[0]
        .operations
        .iter_mut()
        .find(|op| matches!(op, Op::Variant { .. }))
        .unwrap()
    else {
        unreachable!()
    };
    *ordinal = 99;
    reject(&source, mutant);
    let expected = interpret(
        &verify(
            &source,
            original.clone(),
            Limits::default(),
            NonZeroUsize::MIN,
        )
        .unwrap(),
        &[],
        ExecutionLimits::default(),
    )
    .unwrap();
    assert_eq!(
        expected.outcome(),
        Some(&Outcome::Return(RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value: 7
        }))
    );
    let mut mutant = original;
    let Op::Variant { ordinal, .. } = mutant.functions[0]
        .operations
        .iter_mut()
        .find(|op| matches!(op, Op::Variant { .. }))
        .unwrap()
    else {
        unreachable!()
    };
    *ordinal = 1;
    let mutant = verify(&source, mutant, Limits::default(), NonZeroUsize::MIN).unwrap();
    assert_ne!(
        interpret(&mutant, &[], ExecutionLimits::default()).unwrap(),
        expected
    );
}

#[test]
fn exact_checked_casts_require_the_true_fit_edge() {
    let source = compile("module main; fn main(x:u16)->Option<u8> {u8::checked_from(x)}");
    let mut mutant = draft(&source);
    let f = &mut mutant.functions[0];
    let guard = f
        .operations
        .iter()
        .find_map(|op| {
            if let Op::CheckedCast { guard, .. } = op {
                Some(*guard)
            } else {
                None
            }
        })
        .unwrap();
    let block = f
        .blocks
        .iter_mut()
        .find(|b| matches!(b.end,End::Branch {condition,..} if condition==guard))
        .unwrap();
    let End::Branch { yes, no, .. } = &mut block.end else {
        unreachable!()
    };
    std::mem::swap(yes, no);
    assert_eq!(
        verify(&source, mutant, Limits::default(), NonZeroUsize::MIN),
        Err(Error::Invalid("checked cast guard premises"))
    );
}

#[test]
fn enum_inout_stores_precede_later_panic_and_malformed_entries_fail_admission() {
    let source = compile(
        "module main; fn set(inout x:Option<u32>) {x=Option::Some(9_u32);} fn main(inout mark:u32,z:u8)->u8 !{panic} {var e:Option<u32> =Option::None;set(inout e);match e {Option::Some(n)=>{mark=n;1_u8/z},Option::None=>0_u8,}}",
    );
    let arguments = [
        RuntimeValue::Unsigned {
            width: IntegerWidth::W32,
            value: 0,
        },
        RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value: 0,
        },
    ];
    let expected = anvl_ssa::SsaInterpreter::new(
        &source,
        anvl_runtime::MachineInput::new(
            arguments.clone(),
            [],
            [],
            anvl_runtime::MachineLimits::generous(),
        )
        .unwrap(),
    )
    .run();
    assert!(
        matches!(expected.outcome(),Some(Outcome::Panic(p)) if p.payload()==&PanicPayload::DivideByZero)
    );
    assert_eq!(
        expected.inout_outputs(),
        &[RuntimeValue::Unsigned {
            width: IntegerWidth::W32,
            value: 9
        }]
    );
    let verified = lower_and_verify(
        &source,
        Target::WindowsX64V2,
        Limits::default(),
        NonZeroUsize::MIN,
    )
    .unwrap();
    assert_eq!(
        interpret(&verified, &arguments, ExecutionLimits::default()).unwrap(),
        expected
    );
    let source = compile("module main; fn main(x:Option<u8>)->bool {x==Option::None}");
    let definition = source
        .nominal_context()
        .unwrap()
        .builtin_subject("Option")
        .unwrap()
        .clone();
    let verified = lower_and_verify(
        &source,
        Target::WindowsX64V2,
        Limits::default(),
        NonZeroUsize::MIN,
    )
    .unwrap();
    for input in [
        RuntimeValue::Variant {
            definition: definition.clone(),
            variant_ordinal: 99,
            payload: None,
        },
        RuntimeValue::Variant {
            definition,
            variant_ordinal: 0,
            payload: Some(Box::new(RuntimeValue::Bool(true))),
        },
    ] {
        assert_eq!(
            interpret(&verified, &[input], ExecutionLimits::default()),
            Err(InterpretError::Input)
        );
    }
}

#[test]
fn heap_drop_mutations_are_rejected_and_independently_fault_in_the_oracle() {
    let source = compile(
        r#"module main; fn main()->usize !{alloc} {let s=text::concat("left","right");text::byte_len(s)}"#,
    );
    let original = draft(&source);
    for count in [0, 2] {
        let mut mutant = original.clone();
        let f = &mut mutant.functions[0];
        let owned = f
            .operations
            .iter()
            .find_map(|op| {
                if let Op::TextLength { source, .. } = op {
                    Some(*source)
                } else {
                    None
                }
            })
            .unwrap();
        let i = f
            .operations
            .iter()
            .position(|op| matches!(op,Op::Drop {value,..} if *value==owned))
            .unwrap();
        let owner = f
            .blocks
            .iter()
            .position(|b| b.operations.contains(&i))
            .unwrap();
        let op = f.operations[i].clone();
        let origin = f.origins[i];
        f.operations
            .splice(i..i + 1, std::iter::repeat_n(op, count));
        f.origins
            .splice(i..i + 1, std::iter::repeat_n(origin, count));
        let delta = count as isize - 1;
        for (j, b) in f.blocks.iter_mut().enumerate() {
            if j == owner {
                b.operations.end = b.operations.end.checked_add_signed(delta).unwrap();
            } else if b.operations.start > i {
                b.operations.start = b.operations.start.checked_add_signed(delta).unwrap();
                b.operations.end = b.operations.end.checked_add_signed(delta).unwrap();
            }
        }
        reject(&source, mutant.clone());
        assert_eq!(
            interpret(
                &VerifiedLoweredProgram { program: mutant },
                &[],
                ExecutionLimits::default()
            ),
            Err(InterpretError::Memory(if count == 0 {
                MemoryFault::Leak
            } else {
                MemoryFault::DoubleFree
            }))
        );
    }
}
#[test]
fn requests_require_the_capacity_check_and_allocation_success_guard() {
    let source = compile(r#"module main; fn main()->text !{alloc} {text::concat("a","b")}"#);
    let original = draft(&source);
    let mut mutant = original.clone();
    let f = &mut mutant.functions[0];
    let extent = f
        .operations
        .iter()
        .find_map(|op| match op {
            Op::Request { extent, .. } => Some(*extent),
            _ => None,
        })
        .unwrap();
    let op = f
        .operations
        .iter_mut()
        .find(|op| matches!(op,Op::CheckedCast {result,..} if *result==extent))
        .unwrap();
    *op = Op::constant(extent, 2);
    assert_eq!(
        verify(&source, mutant, Limits::default(), NonZeroUsize::MIN),
        Err(Error::Invalid("request before capacity check"))
    );
    let mut mutant = original;
    for op in &mut mutant.functions[0].operations {
        if let Op::Succeeded { result, .. } = *op {
            *op = Op::constant(result, 1);
        }
    }
    reject(&source, mutant);
}

fn affine_array_program() -> anvl_ssa::VerifiedProgram {
    use anvl_runtime::{
        BinderId, EXECUTABLE_GRAPH_SCHEMA, ExecutableDefinition, ExecutableGraphBuilder as G,
        ExecutableNodeFacts as F, SemanticOp as S,
    };
    use anvl_semantic::{AccessTransition, ValueCategory};
    use anvl_type::{CanonicalType as T, Effect, PrimitiveType as P};
    let seed = compile("module main; fn main() !{alloc} {}");
    let owner = seed.entry().clone();
    let context = seed.nominal_context().unwrap();
    let mut graph = G::new(EXECUTABLE_GRAPH_SCHEMA).nominal_context(context);
    let facts = |ty, effects: Vec<Effect>, i| {
        F::new(ty, effects, ValueCategory::Value, AccessTransition::None, i)
    };
    let mut elements = Vec::new();
    for (i, text) in ["first", "second"].into_iter().enumerate() {
        let literal = graph
            .add_typed_node(
                owner.clone(),
                facts(T::Primitive(P::Text), vec![], i as u32 * 2),
                S::Literal(RuntimeValue::Text(text.into())),
            )
            .unwrap();
        let value = graph
            .add_typed_node(
                owner.clone(),
                facts(T::Primitive(P::Text), vec![Effect::Alloc], i as u32 * 2 + 1),
                S::Allocate {
                    operation: anvl_runtime::AllocationOperation::TextClone,
                    arguments: Box::new([literal]),
                },
            )
            .unwrap();
        elements.push(value);
    }
    let array = graph
        .add_typed_node(
            owner.clone(),
            facts(
                T::Array {
                    element: Box::new(T::Primitive(P::Text)),
                    length: 2,
                },
                vec![Effect::Alloc],
                4,
            ),
            S::Array(elements.into_boxed_slice()),
        )
        .unwrap();
    let unit = graph
        .add_typed_node(
            owner.clone(),
            facts(T::Primitive(P::Unit), vec![], 5),
            S::Literal(RuntimeValue::Unit),
        )
        .unwrap();
    let root = graph
        .add_typed_node(
            owner.clone(),
            facts(T::Primitive(P::Unit), vec![Effect::Alloc], 6),
            S::Let {
                binder: BinderId::new(owner.clone(), 0, 0),
                initializer: array,
                body: unit,
                affine: true,
            },
        )
        .unwrap();
    let entry = graph
        .add_definition(ExecutableDefinition::new(owner, [], root))
        .unwrap();
    let graph = graph.finish(entry).unwrap();
    anvl_ssa::lower_program(
        &graph,
        [(
            entry,
            anvl_ssa::LoweringSignature::new(
                [],
                anvl_ssa::SsaType::Language(T::Primitive(P::Unit)),
                [Effect::Alloc],
            ),
        )],
        anvl_elaborate::CompilationLimits::default().ssa,
    )
    .unwrap()
}
#[test]
fn affine_array_drop_loop_releases_every_initialized_element_once() {
    let source = affine_array_program();
    let original = draft(&source);
    let input =
        anvl_runtime::MachineInput::new([], [], [], anvl_runtime::MachineLimits::generous())
            .unwrap()
            .with_sufficient_resources();
    let expected = anvl_ssa::SsaInterpreter::new(&source, input.clone()).run();
    assert_eq!(
        expected.outcome(),
        Some(&Outcome::Return(RuntimeValue::Unit))
    );
    assert_eq!(expected.allocation_events().len(), 2);
    for workers in [1, 2, 3, 7, 22] {
        let workers = NonZeroUsize::new(workers).unwrap();
        let verified = verify(&source, original.clone(), Limits::default(), workers).unwrap();
        assert_eq!(
            lower_and_verify(&source, Target::WindowsX64V2, Limits::default(), workers).unwrap(),
            verified
        );
        assert_eq!(
            interpret_with_input(&verified, &input, ExecutionLimits::default()).unwrap(),
            expected
        );
    }
    let mut mutant = original;
    // Retaining one element simulates an omitted iteration in the drop loop.
    mutant.functions[0].drop_masks[0] = Box::new([Box::new([anvl_ssa::PatternStep::Tuple(0)])]);
    reject(&source, mutant.clone());
    assert_eq!(
        interpret_with_input(
            &VerifiedLoweredProgram { program: mutant },
            &input,
            ExecutionLimits::default()
        ),
        Err(InterpretError::Memory(MemoryFault::Leak))
    );
}
#[test]
fn array_bounds_stride_and_nested_guard_mutations_fail_closed() {
    let source = compile(
        "module main; fn main(inout a:[[[u8;2];2];2],i:usize,j:usize,k:usize)->u8 !{panic} {a[i][j][k]=9_u8;a[i][j][k]}",
    );
    let original = draft(&source);
    let mut mutant = original.clone();
    for op in &mut mutant.functions[0].operations {
        if let Op::Index { guard, .. } = op {
            *guard = u32::MAX;
            break;
        }
    }
    reject(&source, mutant);
    let mut mutant = original;
    mutant
        .layouts
        .iter_mut()
        .find_map(|l| l.array.as_mut())
        .unwrap()
        .stride = 0;
    reject(&source, mutant);
}

#[test]
fn verified_ssa_text_patterns_preserve_nested_literal_bytes() {
    use anvl_runtime::{
        CheckedPattern as P, EXECUTABLE_GRAPH_SCHEMA, ExecutableDefinition,
        ExecutableGraphBuilder as G, ExecutableNodeFacts as F, MatchArm, SemanticOp as S,
    };
    use anvl_semantic::{AccessTransition, ValueCategory};
    use anvl_type::{CanonicalType as T, PrimitiveType as K};
    let seed = compile("module main; fn main()->u8 {7_u8}");
    let owner = seed.entry().clone();
    let mut graph =
        G::new(EXECUTABLE_GRAPH_SCHEMA).nominal_context(seed.nominal_context().unwrap());
    let facts = |ty, i| F::new(ty, [], ValueCategory::Value, AccessTransition::None, i);
    let mut nodes = Vec::new();
    for (i, text) in ["é", "🦀"].into_iter().enumerate() {
        nodes.push(
            graph
                .add_typed_node(
                    owner.clone(),
                    facts(T::Primitive(K::Text), i as u32),
                    S::Literal(RuntimeValue::Text(text.into())),
                )
                .unwrap(),
        );
    }
    let tuple = graph
        .add_typed_node(
            owner.clone(),
            facts(
                T::Tuple(Box::new([T::Primitive(K::Text), T::Primitive(K::Text)])),
                2,
            ),
            S::Tuple(nodes.into()),
        )
        .unwrap();
    let yes = graph
        .add_typed_node(
            owner.clone(),
            facts(T::Primitive(K::U8), 3),
            S::Literal(RuntimeValue::Unsigned {
                width: IntegerWidth::W8,
                value: 7,
            }),
        )
        .unwrap();
    let no = graph
        .add_typed_node(
            owner.clone(),
            facts(T::Primitive(K::U8), 4),
            S::Literal(RuntimeValue::Unsigned {
                width: IntegerWidth::W8,
                value: 0,
            }),
        )
        .unwrap();
    let body = graph
        .add_typed_node(
            owner.clone(),
            facts(T::Primitive(K::U8), 5),
            S::Match {
                scrutinee: tuple,
                arms: Box::new([
                    MatchArm::new(
                        P::Tuple(Box::new([
                            P::Literal(RuntimeValue::Text("é".into())),
                            P::Literal(RuntimeValue::Text("🦀".into())),
                        ])),
                        None,
                        yes,
                    ),
                    MatchArm::new(P::Wildcard, None, no),
                ]),
            },
        )
        .unwrap();
    let entry = graph
        .add_definition(ExecutableDefinition::new(owner, [], body))
        .unwrap();
    let graph = graph.finish(entry).unwrap();
    let source = anvl_ssa::lower_program(
        &graph,
        [(
            entry,
            anvl_ssa::LoweringSignature::new(
                [],
                anvl_ssa::SsaType::Language(T::Primitive(K::U8)),
                [],
            ),
        )],
        anvl_elaborate::CompilationLimits::default().ssa,
    )
    .unwrap();
    let verified = lower_and_verify(
        &source,
        Target::WindowsX64V2,
        Limits::default(),
        NonZeroUsize::MIN,
    )
    .unwrap();
    assert_eq!(
        interpret(&verified, &[], ExecutionLimits::default())
            .unwrap()
            .outcome(),
        Some(&Outcome::Return(RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value: 7
        }))
    );
}

#[test]
fn forwarded_accesses_cannot_swap_distinct_same_typed_storage() {
    let source = compile(
        "module main; fn set(inout a:u8,inout b:u8,n:u8) !{panic} {a=n;b=7_u8;} fn main()->u8 !{panic} {var a=1_u8;var b=2_u8;set(inout a,inout b,[3_u8][0]);a+b}",
    );
    let original = draft(&source);
    let verified = verify(
        &source,
        original.clone(),
        Limits::default(),
        NonZeroUsize::MIN,
    )
    .unwrap();
    assert_eq!(
        interpret(&verified, &[], ExecutionLimits::default())
            .unwrap()
            .outcome(),
        Some(&Outcome::Return(RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value: 10
        }))
    );
    let mut mutant = original;
    let f = mutant
        .functions
        .iter_mut()
        .find(|f| &f.subject == source.entry())
        .unwrap();
    let args = f
        .operations
        .iter()
        .find_map(|op| {
            if let Op::Call { arguments, .. } = op {
                Some(*arguments)
            } else {
                None
            }
        })
        .unwrap();
    f.call_argument_data
        .swap(args.start as usize, args.start as usize + 1);
    assert_eq!(
        verify(&source, mutant, Limits::default(), NonZeroUsize::MIN),
        Err(Error::Invalid("call access source binding"))
    );
}

#[test]
fn instance_keys_ignore_nominal_names_alias_topology_and_unused_drop_routines() {
    let source = compile(
        "module main; struct R {n:u8,} struct S {n:u8,} struct T {n:u8,} struct A {x:R,y:R,} struct B {x:S,y:T,} fn id<U>(take x:U)->U {take x} fn main()->u8 !{panic} {let a=id(A {x:R {n:1_u8},y:R {n:2_u8}});let b=id(B {x:S {n:3_u8},y:T {n:4_u8}});a.x.n+b.y.n}",
    );
    let original = draft(&source);
    let copies = original
        .functions
        .iter()
        .filter(|f| f.instance_key.is_some())
        .collect::<Vec<_>>();
    assert_eq!(copies.len(), 2);
    assert_ne!(copies[0].subject, copies[1].subject);
    assert_eq!(copies[0].instance_key, copies[1].instance_key);
    let source = compile(
        "module main; struct A {a:u8,b:u64,c:u8,} struct B {a:u64,b:u8,c:u64,} struct Marker<T> {} fn tag<T>(x:Marker<T>)->u8 {1_u8} fn main()->u8 !{panic} {let a:Marker<A> =Marker {};let b:Marker<B> =Marker {};let c:Marker<Box<text>> =Marker {};tag(a)+tag(b)+tag(c)} ",
    );
    let raw = draft(&source);
    let copies = raw
        .functions
        .iter()
        .filter_map(|f| f.instance_key.as_deref())
        .collect::<Vec<_>>();
    assert_eq!(copies.len(), 3);
    assert!(
        copies
            .iter()
            .all(|k| k.routines.iter().all(|r| r.kind != keys::Kind::Drop))
    );
    let records = copies
        .iter()
        .filter(|k| k.arguments[0].size == 24)
        .collect::<Vec<_>>();
    assert_eq!(records.len(), 2);
    assert_eq!(records[0], records[1]);
}
#[test]
fn recursive_drop_and_enum_keys_are_structural_but_keep_tag_meaning() {
    let source = compile(
        "module main; enum A {Nil,Next(Box<A>),} enum B {End,Cons(Box<B>),} fn dispose<T>(take x:T) {} fn main() !{alloc} {dispose(A::Next(box(A::Nil)));dispose(B::Cons(box(B::End)));}",
    );
    let original = draft(&source);
    let copies = original
        .functions
        .iter()
        .filter_map(|f| f.instance_key.as_deref())
        .collect::<Vec<_>>();
    assert_eq!(copies.len(), 2);
    assert_eq!(copies[0], copies[1]);
    assert!(
        copies[0]
            .routines
            .iter()
            .any(|r| r.kind == keys::Kind::Drop)
    );
    let source = compile(
        "module main; enum A {A(u8),B,} enum B {X(u8),Y,} enum C {Y,X(u8),} fn id<T>(take x:T)->T {take x} fn main() {let a=id(A::A(1_u8));let b=id(B::X(2_u8));let c=id(C::X(3_u8));}",
    );
    let original = draft(&source);
    let copies = original
        .functions
        .iter()
        .filter_map(|f| f.instance_key.as_deref())
        .collect::<Vec<_>>();
    assert_eq!(copies.len(), 3);
    let equal_pairs = (0..3)
        .flat_map(|i| (i + 1..3).map(move |j| (i, j)))
        .filter(|(i, j)| copies[*i] == copies[*j])
        .count();
    assert_eq!(equal_pairs, 1);
}
#[test]
fn key_omissions_and_digest_preserving_corruption_fail_verification() {
    let source = compile("module main; fn id<T>(take x:T)->T {take x} fn main()->u8 {id(7_u8)}");
    let original = draft(&source);
    let mut mutant = original.clone();
    mutant
        .functions
        .iter_mut()
        .find(|f| f.instance_key.is_some())
        .unwrap()
        .instance_key = None;
    reject(&source, mutant);
    let mut mutant = original;
    let key = mutant
        .functions
        .iter_mut()
        .find_map(|f| f.instance_key.as_deref_mut())
        .unwrap();
    let routine = std::sync::Arc::make_mut(&mut key.routines[0]);
    let digest = routine.digest;
    routine.fields = std::sync::Arc::from([255u8]);
    assert_eq!(routine.digest, digest);
    reject(&source, mutant);
}
#[test]
fn callable_target_signature_effects_and_indirect_operands_are_source_bound() {
    let source = compile(
        "module main; fn first(x:i8)->i8 {x} fn second(x:i8)->i8 {7_i8} fn main()->i8 {let f=first;let g=second;f(-3_i8)}",
    );
    let original = draft(&source);
    let mut mutant = original.clone();
    let f = mutant
        .functions
        .iter_mut()
        .find(|f| &f.subject == source.entry())
        .unwrap();
    let values = f
        .operations
        .iter()
        .filter_map(|op| {
            if let Op::Function { result, .. } = op {
                Some(*result)
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    assert_eq!(values.len(), 2);
    for op in &mut f.operations {
        if let Op::Call {
            function: Callee::Indirect(value),
            ..
        } = op
        {
            *value = values[1];
            break;
        }
    }
    reject(&source, mutant);
    let mut mutant = original.clone();
    let f = mutant
        .functions
        .iter_mut()
        .find(|f| &f.subject == source.entry())
        .unwrap();
    for argument in &mut f.call_argument_data {
        if argument.extension == Extension::Sign {
            argument.extension = Extension::None;
            break;
        }
    }
    reject(&source, mutant);
    let mut mutant = original;
    mutant.functions[0].effects ^= 4;
    reject(&source, mutant);
}

#[test]
fn generic_and_callable_keys_and_mid_stage_budgets_are_deterministic() {
    for generic in [false, true] {
        let mut code = String::from("module main; fn inc(x:u8)->u8 !{panic} {x+1_u8} ");
        if generic {
            code.push_str("fn id<T>(take x:T)->T {take x} ");
        }
        for i in 0..20 {
            if generic {
                code.push_str(&format!("struct R{i} {{n:u8,}} "));
            } else {
                code.push_str(&format!(
                    "fn apply{i}(f:fn(u8)->u8 !{{panic}},x:u8)->u8 !{{panic}} {{f(x)}} "
                ));
            }
        }
        code.push_str("fn main() !{panic} {");
        for i in 0..20 {
            code.push_str(&if generic {
                format!("let x{i}=id(R{i} {{n:1_u8}});")
            } else {
                format!("let x{i}=apply{i}(inc,1_u8);")
            });
        }
        code.push('}');
        let source = compile(&code);
        let original = draft(&source);
        let expected = verify(
            &source,
            original.clone(),
            Limits::default(),
            NonZeroUsize::MIN,
        )
        .unwrap();
        for n in [1, 2, 3, 7, 22] {
            let workers = NonZeroUsize::new(n).unwrap();
            assert_eq!(
                lower_and_verify(&source, Target::WindowsX64V2, Limits::default(), workers)
                    .unwrap(),
                expected
            );
            for work in [0, 1, 80, 1000, 5000, 10000, 20000, 50000] {
                let limits = Limits {
                    work,
                    ..Limits::default()
                };
                assert_eq!(
                    lower(&source, Target::WindowsX64V2, limits, workers),
                    lower(&source, Target::WindowsX64V2, limits, NonZeroUsize::MIN)
                );
                assert_eq!(
                    verify(&source, original.clone(), limits, workers),
                    verify(&source, original.clone(), limits, NonZeroUsize::MIN)
                );
                assert_eq!(
                    lower_and_verify(&source, Target::WindowsX64V2, limits, workers),
                    lower_and_verify(&source, Target::WindowsX64V2, limits, NonZeroUsize::MIN)
                );
            }
        }
    }
}
