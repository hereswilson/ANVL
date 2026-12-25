//! Exact-source/profile admission tests independent of the high-level compiler.
use anvl_elaborate::{
    CompilationLimits, ElaborationError, elaborate_checked_module, elaborate_log_stream_module,
};
use anvl_resolve::{ModuleInput, ResolveLimits, ResolvedGraph, TrustedLogStream, resolve_graph};
use anvl_runtime::TargetPointerWidth;
use anvl_semantic::BuildGraph;
use anvl_syntax::Parsed;
use anvl_type::{CheckMode, CheckedGraph, ConstConfig, PatternConfig, check_modules};

#[path = "support/checked_modules.rs"]
mod checked_modules;
use checked_modules::parsed;

const TYPES: &[u8] = include_bytes!("../../../examples/log-analysis/log-stream-0.1/types.anvl");
const CATALOG: &[u8] =
    include_bytes!("../../../examples/log-analysis/log-stream-0.1/bindings.json");

fn frontend(
    inputs: &[ModuleInput<'_>],
    trusted: bool,
    width: u16,
) -> (ResolvedGraph, CheckedGraph, BuildGraph) {
    let profile = trusted.then(|| TrustedLogStream::authenticate(TYPES, CATALOG).unwrap());
    checked_modules::frontend(inputs, profile.as_ref(), width)
}

#[test]
fn rejects_graph_checker_profile_cross_on_identical_sources() {
    let library = parsed(TYPES);
    let app = parsed(b"module main; fn main() -> u8 !{} { 7_u8 }");
    // Library sorts first: executable selection must use exact package/path.
    let inputs = [
        ModuleInput::new("pkg:anvl-log-stream-0.1", "log_stream", &library),
        ModuleInput::new("pkg:cli", "main", &app),
    ];
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let (resolved, checked, semantic) = frontend(&inputs, true, u16::from(target.bits()));
        let (_, ordinary_checked, ordinary_semantic) =
            frontend(&inputs, false, u16::from(target.bits()));
        assert!(ordinary_semantic.matches_checked_source(inputs[1], u16::from(target.bits())));
        assert!(!ordinary_semantic.matches_checker(&checked));
        assert!(!semantic.matches_checker(&ordinary_checked));
        let entry = resolved
            .module("pkg:cli", "main")
            .unwrap()
            .symbol("main")
            .unwrap()
            .id();
        let limits = CompilationLimits::default().elaboration;
        let accepted = elaborate_log_stream_module(
            &inputs, &resolved, &checked, &semantic, entry, target, limits,
        )
        .unwrap();
        assert_eq!(accepted.definitions().len(), 1);
        assert_eq!(
            accepted.definitions()[0].subject(),
            semantic.subject(entry).unwrap()
        );
        assert_eq!(
            elaborate_log_stream_module(
                &inputs,
                &resolved,
                &checked,
                &ordinary_semantic,
                entry,
                target,
                limits
            )
            .unwrap_err(),
            ElaborationError::InvalidInput
        );
        assert_eq!(
            elaborate_checked_module(
                inputs[1], &resolved, &checked, &semantic, entry, target, limits
            )
            .unwrap_err(),
            ElaborationError::InvalidInput
        );
    }
}

