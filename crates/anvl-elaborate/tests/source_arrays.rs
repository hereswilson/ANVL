use anvl_elaborate::compile_source;
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue,
    TargetPointerWidth,
};
use anvl_ssa::SsaInterpreter;

fn run_checked(
    compiled: anvl_elaborate::Compilation,
    values: impl IntoIterator<Item = RuntimeValue>,
) -> anvl_runtime::SemanticObservation {
    use anvl_runtime::ValidatedValue;
    use anvl_semantic::{AdmissionBudget, AdmissionLimits};
    use anvl_type::CanonicalType;
    let mut budget = AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
    let program = compiled.program.admit(&mut budget).unwrap();
    let target = program.target_pointer_width();
    let context = program.nominal_context().unwrap();
    let CanonicalType::Function { parameters, .. } =
        context.function_type(program.entry()).unwrap()
    else {
        panic!("entry must be a checked function")
    };
    let values = values.into_iter().collect::<Vec<_>>();
    assert_eq!(values.len(), parameters.len());
    let typed = values
        .into_iter()
        .zip(parameters)
        .map(|(value, parameter)| {
            let ty = context
                .instantiate_closed_type(&parameter.ty, &[], u16::from(target.bits()), &mut budget)
                .unwrap();
            ValidatedValue::from_untyped(value, ty, context.clone(), target, &mut budget).unwrap()
        })
        .collect();
    let input = MachineInput::from_typed(
        typed,
        [],
        [],
        MachineLimits::generous(),
        context,
        program.entry(),
        target,
        &mut budget,
    )
    .unwrap();
    let direct = Interpreter::new_with_admitted_input(&compiled.graph, input.clone())
        .unwrap()
        .run()
        .semantic_observation();
    let ssa = SsaInterpreter::new_with_admitted_input(&program, input)
        .unwrap()
        .run();
    assert_eq!(direct, ssa);
    direct
}

#[test]
fn grouping_does_not_confuse_nested_commas_with_tuple_syntax() {
    for (source, expected) in [
        (
            "module main; fn add(left: u32, right: u32) -> u32 !{panic} { left + right } fn main() -> u32 !{panic} { (add(1_u32, 2_u32)) }",
            3,
        ),
        (
            "module main; fn main() -> u32 !{panic} { ([4_u32, 5_u32])[1_usize] }",
            5,
        ),
        (
            "module main; struct Pair { left: u32, right: u32, } fn main() -> u32 !{} { (Pair { left: 6_u32, right: 7_u32, }).right }",
            7,
        ),
    ] {
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let compiled = compile_source(source.as_bytes(), target).unwrap();
            let observation = run_checked(compiled, []);
            assert!(observation.complete());
            assert_eq!(observation.invalid(), None);
            assert_eq!(observation.limit(), None);
            assert_eq!(
                observation.outcome(),
                Some(&Outcome::Return(RuntimeValue::Unsigned {
                    width: IntegerWidth::W32,
                    value: expected,
                }))
            );
        }
    }
    for source in [
        "module main; fn main() -> u32 !{} { let tuple = (1_u32,); 0_u32 }",
        "module main; fn main() -> u32 !{} { let tuple = (1_u32, 2_u32,); 0_u32 }",
    ] {
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let compiled = compile_source(source.as_bytes(), target).unwrap();
            let observation = run_checked(compiled, []);
            assert_eq!(
                observation.outcome(),
                Some(&Outcome::Return(RuntimeValue::Unsigned {
                    width: IntegerWidth::W32,
                    value: 0
                }))
            );
        }
    }
}

