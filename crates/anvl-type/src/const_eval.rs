use super::*;

#[derive(Clone)]
struct ConstFieldDefinition {
    name: Option<Box<str>>,
    ty: TypeTemplate,
}

#[derive(Clone)]
struct ConstVariantDefinition {
    name: Box<str>,
    fields: Box<[ConstFieldDefinition]>,
}

#[derive(Clone)]
enum ConstNominalShape {
    Record(Box<[ConstFieldDefinition]>),
    Variants(Box<[ConstVariantDefinition]>),
}

#[derive(Clone)]
struct ConstNominalDefinition {
    generic_arity: usize,
    excluded: bool,
    shape: ConstNominalShape,
}

#[derive(Clone)]
struct ConstExpr {
    ty: CanonicalType,
    expression: Box<str>,
    kind: ConstExprKind,
}

#[derive(Clone)]
enum ConstExprKind {
    Literal(ConstValue),
    Reference(Box<str>),
    Tuple(Box<[ConstExpr]>),
    Array(Box<[ConstExpr]>),
    ArrayRepeat {
        seed: Box<ConstExpr>,
        length: u64,
    },
    Record {
        symbol: Box<str>,
        fields: Box<[(Box<str>, ConstExpr)]>,
    },
    Variant {
        symbol: Box<str>,
        name: Box<str>,
        fields: Box<[(Option<Box<str>>, ConstExpr)]>,
    },
    Operator {
        operator: TypedOperator,
        operands: Box<[ConstExpr]>,
    },
    Conversion {
        target: PrimitiveType,
        policy: ConversionPolicy,
        operand: Box<ConstExpr>,
    },
}

struct ConstEntry {
    ty: CanonicalType,
    expression: Option<ConstExpr>,
    dependencies: BTreeSet<Box<str>>,
}

#[derive(Default)]
struct ConstModuleEnvironment {
    constants: BTreeMap<Box<str>, (Box<str>, CanonicalType)>,
}

struct ConstState {
    config: ConstConfig,
    metrics: ConstMetrics,
    exhausted: bool,
}

impl ConstState {
    fn new(config: ConstConfig) -> Self {
        Self {
            config,
            metrics: ConstMetrics::default(),
            exhausted: false,
        }
    }

    fn observe_depth(
        &mut self,
        depth: usize,
        expression: &(impl ExpressionSubject + ?Sized),
        checker: &mut TypeChecker,
    ) -> bool {
        self.metrics.maximum_expression_depth = self.metrics.maximum_expression_depth.max(depth);
        if depth > self.config.max_expression_depth {
            self.exhaust(
                ConstLimit::ExpressionDepth,
                self.config.max_expression_depth,
                depth,
                expression,
                checker,
            );
            false
        } else {
            !self.exhausted
        }
    }

    fn charge(
        &mut self,
        resource: ConstLimit,
        amount: usize,
        expression: &(impl ExpressionSubject + ?Sized),
        checker: &mut TypeChecker,
    ) -> bool {
        if self.exhausted {
            return false;
        }
        let (counter, limit) = match resource {
            ConstLimit::OperationSteps => (
                &mut self.metrics.operation_steps,
                self.config.max_operation_steps,
            ),
            ConstLimit::DependencyEdges => (
                &mut self.metrics.dependency_edges,
                self.config.max_dependency_edges,
            ),
            ConstLimit::MaterializedValueNodes => (
                &mut self.metrics.materialized_value_nodes,
                self.config.max_materialized_value_nodes,
            ),
            ConstLimit::CausalPathEntries => (
                &mut self.metrics.causal_path_entries,
                self.config.max_causal_path_entries,
            ),
            ConstLimit::ExpressionDepth => unreachable!("depth uses observe_depth"),
        };
        let Some(attempted) = counter.checked_add(amount) else {
            // Overflow facts use MAX as a lower bound, not an exact attempted total.
            self.exhaust(resource, limit, usize::MAX, expression, checker);
            return false;
        };
        if attempted > limit {
            self.exhaust(resource, limit, attempted, expression, checker);
            false
        } else {
            *counter = attempted;
            true
        }
    }

    fn exhaust(
        &mut self,
        resource: ConstLimit,
        limit: usize,
        attempted: usize,
        expression: &(impl ExpressionSubject + ?Sized),
        checker: &mut TypeChecker,
    ) {
        if self.exhausted {
            return;
        }
        self.exhausted = true;
        checker.emit_constant(
            "K6104",
            expression,
            ConstantDiagnosticDetail::Limit(ConstantLimitFact {
                resource,
                limit,
                attempted,
            }),
        );
    }

