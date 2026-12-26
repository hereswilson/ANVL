#![allow(dead_code)]

use std::collections::{BTreeMap, BTreeSet};

use anvl_runtime::{
    AllocationOperation, AllocationResponse, AllocationTranscriptEntry, BinaryOperator, BinderId,
    CallArgument, CheckedPattern, ContractPhase, ContractProofStatus, DefinitionIndex,
    EXECUTABLE_GRAPH_SCHEMA, EvaluationLimit, ExecutableDefinition, ExecutableGraphBuilder,
    ExecutableNodeFacts, HostResponse, HostTranscriptEntry, IntegerWidth, Interpreter,
    InvalidInput, MachineInput, MachineLimits, MatchArm, Outcome, PanicPayload, Parameter,
    ParameterMode, PropagationFamily, RuntimeNominalSubjects, RuntimeValue, SemanticObservation,
    SemanticOp, ShortCircuitOperator, TargetPointerWidth, UnaryOperator,
};
use anvl_semantic::{AccessTransition, DigestDescriptor, ValueCategory};
use anvl_ssa::{
    LoweringParameter, LoweringSignature, Ownership, SsaInterpreter, SsaLimits, SsaType,
    lower_program,
};
use anvl_type::{CanonicalType, Effect, PrimitiveType};
use serde_json::{Value, json};

pub struct CaseObservations {
    pub source: Value,
    pub ssa: Value,
}

struct Adapter {
    names: BTreeMap<DigestDescriptor, String>,
    subjects: BTreeMap<String, DigestDescriptor>,
    binders: BTreeMap<(String, String), BinderId>,
    indexes: BTreeMap<String, DefinitionIndex>,
}

impl Adapter {
    fn new(definitions: &[Value]) -> Result<Self, String> {
        let mut names = BTreeMap::new();
        let mut subjects = BTreeMap::new();
        let mut indexes = BTreeMap::new();
        for (index, definition) in definitions.iter().enumerate() {
            let name = text(definition, "id")?.to_owned();
            let subject = descriptor("definition-v2", index + 1)?;
            if subjects.insert(name.clone(), subject.clone()).is_some() {
                return Err("duplicate definition".into());
            }
            indexes.insert(
                name.clone(),
                DefinitionIndex::new(u32::try_from(index).map_err(|_| "definition overflow")?),
            );
            names.insert(subject, name);
        }
        let mut nominal_names = BTreeSet::from([
            "alloc_error".to_owned(),
            "box".to_owned(),
            "result".to_owned(),
        ]);
        for definition in definitions {
            walk(definition, &mut |value| {
                if let Some(name) = value.get("nominal").and_then(Value::as_str) {
                    nominal_names.insert(name.to_owned());
                }
                let semantic_definition = match value.get("op").and_then(Value::as_str) {
                    Some("record" | "variant" | "propagate") => true,
                    _ => matches!(
                        value.get("kind").and_then(Value::as_str),
                        Some("record" | "variant")
                    ),
                };
                if semantic_definition
                    && let Some(name) = value.get("definition").and_then(Value::as_str)
                {
                    nominal_names.insert(name.to_owned());
                }
            });
        }
        for (index, name) in nominal_names.into_iter().enumerate() {
            let subject = descriptor("definition-v2", 10_000 + index)?;
            names.insert(subject.clone(), name.clone());
            subjects.entry(name).or_insert(subject);
        }
        let mut binders = BTreeMap::new();
        for definition in definitions {
            let definition_name = text(definition, "id")?.to_owned();
            let owner = subjects
                .get(&definition_name)
                .ok_or("missing binder owner")?
                .clone();
            let mut binder_names = BTreeSet::new();
            walk(definition, &mut |value| {
                for key in ["binder", "place", "result_binder"] {
                    if let Some(name) = value.get(key).and_then(Value::as_str) {
                        binder_names.insert(name.to_owned());
                    }
                }
            });
            for (ordinal, binder) in binder_names.into_iter().enumerate() {
                binders.insert(
                    (definition_name.clone(), binder),
                    BinderId::new(
                        owner.clone(),
                        0,
                        u32::try_from(ordinal).map_err(|_| "binder overflow")?,
                    ),
                );
            }
        }
        Ok(Self {
            names,
            subjects,
            binders,
            indexes,
        })
    }

