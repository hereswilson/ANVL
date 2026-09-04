//! Real semantic-graph -> verified SSA fixtures. Source host syntax is not implemented.
mod common;
#[path = "support/component_mutants.rs"]
#[allow(dead_code)]
mod component_mutants;

use anvl_runtime::{
    BinaryOperator, BinderId, CallArgument, EXECUTABLE_GRAPH_SCHEMA, ExecutableDefinition,
    ExecutableGraph, ExecutableGraphBuilder, ExecutableNodeFacts, HostResponse,
    HostTranscriptEntry, IntegerWidth, Interpreter, MachineInput, MachineLimits, NodeIndex,
    Parameter, ParameterMode, RuntimeValue, SemanticOp, TargetPointerWidth,
};
use anvl_semantic::{AccessTransition, DigestDescriptor, ValueCategory};
use anvl_ssa::{
    LoweringParameter, LoweringSignature, Ownership, SsaInterpreter, SsaLimits, SsaType,
    VerifiedProgram, lower_program,
};
use anvl_type::{CanonicalType, Effect, PrimitiveType};
use serde_json::{Value, json};

const CAPABILITY: &str = "anvl:test/trace@0.1.0";

fn byte(value: u8) -> RuntimeValue {
    RuntimeValue::Unsigned {
        width: IntegerWidth::W8,
        value: value.into(),
    }
}

fn owner(byte: char) -> DigestDescriptor {
    DigestDescriptor::parse(
        "anvl-digest/1",
        "definition-v1",
        "sha256",
        &byte.to_string().repeat(64),
    )
    .unwrap()
}

fn ty(primitive: PrimitiveType) -> SsaType {
    SsaType::Language(CanonicalType::Primitive(primitive))
}

fn node(
    builder: &mut ExecutableGraphBuilder,
    owner: &DigestDescriptor,
    ordinal: &mut u32,
    primitive: PrimitiveType,
    effects: &[Effect],
    operation: SemanticOp,
) -> NodeIndex {
    let index = builder
        .add_typed_node(
            owner.clone(),
            ExecutableNodeFacts::new(
                CanonicalType::Primitive(primitive),
                effects.iter().copied(),
                ValueCategory::Value,
                if matches!(operation, SemanticOp::LocalWrite { .. }) {
                    AccessTransition::Assign
                } else {
                    AccessTransition::None
                },
                *ordinal,
            ),
            operation,
        )
        .unwrap();
    *ordinal += 1;
    index
}