    fn value(
        &mut self,
        value: ConstValue,
        expression: &(impl ExpressionSubject + ?Sized),
        checker: &mut TypeChecker,
    ) -> Result<Arc<ConstValue>, EvalError> {
        if self.charge(ConstLimit::MaterializedValueNodes, 1, expression, checker) {
            Ok(Arc::new(value))
        } else {
            Err(EvalError::Limit)
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn check_constants(
    resolved: &ResolvedGraph,
    declaration_nodes: &DeclarationNodes,
    aliases: &BTreeMap<Box<str>, AliasDefinition>,
    values_by_id: &BTreeMap<Box<str>, CanonicalType>,
    equality_definitions: &[EqualityDefinition],
    definitions: &[pattern::Definition],
    type_limits: TypeLimits,
    config: ConstConfig,
    checker: &mut TypeChecker,
) -> (Box<[CheckedConstant]>, ConstMetrics) {
    let nominals = match collect_nominals(
        resolved,
        declaration_nodes,
        aliases,
        type_limits.max_type_depth,
    ) {
        Ok(nominals) => nominals,
        Err(_) => return (Box::new([]), ConstMetrics::default()),
    };
    let mut state = ConstState::new(config);
    let mut entries = BTreeMap::<Box<str>, ConstEntry>::new();

    for module in resolved.modules() {
        let Some(declarations) =
            declaration_nodes.get(&(module.package_id().into(), module.module_path().into()))
        else {
            continue;
        };
        let environment = const_environment(module, values_by_id);
        for declaration in declarations
            .values()
            .filter(|node| syntax_kind(node) == Some(SyntaxKind::ConstDecl))
        {
            let Some(name) = declaration_name(declaration) else {
                continue;
            };
            let Some(symbol) = module
                .symbol(&name)
                .filter(|symbol| symbol.kind() == DeclarationKind::Const)
            else {
                continue;
            };
            let Some(ty) = values_by_id.get(symbol.id()).cloned() else {
                continue;
            };
            let expression_id = expression_id(module, declaration);
            let previous = checker.current_declaration.replace(symbol.id().into());
            let mut dependencies = BTreeSet::new();
            let source_expression = child(declaration, SyntaxKind::Expression);
            if let Some(source_expression) = &source_expression {
                collect_dependencies(source_expression, &environment, &mut dependencies);
            }
            for _ in 0..dependencies.len() {
                if !state.charge(ConstLimit::DependencyEdges, 1, &expression_id, checker) {
                    break;
                }
            }
            let expression = if !copy_safe(
                &ty,
                &nominals,
                &mut BTreeSet::new(),
                1,
                type_limits.max_type_depth,
            ) {
                checker.emit_constant(
                    "K6101",
                    &expression_id,
                    ConstantDiagnosticDetail::Failure("non_copy_constant_storage".into()),
                );
                None
            } else {
                source_expression.and_then(|node| {
                    ConstBuilder {
                        module,
                        environment: &environment,
                        aliases,
                        nominals: &nominals,
                        equality_definitions,
                        definitions,
                        state: &mut state,
                        checker,
                        dependencies: &mut dependencies,
                    }
                    .build(&node, Some(&ty), 1)
                })
            };
            checker.current_declaration = previous;
            entries.insert(
                symbol.id().into(),
                ConstEntry {
                    ty,
                    expression,
                    dependencies,
                },
            );
            if state.exhausted {
                return (Box::new([]), state.metrics);
            }
        }
    }

    let constants = evaluate_entries(&entries, &mut state, checker);
    (constants, state.metrics)
}

fn const_environment(
    module: &ResolvedModule,
    values_by_id: &BTreeMap<Box<str>, CanonicalType>,
) -> ConstModuleEnvironment {
    let mut environment = ConstModuleEnvironment::default();
    for symbol in module.symbols() {
        if symbol.kind() == DeclarationKind::Const
            && let Some(ty) = values_by_id.get(symbol.id())
        {
            environment
                .constants
                .insert(symbol.name().into(), (symbol.id().into(), ty.clone()));
        }
    }
    for binding in module.bindings() {
        if let Some(ty) = values_by_id.get(binding.target_id()) {
            environment.constants.insert(
                binding.name().into(),
                (binding.target_id().into(), ty.clone()),
            );
        }
    }
    environment
}

fn collect_dependencies(
    node: &SyntaxNode,
    environment: &ConstModuleEnvironment,
    output: &mut BTreeSet<Box<str>>,
) {
    if syntax_kind(node) == Some(SyntaxKind::PathPrimary)
        && child(node, SyntaxKind::RecordInitializer).is_none()
        && let Some(path) = child(node, SyntaxKind::Path)
    {
        let segments = path_segments(&path);
        if segments.len() == 1
            && let Some((symbol, _)) = environment.constants.get(segments[0].as_ref())
        {
            output.insert(symbol.clone());
        }
    }
    if syntax_kind(node) == Some(SyntaxKind::FieldInit)
        && child(node, SyntaxKind::Expression).is_none()
        && let Some(name) = declaration_name(node)
        && let Some((symbol, _)) = environment.constants.get(name.as_ref())
    {
        output.insert(symbol.clone());
    }
    for child in node.children() {
        collect_dependencies(&child, environment, output);
    }
}

fn collect_nominals(
    resolved: &ResolvedGraph,
    declaration_nodes: &DeclarationNodes,
    aliases: &BTreeMap<Box<str>, AliasDefinition>,
    max_depth: usize,
) -> Result<BTreeMap<Box<str>, ConstNominalDefinition>, TypeError> {
    let mut definitions = BTreeMap::new();
    for nominal in PRELUDE_NOMINAL_TYPES
        .iter()
        .filter(|nominal| nominal.kind == PreludeNominalKind::Enum)
    {
        definitions.insert(
            nominal.symbol.into(),
            ConstNominalDefinition {
                generic_arity: nominal.generic_arity,
                excluded: false,
                shape: ConstNominalShape::Variants(
                    nominal
                        .variants
                        .iter()
                        .map(|variant| ConstVariantDefinition {
                            name: variant.name.into(),
                            fields: variant
                                .parameter_ordinals
                                .iter()
                                .map(|ordinal| ConstFieldDefinition {
                                    name: None,
                                    ty: TypeTemplate::Parameter(*ordinal),
                                })
                                .collect(),
                        })
                        .collect(),
                ),
            },
        );
    }
    for module in resolved.modules() {
        let declarations = declaration_nodes
            .get(&(module.package_id().into(), module.module_path().into()))
            .ok_or(TypeError::RejectedInput)?;
        for declaration in declarations.values().filter(|node| {
            matches!(
                syntax_kind(node),
                Some(SyntaxKind::StructDecl | SyntaxKind::EnumDecl)
            )
        }) {
            let name = declaration_name(declaration).ok_or(TypeError::InvalidCanonicalType)?;
            let symbol = module.symbol(&name).ok_or(TypeError::RejectedInput)?;
            if !matches!(
                symbol.kind(),
                DeclarationKind::Struct | DeclarationKind::Enum
            ) {
                return Err(TypeError::RejectedInput);
            }
            let generics = generic_names(declaration);
            let shape = match symbol.kind() {
                DeclarationKind::Struct => ConstNominalShape::Record(
                    parse_named_fields(declaration, module, &generics, aliases, max_depth)?
                        .into_boxed_slice(),
                ),
                DeclarationKind::Enum => ConstNominalShape::Variants(
                    children_vec(declaration, SyntaxKind::VariantDecl)
                        .into_iter()
                        .map(|variant| {
                            let name = declaration_name(&variant)
                                .ok_or(TypeError::InvalidCanonicalType)?;
                            let fields = if let Some(types) = child(&variant, SyntaxKind::TypeList)
                            {
                                children_vec(&types, SyntaxKind::Type)
                                    .into_iter()
                                    .map(|ty| {
                                        Ok(ConstFieldDefinition {
                                            name: None,
                                            ty: expand_alias_template(
                                                &parse_source_type(&ty, module, &generics)?,
                                                aliases,
                                                &mut AliasExpansion::new(),
                                                max_depth,
                                            )?,
                                        })
                                    })
                                    .collect::<Result<Box<[_]>, TypeError>>()?
                            } else {
                                parse_named_fields(&variant, module, &generics, aliases, max_depth)?
                                    .into_boxed_slice()
                            };
                            Ok(ConstVariantDefinition { name, fields })
                        })
                        .collect::<Result<Box<[_]>, TypeError>>()?,
                ),
                _ => unreachable!(),
            };
            definitions.insert(
                symbol.id().into(),
                ConstNominalDefinition {
                    generic_arity: generics.len(),
                    excluded: symbol.name() == "Box",
                    shape,
                },
            );
        }
    }
    Ok(definitions)
}

fn parse_named_fields(
    node: &SyntaxNode,
    module: &ResolvedModule,
    generics: &[Box<str>],
    aliases: &BTreeMap<Box<str>, AliasDefinition>,
    max_depth: usize,
) -> Result<Vec<ConstFieldDefinition>, TypeError> {
    children_vec(node, SyntaxKind::FieldDecl)
        .into_iter()
        .map(|field| {
            let name = declaration_name(&field).ok_or(TypeError::InvalidCanonicalType)?;
            let ty = child(&field, SyntaxKind::Type).ok_or(TypeError::InvalidCanonicalType)?;
            Ok(ConstFieldDefinition {
                name: Some(name),
                ty: expand_alias_template(
                    &parse_source_type(&ty, module, generics)?,
                    aliases,
                    &mut AliasExpansion::new(),
                    max_depth,
                )?,
            })
        })
        .collect()
}

fn copy_safe(
    ty: &CanonicalType,
    nominals: &BTreeMap<Box<str>, ConstNominalDefinition>,
    visiting: &mut BTreeSet<Vec<u8>>,
    depth: usize,
    max_depth: usize,
) -> bool {
    if depth > max_depth {
        return false;
    }
    match ty {
        CanonicalType::Primitive(PrimitiveType::Text) | CanonicalType::Function { .. } => false,
        CanonicalType::Primitive(_) | CanonicalType::Parameter { .. } => true,
        CanonicalType::Tuple(elements) => elements
            .iter()
            .all(|element| copy_safe(element, nominals, visiting, depth + 1, max_depth)),
        CanonicalType::Array { element, .. } => {
            copy_safe(element, nominals, visiting, depth + 1, max_depth)
        }
        CanonicalType::Nominal { symbol, arguments } => {
            let Ok(key) = ty.canonical_bytes(max_depth) else {
                return false;
            };
            if !visiting.insert(key.clone()) {
                return false;
            }
            let result = nominals.get(symbol).is_some_and(|definition| {
                !definition.excluded
                    && definition.generic_arity == arguments.len()
                    && stored_fields(definition).all(|field| {
                        instantiate_field(field, arguments).is_some_and(|field| {
                            copy_safe(&field, nominals, visiting, depth + 1, max_depth)
                        })
                    })
            });
            visiting.remove(&key);
            result
        }
    }
}

fn stored_fields(
    definition: &ConstNominalDefinition,
) -> Box<dyn Iterator<Item = &ConstFieldDefinition> + '_> {
    match &definition.shape {
        ConstNominalShape::Record(fields) => Box::new(fields.iter()),
        ConstNominalShape::Variants(variants) => {
            Box::new(variants.iter().flat_map(|variant| variant.fields.iter()))
        }
    }
}

fn instantiate_field(
    field: &ConstFieldDefinition,
    arguments: &[CanonicalType],
) -> Option<CanonicalType> {
    let substitutions = arguments.iter().cloned().map(Some).collect::<Vec<_>>();
    field.ty.instantiate(&substitutions)
}

struct ConstBuilder<'a> {
    module: &'a ResolvedModule,
    environment: &'a ConstModuleEnvironment,
    aliases: &'a BTreeMap<Box<str>, AliasDefinition>,
    nominals: &'a BTreeMap<Box<str>, ConstNominalDefinition>,
    equality_definitions: &'a [EqualityDefinition],
    definitions: &'a [pattern::Definition],
    state: &'a mut ConstState,
    checker: &'a mut TypeChecker,
    dependencies: &'a mut BTreeSet<Box<str>>,
}

impl ConstBuilder<'_> {
    fn build(
        &mut self,
        node: &SyntaxNode,
        expected: Option<&CanonicalType>,
        depth: usize,
    ) -> Option<ConstExpr> {
        let id = expression_id(self.module, node);
        if !self.state.observe_depth(depth, &id, self.checker) {
            return None;
        }
        match syntax_kind(node)? {
            SyntaxKind::Expression | SyntaxKind::Primary => {
                if node.tokens().any(|token| {
                    matches!(
                        token.leaf_kind(),
                        LeafKind::Token(TokenKind::KwAssert | TokenKind::KwPanic)
                    )
                }) {
                    return self.invalid(&id, "forbidden_builtin_call");
                }
                self.build(&node.children().next()?, expected, depth + 1)
            }
            SyntaxKind::LogicalOr
            | SyntaxKind::LogicalAnd
            | SyntaxKind::Equality
            | SyntaxKind::Comparison
            | SyntaxKind::BitOr
            | SyntaxKind::BitXor
            | SyntaxKind::BitAnd
            | SyntaxKind::Shift
            | SyntaxKind::Additive
            | SyntaxKind::Multiplicative => self.build_binary(node, expected, depth),
            SyntaxKind::Unary => {
                if token_text(node, TokenKind::KwTake).is_some() {
                    self.invalid(&id, "take")
                } else {
                    self.build_unary(node, expected, depth)
                }
            }
            SyntaxKind::Postfix => self.build_postfix(node, expected, depth),
            SyntaxKind::Literal => {
                if token_text(node, TokenKind::KwTrue).is_some()
                    || token_text(node, TokenKind::KwFalse).is_some()
                {
                    let value = token_text(node, TokenKind::KwTrue).is_some();
                    self.literal(
                        ConstValue::Bool(value),
                        CanonicalType::Primitive(PrimitiveType::Bool),
                        expected,
                        &id,
                    )
                } else {
                    self.build(&node.children().next()?, expected, depth + 1)
                }
            }
            SyntaxKind::IntegerLiteral => self.build_integer(node, expected, &id),
            SyntaxKind::FloatLiteral => self.build_float(node, expected, &id),
            SyntaxKind::CharLiteral => self.build_character(node, expected, &id),
            SyntaxKind::TextLiteral => self.invalid(&id, "text_literal"),
            SyntaxKind::PathPrimary => self.build_path_primary(node, expected, depth),
            SyntaxKind::TupleOrGroup => self.build_tuple(node, expected, depth),
            SyntaxKind::ArrayExpression | SyntaxKind::ArrayRepeatExpression => {
                self.build_array(node, expected, depth)
            }
            SyntaxKind::IfExpression => self.invalid(&id, "if"),
            SyntaxKind::LoopExpression => self.invalid(&id, "loop"),
            SyntaxKind::Block => self.invalid(&id, "statement_block"),
            SyntaxKind::TypedHole => self.invalid(&id, "typed_hole"),
            _ => self.invalid(&id, "unsupported_syntax"),
        }
    }

    fn invalid(
        &mut self,
        expression: &(impl ExpressionSubject + ?Sized),
        reason: &str,
    ) -> Option<ConstExpr> {
        self.checker.emit_constant(
            "K6101",
            expression,
            ConstantDiagnosticDetail::Failure(reason.into()),
        );
        None
    }

    fn literal(
        &mut self,
        value: ConstValue,
        actual: CanonicalType,
        expected: Option<&CanonicalType>,
        expression: &(impl ExpressionSubject + ?Sized),
    ) -> Option<ConstExpr> {
        let ty = check_synthesized(actual, expected, expression, self.checker)?;
        Some(ConstExpr {
            ty,
            expression: expression.expression_text(&self.checker.source_modules),
            kind: ConstExprKind::Literal(value),
        })
    }

