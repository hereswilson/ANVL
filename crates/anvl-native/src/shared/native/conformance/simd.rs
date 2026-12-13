use super::*;
use anvl_runtime::{Outcome, RuntimeValue};

#[test]
fn ascii_entry_scan_needs_no_per_character_runtime_call() {
    let p = lowered(
        "module main;fn main(s:text)->bool !{panic}{
            var i = 0_usize;
            loop {
                match text::scalar_at(s, i) {
                    Option::None => { break; },
                    Option::Some(c) => {
                        if c != 'x' && c != '🦀' { return false; };
                        i = i + 1_usize;
                    },
                };
            };
            i == 32_usize && text::scalar_at(s, 18446744073709551615_usize)==Option::None
                && text::scalar_at(\"é\", 0_usize)==Option::Some('é')
        }",
    );
    let runtime = runtime_fixture(
        "native_owned_runtime.h",
        "if (op==OWN_TEXT_SCALAR_COUNT||op==OWN_TEXT_SCALAR_AT)",
        "if (op==OWN_TEXT_SCALAR_AT && a==input_descriptor[0] && b==input_scalars) infrastructure(36);
         if (op==OWN_TEXT_SCALAR_COUNT||op==OWN_TEXT_SCALAR_AT)",
    );
    let linked = compile(&p, &Options::default())
        .unwrap()
        .link_test_runtime(&runtime)
        .unwrap();
    for (s, expected) in [
        ("x".repeat(32), true),
        ("🦀".repeat(32), true),
        ("x".repeat(31) + "y", false),
        ("x".repeat(33), false),
        (String::new(), false),
    ] {
        let result = linked
            .execute(&input([RuntimeValue::Text(s.into())]))
            .unwrap();
        assert_eq!(
            result.observation.outcome(),
            Some(&Outcome::Return(RuntimeValue::Bool(expected)))
        );
    }
}

#[test]
fn validated_unicode_supports_skips_repeats_and_backward_access() {
    let p = lowered(
        "module main;fn main(s:text)->bool{
            text::scalar_count(s)==6_usize &&
            text::scalar_at(s, 3_usize)==Option::Some('🦀') &&
            text::scalar_at(s, 3_usize)==Option::Some('🦀') &&
            text::scalar_at(s, 0_usize)==Option::Some('é') &&
            text::scalar_at(s, 1_usize)==Option::Some('水') &&
            text::scalar_at(s, 2_usize)==Option::Some('a') &&
            text::scalar_at(s, 5_usize)==Option::Some('ÿ') &&
            text::scalar_at(s, 6_usize)==Option::None &&
            text::scalar_at(s, 18446744073709551615_usize)==Option::None &&
            text::scalar_at(s, 4_usize)==Option::Some('x')
        }",
    );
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
        for (s, expected) in [("é水a🦀xÿ", true), ("é水a🦀xý", false), ("é水a🦀x", false)]
        {
            let result = linked
                .execute(&input([RuntimeValue::Text(s.into())]))
                .unwrap();
            assert_eq!(
                result.observation.outcome(),
                Some(&Outcome::Return(RuntimeValue::Bool(expected)))
            );
        }
    }
}

#[test]
fn independent_text_at_a_join_never_inherits_the_input_count() {
    let p = lowered(
        r#"module main;fn main(s:text)->bool {
            let other = if text::byte_len(s)==2_usize { "é" } else { "🦀" };
            text::scalar_at(s, 0_usize)==Option::Some('x') &&
                text::scalar_count(other)==1_usize &&
                text::scalar_at(other, 0_usize)!=Option::Some('x') &&
                text::scalar_at(other, 1_usize)==Option::None
        }"#,
    );
    let linked = compile(&p, &Options::default())
        .unwrap()
        .link(NonZeroUsize::MIN)
        .unwrap();
    for s in ["xx", "xxxx"] {
        let result = linked
            .execute(&input([RuntimeValue::Text(s.into())]))
            .unwrap();
        assert_eq!(
            result.observation.outcome(),
            Some(&Outcome::Return(RuntimeValue::Bool(true)))
        );
    }
}

#[test]
fn count_skips_full_ascii_blocks_and_decodes_mixed_blocks() {
    let p = lowered("module main;fn main(s:text)->bool{text::scalar_count(s)==text::byte_len(s)}");
    // An ASCII scan should leave at most 15 bytes to the scalar decoder.
    let runtime = runtime_fixture(
        "native_owned_runtime.h",
        "uint32_t scalar=bytes[i++];",
        "static unsigned seen; if (count && ++seen>15) infrastructure(36);
         uint32_t scalar=bytes[i++];",
    );
    let linked = compile(&p, &Options::default())
        .unwrap()
        .link_test_runtime(&runtime)
        .unwrap();
    for length in [0, 1, 15, 16, 17, 31, 32, 33, 65_536] {
        let s = "a\0".repeat(length / 2) + if length % 2 == 1 { "x" } else { "" };
        let result = linked
            .execute(&input([RuntimeValue::Text(s.into())]))
            .unwrap();
        assert_eq!(
            result.observation.outcome(),
            Some(&Outcome::Return(RuntimeValue::Bool(true))),
            "{length}"
        );
    }

    let p = lowered(
        "module main;fn main(s:text)->bool{text::scalar_count(s)==34_usize &&
            text::scalar_at(s, 33_usize)==Option::Some('z') &&
            text::scalar_at(s, 34_usize)==Option::None}",
    );
    let linked = compile(&p, &Options::default())
        .unwrap()
        .link(NonZeroUsize::MIN)
        .unwrap();
    for prefix in 0..=32 {
        let s = format!("{}🦀{}z", "a".repeat(prefix), "b".repeat(32 - prefix));
        let result = linked
            .execute(&input([RuntimeValue::Text(s.into())]))
            .unwrap();
        assert_eq!(
            result.observation.outcome(),
            Some(&Outcome::Return(RuntimeValue::Bool(true))),
            "{prefix}"
        );
    }
}

#[test]
fn worker_rejects_invalid_utf8_in_every_lane_and_tail() {
    let p = lowered("module main;fn main(s:text)->bool{text::scalar_count(s)==33_usize}");
    // Corrupt the worker's copy after the parent admitted valid text.
    let runtime = runtime_fixture(
        "native_runtime.c",
        "input_scalars = text_scalar(start + 72, n, 0, 1);",
        "if (n == 33 && start[72] < n) start_frame[72 + start[72]] = 0xff;
         input_scalars = text_scalar(start + 72, n, 0, 1);",
    );
    let linked = compile(&p, &Options::default())
        .unwrap()
        .link_test_runtime(&runtime)
        .unwrap();
    // START is validated before the OS boundary acknowledgement. The
    // unmodified control must reach that acknowledgement and run normally.
    let control = linked
        .execute(&input([RuntimeValue::Text("x".repeat(33).into())]))
        .unwrap();
    assert_eq!(
        control.observation.outcome(),
        Some(&Outcome::Return(RuntimeValue::Bool(true)))
    );
    for lane in 0..=32u8 {
        let s = format!("{}{}", char::from(lane), "x".repeat(32));
        assert!(
            matches!(
                linked.execute(&input([RuntimeValue::Text(s.into())])),
                Err(NativeError::Protocol("OS boundary admission"))
            ),
            "lane {lane}"
        );
    }
}
