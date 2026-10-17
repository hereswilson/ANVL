use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CheckedConversion {
    pub source: PrimitiveType,
    pub target: PrimitiveType,
    pub policy: ConversionPolicy,
    pub constant: Option<ConversionResult>,
}

pub(super) fn target(
    path: &SyntaxNode,
    module: &ResolvedModule,
    aliases: &BTreeMap<Box<str>, AliasDefinition>,
    max_depth: usize,
) -> Option<(PrimitiveType, ConversionPolicy)> {
    let segments = pattern::path_segments(path);
    let (name, policy) = match segments.as_slice() {
        [name] => (name, ConversionPolicy::Exact),
        [name, method] => (
            name,
            match method.as_ref() {
                "checked_from" => ConversionPolicy::Checked,
                "wrapping_from" => ConversionPolicy::Wrapping,
                "saturating_from" => ConversionPolicy::Saturating,
                "trunc_from" => ConversionPolicy::Trunc,
                "round_from" => ConversionPolicy::Round,
                "floor_from" => ConversionPolicy::Floor,
                "ceil_from" => ConversionPolicy::Ceil,
                _ => return None,
            },
        ),
        _ => return None,
    };
    let primitive = PrimitiveType::parse(name).or_else(|| {
        let symbol = module
            .symbol(name)
            .filter(|symbol| symbol.kind() == DeclarationKind::Type)?;
        let ty = expand_alias_type(
            &CanonicalType::Nominal {
                symbol: symbol.id().into(),
                arguments: Box::new([]),
            },
            aliases,
            &mut BTreeSet::new(),
            1,
            max_depth,
        )
        .ok()?;
        match ty {
            CanonicalType::Primitive(primitive) => Some(primitive),
            _ => None,
        }
    })?;
    (!matches!(
        primitive,
        PrimitiveType::Unit | PrimitiveType::Text | PrimitiveType::Never
    ))
    .then_some((primitive, policy))
}

