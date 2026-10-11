//! Bounded preflight comparison, not whole-CLI/physical-process qualification.
use anvl_elaborate::compile_source;
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, ReferenceCostPolicy,
    RuntimeValue, TargetPointerWidth,
};
use std::time::Instant;
#[path = "support/admission_alloc.rs"]
#[allow(dead_code)]
mod allocation;
#[global_allocator]
static ALLOCATOR: allocation::CountedSystem = allocation::CountedSystem;

fn unsigned(width: IntegerWidth, value: u128) -> RuntimeValue {
    RuntimeValue::Unsigned { width, value }
}

fn main() {
    if cfg!(debug_assertions) {
        eprintln!("use --release");
        std::process::exit(2);
    }
    allocation::self_check();
    let args: Vec<_> = std::env::args().collect();
    assert_eq!(args.len(), 3, "measure_preflight KERNEL_PATH MAX_LENGTH");
    let maximum: usize = args[2].parse().unwrap();
    assert!((64..=65536).contains(&maximum));
    let kernel = std::fs::read_to_string(&args[1]).unwrap();
    // Reuse the real two kernel functions, not a Rust reimplementation. Other
    // unrelated kernel functions and all compilation/input preparation are excluded.
    let start = kernel.find("fn valid_utf8(").unwrap();
    let end = kernel.find("fn decimal(").unwrap();
    let source = format!(
        "module main;\n{}\nfn main(input: [u8; 65536], end: usize) -> u8 !{{panic}} {{ preflight(input, 0_usize, end, 65536_usize, 32_usize) }}",
        &kernel[start..end]
    );
    let compiled = compile_source(source.as_bytes(), TargetPointerWidth::W64).unwrap();
    println!(
        "policy,length,sample,ns,requested_bytes,peak_extra_bytes,transitions,value_elements,value_bytes"
    );
    for length in [64, maximum] {
        for sample in 0..4 {
            let mut policies = [
                ReferenceCostPolicy::Legacy,
                ReferenceCostPolicy::BorrowedIndexV1,
            ];
            if sample % 2 == 1 {
                policies.reverse();
            }
            for policy in policies {
                let input = MachineInput::new(
                    [
                        RuntimeValue::Array(
                            vec![unsigned(IntegerWidth::W8, b'a'.into()); 65536].into(),
                        ),
                        unsigned(IntegerWidth::Pointer64, length as u128),
                    ],
                    [],
                    [],
                    MachineLimits::generous()
                        .with_transitions(32_000_000)
                        .with_value_elements(32_000_000_000)
                        .with_value_bytes(64_000_000_000),
                )
                .unwrap();
                let base = allocation::reset();
                let start = Instant::now();
                let result = Interpreter::new(&compiled.graph, input)
                    .with_cost_policy(policy)
                    .run();
                let ns = start.elapsed().as_nanos();
                let [requested, peak] = allocation::requests_and_peak(base);
                assert!(result.complete(), "{result:?}");
                assert_eq!(
                    result.outcome(),
                    Some(&Outcome::Return(unsigned(IntegerWidth::W8, 0)))
                );
                if sample != 0 {
                    let audit = result.audit();
                    println!(
                        "{policy:?},{length},{sample},{ns},{requested},{peak},{},{},{}",
                        audit.transitions(),
                        audit.value_elements(),
                        audit.value_bytes()
                    );
                }
            }
        }
    }
}