    fn build_node(
        &self,
        builder: &mut ExecutableGraphBuilder,
        owner: &DigestDescriptor,
        node: &Value,
        target: TargetPointerWidth,
    ) -> Result<anvl_runtime::NodeIndex, String> {
        let operation = match text(node, "op")? {
            "literal" => SemanticOp::Literal(runtime_value(node, target)?),
            "local_read" => SemanticOp::LocalRead {
                binder: self.binder(owner, text(node, "binder")?)?,
            },
            "local_write" => SemanticOp::LocalWrite {
                binder: self.binder(owner, text(node, "binder")?)?,
                value: self.build_node(builder, owner, field(node, "value")?, target)?,
            },
            "block" => SemanticOp::Block {
                statements: array(node, "statements")?
                    .iter()
                    .map(|child| self.build_node(builder, owner, child, target))
                    .collect::<Result<Vec<_>, _>>()?
                    .into_boxed_slice(),
                tail: optional(node, "tail")?
                    .map(|child| self.build_node(builder, owner, child, target))
                    .transpose()?,
            },
            "let" => SemanticOp::Let {
                binder: self.binder(owner, text(node, "binder")?)?,
                initializer: self.build_node(
                    builder,
                    owner,
                    field(node, "initializer")?,
                    target,
                )?,
                body: self.build_node(builder, owner, field(node, "body")?, target)?,
                affine: boolean_or(node, "affine", false)?,
            },
            "binary" => {
                let left = self.build_node(builder, owner, field(node, "left")?, target)?;
                let right = self.build_node(builder, owner, field(node, "right")?, target)?;
                SemanticOp::Binary {
                    operator: binary_operator(text(node, "operator")?)?,
                    left,
                    right,
                }
            }
            "unary" => SemanticOp::Unary {
                operator: unary_operator(text(node, "operator")?)?,
                operand: self.build_node(builder, owner, field(node, "operand")?, target)?,
            },
            "short_circuit" => SemanticOp::ShortCircuit {
                operator: short_operator(text(node, "operator")?)?,
                left: self.build_node(builder, owner, field(node, "left")?, target)?,
                right: self.build_node(builder, owner, field(node, "right")?, target)?,
            },
            "if" => SemanticOp::If {
                condition: self.build_node(builder, owner, field(node, "condition")?, target)?,
                then_node: self.build_node(builder, owner, field(node, "then")?, target)?,
                else_node: self.build_node(builder, owner, field(node, "else")?, target)?,
            },
            "loop" => SemanticOp::Loop {
                body: self.build_node(builder, owner, field(node, "body")?, target)?,
            },
            "while" => SemanticOp::While {
                condition: self.build_node(builder, owner, field(node, "condition")?, target)?,
                body: self.build_node(builder, owner, field(node, "body")?, target)?,
            },
            "break" => SemanticOp::Break(
                optional(node, "value")?
                    .map(|child| self.build_node(builder, owner, child, target))
                    .transpose()?,
            ),
            "continue" => SemanticOp::Continue,
            "call" => SemanticOp::Call {
                definition: *self
                    .indexes
                    .get(text(node, "definition")?)
                    .ok_or("unknown call target")?,
                arguments: array(node, "arguments")?
                    .iter()
                    .map(|argument| {
                        Ok(CallArgument::new(
                            self.build_node(builder, owner, field(argument, "value")?, target)?,
                            parameter_mode(text(argument, "mode")?)?,
                            optional_text(argument, "place")?
                                .map(|place| self.binder(owner, place))
                                .transpose()?,
                        ))
                    })
                    .collect::<Result<Vec<_>, String>>()?
                    .into_boxed_slice(),
            },
            "record" => SemanticOp::ConstructRecord {
                definition: self.subject(text(node, "definition")?)?,
                field_count: u32::try_from(integer(node, "field_count")?)
                    .map_err(|_| "field count overflow")?,
                fields_in_evaluation_order: array(node, "fields")?
                    .iter()
                    .map(|row| {
                        Ok((
                            u32::try_from(integer(row, "ordinal")?)
                                .map_err(|_| "field ordinal overflow")?,
                            self.build_node(builder, owner, field(row, "value")?, target)?,
                        ))
                    })
                    .collect::<Result<Vec<_>, String>>()?
                    .into_boxed_slice(),
            },
            "field" => SemanticOp::ProjectField {
                base: self.build_node(builder, owner, field(node, "base")?, target)?,
                field_ordinal: u32::try_from(integer(node, "ordinal")?)
                    .map_err(|_| "field ordinal overflow")?,
            },
            "variant" => SemanticOp::ConstructVariant {
                definition: self.subject(text(node, "definition")?)?,
                variant_ordinal: u32::try_from(integer(node, "ordinal")?)
                    .map_err(|_| "variant ordinal overflow")?,
                payload: optional(node, "payload")?
                    .map(|child| self.build_node(builder, owner, child, target))
                    .transpose()?,
            },
            "match" => SemanticOp::Match {
                scrutinee: self.build_node(builder, owner, field(node, "scrutinee")?, target)?,
                arms: array(node, "arms")?
                    .iter()
                    .map(|arm| {
                        Ok(MatchArm::new(
                            self.pattern(owner, field(arm, "pattern")?, target)?,
                            optional(arm, "guard")?
                                .map(|guard| self.build_node(builder, owner, guard, target))
                                .transpose()?,
                            self.build_node(builder, owner, field(arm, "body")?, target)?,
                        ))
                    })
                    .collect::<Result<Vec<_>, String>>()?
                    .into_boxed_slice(),
            },
            "tuple" | "array" => {
                let values = array(node, "elements")?
                    .iter()
                    .map(|child| self.build_node(builder, owner, child, target))
                    .collect::<Result<Vec<_>, _>>()?
                    .into_boxed_slice();
                if text(node, "op")? == "tuple" {
                    SemanticOp::Tuple(values)
                } else {
                    SemanticOp::Array(values)
                }
            }
            "index" => SemanticOp::Index {
                base: self.build_node(builder, owner, field(node, "base")?, target)?,
                index: self.build_node(builder, owner, field(node, "index")?, target)?,
            },
            "propagate" => SemanticOp::Propagate {
                family: match text(node, "family")? {
                    "option" => PropagationFamily::Option {
                        definition: self.subject(text(node, "definition")?)?,
                        success_ordinal: u32_field(node, "success_ordinal")?,
                        failure_ordinal: u32_field(node, "failure_ordinal")?,
                    },
                    "result" => PropagationFamily::Result {
                        definition: self.subject(text(node, "definition")?)?,
                        success_ordinal: u32_field(node, "success_ordinal")?,
                        failure_ordinal: u32_field(node, "failure_ordinal")?,
                    },
                    _ => return Err("unknown propagation family".into()),
                },
                operand: self.build_node(builder, owner, field(node, "operand")?, target)?,
            },
            "contract" => SemanticOp::ContractCheck {
                phase: contract_phase(text(node, "phase")?)?,
                ordinal: u32_field(node, "ordinal")?,
                proof_status: contract_proof(text(node, "proof")?)?,
                condition: self.build_node(builder, owner, field(node, "condition")?, target)?,
            },
            "assert" => SemanticOp::Assert {
                condition: self.build_node(builder, owner, field(node, "condition")?, target)?,
            },
            "copy" => SemanticOp::Copy {
                operand: self.build_node(builder, owner, field(node, "value")?, target)?,
            },
            "move" => SemanticOp::Move {
                binder: self.binder(owner, text(node, "binder")?)?,
            },
            "drop" => SemanticOp::Drop {
                binder: self.binder(owner, text(node, "binder")?)?,
            },
            "replace_drop" => SemanticOp::ReplaceDrop {
                binder: self.binder(owner, text(node, "binder")?)?,
                value: self.build_node(builder, owner, field(node, "value")?, target)?,
            },
            "host_call" => SemanticOp::HostCall {
                capability: text(node, "capability")?.into(),
                operation: text(node, "operation")?.into(),
                arguments: array(node, "arguments")?
                    .iter()
                    .map(|child| self.build_node(builder, owner, child, target))
                    .collect::<Result<Vec<_>, _>>()?
                    .into_boxed_slice(),
            },
            "allocate" => SemanticOp::Allocate {
                operation: allocation_operation(text(node, "operation")?)?,
                arguments: array(node, "arguments")?
                    .iter()
                    .map(|child| self.build_node(builder, owner, child, target))
                    .collect::<Result<Vec<_>, _>>()?
                    .into_boxed_slice(),
            },
            "panic" => SemanticOp::Panic(panic_input(field(node, "payload")?)?),
            "return" => SemanticOp::Return(self.build_node(
                builder,
                owner,
                field(node, "value")?,
                target,
            )?),
            other => return Err(format!("unsupported adapter operation: {other}")),
        };
        let facts = ExecutableNodeFacts::new(
            canonical_type(field(node, "type")?)?,
            effects(field(node, "effects")?)?,
            ValueCategory::Value,
            AccessTransition::None,
            0,
        );
        builder
            .add_typed_node(owner.clone(), facts, operation)
            .map_err(|error| format!("graph node: {error}"))
    }