    fn build_integer(
        &mut self,
        node: &SyntaxNode,
        expected: Option<&CanonicalType>,
        expression: &(impl ExpressionSubject + ?Sized),
    ) -> Option<ConstExpr> {
        let literal = token_text(node, TokenKind::IntegerLiteral)?;
        let ty = self
            .checker
            .check_integer_literal(literal, expected, expression)?;
        let magnitude = parse_integer(literal)?;
        if ty == CanonicalType::Primitive(PrimitiveType::Usize)
            && magnitude > integer_mask(u32::from(self.state.config.pointer_width))
        {
            self.checker.emit("T3002", expression, Some(ty), None, true);
            return None;
        }
        let value = match ty {
            CanonicalType::Primitive(
                PrimitiveType::I8
                | PrimitiveType::I16
                | PrimitiveType::I32
                | PrimitiveType::I64
                | PrimitiveType::I128,
            ) => ConstValue::Signed(i128::try_from(magnitude).ok()?),
            CanonicalType::Primitive(
                PrimitiveType::U8
                | PrimitiveType::U16
                | PrimitiveType::U32
                | PrimitiveType::U64
                | PrimitiveType::U128
                | PrimitiveType::Usize,
            ) => ConstValue::Unsigned(magnitude),
            CanonicalType::Primitive(PrimitiveType::F32) => {
                ConstValue::F32(canonical_f32(magnitude as f32))
            }
            CanonicalType::Primitive(PrimitiveType::F64) => {
                ConstValue::F64(canonical_f64(magnitude as f64))
            }
            _ => return None,
        };
        Some(ConstExpr {
            ty,
            expression: expression.expression_text(&self.checker.source_modules),
            kind: ConstExprKind::Literal(value),
        })
    }

    fn build_float(
        &mut self,
        node: &SyntaxNode,
        expected: Option<&CanonicalType>,
        expression: &(impl ExpressionSubject + ?Sized),
    ) -> Option<ConstExpr> {
        let literal = token_text(node, TokenKind::FloatLiteral)?;
        let ty = self
            .checker
            .check_float_literal(literal, expected, expression)?;
        let NormalizedValue::Float { spelling, .. } = normalized_literal(literal)? else {
            return None;
        };
        let value = match ty {
            CanonicalType::Primitive(PrimitiveType::F32) => {
                ConstValue::F32(canonical_f32(spelling.parse::<f32>().ok()?))
            }
            CanonicalType::Primitive(PrimitiveType::F64) => {
                ConstValue::F64(canonical_f64(spelling.parse::<f64>().ok()?))
            }
            _ => return None,
        };
        Some(ConstExpr {
            ty,
            expression: expression.expression_text(&self.checker.source_modules),
            kind: ConstExprKind::Literal(value),
        })
    }

    fn build_character(
        &mut self,
        node: &SyntaxNode,
        expected: Option<&CanonicalType>,
        expression: &(impl ExpressionSubject + ?Sized),
    ) -> Option<ConstExpr> {
        let literal = token_text(node, TokenKind::CharacterLiteral)?;
        let NormalizedValue::Character(value) = normalized_literal(literal)? else {
            return None;
        };
        self.literal(
            ConstValue::Char(value),
            CanonicalType::Primitive(PrimitiveType::Char),
            expected,
            expression,
        )
    }

    fn build_binary(
        &mut self,
        node: &SyntaxNode,
        expected: Option<&CanonicalType>,
        depth: usize,
    ) -> Option<ConstExpr> {
        let operands = node.children().collect::<Vec<_>>();
        let symbols = direct_operator_symbols(node, 2);
        let first = operands.first()?;
        if symbols.is_empty() {
            return self.build(first, expected, depth + 1);
        }
        if operands.len() != symbols.len() + 1 {
            return None;
        }
        let first_binding = operator_binding(&symbols[0], 2)?;
        let mut left_context = source_operand_context(first_binding, 0, &[], expected);
        // As in a function, `0 < LIMIT` compares in the type of `LIMIT`.
        let mut decided = None;
        if left_context.is_none()
            && let Some(position) = deciding_operand(&symbols, &operands)
        {
            let operand = self.build(&operands[position], None, depth + 1)?;
            left_context = numeric_type(&operand.ty).then(|| operand.ty.clone());
            decided = Some((position, operand));
        }
        let mut current = self.build(first, left_context.as_ref(), depth + 1)?;
        for (position, (symbol, right)) in symbols.iter().zip(&operands[1..]).enumerate() {
            let binding = operator_binding(symbol, 2)?;
            let right_context = if binding
                .failures
                .contains(&FailureMode::ShiftCountOutOfRange)
            {
                shift_count_context(right, None, self.checker)
            } else {
                source_operand_context(binding, 1, &[current.ty.clone()], expected)
            };
            let right = match decided.take_if(|(at, _)| *at == position + 1) {
                Some((_, mut operand)) => {
                    if let Some(wanted) = &right_context {
                        self.checker
                            .check_value(&operand.ty, wanted, &operand.expression)?;
                        operand.ty = wanted.clone();
                    }
                    operand
                }
                None => self.build(right, right_context.as_ref(), depth + 1)?,
            };
            let operator = self.checker.check_operator(
                symbol,
                &[current.ty.clone(), right.ty.clone()],
                self.equality_definitions,
                &expression_id(self.module, node),
            )?;
            current = ConstExpr {
                ty: operator.result().clone(),
                expression: expression_id(self.module, node)
                    .expression_text(&self.checker.source_modules),
                kind: ConstExprKind::Operator {
                    operator,
                    operands: vec![current, right].into_boxed_slice(),
                },
            };
        }
        if let Some(expected) = expected {
            self.checker
                .check_value(&current.ty, expected, &current.expression)?;
            current.ty = expected.clone();
        }
        Some(current)
    }

    fn build_unary(
        &mut self,
        node: &SyntaxNode,
        expected: Option<&CanonicalType>,
        depth: usize,
    ) -> Option<ConstExpr> {
        let operand = node.children().next()?;
        let symbols = direct_operator_symbols(node, 1);
        if symbols.is_empty() {
            return self.build(&operand, expected, depth + 1);
        }
        let innermost = operator_binding(symbols.last()?, 1)?;
        let context = source_operand_context(innermost, 0, &[], expected);
        let mut current = self.build(&operand, context.as_ref(), depth + 1)?;
        for symbol in symbols.iter().rev() {
            let operator = self.checker.check_operator(
                symbol,
                &[current.ty.clone()],
                self.equality_definitions,
                &expression_id(self.module, node),
            )?;
            current = ConstExpr {
                ty: operator.result().clone(),
                expression: expression_id(self.module, node)
                    .expression_text(&self.checker.source_modules),
                kind: ConstExprKind::Operator {
                    operator,
                    operands: vec![current].into_boxed_slice(),
                },
            };
        }
        if let Some(expected) = expected {
            self.checker
                .check_value(&current.ty, expected, &current.expression)?;
            current.ty = expected.clone();
        }
        Some(current)
    }

    fn build_postfix(
        &mut self,
        node: &SyntaxNode,
        expected: Option<&CanonicalType>,
        depth: usize,
    ) -> Option<ConstExpr> {
        let primary = child(node, SyntaxKind::Primary)?;
        let suffixes = node.children().skip(1).collect::<Vec<_>>();
        if suffixes.is_empty() {
            return self.build(&primary, expected, depth + 1);
        }
        if suffixes.len() == 1 && syntax_kind(&suffixes[0]) == Some(SyntaxKind::CallSuffix) {
            if let Some((target, policy)) = direct_source_path(&primary).and_then(|path| {
                conversion::target(
                    &path,
                    self.module,
                    self.aliases,
                    self.checker.limits.max_type_depth,
                )
            }) {
                let id = expression_id(self.module, node);
                let arguments = child(&suffixes[0], SyntaxKind::ArgumentList)
                    .map(|list| children_vec(&list, SyntaxKind::Argument))
                    .unwrap_or_default();
                let [argument] = arguments.as_slice() else {
                    let given = arguments.len();
                    self.checker.emit_mistake("T3001", &id, (None, None), |_| {
                        TypeMistake::ArgumentCount { wanted: 1, given }
                    });
                    return None;
                };
                let source = child(argument, SyntaxKind::Expression)?;
                let operand = self.build(&source, None, depth + 1)?;
                if !matches!(operand.ty, CanonicalType::Primitive(source) if conversion_is_valid(source, target, policy))
                {
                    conversion::reject(
                        &expression_id(self.module, &source),
                        operand.ty,
                        target,
                        policy,
                        self.checker,
                    );
                    return None;
                }
                let ty = conversion::result_type(target, policy);
                if let Some(expected) = expected {
                    self.checker.check_value(&ty, expected, &id)?;
                }
                return Some(ConstExpr {
                    ty,
                    expression: id.expression_text(&self.checker.source_modules),
                    kind: ConstExprKind::Conversion {
                        target,
                        policy,
                        operand: Box::new(operand),
                    },
                });
            }
            return self.build_variant_call(&primary, &suffixes[0], expected, depth + 1);
        }
        self.invalid(&expression_id(self.module, node), "forbidden_postfix")
    }