#[test]
fn chained_indices_evaluate_once_and_stop_at_first_bounds_failure() {
    for (row, column, expected_count, panics) in
        [(0, 1, 12, false), (0, 2, 12, true), (2, 1, 1, true)]
    {
        let source = format!(
            "module main; fn row(inout count: u32) -> usize !{{panic}} {{ count = count * 10_u32 + 1_u32; {row}_usize }} fn column(inout count: u32) -> usize !{{panic}} {{ count = count * 10_u32 + 2_u32; {column}_usize }} fn main(inout count: u32) -> u32 !{{panic}} {{ let rows = [[1_u32, 2_u32], [3_u32, 4_u32]]; rows[row(inout count)][column(inout count)] }}"
        );
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let compiled = compile_source(source.as_bytes(), target).unwrap();
            let value = |value| RuntimeValue::Unsigned {
                width: IntegerWidth::W32,
                value,
            };
            let direct = run_checked(compiled, [value(0)]);
            assert!(direct.complete());
            if panics {
                assert!(matches!(direct.outcome(), Some(Outcome::Panic(_))));
            } else {
                assert_eq!(direct.outcome(), Some(&Outcome::Return(value(2))));
            }
            assert_eq!(direct.inout_outputs(), &[value(expected_count)]);
        }
    }
}

#[test]
fn nested_copy_arrays_preserve_value_independence() {
    let source = b"module main; fn identity(rows: [[u32; 2]; 2]) -> [[u32; 2]; 2] !{} { rows } fn main() -> u32 !{panic} { var rows = identity([[1_u32, 2_u32], [3_u32, 4_u32]]); let original = rows; rows[0_usize] = [5_u32, 6_u32]; original[0_usize][0_usize] + rows[0_usize][1_usize] + rows[1_usize][0_usize] }";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(source, target).unwrap();
        let direct = run_checked(compiled, []);
        assert!(direct.complete());
        assert_eq!(
            direct.outcome(),
            Some(&Outcome::Return(RuntimeValue::Unsigned {
                width: IntegerWidth::W32,
                value: 10,
            }))
        );
    }
}

#[test]
fn numeric_array_updates_preserve_copies_on_both_pointer_widths() {
    let source = br#"module main;
fn main() -> u128 !{panic} {
    var wide = [7_u128; 3];
    let old = wide;
    wide[1_usize] = 18446744073709551617_u128;
    var fractions = [0.0_f32; 2];
    fractions[0_usize] = 1.5_f32;
    var signed = [0_i16; 2];
    signed[1_usize] = -5_i16;
    assert(fractions[0_usize] == 1.5_f32);
    assert(signed[1_usize] == -5_i16);
    assert(old[1_usize] == 7_u128);
    assert(wide[2_usize] == 7_u128);
    wide[1_usize]
}"#;
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let direct = run_checked(compile_source(source, target).unwrap(), []);
        assert!(direct.complete());
        assert_eq!(
            direct.outcome(),
            Some(&Outcome::Return(RuntimeValue::Unsigned {
                width: IntegerWidth::W128,
                value: (1_u128 << 64) + 1,
            }))
        );
    }
}

#[test]
fn every_kind_of_copied_element_can_be_replaced() {
    let source = br#"module main;
struct Mark { letter: char, count: u8, }
enum Side { Left, Right(char), }
fn main() -> char !{panic} {
    var letters = ['a'; 3];
    let old = letters;
    letters[1_usize] = 'b';
    assert(old[1_usize] == 'a');
    assert(letters[2_usize] == 'a');
    var rows = [['c'; 2]; 2];
    rows[1_usize] = ['d', 'e'];
    assert(rows[0_usize][1_usize] == 'c');
    assert(rows[1_usize][1_usize] == 'e');
    var flags = [true; 2];
    flags[0_usize] = false;
    assert(!flags[0_usize]);
    var units = [(); 2];
    units[1_usize] = ();
    var pairs = [('f', 1_u8); 2];
    pairs[1_usize] = ('g', 2_u8);
    match pairs[0_usize] { (letter, count) => { assert(letter == 'f'); assert(count == 1_u8); }, };
    match pairs[1_usize] { (letter, count) => { assert(letter == 'g'); assert(count == 2_u8); }, };
    var nested = [(Mark { letter: 'h', count: 1_u8 }, true); 2];
    nested[0_usize] = (Mark { letter: 'i', count: 2_u8 }, false);
    match nested[0_usize] { (mark, on) => { assert(mark.letter == 'i'); assert(!on); }, };
    var marks = [Mark { letter: 'j', count: 1_u8 }; 2];
    marks[1_usize] = Mark { letter: 'k', count: 2_u8 };
    assert(marks[0_usize].letter == 'j');
    assert(marks[1_usize].letter == 'k');
    var sides = [Side::Left; 2];
    sides[1_usize] = Side::Right('l');
    match sides[0_usize] { Side::Left => {}, Side::Right(_) => { assert(false); }, };
    match sides[1_usize] { Side::Left => '?', Side::Right(_) => letters[1_usize], }
}"#;
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let direct = run_checked(compile_source(source, target).unwrap(), []);
        assert!(direct.complete());
        assert_eq!(
            direct.outcome(),
            Some(&Outcome::Return(RuntimeValue::Character('b')))
        );
    }
}

