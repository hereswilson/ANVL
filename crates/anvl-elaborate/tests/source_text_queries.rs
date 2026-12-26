use anvl_elaborate::compile_source_with_admission;
use anvl_runtime::{
    AllocationOperation, Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue,
    TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;

/// Run a program in both interpreters and return what it asked the allocator for.
fn check(source: &str, expected: RuntimeValue) -> Vec<(AllocationOperation, u64)> {
    let [narrow, wide] = [TargetPointerWidth::W32, TargetPointerWidth::W64].map(|target| {
        let mut budget = AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
        let compiled =
            compile_source_with_admission(source.as_bytes(), target, &mut budget).unwrap();
        let input = MachineInput::from_typed(
            vec![],
            [],
            [],
            MachineLimits::generous(),
            compiled.program.nominal_context().unwrap(),
            compiled.program.entry(),
            target,
            &mut budget,
        )
        .unwrap()
        .with_sufficient_resources();
        let reference = Interpreter::new_with_admitted_input(&compiled.graph, input.clone())
            .unwrap()
            .run()
            .semantic_observation();
        let ssa = SsaInterpreter::new_with_admitted_input(&compiled.program, input)
            .unwrap()
            .run();
        assert_eq!(reference, ssa);
        assert!(reference.complete(), "{reference:?}");
        assert_eq!(
            reference.outcome(),
            Some(&Outcome::Return(expected.clone()))
        );
        let requests = reference.allocation_events().iter().map(|event| {
            let request = event.request();
            (request.operation(), request.logical_extent())
        });
        requests.collect::<Vec<_>>()
    });
    assert_eq!(narrow, wide);
    wide
}

#[test]
fn unicode_scalars_and_end_of_text_are_exact() {
    for (text, index, arm) in [
        ("aé🦀", "0_usize", "Option::Some('a')"),
        ("aé🦀", "1_usize", "Option::Some('é')"),
        ("aé🦀", "2_usize", "Option::Some('🦀')"),
        ("aé🦀", "3_usize", "Option::None"),
        ("", "0_usize", "Option::None"),
        ("aé🦀", "4294967295_usize", "Option::None"),
    ] {
        check(
            &format!(
                "module main; fn at(s:text,i:usize)->Option<char> !{{}} {{ text::scalar_at(s,i) }} fn main()->bool !{{}} {{ match at(\"{text}\",{index}) {{ {arm}=>true, _=>false, }} }}"
            ),
            RuntimeValue::Bool(true),
        );
    }
    check(
        "module main; fn main()->bool !{} { let s=\"aé🦀\"; text::byte_len(s)==7_usize && text::scalar_count(s)==3_usize }",
        RuntimeValue::Bool(true),
    );
}

#[test]
fn text_then_index_evaluate_once_and_do_not_consume_the_text() {
    check(
        "module main; fn text_value(inout n:u8)->text !{panic} { n=n*10_u8+1_u8; \"ab\" } fn index(inout n:u8)->usize !{panic} { n=n*10_u8+2_u8; 1_usize } fn main()->bool !{panic} { var n=0_u8; let c=text::scalar_at(text_value(inout n),index(inout n)); let s=\"é\"; let one=text::scalar_at(s,0_usize); let two=text::scalar_at(s,0_usize); match (c,one,two) { (Option::Some('b'),Option::Some('é'),Option::Some('é'))=>n==12_u8, _=>false, } }",
        RuntimeValue::Bool(true),
    );
}

#[test]
fn text_cursors_follow_the_value_across_calls_rewinds_and_misses() {
    check(
        r#"module main;
        fn at(s: text, i: usize) -> Option<char> { text::scalar_at(s, i) }
        fn main() -> bool {
            let a = "🦀a";
            let b = "a🦀";
            at(a, 0_usize) == Option::Some('🦀') &&
            at(b, 0_usize) == Option::Some('a') &&
            at(a, 1_usize) == Option::Some('a') &&
            at(b, 1_usize) == Option::Some('🦀') &&
            at(a, 1_usize) == Option::Some('a') &&
            at(a, 2_usize) == Option::None &&
            at(b, 4294967295_usize) == Option::None &&
            at(b, 0_usize) == Option::Some('a') &&
            at(a, 0_usize) == Option::Some('🦀')
        }"#,
        RuntimeValue::Bool(true),
    );
}

#[test]
fn shared_text_keeps_the_full_logical_read_charge() {
    use anvl_runtime::ReferenceCostPolicy;
    let source = b"module main;
        fn peek(s: text) -> bool {
            text::scalar_at(s, 0_usize) == Option::Some('x') &&
            text::scalar_at(s, 1_usize) == Option::Some('y')
        }
        fn main(s: text) -> bool { peek(s) }";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = anvl_elaborate::compile_source(source, target).unwrap();
        for policy in [
            ReferenceCostPolicy::Legacy,
            ReferenceCostPolicy::BorrowedIndexV1,
            ReferenceCostPolicy::ElementChargeV2,
        ] {
            let charged = |s: &str| {
                let input = MachineInput::new(
                    [RuntimeValue::Text(s.into())],
                    [],
                    [],
                    MachineLimits::generous(),
                )
                .unwrap();
                let result = Interpreter::new(&compiled.graph, input)
                    .with_cost_policy(policy)
                    .run();
                assert_eq!(
                    result.outcome(),
                    Some(&Outcome::Return(RuntimeValue::Bool(true)))
                );
                result.audit().value_bytes()
            };
            // Four extra UTF-8 bytes for the read argument and each of the two queries.
            assert_eq!(charged("xy🦀") - charged("xy"), 12);
        }
    }
}

