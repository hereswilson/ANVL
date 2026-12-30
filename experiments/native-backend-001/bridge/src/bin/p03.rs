#![forbid(unsafe_code)]

//! Bounded P03 exporter. No native code generation or production ABI.
#[path = "../../../../../crates/anvl-wasm/tests/common/mod.rs"]
mod common;

use anvl_elaborate::{Compilation, compile_source};
use anvl_runtime::{
    BinaryOperator, IntegerWidth, Interpreter, MachineInput, MachineLimits, NodeSubject,
    ParameterMode, RuntimeValue, SemanticOp, TargetPointerWidth,
};
use anvl_ssa::{
    CheckedOperation, Constant, Edge, EdgeArgument, Operation, Ownership, ResultDef,
    SsaInterpreter, SsaType, Terminator, ValueId,
};
use anvl_type::{CanonicalType, Effect, PrimitiveType};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};

fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn fixtures() -> Value {
    serde_json::from_str(include_str!("../../../fixtures-p03-source.json")).unwrap()
}

fn scalar_type(ty: &CanonicalType) -> Result<&'static str, String> {
    match ty {
        CanonicalType::Primitive(PrimitiveType::U8) => Ok("u8"),
        CanonicalType::Primitive(PrimitiveType::Bool) => Ok("bool"),
        CanonicalType::Primitive(PrimitiveType::Unit) => Ok("unit"),
        _ => Err("unsupported P03 scalar type".into()),
    }
}

fn ssa_type(ty: &SsaType) -> Result<Value, String> {
    Ok(match ty {
        SsaType::Language(ty) => json!(scalar_type(ty)?),
        SsaType::PanicInfo => json!("panic_info"),
        SsaType::AccessToken => json!("access_token"),
        SsaType::Checked(inner) if matches!(inner.as_ref(), SsaType::Language(_)) => {
            json!({"checked":ssa_type(inner)?})
        }
        SsaType::CheckedCall { result, inout }
            if matches!(result.as_ref(), SsaType::Language(_))
                && inout.iter().all(|ty| matches!(ty, SsaType::Language(_))) =>
        {
            json!({"checked_call":{"result":ssa_type(result)?, "inout":inout.iter().map(ssa_type).collect::<Result<Vec<_>,_>>()?}})
        }
        _ => return Err("unsupported P03 SSA type".into()),
    })
}

fn result(value: &ResultDef) -> Result<Value, String> {
    if (value.ownership() == Ownership::Affine) != (value.ty() == &SsaType::AccessToken) {
        return Err("unsupported P03 ownership".into());
    }
    Ok(json!({"id":value.id().get(),"type":ssa_type(value.ty())?,
        "ownership":format!("{:?}",value.ownership()).to_lowercase()}))
}

fn subject(value: &NodeSubject) -> Value {
    json!({"definition":value.owner().digest(),"node_ordinal":value.structural_ordinal()})
}

fn operator(op: &BinaryOperator) -> Result<String, String> {
    match op {
        BinaryOperator::Add
        | BinaryOperator::Subtract
        | BinaryOperator::Multiply
        | BinaryOperator::Divide
        | BinaryOperator::Remainder => Ok(format!("{op:?}").to_lowercase()),
        _ => Err("unsupported P03 operator".into()),
    }
}

fn ids(values: &[ValueId]) -> Vec<u32> {
    values.iter().map(|id| id.get()).collect()
}

fn effects(values: &[Effect]) -> Result<Vec<String>, String> {
    if values.iter().any(|effect| *effect != Effect::Panic) {
        return Err("unsupported P03 source effects".into());
    }
    Ok(values
        .iter()
        .map(|effect| format!("{effect:?}").to_lowercase())
        .collect())
}