pub fn result_type(target: PrimitiveType, policy: ConversionPolicy) -> CanonicalType {
    let scalar = CanonicalType::Primitive(target);
    if policy == ConversionPolicy::Checked {
        CanonicalType::Nominal {
            symbol: PRELUDE_NOMINAL_TYPES
                .iter()
                .find(|ty| ty.name == "Option")
                .expect("prelude Option")
                .symbol
                .into(),
            arguments: vec![scalar].into_boxed_slice(),
        }
    } else {
        scalar
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn check_call(
    node: &SyntaxNode,
    suffix: &SyntaxNode,
    target: PrimitiveType,
    policy: ConversionPolicy,
    expected: Option<&CanonicalType>,
    module: &ResolvedModule,
    generics: &[Box<str>],
    environment: &mut SourceEnvironment,
    checker: &mut TypeChecker,
) -> Option<CanonicalType> {
    let id = expression_id(module.module_path(), node);
    let arguments = child(suffix, SyntaxKind::ArgumentList)
        .map(|list| children(&list, SyntaxKind::Argument))
        .unwrap_or_default();
    let [argument] = arguments.as_slice() else {
        checker.emit("T3001", &id, None, None, true);
        return None;
    };
    if argument
        .tokens()
        .find(|token| matches!(token.leaf_kind(), LeafKind::Token(_)))
        .is_some_and(|token| token.leaf_kind() == LeafKind::Token(TokenKind::KwInout))
    {
        checker.emit(
            "T3001",
            &expression_id(module.module_path(), argument),
            None,
            None,
            true,
        );
        return None;
    }
    let expression = child(argument, SyntaxKind::Expression)?;
    let source =
        check_source_expression(&expression, None, module, generics, environment, checker)?;
    let valid = match source {
        CanonicalType::Primitive(PrimitiveType::Never) => [
            PrimitiveType::I8,
            PrimitiveType::U8,
            PrimitiveType::F64,
            PrimitiveType::Char,
        ]
        .iter()
        .any(|source| conversion_is_valid(*source, target, policy)),
        CanonicalType::Primitive(source) => conversion_is_valid(source, target, policy),
        _ => false,
    };
    if !valid {
        checker.emit_reason(
            "T3001",
            &expression_id(module.module_path(), &expression),
            rejection_reason(&source, target, policy),
        );
        return None;
    }
    if checker.in_contract {
        checker.emit_reason("E5002", &id, "call");
        return None;
    }
    let constant = known_value(&expression, module.module_path(), environment, checker)
        .and_then(|value| numeric_value(&value))
        .and_then(|value| convert_numeric(value, target, policy, environment.pointer_width));
    if let CanonicalType::Primitive(source) = source
        && source != PrimitiveType::Never
        && conversion_can_fail(source, target, policy)
        && !matches!(constant, Some(ConversionResult::Value(_)))
    {
        checker.observe_effect(Effect::Panic, &id);
    }
    let result = result_type(target, policy);
    if policy != ConversionPolicy::Checked
        && let Some(ConversionResult::Value(value)) = constant
        && let Some(literal) =
            scalar_literal(&result, &constant_value(value), environment.pointer_width)
    {
        checker.source_literals.insert(id.clone().into(), literal);
    }
    let CanonicalType::Primitive(source) = source else {
        return None;
    };
    checker.source_conversions.insert(
        expression_id(module.module_path(), suffix).into(),
        CheckedConversion {
            source,
            target,
            policy,
            constant,
        },
    );
    check_synthesized(result, expected, &id, checker)
}

pub(super) fn rejection_reason(
    source: &CanonicalType,
    target: PrimitiveType,
    policy: ConversionPolicy,
) -> &'static str {
    if policy == ConversionPolicy::Exact
        && matches!(
            source,
            CanonicalType::Primitive(PrimitiveType::F32 | PrimitiveType::F64)
        )
        && matches!(
            target,
            PrimitiveType::I8
                | PrimitiveType::I16
                | PrimitiveType::I32
                | PrimitiveType::I64
                | PrimitiveType::I128
                | PrimitiveType::U8
                | PrimitiveType::U16
                | PrimitiveType::U32
                | PrimitiveType::U64
                | PrimitiveType::U128
                | PrimitiveType::Usize
        )
    {
        "use_trunc_from_round_from_floor_from_or_ceil_from"
    } else {
        "unsupported_numeric_conversion"
    }
}

pub(super) fn numeric_value(value: &ConstValue) -> Option<NumericValue> {
    Some(match value {
        ConstValue::Signed(value) => NumericValue::Signed(*value),
        ConstValue::Unsigned(value) => NumericValue::Unsigned(*value),
        ConstValue::F32(bits) => NumericValue::F32(*bits),
        ConstValue::F64(bits) => NumericValue::F64(*bits),
        ConstValue::Char(value) => NumericValue::Character(*value),
        _ => return None,
    })
}

pub(super) fn constant_value(value: NumericValue) -> ConstValue {
    match value {
        NumericValue::Signed(value) => ConstValue::Signed(value),
        NumericValue::Unsigned(value) => ConstValue::Unsigned(value),
        NumericValue::F32(bits) => ConstValue::F32(bits),
        NumericValue::F64(bits) => ConstValue::F64(bits),
        NumericValue::Character(value) => ConstValue::Char(value),
    }
}

pub(super) fn scalar_literal(
    ty: &CanonicalType,
    value: &ConstValue,
    width: u16,
) -> Option<CheckedScalarLiteral> {
    Some(match (ty, value) {
        (_, ConstValue::Unsigned(value)) => {
            return CheckedScalarLiteral::integer(ty, *value, width);
        }
        (CanonicalType::Primitive(PrimitiveType::I8), ConstValue::Signed(value)) => {
            CheckedScalarLiteral::I8(i8::try_from(*value).ok()?)
        }
        (CanonicalType::Primitive(PrimitiveType::I16), ConstValue::Signed(value)) => {
            CheckedScalarLiteral::I16(i16::try_from(*value).ok()?)
        }
        (CanonicalType::Primitive(PrimitiveType::I32), ConstValue::Signed(value)) => {
            CheckedScalarLiteral::I32(i32::try_from(*value).ok()?)
        }
        (CanonicalType::Primitive(PrimitiveType::I64), ConstValue::Signed(value)) => {
            CheckedScalarLiteral::I64(i64::try_from(*value).ok()?)
        }
        (CanonicalType::Primitive(PrimitiveType::I128), ConstValue::Signed(value)) => {
            CheckedScalarLiteral::I128(*value)
        }
        (CanonicalType::Primitive(PrimitiveType::F32), ConstValue::F32(bits)) => {
            CheckedScalarLiteral::F32(*bits)
        }
        (CanonicalType::Primitive(PrimitiveType::F64), ConstValue::F64(bits)) => {
            CheckedScalarLiteral::F64(*bits)
        }
        (CanonicalType::Primitive(PrimitiveType::Char), ConstValue::Char(value)) => {
            CheckedScalarLiteral::Character(*value)
        }
        _ => return None,
    })
}

pub(super) fn known_value(
    node: &SyntaxNode,
    module: &str,
    environment: &SourceEnvironment,
    checker: &TypeChecker,
) -> Option<ConstValue> {
    if let Some(literal) = checker
        .source_literals
        .get(expression_id(module, node).as_str())
    {
        return Some(match literal {
            CheckedScalarLiteral::I8(n) => ConstValue::Signed(i128::from(*n)),
            CheckedScalarLiteral::I16(n) => ConstValue::Signed(i128::from(*n)),
            CheckedScalarLiteral::I32(n) => ConstValue::Signed(i128::from(*n)),
            CheckedScalarLiteral::I64(n) => ConstValue::Signed(i128::from(*n)),
            CheckedScalarLiteral::I128(n) => ConstValue::Signed(*n),
            CheckedScalarLiteral::U8(n) => ConstValue::Unsigned(u128::from(*n)),
            CheckedScalarLiteral::U16(n) => ConstValue::Unsigned(u128::from(*n)),
            CheckedScalarLiteral::U32(n) => ConstValue::Unsigned(u128::from(*n)),
            CheckedScalarLiteral::U64(n) => ConstValue::Unsigned(u128::from(*n)),
            CheckedScalarLiteral::U128(n) => ConstValue::Unsigned(*n),
            CheckedScalarLiteral::Usize32(n) => ConstValue::Unsigned(u128::from(*n)),
            CheckedScalarLiteral::Usize64(n) => ConstValue::Unsigned(u128::from(*n)),
            CheckedScalarLiteral::F32(n) => ConstValue::F32(*n),
            CheckedScalarLiteral::F64(n) => ConstValue::F64(*n),
            CheckedScalarLiteral::Character(c) => ConstValue::Char(*c),
            CheckedScalarLiteral::Bool(b) => ConstValue::Bool(*b),
        });
    }
    if syntax_kind(node) == Some(SyntaxKind::PathPrimary) {
        let path = child(node, SyntaxKind::Path)?;
        return environment
            .constant_values
            .get(pattern::path_segments(&path).join("::").as_str())
            .filter(|value| {
                numeric_value(value).is_some() || matches!(value.as_ref(), ConstValue::Bool(_))
            })
            .map(|value| value.as_ref().clone());
    }
    let transparent = if syntax_kind(node) == Some(SyntaxKind::TupleOrGroup) {
        token_text(node, TokenKind::Comma).is_none()
    } else {
        !node
            .children_with_tokens()
            .filter_map(SyntaxElement::into_token)
            .any(|token| matches!(token.leaf_kind(), LeafKind::Token(_)))
    };
    if !transparent {
        return None;
    }
    let mut children = node.children();
    let child = children.next()?;
    if children.next().is_none()
        && matches!(
            syntax_kind(node),
            Some(
                SyntaxKind::Expression
                    | SyntaxKind::Primary
                    | SyntaxKind::Literal
                    | SyntaxKind::Postfix
                    | SyntaxKind::TupleOrGroup
                    | SyntaxKind::LogicalOr
                    | SyntaxKind::LogicalAnd
                    | SyntaxKind::Equality
                    | SyntaxKind::Comparison
                    | SyntaxKind::BitOr
                    | SyntaxKind::BitXor
                    | SyntaxKind::BitAnd
                    | SyntaxKind::Shift
                    | SyntaxKind::Additive
                    | SyntaxKind::Multiplicative
                    | SyntaxKind::Unary
            )
        )
    {
        known_value(&child, module, environment, checker)
    } else {
        None
    }
}

pub(super) fn reserved_name(name: &str) -> bool {
    matches!(
        name,
        "u8" | "u16"
            | "u32"
            | "u64"
            | "u128"
            | "i8"
            | "i16"
            | "i32"
            | "i64"
            | "i128"
            | "usize"
            | "f32"
            | "f64"
            | "char"
            | "bool"
    )
}

pub(super) fn validate_binding_names(
    symbol: &anvl_resolve::Symbol,
    declaration: &SyntaxNode,
    module: &ResolvedModule,
    checker: &mut TypeChecker,
) {
    let mut names = Vec::new();
    if matches!(symbol.kind(), DeclarationKind::Fn | DeclarationKind::Const)
        && let Some(name) = child(declaration, SyntaxKind::Identifier)
    {
        names.push(name);
    }
    if let Some(parameters) = child(declaration, SyntaxKind::ParameterList) {
        names.extend(
            children(&parameters, SyntaxKind::Parameter)
                .iter()
                .filter_map(|parameter| child(parameter, SyntaxKind::Identifier)),
        );
    }
    if symbol.kind() == DeclarationKind::Fn {
        let mut patterns = Vec::new();
        descendants(declaration, SyntaxKind::Pattern, &mut patterns);
        descendants(declaration, SyntaxKind::FieldPattern, &mut patterns);
        names.extend(
            patterns
                .iter()
                .filter(|pattern| {
                    syntax_kind(pattern) != Some(SyntaxKind::FieldPattern)
                        || child(pattern, SyntaxKind::Pattern).is_none()
                })
                .filter_map(|pattern| child(pattern, SyntaxKind::Identifier)),
        );
    }
    if !names.iter().any(|name| {
        name.tokens().any(|token| {
            token.leaf_kind() == LeafKind::Token(TokenKind::Identifier)
                && reserved_name(token.text())
        })
    }) {
        return;
    }
    let mut visible = normalized_source_names(
        module
            .symbols()
            .iter()
            .map(|symbol| symbol.name())
            .chain(module.bindings().iter().map(|binding| binding.name())),
    );
    visible.extend(
        names
            .iter()
            .filter_map(|name| token_text(name, TokenKind::Identifier))
            .map(|name| normalize_identifier(&name).into_boxed_str()),
    );
    for name in names {
        let Some(spelling) = token_text(&name, TokenKind::Identifier) else {
            continue;
        };
        let normalized = normalize_identifier(&spelling);
        if reserved_name(&normalized) {
            let previous = checker.current_declaration.replace(symbol.id().into());
            checker.emit_name_conflict(
                &expression_id(module.module_path(), &name),
                distinct_source_name(&normalized, &visible),
            );
            checker.current_declaration = previous;
        }
    }
}

pub(super) fn validate_import_names(
    module: &ResolvedModule,
    resolved: &ResolvedGraph,
    checker: &mut TypeChecker,
) {
    if !module
        .bindings()
        .iter()
        .any(|binding| reserved_name(binding.normalized_name()))
    {
        return;
    }
    let visible = normalized_source_names(
        module
            .symbols()
            .iter()
            .map(|symbol| symbol.name())
            .chain(module.bindings().iter().map(|binding| binding.name())),
    );
    for binding in module.bindings() {
        if !reserved_name(binding.normalized_name()) {
            continue;
        }
        let target = resolved
            .modules()
            .iter()
            .flat_map(|module| module.symbols())
            .find(|symbol| symbol.id() == binding.target_id());
        if target.is_some_and(|symbol| {
            matches!(symbol.kind(), DeclarationKind::Fn | DeclarationKind::Const)
        }) {
            let span = binding.span();
            let expression = format!(
                "{}:{:020}:{:020}",
                module.module_path(),
                span.start,
                span.end
            );
            checker.emit_name_conflict(
                &expression,
                distinct_source_name(binding.normalized_name(), &visible),
            );
        }
    }
}