#[test]
fn a_slice_copies_whole_characters_or_nothing() {
    // TXT-002. "aé🦀" has three characters in seven bytes.
    for (range, expected, bytes) in [
        ("0, 3", Some("aé🦀"), 7),
        ("0, 1", Some("a"), 1),
        ("1, 2", Some("é"), 2),
        ("1, 3", Some("é🦀"), 6),
        ("2, 3", Some("🦀"), 4),
        ("0, 0", Some(""), 0),
        ("3, 3", Some(""), 0),
        ("0, 4", None, 0),
        ("3, 4", None, 0),
        ("4, 4", None, 0),
        ("2, 1", None, 0),
        ("0, 4294967295", None, 0),
        ("4294967295, 4294967295", None, 0),
        ("4294967295, 0", None, 0),
    ] {
        let expected = expected.map_or("Option::None".into(), |text| {
            format!("Option::Some(\"{text}\")")
        });
        let source = format!(
            "module main;
             fn main() -> bool !{{alloc}} {{ text::slice(\"aé🦀\", {range}) == {expected} }}"
        );
        let requests = check(&source, RuntimeValue::Bool(true));
        // A range that does not exist asks for no memory. An empty one does.
        let asked = (expected != "Option::None").then_some((AllocationOperation::TextSlice, bytes));
        assert_eq!(requests, Vec::from_iter(asked), "{range}");
    }
}

#[test]
fn a_slice_reads_its_text_and_evaluates_left_to_right() {
    check(
        r#"module main;
        struct Line { body: text, }
        fn name(inout n: u32) -> text !{panic} { n = n * 10 + 1; "aé🦀" }
        fn at(inout n: u32, digit: u32) -> usize !{panic} { n = n * 10 + digit; usize(digit) - 2 }
        fn piece(line: text) -> Option<text> !{alloc} { text::slice(line, 1, 2) }
        fn main() -> bool !{alloc, panic} {
            var n = 0_u32;
            let first = text::slice(name(inout n), at(inout n, 2), at(inout n, 3));
            let line = Line { body: text::clone("水é") };
            let field = text::slice(line.body, 0, 1);
            let again = match piece(line.body) { Option::Some(t) => text::slice(t, 0, 1), Option::None => Option::None, };
            let joined = text::slice(text::concat(line.body, "z"), 1, 3);
            n == 123 && first == Option::Some("a") && field == Option::Some("水")
                && again == Option::Some("é") && joined == Option::Some("éz") && line.body == "水é"
        }"#,
        RuntimeValue::Bool(true),
    );
}

#[test]
fn text_queries_require_exact_argument_types() {
    for (source, code) in [
        (
            "module main; fn main()->Option<text> !{alloc} { text::slice(true,0,1) }",
            "T3001",
        ),
        (
            "module main; fn main()->Option<text> !{alloc} { text::slice(\"abc\",0,1_u32) }",
            "T3003",
        ),
        (
            "module main; fn main()->Option<text> !{alloc} { text::slice(\"abc\",0) }",
            "T3001",
        ),
        (
            "module main; fn main()->Option<text> !{} { text::slice(\"abc\",0,1) }",
            "E5001",
        ),
        (
            "module main; fn main()->usize !{} { text::byte_len(true) }",
            "T3001",
        ),
        (
            "module main; fn main()->Option<char> !{} { text::scalar_at(\"abc\",0_u32) }",
            "T3003",
        ),
    ] {
        let error = anvl_elaborate::compile_source(source.as_bytes(), TargetPointerWidth::W64)
            .err()
            .unwrap();
        assert!(error.contains(code), "{error}");
    }
}