fn modes(values: &[ParameterMode]) -> Result<Vec<String>, String> {
    if values
        .iter()
        .any(|mode| !matches!(mode, ParameterMode::Read | ParameterMode::Inout))
    {
        return Err("unsupported P03 parameter mode".into());
    }
    Ok(values
        .iter()
        .map(|mode| format!("{mode:?}").to_lowercase())
        .collect())
}

fn edge(value: &Edge) -> Value {
    let arguments = value
        .arguments()
        .iter()
        .map(|arg| match arg {
            EdgeArgument::Value(id) => json!({"kind":"value","id":id.get()}),
            EdgeArgument::CheckedSuccess(id) => json!({"kind":"checked_success","id":id.get()}),
            EdgeArgument::CheckedPanic(id) => json!({"kind":"checked_panic","id":id.get()}),
            EdgeArgument::CheckedSuccessAt { outcome, index } => {
                json!({"kind":"checked_success_at","id":outcome.get(),"index":index})
            }
            EdgeArgument::CheckedPanicAt { outcome, index } => {
                json!({"kind":"checked_panic_at","id":outcome.get(),"index":index})
            }
        })
        .collect::<Vec<_>>();
    json!({"id":value.id().get(),"target":value.target().get(),"arguments":arguments})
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
        Operation::BeginAccess { root, mode } => {
            json!({"kind":"begin_access","root":root.get(),"mode":format!("{mode:?}").to_lowercase()})
        }
        Operation::EndAccess { token } => json!({"kind":"end_access","token":token.get()}),
        Operation::CommitEntryInout { ordinal, value } => {
            json!({"kind":"commit_entry_inout","ordinal":ordinal,"value":value.get()})
        }
        Operation::Checked {
            operation,
            arguments,
            argument_modes,
            access_tokens,
            result_type,
            result_ownership,
        } if *result_ownership == Ownership::Copy => {
            let mut out = json!({"arguments":ids(arguments),"argument_modes":modes(argument_modes)?,
                "access_tokens":access_tokens.iter().map(|id| id.map(|id| id.get())).collect::<Vec<_>>(),
                "result_type":ssa_type(result_type)?,"result_ownership":"copy"});
            match operation {
                CheckedOperation::Binary(op)
                    if arguments.len() == 2
                        && argument_modes.is_empty()
                        && access_tokens.is_empty()
                        && ssa_type(result_type)? == "u8" =>
                {
                    out["kind"] = json!("checked_binary");
                    out["operator"] = json!(operator(op)?);
                }
                CheckedOperation::Call {
                    callee,
                    effects: es,
                } => {
                    out["kind"] = json!("checked_call");
                    out["callee"] = json!(callee.digest());
                    out["effects"] = json!(effects(es)?);
                }
                _ => return Err("unsupported P03 checked operation".into()),
            }
            out
        }
        Operation::Call {
            callee,
            arguments,
            argument_modes,
            access_tokens,
            result_type,
            effects: es,
        } => {
            json!({"kind":"call","callee":callee.digest(),"arguments":ids(arguments),"argument_modes":modes(argument_modes)?,
                "access_tokens":access_tokens.iter().map(|id| id.map(|id| id.get())).collect::<Vec<_>>(),
                "result_type":ssa_type(result_type)?,"effects":effects(es)?})
        }
        _ => return Err("unsupported P03 SSA operation".into()),
    })
}

fn terminator(value: &Terminator) -> Result<Value, String> {
    Ok(match value {
        Terminator::Return(value) => json!({"kind":"return","value":value.get()}),
        Terminator::Panic(value) => json!({"kind":"panic","value":value.get()}),
        Terminator::ReturnWithInout { result, inout } => {
            json!({"kind":"return_with_inout","value":result.get(),"inout":ids(inout)})
        }
        Terminator::PanicWithInout { info, inout, empty } if empty.is_empty() => {
            json!({"kind":"panic_with_inout","value":info.get(),"inout":ids(inout)})
        }
        Terminator::Jump(e) => json!({"kind":"jump","edge":edge(e)}),
        Terminator::Branch {
            condition,
            then_edge,
            else_edge,
        } => {
            json!({"kind":"branch","condition":condition.get(),"then":edge(then_edge),"else":edge(else_edge)})
        }
        Terminator::CheckedSwitch {
            outcome,
            success,
            panic,
        } => {
            json!({"kind":"checked_switch","outcome":outcome.get(),"success":edge(success),"panic":edge(panic)})
        }
        _ => return Err("unsupported P03 terminator".into()),
    })
}