fn fixture(
    target: TargetPointerWidth,
    panic: bool,
    nested: bool,
    requests: usize,
    capability: &str,
    operation: &str,
    argument_type: PrimitiveType,
) -> (ExecutableGraph, VerifiedProgram) {
    let mut builder =
        ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA).target_pointer_width(target);
    let subject = owner('a');
    let binder = BinderId::new(subject.clone(), 0, 0);
    let mut ordinal = 0;
    let mut statements = Vec::new();
    for request in 0..requests {
        let argument = if request == 0 {
            SemanticOp::LocalRead {
                binder: binder.clone(),
            }
        } else {
            SemanticOp::Literal(if argument_type == PrimitiveType::Bool {
                RuntimeValue::Bool(true)
            } else {
                byte(request as u8)
            })
        };
        let argument = node(
            &mut builder,
            &subject,
            &mut ordinal,
            argument_type,
            &[],
            argument,
        );
        let call = node(
            &mut builder,
            &subject,
            &mut ordinal,
            PrimitiveType::U8,
            &[Effect::Io],
            SemanticOp::HostCall {
                capability: capability.into(),
                operation: operation.into(),
                arguments: Box::new([argument]),
            },
        );
        // For supported fixtures, every completed host response is copied back.
        if argument_type == PrimitiveType::U8 {
            statements.push(node(
                &mut builder,
                &subject,
                &mut ordinal,
                PrimitiveType::Unit,
                &[Effect::Io],
                SemanticOp::LocalWrite {
                    binder: binder.clone(),
                    value: call,
                },
            ));
        } else {
            statements.push(call);
        }
    }
    // A real, untaken effectful branch. The oracles and native host must observe
    // only the preceding request prefix, not this fourth (or boundary + 1) call.
    let condition = node(
        &mut builder,
        &subject,
        &mut ordinal,
        PrimitiveType::Bool,
        &[],
        SemanticOp::Literal(RuntimeValue::Bool(false)),
    );
    let skipped_argument = node(
        &mut builder,
        &subject,
        &mut ordinal,
        PrimitiveType::U8,
        &[],
        SemanticOp::Literal(byte(200)),
    );
    let skipped_call = node(
        &mut builder,
        &subject,
        &mut ordinal,
        PrimitiveType::U8,
        &[Effect::Io],
        SemanticOp::HostCall {
            capability: capability.into(),
            operation: operation.into(),
            arguments: Box::new([skipped_argument]),
        },
    );
    let otherwise = node(
        &mut builder,
        &subject,
        &mut ordinal,
        PrimitiveType::U8,
        &[],
        SemanticOp::Literal(byte(0)),
    );
    statements.push(node(
        &mut builder,
        &subject,
        &mut ordinal,
        PrimitiveType::U8,
        &[Effect::Io],
        SemanticOp::If {
            condition,
            then_node: skipped_call,
            else_node: otherwise,
        },
    ));
    let tail = if panic {
        let left = node(
            &mut builder,
            &subject,
            &mut ordinal,
            PrimitiveType::U8,
            &[],
            SemanticOp::Literal(byte(1)),
        );
        let right = node(
            &mut builder,
            &subject,
            &mut ordinal,
            PrimitiveType::U8,
            &[],
            SemanticOp::Literal(byte(0)),
        );
        let division = node(
            &mut builder,
            &subject,
            &mut ordinal,
            PrimitiveType::U8,
            &[Effect::Panic],
            SemanticOp::Binary {
                operator: BinaryOperator::Divide,
                left,
                right,
            },
        );
        // Evaluating the argument panics; this host request must not occur.
        node(
            &mut builder,
            &subject,
            &mut ordinal,
            PrimitiveType::U8,
            &[Effect::Io, Effect::Panic],
            SemanticOp::HostCall {
                capability: capability.into(),
                operation: operation.into(),
                arguments: Box::new([division]),
            },
        )
    } else {
        node(
            &mut builder,
            &subject,
            &mut ordinal,
            PrimitiveType::U8,
            &[],
            SemanticOp::Literal(byte(99)),
        )
    };
    let effects = if panic {
        vec![Effect::Io, Effect::Panic]
    } else {
        vec![Effect::Io]
    };
    let body = node(
        &mut builder,
        &subject,
        &mut ordinal,
        PrimitiveType::U8,
        &effects,
        SemanticOp::Block {
            statements: statements.into_boxed_slice(),
            tail: Some(tail),
        },
    );
    let definition = builder
        .add_definition(ExecutableDefinition::new(
            subject,
            [Parameter::new(binder.clone(), ParameterMode::Inout)],
            body,
        ))
        .unwrap();
    let signature = |binder| {
        LoweringSignature::new(
            [
                LoweringParameter::new(binder, ty(argument_type), Ownership::Copy)
                    .with_mode(ParameterMode::Inout),
            ],
            ty(PrimitiveType::U8),
            effects.iter().copied(),
        )
    };
    let mut signatures = vec![(definition, signature(binder))];
    let entry = if nested {
        let subject = owner('b');
        let binder = BinderId::new(subject.clone(), 0, 0);
        let mut ordinal = 0;
        let argument = node(
            &mut builder,
            &subject,
            &mut ordinal,
            argument_type,
            &[],
            SemanticOp::LocalRead {
                binder: binder.clone(),
            },
        );
        let call = node(
            &mut builder,
            &subject,
            &mut ordinal,
            PrimitiveType::U8,
            &effects,
            SemanticOp::Call {
                definition,
                arguments: Box::new([CallArgument::new(
                    argument,
                    ParameterMode::Inout,
                    Some(binder.clone()),
                )]),
            },
        );
        let entry = builder
            .add_definition(ExecutableDefinition::new(
                subject,
                [Parameter::new(binder.clone(), ParameterMode::Inout)],
                call,
            ))
            .unwrap();
        signatures.push((entry, signature(binder)));
        entry
    } else {
        definition
    };
    let graph = builder.finish(entry).unwrap();
    let program = lower_program(
        &graph,
        signatures,
        SsaLimits::new(256, 256, 4096, 8192, 4096, 8192, 4096, 1_000_000, 4096, 64).unwrap(),
    )
    .unwrap();
    (graph, program)
}

