use super::test_support::{entry_body, lowered};
use super::*;

const WORDS: &str = include_str!("../../../../../../examples/word_count.anvl");
const SEARCH: &str = include_str!("../../../../../../examples/native-tools/search.anvl");
const COUNT: &str = "module main;
    fn main(input:text)->usize !{panic} {
        var at=0_usize;
        var n=0_usize;
        loop {
            let ch=match text::scalar_at(input,at) {
                Option::Some(c)=>c,
                Option::None=>{ break; },
            };
            if ch=='x' { n=n+1_usize; };
            at=at+1_usize;
        };
        n
    }";

fn overlap() -> String {
    SEARCH
        .replace("'f'", "'a'")
        .replace("'n'", "'a'")
        .replace("' '", "'a'")
        .replace(r"'\n'", "'|'")
}

fn vectorized(source: &str, opt: Optimization) -> bool {
    let body = entry_body(&lowered(source), opt);
    body.layout
        .blocks()
        .flat_map(|b| body.layout.block_insts(b))
        .any(|i| body.dfg.insts[i].opcode() == ir::Opcode::VhighBits)
}

#[test]
fn vectorize_only_proven_scans_in_speed_mode() {
    for source in [WORDS, SEARCH, COUNT, &overlap()] {
        assert!(!vectorized(source, Optimization::None));
        assert!(vectorized(source, Optimization::Speed));
    }
    for changed in [
        WORDS.replace("pos + 1", "pos + 2"),
        WORDS.replace("words + 1", "words + 2"),
        WORDS.replace("!separator && !in_word", "!separator && in_word"),
        SEARCH.replace("seen_f && c", "!seen_f && c"),
        SEARCH.replace("!matched", "matched"),
        COUNT.replace("ch=='x'", "ch=='x' && n==0_usize"),
        COUNT.replace("if ch", "if ch=='z' { break; }; if ch"),
    ] {
        assert!(!vectorized(&changed, Optimization::Speed), "{changed}");
    }
}

#[cfg(anvl_native_sdk)]
#[test]
fn scan_carries_bounds_and_overflow_match_scalar_execution() {
    use anvl_runtime::{IntegerWidth, MachineInput, MachineLimits, Outcome, RuntimeValue};
    fn check(source: &str, cases: &[(&str, Option<u128>)]) {
        assert!(vectorized(source, Optimization::Speed));
        let p = lowered(source);
        for optimization in [Optimization::None, Optimization::Speed] {
            let linked = compile(
                &p,
                &Options {
                    optimization,
                    ..Options::default()
                },
            )
            .unwrap()
            .link(NonZeroUsize::MIN)
            .unwrap();
            for &(text, expected) in cases {
                let input = MachineInput::new(
                    [RuntimeValue::Text(text.into())],
                    [],
                    [],
                    MachineLimits::generous(),
                )
                .unwrap()
                .with_sufficient_resources();
                let reference =
                    interpret_with_input(&p, &input, ExecutionLimits::default()).unwrap();
                match expected {
                    Some(value) => assert_eq!(
                        reference.outcome(),
                        Some(&Outcome::Return(RuntimeValue::Unsigned {
                            width: IntegerWidth::Pointer64,
                            value
                        }))
                    ),
                    None => assert!(
                        matches!(reference.outcome(),Some(Outcome::Panic(info)) if info.payload()==&PanicPayload::Overflow)
                    ),
                }
                assert_eq!(
                    linked.execute(&input).unwrap().observation,
                    reference,
                    "{optimization:?} {text:?}"
                );
            }
        }
    }
    check(
        &overlap(),
        &[
            ("..............aaaaaaa|aaaa|aa|aaaaaaa", Some(3)),
            ("...............aaa|aaa...........aaa", Some(2)),
            ("aaa水aaa|aa🙂a", Some(1)),
        ],
    );
    check(
        &COUNT.replace("at=0", "at=1"),
        &[("xxxxxxxxxxxxxxxxxx", Some(17)), ("x", Some(0))],
    );
    check(
        &COUNT.replace("at=0", "at=18446744073709551615"),
        &[("xxxxxxxxxxxxxxxxxxxx", Some(0))],
    );
    // Exactly sixteen increments fit. A seventeenth must fail at the
    // original site, even when there is enough input for a second vector.
    check(
        &COUNT.replace("n=0", "n=18446744073709551599"),
        &[
            ("xxxxxxxxxxxxxxxx................", Some(u64::MAX.into())),
            ("xxxxxxxxxxxxxxxxx...............", None),
        ],
    );
}
