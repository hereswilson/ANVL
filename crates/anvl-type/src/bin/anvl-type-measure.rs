#![forbid(unsafe_code)]

use std::time::Instant;

use anvl_type::{
    CallArgument, CanonicalType, CheckMode, Effect, FunctionParameter, GenericFunction,
    ParameterMode, PrimitiveType, PublicDeclaration, TypeChecker, TypeLimits, TypeTemplate,
    provisional_interface_fingerprint,
};

fn main() {
    let types = corpus();
    let same = GenericFunction::new(
        "s:sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        ["T"],
        [TypeTemplate::Parameter(0), TypeTemplate::Parameter(0)],
        TypeTemplate::Parameter(0),
        [],
    )
    .unwrap();
    let limits = TypeLimits::new(64, 10_000_000, 64, 1_000_000, 1_024, 1_024, 64 << 20).unwrap();
    let mut samples = Vec::new();
    let mut allocation_proxy_bytes = 0_usize;
    let mut measured_operations = 0_usize;
    let mut peak_live_inference_variables = 0_usize;
    for sample in 0..51 {
        let started = Instant::now();
        let mut checker = TypeChecker::new(limits, CheckMode::Build).unwrap();
        let mut bytes = 0_usize;
        for ty in &types {
            bytes += ty.canonical_bytes(64).unwrap().len();
            let _ = ty.type_hash(64).unwrap();
        }
        for index in 0..256 {
            let ty = types[index % types.len()].clone();
            let arguments = [
                CallArgument::typed("measure:left", ty.clone()),
                CallArgument::typed("measure:right", ty),
            ];
            assert!(
                checker
                    .check_call(&same, &arguments, None, "measure:call")
                    .is_some()
            );
        }
        samples.push(started.elapsed().as_nanos());
        if sample == 0 {
            allocation_proxy_bytes = bytes;
            measured_operations = checker.metrics().operations;
            peak_live_inference_variables = checker.metrics().inference_variables;
        }
    }
    samples.sort_unstable();

    let mut hash_recompute_samples = Vec::new();
    for _ in 0..51 {
        let started = Instant::now();
        let total = types
            .iter()
            .map(|ty| ty.type_hash(64).unwrap().len())
            .sum::<usize>();
        std::hint::black_box(total);
        hash_recompute_samples.push(started.elapsed().as_nanos());
    }
    hash_recompute_samples.sort_unstable();
    let cached_hashes = types
        .iter()
        .map(|ty| ty.type_hash(64).unwrap())
        .collect::<Vec<_>>();
    let cache_retained_bytes = cached_hashes.iter().map(String::len).sum::<usize>();
    let mut hash_reuse_samples = Vec::new();
    for _ in 0..51 {
        let started = Instant::now();
        let total = cached_hashes.iter().map(String::len).sum::<usize>();
        std::hint::black_box(total);
        hash_reuse_samples.push(started.elapsed().as_nanos());
    }
    hash_reuse_samples.sort_unstable();

    let public_symbol = "s:sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    let private_symbol =
        "s:sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
    let baseline = [
        PublicDeclaration::new(public_symbol, true, primitive(PrimitiveType::U8)),
        PublicDeclaration::new(private_symbol, false, primitive(PrimitiveType::U8)),
    ];
    let private_change = [
        PublicDeclaration::new(public_symbol, true, primitive(PrimitiveType::U8)),
        PublicDeclaration::new(private_symbol, false, primitive(PrimitiveType::U16)),
    ];
    let public_change = [
        PublicDeclaration::new(public_symbol, true, primitive(PrimitiveType::U16)),
        PublicDeclaration::new(private_symbol, false, primitive(PrimitiveType::U8)),
    ];
    let baseline_fingerprint = provisional_interface_fingerprint(&baseline, 64).unwrap();
    let private_invalidations = usize::from(
        provisional_interface_fingerprint(&private_change, 64).unwrap() != baseline_fingerprint,
    );
    let public_invalidations = usize::from(
        provisional_interface_fingerprint(&public_change, 64).unwrap() != baseline_fingerprint,
    );

    let mut diagnostic_signatures = std::collections::BTreeSet::new();
    for reversed in [false, true].into_iter().cycle().take(128) {
        let mut checker = TypeChecker::new(limits, CheckMode::Build).unwrap();
        let pair = if reversed {
            [primitive(PrimitiveType::U16), primitive(PrimitiveType::U8)]
        } else {
            [primitive(PrimitiveType::U8), primitive(PrimitiveType::U16)]
        };
        let arguments = [
            CallArgument::typed("measure:0", pair[0].clone()),
            CallArgument::typed("measure:1", pair[1].clone()),
        ];
        let _ = checker.check_call(&same, &arguments, None, "measure:conflict");
        let diagnostic = &checker.diagnostics()[0];
        diagnostic_signatures.insert(format!(
            "{}|{:?}|{:?}|{}",
            diagnostic.code(),
            diagnostic.expected(),
            diagnostic.actual(),
            diagnostic.complete()
        ));
    }

    let mut context_checker = TypeChecker::new(limits, CheckMode::Analysis).unwrap();
    let _ = context_checker.check_hole(
        "answer",
        Some(&primitive(PrimitiveType::U32)),
        "measure:hole",
    );
    let context_bytes = context_checker.diagnostics()[0].code().len()
        + context_checker.diagnostics()[0].expression().len()
        + context_checker.holes()[0].name().len()
        + context_checker.holes()[0]
            .expected()
            .unwrap()
            .canonical_bytes(64)
            .unwrap()
            .len();

    let repairs_succeeded = repair_probes(limits);
    println!(
        concat!(
            "{{\"schema\":\"anvl-type-measurement/0.4.1\",",
            "\"corpus\":{{\"canonical_types\":{},\"generic_calls\":256,\"samples\":51}},",
            "\"median_ns\":{},\"allocation_proxy_canonical_bytes\":{},",
            "\"operations\":{},\"peak_live_inference_variables\":{},",
            "\"cache_probe\":{{\"hash_recompute_median_ns\":{},\"hash_reuse_median_ns\":{},\"retained_bytes\":{}}},",
            "\"invalidation\":{{\"private_changes\":{},\"public_changes\":{}}},",
            "\"diagnostic_permutations\":128,\"distinct_diagnostic_signatures\":{},",
            "\"agent_context_bytes\":{},\"agent_context_complete\":false,",
            "\"bounded_repair_tasks\":3,\"bounded_repair_successes\":{}",
            "}}"
        ),
        types.len(),
        samples[samples.len() / 2],
        allocation_proxy_bytes,
        measured_operations,
        peak_live_inference_variables,
        hash_recompute_samples[hash_recompute_samples.len() / 2],
        hash_reuse_samples[hash_reuse_samples.len() / 2],
        cache_retained_bytes,
        private_invalidations,
        public_invalidations,
        diagnostic_signatures.len(),
        context_bytes,
        repairs_succeeded,
    );
}