    fn build_tuple(
        &mut self,
        node: &SyntaxNode,
        expected: Option<&CanonicalType>,
        depth: usize,
    ) -> Option<ConstExpr> {
        let expressions = children_vec(node, SyntaxKind::Expression);
        let id = expression_id(self.module, node);
        if expressions.is_empty() {
            return self.literal(
                ConstValue::Unit,
                CanonicalType::Primitive(PrimitiveType::Unit),
                expected,
                &id,
            );
        }
        let has_comma = node
            .children_with_tokens()
            .filter_map(SyntaxElement::into_token)
            .any(|token| token.leaf_kind() == LeafKind::Token(TokenKind::Comma));
        if expressions.len() == 1 && !has_comma {
            return self.build(&expressions[0], expected, depth + 1);
        }
        let contextual = match expected {
            Some(CanonicalType::Tuple(elements)) if elements.len() == expressions.len() => {
                Some(elements.as_ref())
            }
            Some(expected) => {
                self.checker
                    .emit("T3001", &id, Some(expected.clone()), None, true);
                return None;
            }
            None => None,
        };
        let elements = expressions
            .iter()
            .enumerate()
            .map(|(index, expression)| {
                self.build(
                    expression,
                    contextual.map(|elements| &elements[index]),
                    depth + 1,
                )
            })
            .collect::<Option<Box<[_]>>>()?;
        let ty = CanonicalType::Tuple(elements.iter().map(|element| element.ty.clone()).collect());
        let ty = check_synthesized(ty, expected, &id, self.checker)?;
        Some(ConstExpr {
            ty,
            expression: id.expression_text(&self.checker.source_modules),
            kind: ConstExprKind::Tuple(elements),
        })
    }

    fn build_array(
        &mut self,
        node: &SyntaxNode,
        expected: Option<&CanonicalType>,
        depth: usize,
    ) -> Option<ConstExpr> {
        let expressions = children_vec(node, SyntaxKind::Expression);
        let id = expression_id(self.module, node);
        let contextual = match expected {
            Some(CanonicalType::Array { element, .. }) => Some(element.as_ref()),
            Some(_) => {
                self.checker
                    .emit("T3001", &id, expected.cloned(), None, true);
                return None;
            }
            None => None,
        };
        let repeat = syntax_kind(node) == Some(SyntaxKind::ArrayRepeatExpression);
        let length = if repeat {
            source_repeat_length(
                node,
                self.state.config.pointer_width,
                self.module,
                self.checker,
            )?
        } else {
            expressions.len() as u64
        };
        if let Some(CanonicalType::Array {
            length: expected_length,
            ..
        }) = expected
            && *expected_length != length
        {
            self.checker
                .emit("T3001", &id, expected.cloned(), None, true);
            return None;
        }
        let first = if let Some(expression) = expressions.first() {
            Some(self.build(expression, contextual, depth + 1)?)
        } else {
            None
        };
        let element = contextual
            .cloned()
            .or_else(|| first.as_ref().map(|first| first.ty.clone()));
        let Some(element) = element else {
            self.checker.emit("T3004", &id, None, None, true);
            return None;
        };
        let ty = check_synthesized(
            CanonicalType::Array {
                element: Box::new(element.clone()),
                length,
            },
            expected,
            &id,
            self.checker,
        )?;
        let kind = if repeat {
            ConstExprKind::ArrayRepeat {
                seed: Box::new(first?),
                length,
            }
        } else {
            let mut elements = first.into_iter().collect::<Vec<_>>();
            for expression in expressions.iter().skip(1) {
                elements.push(self.build(expression, Some(&element), depth + 1)?);
            }
            ConstExprKind::Array(elements.into_boxed_slice())
        };
        Some(ConstExpr {
            ty,
            expression: id.expression_text(&self.checker.source_modules),
            kind,
        })
    }

    fn build_path_primary(
        &mut self,
        node: &SyntaxNode,
        expected: Option<&CanonicalType>,
        depth: usize,
    ) -> Option<ConstExpr> {
        let path = child(node, SyntaxKind::Path)?;
        if let Some(initializer) = child(node, SyntaxKind::RecordInitializer) {
            return self.build_record(&path, &initializer, expected, depth + 1);
        }
        let segments = path_segments(&path);
        if let Some(value) = self.build_prelude_integer(&segments, expected, node) {
            return Some(value);
        }
        if let Some(value) = self.build_unit_variant(&segments, expected, node) {
            return Some(value);
        }
        self.build_reference(&segments, expected, node)
    }

    fn build_reference(
        &mut self,
        segments: &[Box<str>],
        expected: Option<&CanonicalType>,
        node: &SyntaxNode,
    ) -> Option<ConstExpr> {
        let name = segments.join("::");
        let id = expression_id(self.module, node);
        let constant =
            local_name(&name, self.module).and_then(|name| self.environment.constants.get(name));
        let Some((symbol, actual)) = constant else {
            let place = (expected.cloned(), None);
            let names = self.environment.constants.keys().map(|name| name.as_ref());
            self.checker.emit_mistake("N2001", &id, place, |checker| {
                TypeMistake::NoName(UnknownName {
                    known: Box::default(),
                    ..checker.unknown_name(&name, names)
                })
            });
            return None;
        };
        self.dependencies.insert(symbol.clone());
        let ty = check_synthesized(actual.clone(), expected, &id, self.checker)?;
        Some(ConstExpr {
            ty,
            expression: id.expression_text(&self.checker.source_modules),
            kind: ConstExprKind::Reference(symbol.clone()),
        })
    }

    fn build_prelude_integer(
        &mut self,
        segments: &[Box<str>],
        expected: Option<&CanonicalType>,
        node: &SyntaxNode,
    ) -> Option<ConstExpr> {
        let path = segments
            .iter()
            .map(AsRef::as_ref)
            .collect::<Vec<&str>>()
            .join("::");
        let binding = PRELUDE_INTEGER_CONSTANTS
            .iter()
            .find(|constant| constant.path == path)?;
        let primitive = PrimitiveType::parse(binding.ty)?;
        let ty = CanonicalType::Primitive(primitive);
        let id = expression_id(self.module, node);
        let ty = check_synthesized(ty, expected, &id, self.checker)?;
        let text = if self.state.config.pointer_width == 32 {
            binding.value_32
        } else {
            binding.value_64
        };
        let value = if matches!(
            primitive,
            PrimitiveType::I8
                | PrimitiveType::I16
                | PrimitiveType::I32
                | PrimitiveType::I64
                | PrimitiveType::I128
        ) {
            ConstValue::Signed(text.parse().ok()?)
        } else {
            ConstValue::Unsigned(text.parse().ok()?)
        };
        Some(ConstExpr {
            ty,
            expression: id.expression_text(&self.checker.source_modules),
            kind: ConstExprKind::Literal(value),
        })
    }

    fn build_unit_variant(
        &mut self,
        segments: &[Box<str>],
        expected: Option<&CanonicalType>,
        node: &SyntaxNode,
    ) -> Option<ConstExpr> {
        if segments.len() < 2 {
            return None;
        }
        let (symbol, arguments, definition) =
            self.resolve_expected_nominal(&segments[..segments.len() - 1], expected)?;
        let ConstNominalShape::Variants(variants) = &definition.shape else {
            return None;
        };
        let variant = variants
            .iter()
            .find(|variant| variant.name == segments[segments.len() - 1])?;
        if !variant.fields.is_empty() {
            return None;
        }
        let id = expression_id(self.module, node);
        let ty = check_synthesized(
            CanonicalType::Nominal {
                symbol: symbol.clone(),
                arguments: arguments.clone(),
            },
            expected,
            &id,
            self.checker,
        )?;
        if arguments.len() != definition.generic_arity {
            self.checker.emit("T3001", &id, Some(ty), None, true);
            return None;
        }
        Some(ConstExpr {
            ty,
            expression: id.expression_text(&self.checker.source_modules),
            kind: ConstExprKind::Variant {
                symbol,
                name: variant.name.clone(),
                fields: Box::new([]),
            },
        })
    }

    fn build_variant_call(
        &mut self,
        primary: &SyntaxNode,
        suffix: &SyntaxNode,
        expected: Option<&CanonicalType>,
        depth: usize,
    ) -> Option<ConstExpr> {
        let mut paths = Vec::new();
        descendants(primary, SyntaxKind::Path, &mut paths);
        let path = paths.first()?;
        let segments = path_segments(path);
        let id = expression_id(self.module, suffix);
        if segments.len() < 2 {
            return self.invalid(&id, "call");
        }
        let Some((symbol, arguments, definition)) =
            self.resolve_expected_nominal(&segments[..segments.len() - 1], expected)
        else {
            return self.invalid(&id, "call");
        };
        let ConstNominalShape::Variants(variants) = &definition.shape else {
            return self.invalid(&id, "call");
        };
        let Some(variant) = variants
            .iter()
            .find(|variant| variant.name == segments[segments.len() - 1])
        else {
            self.checker
                .emit("T3001", &id, expected.cloned(), None, true);
            return None;
        };
        if variant.fields.iter().any(|field| field.name.is_some()) {
            self.checker
                .emit("T3001", &id, expected.cloned(), None, true);
            return None;
        }
        let arguments_nodes = child(suffix, SyntaxKind::ArgumentList)
            .map(|list| children_vec(&list, SyntaxKind::Argument))
            .unwrap_or_default();
        if arguments_nodes.len() != variant.fields.len() {
            self.checker
                .emit("T3001", &id, expected.cloned(), None, true);
            return None;
        }
        let fields = variant
            .fields
            .iter()
            .zip(arguments_nodes)
            .map(|(field, argument)| {
                let ty = instantiate_field(field, &arguments)?;
                let expression = child(&argument, SyntaxKind::Expression)?;
                Some((None, self.build(&expression, Some(&ty), depth + 1)?))
            })
            .collect::<Option<Box<[_]>>>()?;
        Some(ConstExpr {
            ty: check_synthesized(
                CanonicalType::Nominal {
                    symbol: symbol.clone(),
                    arguments: arguments.clone(),
                },
                expected,
                &id,
                self.checker,
            )?,
            expression: id.expression_text(&self.checker.source_modules),
            kind: ConstExprKind::Variant {
                symbol,
                name: variant.name.clone(),
                fields,
            },
        })
    }