#[test]
fn actual_host_calls_preserve_complete_normal_and_panic_observations() {
    for panic in [false, true] {
        for nested in [false, true] {
            let (graph, program) = fixture(
                TargetPointerWidth::W32,
                panic,
                nested,
                3,
                CAPABILITY,
                "echo",
                PrimitiveType::U8,
            );
            let host = [42, 1, 2].into_iter().enumerate().map(|(ordinal, value)| {
                HostTranscriptEntry::new(
                    ordinal as u64,
                    CAPABILITY,
                    "echo",
                    [byte(value)],
                    HostResponse::Value(byte(value)),
                )
            });
            let input = MachineInput::new([byte(42)], [], host, MachineLimits::generous()).unwrap();
            let expected = Interpreter::new(&graph, input.clone())
                .run()
                .semantic_observation();
            assert_eq!(expected, SsaInterpreter::new(&program, input).run());
            assert_eq!(expected.host_events().len(), 3);
            assert_eq!(expected.inout_outputs(), [byte(2)]);
            let host_operations = program
                .functions()
                .iter()
                .flat_map(|function| function.function().blocks_ref())
                .flat_map(|block| block.instructions())
                .filter(|instruction| {
                    matches!(
                        instruction.operation(),
                        anvl_ssa::Operation::HostCall { .. }
                    )
                })
                .count();
            assert_eq!(
                host_operations,
                if panic { 5 } else { 4 },
                "prefix fixtures must contain actual skipped host operations"
            );
            let artifact = anvl_wasm::emit_component_core(&program)
                .expect("approved real HostCall must lower");
            artifact
                .encode_observation(&expected)
                .expect("must preserve full host observations");
            assert_eq!(
                artifact.bytes(),
                anvl_wasm::emit_component_core(&program).unwrap().bytes()
            );
            assert!(anvl_wasm::emit(&program).is_err());
            assert!(anvl_wasm::validate(artifact.bytes()).is_err());
        }
    }
}

#[test]
fn unapproved_host_interface_shapes_fail_closed() {
    for (capability, operation, argument) in [
        ("clock", "echo", PrimitiveType::U8),
        ("anvl:test/trace@0.2.0", "echo", PrimitiveType::U8),
        (CAPABILITY, "write", PrimitiveType::U8),
        (CAPABILITY, "echo", PrimitiveType::Bool),
    ] {
        let (_, program) = fixture(
            TargetPointerWidth::W32,
            false,
            false,
            1,
            capability,
            operation,
            argument,
        );
        assert!(anvl_wasm::emit_component_core(&program).is_err());
    }
}