    fn name(&self, subject: &DigestDescriptor) -> Result<&str, String> {
        self.names
            .get(subject)
            .map(String::as_str)
            .ok_or_else(|| "unknown projected subject".into())
    }

    fn binder(&self, owner: &DigestDescriptor, name: &str) -> Result<BinderId, String> {
        let definition = self.name(owner)?;
        self.binders
            .get(&(definition.to_owned(), name.to_owned()))
            .cloned()
            .ok_or_else(|| format!("unknown binder: {definition}.{name}"))
    }

    fn subject(&self, name: &str) -> Result<DigestDescriptor, String> {
        self.subjects
            .get(name)
            .cloned()
            .ok_or_else(|| format!("unknown subject: {name}"))
    }

    fn pattern(
        &self,
        owner: &DigestDescriptor,
        pattern: &Value,
        target: TargetPointerWidth,
    ) -> Result<CheckedPattern, String> {
        Ok(match text(pattern, "kind")? {
            "wildcard" => CheckedPattern::Wildcard,
            "bind" => CheckedPattern::Bind(self.binder(owner, text(pattern, "binder")?)?),
            "literal" => CheckedPattern::Literal(runtime_value(pattern, target)?),
            "tuple" => CheckedPattern::Tuple(
                array(pattern, "elements")?
                    .iter()
                    .map(|row| self.pattern(owner, row, target))
                    .collect::<Result<Vec<_>, _>>()?
                    .into_boxed_slice(),
            ),
            "record" => CheckedPattern::Record {
                definition: self.subject(text(pattern, "definition")?)?,
                fields_by_ordinal: array(pattern, "fields")?
                    .iter()
                    .map(|row| {
                        Ok((
                            u32_field(row, "ordinal")?,
                            self.pattern(owner, field(row, "pattern")?, target)?,
                        ))
                    })
                    .collect::<Result<Vec<_>, String>>()?
                    .into_boxed_slice(),
            },
            "variant" => CheckedPattern::Variant {
                definition: self.subject(text(pattern, "definition")?)?,
                variant_ordinal: u32_field(pattern, "ordinal")?,
                payload: optional(pattern, "payload")?
                    .map(|row| self.pattern(owner, row, target).map(Box::new))
                    .transpose()?,
            },
            other => return Err(format!("unknown pattern: {other}")),
        })
    }
}

pub fn run_case(case: &Value) -> Result<CaseObservations, String> {
    run_case_inner(case, false)
}

pub fn detects_u24(case: &Value) -> bool {
    // Setup/schema/projection errors are not evidence of detecting a mode change.
    run_case_inner(case, true).err().as_deref() == Some("SSA lowering: Signature")
}

