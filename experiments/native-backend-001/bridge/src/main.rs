#![forbid(unsafe_code)]

//! Experiment-only checked-source bridge, not a native compiler or proof format.
#[path = "../../../../crates/anvl-wasm/tests/common/mod.rs"]
mod common;

use std::io::{Read, Write};

use anvl_elaborate::{Compilation, compile_source};
use anvl_runtime::{
    BinaryOperator, IntegerWidth, Interpreter, MachineInput, MachineLimits, NodeSubject,
    ParameterMode, RuntimeValue, SemanticOp, TargetPointerWidth,
};
use anvl_ssa::{
    CheckedOperation, Constant, Edge, EdgeArgument, Operation, Ownership, ResultDef,
    SsaInterpreter, SsaType, Terminator,
};
use anvl_type::{CanonicalType, Effect, PrimitiveType};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const MAX_REQUEST_BYTES: u64 = 1024 * 1024;

fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn scalar_type(ty: &CanonicalType) -> Result<&'static str, String> {
    match ty {
        CanonicalType::Primitive(PrimitiveType::U8) => Ok("u8"),
        CanonicalType::Primitive(PrimitiveType::Bool) => Ok("bool"),
        CanonicalType::Primitive(PrimitiveType::Unit) => Ok("unit"),
        _ => Err("unsupported scalar type".into()),
    }
}

fn ssa_type(ty: &SsaType) -> Result<Value, String> {
    match ty {
        SsaType::Language(ty) => Ok(json!(scalar_type(ty)?)),
        SsaType::PanicInfo => Ok(json!("panic_info")),
        SsaType::Checked(inner) if matches!(inner.as_ref(), SsaType::Language(_)) => {
            Ok(json!({"checked":ssa_type(inner)?}))
        }
        _ => Err("unsupported SSA type".into()),
    }
}

fn result_def(value: &ResultDef) -> Result<Value, String> {
    if value.ownership() != Ownership::Copy {
        return Err("unsupported affine result".into());
    }
    Ok(json!({"id":value.id().get(),"type":ssa_type(value.ty())?,"ownership":"copy"}))
}

fn subject(value: &NodeSubject) -> Value {
    json!({"definition":value.owner().digest(),"node_ordinal":value.structural_ordinal()})
}

fn operator(value: &BinaryOperator) -> Result<&'static str, String> {
    match value {
        BinaryOperator::Add => Ok("add"),
        BinaryOperator::Subtract => Ok("subtract"),
        BinaryOperator::Multiply => Ok("multiply"),
        BinaryOperator::Divide => Ok("divide"),
        BinaryOperator::Remainder => Ok("remainder"),
        _ => Err("unsupported operator".into()),
    }
}

