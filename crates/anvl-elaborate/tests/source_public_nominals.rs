use anvl_elaborate::{Compilation, compile_source, compile_source_with_admission};
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue,
    TargetPointerWidth,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;

fn check(source: &str, expected: u8) {
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let mut budget = AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
        let compiled = compile_source_with_admission(source.as_bytes(), target, &mut budget)
            .unwrap_or_else(|error| panic!("{source}: {error:?}"));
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
        .unwrap();
        let reference = Interpreter::new_with_admitted_input(&compiled.graph, input.clone())
            .unwrap()
            .run()
            .semantic_observation();
        let ssa = SsaInterpreter::new_with_admitted_input(&compiled.program, input)
            .unwrap()
            .run();
        assert_eq!(reference, ssa, "{source}");
        assert!(reference.complete(), "{source}: {reference:?}");
        assert_eq!(
            reference.outcome(),
            Some(&Outcome::Return(RuntimeValue::Unsigned {
                width: IntegerWidth::W8,
                value: u128::from(expected),
            })),
            "{source}"
        );
    }
}

fn interface(declarations: &str, body: &str) -> Compilation {
    compile_source(
        format!("module main; {declarations} fn main()->u8 !{{}} {{ {body} }}").as_bytes(),
        TargetPointerWidth::W64,
    )
    .unwrap_or_else(|error| panic!("{declarations}: {error}"))
}

#[test]
fn public_records_and_enums_execute_with_copy_and_affine_fields() {
    check(
        "module main; pub struct Pair { pub left:u8,pub right:u8, } fn main()->u8 !{panic} { let value=Pair { right:5_u8,left:7_u8, }; value.left+value.right }",
        12,
    );
    check(
        "module main; pub enum Shape { None,Square(u8),Sides(u8,u8), } fn main()->u8 !{panic} { let shape=Shape::Sides(3_u8,4_u8); match shape { Shape::None=>0_u8,Shape::Square(side)=>side,Shape::Sides(a,b)=>a*10_u8+b, } }",
        34,
    );
    check(
        "module main; pub struct Message { pub word:text,pub number:u8, } fn main()->u8 !{} { let value=Message { word:\"hello\",number:7_u8, }; if value.word==\"hello\" { value.number } else { 0_u8 } }",
        7,
    );
    check(
        "module main; pub enum Message { None,Data(text), } fn main()->u8 !{} { let value=Message::Data(\"hello\"); match take value { Message::Data(word)=>if word==\"hello\" { 7_u8 } else { 0_u8 },Message::None=>0_u8, } }",
        7,
    );
}

#[test]
fn public_record_interfaces_include_field_names_types_and_order() {
    let baseline = interface("pub struct Pair { pub left:u8,pub right:u16, }", "7_u8");
    for shape in [
        "pub struct Pair { pub other:u8,pub right:u16, }",
        "pub struct Pair { pub left:u16,pub right:u16, }",
        "pub struct Pair { pub right:u16,pub left:u8, }",
    ] {
        assert_ne!(
            baseline.interface.fingerprint(),
            interface(shape, "7_u8").interface.fingerprint(),
            "{shape}"
        );
    }
    let equivalent = interface(
        "type Byte=u8; pub struct Pair { /* trivia */ pub left:Byte,pub right:u16, }",
        "9_u8",
    );
    assert_eq!(
        baseline.interface.fingerprint(),
        equivalent.interface.fingerprint()
    );
    let private = interface(
        "struct Private { value:u8, } pub struct Pair { pub left:u8,pub right:u16, }",
        "7_u8",
    );
    assert_eq!(
        baseline.interface.fingerprint(),
        private.interface.fingerprint()
    );
}

#[test]
fn public_enum_interfaces_include_variant_names_ordinals_and_payloads() {
    let baseline = interface(
        "pub enum Shape { None,Square(u8),Named { side:u8, }, }",
        "7_u8",
    );
    for shape in [
        "pub enum Shape { Missing,Square(u8),Named { side:u8, }, }",
        "pub enum Shape { Square(u8),None,Named { side:u8, }, }",
        "pub enum Shape { None,Square(u16),Named { side:u8, }, }",
        "pub enum Shape { None,Square(u8),Named { edge:u8, }, }",
        "pub enum Shape { None,Square(u8),Named(u8), }",
    ] {
        assert_ne!(
            baseline.interface.fingerprint(),
            interface(shape, "7_u8").interface.fingerprint(),
            "{shape}"
        );
    }
    let equivalent = interface(
        "type Byte=u8; pub enum Shape { None, /* trivia */ Square(Byte),Named { side:Byte, }, }",
        "9_u8",
    );
    assert_eq!(
        baseline.interface.fingerprint(),
        equivalent.interface.fingerprint()
    );
}

#[test]
fn public_shapes_compose_with_constant_and_contract_interfaces() {
    let source = "module main; pub const LIMIT:u8=10_u8; pub struct Item { pub value:u8, } pub fn checked(item:Item)->u8 !{panic} requires item.value<=LIMIT; { item.value } fn main()->u8 !{panic} { checked(Item { value:7_u8, }) }";
    check(source, 7);
    let compiled = compile_source(source.as_bytes(), TargetPointerWidth::W64).unwrap();
    assert_eq!(compiled.interface.entries().len(), 3);
}

#[test]
fn checked_shape_transcripts_respect_the_existing_byte_budget() {
    let compiled = compile_source(
        b"module main; pub struct Item { pub value:u8, } fn main()->Item !{} { Item { value:7_u8, } }",
        TargetPointerWidth::W64,
    ).unwrap();
    let context = compiled.program.nominal_context().unwrap();
    let anvl_type::CanonicalType::Function { result, .. } =
        context.function_type(compiled.program.entry()).unwrap()
    else {
        panic!("entry is not a function");
    };
    let anvl_type::CanonicalType::Nominal { symbol, .. } = result.as_ref() else {
        panic!("result is not nominal");
    };
    let declaration = context.declaration(symbol).unwrap();
    // Eight bytes cannot hold the existing shape transcript's header alone.
    let limits = anvl_semantic::SemanticLimits::new(
        8, 64, 128, 1024, 64, 128, 8, 64, 8, 1024, 32, 32, 64, 1024,
    )
    .unwrap();
    assert_eq!(
        anvl_semantic::checked_nominal_shape_transcript(declaration, limits),
        Err(anvl_semantic::SemanticError::LimitExceeded(
            anvl_semantic::GraphLimit::TranscriptBytes
        ))
    );
}