fn run_case_inner(case: &Value, mutate_read_to_take: bool) -> Result<CaseObservations, String> {
    if text(case, "schema")? != "anvl-m1f-program/1" {
        return Err("unknown M1F program schema".into());
    }
    let definitions = array(case, "definitions")?;
    let adapter = Adapter::new(definitions)?;
    let target = match integer(case, "target_width")? {
        32 => TargetPointerWidth::W32,
        64 => TargetPointerWidth::W64,
        _ => return Err("invalid target width".into()),
    };
    let uses_fallible_allocation = contains(case, &|value| {
        value.get("op").and_then(Value::as_str) == Some("allocate")
            && value
                .get("operation")
                .and_then(Value::as_str)
                .is_some_and(|operation| operation.starts_with("try_"))
    });
    let mut builder =
        ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA).target_pointer_width(target);
    if uses_fallible_allocation {
        builder = builder.runtime_nominals(RuntimeNominalSubjects::new(
            adapter.subject("result")?,
            adapter.subject("alloc_error")?,
        ));
    }
    let mut signatures = Vec::new();
    let mut indexes = BTreeMap::new();
    for (ordinal, definition) in definitions.iter().enumerate() {
        let name = text(definition, "id")?;
        let owner = adapter
            .subjects
            .get(name)
            .ok_or("missing definition subject")?;
        let requires = array(definition, "requires")?
            .iter()
            .map(|node| adapter.build_node(&mut builder, owner, node, target))
            .collect::<Result<Vec<_>, _>>()?;
        let ensures = array(definition, "ensures")?
            .iter()
            .map(|node| adapter.build_node(&mut builder, owner, node, target))
            .collect::<Result<Vec<_>, _>>()?;
        let body = adapter.build_node(&mut builder, owner, field(definition, "body")?, target)?;
        let parameters = array(definition, "parameters")?
            .iter()
            .map(|row| {
                Ok(Parameter::new(
                    adapter.binder(owner, text(row, "binder")?)?,
                    parameter_mode(text(row, "mode")?)?,
                ))
            })
            .collect::<Result<Vec<_>, String>>()?;
        let result_binder = optional_text(definition, "result_binder")?
            .map(|name| adapter.binder(owner, name))
            .transpose()?;
        let index = builder
            .add_definition(
                ExecutableDefinition::new(owner.clone(), parameters, body).contracts(
                    requires,
                    ensures,
                    result_binder,
                ),
            )
            .map_err(|error| format!("definition graph: {error}"))?;
        if index != DefinitionIndex::new(u32::try_from(ordinal).map_err(|_| "definition overflow")?)
        {
            return Err("definition order drift".into());
        }
        indexes.insert(name.to_owned(), index);
        signatures.push((
            index,
            LoweringSignature::new(
                array(definition, "parameters")?
                    .iter()
                    .map(|row| {
                        let mode = parameter_mode(text(row, "mode")?)?;
                        Ok(LoweringParameter::new(
                            adapter.binder(owner, text(row, "binder")?)?,
                            SsaType::Language(canonical_type(field(row, "type")?)?),
                            ownership(text(row, "ownership")?)?,
                        )
                        .with_mode(
                            if mutate_read_to_take
                                && name != text(case, "entry")?
                                && mode == ParameterMode::Read
                            {
                                ParameterMode::Take
                            } else {
                                mode
                            },
                        ))
                    })
                    .collect::<Result<Vec<_>, String>>()?,
                SsaType::Language(canonical_type(field(definition, "result_type")?)?),
                effects(field(definition, "effects")?)?,
            ),
        ));
    }
    let entry = *indexes
        .get(text(case, "entry")?)
        .ok_or("missing entry definition")?;
    let graph = builder
        .finish(entry)
        .map_err(|error| format!("executable graph: {error}"))?;
    let ssa = lower_program(&graph, signatures, ssa_limits())
        .map_err(|error| format!("SSA lowering: {error:?}"))?;
    let input = MachineInput::new(
        array(case, "arguments")?
            .iter()
            .map(|row| runtime_value(row, target))
            .collect::<Result<Vec<_>, _>>()?,
        array(case, "allocator")?
            .iter()
            .map(allocation_entry)
            .collect::<Result<Vec<_>, _>>()?,
        array(case, "host")?
            .iter()
            .map(|row| host_entry(row, target))
            .collect::<Result<Vec<_>, _>>()?,
        machine_limits(field(case, "limits")?)?,
    )
    .map_err(|error| format!("machine input: {error}"))?;
    let source = Interpreter::new(&graph, input.clone())
        .run()
        .semantic_observation();
    let lowered = SsaInterpreter::new(&ssa, input).run();
    Ok(CaseObservations {
        source: project(text(case, "id")?, &source, &adapter)?,
        ssa: project(text(case, "id")?, &lowered, &adapter)?,
    })
}

fn descriptor(domain: &str, ordinal: usize) -> Result<DigestDescriptor, String> {
    DigestDescriptor::parse(
        "anvl-digest/1",
        domain,
        "sha256",
        &format!("{ordinal:064x}"),
    )
    .map_err(|error| format!("descriptor: {error}"))
}

fn field<'a>(value: &'a Value, name: &str) -> Result<&'a Value, String> {
    value
        .get(name)
        .ok_or_else(|| format!("missing field: {name}"))
}

fn text<'a>(value: &'a Value, name: &str) -> Result<&'a str, String> {
    field(value, name)?
        .as_str()
        .ok_or_else(|| format!("field is not text: {name}"))
}

fn integer(value: &Value, name: &str) -> Result<u64, String> {
    field(value, name)?
        .as_u64()
        .ok_or_else(|| format!("field is not an unsigned integer: {name}"))
}

