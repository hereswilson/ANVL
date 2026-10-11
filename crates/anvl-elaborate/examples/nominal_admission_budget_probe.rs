//! Exact positive-budget minima for bounded source fixtures, not production defaults.
use anvl_elaborate::compile_source;
use anvl_runtime::TargetPointerWidth;
use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimit, AdmissionLimits};
use anvl_ssa::{LoweringError, VerifiedProgram, link_program_with_admission};
use std::time::Instant;

#[path = "support/admission_alloc.rs"]
mod admission_alloc;
#[global_allocator]
static ALLOCATOR: admission_alloc::CountedSystem = admission_alloc::CountedSystem;

// Experiment search ceiling only. Exceeding it fails the probe, never admission.
const CEILING: usize = 1_000_000;

fn admit(program: &VerifiedProgram, limits: [usize; 3]) -> Result<VerifiedProgram, LoweringError> {
    link_program_with_admission(
        program.entry().clone(),
        program.target_pointer_width(),
        program.runtime_nominals().cloned(),
        program.functions().iter().cloned(),
        program.nominal_context().unwrap(),
        &mut AdmissionBudget::new(AdmissionLimits::new(limits[0], limits[1], limits[2]).unwrap()),
    )
}

fn minimum(program: &VerifiedProgram, axis: usize) -> usize {
    let expected = [
        AdmissionLimit::Nodes,
        AdmissionLimit::Instantiations,
        AdmissionLimit::Depth,
    ][axis];
    let mut low = 1;
    let mut high = CEILING;
    admit(program, [CEILING; 3]).expect("fixture must admit within experiment ceiling");
    while low < high {
        let mid = low + (high - low) / 2;
        let mut limits = [CEILING; 3];
        limits[axis] = mid;
        match admit(program, limits) {
            Ok(_) => high = mid,
            Err(LoweringError::Admission(AdmissionError::Limit(kind))) if kind == expected => {
                low = mid + 1
            }
            other => panic!("unexpected admission result: {other:?}"),
        }
    }
    let mut exact = [CEILING; 3];
    exact[axis] = low;
    admit(program, exact).unwrap();
    if low > 1 {
        exact[axis] -= 1;
        assert!(
            matches!(admit(program, exact), Err(LoweringError::Admission(AdmissionError::Limit(kind))) if kind == expected)
        );
    }
    low
}

fn owned_memory(program: &VerifiedProgram, limits: [usize; 3], reject: bool) -> [usize; 2] {
    let original_live = admission_alloc::live();
    let owned = program.clone();
    let mut budget =
        AdmissionBudget::new(AdmissionLimits::new(limits[0], limits[1], limits[2]).unwrap());
    let base = admission_alloc::reset();
    let result = owned.admit(&mut budget);
    let memory = admission_alloc::requests_and_peak(base);
    if reject {
        assert!(matches!(
            result,
            Err(LoweringError::Admission(AdmissionError::Limit(
                AdmissionLimit::Nodes
            )))
        ));
    } else {
        assert!(result.is_ok());
    }
    drop(result);
    assert_eq!(
        admission_alloc::live(),
        original_live,
        "owned admission did not release transferred allocations"
    );
    memory
}