fn edge(value: &Edge) -> Result<Value, String> {
    let arguments = value
        .arguments()
        .iter()
        .map(|argument| {
            Ok(match argument {
                EdgeArgument::Value(id) => json!({"kind":"value","id":id.get()}),
                EdgeArgument::CheckedSuccess(id) => json!({"kind":"checked_success","id":id.get()}),
                EdgeArgument::CheckedPanic(id) => json!({"kind":"checked_panic","id":id.get()}),
                _ => return Err("unsupported edge projection".into()),
            })
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(json!({"id":value.id().get(),"target":value.target().get(),"arguments":arguments}))
}

fn operation(value: &Operation) -> Result<Value, String> {
    Ok(match value {
        Operation::Constant(Constant::Unsigned { width: 8, value }) => {
            json!({"kind":"constant","type":"u8","value":value})
        }
        Operation::Constant(Constant::Bool(value)) => {
            json!({"kind":"constant","type":"bool","value":value})
        }
        Operation::Constant(Constant::Unit) => {
            json!({"kind":"constant","type":"unit","value":null})
        }
        Operation::Copy { value } => json!({"kind":"copy","value":value.get()}),
        Operation::Checked {
            operation: CheckedOperation::Binary(op),
            arguments,
            argument_modes,
            access_tokens,
            result_type,
            result_ownership,
        } if argument_modes.is_empty()
            && access_tokens.is_empty()
            && *result_ownership == Ownership::Copy
            && arguments.len() == 2
            && ssa_type(result_type)? == "u8" =>
        {
            json!({"kind":"checked_binary","operator":operator(op)?,
                "arguments":arguments.iter().map(|id| id.get()).collect::<Vec<_>>(),
                "argument_modes":[],"access_tokens":[],"result_type":"u8","result_ownership":"copy"})
        }
        _ => return Err("unsupported SSA operation".into()),
    })
}

fn terminator(value: &Terminator) -> Result<Value, String> {
    Ok(match value {
        Terminator::Return(id) => json!({"kind":"return","value":id.get()}),
        Terminator::Panic(id) => json!({"kind":"panic","value":id.get()}),
        Terminator::ReturnWithInout { result, inout } if inout.is_empty() => {
            json!({"kind":"return_with_inout","value":result.get(),"inout":[]})
        }
        Terminator::PanicWithInout { info, inout, empty }
            if inout.is_empty() && empty.is_empty() =>
        {
            json!({"kind":"panic_with_inout","value":info.get(),"inout":[]})
        }
        Terminator::Jump(value) => json!({"kind":"jump","edge":edge(value)?}),
        Terminator::Branch {
            condition,
            then_edge,
            else_edge,
        } => {
            json!({"kind":"branch","condition":condition.get(),"then":edge(then_edge)?,"else":edge(else_edge)?})
        }
        Terminator::CheckedSwitch {
            outcome,
            success,
            panic,
        } => {
            json!({"kind":"checked_switch","outcome":outcome.get(),"success":edge(success)?,"panic":edge(panic)?})
        }
        _ => return Err("unsupported terminator".into()),
    })
}

fn export(compiled: &Compilation) -> Result<(Value, Value, Value), String> {
    if compiled.program.functions().len() != 1
        || compiled.graph.definitions().len() != 1
        || compiled.graph.nodes().len() > 256
    {
        return Err("unsupported definition/node count".into());
    }
    let function = compiled.program.functions()[0].function();
    let signature = function.signature();
    let definition = &compiled.graph.definitions()[0];
    if function.subject() != definition.subject()
        || function.subject() != compiled.program.entry()
        || !definition.requires().is_empty()
        || !definition.ensures().is_empty()
        || signature.parameters().len() > 3
        || signature
            .parameter_modes()
            .iter()
            .any(|mode| *mode != ParameterMode::Read)
        || signature
            .parameter_ownerships()
            .iter()
            .any(|mode| *mode != Ownership::Copy)
        || function
            .declared_effects()
            .iter()
            .any(|effect| *effect != Effect::Panic)
    {
        return Err("unsupported signature, effects or contracts".into());
    }
    let parameters = signature
        .parameters()
        .iter()
        .map(ssa_type)
        .collect::<Result<Vec<_>, _>>()?;
    let result = ssa_type(signature.result())?;
    if parameters
        .iter()
        .chain([&result])
        .any(|ty| ty != "u8" && ty != "bool")
    {
        return Err("unsupported parameter/result type".into());
    }
    // Validate the shared input projector's closed subset before invoking it.
    for node in compiled.graph.nodes() {
        scalar_type(node.facts().canonical_type())?;
        match node.operation() {
            SemanticOp::Literal(RuntimeValue::Bool(_))
            | SemanticOp::Literal(RuntimeValue::Unsigned {
                width: IntegerWidth::W8,
                ..
            })
            | SemanticOp::LocalRead { .. }
            | SemanticOp::If { .. }
            | SemanticOp::Copy { .. }
            | SemanticOp::Block { .. } => (),
            SemanticOp::Binary { operator: op, .. } => {
                operator(op)?;
            }
            _ => return Err("unsupported graph operation".into()),
        }
    }
    let blocks = function.blocks_ref().iter().map(|block| {
        let instructions = block.instructions().iter().map(|instruction| {
            Ok(json!({"results":instruction.results().iter().map(result_def).collect::<Result<Vec<_>,_>>()?,
                "operation":operation(instruction.operation())?,
                "subject":instruction.semantic_subject().map(subject),
                "report_provenance":instruction.report_provenance()}))
        }).collect::<Result<Vec<_>, String>>()?;
        Ok(json!({"id":block.id().get(),"parameters":block.parameters().iter().map(result_def).collect::<Result<Vec<_>,_>>()?,
            "instructions":instructions,"terminator":terminator(block.terminator())?}))
    }).collect::<Result<Vec<_>, String>>()?;
    let effects = function
        .declared_effects()
        .iter()
        .map(|effect| format!("{effect:?}").to_lowercase())
        .collect::<Vec<_>>();
    let ssa = json!({"schema":"anvl-native-scalar-ssa/1","core_schema":anvl_ssa::CORE_SSA_SCHEMA,
        "target_width":compiled.program.target_pointer_width().bits(),"entry":function.subject().digest(),
        "functions":[{"subject":function.subject().digest(),"parameters":parameters,"result":result,
            "parameter_modes":signature.parameter_modes().iter().map(|mode| format!("{mode:?}").to_lowercase()).collect::<Vec<_>>(),
            "parameter_ownerships":signature.parameter_ownerships().iter().map(|mode| format!("{mode:?}").to_lowercase()).collect::<Vec<_>>(),
            "effects":effects,"source_subjects":function.source_subjects().iter().map(subject).collect::<Vec<_>>(),"blocks":blocks}]});
    let mut ordinals = Vec::new();
    let body = common::node(&compiled.graph, definition.body(), &mut ordinals);
    let graph_parameters = definition.parameters().iter().zip(parameters).map(|(parameter, ty)| {
        json!({"binder":format!("{:?}",parameter.binder()),"mode":"read","ownership":"copy","type":ty})
    }).collect::<Vec<_>>();
    let program = json!({"schema":"anvl-m1f-program/1","target_width":compiled.program.target_pointer_width().bits(),
        "entry":definition.subject().digest(),"definitions":[{"id":definition.subject().digest(),"parameters":graph_parameters,
            "result_type":result,"effects":effects,"requires":[],"ensures":[],"body":body}],
        "arguments":[],"host":[],"allocator":[],"limits":{}});
    Ok((
        ssa,
        program,
        json!({definition.subject().digest():ordinals}),
    ))
}

fn run_request(request: &Value) -> Result<Value, String> {
    let keys = [
        "schema",
        "id",
        "source",
        "source_sha256",
        "target_width",
        "inputs",
        "inputs_sha256",
    ];
    let object = request.as_object().ok_or("request must be object")?;
    if object.len() != keys.len() || keys.iter().any(|key| !object.contains_key(*key)) {
        return Err("request fields differ from closed schema".into());
    }
    if request["schema"] != "anvl-native-bridge-request/1" {
        return Err("unknown schema".into());
    }
    let id = request["id"].as_str().ok_or("invalid id")?;
    if id.is_empty()
        || id.len() > 64
        || !id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_".contains(&byte))
    {
        return Err("invalid id".into());
    }
    let source = request["source"].as_str().ok_or("source must be text")?;
    if source.len() > 4096 {
        return Err("source limit".into());
    }
    if request["source_sha256"] != hash(source.as_bytes()) {
        return Err("source digest mismatch".into());
    }
    let target = match request["target_width"].as_u64() {
        Some(32) => TargetPointerWidth::W32,
        Some(64) => TargetPointerWidth::W64,
        _ => return Err("unsupported target width".into()),
    };
    let rows = request["inputs"].as_array().ok_or("inputs must be array")?;
    if rows.is_empty() || rows.len() > 4096 {
        return Err("input row limit".into());
    }
    if request["inputs_sha256"] != hash(&serde_json::to_vec(rows).map_err(|e| e.to_string())?) {
        return Err("input digest mismatch".into());
    }
    let compiled = compile_source(source.as_bytes(), target)?;
    let (ssa, mut program, ordinal_maps) = export(&compiled)?;
    program["id"] = json!(id);
    let types = ssa["functions"][0]["parameters"]
        .as_array()
        .ok_or("missing parameters")?;
    let mut observations = Vec::with_capacity(rows.len());
    for (ordinal, row) in rows.iter().enumerate() {
        let args = row.as_array().ok_or("argument row must be array")?;
        if args.len() != types.len() {
            return Err("argument count".into());
        }
        let arguments = args
            .iter()
            .zip(types)
            .map(|(value, ty)| match ty.as_str() {
                Some("u8") => value
                    .as_u64()
                    .filter(|v| *v <= 255)
                    .map(|value| RuntimeValue::Unsigned {
                        width: IntegerWidth::W8,
                        value: value.into(),
                    })
                    .ok_or("invalid u8 argument"),
                Some("bool") => value
                    .as_bool()
                    .map(RuntimeValue::Bool)
                    .ok_or("invalid bool argument"),
                _ => Err("unsupported argument type"),
            })
            .collect::<Result<Vec<_>, _>>()?;
        let limits = MachineLimits::generous()
            .with_transitions(8192)
            .with_frames(1)
            .with_continuations(1024)
            .with_locals(1024)
            .with_heap_objects(0)
            .with_value_bytes(65536)
            .with_value_elements(1024)
            .with_trace_events(0)
            .with_allocator_requests(0)
            .with_host_requests(0)
            .with_report_frames(256);
        let input =
            MachineInput::new(arguments, [], [], limits).map_err(|error| format!("{error:?}"))?;
        let source_observation = Interpreter::new(&compiled.graph, input.clone())
            .run()
            .semantic_observation();
        let ssa_observation = SsaInterpreter::new(&compiled.program, input).run();
        if !source_observation.complete() || !ssa_observation.complete() {
            return Err(format!("incomplete observation at input {ordinal}"));
        }
        if source_observation != ssa_observation {
            return Err(format!("source/SSA mismatch at input {ordinal}"));
        }
        observations.push(json!({"ordinal":ordinal,"arguments":args,
            "source":common::observation(id,&source_observation),"ssa":common::observation(id,&ssa_observation)}));
    }
    Ok(
        json!({"schema":"anvl-native-bridge-response/1","id":id,"source":source,
        "source_sha256":request["source_sha256"],"inputs_sha256":request["inputs_sha256"],
        "target_width":target.bits(),"ssa_sha256":hash(&serde_json::to_vec(&ssa).map_err(|e| e.to_string())?),
        "ssa":ssa,"program":program,"ordinal_maps":ordinal_maps,"observations":observations}),
    )
}

fn main() {
    let result = (|| {
        let mut bytes = Vec::new();
        std::io::stdin()
            .take(MAX_REQUEST_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        if bytes.len() as u64 > MAX_REQUEST_BYTES {
            return Err("request byte limit".into());
        }
        let request: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        run_request(&request)
    })();
    let (output, exit) = match result {
        Ok(value) => (value, 0),
        Err(error) => (
            json!({"schema":"anvl-native-bridge-error/1","error":error}),
            2,
        ),
    };
    if serde_json::to_writer(std::io::stdout().lock(), &output).is_err()
        || std::io::stdout().write_all(b"\n").is_err()
    {
        std::process::exit(2);
    }
    std::process::exit(exit);
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn panic_with_taken_inout_is_not_representable() {
        let panic = |inout, empty| Terminator::PanicWithInout {
            info: anvl_ssa::ValueId::new(7),
            inout,
            empty,
        };
        assert_eq!(
            terminator(&panic(Box::new([]), Box::new([]))),
            Ok(json!({"kind":"panic_with_inout","value":7,"inout":[]}))
        );
        assert_eq!(
            terminator(&panic(Box::new([]), Box::new([0]))),
            Err("unsupported terminator".into())
        );
        assert_eq!(
            terminator(&panic(Box::new([anvl_ssa::ValueId::new(9)]), Box::new([]))),
            Err("unsupported terminator".into())
        );
    }

    fn request(source: &str, inputs: Value) -> Value {
        json!({"schema":"anvl-native-bridge-request/1","id":"probe","source":source,
            "source_sha256":hash(source.as_bytes()),
            "inputs_sha256":hash(&serde_json::to_vec(&inputs).unwrap()),
            "target_width":32,"inputs":inputs})
    }

    #[test]
    fn frozen_sources_export_actual_ssa_and_complete_observations() {
        let fixtures: Value =
            serde_json::from_str(include_str!("../../fixtures-p01-p02.json")).unwrap();
        for width in [32, 64] {
            for fixture in fixtures["arithmetic"]
                .as_array()
                .unwrap()
                .iter()
                .chain([&fixtures["branch"]])
            {
                let inputs = if fixture["id"] == "guarded-divide" {
                    fixture["arguments"].clone()
                } else {
                    json!([[0, 0], [1, 0], [255, 1], [255, 2], [127, 2]])
                };
                let mut input = request(fixture["source"].as_str().unwrap(), inputs.clone());
                input["target_width"] = json!(width);
                let output = run_request(&input).expect("frozen checked source must export");
                assert_eq!(output["ssa"]["target_width"], width);
                assert_eq!(output["ssa"]["schema"], "anvl-native-scalar-ssa/1");
                assert_eq!(output["ssa"]["functions"].as_array().unwrap().len(), 1);
                assert_eq!(
                    output["observations"].as_array().unwrap().len(),
                    inputs.as_array().unwrap().len()
                );
                for row in output["observations"].as_array().unwrap() {
                    assert_eq!(row["source"], row["ssa"]);
                    assert_eq!(row["ssa"]["status"], "complete");
                    assert_eq!(row["ssa"]["host_events"], json!([]));
                    assert_eq!(row["ssa"]["allocation_events"], json!([]));
                    assert_eq!(row["ssa"]["inout_outputs"], json!([]));
                }
                assert_eq!(output, run_request(&input).unwrap(), "deterministic export");
            }
        }
    }

    #[test]
    fn unsupported_shapes_and_bad_requests_are_errors() {
        let source = "module main; fn main(left: u8, right: u8) -> u8 !{panic} { left + right }";
        let good = request(source, json!([[1, 2]]));
        for (key, value, expected) in [
            ("target_width", json!(16), "target"),
            ("source_sha256", json!("bad"), "source digest"),
            ("inputs_sha256", json!("bad"), "input digest"),
            ("schema", json!("unknown"), "schema"),
            ("id", json!(""), "id"),
            ("unexpected", json!(true), "fields"),
        ] {
            let mut bad = good.clone();
            bad[key] = value;
            assert!(run_request(&bad).unwrap_err().contains(expected), "{key}");
        }
        for inputs in [
            json!([[256, 0]]),
            json!([[-1, 0]]),
            json!([[true, 0]]),
            json!([[1]]),
            json!([]),
            json!(vec![vec![0, 0]; 4097]),
        ] {
            assert!(run_request(&request(source, inputs)).is_err());
        }
        assert!(
            ssa_type(&SsaType::Language(CanonicalType::Primitive(
                PrimitiveType::U16
            )))
            .is_err()
        );
        let upstream_unsupported = "module main; fn main(x: u16) -> u16 { x }";
        assert!(run_request(&request(upstream_unsupported, json!([[1]]))).is_err());
        for source in [
            "module main; fn main(inout x: u8) -> u8 { x }",
            "module main; fn leaf(x: u8) -> u8 { x } fn main(x: u8) -> u8 { leaf(x) }",
        ] {
            // Check these are valid ANVL, so rejection tests the bridge boundary.
            anvl_elaborate::compile_source(
                source.as_bytes(),
                anvl_runtime::TargetPointerWidth::W32,
            )
            .unwrap();
            assert!(
                run_request(&request(source, json!([[1]])))
                    .unwrap_err()
                    .contains("unsupported")
            );
        }
    }
}