fn array<'a>(value: &'a Value, name: &str) -> Result<&'a [Value], String> {
    field(value, name)?
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| format!("field is not an array: {name}"))
}

fn optional<'a>(value: &'a Value, name: &str) -> Result<Option<&'a Value>, String> {
    match value.get(name) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => Ok(Some(value)),
    }
}

fn optional_text<'a>(value: &'a Value, name: &str) -> Result<Option<&'a str>, String> {
    optional(value, name)?
        .map(|value| {
            value
                .as_str()
                .ok_or_else(|| format!("field is not optional text: {name}"))
        })
        .transpose()
}

fn boolean_or(value: &Value, name: &str, fallback: bool) -> Result<bool, String> {
    value
        .get(name)
        .map(|value| {
            value
                .as_bool()
                .ok_or_else(|| format!("field is not boolean: {name}"))
        })
        .transpose()
        .map(|value| value.unwrap_or(fallback))
}

fn u32_field(value: &Value, name: &str) -> Result<u32, String> {
    u32::try_from(integer(value, name)?).map_err(|_| format!("field exceeds u32: {name}"))
}

fn walk(value: &Value, visit: &mut impl FnMut(&Value)) {
    visit(value);
    match value {
        Value::Array(values) => {
            for value in values {
                walk(value, visit);
            }
        }
        Value::Object(values) => {
            for value in values.values() {
                walk(value, visit);
            }
        }
        _ => {}
    }
}

fn contains(value: &Value, predicate: &impl Fn(&Value) -> bool) -> bool {
    if predicate(value) {
        return true;
    }
    match value {
        Value::Array(values) => values.iter().any(|value| contains(value, predicate)),
        Value::Object(values) => values.values().any(|value| contains(value, predicate)),
        _ => false,
    }
}

fn primitive(name: &str) -> Result<PrimitiveType, String> {
    PrimitiveType::parse(name).ok_or_else(|| format!("unknown primitive type: {name}"))
}

fn canonical_type(value: &Value) -> Result<CanonicalType, String> {
    if let Some(name) = value.as_str() {
        return Ok(CanonicalType::Primitive(primitive(name)?));
    }
    if let Some(values) = value.get("tuple").and_then(Value::as_array) {
        return Ok(CanonicalType::Tuple(
            values
                .iter()
                .map(canonical_type)
                .collect::<Result<Vec<_>, _>>()?
                .into_boxed_slice(),
        ));
    }
    if let Some(array) = value.get("array") {
        return Ok(CanonicalType::Array {
            element: Box::new(canonical_type(field(array, "element")?)?),
            length: integer(array, "length")?,
        });
    }
    if let Some(name) = value.get("nominal").and_then(Value::as_str) {
        return Ok(CanonicalType::Nominal {
            symbol: name.into(),
            arguments: Box::new([]),
        });
    }
    Err("unknown canonical type".into())
}

fn effects(value: &Value) -> Result<Vec<Effect>, String> {
    value
        .as_array()
        .ok_or_else(|| "effects must be an array".to_owned())?
        .iter()
        .map(|effect| match effect.as_str() {
            Some("alloc") => Ok(Effect::Alloc),
            Some("io") => Ok(Effect::Io),
            Some("panic") => Ok(Effect::Panic),
            _ => Err("unknown effect".into()),
        })
        .collect()
}

fn runtime_value(node: &Value, target: TargetPointerWidth) -> Result<RuntimeValue, String> {
    let ty = text(node, "type")?;
    let encoded = field(node, "value")?;
    match ty {
        "unit" if encoded.is_null() => return Ok(RuntimeValue::Unit),
        "bool" => {
            return encoded
                .as_bool()
                .map(RuntimeValue::Bool)
                .ok_or_else(|| "invalid bool literal".into());
        }
        "char" => {
            let value = encoded.as_str().ok_or("invalid char literal")?;
            let mut characters = value.chars();
            let character = characters.next().ok_or("empty char literal")?;
            if characters.next().is_some() {
                return Err("multi-scalar char literal".into());
            }
            return Ok(RuntimeValue::Character(character));
        }
        "text" => {
            return encoded
                .as_str()
                .map(|value| RuntimeValue::Text(value.into()))
                .ok_or_else(|| "invalid text literal".into());
        }
        "f32" => {
            return Ok(RuntimeValue::Float32(parse_float_bits(encoded, 32)? as u32));
        }
        "f64" => return Ok(RuntimeValue::Float64(parse_float_bits(encoded, 64)?)),
        _ => {}
    }
    let width = match ty {
        "i8" | "u8" => IntegerWidth::W8,
        "i16" | "u16" => IntegerWidth::W16,
        "i32" | "u32" => IntegerWidth::W32,
        "i64" | "u64" => IntegerWidth::W64,
        "i128" | "u128" => IntegerWidth::W128,
        "usize" if target == TargetPointerWidth::W32 => IntegerWidth::Pointer32,
        "usize" => IntegerWidth::Pointer64,
        "usize32" => IntegerWidth::Pointer32,
        "usize64" => IntegerWidth::Pointer64,
        _ => return Err(format!("unsupported literal type: {ty}")),
    };
    if ty.starts_with('i') {
        Ok(RuntimeValue::Signed {
            width,
            value: encoded
                .to_string()
                .parse::<i128>()
                .map_err(|_| "invalid signed literal")?,
        })
    } else {
        Ok(RuntimeValue::Unsigned {
            width,
            value: encoded
                .to_string()
                .parse::<u128>()
                .map_err(|_| "invalid unsigned literal")?,
        })
    }
}