#[test]
fn array_write_failure_preserves_prior_mutation_and_nested_copyback() {
    for (index, expected_second, expected_count, panics) in [(1, 11, 9, false), (2, 2, 7, true)] {
        let source = format!(
            "module main; fn rhs(inout count: u32) -> u32 !{{}} {{ count = 7_u32; 11_u32 }} fn update(inout bytes: [u32; 2], inout count: u32) -> u32 !{{panic}} {{ bytes[0_usize] = 5_u32; bytes[{index}_usize] = rhs(inout count); count = 9_u32; 0_u32 }} fn main(inout bytes: [u32; 2], inout count: u32) -> u32 !{{panic}} {{ update(inout bytes, inout count) }}"
        );
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let compiled = compile_source(source.as_bytes(), target).unwrap();
            let value = |value| RuntimeValue::Unsigned {
                width: IntegerWidth::W32,
                value,
            };
            let direct = run_checked(
                compiled,
                [
                    RuntimeValue::Array(vec![value(1), value(2)].into()),
                    value(0),
                ],
            );
            assert!(direct.complete());
            assert_eq!(direct.invalid(), None);
            assert_eq!(direct.limit(), None);
            if panics {
                assert!(matches!(direct.outcome(), Some(Outcome::Panic(_))));
            } else {
                assert_eq!(direct.outcome(), Some(&Outcome::Return(value(0))));
            }
            assert_eq!(
                direct.inout_outputs(),
                &[
                    RuntimeValue::Array(vec![value(5), value(expected_second)].into()),
                    value(expected_count)
                ]
            );
        }
    }
}

#[test]
fn source_fixed_arrays_index_with_target_sized_loop_counters() {
    for (body, expected) in [
        ("let bytes = [2_u32, 3_u32, 7_u32]; bytes[1_usize]", Some(3)),
        (
            "let bytes = [2_u32, 3_u32, 7_u32]; var pos = 0_usize; var sum = 0_u32; while pos < 3_usize { sum = sum + bytes[pos]; pos = pos + 1_usize; }; sum",
            Some(12),
        ),
        ("let bytes = [2_u32, 3_u32, 7_u32]; bytes[3_usize]", None),
    ] {
        let source = format!("module main; fn main() -> u32 !{{panic}} {{ {body} }}");
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let compiled = compile_source(source.as_bytes(), target).unwrap();
            let direct = run_checked(compiled, []);
            assert!(direct.complete());
            assert_eq!(direct.invalid(), None);
            assert_eq!(direct.limit(), None);
            if let Some(value) = expected {
                assert_eq!(
                    direct.outcome(),
                    Some(&Outcome::Return(RuntimeValue::Unsigned {
                        width: IntegerWidth::W32,
                        value
                    }))
                );
            } else {
                assert!(matches!(direct.outcome(), Some(Outcome::Panic(_))));
            }
        }
    }
}

#[test]
fn source_usize_literal_range_follows_target_not_host() {
    let source = b"module main; fn main() -> usize !{} { 4294967296_usize }";
    let error = compile_source(source, TargetPointerWidth::W32)
        .err()
        .unwrap();
    assert!(
        error.starts_with("program rejected:") && error.contains("T3002"),
        "{error}"
    );
    assert!(compile_source(source, TargetPointerWidth::W64).is_ok());
}

