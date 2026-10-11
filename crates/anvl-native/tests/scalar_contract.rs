use anvl_elaborate::compile_source_with_admission;
use anvl_native::{
    NativeInput, admit,
    scalar::{ScalarContract, ScalarError, ScalarObservation},
};
use anvl_runtime::{IntegerWidth, RuntimeValue, TargetPointerWidth};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};

fn budget() -> AdmissionBudget {
    AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap())
}

fn source(text: &str) -> NativeInput {
    let program =
        compile_source_with_admission(text.as_bytes(), TargetPointerWidth::W64, &mut budget())
            .unwrap_or_else(|error| panic!("source fixture {text}: {error:?}"))
            .program;
    admit(program, &mut budget()).unwrap()
}

fn uint(width: IntegerWidth, value: u128) -> RuntimeValue {
    RuntimeValue::Unsigned { width, value }
}

#[test]
fn full_width_result_and_three_typed_arguments_have_literal_transport() {
    let input = source(
        "module main; fn main(a: u8, b: bool, c: usize) -> u64 { 18446744073709551615_u64 }",
    );
    let contract = ScalarContract::admit(&input).unwrap();
    assert!(std::ptr::eq(contract.input(), &input));
    assert_eq!(
        contract.encode_arguments(&[
            uint(IntegerWidth::W8, 255),
            RuntimeValue::Bool(true),
            uint(IntegerWidth::Pointer64, u64::MAX.into())
        ]),
        Ok([255, 1, u64::MAX])
    );
    assert_eq!(
        contract.decode_arguments([255, 1, u64::MAX]),
        Ok(vec![
            uint(IntegerWidth::W8, 255),
            RuntimeValue::Bool(true),
            uint(IntegerWidth::Pointer64, u64::MAX.into())
        ])
    );
    // This literal is not inferred from encoding: every bit is a normal value.
    assert_eq!(
        contract.decode_output([0, u64::MAX, 0], 0),
        Ok(ScalarObservation::Return(uint(
            IntegerWidth::W64,
            18446744073709551615
        )))
    );
}

#[test]
fn each_unsigned_width_checks_one_past_max_without_truncation() {
    for (name, width, maximum) in [
        ("u8", IntegerWidth::W8, 255_u64),
        ("u32", IntegerWidth::W32, 4294967295),
        ("u64", IntegerWidth::W64, u64::MAX),
        ("usize", IntegerWidth::Pointer64, u64::MAX),
    ] {
        let input = source(&format!(
            "module main; fn main(a: {name}) -> {name} {{ a }}"
        ));
        let contract = ScalarContract::admit(&input).unwrap();
        assert_eq!(
            contract.encode_arguments(&[uint(width, maximum.into())]),
            Ok([maximum, 0, 0]),
            "{name}"
        );
        assert_eq!(
            contract.decode_arguments([maximum, 0, 0]),
            Ok(vec![uint(width, maximum.into())]),
            "{name}"
        );
        assert_eq!(
            contract.decode_output([0, maximum, 0], 0),
            Ok(ScalarObservation::Return(uint(width, maximum.into()))),
            "{name}"
        );
        assert_eq!(
            contract.encode_arguments(&[uint(width, u128::from(maximum) + 1)]),
            Err(ScalarError::NoncanonicalWord),
            "{name}"
        );
        if let Some(bad) = maximum.checked_add(1) {
            assert_eq!(
                contract.decode_arguments([bad, 0, 0]),
                Err(ScalarError::NoncanonicalWord),
                "{name}"
            );
            assert_eq!(
                contract.decode_output([0, bad, 0], 0),
                Err(ScalarError::NoncanonicalWord),
                "{name}"
            );
        }
    }
}

