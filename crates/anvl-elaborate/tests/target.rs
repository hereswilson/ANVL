use anvl_elaborate::compile_source;
use anvl_runtime::{Interpreter, MachineInput, MachineLimits, TargetPointerWidth};
use anvl_ssa::SsaInterpreter;

#[test]
fn target_width_flows_through_the_checked_source_pipeline() {
    let source = b"module main; fn main() -> u8 !{panic} { 40_u8 + 2_u8 }";
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        let compiled = compile_source(source, target).unwrap();
        assert_eq!(compiled.graph.target_pointer_width(), target);
        assert_eq!(compiled.program.target_pointer_width(), target);
        assert!(compiled.semantic.is_elaborated());
        let input = MachineInput::new([], [], [], MachineLimits::generous()).unwrap();
        assert_eq!(
            Interpreter::new(&compiled.graph, input.clone())
                .run()
                .semantic_observation(),
            SsaInterpreter::new(&compiled.program, input).run()
        );
    }
}

#[test]
fn source_input_is_bounded_before_parsing() {
    assert!(compile_source(&vec![b' '; 65_537], TargetPointerWidth::W32).is_err());
}