#[test]
fn invalid_array_elements_and_non_usize_indices_are_rejected() {
    for body in [
        "let bytes = [1_u32, true]; 0_u32",
        "let bytes = [1_u32, 2_u32]; bytes[0_u8]",
    ] {
        let source = format!("module main; fn main() -> u32 !{{panic}} {{ {body} }}");
        let error = compile_source(source.as_bytes(), TargetPointerWidth::W64)
            .err()
            .unwrap();
        assert!(error.starts_with("program rejected:"), "{error}");
    }
}

#[test]
fn source_array_parameters_returns_and_whole_value_writes() {
    for source in [
        "module main; fn identity(bytes: [u32; 2]) -> [u32; 2] !{} { bytes } fn main() -> u32 !{panic} { let bytes = identity([5_u32, 7_u32]); bytes[0_usize] + bytes[1_usize] }",
        "module main; fn replace(inout bytes: [u32; 2]) -> u32 !{} { bytes = [5_u32, 7_u32]; bytes[1_usize] } fn main() -> u32 !{panic} { var bytes = [1_u32, 2_u32]; let n = replace(inout bytes); bytes[0_usize] + n }",
    ] {
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let compiled = compile_source(source.as_bytes(), target).unwrap();
            let direct = run_checked(compiled, []);
            assert!(direct.complete());
            assert_eq!(
                direct.outcome(),
                Some(&Outcome::Return(RuntimeValue::Unsigned {
                    width: IntegerWidth::W32,
                    value: 12
                }))
            );
        }
    }
}

#[test]
fn source_array_read_parameters_remain_read_only() {
    let source =
        b"module main; fn main(bytes: [u32; 2]) -> u32 !{} { bytes = [5_u32, 7_u32]; 0_u32 }";
    let error = compile_source(source, TargetPointerWidth::W64)
        .err()
        .unwrap();
    assert!(error.starts_with("program rejected:"), "{error}");
}

#[test]
fn source_indexed_writes_preserve_other_elements_and_evaluate_rhs_first() {
    for body in [
        "var bytes = [1_u32, 2_u32]; bytes[0_usize] = 5_u32; bytes[1_usize] = 7_u32; bytes[0_usize] + bytes[1_usize]",
        "var bytes = [1_u32, 2_u32]; var pos = 0_usize; bytes[pos] = advance(inout pos); bytes[0_usize] + bytes[1_usize]",
    ] {
        let source = format!(
            "module main; fn advance(inout pos: usize) -> u32 !{{}} {{ pos = 1_usize; 11_u32 }} fn main() -> u32 !{{panic}} {{ {body} }}"
        );
        for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
            let compiled = compile_source(source.as_bytes(), target).unwrap();
            let direct = run_checked(compiled, []);
            assert!(direct.complete());
            assert_eq!(
                direct.outcome(),
                Some(&Outcome::Return(RuntimeValue::Unsigned {
                    width: IntegerWidth::W32,
                    value: 12
                }))
            );
        }
    }
}