fn primitive(primitive: PrimitiveType) -> CanonicalType {
    CanonicalType::Primitive(primitive)
}

fn corpus() -> Vec<CanonicalType> {
    (0..512)
        .map(|index| match index % 4 {
            0 => primitive(PrimitiveType::U8),
            1 => CanonicalType::Tuple(
                vec![
                    primitive(PrimitiveType::U16),
                    primitive(PrimitiveType::Bool),
                ]
                .into_boxed_slice(),
            ),
            2 => CanonicalType::Array {
                element: Box::new(primitive(PrimitiveType::Char)),
                length: index as u64,
            },
            _ => CanonicalType::Function {
                parameters: vec![FunctionParameter {
                    mode: ParameterMode::Read,
                    ty: primitive(PrimitiveType::Text),
                }]
                .into_boxed_slice(),
                result: Box::new(primitive(PrimitiveType::Unit)),
                effects: vec![Effect::Io].into_boxed_slice(),
            },
        })
        .collect()
}

fn repair_probes(limits: TypeLimits) -> usize {
    let mut successes = 0;
    let mut mismatch = TypeChecker::new(limits, CheckMode::Build).unwrap();
    let _ = mismatch.check_value(
        &primitive(PrimitiveType::Bool),
        &primitive(PrimitiveType::U8),
        "repair:mismatch",
    );
    let mut repaired = TypeChecker::new(limits, CheckMode::Build).unwrap();
    if repaired
        .check_value(
            &primitive(PrimitiveType::U8),
            &primitive(PrimitiveType::U8),
            "repair:mismatch",
        )
        .is_some()
    {
        successes += 1;
    }

    let make = GenericFunction::new(
        "s:sha256:dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd",
        ["T"],
        [],
        TypeTemplate::Parameter(0),
        [],
    )
    .unwrap();
    let mut underconstrained = TypeChecker::new(limits, CheckMode::Build).unwrap();
    let _ = underconstrained.check_call(&make, &[], None, "repair:generic");
    let mut repaired = TypeChecker::new(limits, CheckMode::Build).unwrap();
    if repaired
        .check_call(
            &make,
            &[],
            Some(&primitive(PrimitiveType::U16)),
            "repair:generic",
        )
        .is_some()
    {
        successes += 1;
    }

    let mut hole = TypeChecker::new(limits, CheckMode::Analysis).unwrap();
    let _ = hole.check_hole(
        "answer",
        Some(&primitive(PrimitiveType::U32)),
        "repair:hole",
    );
    let mut repaired = TypeChecker::new(limits, CheckMode::Build).unwrap();
    if repaired
        .check_integer_literal("42", Some(&primitive(PrimitiveType::U32)), "repair:hole")
        .is_some()
    {
        successes += 1;
    }
    successes
}
