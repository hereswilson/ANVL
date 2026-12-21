#[path = "support/checked_modules.rs"]
mod checked_modules;

use anvl_elaborate::{CompilationLimits, elaborate_checked_modules};
use anvl_resolve::ModuleInput;
use anvl_runtime::{IntegerWidth, Outcome, RuntimeValue, SemanticOp, TargetPointerWidth};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_type::{CanonicalType, PrimitiveType};

const SHARED: &[u8] = include_bytes!("../../../examples/log-analysis/shared/shared.anvl");
const ENTRY: &[u8] = br#"
module main;
use shared::{QuotedJson, quote_json_bytes};
fn main(name: [u8; 256], length: usize) -> QuotedJson !{panic} {
    quote_json_bytes(name, length)
}
"#;
const INPUT_BYTES: usize = 256;
const OUTPUT_BYTES: usize = 1538;

fn budget() -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(2_000_000, 10_000, 128).unwrap())
}

fn unsigned(width: IntegerWidth, value: u128) -> RuntimeValue {
    RuntimeValue::Unsigned { width, value }
}

#[test]
fn imported_quoted_json_matches_exact_bytes() {
    let shared = checked_modules::parsed(SHARED);
    let app = checked_modules::parsed(ENTRY);
    let inputs = [
        ModuleInput::new("pkg:r03", "shared", &shared),
        ModuleInput::new("pkg:r03", "main", &app),
    ];
    let array = CanonicalType::Array {
        element: Box::new(CanonicalType::Primitive(PrimitiveType::U8)),
        length: INPUT_BYTES as u64,
    };
    let index = CanonicalType::Primitive(PrimitiveType::Usize);

    // These literals cover every short escape and lowercase hexadecimal.
    // The control/slash/backslash and UTF-8 names also occur in csv_fixtures.py.
    let controls = [0x0b; INPUT_BYTES];
    let escaped_controls = [
        b"\"".as_slice(),
        b"\\u000b".repeat(INPUT_BYTES).as_slice(),
        b"\"",
    ]
    .concat();
    let utf8 = b"\xc3\xa9".repeat(INPUT_BYTES / 2);
    let quoted_utf8 = [b"\"".as_slice(), utf8.as_slice(), b"\""].concat();
    let cases: &[(&str, &[u8], &[u8])] = &[
        ("ordinary", b"api", b"\"api\""),
        ("vertical tab", b"\x0b", b"\"\\u000b\""),
        (
            "controls, slash, backslash",
            b"a\x08\x0c\t\x00\x0b\x1f/\\",
            b"\"a\\b\\f\\t\\u0000\\u000b\\u001f/\\\\\"",
        ),
        ("LF and CR", b"\n\r", b"\"\\n\\r\""),
        ("UTF-8 and quote", b"\xc3\xa9\"x", b"\"\xc3\xa9\\\"x\""),
        (
            "DEL and supplementary scalar",
            b"\x7f\xf0\x9f\x98\x80",
            b"\"\x7f\xf0\x9f\x98\x80\"",
        ),
        ("empty", b"", b"\"\""),
        ("256 UTF-8 bytes", &utf8, &quoted_utf8),
        ("256 long escapes", &controls, &escaped_controls),
    ];

    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let (resolved, checked, semantic) =
            checked_modules::frontend(&inputs, None, u16::from(target.bits()));
        let main = resolved.module("pkg:r03", "main").unwrap();
        let library = resolved.module("pkg:r03", "shared").unwrap();
        let quote = semantic
            .subject(library.symbol("quote_json_bytes").unwrap().id())
            .unwrap();
        let result_type = semantic
            .subject(library.symbol("QuotedJson").unwrap().id())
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
        assert!(graph.nodes().iter().any(|node| matches!(
            node.operation(), SemanticOp::Call { definition, .. }
                if graph.definitions()[definition.get() as usize].subject() == quote
        )));
        let program = checked_modules::lower(&graph, &mut budget());
        let (pointer, maximum) = match target {
            TargetPointerWidth::W32 => (IntegerWidth::Pointer32, u128::from(u32::MAX)),
            TargetPointerWidth::W64 => (IntegerWidth::Pointer64, u128::from(u64::MAX)),
        };
        let check = |case: &str, name: &[u8], length: u128, expected: Option<&[u8]>| {
            // An invalid UTF-8 suffix catches reads beyond the validated prefix.
            let mut input = [0xff; INPUT_BYTES];
            input[..name.len()].copy_from_slice(name);
            let actual = checked_modules::observe(
                &graph,
                &program,
                [
                    (
                        RuntimeValue::Array(Box::new(
                            input.map(|byte| unsigned(IntegerWidth::W8, byte.into())),
                        )),
                        array.clone(),
                    ),
                    (unsigned(pointer, length), index.clone()),
                ],
                &mut budget(),
                format_args!("{target:?} {case}"),
            );
            let used = expected.unwrap_or_default();
            let mut output = [0; OUTPUT_BYTES];
            output[..used.len()].copy_from_slice(used);
            let expected = RuntimeValue::Record {
                definition: result_type.clone(),
                fields: Box::new([
                    RuntimeValue::Bool(expected.is_some()),
                    unsigned(pointer, used.len() as u128),
                    RuntimeValue::Array(Box::new(
                        output.map(|byte| unsigned(IntegerWidth::W8, byte.into())),
                    )),
                ]),
            };
            assert_eq!(
                actual.outcome(),
                Some(&Outcome::Return(expected)),
                "{target:?} {case}"
            );
        };
        for &(case, name, expected) in cases {
            check(case, name, name.len() as u128, Some(expected));
        }
        check("one over bound", b"", 257, None);
        check("maximum usize", b"", maximum, None);
    }
}