#[test]
fn pure_array_reads_require_an_independently_valid_bounds_proof() {
    use anvl_ssa::{
        Block, Constant, Instruction, Operation, SsaLimits, VerificationCode, VerificationError,
        verify,
    };
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for source in [
            "module main; fn main() -> u32 !{} { let bytes = [5_u32, 7_u32]; bytes[1_usize] }",
            "module main; fn main() -> u32 !{} { var bytes = [5_u32, 7_u32]; bytes[1_usize] = 9_u32; 0_u32 }",
        ] {
            let compiled = compile_source(source.as_bytes(), target).unwrap();
            let function = compiled.program.functions()[0].function();
            let limits =
                SsaLimits::new(512, 512, 4096, 4096, 4096, 4096, 8192, 65_536, 4096, 128).unwrap();
            assert!(verify(function.clone(), limits).is_ok());
            // Preserve every claimed source subject/effect but falsify the index.
            let blocks = function
                .blocks_ref()
                .iter()
                .map(|block| {
                    Block::new(
                        block.id(),
                        block.parameters().iter().cloned(),
                        block.instructions().iter().map(|instruction| {
                            let operation = match instruction.operation() {
                                Operation::Constant(Constant::Usize { width, .. }) => {
                                    Operation::Constant(Constant::Usize {
                                        width: *width,
                                        value: 2,
                                    })
                                }
                                other => other.clone(),
                            };
                            Instruction::new(
                                instruction.results().iter().cloned(),
                                operation,
                                instruction.semantic_subject().cloned(),
                                instruction.report_provenance(),
                            )
                        }),
                        block.terminator().clone(),
                    )
                })
                .collect::<Vec<_>>();
            assert_eq!(
                verify(function.clone().blocks(blocks), limits).unwrap_err(),
                VerificationError::Invalid(VerificationCode::Effect)
            );
        }
        for body in ["bytes[2_usize]", "bytes[pos]"] {
            let source = format!(
                "module main; fn main(bytes: [u32; 2], pos: usize) -> u32 !{{}} {{ {body} }}"
            );
            let error = compile_source(source.as_bytes(), target).err().unwrap();
            assert!(error.starts_with("program rejected:"), "{error}");
        }
    }
}

#[test]
fn malformed_array_updates_and_immutable_targets_are_rejected() {
    use anvl_ssa::{Block, CheckedOperation, Instruction, Operation, Ownership, SsaLimits, verify};
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(b"module main; fn main() -> u32 !{panic} { var bytes = [5_u32, 7_u32]; bytes[1_usize] = 9_u32; 0_u32 }", target).unwrap();
        let function = compiled.program.functions()[0].function();
        for mutant in 0..5 {
            let mut changed = 0;
            let blocks = function
                .blocks_ref()
                .iter()
                .map(|block| {
                    Block::new(
                        block.id(),
                        block.parameters().iter().cloned(),
                        block
                            .instructions()
                            .iter()
                            .map(|instruction| {
                                let mut operation = instruction.operation().clone();
                                if let Operation::Checked {
                                    operation: CheckedOperation::ArrayUpdate,
                                    arguments,
                                    result_type,
                                    result_ownership,
                                    ..
                                } = &mut operation
                                {
                                    changed += 1;
                                    match mutant {
                                        0 => *arguments = arguments[..2].into(),
                                        1 => arguments[1] = arguments[2],
                                        2 => arguments[2] = arguments[0],
                                        3 => {
                                            *result_type = anvl_ssa::SsaType::Language(
                                                anvl_type::CanonicalType::Primitive(
                                                    anvl_type::PrimitiveType::U32,
                                                ),
                                            )
                                        }
                                        4 => *result_ownership = Ownership::Affine,
                                        _ => unreachable!(),
                                    }
                                }
                                Instruction::new(
                                    instruction.results().iter().cloned(),
                                    operation,
                                    instruction.semantic_subject().cloned(),
                                    instruction.report_provenance(),
                                )
                            })
                            .collect::<Vec<_>>(),
                        block.terminator().clone(),
                    )
                })
                .collect::<Vec<_>>();
            assert_eq!(changed, 1);
            assert!(
                verify(
                    function.clone().blocks(blocks),
                    SsaLimits::new(512, 512, 4096, 4096, 4096, 4096, 8192, 65536, 4096, 128)
                        .unwrap()
                )
                .is_err(),
                "mutant {mutant}"
            );
        }
        for source in [
            "module main; fn main(bytes: [u8; 2]) -> u8 !{} { bytes[0_usize] = 7_u8; 0_u8 }",
            "module main; fn main() -> u8 !{} { let bytes = [1_u8, 2_u8]; bytes[0_usize] = 7_u8; 0_u8 }",
            "module main; fn main() -> u8 !{} { var bytes = [1_u8, 2_u8]; bytes[0_usize] = true; 0_u8 }",
        ] {
            let error = compile_source(source.as_bytes(), target).err().unwrap();
            assert!(error.starts_with("program rejected:"), "{error}");
        }
    }
}
