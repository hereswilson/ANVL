#![forbid(unsafe_code)]

mod pipeline;
pub use pipeline::{Compilation, compile_source};

use std::collections::BTreeMap;

use anvl_resolve::{DeclarationKind, ModuleInput, ResolvedGraph, Symbol};
use anvl_runtime::{
    BinaryOperator, BinderId, CallArgument, DefinitionIndex, EXECUTABLE_GRAPH_SCHEMA,
    ExecutableDefinition, ExecutableGraph, ExecutableGraphBuilder, ExecutableNodeFacts, GraphError,
    IntegerWidth, NodeIndex, Parameter, ParameterMode as RuntimeParameterMode, RuntimeValue,
    SemanticOp, TargetPointerWidth,
};
use anvl_semantic::{AccessTransition, BuildGraph, DigestDescriptor, ValueCategory};
use anvl_spec::{SyntaxKind, TokenKind};
use anvl_syntax::{LeafKind, NodeKind, SyntaxElement, SyntaxNode};
use anvl_type::{
    CanonicalType, CheckedBinderDescriptor, CheckedGraph, CheckedScalarLiteral, Effect,
    ParameterMode, PrimitiveType, source_expression_id,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ElaborationLimits {
    max_definitions: usize,
    max_nodes: usize,
    max_depth: usize,
}

impl ElaborationLimits {
    pub const fn new(max_definitions: usize, max_nodes: usize, max_depth: usize) -> Self {
        Self {
            max_definitions,
            max_nodes,
            max_depth,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ElaborationError {
    InvalidInput,
    Unsupported(&'static str),
    MissingFact(&'static str),
    LimitExceeded(&'static str),
    InvalidGraph(GraphError),
}

impl From<GraphError> for ElaborationError {
    fn from(value: GraphError) -> Self {
        Self::InvalidGraph(value)
    }
}

pub fn elaborate_checked_module(
    input: ModuleInput<'_>,
    resolved: &ResolvedGraph,
    checked: &CheckedGraph,
    semantic: &BuildGraph,
    entry_symbol: &str,
    target: TargetPointerWidth,
    limits: ElaborationLimits,
) -> Result<ExecutableGraph, ElaborationError> {
    if limits.max_definitions == 0 || limits.max_nodes == 0 || limits.max_depth == 0 {
        return Err(ElaborationError::InvalidInput);
    }
    if !input.parsed.is_build_accepted()
        || !resolved.is_build_accepted()
        || !checked.is_build_accepted()
        || !checked.matches_source(input)
        || !semantic.is_elaborated()
        || resolved.modules().len() != 1
    {
        return Err(ElaborationError::InvalidInput);
    }
    let module = &resolved.modules()[0];
    if module.package_id() != input.package_id
        || module.module_path() != input.module_path
        || !module.bindings().is_empty()
        || module
            .symbols()
            .iter()
            .any(|symbol| symbol.kind() != DeclarationKind::Fn)
    {
        return Err(ElaborationError::Unsupported("module_shape"));
    }
    let mut functions = module.symbols().iter().collect::<Vec<_>>();
    functions.sort_by_key(|symbol| symbol.span().start);
    if functions.is_empty() || functions.len() > limits.max_definitions {
        return Err(ElaborationError::LimitExceeded("definitions"));
    }
    let nodes = function_nodes(&input.parsed.root());
    let functions = functions
        .into_iter()
        .map(|symbol| {
            let node = nodes
                .iter()
                .find(|node| {
                    let range = node.text_range();
                    range.start <= symbol.span().start && symbol.span().start < range.end
                })
                .cloned()
                .ok_or(ElaborationError::InvalidInput)?;
            Ok::<_, ElaborationError>((symbol, node))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let indexes = functions
        .iter()
        .enumerate()
        .map(|(index, (symbol, _))| {
            Ok::<_, ElaborationError>((
                Box::<str>::from(symbol.id()),
                DefinitionIndex::new(
                    u32::try_from(index)
                        .map_err(|_| ElaborationError::LimitExceeded("definitions"))?,
                ),
            ))
        })
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    let entry = indexes
        .get(entry_symbol)
        .copied()
        .ok_or(ElaborationError::InvalidInput)?;
    let mut preflight_nodes = 0;
    for (symbol, node) in &functions {
        preflight_nodes += preflight_function(
            input.module_path,
            symbol,
            node,
            checked,
            semantic,
            &indexes,
            ElaborationLimits {
                max_nodes: limits.max_nodes - preflight_nodes,
                ..limits
            },
        )?;
    }

    let mut builder =
        ExecutableGraphBuilder::new(EXECUTABLE_GRAPH_SCHEMA).target_pointer_width(target);
    let mut definitions = Vec::with_capacity(functions.len());
    let mut total_nodes = 0_usize;
    for (symbol, node) in functions {
        let owner = semantic
            .subject(symbol.id())
            .ok_or(ElaborationError::MissingFact("definition_subject"))?
            .clone();
        let mut lowerer = Lowerer {
            module_path: input.module_path,
            checked,
            semantic,
            indexes: &indexes,
            builder: Some(&mut builder),
            owner: owner.clone(),
            ordinal: 0,
            max_nodes: limits.max_nodes - total_nodes,
            max_depth: limits.max_depth,
        };
        let body = lowerer.lower_block(
            &child(&node, SyntaxKind::Block).ok_or(ElaborationError::InvalidInput)?,
            1,
        )?;
        total_nodes += lowerer.ordinal as usize;
        let CanonicalType::Function {
            parameters: typed_parameters,
            ..
        } = checked
            .declaration(symbol.id())
            .and_then(|declaration| declaration.ty())
            .ok_or(ElaborationError::MissingFact("function_type"))?
        else {
            return Err(ElaborationError::Unsupported("function_type"));
        };
        let parameters = parameters(&node)
            .into_iter()
            .enumerate()
            .map(|(ordinal, parameter)| {
                let descriptor = checked
                    .lowering_facts()
                    .binder(&source_expression_id(input.module_path, &parameter))
                    .ok_or(ElaborationError::MissingFact("parameter_binder"))?;
                Ok(Parameter::new(
                    binder(descriptor, semantic)?,
                    runtime_parameter_mode(typed_parameters[ordinal].mode)?,
                ))
            })
            .collect::<Result<Vec<_>, ElaborationError>>()?;
        definitions.push(ExecutableDefinition::new(owner, parameters, body.index));
    }
    for (expected, definition) in definitions.into_iter().enumerate() {
        let actual = builder.add_definition(definition)?;
        if actual != DefinitionIndex::new(expected as u32) {
            return Err(ElaborationError::InvalidInput);
        }
    }
    Ok(builder.finish(entry)?)
}

fn preflight_function(
    module_path: &str,
    symbol: &Symbol,
    node: &SyntaxNode,
    checked: &CheckedGraph,
    semantic: &BuildGraph,
    indexes: &BTreeMap<Box<str>, DefinitionIndex>,
    limits: ElaborationLimits,
) -> Result<usize, ElaborationError> {
    if symbol.generic_arity() != 0
        || descendants(node)
            .iter()
            .any(|node| syntax_kind(node) == Some(SyntaxKind::ContractClause))
    {
        return Err(ElaborationError::Unsupported("generic_or_contract"));
    }
    let CanonicalType::Function {
        parameters: types,
        result,
        effects,
    } = checked
        .declaration(symbol.id())
        .and_then(|declaration| declaration.ty())
        .ok_or(ElaborationError::MissingFact("function_type"))?
    else {
        return Err(ElaborationError::Unsupported("function_type"));
    };
    if types.len() != parameters(node).len()
        || types.iter().any(|parameter| {
            runtime_parameter_mode(parameter.mode).is_err() || !scalar(&parameter.ty)
        })
        || !scalar(result)
        || effects.iter().any(|effect| *effect != Effect::Panic)
    {
        return Err(ElaborationError::Unsupported("signature"));
    }
    for (ordinal, parameter) in parameters(node).into_iter().enumerate() {
        let descriptor = checked
            .lowering_facts()
            .binder(&source_expression_id(module_path, &parameter))
            .ok_or(ElaborationError::MissingFact("parameter_binder"))?;
        if descriptor.owner_symbol() != symbol.id()
            || descriptor.scope_ordinal() != 0
            || descriptor.binder_ordinal() != ordinal as u32
        {
            return Err(ElaborationError::InvalidInput);
        }
    }
    let owner = semantic
        .subject(symbol.id())
        .ok_or(ElaborationError::MissingFact("definition_subject"))?
        .clone();
    let mut lowerer = Lowerer {
        module_path,
        checked,
        semantic,
        indexes,
        builder: None,
        owner,
        ordinal: 0,
        max_nodes: limits.max_nodes,
        max_depth: limits.max_depth,
    };
    lowerer.lower_block(
        &child(node, SyntaxKind::Block).ok_or(ElaborationError::InvalidInput)?,
        1,
    )?;
    Ok(lowerer.ordinal as usize)
}

struct Lowered {
    index: NodeIndex,
    ty: CanonicalType,
    effects: Box<[Effect]>,
}

struct Lowerer<'a> {
    module_path: &'a str,
    checked: &'a CheckedGraph,
    semantic: &'a BuildGraph,
    indexes: &'a BTreeMap<Box<str>, DefinitionIndex>,
    builder: Option<&'a mut ExecutableGraphBuilder>,
    owner: DigestDescriptor,
    ordinal: u32,
    max_nodes: usize,
    max_depth: usize,
}

impl Lowerer<'_> {
    fn lower_block(
        &mut self,
        block: &SyntaxNode,
        depth: usize,
    ) -> Result<Lowered, ElaborationError> {
        if depth > self.max_depth {
            return Err(ElaborationError::LimitExceeded("depth"));
        }
        let mut bindings = Vec::new();
        let mut tail = None;
        for node in block.children() {
            if syntax_kind(&node) == Some(SyntaxKind::Statement) {
                let binding_node = node
                    .children()
                    .next()
                    .ok_or(ElaborationError::InvalidInput)?;
                if syntax_kind(&binding_node) == Some(SyntaxKind::ExpressionStatement) {
                    let value = self.lower_expression(
                        &child(&binding_node, SyntaxKind::Expression)
                            .ok_or(ElaborationError::InvalidInput)?,
                        depth + 1,
                    )?;
                    bindings.push((None, value));
                    continue;
                }
                if syntax_kind(&binding_node) == Some(SyntaxKind::AssignmentStatement) {
                    let descriptor = self
                        .checked
                        .lowering_facts()
                        .assignment_target(&source_expression_id(self.module_path, &binding_node))
                        .ok_or(ElaborationError::Unsupported("assignment_place"))?;
                    let target = binder(descriptor, self.semantic)?;
                    if target.owner() != &self.owner {
                        return Err(ElaborationError::InvalidInput);
                    }
                    let value = self.lower_expression(
                        &child(&binding_node, SyntaxKind::Expression)
                            .ok_or(ElaborationError::InvalidInput)?,
                        depth + 1,
                    )?;
                    if !scalar(&value.ty) {
                        return Err(ElaborationError::Unsupported("assignment_type"));
                    }
                    let assignment = self.emit(
                        CanonicalType::Primitive(PrimitiveType::Unit),
                        value.effects,
                        AccessTransition::Assign,
                        SemanticOp::LocalWrite {
                            binder: target,
                            value: value.index,
                        },
                    )?;
                    bindings.push((None, assignment));
                    continue;
                }
                if !matches!(
                    syntax_kind(&binding_node),
                    Some(SyntaxKind::LetStatement | SyntaxKind::VarStatement)
                ) {
                    return Err(ElaborationError::Unsupported("statement"));
                }
                let pattern = child(&binding_node, SyntaxKind::Pattern)
                    .ok_or(ElaborationError::Unsupported("pattern"))?;
                if child(&pattern, SyntaxKind::Identifier).is_none() {
                    return Err(ElaborationError::Unsupported("pattern"));
                }
                let descriptor = self
                    .checked
                    .lowering_facts()
                    .binder(&source_expression_id(self.module_path, &binding_node))
                    .ok_or(ElaborationError::MissingFact("local_binder"))?;
                let initializer = self.lower_expression(
                    &child(&binding_node, SyntaxKind::Expression)
                        .ok_or(ElaborationError::InvalidInput)?,
                    depth + 1,
                )?;
                let binder = binder(descriptor, self.semantic)?;
                if binder.owner() != &self.owner {
                    return Err(ElaborationError::InvalidInput);
                }
                bindings.push((Some(binder), initializer));
            } else if syntax_kind(&node) == Some(SyntaxKind::Expression) {
                if tail.is_some() {
                    return Err(ElaborationError::Unsupported("block_item"));
                }
                tail = Some(node);
            } else {
                return Err(ElaborationError::Unsupported("block_item"));
            }
        }
        let mut body = self.lower_expression(
            &tail.ok_or(ElaborationError::Unsupported("empty_block"))?,
            depth + 1,
        )?;
        for (binder, initializer) in bindings.into_iter().rev() {
            let effects = merge_effects(&initializer.effects, &body.effects);
            let ty = body.ty.clone();
            let (access, operation) = match binder {
                Some(binder) => (
                    AccessTransition::Initialize,
                    SemanticOp::Let {
                        binder,
                        initializer: initializer.index,
                        body: body.index,
                        affine: false,
                    },
                ),
                None => (
                    AccessTransition::None,
                    SemanticOp::Block {
                        statements: Box::new([initializer.index]),
                        tail: Some(body.index),
                    },
                ),
            };
            body = self.emit(ty, effects, access, operation)?;
        }
        Ok(body)
    }

    fn lower_expression(
        &mut self,
        node: &SyntaxNode,
        depth: usize,
    ) -> Result<Lowered, ElaborationError> {
        if depth > self.max_depth {
            return Err(ElaborationError::LimitExceeded("depth"));
        }
        let id = source_expression_id(self.module_path, node);
        let kind = syntax_kind(node).ok_or(ElaborationError::InvalidInput)?;
        match kind {
            SyntaxKind::IntegerLiteral => {
                let CheckedScalarLiteral::U8(value) = self
                    .checked
                    .lowering_facts()
                    .literal(&id)
                    .ok_or(ElaborationError::MissingFact("u8_literal"))?
                else {
                    return Err(ElaborationError::MissingFact("u8_literal"));
                };
                self.emit_checked(
                    node,
                    AccessTransition::None,
                    SemanticOp::Literal(RuntimeValue::Unsigned {
                        width: IntegerWidth::W8,
                        value: u128::from(value),
                    }),
                )
            }
            SyntaxKind::Literal if bool_token(node).is_some() => {
                let CheckedScalarLiteral::Bool(value) = self
                    .checked
                    .lowering_facts()
                    .literal(&id)
                    .ok_or(ElaborationError::MissingFact("bool_literal"))?
                else {
                    return Err(ElaborationError::MissingFact("bool_literal"));
                };
                self.emit_checked(
                    node,
                    AccessTransition::None,
                    SemanticOp::Literal(RuntimeValue::Bool(value)),
                )
            }
            SyntaxKind::PathPrimary => {
                let descriptor = self
                    .checked
                    .lowering_facts()
                    .local_read(&id)
                    .ok_or(ElaborationError::MissingFact("local_read"))?;
                let binder = binder(descriptor, self.semantic)?;
                if binder.owner() != &self.owner {
                    return Err(ElaborationError::InvalidInput);
                }
                self.emit_checked(
                    node,
                    AccessTransition::Read,
                    SemanticOp::LocalRead { binder },
                )
            }
            SyntaxKind::Additive | SyntaxKind::Multiplicative => {
                let operands = node.children().collect::<Vec<_>>();
                let operators = binary_operators(node, kind)?;
                if operators.is_empty() {
                    return self.lower_single(node, depth);
                }
                if operands.len() != operators.len() + 1
                    || !operators.iter().all(|(_, spelling)| {
                        self.checked.operators().iter().any(|operator| {
                            operator.expression() == id && operator.symbol() == *spelling
                        })
                    })
                {
                    return Err(ElaborationError::MissingFact("typed_operator"));
                }
                let mut current = self.lower_expression(&operands[0], depth + 1)?;
                for ((operator, _), right) in operators.into_iter().zip(&operands[1..]) {
                    let right = self.lower_expression(right, depth + 1)?;
                    current = self.emit_checked(
                        node,
                        AccessTransition::None,
                        SemanticOp::Binary {
                            operator,
                            left: current.index,
                            right: right.index,
                        },
                    )?;
                }
                Ok(current)
            }
            SyntaxKind::Postfix if child(node, SyntaxKind::CallSuffix).is_some() => {
                let suffixes = node
                    .children()
                    .filter(|child| syntax_kind(child) == Some(SyntaxKind::CallSuffix))
                    .collect::<Vec<_>>();
                if suffixes.len() != 1 {
                    return Err(ElaborationError::Unsupported("postfix"));
                }
                let suffix = &suffixes[0];
                let target = self
                    .checked
                    .lowering_facts()
                    .direct_call(&id)
                    .ok_or(ElaborationError::MissingFact("direct_call"))?;
                let definition = *self
                    .indexes
                    .get(target)
                    .ok_or(ElaborationError::MissingFact("call_target"))?;
                if self.semantic.subject(target).is_none() {
                    return Err(ElaborationError::MissingFact("call_target"));
                }
                let CanonicalType::Function { parameters, .. } = self
                    .checked
                    .declaration(target)
                    .and_then(|declaration| declaration.ty())
                    .ok_or(ElaborationError::MissingFact("call_signature"))?
                else {
                    return Err(ElaborationError::Unsupported("call_signature"));
                };
                let argument_nodes = arguments(suffix);
                if argument_nodes.len() != parameters.len() {
                    return Err(ElaborationError::InvalidInput);
                }
                let arguments = argument_nodes
                    .into_iter()
                    .zip(parameters)
                    .map(|(argument, parameter)| {
                        let mode = runtime_parameter_mode(parameter.mode)?;
                        let value = self.lower_expression(&argument, depth + 1)?;
                        // Read arguments carry values, not copyback places. The
                        // checked source has already enforced whole-call access.
                        let place = if mode == RuntimeParameterMode::Inout {
                            Some(binder(
                                self.root_read(&argument)
                                    .ok_or(ElaborationError::Unsupported("inout_place"))?,
                                self.semantic,
                            )?)
                        } else {
                            None
                        };
                        Ok::<_, ElaborationError>(CallArgument::new(value.index, mode, place))
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                self.emit_checked(
                    node,
                    AccessTransition::None,
                    SemanticOp::Call {
                        definition,
                        arguments: arguments.into_boxed_slice(),
                    },
                )
            }
            SyntaxKind::IfExpression => {
                let blocks = children(node, SyntaxKind::Block);
                if blocks.len() != 2 || child(node, SyntaxKind::IfExpression).is_some() {
                    return Err(ElaborationError::Unsupported("if_shape"));
                }
                let condition = self.lower_expression(
                    &child(node, SyntaxKind::Expression).ok_or(ElaborationError::InvalidInput)?,
                    depth + 1,
                )?;
                let then_node = self.lower_block(&blocks[0], depth + 1)?;
                let else_node = self.lower_block(&blocks[1], depth + 1)?;
                self.emit_checked(
                    node,
                    AccessTransition::None,
                    SemanticOp::If {
                        condition: condition.index,
                        then_node: then_node.index,
                        else_node: else_node.index,
                    },
                )
            }
            SyntaxKind::Expression
            | SyntaxKind::LogicalOr
            | SyntaxKind::LogicalAnd
            | SyntaxKind::Equality
            | SyntaxKind::Comparison
            | SyntaxKind::BitOr
            | SyntaxKind::BitXor
            | SyntaxKind::BitAnd
            | SyntaxKind::Shift
            | SyntaxKind::Unary
            | SyntaxKind::Postfix
            | SyntaxKind::Primary
            | SyntaxKind::Literal => self.lower_single(node, depth),
            SyntaxKind::TupleOrGroup => {
                if node
                    .tokens()
                    .any(|token| token.leaf_kind() == LeafKind::Token(TokenKind::Comma))
                {
                    return Err(ElaborationError::Unsupported("tuple"));
                }
                self.lower_single(node, depth)
            }
            _ => Err(ElaborationError::Unsupported(kind.as_str())),
        }
    }

    fn lower_single(
        &mut self,
        node: &SyntaxNode,
        depth: usize,
    ) -> Result<Lowered, ElaborationError> {
        if node
            .children_with_tokens()
            .filter_map(SyntaxElement::into_token)
            .any(|token| {
                matches!(
                    token.leaf_kind(),
                    LeafKind::Token(
                        TokenKind::LogicalOr
                            | TokenKind::LogicalAnd
                            | TokenKind::EqualEqual
                            | TokenKind::BangEqual
                            | TokenKind::Less
                            | TokenKind::LessEqual
                            | TokenKind::Greater
                            | TokenKind::GreaterEqual
                            | TokenKind::Pipe
                            | TokenKind::Caret
                            | TokenKind::Ampersand
                            | TokenKind::ShiftLeft
                            | TokenKind::ShiftRight
                            | TokenKind::Plus
                            | TokenKind::Minus
                            | TokenKind::Star
                            | TokenKind::Slash
                            | TokenKind::Percent
                            | TokenKind::Bang
                            | TokenKind::Tilde
                    )
                )
            })
        {
            return Err(ElaborationError::Unsupported("operator"));
        }
        let children = node.children().collect::<Vec<_>>();
        if children.len() != 1 {
            return Err(ElaborationError::Unsupported("expression_shape"));
        }
        self.lower_expression(&children[0], depth + 1)
    }

    fn root_read(&self, node: &SyntaxNode) -> Option<&CheckedBinderDescriptor> {
        // Only transparent expression wrappers ending in one checked root read.
        // Ordinary lowering already rejects unsupported operators and projections.
        let mut current = node.clone();
        loop {
            if syntax_kind(&current) == Some(SyntaxKind::PathPrimary) {
                return self
                    .checked
                    .lowering_facts()
                    .local_read(&source_expression_id(self.module_path, &current));
            }
            let mut children = current.children();
            let next = children.next()?;
            if children.next().is_some() {
                return None;
            }
            drop(children);
            current = next;
        }
    }

    fn emit_checked(
        &mut self,
        source: &SyntaxNode,
        access: AccessTransition,
        operation: SemanticOp,
    ) -> Result<Lowered, ElaborationError> {
        let expression = self
            .checked
            .expression(&source_expression_id(self.module_path, source))
            .ok_or(ElaborationError::MissingFact("expression"))?;
        self.emit(
            expression.ty().clone(),
            expression.effects().into(),
            access,
            operation,
        )
    }

    fn emit(
        &mut self,
        ty: CanonicalType,
        effects: Box<[Effect]>,
        access: AccessTransition,
        operation: SemanticOp,
    ) -> Result<Lowered, ElaborationError> {
        if self.ordinal as usize >= self.max_nodes {
            return Err(ElaborationError::LimitExceeded("nodes"));
        }
        let provenance = self.ordinal;
        let index = match self.builder.as_deref_mut() {
            Some(builder) => builder.add_typed_node(
                self.owner.clone(),
                ExecutableNodeFacts::new(
                    ty.clone(),
                    effects.iter().copied(),
                    ValueCategory::Value,
                    access,
                    provenance,
                ),
                operation,
            )?,
            None => NodeIndex::new(provenance),
        };
        self.ordinal += 1;
        Ok(Lowered { index, ty, effects })
    }
}

fn syntax_kind(node: &SyntaxNode) -> Option<SyntaxKind> {
    match node.kind() {
        NodeKind::Syntax(kind) => Some(kind),
        NodeKind::Error => None,
    }
}

fn child(node: &SyntaxNode, kind: SyntaxKind) -> Option<SyntaxNode> {
    node.children()
        .find(|child| syntax_kind(child) == Some(kind))
}

fn children(node: &SyntaxNode, kind: SyntaxKind) -> Vec<SyntaxNode> {
    node.children()
        .filter(|child| syntax_kind(child) == Some(kind))
        .collect()
}

fn descendants(node: &SyntaxNode) -> Vec<SyntaxNode> {
    let mut output = Vec::new();
    let mut pending = node.children().collect::<Vec<_>>();
    while let Some(node) = pending.pop() {
        pending.extend(node.children());
        output.push(node);
    }
    output
}

fn function_nodes(root: &SyntaxNode) -> Vec<SyntaxNode> {
    descendants(root)
        .into_iter()
        .filter(|node| syntax_kind(node) == Some(SyntaxKind::FunctionDecl))
        .collect()
}

fn parameters(node: &SyntaxNode) -> Vec<SyntaxNode> {
    child(node, SyntaxKind::ParameterList)
        .map(|list| children(&list, SyntaxKind::Parameter))
        .unwrap_or_default()
}

fn arguments(suffix: &SyntaxNode) -> Vec<SyntaxNode> {
    child(suffix, SyntaxKind::ArgumentList)
        .map(|list| {
            children(&list, SyntaxKind::Argument)
                .into_iter()
                .filter_map(|argument| child(&argument, SyntaxKind::Expression))
                .collect()
        })
        .unwrap_or_default()
}

fn bool_token(node: &SyntaxNode) -> Option<bool> {
    node.tokens().find_map(|token| match token.leaf_kind() {
        LeafKind::Token(TokenKind::KwTrue) => Some(true),
        LeafKind::Token(TokenKind::KwFalse) => Some(false),
        _ => None,
    })
}

fn binary_operators(
    node: &SyntaxNode,
    kind: SyntaxKind,
) -> Result<Vec<(BinaryOperator, &'static str)>, ElaborationError> {
    node.children_with_tokens()
        .filter_map(SyntaxElement::into_token)
        .filter_map(|token| match token.leaf_kind() {
            LeafKind::Trivia(_) => None,
            LeafKind::Token(token) => Some(match (kind, token) {
                (SyntaxKind::Additive, TokenKind::Plus) => Ok((BinaryOperator::Add, "+")),
                (SyntaxKind::Additive, TokenKind::Minus) => Ok((BinaryOperator::Subtract, "-")),
                (SyntaxKind::Multiplicative, TokenKind::Star) => {
                    Ok((BinaryOperator::Multiply, "*"))
                }
                (SyntaxKind::Multiplicative, TokenKind::Slash) => Ok((BinaryOperator::Divide, "/")),
                (SyntaxKind::Multiplicative, TokenKind::Percent) => {
                    Ok((BinaryOperator::Remainder, "%"))
                }
                _ => Err(ElaborationError::Unsupported("operator")),
            }),
            LeafKind::Missing(_) | LeafKind::Skipped(_) => {
                Some(Err(ElaborationError::InvalidInput))
            }
        })
        .collect()
}

fn binder(
    descriptor: &CheckedBinderDescriptor,
    semantic: &BuildGraph,
) -> Result<BinderId, ElaborationError> {
    let owner = semantic
        .subject(descriptor.owner_symbol())
        .ok_or(ElaborationError::MissingFact("binder_owner"))?
        .clone();
    Ok(BinderId::new(
        owner,
        descriptor.scope_ordinal(),
        descriptor.binder_ordinal(),
    ))
}

fn scalar(ty: &CanonicalType) -> bool {
    matches!(
        ty,
        CanonicalType::Primitive(PrimitiveType::U8 | PrimitiveType::Bool)
    )
}

fn runtime_parameter_mode(mode: ParameterMode) -> Result<RuntimeParameterMode, ElaborationError> {
    match mode {
        ParameterMode::Read => Ok(RuntimeParameterMode::Read),
        ParameterMode::Write => Ok(RuntimeParameterMode::Inout),
        _ => Err(ElaborationError::Unsupported("parameter_mode")),
    }
}

fn merge_effects(left: &[Effect], right: &[Effect]) -> Box<[Effect]> {
    let mut effects = left.iter().chain(right).copied().collect::<Vec<_>>();
    effects.sort();
    effects.dedup();
    effects.into_boxed_slice()
}