fn parse_float_bits(value: &Value, width: usize) -> Result<u64, String> {
    if let Some(encoded) = value.as_str() {
        return u64::from_str_radix(encoded.strip_prefix("0x").unwrap_or(encoded), 16)
            .map_err(|_| "invalid float bits".into());
    }
    let number = value.as_f64().ok_or("invalid float literal")?;
    Ok(if width == 32 {
        u64::from((number as f32).to_bits())
    } else {
        number.to_bits()
    })
}

fn binary_operator(name: &str) -> Result<BinaryOperator, String> {
    Ok(match name {
        "add" => BinaryOperator::Add,
        "subtract" => BinaryOperator::Subtract,
        "multiply" => BinaryOperator::Multiply,
        "divide" => BinaryOperator::Divide,
        "remainder" => BinaryOperator::Remainder,
        "shift_left" => BinaryOperator::ShiftLeft,
        "shift_right" => BinaryOperator::ShiftRight,
        "bit_and" => BinaryOperator::BitAnd,
        "bit_or" => BinaryOperator::BitOr,
        "bit_xor" => BinaryOperator::BitXor,
        "equal" => BinaryOperator::Equal,
        "not_equal" => BinaryOperator::NotEqual,
        "less" => BinaryOperator::Less,
        "less_equal" => BinaryOperator::LessEqual,
        "greater" => BinaryOperator::Greater,
        "greater_equal" => BinaryOperator::GreaterEqual,
        _ => return Err(format!("unknown binary operator: {name}")),
    })
}

fn unary_operator(name: &str) -> Result<UnaryOperator, String> {
    Ok(match name {
        "negate" => UnaryOperator::Negate,
        "logical_not" => UnaryOperator::LogicalNot,
        "bitwise_not" => UnaryOperator::BitwiseNot,
        _ => return Err(format!("unknown unary operator: {name}")),
    })
}

fn short_operator(name: &str) -> Result<ShortCircuitOperator, String> {
    Ok(match name {
        "and" => ShortCircuitOperator::And,
        "or" => ShortCircuitOperator::Or,
        _ => return Err(format!("unknown short-circuit operator: {name}")),
    })
}

fn parameter_mode(name: &str) -> Result<ParameterMode, String> {
    Ok(match name {
        "read" => ParameterMode::Read,
        "inout" => ParameterMode::Inout,
        "take" => ParameterMode::Take,
        _ => return Err(format!("unknown parameter mode: {name}")),
    })
}

fn ownership(name: &str) -> Result<Ownership, String> {
    Ok(match name {
        "copy" => Ownership::Copy,
        "affine" => Ownership::Affine,
        _ => return Err(format!("unknown ownership: {name}")),
    })
}

fn contract_phase(name: &str) -> Result<ContractPhase, String> {
    Ok(match name {
        "requires" => ContractPhase::Requires,
        "ensures" => ContractPhase::Ensures,
        _ => return Err(format!("unknown contract phase: {name}")),
    })
}

fn contract_proof(name: &str) -> Result<ContractProofStatus, String> {
    Ok(match name {
        "unknown" => ContractProofStatus::Unknown,
        "discharged" => ContractProofStatus::Discharged,
        _ => return Err(format!("unknown contract proof: {name}")),
    })
}

fn allocation_operation(name: &str) -> Result<AllocationOperation, String> {
    Ok(match name {
        "box" => AllocationOperation::Box,
        "try_box" => AllocationOperation::TryBox,
        "text_clone" => AllocationOperation::TextClone,
        "try_text_clone" => AllocationOperation::TryTextClone,
        "text_concat" => AllocationOperation::TextConcat,
        "try_text_concat" => AllocationOperation::TryTextConcat,
        "text_from_char" => AllocationOperation::TextFromChar,
        "text_slice" => AllocationOperation::TextSlice,
        _ => return Err(format!("unknown allocation operation: {name}")),
    })
}

fn allocation_name(operation: AllocationOperation) -> &'static str {
    match operation {
        AllocationOperation::Box => "box",
        AllocationOperation::TryBox => "try_box",
        AllocationOperation::TextClone => "text_clone",
        AllocationOperation::TryTextClone => "try_text_clone",
        AllocationOperation::TextConcat => "text_concat",
        AllocationOperation::TryTextConcat => "try_text_concat",
        AllocationOperation::TextFromChar => "text_from_char",
        AllocationOperation::TextSlice => "text_slice",
    }
}

fn panic_input(value: &Value) -> Result<PanicPayload, String> {
    if let Some(name) = value.as_str() {
        if let Some(message) = name.strip_prefix("Explicit:") {
            return Ok(PanicPayload::Explicit(message.into()));
        }
        return Ok(match name {
            "Overflow" => PanicPayload::Overflow,
            "DivideByZero" => PanicPayload::DivideByZero,
            "InvalidShift" => PanicPayload::InvalidShift,
            "Bounds" => PanicPayload::Bounds,
            "AssertionFailed" => PanicPayload::AssertionFailed,
            _ => return Err(format!("unknown panic payload: {name}")),
        });
    }
    let contract = field(value, "ContractViolation")?;
    Ok(PanicPayload::ContractViolation {
        phase: contract_phase(text(contract, "phase")?)?,
        ordinal: u32_field(contract, "ordinal")?,
    })
}