    fn build_record(
        &mut self,
        path: &SyntaxNode,
        initializer: &SyntaxNode,
        expected: Option<&CanonicalType>,
        depth: usize,
    ) -> Option<ConstExpr> {
        let segments = path_segments(path);
        let id = expression_id(self.module, initializer);
        let (type_segments, variant_name) = if segments.len() >= 2 {
            (
                &segments[..segments.len() - 1],
                Some(&segments[segments.len() - 1]),
            )
        } else {
            (segments.as_slice(), None)
        };
        let (symbol, arguments, definition) =
            if let Some(result) = self.resolve_expected_nominal(type_segments, expected) {
                result
            } else if variant_name.is_some() {
                return None;
            } else {
                self.resolve_expected_nominal(&segments, expected)?
            };
        let built_type = CanonicalType::Nominal {
            symbol: symbol.clone(),
            arguments: arguments.clone(),
        };
        if pattern::private_field(self.definitions, self.module, &built_type, None) {
            let id = expression_id(self.module, path);
            self.checker
                .emit_reason("N2005", &id, "private_field_build");
            return None;
        }
        let (fields, variant) = match (&definition.shape, variant_name) {
            (ConstNominalShape::Record(fields), None) => (fields.as_ref(), None),
            (ConstNominalShape::Variants(variants), Some(name)) => {
                let variant = variants.iter().find(|variant| &variant.name == name)?;
                if variant.fields.iter().any(|field| field.name.is_none()) {
                    self.checker
                        .emit("T3001", &id, expected.cloned(), None, true);
                    return None;
                }
                (variant.fields.as_ref(), Some(variant.name.clone()))
            }
            _ => {
                self.checker
                    .emit("T3001", &id, expected.cloned(), None, true);
                return None;
            }
        };
        let mut initializers = BTreeMap::<Box<str>, Option<SyntaxNode>>::new();
        for field in children(initializer, SyntaxKind::FieldInit) {
            let name = declaration_name(&field)?;
            if initializers
                .insert(name, child(&field, SyntaxKind::Expression))
                .is_some()
            {
                self.checker
                    .emit("T3001", &id, expected.cloned(), None, true);
                return None;
            }
        }
        if initializers.len() != fields.len()
            || fields.iter().any(|field| {
                field
                    .name
                    .as_ref()
                    .is_none_or(|name| !initializers.contains_key(name.as_ref()))
            })
        {
            self.checker
                .emit("T3001", &id, expected.cloned(), None, true);
            return None;
        }
        let built = fields
            .iter()
            .map(|field| {
                let name = field.name.as_ref()?;
                let ty = instantiate_field(field, &arguments)?;
                let expression = if let Some(node) = initializers.get(name.as_ref())?.as_ref() {
                    self.build(node, Some(&ty), depth + 1)?
                } else {
                    self.build_reference(std::slice::from_ref(name), Some(&ty), initializer)?
                };
                Some((name.clone(), expression))
            })
            .collect::<Option<Box<[_]>>>()?;
        let ty = check_synthesized(
            CanonicalType::Nominal {
                symbol: symbol.clone(),
                arguments: arguments.clone(),
            },
            expected,
            &id,
            self.checker,
        )?;
        Some(ConstExpr {
            ty,
            expression: id.expression_text(&self.checker.source_modules),
            kind: if let Some(name) = variant {
                ConstExprKind::Variant {
                    symbol,
                    name,
                    fields: built
                        .into_vec()
                        .into_iter()
                        .map(|(name, expression)| (Some(name), expression))
                        .collect(),
                }
            } else {
                ConstExprKind::Record {
                    symbol,
                    fields: built,
                }
            },
        })
    }

    fn resolve_expected_nominal(
        &self,
        path: &[Box<str>],
        expected: Option<&CanonicalType>,
    ) -> Option<(Box<str>, Box<[CanonicalType]>, ConstNominalDefinition)> {
        let local = path.last()?;
        let resolved_symbol = self
            .module
            .symbol(local)
            .map(|symbol| symbol.id())
            .or_else(|| {
                self.module
                    .binding(local)
                    .map(|binding| binding.target_id())
            })
            .or_else(|| {
                if path.len() != 1 {
                    return None;
                }
                PRELUDE_NOMINAL_TYPES
                    .iter()
                    .find(|nominal| nominal.name == local.as_ref())
                    .map(|nominal| nominal.symbol)
            })?;
        let definition = self.nominals.get(resolved_symbol)?.clone();
        let arguments = match expected {
            Some(CanonicalType::Nominal { symbol, arguments })
                if symbol.as_ref() == resolved_symbol =>
            {
                arguments.clone()
            }
            None if definition.generic_arity == 0 => Box::new([]),
            _ => return None,
        };
        (arguments.len() == definition.generic_arity).then_some((
            resolved_symbol.into(),
            arguments,
            definition,
        ))
    }
}

fn path_segments(path: &SyntaxNode) -> Vec<Box<str>> {
    children_vec(path, SyntaxKind::Identifier)
        .into_iter()
        .filter_map(|identifier| {
            token_text(&identifier, TokenKind::Identifier).map(Box::<str>::from)
        })
        .collect()
}

fn normalized_literal(text: &str) -> Option<NormalizedValue> {
    let source = SourceText::new(text.as_bytes().to_vec());
    let lexical = lex(&source, LexLimits::new(text.len())).ok()?;
    lexical.items().iter().find_map(|item| {
        matches!(item.kind, LexicalKind::Token(_))
            .then(|| item.value.clone())
            .flatten()
    })
}

fn canonical_f32(value: f32) -> u32 {
    if value.is_nan() {
        0x7fc0_0000
    } else {
        value.to_bits()
    }
}

fn canonical_f64(value: f64) -> u64 {
    if value.is_nan() {
        0x7ff8_0000_0000_0000
    } else {
        value.to_bits()
    }
}

fn evaluate_entries(
    entries: &BTreeMap<Box<str>, ConstEntry>,
    state: &mut ConstState,
    checker: &mut TypeChecker,
) -> Box<[CheckedConstant]> {
    let adjacency = entries
        .iter()
        .map(|(symbol, entry)| {
            (
                symbol.clone(),
                entry
                    .dependencies
                    .iter()
                    .filter(|dependency| entries.contains_key(dependency.as_ref()))
                    .cloned()
                    .collect::<Vec<_>>(),
            )
        })
        .collect::<BTreeMap<_, _>>();
    let components = strongly_connected_components(&adjacency);
    let mut cyclic = BTreeSet::<Box<str>>::new();
    for component in components {
        let is_cycle = component.len() > 1
            || component.first().is_some_and(|symbol| {
                adjacency
                    .get(symbol)
                    .is_some_and(|edges| edges.contains(symbol))
            });
        if !is_cycle {
            continue;
        }
        cyclic.extend(component.iter().cloned());
        let full_path = cycle_path(&component, &adjacency);
        let available = state
            .config
            .max_causal_path_entries
            .saturating_sub(state.metrics.causal_path_entries);
        let shown = full_path
            .iter()
            .take(available)
            .cloned()
            .collect::<Box<[_]>>();
        let truncated = shown.len() != full_path.len();
        let expression = component[0].as_ref();
        if truncated {
            let attempted = state
                .metrics
                .causal_path_entries
                .saturating_add(full_path.len());
            checker.emit_constant(
                "K6104",
                expression,
                ConstantDiagnosticDetail::Limit(ConstantLimitFact {
                    resource: ConstLimit::CausalPathEntries,
                    limit: state.config.max_causal_path_entries,
                    attempted,
                }),
            );
            state.exhausted = true;
        } else {
            state.metrics.causal_path_entries = state
                .metrics
                .causal_path_entries
                .saturating_add(shown.len());
        }
        checker.emit_constant(
            "K6102",
            expression,
            ConstantDiagnosticDetail::Cycle {
                path: shown,
                truncated,
            },
        );
    }
    if state.exhausted {
        return Box::new([]);
    }

    let mut remaining = BTreeMap::<Box<str>, usize>::new();
    let mut dependents = BTreeMap::<Box<str>, BTreeSet<Box<str>>>::new();
    for (symbol, edges) in &adjacency {
        if cyclic.contains(symbol) {
            continue;
        }
        let count = edges
            .iter()
            .filter(|dependency| !cyclic.contains(dependency.as_ref()))
            .count();
        remaining.insert(symbol.clone(), count);
        for dependency in edges
            .iter()
            .filter(|dependency| !cyclic.contains(dependency.as_ref()))
        {
            dependents
                .entry(dependency.clone())
                .or_default()
                .insert(symbol.clone());
        }
    }
    let mut ready = remaining
        .iter()
        .filter_map(|(symbol, count)| (*count == 0).then_some(symbol.clone()))
        .collect::<BTreeSet<_>>();
    let mut values = BTreeMap::<Box<str>, Arc<ConstValue>>::new();
    while let Some(symbol) = ready.pop_first() {
        if let Some(expression) = entries[&symbol].expression.as_ref() {
            match evaluate(expression, &values, state, checker) {
                Ok(value) => {
                    values.insert(symbol.clone(), value);
                }
                Err(EvalError::Failure { expression, reason }) => {
                    checker.emit_constant(
                        "K6103",
                        &expression,
                        ConstantDiagnosticDetail::Failure(reason),
                    );
                }
                Err(EvalError::Poisoned | EvalError::Limit) => {}
            }
        }
        if state.exhausted {
            return Box::new([]);
        }
        if let Some(next) = dependents.get(&symbol) {
            for dependent in next {
                let count = remaining.get_mut(dependent).unwrap();
                *count = count.saturating_sub(1);
                if *count == 0 {
                    ready.insert(dependent.clone());
                }
            }
        }
    }
    values
        .into_iter()
        .map(|(symbol, value)| CheckedConstant {
            ty: entries[&symbol].ty.clone(),
            symbol,
            value,
        })
        .collect()
}

