//! LOG-003 indexed-read experiment. Raw inputs only; no host-side parser.
use anvl_elaborate::compile_source;
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue,
    TargetPointerWidth,
};
use anvl_ssa::SsaInterpreter;
use std::hint::black_box;
use std::time::Instant;
#[path = "support/admission_alloc.rs"]
#[allow(dead_code)]
mod admission_alloc;
#[global_allocator]
static ALLOCATOR: admission_alloc::CountedSystem = admission_alloc::CountedSystem;

fn byte(value: u128) -> RuntimeValue {
    RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value,
    }
}
fn main() {
    if cfg!(debug_assertions) {
        eprintln!("use --release");
        std::process::exit(2);
    }
    admission_alloc::self_check();
    let gate = std::env::args().any(|arg| arg == "--gate");
    println!(
        "engine,width,length,reads,sample,ns,requested_bytes,peak_extra_bytes,transitions,value_elements,value_bytes"
    );
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for length in [16, 65536] {
            for reads in [1, 32] {
                let source = format!(
                    "module main; fn main(bytes: [u8; {length}]) -> u8 !{{panic}} {{ var pos = 0_usize; var result = 0_u8; while pos < {reads}_usize {{ result = bytes[pos % {length}_usize]; pos = pos + 1_usize; }}; result }}"
                );
                // Keep the modulo computation separate so the index itself is
                // a local read; side-effecting fallback is tested separately.
                let source = source
                    .replace("result = bytes[pos %", "let index = pos %")
                    .replace("_usize]; pos =", "_usize; result = bytes[index]; pos =");
                let compiled = compile_source(source.as_bytes(), target).unwrap();
                let input = MachineInput::new(
                    [RuntimeValue::Array(vec![byte(7); length].into())],
                    [],
                    [],
                    MachineLimits::generous()
                        .with_value_elements(16_000_000)
                        .with_value_bytes(1_073_741_824),
                )
                .unwrap();
                for sample in 0..6 {
                    for offset in 0..2 {
                        let ssa = (sample + offset) % 2 == 1;
                        let base = admission_alloc::reset();
                        let start = Instant::now();
                        let (observation, audit) = if ssa {
                            (
                                SsaInterpreter::new(
                                    black_box(&compiled.program),
                                    black_box(input.clone()),
                                )
                                .run(),
                                None,
                            )
                        } else {
                            let output = Interpreter::new(
                                black_box(&compiled.graph),
                                black_box(input.clone()),
                            )
                            .run();
                            (output.semantic_observation(), Some(output.audit().clone()))
                        };
                        black_box(&observation);
                        let ns = start.elapsed().as_nanos();
                        let [bytes, peak] = admission_alloc::requests_and_peak(base);
                        assert!(observation.complete(), "{observation:?}");
                        assert_eq!(observation.outcome(), Some(&Outcome::Return(byte(7))));
                        let (transitions, elements, logical_bytes) = audit.map_or((0, 0, 0), |a| {
                            (a.transitions(), a.value_elements(), a.value_bytes())
                        });
                        if sample > 0 {
                            println!(
                                "{},{},{length},{reads},{sample},{ns},{bytes},{peak},{transitions},{elements},{logical_bytes}",
                                if ssa { "ssa" } else { "reference" },
                                target.bits()
                            );
                        }
                        if gate && !ssa && length == 65536 && reads == 32 {
                            // Must remove at least a full-buffer clone per read;
                            // a deliberately generous deterministic traffic ceiling.
                            assert!(bytes < 150_000_000, "read-copy gate: requested {bytes}");
                        }
                    }
                }
            }
        }
    }
}
