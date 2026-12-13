#![forbid(unsafe_code)]
//! Fixed graph layout exporter; no source-language extension or native backend.
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};

#[allow(dead_code)]
mod adapter {
    include!(concat!(env!("OUT_DIR"), "/adapter.rs"));
}

fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn contract() -> Value {
    serde_json::from_str(include_str!("../../p03-layout-contract.json")).unwrap()
}

fn export(
    ssa: &anvl_ssa::VerifiedProgram,
    names: &std::collections::BTreeMap<anvl_semantic::DigestDescriptor, String>,
) -> Result<Value, String> {
    use anvl_runtime::{BinaryOperator, ParameterMode};
    use anvl_ssa::{
        CheckedOperation, Constant, EdgeArgument, Operation, Ownership, PureOperation, SsaType,
        Terminator,
    };
    use anvl_type::{CanonicalType, Effect, PrimitiveType};
    fn language(ty: &CanonicalType, depth: usize) -> Result<Value, String> {
        if depth > 3 {
            return Err("layout type depth".into());
        }
        Ok(match ty {
            CanonicalType::Primitive(PrimitiveType::U8) => json!("u8"),
            CanonicalType::Primitive(PrimitiveType::Usize) => json!("usize"),
            CanonicalType::Primitive(PrimitiveType::Bool) => json!("bool"),
            CanonicalType::Tuple(elements) if (1..=3).contains(&elements.len()) => {
                json!({"tuple":elements.iter().map(|t|language(t,depth+1)).collect::<Result<Vec<_>,_>>()?})
            }
            CanonicalType::Array { element, length: 3 }
                if element.as_ref() == &CanonicalType::Primitive(PrimitiveType::Usize) =>
            {
                json!({"array":{"element":"usize","length":3}})
            }
            CanonicalType::Nominal { symbol, arguments }
                if symbol.as_ref() == "Packet" && arguments.is_empty() =>
            {
                json!({"nominal":"Packet"})
            }
            _ => return Err("unsupported layout language type".into()),
        })
    }
    fn ty(ty: &SsaType) -> Result<Value, String> {
        match ty {
            SsaType::Language(t) => language(t, 0),
            SsaType::Checked(inner)
                if inner.as_ref()
                    == &SsaType::Language(CanonicalType::Primitive(PrimitiveType::Usize)) =>
            {
                Ok(json!({"checked":"usize"}))
            }
            SsaType::PanicInfo => Ok(json!("panic_info")),
            _ => Err("unsupported layout SSA type".into()),
        }
    }
    fn result(value: &anvl_ssa::ResultDef) -> Result<Value, String> {
        if value.ownership() != Ownership::Copy || value.id().get() >= 128 {
            return Err("layout ownership/value bound".into());
        }
        Ok(json!({"id":value.id().get(),"type":ty(value.ty())?,"ownership":"copy"}))
    }
    fn subject(value: &anvl_runtime::NodeSubject) -> Value {
        json!({"definition":value.owner().digest(),"node_ordinal":value.structural_ordinal()})
    }
    fn edge(value: &anvl_ssa::Edge) -> Result<Value, String> {
        let arguments = value
            .arguments()
            .iter()
            .map(|argument| {
                Ok(match argument {
                    EdgeArgument::Value(v) => json!({"kind":"value","id":v.get()}),
                    EdgeArgument::CheckedSuccess(v) => {
                        json!({"kind":"checked_success","id":v.get()})
                    }
                    EdgeArgument::CheckedPanic(v) => json!({"kind":"checked_panic","id":v.get()}),
                    _ => return Err("unsupported layout edge projection".to_owned()),
                })
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok(json!({"id":value.id().get(),"target":value.target().get(),"arguments":arguments}))
    }
    if ssa.functions().len() != 1 {
        return Err("layout definition bound".into());
    }
    let function = ssa.functions()[0].function();
    let signature = function.signature();
    if signature.parameters().len() > 4
        || signature
            .parameter_modes()
            .iter()
            .any(|m| *m != ParameterMode::Read)
        || signature
            .parameter_ownerships()
            .iter()
            .any(|o| *o != Ownership::Copy)
        || function
            .declared_effects()
            .iter()
            .any(|e| *e != Effect::Panic)
        || function.blocks_ref().len() > 16
    {
        return Err("unsupported layout signature/effects/blocks".into());
    }
    let blocks = function.blocks_ref().iter().map(|block| {
        let instructions = block.instructions().iter().map(|inst| {
            let operation = match inst.operation() {
                Operation::Constant(Constant::Unsigned {width:8,value}) => json!({"kind":"constant","type":"u8","value":value}),
                Operation::Constant(Constant::Usize {width,value}) if *width == u16::from(ssa.target_pointer_width().bits()) => json!({"kind":"constant","type":"usize","width":width,"value":value}),
                Operation::Copy {value} => json!({"kind":"copy","value":value.get()}),
                // The private layout format represents a snapshot of this
                // fixed Copy array as a value copy before the index expression.
                Operation::Pure {operation: PureOperation::ArraySnapshot, arguments, result_type}
                    if arguments.len() == 1 && matches!(result_type, SsaType::Language(CanonicalType::Array { element, length: 3 })
                        if element.as_ref() == &CanonicalType::Primitive(PrimitiveType::Usize)) =>
                    json!({"kind":"copy","value":arguments[0].get()}),
                Operation::Pure {operation,arguments,result_type} => {
                    let mut op = json!({"arguments":arguments.iter().map(|v|v.get()).collect::<Vec<_>>(),"result_type":ty(result_type)?});
                    match operation {
                        PureOperation::Tuple => op["kind"] = json!("tuple"),
                        PureOperation::Array => op["kind"] = json!("array"),
                        PureOperation::ConstructRecord {definition,field_ordinals} => {
                            op["kind"] = json!("record"); op["definition"] = json!(names.get(definition).ok_or("unknown layout record")?); op["field_ordinals"] = json!(field_ordinals);
                        }
                        PureOperation::ProjectField {field_ordinal} => {op["kind"] = json!("field"); op["ordinal"] = json!(field_ordinal);}
                        _ => return Err(format!("unsupported layout pure operation {operation:?}")),
                    }
                    op
                }
                Operation::Checked {operation,arguments,argument_modes,access_tokens,result_type,result_ownership}
                    if argument_modes.is_empty() && access_tokens.is_empty() && arguments.len() == 2 && *result_ownership == Ownership::Copy && ty(result_type)? == "usize" => {
                    let (kind,operator) = match operation {
                        CheckedOperation::Binary(BinaryOperator::Add) => ("checked_binary",Some("add")),
                        CheckedOperation::Binary(BinaryOperator::Subtract) => ("checked_binary",Some("subtract")),
                        CheckedOperation::Bounds => ("checked_bounds",None),
                        _ => return Err("unsupported layout checked operation".into()),
                    };
                    let mut op = json!({"kind":kind,"arguments":arguments.iter().map(|v|v.get()).collect::<Vec<_>>(),"result_type":"usize"});
                    if let Some(operator) = operator { op["operator"] = json!(operator); }
                    op
                }
                _ => return Err("unsupported layout operation".into()),
            };
            Ok(json!({"operation":operation,"results":inst.results().iter().map(result).collect::<Result<Vec<_>,_>>()?,"subject":inst.semantic_subject().map(subject)}))
        }).collect::<Result<Vec<_>,String>>()?;
        let term = match block.terminator() {
            Terminator::Return(value) => json!({"kind":"return","value":value.get()}),
            Terminator::Panic(value) => json!({"kind":"panic","value":value.get()}),
            Terminator::Jump(e) => json!({"kind":"jump","edge":edge(e)?}),
            Terminator::CheckedSwitch {outcome,success,panic} => json!({"kind":"checked_switch","outcome":outcome.get(),"success":edge(success)?,"panic":edge(panic)?}),
            _ => return Err("unsupported layout terminator".into()),
        };
        Ok(json!({"id":block.id().get(),"parameters":block.parameters().iter().map(result).collect::<Result<Vec<_>,_>>()?,"instructions":instructions,"terminator":term}))
    }).collect::<Result<Vec<_>,String>>()?;
    Ok(
        json!({"schema":"anvl-native-layout-ssa/1","core_schema":anvl_ssa::CORE_SSA_SCHEMA,"target_width":ssa.target_pointer_width().bits(),
        "entry":ssa.entry().digest(),"names":names.iter().map(|(d,n)|(d.digest().to_owned(),json!(n))).collect::<serde_json::Map<_,_>>(),
        "functions":[{"subject":function.subject().digest(),"parameters":signature.parameters().iter().map(ty).collect::<Result<Vec<_>,_>>()?,
        "result":ty(signature.result())?,"effects":function.declared_effects().iter().map(|_|"panic").collect::<Vec<_>>(),
        "source_subjects":function.source_subjects().iter().map(subject).collect::<Vec<_>>(),"blocks":blocks}]}),
    )
}

fn run_request(request: &Value) -> Result<Value, String> {
    let object = request.as_object().ok_or("layout request object")?;
    let fields = ["schema", "id", "target_width", "inputs", "inputs_sha256"];
    if object.len() != fields.len()
        || fields.iter().any(|key| !object.contains_key(*key))
        || request["schema"] != "anvl-native-layout-request/1"
    {
        return Err("closed layout request schema".into());
    }
    let width = request["target_width"]
        .as_u64()
        .filter(|w| [32, 64].contains(w))
        .ok_or("layout target width")?;
    let frozen = contract();
    let case = frozen["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == request["id"])
        .ok_or("unregistered layout case")?;
    let mut program = case["program"].clone();
    program["target_width"] = json!(width);
    let params = program["definitions"][0]["parameters"]
        .as_array()
        .unwrap()
        .clone();
    let inputs = request["inputs"].as_array().ok_or("layout inputs")?;
    if inputs.is_empty()
        || inputs.len() > 64
        || request["inputs_sha256"] != hash(&serde_json::to_vec(inputs).unwrap())
    {
        return Err("layout input count/digest".into());
    }
    let mut observations = Vec::new();
    let mut native = None;
    for (ordinal, row) in inputs.iter().enumerate() {
        let row = row
            .as_array()
            .filter(|r| r.len() == params.len())
            .ok_or("layout input arity")?;
        let arguments = row
            .iter()
            .zip(&params)
            .map(|(v, p)| {
                let n = v.as_u64().ok_or("layout input scalar")?;
                let max = match p["type"].as_str() {
                    Some("u8") => 255,
                    Some("usize") if width == 32 => u64::from(u32::MAX),
                    Some("usize") => u64::MAX,
                    _ => return Err("unsupported layout input type"),
                };
                if n > max {
                    return Err("layout input range");
                }
                Ok(json!({"type":p["type"],"value":n}))
            })
            .collect::<Result<Vec<_>, _>>()?;
        program["arguments"] = json!(arguments);
        let output = adapter::run_case(&program)?;
        if output.source != output.ssa || output.source["status"] != "complete" {
            return Err(format!(
                "layout graph/SSA mismatch at {ordinal}: {} / {}",
                output.source, output.ssa
            ));
        }
        if native.as_ref().is_some_and(|prior| prior != &output.native) {
            return Err("runtime inputs changed exported layout SSA".into());
        }
        native = Some(output.native);
        observations.push(
            json!({"ordinal":ordinal,"arguments":row,"primary":output.source,"ssa":output.ssa}),
        );
    }
    program["arguments"] = json!([]);
    let native = native.unwrap();
    Ok(
        json!({"schema":"anvl-native-layout-response/1","id":request["id"],"target_width":width,
        "inputs_sha256":request["inputs_sha256"],"ssa_sha256":hash(&serde_json::to_vec(&native).unwrap()),
        "fixture_sha256":hash(&serde_json::to_vec(&json!({"program":program,"ssa":native})).unwrap()),
        "program":program,"ssa":native,"observations":observations}),
    )
}

fn main() {
    let output = (|| {
        let mut bytes = Vec::new();
        std::io::stdin()
            .take(1048577)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        if bytes.len() > 1048576 {
            return Err("layout input byte bound".into());
        }
        run_request(&serde_json::from_slice(&bytes).map_err(|e| e.to_string())?)
    })();
    let (output, code) = match output {
        Ok(value) => (value, 0),
        Err(error) => (
            json!({"schema":"anvl-native-layout-error/1","error":error}),
            2,
        ),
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
    fn request(id: &str, width: u64, inputs: Value) -> Value {
        json!({"schema":"anvl-native-layout-request/1","id":id,"target_width":width,
               "inputs_sha256":hash(&serde_json::to_vec(&inputs).unwrap()),"inputs":inputs})
    }

    #[test]
    fn every_frozen_layout_graph_exports_actual_verified_ssa() {
        for case in contract()["cases"].as_array().unwrap() {
            let row = vec![
                0;
                case["program"]["definitions"][0]["parameters"]
                    .as_array()
                    .unwrap()
                    .len()
            ];
            for width in [32, 64] {
                let sent = request(case["id"].as_str().unwrap(), width, json!([row]));
                let result =
                    run_request(&sent).expect("fixed graph must export verified layout SSA");
                assert_eq!(result, run_request(&sent).unwrap());
                assert_eq!(result["ssa"]["schema"], "anvl-native-layout-ssa/1");
                assert_eq!(result["ssa"]["target_width"], width);
            }
        }
    }

    #[test]
    fn usize64_boundaries_keep_the_top_bit_and_exact_identity() {
        let result = run_request(&request(
            "usize-identity",
            64,
            json!([[0], [1_u64 << 63], [u64::MAX]]),
        ))
        .unwrap();
        assert_eq!(
            result["observations"][2]["ssa"]["outcome"]["return"]["value"],
            u64::MAX
        );
        assert_eq!(
            result["observations"][1]["ssa"]["outcome"]["return"]["width"],
            "usize64"
        );
    }

    #[test]
    fn malformed_layout_requests_fail_before_fixture_execution() {
        let good = request("usize-identity", 32, json!([[0]]));
        for (key, value) in [
            ("extra", json!(0)),
            ("schema", json!("wrong")),
            ("id", json!("other")),
            ("target_width", json!(true)),
            ("target_width", json!(16)),
            ("inputs_sha256", json!("wrong")),
        ] {
            let mut bad = good.clone();
            bad[key] = value;
            assert!(run_request(&bad).is_err());
        }
        for inputs in [
            json!([]),
            json!([[true]]),
            json!([[-1]]),
            json!([[1_u64 << 32]]),
            json!([[0, 1]]),
            json!([0]),
            json!(vec![vec![0]; 65]),
        ] {
            assert!(run_request(&request("usize-identity", 32, inputs)).is_err());
        }
    }
}