fn strongly_connected_components(
    adjacency: &BTreeMap<Box<str>, Vec<Box<str>>>,
) -> Vec<Vec<Box<str>>> {
    let mut visited = BTreeSet::<Box<str>>::new();
    let mut finished = Vec::<Box<str>>::new();
    for root in adjacency.keys() {
        if !visited.insert(root.clone()) {
            continue;
        }
        let mut stack = vec![(root.clone(), 0usize)];
        while let Some((node, next_index)) = stack.last_mut() {
            let edges = &adjacency[node];
            if *next_index < edges.len() {
                let next = edges[*next_index].clone();
                *next_index += 1;
                if adjacency.contains_key(&next) && visited.insert(next.clone()) {
                    stack.push((next, 0));
                }
            } else {
                finished.push(node.clone());
                stack.pop();
            }
        }
    }

    let mut reverse = adjacency
        .keys()
        .map(|symbol| (symbol.clone(), Vec::<Box<str>>::new()))
        .collect::<BTreeMap<_, _>>();
    for (symbol, edges) in adjacency {
        for dependency in edges {
            if let Some(incoming) = reverse.get_mut(dependency) {
                incoming.push(symbol.clone());
            }
        }
    }
    for edges in reverse.values_mut() {
        edges.sort();
        edges.dedup();
    }

    visited.clear();
    let mut components = Vec::new();
    for root in finished.into_iter().rev() {
        if !visited.insert(root.clone()) {
            continue;
        }
        let mut component = Vec::new();
        let mut stack = vec![root];
        while let Some(node) = stack.pop() {
            component.push(node.clone());
            for next in reverse[&node].iter().rev() {
                if visited.insert(next.clone()) {
                    stack.push(next.clone());
                }
            }
        }
        component.sort();
        components.push(component);
    }
    components.sort_by(|left, right| left[0].cmp(&right[0]));
    components
}

fn cycle_path(
    component: &[Box<str>],
    adjacency: &BTreeMap<Box<str>, Vec<Box<str>>>,
) -> Vec<Box<str>> {
    let start = component[0].clone();
    let members = component.iter().cloned().collect::<BTreeSet<_>>();
    for neighbor in adjacency[&start]
        .iter()
        .filter(|neighbor| members.contains(neighbor.as_ref()))
    {
        if neighbor == &start {
            return vec![start.clone(), start];
        }
        let mut queue = VecDeque::from([neighbor.clone()]);
        let mut parent = BTreeMap::<Box<str>, Box<str>>::new();
        let mut seen = BTreeSet::from([neighbor.clone()]);
        while let Some(node) = queue.pop_front() {
            if node == start {
                let mut suffix = vec![start.clone()];
                let mut current = start.clone();
                while current != *neighbor {
                    current = parent[&current].clone();
                    suffix.push(current.clone());
                }
                suffix.reverse();
                let mut path = vec![start.clone()];
                path.extend(suffix);
                return path;
            }
            for next in adjacency[&node]
                .iter()
                .filter(|next| members.contains(next.as_ref()))
            {
                if seen.insert(next.clone()) {
                    parent.insert(next.clone(), node.clone());
                    queue.push_back(next.clone());
                }
            }
        }
    }
    vec![start.clone(), start]
}

enum EvalError {
    Failure {
        expression: Box<str>,
        reason: Box<str>,
    },
    Poisoned,
    Limit,
}

fn evaluate(
    expression: &ConstExpr,
    constants: &BTreeMap<Box<str>, Arc<ConstValue>>,
    state: &mut ConstState,
    checker: &mut TypeChecker,
) -> Result<Arc<ConstValue>, EvalError> {
    if !state.charge(
        ConstLimit::OperationSteps,
        1,
        &expression.expression,
        checker,
    ) {
        return Err(EvalError::Limit);
    }
    match &expression.kind {
        ConstExprKind::Literal(value) => {
            state.value(value.clone(), &expression.expression, checker)
        }
        ConstExprKind::Reference(symbol) => {
            constants.get(symbol).cloned().ok_or(EvalError::Poisoned)
        }
        ConstExprKind::Conversion {
            target,
            policy,
            operand,
        } => {
            let value = evaluate(operand, constants, state, checker)?;
            let value = conversion::numeric_value(&value).ok_or(EvalError::Poisoned)?;
            let result = convert_numeric(value, *target, *policy, state.config.pointer_width)
                .ok_or(EvalError::Poisoned)?;
            if result == ConversionResult::Overflow {
                return Err(EvalError::Failure {
                    expression: expression.expression.clone(),
                    reason: "numeric_conversion_overflow".into(),
                });
            }
            if *policy == ConversionPolicy::Checked {
                let fields = match result {
                    ConversionResult::Value(value) => vec![(
                        None,
                        state.value(
                            conversion::constant_value(value),
                            &expression.expression,
                            checker,
                        )?,
                    )]
                    .into_boxed_slice(),
                    ConversionResult::None => Box::new([]),
                    ConversionResult::Overflow => unreachable!(),
                };
                state.value(
                    ConstValue::Variant {
                        symbol: PRELUDE_NOMINAL_TYPES
                            .iter()
                            .find(|ty| ty.name == "Option")
                            .expect("prelude Option")
                            .symbol
                            .into(),
                        name: if fields.is_empty() { "None" } else { "Some" }.into(),
                        fields,
                    },
                    &expression.expression,
                    checker,
                )
            } else if let ConversionResult::Value(value) = result {
                state.value(
                    conversion::constant_value(value),
                    &expression.expression,
                    checker,
                )
            } else {
                Err(EvalError::Poisoned)
            }
        }
        ConstExprKind::Tuple(elements) => {
            let values = elements
                .iter()
                .map(|element| evaluate(element, constants, state, checker))
                .collect::<Result<Box<[_]>, _>>()?;
            state.value(ConstValue::Tuple(values), &expression.expression, checker)
        }
        ConstExprKind::Array(elements) => {
            let values = elements
                .iter()
                .map(|element| evaluate(element, constants, state, checker))
                .collect::<Result<Box<[_]>, _>>()?;
            state.value(ConstValue::Array(values), &expression.expression, checker)
        }
        ConstExprKind::ArrayRepeat { seed, length } => {
            let seed = evaluate(seed, constants, state, checker)?;
            let seed_nodes = if *length == 0 {
                0
            } else {
                logical_value_nodes(&seed, state, checker, &expression.expression)?
            };
            let sizes = usize::try_from(*length).ok().and_then(|length| {
                let nodes = length.checked_mul(seed_nodes)?.checked_add(1)?;
                std::alloc::Layout::array::<Arc<ConstValue>>(length).ok()?;
                Some((length, nodes))
            });
            let Some((length, nodes)) = sizes else {
                state.exhaust(
                    ConstLimit::MaterializedValueNodes,
                    state.config.max_materialized_value_nodes,
                    usize::MAX,
                    &expression.expression,
                    checker,
                );
                return Err(EvalError::Limit);
            };
            if !state.charge(
                ConstLimit::MaterializedValueNodes,
                nodes,
                &expression.expression,
                checker,
            ) {
                return Err(EvalError::Limit);
            }
            let mut values = Vec::new();
            if values.try_reserve_exact(length).is_err() {
                state.exhaust(
                    ConstLimit::MaterializedValueNodes,
                    state.config.max_materialized_value_nodes,
                    state.metrics.materialized_value_nodes,
                    &expression.expression,
                    checker,
                );
                return Err(EvalError::Limit);
            }
            values.resize(length, seed);
            // Immutable sharing does not discount the expanded logical charge.
            Ok(Arc::new(ConstValue::Array(values.into_boxed_slice())))
        }
        ConstExprKind::Record { symbol, fields } => {
            let values = fields
                .iter()
                .map(|(name, field)| {
                    Ok((name.clone(), evaluate(field, constants, state, checker)?))
                })
                .collect::<Result<Box<[_]>, EvalError>>()?;
            state.value(
                ConstValue::Record {
                    symbol: symbol.clone(),
                    fields: values,
                },
                &expression.expression,
                checker,
            )
        }
        ConstExprKind::Variant {
            symbol,
            name,
            fields,
        } => {
            let values = fields
                .iter()
                .map(|(field_name, field)| {
                    Ok((
                        field_name.clone(),
                        evaluate(field, constants, state, checker)?,
                    ))
                })
                .collect::<Result<Box<[_]>, EvalError>>()?;
            state.value(
                ConstValue::Variant {
                    symbol: symbol.clone(),
                    name: name.clone(),
                    fields: values,
                },
                &expression.expression,
                checker,
            )
        }
        ConstExprKind::Operator { operator, operands } => {
            if operator.evaluation() == EvaluationMode::LeftToRightShortCircuit {
                let left = evaluate(&operands[0], constants, state, checker)?;
                let ConstValue::Bool(left_bool) = &*left else {
                    return Err(EvalError::Poisoned);
                };
                if (operator.symbol() == "&&" && !left_bool)
                    || (operator.symbol() == "||" && *left_bool)
                {
                    return state.value(
                        ConstValue::Bool(*left_bool),
                        &expression.expression,
                        checker,
                    );
                }
                let right = evaluate(&operands[1], constants, state, checker)?;
                return apply_operator(expression, operator, &[left, right], state, checker);
            }
            let values = operands
                .iter()
                .map(|operand| evaluate(operand, constants, state, checker))
                .collect::<Result<Vec<_>, _>>()?;
            apply_operator(expression, operator, &values, state, checker)
        }
    }
}

fn apply_operator(
    expression: &ConstExpr,
    operator: &TypedOperator,
    operands: &[Arc<ConstValue>],
    state: &mut ConstState,
    checker: &mut TypeChecker,
) -> Result<Arc<ConstValue>, EvalError> {
    let failure = |reason: &str| EvalError::Failure {
        expression: expression.expression.clone(),
        reason: reason.into(),
    };
    let value = match (operator.symbol(), operands) {
        ("!", [value]) => ConstValue::Bool(!as_bool(value).ok_or(EvalError::Poisoned)?),
        ("&&", [left, right]) => ConstValue::Bool(
            as_bool(left).ok_or(EvalError::Poisoned)?
                && as_bool(right).ok_or(EvalError::Poisoned)?,
        ),
        ("||", [left, right]) => ConstValue::Bool(
            as_bool(left).ok_or(EvalError::Poisoned)?
                || as_bool(right).ok_or(EvalError::Poisoned)?,
        ),
        ("==" | "!=", [left, right]) => {
            let equal = const_equal(left, right, state, checker, &expression.expression)?;
            ConstValue::Bool(if operator.symbol() == "==" {
                equal
            } else {
                !equal
            })
        }
        ("<" | "<=" | ">" | ">=", [left, right]) => {
            ConstValue::Bool(compare(operator.symbol(), left, right).ok_or(EvalError::Poisoned)?)
        }
        ("+" | "-" | "*" | "/" | "%" | "&" | "|" | "^" | "<<" | ">>", [left, right]) => {
            numeric_binary(
                operator.symbol(),
                &expression.ty,
                left,
                right,
                state.config.pointer_width,
            )
            .map_err(failure)?
        }
        ("-" | "~", [operand]) => numeric_unary(
            operator.symbol(),
            &expression.ty,
            operand,
            state.config.pointer_width,
        )
        .map_err(failure)?,
        _ => return Err(EvalError::Poisoned),
    };
    state.value(value, &expression.expression, checker)
}