fn case(
    id: &str,
    graph: &ExecutableGraph,
    program: &VerifiedProgram,
    argument: u8,
    requests: usize,
) -> Value {
    let host = (0..requests)
        .map(|ordinal| {
            let value = if ordinal == 0 {
                argument
            } else {
                ordinal as u8
            };
            HostTranscriptEntry::new(
                ordinal as u64,
                CAPABILITY,
                "echo",
                [byte(value)],
                HostResponse::Value(byte(value)),
            )
        })
        .collect::<Vec<_>>();
    let input = MachineInput::new(
        [byte(argument)],
        [],
        host.clone(),
        MachineLimits::generous(),
    )
    .unwrap();
    let expected = Interpreter::new(graph, input.clone())
        .run()
        .semantic_observation();
    assert_eq!(expected, SsaInterpreter::new(program, input).run());
    assert_eq!(expected.host_events().len(), requests);
    let mut ordinal_maps = serde_json::Map::new();
    let definitions = graph.definitions().iter().map(|definition| {
        let function = program.functions().iter().find(|function| function.function().subject() == definition.subject()).unwrap().function();
        let signature = function.signature();
        let mut ordinals = Vec::new();
        let body = common::node(graph, definition.body(), &mut ordinals);
        ordinal_maps.insert(definition.subject().digest().to_owned(), json!(ordinals));
        let parameters = definition.parameters().iter().zip(signature.parameters()).map(|(parameter, ty)| {
            let SsaType::Language(ty) = ty else { panic!("nonlanguage parameter") };
            json!({"binder":format!("{:?}",parameter.binder()),"mode":format!("{:?}",parameter.mode()).to_lowercase(),"ownership":"copy","type":common::type_name(ty)})
        }).collect::<Vec<_>>();
        json!({"id":definition.subject().digest(),"parameters":parameters,"result_type":"u8",
            "effects":function.declared_effects().iter().map(|effect| format!("{effect:?}").to_lowercase()).collect::<Vec<_>>(),
            "requires":[],"ensures":[],"body":body})
    }).collect::<Vec<_>>();
    let host_input = host.iter().map(|entry| {
        let request = entry.request();
        let HostResponse::Value(RuntimeValue::Unsigned { value, .. }) = entry.response() else { panic!("nonbyte response") };
        json!({"ordinal":request.ordinal(),"capability":request.capability(),"operation":request.operation(),
            "arguments":[{"type":"u8","value":value}],"response":{"type":"u8","value":value}})
    }).collect::<Vec<_>>();
    let mut row = json!({"id":id,"fixture_kind":"semantic-graph-SSA-not-source-host-syntax",
        "expected":common::observation(id,&expected),"ordinal_maps":ordinal_maps,
        "program":{"schema":"anvl-m1f-program/1","id":id,"target_width":program.target_pointer_width().bits(),
            "entry":program.entry().digest(),"definitions":definitions,"arguments":[{"type":"u8","value":argument}],
            "host":host_input,"allocator":[],"limits":{}}});
    if program.target_pointer_width() == TargetPointerWidth::W32 {
        let artifact = anvl_wasm::emit_component_core(program).unwrap();
        assert!(artifact.requires_trace());
        assert_eq!(
            artifact.bytes(),
            anvl_wasm::emit_component_core(program).unwrap().bytes()
        );
        // 129 events are an oracle-complete program but a host resource rejection,
        // not a completed admitted observation and not an ANVL panic.
        let encoded = if requests <= 128 {
            Some(artifact.encode_observation(&expected).unwrap().to_string())
        } else {
            assert!(artifact.encode_observation(&expected).is_err());
            None
        };
        row["core"] = json!({"wasm":artifact.bytes(),"encoded":encoded,"inout_offset":artifact.inout_offset(),
            "inout_count":artifact.inout_count(),"sites":artifact.panic_sites().iter().map(common::panic).collect::<Vec<_>>()});
        let component = anvl_wasm::emit_component(program).unwrap();
        assert_eq!(component.core().bytes(), artifact.bytes());
        row["component"] = json!({"wasm":component.bytes(),"adapter":component.adapter(),"wit":component.wit(),"export_name":component.export_name(),"resources":common::component_resources(component.resources())});
        if matches!(id, "host-normal-32-42" | "host-nested-panic-32-42") {
            let mut mutant = artifact.bytes().to_vec();
            let mut removed = 0;
            for payload in wasmparser::Parser::new(0).parse_all(artifact.bytes()) {
                if let wasmparser::Payload::CodeSectionEntry(body) = payload.unwrap() {
                    let mut operators = body.get_operators_reader().unwrap();
                    while !operators.eof() {
                        let (operator, start) = operators.read_with_offset().unwrap();
                        if matches!(operator, wasmparser::Operator::Call { function_index: 0 }) {
                            assert_eq!(operators.original_position() - start, 2);
                            // echo's input remains on the stack as its result. All
                            // values/inout/panics stay correct; only effects vanish.
                            let start = start as usize;
                            mutant[start..start + 2].copy_from_slice(&[0x01, 0x01]);
                            removed += 1;
                        }
                    }
                }
            }
            assert_eq!(removed, if id == "host-normal-32-42" { 4 } else { 5 });
            wasmparser::Validator::new_with_features(wasmparser::WasmFeatures::WASM1)
                .validate_all(&mutant)
                .unwrap();
            row["component"]["mutants"] = json!([{"name":"host-omission","failure":"mismatch",
                "wasm":component_mutants::replace_module(component.bytes(), artifact.bytes(), &mutant)}]);
            row["core"]["mutated_host"] = json!(mutant);
        }
    }
    row
}

