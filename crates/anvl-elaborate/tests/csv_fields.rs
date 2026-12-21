#[path = "support/checked_modules.rs"]
mod checked_modules;

use anvl_elaborate::{CompilationLimits, elaborate_checked_modules};
use anvl_resolve::ModuleInput;
use anvl_runtime::{IntegerWidth, Outcome, RuntimeValue, SemanticOp, TargetPointerWidth};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_type::{CanonicalType, PrimitiveType};

const BLOCK_BYTES: usize = 64;
const BLOCK_COUNT: usize = 16;
const NAME_BYTES: usize = 256;
const STRUCTURE: u128 = 1;
const EMPTY_NAME: u128 = 2;
const NAME_LIMIT: u128 = 3;

// Append only the test entry to the field parser. Resolve the decimal module separately.
const SHARED: &[u8] = include_bytes!("../../../examples/log-analysis/shared/shared.anvl");
const SOURCE: &[u8] = include_bytes!("../../../examples/csv-to-jsonl/fields.anvl");
const ENTRY: &[u8] = br#"
fn main(blocks: [[u8; 64]; 16], ends: [usize; 16], count: usize) -> (CsvSummary, [u8; 256]) !{panic} {
    var state = csv_fields_begin(1_usize);
    var name = [0_u8; 256];
    var i = 0_usize;
    var start = 1_usize;
    while i < count {
        state = csv_fields_push(state, inout name, blocks[i], start, ends[i]);
        start = 0_usize;
        i = i + 1_usize;
    };
    (csv_fields_finish(state), name)
}
"#;

fn budget() -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(2_000_000, 10_000, 128).unwrap())
}

fn unsigned(width: IntegerWidth, value: impl Into<u128>) -> RuntimeValue {
    RuntimeValue::Unsigned {
        width,
        value: value.into(),
    }
}