#[test]
fn exact_package_input_set_and_current_source_are_required() {
    let library = parsed(TYPES);
    let app = parsed(b"module main; fn main() -> u8 !{} { 7_u8 }");
    let changed = parsed(b"module main; fn main() -> u8 !{} { 8_u8 }");
    let extra = parsed(b"module extra; fn helper() -> u8 !{} { 1_u8 }");
    for package in ["pkg:cli", "pkg:lookalike"] {
        let inputs = [
            ModuleInput::new("pkg:anvl-log-stream-0.1", "log_stream", &library),
            ModuleInput::new(package, "main", &app),
        ];
        let (resolved, checked, semantic) = frontend(&inputs, true, 64);
        let entry = resolved
            .module(package, "main")
            .unwrap()
            .symbol("main")
            .unwrap()
            .id();
        let limits = CompilationLimits::default().elaboration;
        let result = elaborate_log_stream_module(
            &inputs,
            &resolved,
            &checked,
            &semantic,
            entry,
            TargetPointerWidth::W64,
            limits,
        );
        if package == "pkg:cli" {
            assert!(result.is_ok());
        } else {
            assert_eq!(result.unwrap_err(), ElaborationError::InvalidInput);
        }
        for wrong in [
            vec![inputs[1], inputs[1]],
            vec![inputs[0], ModuleInput::new(package, "main", &changed)],
            vec![
                inputs[0],
                inputs[1],
                ModuleInput::new("pkg:extra", "extra", &extra),
            ],
        ] {
            assert_eq!(
                elaborate_log_stream_module(
                    &wrong,
                    &resolved,
                    &checked,
                    &semantic,
                    entry,
                    TargetPointerWidth::W64,
                    limits
                )
                .unwrap_err(),
                ElaborationError::InvalidInput
            );
        }
    }
    let inputs = [
        ModuleInput::new("pkg:anvl-log-stream-0.1", "log_stream", &library),
        ModuleInput::new("pkg:cli", "main", &app),
        ModuleInput::new("pkg:extra", "extra", &extra),
    ];
    let (resolved, checked, semantic) = frontend(&inputs, true, 64);
    let entry = resolved
        .module("pkg:cli", "main")
        .unwrap()
        .symbol("main")
        .unwrap()
        .id();
    assert_eq!(
        elaborate_log_stream_module(
            &inputs,
            &resolved,
            &checked,
            &semantic,
            entry,
            TargetPointerWidth::W64,
            CompilationLimits::default().elaboration
        )
        .unwrap_err(),
        ElaborationError::InvalidInput
    );
}

#[test]
fn graph_owned_operations_are_exact_and_not_name_grants() {
    use anvl_resolve::LogStreamOperation;
    let library = parsed(TYPES);
    let app = parsed(b"module main; fn flush(channel: u8) -> u8 !{} { channel } fn main() -> u8 !{} { flush(1_u8) }");
    let inputs = [
        ModuleInput::new("pkg:anvl-log-stream-0.1", "log_stream", &library),
        ModuleInput::new("pkg:cli", "main", &app),
    ];
    let (resolved, _, semantic) = frontend(&inputs, true, 64);
    let context = semantic.nominal_context().unwrap();
    for (name, op) in [
        ("flush", LogStreamOperation::Flush),
        ("read_chunk", LogStreamOperation::ReadChunk),
        ("write_chunk", LogStreamOperation::WriteChunk),
    ] {
        let symbol = resolved
            .module("pkg:anvl-log-stream-0.1", "log_stream")
            .unwrap()
            .symbol(name)
            .unwrap()
            .id();
        let subject = semantic.subject(symbol).unwrap();
        assert_eq!(context.log_stream_operation(subject), Some(op));
        assert_eq!(context.log_stream_function(op).unwrap().0, subject);
    }
    let ordinary = resolved
        .module("pkg:cli", "main")
        .unwrap()
        .symbol("flush")
        .unwrap()
        .id();
    assert_eq!(
        context.log_stream_operation(semantic.subject(ordinary).unwrap()),
        None
    );
}

mod shared_source_modules {
    use super::*;
    use anvl_elaborate::elaborate_checked_modules;
    use anvl_runtime::{
        DefinitionIndex, ExecutableGraph, IntegerWidth, Interpreter, MachineInput, MachineLimits,
        Outcome, RuntimeValue, SemanticOp, ValidatedValue,
    };
    use anvl_semantic::{AdmissionBudget, AdmissionLimits};
    use anvl_ssa::{
        LoweringParameter, LoweringSignature, Ownership, SsaInterpreter, SsaType, lower_program,
    };
    use anvl_type::{CanonicalType, PrimitiveType};

    const DIGITS: &str =
        "module digits; pub fn is_digit(x: u8) -> bool !{} { x >= 48_u8 && x <= 57_u8 }";
    const APP: &[u8] =
        b"module main; use digits::is_digit; fn main(x: u8) -> bool !{} { is_digit(x) }";