#[test]
fn host_codec_rejects_missing_collection_and_malformed_events() {
    let (_, program) = fixture(
        TargetPointerWidth::W32,
        false,
        false,
        1,
        CAPABILITY,
        "echo",
        PrimitiveType::U8,
    );
    let artifact = anvl_wasm::emit_component_core(&program).unwrap();
    assert!(
        artifact.decode_with_inout(99, &[42]).is_err(),
        "old codec must not silently drop host effects"
    );
    for (ordinal, capability, argument, response) in [
        (1, CAPABILITY, byte(42), byte(42)),
        (0, "clock", byte(42), byte(42)),
        (0, CAPABILITY, byte(42), byte(43)),
        (
            0,
            CAPABILITY,
            RuntimeValue::Bool(true),
            RuntimeValue::Bool(true),
        ),
    ] {
        let entry = HostTranscriptEntry::new(
            ordinal,
            capability,
            "echo",
            [argument],
            HostResponse::Value(response.clone()),
        );
        let event = anvl_runtime::HostEvent::new(entry.request().clone(), response);
        assert!(artifact.decode_observation(99, &[42], &[event]).is_err());
    }
}

#[test]
fn host_corpus_covers_byte_domain_nested_panic_and_request_boundary() {
    let mut rows = Vec::new();
    for target in [TargetPointerWidth::W32, TargetPointerWidth::W64] {
        for (name, panic, nested) in [("normal", false, false), ("nested-panic", true, true)] {
            let (graph, program) = fixture(
                target,
                panic,
                nested,
                3,
                CAPABILITY,
                "echo",
                PrimitiveType::U8,
            );
            for argument in 0..=255 {
                rows.push(case(
                    &format!("host-{name}-{}-{argument}", target.bits()),
                    &graph,
                    &program,
                    argument,
                    3,
                ));
            }
        }
        for requests in [128, 129] {
            let (graph, program) = fixture(
                target,
                false,
                true,
                requests,
                CAPABILITY,
                "echo",
                PrimitiveType::U8,
            );
            rows.push(case(
                &format!("host-boundary-{}-{requests}", target.bits()),
                &graph,
                &program,
                255,
                requests,
            ));
        }
    }
    assert_eq!(rows.len(), 1028);
    if let Some(directory) = std::env::var_os("ANVL_COMPONENT_SOURCE_CORPUS") {
        std::fs::write(
            std::path::PathBuf::from(directory).join("host-ssa.json"),
            serde_json::to_vec(&rows).unwrap(),
        )
        .unwrap();
    }
    println!(
        "1028 actual semantic-graph/SSA host cases: primary = SSA; no source host syntax claim"
    );
}