fn allocation_entry(value: &Value) -> Result<AllocationTranscriptEntry, String> {
    let response = match text(value, "response")? {
        "success" => AllocationResponse::Success,
        "failure" => AllocationResponse::Failure,
        _ => return Err("unknown allocation response".into()),
    };
    Ok(AllocationTranscriptEntry::new(
        integer(value, "ordinal")?,
        allocation_operation(text(value, "operation")?)?,
        integer(value, "logical_extent")?,
        response,
    ))
}

fn host_entry(value: &Value, target: TargetPointerWidth) -> Result<HostTranscriptEntry, String> {
    Ok(HostTranscriptEntry::new(
        integer(value, "ordinal")?,
        text(value, "capability")?,
        text(value, "operation")?,
        array(value, "arguments")?
            .iter()
            .map(|row| runtime_value(row, target))
            .collect::<Result<Vec<_>, _>>()?,
        HostResponse::Value(runtime_value(field(value, "response")?, target)?),
    ))
}

fn machine_limits(value: &Value) -> Result<MachineLimits, String> {
    let mut limits = MachineLimits::generous();
    let object = value
        .as_object()
        .ok_or_else(|| "limits must be an object".to_owned())?;
    for (name, value) in object {
        let amount = value.as_u64().ok_or("limit must be an unsigned integer")?;
        let size = usize::try_from(amount).map_err(|_| "limit exceeds host usize")?;
        limits = match name.as_str() {
            "transitions" => limits.with_transitions(amount),
            "frames" => limits.with_frames(size),
            "continuations" => limits.with_continuations(size),
            "locals" => limits.with_locals(size),
            "heap_objects" => limits.with_heap_objects(size),
            "value_bytes" => limits.with_value_bytes(size),
            "value_elements" => limits.with_value_elements(size),
            "value_depth" => limits.with_value_depth(size),
            "trace_events" => limits.with_trace_events(size),
            "allocator_requests" => limits.with_allocator_requests(size),
            "host_requests" => limits.with_host_requests(size),
            "report_frames" => limits.with_report_frames(size),
            _ => return Err(format!("unknown machine limit: {name}")),
        };
    }
    Ok(limits)
}

fn ssa_limits() -> SsaLimits {
    SsaLimits::new(512, 512, 2048, 4096, 2048, 4096, 8192, 1_000_000, 4096, 256)
        .expect("fixed nonzero M1F SSA limits")
}

