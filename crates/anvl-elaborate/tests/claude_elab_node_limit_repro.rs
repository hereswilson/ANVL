// Repro from the ea16948e review (also fails at 288c74bf): running out of the
// elaboration node budget must be reported as LimitExceeded, never as
// Unsupported. With this 120-function program, max_nodes = 37 gives
// Unsupported("signature") and max_nodes = 325 gives
// Unsupported("array_element_type").
use anvl_elaborate::{
    CompilationLimits, ElaborationLimits, compile_source_with_profile_and_workers,
};
use anvl_runtime::TargetPointerWidth;
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use std::num::NonZeroUsize;

fn source() -> String {
    let mut text = String::from("module main;\n");
    for i in 0..120 {
        let body = match i % 4 {
            0 => format!(
                "fn g{i}(read n: u64) -> u64 !{{panic}} {{ var t = 0_u64; var k = 0_u64; while k < n {{ t = t + k * {i}_u64; k = k + 1_u64; }}; t }}\n"
            ),
            1 => format!(
                "fn g{i}(read n: u64) -> u64 !{{panic}} {{ let o: Option<u64> = if n > {i}_u64 {{ Option::Some(n) }} else {{ Option::None }}; match o {{ Option::Some(v) => v + 1_u64, Option::None => {i}_u64, }} }}\n"
            ),
            2 => format!(
                "fn g{i}(read n: u64) -> u64 !{{panic}} {{ let a = [n, {i}_u64, 3_u64]; a[0_usize] + a[1_usize] * a[2_usize] }}\n"
            ),
            _ => {
                let p = i - 1;
                format!("fn g{i}(read n: u64) -> u64 !{{panic}} {{ g{p}(n) + {i}_u64 }}\n")
            }
        };
        text.push_str(&body);
    }
    text.push_str("fn main() -> u64 !{panic} { g0(3_u64) + g119(2_u64) + g61(5_u64) }\n");
    text
}

#[test]
fn elaboration_node_exhaustion_is_always_reported_as_a_limit() {
    let text = source();
    let base = CompilationLimits::ordinary_programs();
    // Thirty groups of four functions (loop, match, array, call), plus main.
    const REQUIRED: usize = 30 * (23 + 14 + 16 + 4) + 8;
    // Keep the original exhaustion samples, including 37 and 325, then
    // check the exact boundary instead of recompiling with ever more slack.
    let samples = (0..).map(|k| 1 + k * k * 4).take_while(|&n| n < REQUIRED);
    for nodes in samples.chain([REQUIRED - 1, REQUIRED]) {
        let mut budget =
            AdmissionBudget::new(AdmissionLimits::new(100_000_000, 10_000_000, 256).unwrap());
        let mut diagnostic = None;
        let result = compile_source_with_profile_and_workers(
            text.as_bytes(),
            TargetPointerWidth::W64,
            &mut budget,
            CompilationLimits {
                elaboration: ElaborationLimits::new(16_384, nodes, 256),
                ..base
            },
            &mut diagnostic,
            NonZeroUsize::MIN,
        );
        match result {
            Ok(_) => assert_eq!(nodes, REQUIRED, "accepted an exhausted node budget"),
            Err(anvl_elaborate::CheckedCompilationError::Source(message)) if nodes < REQUIRED => {
                assert_eq!(message, r#"LimitExceeded("nodes")"#, "max_nodes={nodes}");
            }
            Err(error) => panic!("unexpected failure at max_nodes={nodes}: {error:?}"),
        }
    }
}

#[test]
fn exhausted_type_admission_is_a_node_limit_for_every_worker_count() {
    let text = source();
    for workers in [1, 2, 3, 7] {
        for nodes in [37, 325, 64_000] {
            let mut budget =
                AdmissionBudget::new(AdmissionLimits::new(100_000_000, 10_000_000, 256).unwrap());
            let result = compile_source_with_profile_and_workers(
                text.as_bytes(),
                TargetPointerWidth::W64,
                &mut budget,
                CompilationLimits {
                    elaboration: ElaborationLimits::new(16_384, nodes, 256),
                    ..CompilationLimits::ordinary_programs()
                },
                &mut None,
                NonZeroUsize::new(workers).unwrap(),
            );
            if nodes == 64_000 {
                assert!(
                    result.is_ok(),
                    "generous budget rejected with {workers} workers"
                );
            } else {
                let error = result.err().expect("an exhausted budget must reject");
                let anvl_elaborate::CheckedCompilationError::Source(message) = error else {
                    panic!("wrong stage: {error:?}");
                };
                assert_eq!(
                    message, r#"LimitExceeded("nodes")"#,
                    "nodes={nodes}, workers={workers}"
                );
            }
        }
    }
}