#[test]
fn csv_fields_decode_name_and_validate_structure_before_size() {
    let mut source = SOURCE.to_vec();
    source.extend_from_slice(ENTRY);
    let shared = checked_modules::parsed(SHARED);
    let app = checked_modules::parsed(&source);
    let inputs = [
        ModuleInput::new("pkg:r03", "shared", &shared),
        ModuleInput::new("pkg:r03", "main", &app),
    ];

    let mut exact_quotes = vec![b'"'; 514];
    exact_quotes.extend(b",0");
    let expected_quotes = [b'"'; NAME_BYTES];
    let mut oversized_quotes = vec![b'"'; 516];
    oversized_quotes.extend(b",0");
    let mut oversized = vec![b'a'; 257];
    oversized.extend(b",0");
    let mut crossed = oversized.clone();
    crossed.extend(b",1");

    let scalar = b"\xc3\xa9";
    let mut prefix = vec![b'"'];
    prefix.extend(scalar.repeat(127));
    prefix.extend_from_slice(b"\"\"");
    let valid_utf8_name = [prefix.as_slice(), b"x\",\"4294967295\""].concat();
    let expected_utf8_name = [scalar.repeat(127).as_slice(), b"\"x"].concat();
    let oversized_utf8_name = [prefix.as_slice(), scalar, b"\",-1"].concat();
    let malformed_utf8_row = [prefix.as_slice(), scalar, b"\",\"0"].concat();

    // A well-formed CSV row can still contain an invalid decimal. Cuts and
    // ranges are absolute offsets including the left sentinel at offset 0.
    // The raw numeric span excludes surrounding quotes.
    type ValidRow<'a> = (&'a [u8], &'a [u8], usize, usize, Option<u32>, &'a [usize]);
    let valid: &[ValidRow<'_>] = &[
        (b"a,0", b"a", 3, 4, Some(0), &[]),
        (
            b"a,\"4294967295\"",
            b"a",
            4,
            14,
            Some(u32::MAX),
            &[4, 13, 14],
        ),
        (b"a,4294967296", b"a", 3, 13, None, &[12]),
        (b"a,\"4294967296\"", b"a", 4, 14, None, &[13]),
        (b"api,2", b"api", 5, 6, Some(2), &[]),
        (b"\"a,b\"\"c\",\"7\"", b"a,b\"c", 11, 12, Some(7), &[]),
        (b"a,\"1\"\"2\"", b"a", 4, 8, None, &[]),
        (b"a,", b"a", 3, 3, None, &[]),
        (b"a,\"\"", b"a", 4, 4, None, &[4]),
        (b"a,01", b"a", 3, 5, None, &[4]),
        (b"a,\"01\"", b"a", 4, 6, None, &[5]),
        (b"a,-1", b"a", 3, 5, None, &[]),
        (b"a,+1", b"a", 3, 5, None, &[]),
        (b"a, 1", b"a", 3, 5, None, &[]),
        (b"a,1 ", b"a", 3, 5, None, &[]),
        (b"a,1.0", b"a", 3, 6, None, &[]),
        (b"a,1e0", b"a", 3, 6, None, &[]),
        (b"a,\xd9\xa1", b"a", 3, 5, None, &[4]),
        (b"a,1\x002", b"a", 3, 6, None, &[5]),
        (&exact_quotes, &expected_quotes, 516, 517, Some(0), &[]),
    ];
    let invalid: &[(&[u8], u128)] = &[
        (b"", STRUCTURE),
        (b"a", STRUCTURE),
        (b"a,0,1", STRUCTURE),
        (b"a\"b,0", STRUCTURE),
        (b"\"a\" ,0", STRUCTURE),
        (b"a,\"0\" ", STRUCTURE),
        (b"\"a,0", STRUCTURE),
        (b",0", EMPTY_NAME),
        (b",01", EMPTY_NAME),
        (b"a,01,3", STRUCTURE),
        (b"\"\",0", EMPTY_NAME),
        (&oversized, NAME_LIMIT),
        (&oversized_quotes, NAME_LIMIT),
        (&crossed, STRUCTURE),
    ];

    let byte = CanonicalType::Primitive(PrimitiveType::U8);
    let index = CanonicalType::Primitive(PrimitiveType::Usize);
    let block = CanonicalType::Array {
        element: Box::new(byte),
        length: BLOCK_BYTES as u64,
    };
    let blocks_type = CanonicalType::Array {
        element: Box::new(block),
        length: BLOCK_COUNT as u64,
    };
    let ends_type = CanonicalType::Array {
        element: Box::new(index.clone()),
        length: BLOCK_COUNT as u64,
    };
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let (resolved, checked, semantic) =
            checked_modules::frontend(&inputs, None, u16::from(target.bits()));
        assert!(resolved.trusted_log_stream().is_none());
        assert!(checked.trusted_log_stream().is_none());
        let main = resolved.module("pkg:r03", "main").unwrap();
        let fields_id = semantic
            .subject(main.symbol("CsvSummary").unwrap().id())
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
        .expect("CSV kernel and test entry must compile before behavioral comparison");
        let program = checked_modules::lower(&graph, &mut budget());
        let pointer = match target {
            TargetPointerWidth::W32 => IntegerWidth::Pointer32,
            TargetPointerWidth::W64 => IntegerWidth::Pointer64,
        };
        let run = |line: &[u8], cuts: &[usize], number: Option<u32>| {
            let (blocks, ends, count) = pack_blocks(line, cuts, pointer);
            let reference = checked_modules::observe(
                &graph,
                &program,
                [
                    (blocks, blocks_type.clone()),
                    (ends, ends_type.clone()),
                    (count, index.clone()),
                ],
                &mut budget(),
                format_args!("{target:?}, line length {}", line.len()),
            );
            let Some(Outcome::Return(RuntimeValue::Tuple(pair))) = reference.outcome() else {
                panic!("expected summary and name, got {reference:?}");
            };
            let [RuntimeValue::Record { definition, fields }, name] = pair.as_ref() else {
                panic!("unexpected summary and name shape");
            };
            assert_eq!(definition, fields_id);
            assert_eq!(fields.len(), 6);
            let mut fields = fields.to_vec();
            fields.insert(1, name.clone());
            assert_eq!(fields.len(), 7);
            assert_eq!(
                fields[5],
                RuntimeValue::Bool(number.is_some()),
                "{target:?}, number_valid for {line:?}, cuts {cuts:?}"
            );
            assert_eq!(
                fields[6],
                unsigned(IntegerWidth::W32, number.unwrap_or(0)),
                "{target:?}, value for {line:?}, cuts {cuts:?}"
            );
            fields.into_boxed_slice()
        };
        let check_valid = |line: &[u8], decoded: &[u8], start, end, number, cuts: &[usize]| {
            let fields = run(line, cuts, number);
            assert_eq!(
                fields[0],
                unsigned(IntegerWidth::W8, 0_u128),
                "{target:?}, valid CSV line length {}",
                line.len()
            );
            let [
                _,
                RuntimeValue::Array(name),
                len,
                number_start,
                number_end,
                _,
                _,
            ] = fields.as_ref()
            else {
                panic!("unexpected successful CsvFields shape");
            };
            let expected: Vec<_> = decoded
                .iter()
                .map(|&byte| unsigned(IntegerWidth::W8, byte))
                .collect();
            assert_eq!(name.len(), NAME_BYTES);
            assert_eq!(len, &unsigned(pointer, decoded.len() as u128));
            assert_eq!(&name[..decoded.len()], expected.as_slice());
            assert_eq!(number_start, &unsigned(pointer, start as u128));
            assert_eq!(number_end, &unsigned(pointer, end as u128));
        };
        for &(line, decoded, start, end, number, cuts) in valid {
            check_valid(line, decoded, start, end, number, cuts);
        }
        // Cuts are absolute offsets including the left sentinel. Split a
        // quoted comma, a doubled quote and the numeric field opener.
        check_valid(
            b"\"a,b\"\"c\",\"7\"",
            b"a,b\"c",
            11,
            12,
            Some(7),
            &[4, 6, 10],
        );
        check_valid(b"a,\"1\"\"2\"", b"a", 4, 8, None, &[3, 6, 8]);
        check_valid(
            &exact_quotes,
            &expected_quotes,
            516,
            517,
            Some(0),
            &[3, 515, 516],
        );
        assert_eq!(
            run(&crossed, &[258, 260, 261], None)[0],
            unsigned(IntegerWidth::W8, STRUCTURE)
        );
        // The first cut splits é. A later cut splits the doubled quote.
        check_valid(
            &valid_utf8_name,
            &expected_utf8_name,
            262,
            272,
            Some(u32::MAX),
            &[3, 257, 260, 262, 272],
        );
        let utf8_error_cuts = &[3, 257, 259, 261, 263];
        assert_eq!(
            run(&oversized_utf8_name, utf8_error_cuts, None)[0],
            unsigned(IntegerWidth::W8, NAME_LIMIT),
            "decoded name limit precedes invalid number on {target:?}"
        );
        assert_eq!(
            run(&malformed_utf8_row, utf8_error_cuts, None)[0],
            unsigned(IntegerWidth::W8, STRUCTURE),
            "unterminated numeric field precedes decoded name limit on {target:?}"
        );
        for &(line, status) in invalid {
            let fields = run(line, &[], None);
            assert_eq!(
                fields[0],
                unsigned(IntegerWidth::W8, status),
                "{target:?}, invalid CSV line length {}",
                line.len()
            );
        }
        let library = resolved.module("pkg:r03", "shared").unwrap();
        let push = semantic
            .subject(library.symbol("decimal_push").unwrap().id())
            .unwrap();
        assert!(
            graph.nodes().iter().any(|node| matches!(
                node.operation(),
                SemanticOp::Call { definition, .. }
                    if graph.definitions()[definition.get() as usize].subject() == push
            )),
            "CSV must call the shared decimal_push"
        );
    }
}