fn project(
    id: &str,
    observation: &SemanticObservation,
    adapter: &Adapter,
) -> Result<Value, String> {
    match (
        observation.complete(),
        observation.outcome(),
        observation.limit(),
        observation.invalid(),
    ) {
        (true, Some(_), None, None)
        | (false, None, Some(_), None)
        | (false, None, None, Some(_)) => {}
        _ => return Err("inconsistent semantic observation header".into()),
    }
    let (status, limit, invalid) = if let Some(limit) = observation.limit() {
        ("incomplete", Some(limit_name(limit)), None)
    } else if let Some(invalid) = observation.invalid() {
        ("invalid", None, Some(invalid_name(invalid)))
    } else {
        ("complete", None, None)
    };
    let outcome = match observation.outcome() {
        Some(Outcome::Return(value)) => json!({"return": project_value(value, adapter)?}),
        Some(Outcome::Panic(info)) => json!({"panic": {
            "definition": adapter.name(info.definition())?,
            "node_ordinal": info.node().structural_ordinal(),
            "payload": panic_payload(info.payload()),
        }}),
        Some(Outcome::ResourceAbort(abort)) => json!({"resource_abort": format!("{abort:?}")}),
        None => Value::Null,
    };
    let host_events = observation
        .host_events()
        .iter()
        .map(|event| {
            let request = event.request();
            Ok(json!({
                "ordinal": request.ordinal(),
                "capability": request.capability(),
                "operation": request.operation(),
                "arguments": request.arguments().iter().map(|value| project_value(value, adapter)).collect::<Result<Vec<_>, _>>()?,
                "response": project_value(event.response(), adapter)?,
            }))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let allocation_events = observation
        .allocation_events()
        .iter()
        .map(|entry| {
            let request = entry.request();
            json!({
                "ordinal": request.ordinal(),
                "operation": allocation_name(request.operation()),
                "fallible": request.fallible(),
                "logical_extent": request.logical_extent(),
                "response": match entry.response() { AllocationResponse::Success => "success", AllocationResponse::Failure => "failure" },
            })
        })
        .collect::<Vec<_>>();
    let inout_outputs = observation
        .inout_outputs()
        .iter()
        .map(|value| project_value(value, adapter))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(json!({
        "schema": "anvl-m1f-observation/1",
        "id": id,
        "status": status,
        "outcome": outcome,
        "limit": limit,
        "invalid": invalid,
        "host_events": host_events,
        "allocation_events": allocation_events,
        "inout_outputs": inout_outputs,
    }))
}

fn project_value(value: &RuntimeValue, adapter: &Adapter) -> Result<Value, String> {
    match value {
        RuntimeValue::Function { .. } => {
            Err("function values are outside the M1F adapter profile".into())
        }
        RuntimeValue::Unit => Ok(json!({"kind": "unit"})),
        RuntimeValue::Bool(value) => Ok(json!({"kind": "bool", "value": value})),
        RuntimeValue::Character(value) => Ok(json!({"kind": "char", "value": value.to_string()})),
        RuntimeValue::Signed { width, value } => Ok(json!({
            "kind": "signed",
            "width": width_name(*width, true),
            "value": value,
        })),
        RuntimeValue::Unsigned { width, value } => Ok(json!({
            "kind": "unsigned",
            "width": width_name(*width, false),
            "value": value,
        })),
        RuntimeValue::Float32(bits) => Ok(json!({"kind": "f32", "bits": format!("0x{bits:08x}")})),
        RuntimeValue::Float64(bits) => Ok(json!({"kind": "f64", "bits": format!("0x{bits:016x}")})),
        RuntimeValue::Text(value) => Ok(json!({"kind": "text", "value": value})),
        RuntimeValue::Tuple(values) => Ok(json!({
            "kind": "tuple",
            "elements": values.iter().map(|value| project_value(value, adapter)).collect::<Result<Vec<_>, _>>()?,
        })),
        RuntimeValue::Array(values) => Ok(json!({
            "kind": "array",
            "element_type": values.first().map(runtime_type_name).transpose()?.unwrap_or(Value::Null),
            "elements": values.iter().map(|value| project_value(value, adapter)).collect::<Result<Vec<_>, _>>()?,
        })),
        RuntimeValue::Record { definition, fields } => Ok(json!({
            "kind": "record",
            "definition": adapter.name(definition)?,
            "fields": fields.iter().map(|value| project_value(value, adapter)).collect::<Result<Vec<_>, _>>()?,
        })),
        RuntimeValue::Variant {
            definition,
            variant_ordinal,
            payload,
        } => Ok(json!({
            "kind": "variant",
            "definition": adapter.name(definition)?,
            "ordinal": variant_ordinal,
            "payload": payload.as_ref().map(|value| project_value(value, adapter)).transpose()?,
        })),
        RuntimeValue::LogicalBox {
            allocation_ordinal,
            value,
        } => Ok(json!({
            "kind": "box",
            "allocation_ordinal": allocation_ordinal,
            "value": project_value(value, adapter)?,
        })),
    }
}

fn width_name(width: IntegerWidth, signed: bool) -> &'static str {
    match width {
        IntegerWidth::W8 if signed => "i8",
        IntegerWidth::W8 => "u8",
        IntegerWidth::W16 if signed => "i16",
        IntegerWidth::W16 => "u16",
        IntegerWidth::W32 if signed => "i32",
        IntegerWidth::W32 => "u32",
        IntegerWidth::W64 if signed => "i64",
        IntegerWidth::W64 => "u64",
        IntegerWidth::W128 if signed => "i128",
        IntegerWidth::W128 => "u128",
        IntegerWidth::Pointer32 => "usize32",
        IntegerWidth::Pointer64 => "usize64",
    }
}

fn runtime_type_name(value: &RuntimeValue) -> Result<Value, String> {
    Ok(match value {
        RuntimeValue::Unit => json!("unit"),
        RuntimeValue::Bool(_) => json!("bool"),
        RuntimeValue::Character(_) => json!("char"),
        RuntimeValue::Signed { width, .. } => json!(width_name(*width, true)),
        RuntimeValue::Unsigned { width, .. } => json!(match width {
            IntegerWidth::Pointer32 | IntegerWidth::Pointer64 => "usize",
            _ => width_name(*width, false),
        }),
        RuntimeValue::Float32(_) => json!("f32"),
        RuntimeValue::Float64(_) => json!("f64"),
        RuntimeValue::Text(_) => json!("text"),
        _ => return Err("nested aggregate element type is not projected".into()),
    })
}

fn panic_payload(payload: &PanicPayload) -> Value {
    match payload {
        PanicPayload::Explicit(message) => Value::String(format!("Explicit:{message}")),
        PanicPayload::ContractViolation { phase, ordinal } => json!({"ContractViolation": {
            "phase": format!("{phase:?}").to_lowercase(),
            "ordinal": ordinal,
        }}),
        other => Value::String(format!("{other:?}")),
    }
}

fn limit_name(limit: EvaluationLimit) -> String {
    format!("{limit:?}")
}

fn invalid_name(invalid: &InvalidInput) -> String {
    format!("{invalid:?}")
}

#[cfg(test)]
mod projection_tests {
    use super::*;

    #[test]
    fn projection_rejects_inconsistent_headers_without_rejecting_valid_stops() {
        let adapter = Adapter::new(&[]).unwrap();
        let returned = Some(Outcome::Return(RuntimeValue::Bool(true)));
        let limit = Some(EvaluationLimit::Transitions);
        let invalid = Some(InvalidInput::TypeMismatch);
        let cases = [
            (true, returned.clone(), None, None, Some("complete")),
            (false, None, limit, None, Some("incomplete")),
            (false, None, None, invalid.clone(), Some("invalid")),
            (false, returned.clone(), None, None, None),
            (true, None, None, None, None),
            (false, None, None, None, None),
            (false, returned.clone(), limit, None, None),
            (true, returned, limit, None, None),
            (false, None, limit, invalid, None),
        ];
        for (complete, outcome, limit, invalid, expected_status) in cases {
            let observation =
                SemanticObservation::new(complete, outcome, limit, invalid, [], [], []);
            let result = project("header-control", &observation, &adapter);
            match expected_status {
                Some(status) => assert_eq!(result.unwrap()["status"], status),
                None => assert!(
                    result.is_err(),
                    "inconsistent observation was projected: {observation:?}"
                ),
            }
        }
    }
}