fn as_bool(value: &ConstValue) -> Option<bool> {
    match value {
        ConstValue::Bool(value) => Some(*value),
        _ => None,
    }
}

fn logical_value_nodes(
    value: &ConstValue,
    state: &mut ConstState,
    checker: &mut TypeChecker,
    expression: &(impl ExpressionSubject + ?Sized),
) -> Result<usize, EvalError> {
    if !state.charge(ConstLimit::OperationSteps, 1, expression, checker) {
        return Err(EvalError::Limit);
    }
    let mut nodes = 1_usize;
    // One frame per depth, not one per expanded element. References are
    // intentionally revisited: this measures a logical tree, not unique Arcs.
    let mut stack = vec![(value, 0_usize)];
    while let Some((value, index)) = stack.last_mut() {
        let child = match value {
            ConstValue::Tuple(values) | ConstValue::Array(values) => {
                values.get(*index).map(Arc::as_ref)
            }
            ConstValue::Record { fields, .. } => {
                fields.get(*index).map(|(_, value)| value.as_ref())
            }
            ConstValue::Variant { fields, .. } => {
                fields.get(*index).map(|(_, value)| value.as_ref())
            }
            _ => None,
        };
        if let Some(child) = child {
            if !state.charge(ConstLimit::OperationSteps, 1, expression, checker) {
                return Err(EvalError::Limit);
            }
            // The finite operation budget bounds this counter and stack.
            let Some(next) = nodes.checked_add(1) else {
                state.exhaust(
                    ConstLimit::MaterializedValueNodes,
                    state.config.max_materialized_value_nodes,
                    usize::MAX,
                    expression,
                    checker,
                );
                return Err(EvalError::Limit);
            };
            nodes = next;
            *index += 1;
            stack.push((child, 0));
        } else {
            stack.pop();
        }
    }
    Ok(nodes)
}

fn const_equal(
    left: &ConstValue,
    right: &ConstValue,
    state: &mut ConstState,
    checker: &mut TypeChecker,
    expression: &(impl ExpressionSubject + ?Sized),
) -> Result<bool, EvalError> {
    if !state.charge(ConstLimit::OperationSteps, 1, expression, checker) {
        return Err(EvalError::Limit);
    }
    Ok(match (left, right) {
        (ConstValue::Unit, ConstValue::Unit) => true,
        (ConstValue::Bool(left), ConstValue::Bool(right)) => left == right,
        (ConstValue::Signed(left), ConstValue::Signed(right)) => left == right,
        (ConstValue::Unsigned(left), ConstValue::Unsigned(right)) => left == right,
        (ConstValue::F32(left), ConstValue::F32(right)) => {
            f32::from_bits(*left) == f32::from_bits(*right)
        }
        (ConstValue::F64(left), ConstValue::F64(right)) => {
            f64::from_bits(*left) == f64::from_bits(*right)
        }
        (ConstValue::Char(left), ConstValue::Char(right)) => left == right,
        (ConstValue::Tuple(left), ConstValue::Tuple(right))
        | (ConstValue::Array(left), ConstValue::Array(right)) => {
            if left.len() != right.len() {
                false
            } else {
                let mut equal = true;
                for (left, right) in left.iter().zip(right) {
                    if !const_equal(left, right, state, checker, expression)? {
                        equal = false;
                        break;
                    }
                }
                equal
            }
        }
        (
            ConstValue::Record {
                symbol: left_symbol,
                fields: left,
            },
            ConstValue::Record {
                symbol: right_symbol,
                fields: right,
            },
        ) => {
            if left_symbol != right_symbol || left.len() != right.len() {
                false
            } else {
                let mut equal = true;
                for ((left_name, left), (right_name, right)) in left.iter().zip(right) {
                    if left_name != right_name
                        || !const_equal(left, right, state, checker, expression)?
                    {
                        equal = false;
                        break;
                    }
                }
                equal
            }
        }
        (
            ConstValue::Variant {
                symbol: left_symbol,
                name: left_name,
                fields: left,
            },
            ConstValue::Variant {
                symbol: right_symbol,
                name: right_name,
                fields: right,
            },
        ) => {
            if left_symbol != right_symbol || left_name != right_name || left.len() != right.len() {
                false
            } else {
                let mut equal = true;
                for ((left_name, left), (right_name, right)) in left.iter().zip(right) {
                    if left_name != right_name
                        || !const_equal(left, right, state, checker, expression)?
                    {
                        equal = false;
                        break;
                    }
                }
                equal
            }
        }
        _ => false,
    })
}

fn compare(symbol: &str, left: &ConstValue, right: &ConstValue) -> Option<bool> {
    macro_rules! ordered {
        ($left:expr, $right:expr) => {
            Some(match symbol {
                "<" => $left < $right,
                "<=" => $left <= $right,
                ">" => $left > $right,
                ">=" => $left >= $right,
                _ => return None,
            })
        };
    }
    match (left, right) {
        (ConstValue::Signed(left), ConstValue::Signed(right)) => ordered!(left, right),
        (ConstValue::Unsigned(left), ConstValue::Unsigned(right)) => ordered!(left, right),
        (ConstValue::F32(left), ConstValue::F32(right)) => {
            ordered!(f32::from_bits(*left), f32::from_bits(*right))
        }
        (ConstValue::F64(left), ConstValue::F64(right)) => {
            ordered!(f64::from_bits(*left), f64::from_bits(*right))
        }
        (ConstValue::Char(left), ConstValue::Char(right)) => ordered!(left, right),
        _ => None,
    }
}

pub(super) fn numeric_binary(
    symbol: &str,
    ty: &CanonicalType,
    left: &ConstValue,
    right: &ConstValue,
    pointer_width: u16,
) -> Result<ConstValue, &'static str> {
    let CanonicalType::Primitive(primitive) = ty else {
        return Err("non_primitive_numeric_result");
    };
    if matches!(symbol, "<<" | ">>") {
        let count = match right {
            ConstValue::Unsigned(count) => *count,
            ConstValue::Signed(count) => {
                u128::try_from(*count).map_err(|_| "shift_count_out_of_range")?
            }
            _ => return Err("invalid_shift_count"),
        };
        let width = integer_width(*primitive, pointer_width).ok_or("invalid_shift_type")?;
        if count >= u128::from(width) {
            return Err("shift_count_out_of_range");
        }
        return match left {
            ConstValue::Signed(left) => Ok(ConstValue::Signed(if symbol == "<<" {
                signed_from_raw(
                    signed_raw(*left, width).wrapping_shl(count as u32) & integer_mask(width),
                    width,
                )
            } else {
                *left >> count as u32
            })),
            ConstValue::Unsigned(left) => Ok(ConstValue::Unsigned(if symbol == "<<" {
                left.wrapping_shl(count as u32) & integer_mask(width)
            } else {
                left >> count as u32
            })),
            _ => Err("invalid_shift_operand"),
        };
    }
    if is_signed_integer(*primitive) {
        let (ConstValue::Signed(left), ConstValue::Signed(right)) = (left, right) else {
            return Err("invalid_signed_operands");
        };
        let width = integer_width(*primitive, pointer_width).unwrap();
        let value = match symbol {
            "+" => left
                .checked_add(*right)
                .ok_or("integer_result_out_of_range")?,
            "-" => left
                .checked_sub(*right)
                .ok_or("integer_result_out_of_range")?,
            "*" => left
                .checked_mul(*right)
                .ok_or("integer_result_out_of_range")?,
            "/" => {
                if *right == 0 {
                    return Err("integer_divisor_zero");
                }
                if *left == signed_min(width) && *right == -1 {
                    return Err("signed_min_div_neg_one");
                }
                left / right
            }
            "%" => {
                if *right == 0 {
                    return Err("integer_divisor_zero");
                }
                if *left == signed_min(width) && *right == -1 {
                    return Err("signed_min_rem_neg_one");
                }
                left % right
            }
            "&" | "|" | "^" => {
                let left = signed_raw(*left, width);
                let right = signed_raw(*right, width);
                signed_from_raw(
                    match symbol {
                        "&" => left & right,
                        "|" => left | right,
                        _ => left ^ right,
                    },
                    width,
                )
            }
            _ => return Err("unsupported_integer_operator"),
        };
        if value < signed_min(width) || value > signed_max(width) {
            Err("integer_result_out_of_range")
        } else {
            Ok(ConstValue::Signed(value))
        }
    } else if is_unsigned_integer(*primitive) {
        let ConstValue::Unsigned(left) = left else {
            return Err("invalid_unsigned_operand");
        };
        let ConstValue::Unsigned(right) = right else {
            return Err("invalid_unsigned_operands");
        };
        let width = integer_width(*primitive, pointer_width).unwrap();
        let value = match symbol {
            "+" => left
                .checked_add(*right)
                .ok_or("integer_result_out_of_range")?,
            "-" => left
                .checked_sub(*right)
                .ok_or("integer_result_out_of_range")?,
            "*" => left
                .checked_mul(*right)
                .ok_or("integer_result_out_of_range")?,
            "/" => {
                if *right == 0 {
                    return Err("integer_divisor_zero");
                }
                left / right
            }
            "%" => {
                if *right == 0 {
                    return Err("integer_divisor_zero");
                }
                left % right
            }
            "&" => left & right,
            "|" => left | right,
            "^" => left ^ right,
            _ => return Err("unsupported_integer_operator"),
        };
        if value > integer_mask(width) {
            Err("integer_result_out_of_range")
        } else {
            Ok(ConstValue::Unsigned(value))
        }
    } else {
        match (primitive, left, right) {
            (PrimitiveType::F32, ConstValue::F32(left), ConstValue::F32(right)) => {
                let (left, right) = (f32::from_bits(*left), f32::from_bits(*right));
                Ok(ConstValue::F32(canonical_f32(match symbol {
                    "+" => left + right,
                    "-" => left - right,
                    "*" => left * right,
                    "/" => left / right,
                    _ => return Err("unsupported_float_operator"),
                })))
            }
            (PrimitiveType::F64, ConstValue::F64(left), ConstValue::F64(right)) => {
                let (left, right) = (f64::from_bits(*left), f64::from_bits(*right));
                Ok(ConstValue::F64(canonical_f64(match symbol {
                    "+" => left + right,
                    "-" => left - right,
                    "*" => left * right,
                    "/" => left / right,
                    _ => return Err("unsupported_float_operator"),
                })))
            }
            _ => Err("invalid_float_operands"),
        }
    }
}

