#[path = "support/checked_modules.rs"]
#[expect(
    dead_code,
    reason = "this pure row test only needs the dual-engine observer"
)]
mod checked_modules;

use anvl_elaborate::compile_source;
use anvl_runtime::{IntegerWidth, Outcome, RuntimeValue, TargetPointerWidth};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_type::{CanonicalType, PrimitiveType};

#[test]
fn escaped_row_exact_fit_or_untouched() {
    const ROW: &[u8; 45] = b"{\"name\":\"\xc3\xa9\\\"\\\\\\u000b\\t\",\"value\":4294967295}\n";
    let source = include_str!("../../../examples/csv-to-jsonl/application.anvl");
    let begin = source.find("fn csv_row_bytes(").unwrap();
    let end = source.find("fn csv_write_batch(").unwrap();
    let rows = &source[begin..end];
    let entry = r#"
fn main(start: usize) -> (usize, [u8; 4096]) !{panic} {
    var out = [165_u8; 4096];
    var name = [255_u8; 256];
    name[0_usize] = 195_u8;
    name[1_usize] = 169_u8;
    name[2_usize] = 34_u8;
    name[3_usize] = 92_u8;
    name[4_usize] = 11_u8;
    name[5_usize] = 9_u8;
    let end = csv_append_row(inout out, start, name, 6_usize, 4294967295_u32);
    (end, out)
}
"#;
    // Keep this a pure unit test: only the decimal helper is needed here.
    let shared = include_str!("../../../examples/log-analysis/shared/shared.anvl");
    let decimal = &shared[shared.find("pub fn put_decimal(").unwrap()..];
    let app = format!("module main;\n{decimal}\n{rows}\n{entry}");
    let budget = || AdmissionBudget::new(AdmissionLimits::new(2_000_000, 10_000, 128).unwrap());
    for (target, width) in [
        (TargetPointerWidth::W32, IntegerWidth::Pointer32),
        (TargetPointerWidth::W64, IntegerWidth::Pointer64),
    ] {
        let compiled = compile_source(app.as_bytes(), target).unwrap();
        let program = compiled.program.admit(&mut budget()).unwrap();
        let index = |n: usize| RuntimeValue::Unsigned {
            width,
            value: n as u128,
        };
        for (start, end) in [(3, 48), (4051, 4096), (4052, 0)] {
            let seen = checked_modules::observe(
                &compiled.graph,
                &program,
                [(index(start), CanonicalType::Primitive(PrimitiveType::Usize))],
                &mut budget(),
                format_args!("{target:?} start={start}"),
            );
            let Some(Outcome::Return(RuntimeValue::Tuple(pair))) = seen.outcome() else {
                panic!("row did not return at {start}")
            };
            let [offset, RuntimeValue::Array(bytes)] = pair.as_ref() else {
                panic!("wrong row result")
            };
            assert_eq!(offset, &index(end));
            let mut expected = [0xa5_u8; 4096];
            if end != 0 {
                expected[start..end].copy_from_slice(ROW);
            }
            assert_eq!(bytes.len(), expected.len());
            for (i, (actual, byte)) in bytes.iter().zip(expected).enumerate() {
                assert_eq!(
                    actual,
                    &RuntimeValue::Unsigned {
                        width: IntegerWidth::W8,
                        value: byte.into()
                    },
                    "{target:?} start={start} byte={i}"
                );
            }
        }
    }
}