#[test]
fn wrong_argument_count_type_width_and_unused_words_fail_closed() {
    let input = source("module main; fn main(a: u8) -> u8 { a }");
    let contract = ScalarContract::admit(&input).unwrap();
    assert_eq!(
        contract.encode_arguments(&[]),
        Err(ScalarError::ArgumentCount)
    );
    assert_eq!(
        contract.encode_arguments(&[uint(IntegerWidth::W8, 1), uint(IntegerWidth::W8, 2)]),
        Err(ScalarError::ArgumentCount)
    );
    for wrong in [
        RuntimeValue::Bool(true),
        uint(IntegerWidth::W64, 1),
        RuntimeValue::Signed {
            width: IntegerWidth::W8,
            value: 1,
        },
    ] {
        assert_eq!(
            contract.encode_arguments(&[wrong]),
            Err(ScalarError::TypeMismatch)
        );
    }
    assert_eq!(
        contract.decode_arguments([7, 1, 0]),
        Err(ScalarError::NoncanonicalWord)
    );
    assert_eq!(
        contract.decode_arguments([7, 0, 1]),
        Err(ScalarError::NoncanonicalWord)
    );
}

#[test]
fn boolean_and_unit_words_must_be_canonical() {
    let boolean = source("module main; fn main(a: bool) -> bool { a }");
    let contract = ScalarContract::admit(&boolean).unwrap();
    assert_eq!(
        contract.decode_arguments([0, 0, 0]),
        Ok(vec![RuntimeValue::Bool(false)])
    );
    assert_eq!(
        contract.decode_output([0, 1, 0], 0),
        Ok(ScalarObservation::Return(RuntimeValue::Bool(true)))
    );
    for bad in [2, 255, u64::MAX] {
        assert_eq!(
            contract.decode_arguments([bad, 0, 0]),
            Err(ScalarError::NoncanonicalWord)
        );
        assert_eq!(
            contract.decode_output([0, bad, 0], 0),
            Err(ScalarError::NoncanonicalWord)
        );
    }
    let unit = source("module main; fn main(a: unit) -> unit { a }");
    let contract = ScalarContract::admit(&unit).unwrap();
    assert_eq!(
        contract.encode_arguments(&[RuntimeValue::Unit]),
        Ok([0, 0, 0])
    );
    assert_eq!(
        contract.decode_arguments([0, 0, 0]),
        Ok(vec![RuntimeValue::Unit])
    );
    assert_eq!(
        contract.decode_output([0, 0, 0], 0),
        Ok(ScalarObservation::Return(RuntimeValue::Unit))
    );
    assert_eq!(
        contract.decode_arguments([1, 0, 0]),
        Err(ScalarError::NoncanonicalWord)
    );
    assert_eq!(
        contract.decode_output([0, 1, 0], 0),
        Err(ScalarError::NoncanonicalWord)
    );
}

#[test]
fn status_reserved_word_and_panic_indices_are_not_result_values() {
    let input = source("module main; fn main() -> u64 { 7_u64 }");
    let contract = ScalarContract::admit(&input).unwrap();
    assert_eq!(contract.encode_arguments(&[]), Ok([0, 0, 0]));
    assert_eq!(contract.decode_arguments([0, 0, 0]), Ok(vec![]));
    assert_eq!(
        contract.decode_arguments([1, 0, 0]),
        Err(ScalarError::NoncanonicalWord)
    );
    assert_eq!(
        contract.decode_output([1, 1, 0], 2),
        Ok(ScalarObservation::PanicIndex(1))
    );
    assert_eq!(
        contract.decode_output([2, 0, 0], 2),
        Ok(ScalarObservation::InvalidInvocation)
    );
    for (words, pool) in [
        ([1, 0, 0], 0),
        ([1, 2, 0], 2),
        ([1, u64::MAX, 0], 2),
        ([2, 1, 0], 2),
        ([3, 0, 0], 2),
        ([0, 7, 1], 2),
        ([1, 0, 1], 2),
        ([2, 0, 1], 2),
    ] {
        assert_eq!(
            contract.decode_output(words, pool),
            Err(ScalarError::InvalidResult)
        );
    }
}

#[test]
fn unsupported_entry_types_modes_and_arity_are_not_silently_widened() {
    for text in [
        "module main; fn main() -> text { \"word\" }",
        "module main; fn main(a: [u8; 2]) -> [u8; 2] { a }",
        "module main; fn main(inout a: u8) -> u8 { a }",
        "module main; fn main(a: u8, b: u8, c: u8, d: u8) -> u8 { a }",
    ] {
        let input = source(text);
        assert!(
            matches!(
                ScalarContract::admit(&input),
                Err(ScalarError::UnsupportedSignature)
            ),
            "{text}"
        );
    }
}