    fn modules<'a>(digits: &'a Parsed, app: &'a Parsed) -> [ModuleInput<'a>; 2] {
        [
            ModuleInput::new("pkg:r03", "digits", digits),
            ModuleInput::new("pkg:r03", "main", app),
        ]
    }

    #[test]
    fn public_digit_import_w32() {
        check_import(TargetPointerWidth::W32);
    }

    #[test]
    fn public_digit_import_w64() {
        check_import(TargetPointerWidth::W64);
    }

    fn check_import(target: TargetPointerWidth) {
        let digits = parsed(DIGITS.as_bytes());
        let app = parsed(APP);
        let inputs = modules(&digits, &app);
        let (resolved, checked, semantic) = frontend(&inputs, false, u16::from(target.bits()));
        assert!(resolved.trusted_log_stream().is_none());
        assert!(checked.trusted_log_stream().is_none());
        let main = resolved.module("pkg:r03", "main").unwrap();
        let entry = main.symbol("main").unwrap().id();
        let library = resolved.module("pkg:r03", "digits").unwrap();
        let digit = semantic
            .subject(library.symbol("is_digit").unwrap().id())
            .unwrap();
        let limits = CompilationLimits::default().elaboration;
        assert_eq!(
            elaborate_checked_module(
                inputs[1], &resolved, &checked, &semantic, entry, target, limits
            )
            .unwrap_err(),
            ElaborationError::InvalidInput
        );
        let graph = elaborate_checked_modules(
            &inputs, &resolved, &checked, &semantic, entry, target, limits,
        )
        .expect("ordinary same-package imports must elaborate both function bodies");
        assert!(
            !graph
                .nodes()
                .iter()
                .any(|node| matches!(node.operation(), SemanticOp::HostCall { .. }))
        );
        assert_eq!(graph.target_pointer_width(), target);
        assert_eq!(graph.definitions().len(), 2);
        assert_eq!(
            graph.definitions()[graph.entry().get() as usize].subject(),
            semantic.subject(entry).unwrap()
        );
        assert!(graph.nodes().iter().any(|node| matches!(
            node.operation(),
            SemanticOp::Call { definition, .. }
                if graph.definitions()[definition.get() as usize].subject() == digit
        )));
        check_digit_boundaries(&graph);
        let reversed = elaborate_checked_modules(
            &[inputs[1], inputs[0]],
            &resolved,
            &checked,
            &semantic,
            entry,
            target,
            limits,
        )
        .unwrap();
        assert_eq!(reversed.entry(), graph.entry());
        assert_eq!(reversed.definitions(), graph.definitions());
        assert_eq!(reversed.nodes(), graph.nodes());
    }

    #[test]
    fn imported_alias_calls_the_defining_module_despite_a_local_namesake() {
        let digits = parsed(DIGITS.as_bytes());
        let app = parsed(
            b"module main; use digits::is_digit as classify;
            fn is_digit(x: u8) -> bool !{} { false }
            fn main(x: u8) -> bool !{} { classify(x) }",
        );
        let inputs = modules(&digits, &app);
        let (resolved, checked, semantic) = frontend(&inputs, false, 64);
        let main = resolved.module("pkg:r03", "main").unwrap();
        let graph = elaborate_checked_modules(
            &inputs,
            &resolved,
            &checked,
            &semantic,
            main.symbol("main").unwrap().id(),
            TargetPointerWidth::W64,
            CompilationLimits::default().elaboration,
        )
        .unwrap();
        check_digit_boundaries(&graph);
    }

    #[test]
    fn ordinary_imports_require_the_exact_checked_sources_and_target() {
        let digits = parsed(DIGITS.as_bytes());
        let changed = parsed(DIGITS.replace("57_u8", "58_u8").as_bytes());
        let app = parsed(APP);
        let inputs = modules(&digits, &app);
        let stale = modules(&changed, &app);
        let (resolved, checked, semantic) = frontend(&inputs, false, 64);
        let (other_resolved, other_checked, other_semantic) = frontend(&stale, false, 64);
        let entry = resolved
            .module("pkg:r03", "main")
            .unwrap()
            .symbol("main")
            .unwrap()
            .id();
        let target = TargetPointerWidth::W64;
        let limits = CompilationLimits::default().elaboration;
        let reject = |sources: &[ModuleInput<'_>],
                      resolution: &ResolvedGraph,
                      types: &CheckedGraph,
                      metadata: &BuildGraph,
                      width| {
            assert_eq!(
                elaborate_checked_modules(
                    sources, resolution, types, metadata, entry, width, limits
                )
                .unwrap_err(),
                ElaborationError::InvalidInput
            );
        };
        for wrong in [
            &inputs[1..],
            &[inputs[1], inputs[1]],
            &[inputs[0], inputs[1], inputs[0]],
            &stale,
            &[ModuleInput::new("pkg:r03", "digits", &app), inputs[1]],
        ] {
            reject(wrong, &resolved, &checked, &semantic, target);
        }
        reject(&inputs, &other_resolved, &checked, &semantic, target);
        reject(&inputs, &resolved, &other_checked, &semantic, target);
        reject(&inputs, &resolved, &checked, &other_semantic, target);
        reject(
            &inputs,
            &resolved,
            &checked,
            &semantic,
            TargetPointerWidth::W32,
        );
        assert_eq!(
            elaborate_checked_modules(
                &inputs,
                &resolved,
                &checked,
                &semantic,
                entry,
                target,
                anvl_elaborate::ElaborationLimits::new(1, 1024, 128),
            )
            .unwrap_err(),
            ElaborationError::LimitExceeded("definitions")
        );
        assert_eq!(
            elaborate_log_stream_module(
                &inputs, &resolved, &checked, &semantic, entry, target, limits
            )
            .unwrap_err(),
            ElaborationError::InvalidInput
        );
    }

    #[test]
    fn ordinary_imports_reject_cross_package_and_trusted_graphs() {
        let digits = parsed(DIGITS.as_bytes());
        let app = parsed(APP);
        let library = parsed(TYPES);
        let plain = parsed(b"module main; fn main() -> u8 !{} { 7_u8 }");
        for (inputs, trusted) in [
            (
                [
                    ModuleInput::new("pkg:other", "digits", &digits),
                    ModuleInput::new("pkg:r03", "main", &app),
                ],
                false,
            ),
            (
                [
                    ModuleInput::new("pkg:anvl-log-stream-0.1", "log_stream", &library),
                    ModuleInput::new("pkg:anvl-log-stream-0.1", "main", &plain),
                ],
                true,
            ),
        ] {
            let (resolved, checked, semantic) = frontend(&inputs, trusted, 64);
            let main = resolved.module(inputs[1].package_id, "main").unwrap();
            assert_eq!(
                elaborate_checked_modules(
                    &inputs,
                    &resolved,
                    &checked,
                    &semantic,
                    main.symbol("main").unwrap().id(),
                    TargetPointerWidth::W64,
                    CompilationLimits::default().elaboration,
                )
                .unwrap_err(),
                ElaborationError::InvalidInput
            );
        }
    }

    fn check_digit_boundaries(graph: &ExecutableGraph) {
        let target = graph.target_pointer_width();
        let byte = CanonicalType::Primitive(PrimitiveType::U8);
        let boolean = CanonicalType::Primitive(PrimitiveType::Bool);
        // Every fixture function has the same signature, independent of definition order.
        let signatures = graph
            .definitions()
            .iter()
            .enumerate()
            .map(|(i, definition)| {
                let [parameter] = definition.parameters() else {
                    panic!("expected one byte parameter");
                };
                let argument = LoweringParameter::new(
                    parameter.binder().clone(),
                    SsaType::Language(byte.clone()),
                    Ownership::Copy,
                );
                (
                    DefinitionIndex::new(i as u32),
                    LoweringSignature::new([argument], SsaType::Language(boolean.clone()), []),
                )
            });
        let mut budget = AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
        let program = lower_program(graph, signatures, CompilationLimits::default().ssa)
            .unwrap()
            .admit(&mut budget)
            .unwrap();
        let context = program.nominal_context().unwrap();
        for (value, expected) in [(47, false), (48, true), (57, true), (58, false)] {
            let argument = ValidatedValue::from_untyped(
                RuntimeValue::Unsigned {
                    width: IntegerWidth::W8,
                    value,
                },
                byte.clone(),
                context.clone(),
                target,
                &mut budget,
            )
            .unwrap();
            let input = MachineInput::from_typed(
                vec![argument],
                [],
                [],
                MachineLimits::generous(),
                context.clone(),
                program.entry(),
                target,
                &mut budget,
            )
            .unwrap();
            let reference = Interpreter::new_with_admitted_input(graph, input.clone())
                .unwrap()
                .run()
                .semantic_observation();
            let ssa = SsaInterpreter::new_with_admitted_input(&program, input)
                .unwrap()
                .run();
            assert_eq!(reference, ssa, "{target:?}, byte {value}");
            assert!(reference.complete());
            assert_eq!(
                reference.outcome(),
                Some(&Outcome::Return(RuntimeValue::Bool(expected))),
                "{target:?}, byte {value}"
            );
        }
    }

    #[test]
    fn private_and_missing_digit_imports_fail_resolution() {
        let app = parsed(APP);
        for (source, code) in [
            (DIGITS.replace("pub fn", "fn"), "N2005"),
            (DIGITS.replace("is_digit", "other"), "N2001"),
        ] {
            let digits = parsed(source.as_bytes());
            let resolved = resolve_graph(
                &modules(&digits, &app),
                ResolveLimits::new(4, 64, 64, 100_000, 64, 65_536),
            )
            .unwrap();
            assert!(!resolved.is_build_accepted());
            assert_eq!(resolved.diagnostic_codes(), [code]);
        }
    }

    #[test]
    fn imported_digit_signature_rejects_a_byte_for_bool() {
        let digits = parsed(b"module digits; pub fn is_digit(x: bool) -> bool !{} { x }");
        let app = parsed(APP);
        let inputs = modules(&digits, &app);
        let resolved =
            resolve_graph(&inputs, ResolveLimits::new(4, 64, 64, 100_000, 64, 65_536)).unwrap();
        assert!(resolved.is_build_accepted());
        for width in [32, 64] {
            let checked = check_modules(
                &inputs,
                &resolved,
                CompilationLimits::default().type_check,
                CheckMode::Build,
                ConstConfig::core0(width).unwrap(),
                PatternConfig::core0(),
            )
            .unwrap();
            assert!(!checked.is_build_accepted());
            assert_eq!(checked.diagnostic_codes(), ["T3001"]);
            let error = &checked.diagnostics()[0];
            assert_eq!(
                error.expected(),
                Some(&CanonicalType::Primitive(PrimitiveType::Bool))
            );
            assert_eq!(
                error.actual(),
                Some(&CanonicalType::Primitive(PrimitiveType::U8))
            );
        }
    }

    #[test]
    fn c2_inout_private_helper_w32() {
        check_inout_private_helper(TargetPointerWidth::W32);
    }

    #[test]
    fn c2_inout_private_helper_w64() {
        check_inout_private_helper(TargetPointerWidth::W64);
    }

    fn check_inout_private_helper(target: TargetPointerWidth) {
        // A small output buffer makes every copied-back byte observable.
        let digits = parsed(
            b"module digits;
        fn marker() -> u8 !{} { 42_u8 }
        pub fn write_marker(inout out: [u8; 3]) -> u8 !{panic} {
            out[1_usize] = marker();
            0_u8
        }",
        );
        let app = parsed(
            b"module main;
        use digits::write_marker;
        fn marker() -> u8 !{} { 99_u8 }
        fn main(inout out: [u8; 3]) -> u8 !{panic} { write_marker(inout out) }",
        );
        let inputs = modules(&digits, &app);
        let (resolved, checked, semantic) = frontend(&inputs, false, u16::from(target.bits()));
        let main = resolved.module("pkg:r03", "main").unwrap();
        let graph = elaborate_checked_modules(
            &inputs,
            &resolved,
            &checked,
            &semantic,
            main.symbol("main").unwrap().id(),
            target,
            CompilationLimits::default().elaboration,
        )
        .expect("imported writer must retain its private helper and inout parameter");
        let bytes = |a, b, c| RuntimeValue::Array(Box::new([c2_byte(a), c2_byte(b), c2_byte(c)]));
        let ty = CanonicalType::Array {
            element: Box::new(CanonicalType::Primitive(PrimitiveType::U8)),
            length: 3,
        };
        let result = c2_observe(&graph, vec![(bytes(13, 7, 91), ty)]);
        assert_eq!(result.outcome(), Some(&Outcome::Return(c2_byte(0))));
        assert_eq!(result.inout_outputs(), [bytes(13, 42, 91)]);
    }

    #[test]
    fn c2_imported_render_result_w32() {
        check_imported_render_result(TargetPointerWidth::W32);
    }

    #[test]
    fn c2_imported_render_result_w64() {
        check_imported_render_result(TargetPointerWidth::W64);
    }

    fn check_imported_render_result(target: TargetPointerWidth) {
        // Same status and byte-count fields as examples/log-analysis/kernel.anvl.
        let digits = parsed(
            b"module digits;
        pub struct RenderResult { pub status: u8, pub used: usize, }
        pub fn finish() -> RenderResult !{} {
            RenderResult { status: 0_u8, used: 2_usize }
        }",
        );
        let app = parsed(
            b"module main;
        use digits::{RenderResult, finish};
        fn main() -> RenderResult !{} { finish() }",
        );
        let inputs = modules(&digits, &app);
        let (resolved, checked, semantic) = frontend(&inputs, false, u16::from(target.bits()));
        let main = resolved.module("pkg:r03", "main").unwrap();
        let library = resolved.module("pkg:r03", "digits").unwrap();
        let record = library.symbol("RenderResult").unwrap().id();
        assert_eq!(main.binding("RenderResult").unwrap().target_id(), record);
        let graph = elaborate_checked_modules(
            &inputs,
            &resolved,
            &checked,
            &semantic,
            main.symbol("main").unwrap().id(),
            target,
            CompilationLimits::default().elaboration,
        )
        .expect("an imported public record must retain its defining type across the call");
        let result = c2_observe(&graph, vec![]);
        let width = match target {
            TargetPointerWidth::W32 => IntegerWidth::Pointer32,
            TargetPointerWidth::W64 => IntegerWidth::Pointer64,
        };
        let expected = RuntimeValue::Record {
            definition: semantic.subject(record).unwrap().clone(),
            fields: Box::new([c2_byte(0), RuntimeValue::Unsigned { width, value: 2 }]),
        };
        assert_eq!(result.outcome(), Some(&Outcome::Return(expected)));
        assert!(result.inout_outputs().is_empty());
    }

    fn c2_byte(value: u128) -> RuntimeValue {
        RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value,
        }
    }

    fn c2_observe(
        graph: &ExecutableGraph,
        arguments: Vec<(RuntimeValue, CanonicalType)>,
    ) -> anvl_runtime::SemanticObservation {
        let mut budget = AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
        let program = checked_modules::lower(graph, &mut budget);
        checked_modules::observe(
            graph,
            &program,
            arguments,
            &mut budget,
            format_args!("{:?}", graph.target_pointer_width()),
        )
    }

    #[test]
    fn c2_private_and_missing_record_imports_fail_resolution() {
        let app = parsed(b"module main; use digits::RenderResult; fn main() -> u8 !{} { 0_u8 }");
        for (source, code) in [
            (
                "module digits; struct RenderResult { status: u8, }",
                "N2005",
            ),
            (
                "module digits; pub struct Other { pub status: u8, }",
                "N2001",
            ),
        ] {
            let digits = parsed(source.as_bytes());
            let resolved = resolve_graph(
                &modules(&digits, &app),
                ResolveLimits::new(4, 64, 64, 100_000, 64, 65_536),
            )
            .unwrap();
            assert!(!resolved.is_build_accepted());
            assert_eq!(resolved.diagnostic_codes(), [code]);
        }
    }

    #[test]
    fn c2_local_record_does_not_replace_an_unrelated_import() {
        // `Item` is a local record and `External` is the other file's item.
        // Confusing them makes each body ill-typed or changes the 7.
        for (source, body) in [
            (
                "module digits; pub enum Item { Pending, }",
                "match External::Pending { External::Pending => 7_u8, }",
            ),
            (
                "module digits; pub type Item = u8;",
                "let x: External = 7_u8; x",
            ),
            ("module digits; pub const Item: u8 = 7_u8;", "External"),
        ] {
            let app = parsed(
                format!(
                    "module main; use digits::Item as External;
                     pub struct Item {{ pub value: u8, }}
                     fn main() -> u8 !{{}} {{ {body} }}"
                )
                .as_bytes(),
            );
            let digits = parsed(source.as_bytes());
            let inputs = modules(&digits, &app);
            let (resolved, checked, semantic) = frontend(&inputs, false, 64);
            let main = resolved.module("pkg:r03", "main").unwrap();
            let graph = elaborate_checked_modules(
                &inputs,
                &resolved,
                &checked,
                &semantic,
                main.symbol("main").unwrap().id(),
                TargetPointerWidth::W64,
                CompilationLimits::default().elaboration,
            )
            .unwrap();
            assert_eq!(
                c2_observe(&graph, vec![]).outcome(),
                Some(&Outcome::Return(c2_byte(7))),
                "{source}"
            );
        }
    }

    #[test]
    fn c7_shared_decimal_w32() {
        check_shared_decimal(TargetPointerWidth::W32);
    }

    #[test]
    fn c7_shared_decimal_w64() {
        check_shared_decimal(TargetPointerWidth::W64);
    }

    fn check_shared_decimal(target: TargetPointerWidth) {
        let shared = parsed(include_bytes!(
            "../../../examples/log-analysis/shared/shared.anvl"
        ));
        let app = parsed(
            b"module main;
            use shared::{DecimalState, decimal_begin, decimal_push};

            fn feed(initial: DecimalState, input: [u8; 20], start: usize, end: usize, maximum: u64) -> DecimalState !{panic} {
                var state = initial;
                var cursor = start;
                while cursor < end {
                    state = decimal_push(state, input[cursor], maximum);
                    cursor = cursor + 1_usize;
                };
                state
            }

            fn main(input: [u8; 20], length: usize, maximum: u64) -> DecimalState !{panic} {
                let split = length / 2_usize;
                let prefix = feed(decimal_begin(), input, 0_usize, split, maximum);
                feed(prefix, input, split, length, maximum)
            }",
        );
        let inputs = [
            ModuleInput::new("pkg:r03", "shared", &shared),
            ModuleInput::new("pkg:r03", "main", &app),
        ];
        let (resolved, checked, semantic) = frontend(&inputs, false, u16::from(target.bits()));
        let main = resolved.module("pkg:r03", "main").unwrap();
        let library = resolved.module("pkg:r03", "shared").unwrap();
        let state = semantic
            .subject(library.symbol("DecimalState").unwrap().id())
            .unwrap();
        let graph = elaborate_checked_modules(
            &inputs,
            &resolved,
            &checked,
            &semantic,
            main.symbol("main").unwrap().id(),
            target,
            CompilationLimits::default().elaboration,
        )
        .unwrap();

        // State fields are valid, seen, value. Only a valid, nonempty token can finish.
        let invalid = (false, true, 0);
        let small = u64::from(u32::MAX);
        let large = u64::MAX;
        type Case<'a> = (&'a [u8], u64, (bool, bool, u64));
        let cases: &[Case<'_>] = &[
            (b"", small, (true, false, 0)),
            (b"0", small, (true, true, 0)),
            (b"42", small, (true, true, 42)),
            (b"4294967295", small, (true, true, 4_294_967_295)),
            (b"4294967296", large, (true, true, 4_294_967_296)),
            (b"18446744073709551615", large, (true, true, u64::MAX)),
            (b"18446744073709551616", large, invalid),
            (b"99999999999999999999", large, invalid),
            (b"00", small, invalid),
            (b"01", small, invalid),
            (b"-0", small, invalid),
            (b"+7", small, invalid),
            (b" 7", small, invalid),
            (b"7 ", small, invalid),
            (b"1.0", small, invalid),
            (b"1e2", small, invalid),
            (b"\xd9\xa1", small, invalid),
            (b"\"7\"", small, invalid),
            (b"1\x0023", small, invalid),
            (b"1x23", small, invalid),
            (b"4294967296", small, invalid),
            (b"0", 0, (true, true, 0)),
            (b"1", 0, invalid),
            (b"9", 1, invalid),
            (b"10", 10, (true, true, 10)),
        ];
        let pointer = match target {
            TargetPointerWidth::W32 => IntegerWidth::Pointer32,
            TargetPointerWidth::W64 => IntegerWidth::Pointer64,
        };
        let word = |value: u64| RuntimeValue::Unsigned {
            width: IntegerWidth::W64,
            value: u128::from(value),
        };
        let bytes = CanonicalType::Array {
            element: Box::new(CanonicalType::Primitive(PrimitiveType::U8)),
            length: 20,
        };
        for &(token, maximum, (valid, seen, value)) in cases {
            let mut padded = [0xff; 20];
            padded[..token.len()].copy_from_slice(token);
            let input = RuntimeValue::Array(Box::new(padded.map(|byte| c2_byte(byte.into()))));
            let length = RuntimeValue::Unsigned {
                width: pointer,
                value: token.len() as u128,
            };
            let result = c2_observe(
                &graph,
                vec![
                    (input, bytes.clone()),
                    (length, CanonicalType::Primitive(PrimitiveType::Usize)),
                    (word(maximum), CanonicalType::Primitive(PrimitiveType::U64)),
                ],
            );
            let expected = RuntimeValue::Record {
                definition: state.clone(),
                fields: Box::new([
                    RuntimeValue::Bool(valid),
                    RuntimeValue::Bool(seen),
                    word(value),
                ]),
            };
            assert_eq!(
                result.outcome(),
                Some(&Outcome::Return(expected)),
                "{target:?}, token {token:?}, maximum {maximum}"
            );
        }
    }
}