fn main() {
    admission_alloc::self_check();
    let mut fixtures = vec![
        ("bool".to_owned(), "module main; fn main() -> bool !{} { true }".to_owned()),
        ("text".to_owned(), "module main; fn main() -> text !{} { let value = \"hello\"; take value }".to_owned()),
        ("record".to_owned(), "module main; struct Pair { first: u32, second: u32, } fn main() -> u32 !{panic} { let pair = Pair { second: 7_u32, first: 5_u32 }; pair.first + pair.second }".to_owned()),
        ("while".to_owned(), "module main; fn main() -> u8 !{panic} { var n = 0_u8; while n < 3_u8 { n = n + 1_u8; }; n }".to_owned()),
        ("checked_inout".to_owned(), "module main; fn next(inout n: u32) -> u32 !{panic} { n = n + 1_u32; n } fn main() -> u32 !{panic} { var n = 0_u32; next(inout n) }".to_owned()),
    ];
    for length in [2, 16, 128, 256] {
        fixtures.push((format!("array_{length}"), format!("module main; fn main() -> u32 !{{panic}} {{ var values = [{}]; values[0_usize] = 2_u32; values[0_usize] }}", vec!["1_u32"; length].join(","))));
    }
    for depth in [4, 8, 16] {
        let mut value = "1_u32".to_owned();
        let mut ty = "u32".to_owned();
        for _ in 0..depth {
            value = format!("[{value}]");
            ty = format!("[{ty}; 1]");
        }
        fixtures.push((
            format!("nested_array_{depth}"),
            format!(
                "module main; fn main() -> u32 !{{panic}} {{ let values = {value}; values{} }}",
                "[0_usize]".repeat(depth)
            ),
        ));
        fixtures.push((
            format!("nested_parameter_{depth}"),
            format!("module main; fn main(values: {ty}) -> bool !{{}} {{ true }}"),
        ));
    }
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for (name, source) in &fixtures {
            let compiled = match compile_source(source.as_bytes(), target) {
                Ok(compiled) => compiled,
                Err(error)
                    if name.starts_with("nested_array_")
                        && matches!(
                            error.as_str(),
                            "LimitExceeded(\"depth\")" | "Tree(LimitExceeded(OpenNodeDepth))"
                        ) =>
                {
                    println!(
                        "target={target:?} fixture={name} source_bytes={} compilation_rejected={error:?} admission_not_reached=true",
                        source.len()
                    );
                    continue;
                }
                Err(error) => panic!("{target:?} {name}: {error}"),
            };
            let minima = std::array::from_fn(|axis| minimum(&compiled.program, axis));
            // Independent minima must also succeed together; this is not assumed.
            admit(&compiled.program, minima).unwrap();
            let base = admission_alloc::reset();
            let admitted = admit(&compiled.program, minima).unwrap();
            let memory = admission_alloc::snapshot(base);
            drop(admitted);
            assert_eq!(
                admission_alloc::snapshot(base)[2],
                0,
                "admission retained allocations after drop"
            );
            let base = admission_alloc::reset();
            assert!(matches!(
                admit(&compiled.program, [1, CEILING, CEILING]),
                Err(LoweringError::Admission(AdmissionError::Limit(
                    AdmissionLimit::Nodes
                )))
            ));
            let rejection_memory = admission_alloc::snapshot(base);
            assert_eq!(
                rejection_memory[2], 0,
                "failed admission retained allocations"
            );
            let owned_memory = owned_memory(&compiled.program, minima, false);
            let owned_rejection =
                self::owned_memory(&compiled.program, [1, CEILING, CEILING], true);
            let mut samples = [0_u128; 7];
            for sample in &mut samples {
                let start = Instant::now();
                admit(&compiled.program, minima).unwrap();
                *sample = start.elapsed().as_nanos();
            }
            samples.sort_unstable();
            println!(
                "target={target:?} fixture={name} source_bytes={} min_positive_nodes={} min_positive_instantiations={} min_positive_depth={} median_instrumented_clone_link_drop_ns={} requested_bytes={} peak_extra_requested_bytes={} retained_program_bytes={} rejected_requested_bytes={} rejected_peak_extra_requested_bytes={} owned_link_requested_bytes={} owned_link_peak_extra_bytes={} owned_reject_requested_bytes={} owned_reject_peak_extra_bytes={}",
                source.len(),
                minima[0],
                minima[1],
                minima[2],
                samples[3],
                memory[0],
                memory[1],
                memory[2],
                rejection_memory[0],
                rejection_memory[1],
                owned_memory[0],
                owned_memory[1],
                owned_rejection[0],
                owned_rejection[1]
            );
        }
    }
}