fn export(compiled: &Compilation) -> Result<(Value, Value, Value), String> {
    if compiled.graph.nodes().len() > 4096 || compiled.program.functions().len() > 8 {
        return Err("P03 graph/function limit".into());
    }
    // The reused graph projector is only called after this closed-subset check.
    for node in compiled.graph.nodes() {
        scalar_type(node.facts().canonical_type())?;
        effects(node.facts().effects())?;
        match node.operation() {
            SemanticOp::Literal(RuntimeValue::Bool(_))
            | SemanticOp::Literal(RuntimeValue::Unsigned {
                width: IntegerWidth::W8,
                ..
            })
            | SemanticOp::LocalRead { .. }
            | SemanticOp::LocalWrite { .. }
            | SemanticOp::If { .. }
            | SemanticOp::Copy { .. }
            | SemanticOp::Block { .. }
            | SemanticOp::Call { .. }
            | SemanticOp::Let { affine: false, .. } => (),
            SemanticOp::Binary { operator: op, .. } => {
                operator(op)?;
            }
            _ => return Err("unsupported P03 graph operation".into()),
        }
    }
    let mut functions = Vec::new();
    let mut definitions = Vec::new();
    let mut ordinal_maps = serde_json::Map::new();
    for definition in compiled.graph.definitions() {
        let function = compiled
            .program
            .functions()
            .iter()
            .find(|f| f.function().subject() == definition.subject())
            .ok_or("missing verified function")?
            .function();
        let signature = function.signature();
        if !definition.requires().is_empty()
            || !definition.ensures().is_empty()
            || signature.parameters().len() > 128
            || signature
                .parameter_ownerships()
                .iter()
                .any(|v| *v != Ownership::Copy)
        {
            return Err("unsupported P03 signature/contracts".into());
        }
        let parameters = signature
            .parameters()
            .iter()
            .map(ssa_type)
            .collect::<Result<Vec<_>, _>>()?;
        let ret = ssa_type(signature.result())?;
        if parameters
            .iter()
            .chain([&ret])
            .any(|ty| ty != "u8" && ty != "bool")
        {
            return Err("unsupported P03 parameter/result type".into());
        }
        let modes = modes(signature.parameter_modes())?;
        let effects = effects(function.declared_effects())?;
        let blocks = function.blocks_ref().iter().map(|block| {
            let instructions = block.instructions().iter().map(|inst| Ok(json!({
                "results":inst.results().iter().map(result).collect::<Result<Vec<_>,_>>()?,
                "operation":operation(inst.operation())?,"subject":inst.semantic_subject().map(subject),
                "report_provenance":inst.report_provenance()}))).collect::<Result<Vec<_>,String>>()?;
            Ok(json!({"id":block.id().get(),"parameters":block.parameters().iter().map(result).collect::<Result<Vec<_>,_>>()?,
                "instructions":instructions,"terminator":terminator(block.terminator())?}))
        }).collect::<Result<Vec<_>,String>>()?;
        functions.push(json!({"subject":definition.subject().digest(),"parameters":parameters,"result":ret,
            "parameter_modes":modes,"parameter_ownerships":vec!["copy";parameters.len()],"effects":effects,
            "source_subjects":function.source_subjects().iter().map(subject).collect::<Vec<_>>(),"blocks":blocks}));
        let mut ordinals = Vec::new();
        let body = common::node(&compiled.graph, definition.body(), &mut ordinals);
        ordinal_maps.insert(definition.subject().digest().into(), json!(ordinals));
        definitions.push(json!({"id":definition.subject().digest(),"result_type":ret,"effects":effects,
            "requires":[],"ensures":[],"body":body,
            "parameters":definition.parameters().iter().zip(parameters).zip(modes).map(|((p,t),m)|
                json!({"binder":format!("{:?}",p.binder()),"mode":m,"ownership":"copy","type":t})).collect::<Vec<_>>()}));
    }
    // Resolve leaves first. Missing/cyclic callees never enter the probe ABI.
    let mut resolved = std::collections::BTreeSet::new();
    loop {
        let before = resolved.len();
        for function in &functions {
            let callees = function["blocks"]
                .as_array()
                .unwrap()
                .iter()
                .flat_map(|b| b["instructions"].as_array().unwrap())
                .filter_map(|i| i["operation"]["callee"].as_str());
            if callees.into_iter().all(|callee| resolved.contains(callee)) {
                resolved.insert(function["subject"].as_str().unwrap().to_owned());
            }
        }
        if resolved.len() == functions.len() {
            break;
        }
        if resolved.len() == before {
            return Err("unsupported P03 missing or cyclic callee".into());
        }
    }
    Ok((
        json!({"schema":"anvl-native-calls-ssa/1","core_schema":anvl_ssa::CORE_SSA_SCHEMA,
        "entry":compiled.program.entry().digest(),"target_width":compiled.program.target_pointer_width().bits(),"functions":functions}),
        json!({"schema":"anvl-m1f-program/1","entry":compiled.program.entry().digest(),
        "target_width":compiled.program.target_pointer_width().bits(),"definitions":definitions,
        "arguments":[],"host":[],"allocator":[],"limits":{}}),
        json!(ordinal_maps),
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
    if object.len() != keys.len()
        || keys.iter().any(|key| !object.contains_key(*key))
        || request["schema"] != "anvl-native-p03-request/1"
    {
        return Err("closed P03 request schema".into());
    }
    let source = request["source"].as_str().ok_or("source must be text")?;
    if source.len() > 8192 || request["source_sha256"] != hash(source.as_bytes()) {
        return Err("source size/digest".into());
    }
    if !fixtures()["cases"]
        .as_array()
        .unwrap()
        .iter()
        .any(|f| f["id"] == request["id"] && f["source"] == request["source"])
    {
        return Err("unregistered P03 source/id pair".into());
    }
    let target = match request["target_width"].as_u64() {
        Some(32) => TargetPointerWidth::W32,
        Some(64) => TargetPointerWidth::W64,
        _ => return Err("unsupported P03 width".into()),
    };
    let rows = request["inputs"].as_array().ok_or("input array")?;
    if rows.is_empty()
        || rows.len() > 4096
        || request["inputs_sha256"] != hash(&serde_json::to_vec(rows).map_err(|e| e.to_string())?)
    {
        return Err("input count/digest".into());
    }
    let compiled = compile_source(source.as_bytes(), target)?;
    let (ssa, mut program, ordinal_maps) = export(&compiled)?;
    program["id"] = request["id"].clone();
    let types = ssa["functions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["subject"] == ssa["entry"])
        .unwrap()["parameters"]
        .as_array()
        .unwrap();
    let mut observations = Vec::new();
    for (ordinal, row) in rows.iter().enumerate() {
        let args = row.as_array().ok_or("argument row array")?;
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
                    .map(|v| RuntimeValue::Unsigned {
                        width: IntegerWidth::W8,
                        value: v.into(),
                    })
                    .ok_or("invalid u8"),
                Some("bool") => value
                    .as_bool()
                    .map(RuntimeValue::Bool)
                    .ok_or("invalid bool"),
                _ => Err("unsupported argument"),
            })
            .collect::<Result<Vec<_>, _>>()?;
        let limits = MachineLimits::generous()
            .with_transitions(8192)
            .with_frames(16)
            .with_continuations(4096)
            .with_locals(4096)
            .with_heap_objects(0)
            .with_value_bytes(262144)
            .with_value_elements(4096)
            .with_trace_events(0)
            .with_allocator_requests(0)
            .with_host_requests(0)
            .with_report_frames(256);
        let input = MachineInput::new(arguments, [], [], limits).map_err(|e| format!("{e:?}"))?;
        let primary = Interpreter::new(&compiled.graph, input.clone())
            .run()
            .semantic_observation();
        let checked = SsaInterpreter::new(&compiled.program, input).run();
        if !primary.complete() || !checked.complete() || primary != checked {
            return Err(format!("incomplete or source/SSA mismatch at {ordinal}"));
        }
        let id = request["id"].as_str().unwrap();
        observations.push(json!({"ordinal":ordinal,"arguments":args,"source":common::observation(id,&primary),"ssa":common::observation(id,&checked)}));
    }
    Ok(
        json!({"schema":"anvl-native-p03-response/1","id":request["id"],"source":source,
        "source_sha256":request["source_sha256"],"inputs_sha256":request["inputs_sha256"],"target_width":target.bits(),
        "ssa_sha256":hash(&serde_json::to_vec(&ssa).map_err(|e| e.to_string())?),
        "ssa":ssa,"program":program,"ordinal_maps":ordinal_maps,"observations":observations}),
    )
}

fn main() {
    let output = (|| {
        let mut bytes = Vec::new();
        std::io::stdin()
            .take(1024 * 1024 + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        if bytes.len() > 1024 * 1024 {
            return Err("P03 request byte limit".into());
        }
        run_request(&serde_json::from_slice(&bytes).map_err(|e| e.to_string())?)
    })();
    let (output, code) = match output {
        Ok(output) => (output, 0),
        Err(error) => (json!({"schema":"anvl-native-p03-error/1","error":error}), 2),
    };
    if serde_json::to_writer(std::io::stdout().lock(), &output).is_err()
        || std::io::stdout().write_all(b"\n").is_err()
    {
        std::process::exit(2);
    }
    std::process::exit(code);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panic_with_taken_inout_is_not_representable() {
        let panic = |inout, empty| Terminator::PanicWithInout {
            info: ValueId::new(7),
            inout,
            empty,
        };
        assert_eq!(
            terminator(&panic(Box::new([]), Box::new([]))),
            Ok(json!({"kind":"panic_with_inout","value":7,"inout":[]}))
        );
        assert_eq!(
            terminator(&panic(Box::new([ValueId::new(9)]), Box::new([]))),
            Ok(json!({"kind":"panic_with_inout","value":7,"inout":[9]}))
        );
        assert_eq!(
            terminator(&panic(Box::new([]), Box::new([0]))),
            Err("unsupported P03 terminator".into())
        );
    }

    fn request(fixture: &Value, width: u16) -> Value {
        json!({"schema":"anvl-native-p03-request/1", "id":fixture["id"],
            "source":fixture["source"], "source_sha256":hash(fixture["source"].as_str().unwrap().as_bytes()),
            "target_width":width, "inputs":fixture["inputs"],
            "inputs_sha256":hash(&serde_json::to_vec(&fixture["inputs"]).unwrap())})
    }

    #[test]
    fn frozen_p03_exports_all_calls_copyback_and_complete_observations() {
        let mut observations = 0;
        let mut kinds = std::collections::BTreeSet::new();
        for fixture in fixtures()["cases"].as_array().unwrap() {
            for width in [32, 64] {
                let sent = request(fixture, width);
                let output = run_request(&sent).expect("P03 checked source must export");
                assert_eq!(output["schema"], "anvl-native-p03-response/1");
                assert_eq!(output["ssa"]["schema"], "anvl-native-calls-ssa/1");
                assert_eq!(output["ssa"]["target_width"], width);
                assert_eq!(
                    output["ssa"]["functions"].as_array().unwrap().len(),
                    output["program"]["definitions"].as_array().unwrap().len()
                );
                assert_eq!(
                    output["observations"].as_array().unwrap().len(),
                    fixture["inputs"].as_array().unwrap().len()
                );
                for row in output["observations"].as_array().unwrap() {
                    assert_eq!(row["source"], row["ssa"]);
                    assert_eq!(row["ssa"]["status"], "complete");
                    assert_eq!(row["ssa"]["host_events"], json!([]));
                    assert_eq!(row["ssa"]["allocation_events"], json!([]));
                    observations += 1;
                }
                for function in output["ssa"]["functions"].as_array().unwrap() {
                    for block in function["blocks"].as_array().unwrap() {
                        for instruction in block["instructions"].as_array().unwrap() {
                            kinds.insert(
                                instruction["operation"]["kind"]
                                    .as_str()
                                    .unwrap()
                                    .to_owned(),
                            );
                        }
                    }
                }
                assert_eq!(output, run_request(&sent).unwrap(), "deterministic replay");
            }
        }
        assert_eq!(observations, 1058);
        for kind in [
            "checked_call",
            "call",
            "begin_access",
            "end_access",
            "commit_entry_inout",
        ] {
            assert!(kinds.contains(kind), "missing actual SSA operation {kind}");
        }
    }

    #[test]
    fn p03_rejects_unregistered_or_malformed_requests() {
        let good = request(&fixtures()["cases"][0], 32);
        for (key, value) in [
            ("schema", json!("unknown")),
            ("id", json!("unknown")),
            ("source", json!("module main; fn main() -> u8 { 1_u8 }")),
            ("source_sha256", json!("wrong")),
            ("inputs_sha256", json!("wrong")),
            ("target_width", json!(16)),
            ("target_width", json!(true)),
            ("extra", json!(0)),
        ] {
            let mut bad = good.clone();
            bad[key] = value;
            assert!(run_request(&bad).is_err(), "accepted {key}");
        }
        for inputs in [
            json!([]),
            json!([[true]]),
            json!([[256]]),
            json!([[-1]]),
            json!([[1, 2]]),
            json!(vec![vec![0]; 4097]),
        ] {
            let mut bad = good.clone();
            bad["inputs"] = inputs;
            bad["inputs_sha256"] = json!(hash(&serde_json::to_vec(&bad["inputs"]).unwrap()));
            assert!(run_request(&bad).is_err());
        }
    }

    #[test]
    fn exporter_rejects_cycles_large_signatures_and_non_scalar_ownership() {
        let recursive = "module main; fn main(x: u8) -> u8 !{panic} { main(x) }";
        let compiled = compile_source(recursive.as_bytes(), TargetPointerWidth::W32).unwrap();
        assert!(export(&compiled).unwrap_err().contains("cyclic"));
        let parameters = (0..129)
            .map(|i| format!("inout p{i}: u8"))
            .collect::<Vec<_>>()
            .join(", ");
        let source = format!("module main; fn main({parameters}) -> u8 {{ p0 }}");
        let compiled = compile_source(source.as_bytes(), TargetPointerWidth::W64).unwrap();
        assert!(export(&compiled).unwrap_err().contains("signature"));
        assert!(
            ssa_type(&SsaType::Language(CanonicalType::Primitive(
                PrimitiveType::U16
            )))
            .is_err()
        );
        assert!(
            result(&ResultDef::new(
                ValueId::new(0),
                SsaType::Language(CanonicalType::Primitive(PrimitiveType::U8)),
                Ownership::Affine
            ))
            .is_err()
        );
        assert!(
            result(&ResultDef::new(
                ValueId::new(0),
                SsaType::AccessToken,
                Ownership::Copy
            ))
            .is_err()
        );
    }
}