pub(super) fn numeric_unary(
    symbol: &str,
    ty: &CanonicalType,
    operand: &ConstValue,
    pointer_width: u16,
) -> Result<ConstValue, &'static str> {
    let CanonicalType::Primitive(primitive) = ty else {
        return Err("non_primitive_numeric_result");
    };
    match (symbol, primitive, operand) {
        ("-", primitive, ConstValue::Signed(value)) if is_signed_integer(*primitive) => {
            let width = integer_width(*primitive, pointer_width).unwrap();
            if *value == signed_min(width) {
                Err("signed_min_negation")
            } else {
                Ok(ConstValue::Signed(-value))
            }
        }
        ("~", primitive, ConstValue::Signed(value)) if is_signed_integer(*primitive) => {
            let width = integer_width(*primitive, pointer_width).unwrap();
            Ok(ConstValue::Signed(signed_from_raw(
                !signed_raw(*value, width) & integer_mask(width),
                width,
            )))
        }
        ("~", primitive, ConstValue::Unsigned(value)) if is_unsigned_integer(*primitive) => {
            let width = integer_width(*primitive, pointer_width).unwrap();
            Ok(ConstValue::Unsigned(!value & integer_mask(width)))
        }
        ("-", PrimitiveType::F32, ConstValue::F32(bits)) => {
            Ok(ConstValue::F32(canonical_f32(-f32::from_bits(*bits))))
        }
        ("-", PrimitiveType::F64, ConstValue::F64(bits)) => {
            Ok(ConstValue::F64(canonical_f64(-f64::from_bits(*bits))))
        }
        _ => Err("invalid_unary_operand"),
    }
}

pub(super) fn is_signed_integer(primitive: PrimitiveType) -> bool {
    matches!(
        primitive,
        PrimitiveType::I8
            | PrimitiveType::I16
            | PrimitiveType::I32
            | PrimitiveType::I64
            | PrimitiveType::I128
    )
}

fn is_unsigned_integer(primitive: PrimitiveType) -> bool {
    matches!(
        primitive,
        PrimitiveType::U8
            | PrimitiveType::U16
            | PrimitiveType::U32
            | PrimitiveType::U64
            | PrimitiveType::U128
            | PrimitiveType::Usize
    )
}

fn integer_width(primitive: PrimitiveType, pointer_width: u16) -> Option<u32> {
    Some(match primitive {
        PrimitiveType::I8 | PrimitiveType::U8 => 8,
        PrimitiveType::I16 | PrimitiveType::U16 => 16,
        PrimitiveType::I32 | PrimitiveType::U32 => 32,
        PrimitiveType::I64 | PrimitiveType::U64 => 64,
        PrimitiveType::I128 | PrimitiveType::U128 => 128,
        PrimitiveType::Usize => u32::from(pointer_width),
        _ => return None,
    })
}

fn integer_mask(width: u32) -> u128 {
    if width == 128 {
        u128::MAX
    } else {
        (1_u128 << width) - 1
    }
}

fn signed_min(width: u32) -> i128 {
    if width == 128 {
        i128::MIN
    } else {
        -(1_i128 << (width - 1))
    }
}

fn signed_max(width: u32) -> i128 {
    if width == 128 {
        i128::MAX
    } else {
        (1_i128 << (width - 1)) - 1
    }
}

fn signed_raw(value: i128, width: u32) -> u128 {
    (value as u128) & integer_mask(width)
}

fn signed_from_raw(value: u128, width: u32) -> i128 {
    let value = value & integer_mask(width);
    if width == 128 || value & (1_u128 << (width - 1)) != 0 {
        (value | !integer_mask(width)) as i128
    } else {
        value as i128
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use anvl_resolve::{ResolveLimits, resolve_graph};
    use anvl_syntax::{ParseLimits, TreeLimits, parse};

    #[test]
    fn constant_counter_overflow_stops_even_at_the_maximum_ceiling() {
        for resource in [
            ConstLimit::OperationSteps,
            ConstLimit::DependencyEdges,
            ConstLimit::MaterializedValueNodes,
            ConstLimit::CausalPathEntries,
        ] {
            let config =
                ConstConfig::new(64, usize::MAX, usize::MAX, 64, usize::MAX, usize::MAX).unwrap();
            let mut state = ConstState::new(config);
            let counter = match resource {
                ConstLimit::OperationSteps => &mut state.metrics.operation_steps,
                ConstLimit::DependencyEdges => &mut state.metrics.dependency_edges,
                ConstLimit::MaterializedValueNodes => &mut state.metrics.materialized_value_nodes,
                ConstLimit::CausalPathEntries => &mut state.metrics.causal_path_entries,
                ConstLimit::ExpressionDepth => unreachable!(),
            };
            *counter = usize::MAX - 1;
            let mut checker = TypeChecker::new(
                TypeLimits::new(8, 100, 10, 10, 10, 100, 4096).unwrap(),
                CheckMode::Build,
            )
            .unwrap();
            assert!(state.charge(resource, 1, "e:exact", &mut checker));
            assert!(!state.charge(resource, 1, "e:overflow", &mut checker));
            assert!(state.exhausted);
            assert_eq!(checker.diagnostic_codes(), ["K6104"]);
            assert!(!checker.is_build_accepted());
        }
    }
    #[test]
    fn source_aggregate_constants_preserve_exact_payloads_and_tags() {
        let source = SourceText::new(
            b"module main;
            struct Pair { left: u8, right: u8, }
            enum Choice { None, Some(u8), Named { value: u8, }, }
            const tuple: (u8, bool,) = (1, true,);
            const array: [u8; 2] = [2, 3];
            const pair: Pair = Pair { right: 5, left: 4, };
            const none: Choice = Choice::None;
            const some: Choice = Choice::Some(6);
            const named: Choice = Choice::Named { value: 7, };
            const grouped_array: [u8; 2] = ([2, 3]);
            const grouped_pair: Pair = (Pair { right: 5, left: 4, });
            const grouped_singleton: ([u8; 2],) = (([2, 3]),);"
                .as_slice(),
        );
        let lexical = lex(&source, LexLimits::new(1 << 20)).unwrap();
        let parsed = parse(
            &source,
            &lexical,
            ParseLimits::new(
                1 << 20,
                1 << 20,
                512,
                TreeLimits::new(1 << 20, 1 << 20, 512),
            ),
        )
        .unwrap();
        assert!(parsed.is_build_accepted(), "{:?}", parsed.diagnostics());
        let inputs = [ModuleInput::new("pkg:const", "main", &parsed)];
        let resolved = resolve_graph(
            &inputs,
            ResolveLimits::new(64, 4_096, 4_096, 2_000_000, 1_024, 1 << 20),
        )
        .unwrap();
        assert!(resolved.is_build_accepted(), "{:?}", resolved.diagnostics());
        assert_eq!(resolved.modules().len(), 1);
        let symbol = |name| resolved.modules()[0].symbol(name).unwrap().id();
        let unsigned = |value| Arc::new(ConstValue::Unsigned(value));
        // Literal, contract-derived payloads, not values read back from evaluation.
        let expected = [
            (
                "tuple",
                ConstValue::Tuple(vec![unsigned(1), Arc::new(ConstValue::Bool(true))].into()),
            ),
            (
                "array",
                ConstValue::Array(vec![unsigned(2), unsigned(3)].into()),
            ),
            (
                "pair",
                ConstValue::Record {
                    symbol: symbol("Pair").into(),
                    fields: vec![("left".into(), unsigned(4)), ("right".into(), unsigned(5))]
                        .into(),
                },
            ),
            (
                "none",
                ConstValue::Variant {
                    symbol: symbol("Choice").into(),
                    name: "None".into(),
                    fields: Box::new([]),
                },
            ),
            (
                "some",
                ConstValue::Variant {
                    symbol: symbol("Choice").into(),
                    name: "Some".into(),
                    fields: vec![(None, unsigned(6))].into(),
                },
            ),
            (
                "named",
                ConstValue::Variant {
                    symbol: symbol("Choice").into(),
                    name: "Named".into(),
                    fields: vec![(Some("value".into()), unsigned(7))].into(),
                },
            ),
            (
                "grouped_array",
                ConstValue::Array(vec![unsigned(2), unsigned(3)].into()),
            ),
            (
                "grouped_pair",
                ConstValue::Record {
                    symbol: symbol("Pair").into(),
                    fields: vec![("left".into(), unsigned(4)), ("right".into(), unsigned(5))]
                        .into(),
                },
            ),
            (
                "grouped_singleton",
                ConstValue::Tuple(
                    vec![Arc::new(ConstValue::Array(
                        vec![unsigned(2), unsigned(3)].into(),
                    ))]
                    .into(),
                ),
            ),
        ];
        for pointer_width in [32, 64] {
            let checked = check_modules(
                &inputs,
                &resolved,
                TypeLimits::new(128, 2_000_000, 1_024, 1_024, 1_024, 1_024, 1 << 20).unwrap(),
                CheckMode::Build,
                ConstConfig::core0(pointer_width).unwrap(),
                PatternConfig::core0(),
            )
            .unwrap();
            assert!(checked.is_build_accepted(), "{:?}", checked.diagnostics());
            assert_eq!(checked.constant_count(), 9);
            for (name, value) in &expected {
                assert_eq!(
                    checked.constant(symbol(name)).unwrap().value.as_ref(),
                    value,
                    "{name}, target {pointer_width}"
                );
            }
        }
    }
}
