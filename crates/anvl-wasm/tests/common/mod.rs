//! Input/identity projection only; execution remains in the independent model.
use anvl_runtime::{
    ExecutableGraph, IntegerWidth, NodeIndex, Outcome, PanicInfo, RuntimeValue,
    SemanticObservation, SemanticOp,
};
use anvl_type::{CanonicalType, PrimitiveType};
use serde_json::{Value, json};

#[allow(dead_code)]
pub fn component_resources(resources: &anvl_wasm::ComponentResources) -> Value {
    json!({
        "component_bytes":resources.component_bytes,
        "core_modules":resources.core_modules,
        "core_functions":resources.core_functions,
        "function_locals":resources.function_locals,
        "function_operators":resources.function_operators,
        "control_depth":resources.control_depth,
        "operand_stack":resources.operand_stack,
        "memory_pages":resources.memory_pages,
        "core_instances":resources.core_instances,
        "tables":resources.tables,
        "handles":resources.handles,
        "start_functions":resources.start_functions,
    })
}

pub fn type_name(ty: &CanonicalType) -> &'static str {
    match ty {
        CanonicalType::Primitive(PrimitiveType::U8) => "u8",
        CanonicalType::Primitive(PrimitiveType::Bool) => "bool",
        CanonicalType::Primitive(PrimitiveType::Unit) => "unit",
        _ => panic!("unsupported bridge type {ty:?}"),
    }
}

pub fn node(graph: &ExecutableGraph, index: NodeIndex, ordinals: &mut Vec<u32>) -> Value {
    let current = &graph.nodes()[index.get() as usize];
    let mut child = |index| node(graph, index, ordinals);
    let mut value = match current.operation() {
        SemanticOp::Literal(RuntimeValue::Bool(value)) => json!({"op":"literal","value":value}),
        SemanticOp::Literal(RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value,
        }) => json!({"op":"literal","value":value}),
        SemanticOp::LocalRead { binder } => {
            json!({"op":"local_read","binder":format!("{binder:?}")})
        }
        SemanticOp::LocalWrite { binder, value } => {
            json!({"op":"local_write","binder":format!("{binder:?}"),"value":child(*value)})
        }
        SemanticOp::HostCall {
            capability,
            operation,
            arguments,
        } => {
            let arguments = arguments
                .iter()
                .map(|index| child(*index))
                .collect::<Vec<_>>();
            json!({"op":"host_call","capability":capability,"operation":operation,"arguments":arguments})
        }
        SemanticOp::Call {
            definition,
            arguments,
        } => {
            let arguments = arguments
                .iter()
                .map(|argument| {
                    json!({
                        "value":child(argument.value()),
                        "mode":format!("{:?}",argument.mode()).to_lowercase(),
                        "place":argument.place().map(|binder| format!("{binder:?}")),
                    })
                })
                .collect::<Vec<_>>();
            json!({"op":"call","definition":graph.definitions()[definition.get() as usize].subject().digest(),"arguments":arguments})
        }
        SemanticOp::Let {
            binder,
            initializer,
            body,
            affine,
        } => {
            json!({"op":"let","binder":format!("{binder:?}"),"affine":affine,"initializer":child(*initializer),"body":child(*body)})
        }
        SemanticOp::Block { statements, tail } => {
            let statements = statements
                .iter()
                .map(|index| child(*index))
                .collect::<Vec<_>>();
            let tail = tail.map(&mut child);
            json!({"op":"block","statements":statements,"tail":tail})
        }
        SemanticOp::Binary {
            operator,
            left,
            right,
        } => {
            json!({"op":"binary","operator":format!("{operator:?}").to_lowercase(),"left":child(*left),"right":child(*right)})
        }
        SemanticOp::If {
            condition,
            then_node,
            else_node,
        } => {
            json!({"op":"if","condition":child(*condition),"then":child(*then_node),"else":child(*else_node)})
        }
        SemanticOp::Copy { operand } => json!({"op":"copy","value":child(*operand)}),
        other => panic!("unsupported bridge operation {other:?}"),
    };
    value["type"] = json!(type_name(current.facts().canonical_type()));
    value["effects"] = json!(
        current
            .facts()
            .effects()
            .iter()
            .map(|effect| format!("{effect:?}").to_lowercase())
            .collect::<Vec<_>>()
    );
    // The independent model numbers its input postorder. Preserve a total input-only
    // mapping back to the checked graph's real subjects, not an expected-panic lookup.
    ordinals.push(current.subject().structural_ordinal());
    value
}

pub fn panic(info: &PanicInfo) -> Value {
    assert_eq!(info.definition(), info.node().owner());
    json!({"definition":info.definition().digest(),"node_ordinal":info.node().structural_ordinal(),"payload":format!("{:?}",info.payload())})
}

pub fn observation(id: &str, result: &SemanticObservation) -> Value {
    assert!(result.limit().is_none() && result.invalid().is_none());
    assert!(result.allocation_events().is_empty());
    let outcome = match result.outcome().unwrap() {
        Outcome::Return(RuntimeValue::Bool(value)) => {
            json!({"return":{"kind":"bool","value":value}})
        }
        Outcome::Return(RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value,
        }) => json!({"return":{"kind":"unsigned","width":"u8","value":value}}),
        Outcome::Panic(info) => json!({"panic":panic(info)}),
        other => panic!("unsupported observation {other:?}"),
    };
    assert!(result.complete());
    let host_events = result.host_events().iter().map(|event| {
        let request = event.request();
        json!({"ordinal":request.ordinal(),"capability":request.capability(),"operation":request.operation(),
            "arguments":request.arguments().iter().map(value).collect::<Vec<_>>(),"response":value(event.response())})
    }).collect::<Vec<_>>();
    json!({"schema":"anvl-m1f-observation/1","id":id,"status":"complete","outcome":outcome,"limit":null,"invalid":null,"host_events":host_events,"allocation_events":[],"inout_outputs":result.inout_outputs().iter().map(value).collect::<Vec<_>>()})
}

pub fn value(value: &RuntimeValue) -> Value {
    match value {
        RuntimeValue::Bool(value) => json!({"kind":"bool","value":value}),
        RuntimeValue::Unsigned {
            width: IntegerWidth::W8,
            value,
        } => json!({"kind":"unsigned","width":"u8","value":value}),
        other => panic!("unsupported bridge value {other:?}"),
    }
}
