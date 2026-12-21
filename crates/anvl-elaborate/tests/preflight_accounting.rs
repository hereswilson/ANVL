//! Overlapping-error guards for the preflight fusion/accounting experiment.
use anvl_elaborate::compile_source;
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, ReferenceCostPolicy,
    RuntimeValue, TargetPointerWidth,
};
use anvl_ssa::SsaInterpreter;

#[path = "../examples/support/preflight_source.rs"]
mod preflight_source;

#[test]
fn fused_preflight_preserves_later_higher_priority_errors() {
    let kernel = include_str!("../../../examples/log-analysis/kernel.anvl");
    let [utf8, preflight] = preflight_source::functions(kernel);
    let source = format!(
        "module main;\n{utf8}\n{preflight}\nfn main(input: [u8; 65536], start: usize, end: usize) -> u8 !{{panic}} {{ preflight(input, start, end, 65536_usize, 1_usize) }}"
    );
    let cases: &[(&[u8], u128)] = &[
        (b"[[\r\xff", 3),
        (b"[[\r\xc2", 3),
        (b"[[\"\r\"", 4),
        (b"[[\r", 4),
        (b"[[\"\\r\"", 5),
        (b"\"[[\"", 0),
        (b"\"\xc2\xa2\"", 0),
        (b"}{{", 0),
        (b"}{{{", 5),
    ];
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(source.as_bytes(), target).unwrap();
        let pointer = if target == TargetPointerWidth::W32 {
            IntegerWidth::Pointer32
        } else {
            IntegerWidth::Pointer64
        };
        let byte = |value| RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value,
        };
        for &(bytes, expected) in cases {
            for start in [0, 1, 65536 - bytes.len()] {
                let mut input = vec![byte(255); 65536];
                for (i, value) in bytes.iter().enumerate() {
                    input[start + i] = byte((*value).into());
                }
                let input = MachineInput::new(
                    [
                        RuntimeValue::Array(input.into()),
                        RuntimeValue::Unsigned {
                            width: pointer,
                            value: start as u128,
                        },
                        RuntimeValue::Unsigned {
                            width: pointer,
                            value: (start + bytes.len()) as u128,
                        },
                    ],
                    [],
                    [],
                    MachineLimits::generous()
                        .with_value_elements(16_000_000)
                        .with_value_bytes(1_073_741_824),
                )
                .unwrap();
                let ssa = SsaInterpreter::new(&compiled.program, input.clone()).run();
                assert!(ssa.complete());
                assert_eq!(ssa.outcome(), Some(&Outcome::Return(byte(expected))));
                for policy in [
                    ReferenceCostPolicy::Legacy,
                    ReferenceCostPolicy::BorrowedIndexV1,
                ] {
                    let result = Interpreter::new(&compiled.graph, input.clone())
                        .with_cost_policy(policy)
                        .run();
                    assert_eq!(
                        result.semantic_observation(),
                        ssa,
                        "{bytes:?} at {start}, {policy:?}"
                    );
                }
            }
        }
    }
}