fn pack_blocks(
    line: &[u8],
    cuts: &[usize],
    pointer: IntegerWidth,
) -> (RuntimeValue, RuntimeValue, RuntimeValue) {
    // Padding is a quote so an out-of-span read changes the grammar witness.
    let poison = unsigned(IntegerWidth::W8, b'"');
    let mut bytes = vec![b'"'];
    bytes.extend_from_slice(line);
    let mut blocks = Vec::new();
    let mut ends = Vec::new();
    let mut start = 0;
    for end in cuts.iter().copied().chain([bytes.len()]) {
        assert!(start < end && end <= bytes.len());
        for block in bytes[start..end].chunks(BLOCK_BYTES) {
            let mut padded = vec![poison.clone(); BLOCK_BYTES];
            for (at, &byte) in block.iter().enumerate() {
                padded[at] = unsigned(IntegerWidth::W8, byte);
            }
            blocks.push(RuntimeValue::Array(padded.into()));
            ends.push(unsigned(pointer, block.len() as u128));
        }
        start = end;
    }
    let count = blocks.len();
    assert!(count <= BLOCK_COUNT);
    blocks.resize_with(BLOCK_COUNT, || {
        RuntimeValue::Array(vec![poison.clone(); BLOCK_BYTES].into())
    });
    ends.resize(BLOCK_COUNT, unsigned(pointer, 0_u128));
    (
        RuntimeValue::Array(blocks.into()),
        RuntimeValue::Array(ends.into()),
        unsigned(pointer, count as u128),
    )
}
