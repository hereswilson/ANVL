//! Diagnostic probe, not a passing conformance test or approval of these inputs.
use anvl_runtime::{MachineInput, MachineLimits, RuntimeValue, TargetPointerWidth};
use anvl_semantic::DigestDescriptor;
use anvl_ssa::{
    Block, BlockId, Function, FunctionSignature, Ownership, ResultDef, SsaInterpreter, SsaLimits,
    SsaType, Terminator, ValueId, link_program, verify,
};
use anvl_type::CanonicalType;

fn subject(byte: char) -> DigestDescriptor {
    DigestDescriptor::parse(
        "anvl-digest/1",
        "definition-v1",
        "sha256",
        &byte.to_string().repeat(64),
    )
    .unwrap()
}

fn main() {
    let owner = subject('a');
    let nominal = SsaType::Language(CanonicalType::Nominal {
        symbol: "unregistered-record".into(),
        arguments: Box::new([]),
    });
    let function = Function::new(
        owner.clone(),
        FunctionSignature::new([nominal.clone()], nominal.clone()),
        [],
    )
    .blocks([Block::new(
        BlockId::new(0),
        [ResultDef::new(ValueId::new(0), nominal, Ownership::Copy)],
        [],
        Terminator::Return(ValueId::new(0)),
    )]);
    let verified = verify(
        function,
        SsaLimits::new(256, 256, 512, 1024, 512, 1024, 1024, 65_536, 1024, 32).unwrap(),
    )
    .unwrap();
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let program = link_program(owner.clone(), target, None, [verified.clone()]).unwrap();
        for (label, value) in [
            (
                "unregistered-empty-record",
                RuntimeValue::Record {
                    definition: subject('b'),
                    fields: Box::new([]),
                },
            ),
            (
                "different-definition-and-field",
                RuntimeValue::Record {
                    definition: subject('c'),
                    fields: Box::new([RuntimeValue::Bool(true)]),
                },
            ),
            (
                "variant-for-record",
                RuntimeValue::Variant {
                    definition: subject('d'),
                    variant_ordinal: 999,
                    payload: None,
                },
            ),
            (
                "box-for-record",
                RuntimeValue::LogicalBox {
                    allocation_ordinal: 0,
                    value: anvl_runtime::Boxed::new(RuntimeValue::Bool(true)),
                },
            ),
        ] {
            let input = MachineInput::new([value], [], [], MachineLimits::generous()).unwrap();
            let observation = SsaInterpreter::new(&program, input).run();
            println!(
                "{target:?} {label}: complete={} invalid={:?}",
                observation.complete(),
                observation.invalid()
            );
        }
    }
}
