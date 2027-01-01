use super::*;

#[derive(Clone, Debug)]
pub(super) struct Definition {
    pub(super) symbol: Box<str>,
    /// Source ordinal of the declaring module. The prelude has none.
    module: Option<usize>,
    name: Box<str>,
    generic_arity: usize,
    kind: DefinitionKind,
}

#[derive(Clone, Debug)]
enum DefinitionKind {
    Struct(Box<[Field]>),
    Enum(Box<[Variant]>),
    Opaque,
}

#[derive(Clone, Debug)]
struct Variant {
    name: Box<str>,
    normalized_name: Box<str>,
    shape: Shape,
}

#[derive(Clone, Debug)]
enum Shape {
    Unit,
    Tuple(Box<[TypeTemplate]>),
    Record(Box<[Field]>),
}

#[derive(Clone, Debug)]
struct Field {
    name: Box<str>,
    normalized_name: Box<str>,
    ty: TypeTemplate,
    public: bool,
}

pub(super) fn definitions(
    resolved: &ResolvedGraph,
    declaration_nodes: &DeclarationNodes,
    aliases: &BTreeMap<Box<str>, AliasDefinition>,
    max_depth: usize,
) -> Result<Arc<[Definition]>, TypeError> {
    let mut output = Vec::new();
    for nominal in PRELUDE_NOMINAL_TYPES {
        let kind = match nominal.kind {
            PreludeNominalKind::Opaque => DefinitionKind::Opaque,
            PreludeNominalKind::Enum => DefinitionKind::Enum(
                nominal
                    .variants
                    .iter()
                    .map(|variant| Variant {
                        name: variant.name.into(),
                        normalized_name: variant.name.into(),
                        shape: match variant.shape {
                            PreludeVariantShape::Unit => Shape::Unit,
                            PreludeVariantShape::Tuple => Shape::Tuple(
                                variant
                                    .parameter_ordinals
                                    .iter()
                                    .copied()
                                    .map(TypeTemplate::Parameter)
                                    .collect(),
                            ),
                        },
                    })
                    .collect(),
            ),
        };
        output.push(Definition {
            symbol: nominal.symbol.into(),
            module: None,
            name: nominal.name.into(),
            generic_arity: nominal.generic_arity,
            kind,
        });
    }

    for module in resolved.modules() {
        let nodes = declaration_nodes
            .get(&(module.package_id().into(), module.module_path().into()))
            .ok_or(TypeError::RejectedInput)?;
        for symbol in module.symbols().iter().filter(|symbol| {
            matches!(
                symbol.kind(),
                DeclarationKind::Struct | DeclarationKind::Enum
            )
        }) {
            let declaration = nodes.get(symbol.name()).ok_or(TypeError::RejectedInput)?;
            let generics = generic_names(declaration);
            let kind = if symbol.kind() == DeclarationKind::Struct {
                DefinitionKind::Struct(fields(declaration, module, &generics, aliases, max_depth)?)
            } else {
                let resolved_variants = module.variants(symbol.id());
                let mut variants = Vec::new();
                for (ordinal, node) in children(declaration, SyntaxKind::VariantDecl).enumerate() {
                    let name = declaration_name(&node).ok_or(TypeError::RejectedInput)?;
                    let normalized_name = normalize_identifier(&name);
                    let fact = resolved_variants
                        .iter()
                        .find(|variant| variant.normalized_name() == normalized_name)
                        .ok_or(TypeError::RejectedInput)?;
                    if fact.ordinal() != ordinal {
                        return Err(TypeError::RejectedInput);
                    }
                    let shape = if matches!(fact.shape(), anvl_resolve::VariantShape::Tuple { .. })
                    {
                        let templates = child(&node, SyntaxKind::TypeList).map_or_else(
                            || Ok(Box::<[TypeTemplate]>::default()),
                            |list| {
                                children_vec(&list, SyntaxKind::Type)
                                    .iter()
                                    .map(|ty| {
                                        let raw = parse_source_type(ty, module, &generics)?;
                                        expand_alias_template(
                                            &raw,
                                            aliases,
                                            &mut AliasExpansion::new(),
                                            max_depth,
                                        )
                                    })
                                    .collect::<Result<Box<[_]>, TypeError>>()
                            },
                        )?;
                        Shape::Tuple(templates)
                    } else if matches!(fact.shape(), anvl_resolve::VariantShape::Record { .. }) {
                        Shape::Record(fields(&node, module, &generics, aliases, max_depth)?)
                    } else {
                        Shape::Unit
                    };
                    variants.push(Variant {
                        name,
                        normalized_name: normalized_name.into_boxed_str(),
                        shape,
                    });
                }
                DefinitionKind::Enum(variants.into_boxed_slice())
            };
            output.push(Definition {
                symbol: symbol.id().into(),
                module: Some(module.source_ordinal()),
                name: symbol.name().into(),
                generic_arity: symbol.generic_arity(),
                kind,
            });
        }
    }
    output.sort_by(|left, right| left.symbol.cmp(&right.symbol));
    Ok(output.into())
}

/// Whether a struct field is private to another module (NAM-003). Without a
/// name, whether any field is. Enum variant fields follow their enum instead.
pub(super) fn private_field(
    definitions: &[Definition],
    module: &ResolvedModule,
    ty: &CanonicalType,
    name: Option<&str>,
) -> bool {
    let CanonicalType::Nominal { symbol, .. } = ty else {
        return false;
    };
    let Ok(index) = definitions.binary_search_by(|definition| definition.symbol.cmp(symbol)) else {
        return false;
    };
    let DefinitionKind::Struct(fields) = &definitions[index].kind else {
        return false;
    };
    if definitions[index].module == Some(module.source_ordinal()) {
        return false;
    }
    let name = name.map(normalize_identifier);
    fields.iter().any(|field| {
        !field.public
            && name
                .as_deref()
                .is_none_or(|name| field.normalized_name.as_ref() == name)
    })
}

pub(super) fn field_type(
    definitions: &[Definition],
    ty: &CanonicalType,
    field_name: &str,
) -> Option<CanonicalType> {
    field_with_ordinal(definitions, ty, field_name).map(|(_, ty)| ty)
}

fn record_declaration<'a>(
    definitions: &'a [Definition],
    ty: &'a CanonicalType,
) -> Option<(&'a [Field], &'a [CanonicalType])> {
    let CanonicalType::Nominal { symbol, arguments } = ty else {
        return None;
    };
    let definition = definitions
        .binary_search_by(|definition| definition.symbol.cmp(symbol))
        .ok()
        .map(|index| &definitions[index])?;
    if arguments.len() != definition.generic_arity {
        return None;
    }
    let DefinitionKind::Struct(fields) = &definition.kind else {
        return None;
    };
    Some((fields, arguments))
}

pub(super) fn field_with_ordinal(
    definitions: &[Definition],
    ty: &CanonicalType,
    field_name: &str,
) -> Option<(usize, CanonicalType)> {
    let (fields, arguments) = record_declaration(definitions, ty)?;
    let normalized = normalize_identifier(field_name);
    let (ordinal, field) = fields
        .iter()
        .enumerate()
        .find(|(_, field)| field.normalized_name.as_ref() == normalized)?;
    let substitutions = arguments.iter().cloned().map(Some).collect::<Vec<_>>();
    Some((ordinal, field.ty.instantiate(&substitutions)?))
}

pub(super) fn nominal_shape(
    definitions: &[Definition],
    ty: &CanonicalType,
) -> Option<CheckedNominalShape> {
    let CanonicalType::Nominal { symbol, arguments } = ty else {
        return None;
    };
    let definition = definitions
        .iter()
        .find(|definition| &definition.symbol == symbol)?;
    if arguments.len() != definition.generic_arity {
        return None;
    }
    Some(match &definition.kind {
        DefinitionKind::Struct(fields) => CheckedNominalShape::Record(instantiate_fields(
            fields,
            arguments,
            definition.generic_arity,
        )?),
        DefinitionKind::Enum(variants) => {
            CheckedNominalShape::Enum(
                variants
                    .iter()
                    .map(|variant| {
                        Some(match &variant.shape {
                            Shape::Unit => CheckedVariantShape::Unit,
                            Shape::Tuple(types) => CheckedVariantShape::Tuple(instantiate(
                                types,
                                arguments,
                                definition.generic_arity,
                            )?),
                            Shape::Record(fields) => CheckedVariantShape::Record(
                                instantiate_fields(fields, arguments, definition.generic_arity)?,
                            ),
                        })
                    })
                    .collect::<Option<Box<[_]>>>()?,
            )
        }
        DefinitionKind::Opaque => CheckedNominalShape::Opaque,
    })
}

pub(super) fn nominal_declaration(
    definitions: &[Definition],
    symbol: &str,
) -> Option<(u32, CheckedDeclarationShape)> {
    fn named_fields(fields: &[Field]) -> Option<CheckedDeclarationFields> {
        fields
            .iter()
            .map(|field| {
                Some((
                    field.normalized_name.clone(),
                    field.ty.canonical_parameterized().ok()?,
                ))
            })
            .collect()
    }
    let definition = definitions
        .iter()
        .find(|definition| definition.symbol.as_ref() == symbol)?;
    let shape = match &definition.kind {
        DefinitionKind::Struct(fields) => CheckedDeclarationShape::Record(named_fields(fields)?),
        DefinitionKind::Enum(variants) => CheckedDeclarationShape::Enum(
            variants
                .iter()
                .map(|variant| {
                    Some((
                        variant.normalized_name.clone(),
                        match &variant.shape {
                            Shape::Unit => CheckedDeclarationPayload::Unit,
                            Shape::Tuple(types) => CheckedDeclarationPayload::Tuple(
                                types
                                    .iter()
                                    .map(|ty| ty.canonical_parameterized().ok())
                                    .collect::<Option<Box<[_]>>>()?,
                            ),
                            Shape::Record(fields) => {
                                CheckedDeclarationPayload::Record(named_fields(fields)?)
                            }
                        },
                    ))
                })
                .collect::<Option<Box<[_]>>>()?,
        ),
        DefinitionKind::Opaque => CheckedDeclarationShape::Opaque,
    };
    Some((u32::try_from(definition.generic_arity).ok()?, shape))
}

pub(super) type RecordFields = Vec<(Box<str>, CanonicalType)>;

pub(super) fn record_fields(
    definitions: &[Definition],
    ty: &CanonicalType,
) -> Option<RecordFields> {
    let CanonicalType::Nominal { symbol, arguments } = ty else {
        return None;
    };
    let definition = definitions
        .iter()
        .find(|definition| &definition.symbol == symbol)?;
    if arguments.len() != definition.generic_arity {
        return None;
    }
    let DefinitionKind::Struct(fields) = &definition.kind else {
        return None;
    };
    let substitutions = arguments.iter().cloned().map(Some).collect::<Vec<_>>();
    fields
        .iter()
        .map(|field| {
            Some((
                field.normalized_name.clone(),
                field.ty.instantiate(&substitutions)?,
            ))
        })
        .collect()
}

pub(super) fn record_variant_fields(
    definitions: &[Definition],
    ty: &CanonicalType,
    name: &str,
) -> Option<Result<(u32, RecordFields), NotAVariant>> {
    let CanonicalType::Nominal { symbol, arguments } = ty else {
        return None;
    };
    let definition = definition_of(definitions, symbol)?;
    let DefinitionKind::Enum(variants) = &definition.kind else {
        return None;
    };
    let normalized = normalize_identifier(name);
    let mut cases = variants.iter().enumerate();
    let Some((ordinal, variant)) =
        cases.find(|(_, variant)| variant.normalized_name.as_ref() == normalized)
    else {
        return Some(Err(NotAVariant::no_case(definition, normalized, variants)));
    };
    let Shape::Record(fields) = &variant.shape else {
        return Some(Err(NotAVariant::HasNoFields));
    };
    let types = instantiate_fields(fields, arguments, definition.generic_arity)?;
    let fields = fields.iter().zip(types);
    let fields = fields.map(|(field, ty)| (field.normalized_name.clone(), ty));
    Some(Ok((ordinal as u32, fields.collect())))
}

/// A struct or case with fields whose type has open parts. The fields close them.
pub(super) struct OpenRecord {
    symbol: Box<str>,
    arguments: Vec<Option<CanonicalType>>,
    /// The types of the fields, with the type parameters of the declaration.
    fields: RecordFields,
}

impl OpenRecord {
    pub(super) fn new(
        definitions: &[Definition],
        ty: &CanonicalType,
        case: Option<&str>,
    ) -> Option<Self> {
        let CanonicalType::Nominal { symbol, arguments } = ty else {
            return None;
        };
        if !ty.is_open() {
            return None;
        }
        let parameters = 0..arguments.len() as u32;
        let general = CanonicalType::Nominal {
            symbol: symbol.clone(),
            arguments: parameters
                .map(|ordinal| CanonicalType::Parameter { ordinal })
                .collect(),
        };
        let fields = match case {
            None => record_fields(definitions, &general)?,
            Some(case) => record_variant_fields(definitions, &general, case)?.ok()?.1,
        };
        Some(Self {
            symbol: symbol.clone(),
            arguments: arguments.iter().cloned().map(Some).collect(),
            fields,
        })
    }

    /// The type of a field, as far as it is known by now.
    pub(super) fn field(&self, ordinal: usize) -> Option<CanonicalType> {
        super::instantiation::instantiate_canonical(&self.fields[ordinal].1, &self.arguments)
    }

    pub(super) fn learn(
        &mut self,
        ordinal: usize,
        actual: &CanonicalType,
        place: &SourceExpressionId,
        checker: &mut TypeChecker,
    ) -> Option<()> {
        let count = self.arguments.len();
        checker.begin_inference(count).then_some(())?;
        let fits = super::instantiation::collect_canonical_evidence(
            &self.fields[ordinal].1,
            actual,
            place,
            &mut self.arguments,
            checker,
        );
        checker.end_inference(count);
        fits.then_some(())
    }

    /// The whole type, once nothing in it is open.
    pub(super) fn closed(self) -> Option<CanonicalType> {
        if super::first_open(&self.arguments).is_some() {
            return None;
        }
        Some(CanonicalType::Nominal {
            symbol: self.symbol,
            arguments: self.arguments.into_iter().collect::<Option<_>>()?,
        })
    }
}

pub(super) struct VariantConstructor {
    pub(super) symbol: Box<str>,
    pub(super) ordinal: u32,
    generic_arity: usize,
    tuple_payload: bool,
    parameters: Box<[TypeTemplate]>,
}

/// Why a path that starts with an enum builds none of its values.
pub(super) enum NotAVariant {
    NoCase {
        symbol: Box<str>,
        name: String,
        cases: Box<[Box<str>]>,
    },
    HasFields,
    HasNoFields,
}

impl NotAVariant {
    fn no_case(definition: &Definition, name: String, variants: &[Variant]) -> Self {
        Self::NoCase {
            symbol: definition.symbol.clone(),
            name,
            cases: variants.iter().map(|case| case.name.clone()).collect(),
        }
    }
}

pub(super) fn emit_not_a_variant(
    problem: NotAVariant,
    expression: &SourceExpressionId,
    expected: Option<&CanonicalType>,
    checker: &mut TypeChecker,
) {
    let mistake = match problem {
        NotAVariant::NoCase {
            symbol,
            name,
            cases,
        } => return emit_no_case(expression, &symbol, &name, &cases, expected, checker),
        NotAVariant::HasFields => TypeMistake::CaseHasFields,
        NotAVariant::HasNoFields => TypeMistake::CaseHasNoFields,
    };
    checker.emit_mistake("T3001", expression, (expected.cloned(), None), |_| mistake);
}

pub(super) fn variant_constructor(
    module: &ResolvedModule,
    definitions: &[Definition],
    segments: &[Box<str>],
) -> Option<Result<VariantConstructor, NotAVariant>> {
    let (name, parent) = segments
        .split_last()
        .filter(|(_, parent)| !parent.is_empty())?;
    let symbol = resolve_nominal(module, &parent.join("::"))?;
    let definition = definition_of(definitions, symbol)?;
    let DefinitionKind::Enum(variants) = &definition.kind else {
        return None;
    };
    let name = normalize_identifier(name);
    let Some((ordinal, variant)) = variants
        .iter()
        .enumerate()
        .find(|(_, variant)| variant.normalized_name.as_ref() == name)
    else {
        return Some(Err(NotAVariant::no_case(definition, name, variants)));
    };
    let (tuple_payload, parameters) = match &variant.shape {
        Shape::Unit => (false, Box::default()),
        Shape::Tuple(parameters) => (true, parameters.clone()),
        Shape::Record(_) => return Some(Err(NotAVariant::HasFields)),
    };
    Some(Ok(VariantConstructor {
        symbol: definition.symbol.clone(),
        ordinal: ordinal as u32,
        generic_arity: definition.generic_arity,
        tuple_payload,
        parameters,
    }))
}

/// How many type parameters the struct or enum has that this path builds, and
/// the types of what it is built from. A record takes its types from the place
/// that expects it, so its fields say nothing here.
pub(super) fn constructor_types<'a>(
    definitions: &'a [Definition],
    module: &ResolvedModule,
    segments: &[Box<str>],
) -> Option<(usize, impl Iterator<Item = &'a TypeTemplate>)> {
    let (symbol, case) = record_constructor(definitions, module, segments)?;
    let definition = definition_of(definitions, symbol)?;
    let payload = match (&definition.kind, case.map(normalize_identifier)) {
        (DefinitionKind::Enum(variants), Some(case)) => variants
            .iter()
            .find(|variant| *variant.normalized_name == *case)
            .and_then(|variant| match &variant.shape {
                Shape::Tuple(parameters) => Some(parameters),
                Shape::Unit | Shape::Record(_) => None,
            }),
        _ => None,
    };
    Some((definition.generic_arity, payload.into_iter().flatten()))
}

/// The case that a path builds here, with the number of values in its parentheses.
pub(super) fn usable_case(
    constructor: Result<VariantConstructor, NotAVariant>,
    given: Option<usize>,
    expected: Option<&CanonicalType>,
    expression: &SourceExpressionId,
    checker: &mut TypeChecker,
) -> Option<VariantConstructor> {
    let constructor = match constructor {
        Ok(constructor) => constructor,
        Err(problem) => {
            emit_not_a_variant(problem, expression, expected, checker);
            return None;
        }
    };
    let wanted = constructor.parameters.len();
    if constructor.tuple_payload != given.is_some() || given.unwrap_or_default() != wanted {
        let types = (expected.cloned(), None);
        checker.emit_mistake("T3001", expression, types, |_| TypeMistake::CaseValues {
            wanted,
            given: given.unwrap_or_default(),
        });
        return None;
    }
    expect_nominal(&constructor.symbol, expected, expression, checker)?;
    Some(constructor)
}

/// Refuse a value of this declared type where another type is expected.
pub(super) fn expect_nominal(
    symbol: &str,
    expected: Option<&CanonicalType>,
    expression: &SourceExpressionId,
    checker: &mut TypeChecker,
) -> Option<()> {
    match expected {
        None => Some(()),
        Some(CanonicalType::Nominal { symbol: wanted, .. }) if **wanted == *symbol => Some(()),
        Some(wanted) => {
            let types = (Some(wanted.clone()), Some(bare_type(symbol)));
            checker.emit("T3001", expression, types.0, types.1, true);
            None
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn check_variant_constructor(
    constructor: Result<VariantConstructor, NotAVariant>,
    arguments: Option<&[SyntaxNode]>,
    expected: Option<&CanonicalType>,
    module: &ResolvedModule,
    generics: &[Box<str>],
    environment: &mut SourceEnvironment,
    checker: &mut TypeChecker,
    expression: &SourceExpressionId,
) -> Option<CanonicalType> {
    let given = arguments.map(<[_]>::len);
    let constructor = usable_case(constructor, given, expected, expression, checker)?;
    if !checker.begin_inference(constructor.generic_arity) {
        return None;
    }
    let result = (|| {
        let template = TypeTemplate::Nominal {
            symbol: constructor.symbol.clone(),
            arguments: (0..constructor.generic_arity)
                .map(|ordinal| TypeTemplate::Parameter(ordinal as u32))
                .collect(),
        };
        let mut substitutions = vec![None; constructor.generic_arity];
        if let Some(expected) = expected
            && !checker.collect_evidence(&template, expected, expression, &mut substitutions)
        {
            return None;
        }
        for (parameter, argument) in constructor
            .parameters
            .iter()
            .zip(arguments.unwrap_or_default())
        {
            if argument
                .tokens()
                .find(|token| matches!(token.leaf_kind(), LeafKind::Token(_)))
                .is_some_and(|token| token.leaf_kind() == LeafKind::Token(TokenKind::KwInout))
            {
                checker.emit("T3001", expression, None, None, true);
                return None;
            }
            let value = child(argument, SyntaxKind::Expression)?;
            let contextual = checker.instantiate(parameter, &substitutions);
            let actual = check_source_expression(
                &value,
                contextual.as_ref(),
                module,
                generics,
                environment,
                checker,
            )?;
            if !checker.collect_evidence(parameter, &actual, expression, &mut substitutions) {
                return None;
            }
        }
        if let Some(ordinal) = super::first_open(&substitutions) {
            checker.emit_for_parameter(
                ordinal as u32,
                "T3004",
                expression,
                expected.cloned(),
                None,
            );
            return None;
        }
        check_synthesized(
            checker.instantiate(&template, &substitutions)?,
            expected,
            expression,
            checker,
        )
    })();
    checker.end_inference(constructor.generic_arity);
    if result.is_some() {
        checker.source_variant_constructors.insert(
            expression.into(),
            super::CheckedVariantConstructor {
                symbol: constructor.symbol,
                ordinal: constructor.ordinal,
                tuple_payload: constructor.tuple_payload,
            },
        );
    }
    result
}

fn fields(
    node: &SyntaxNode,
    module: &ResolvedModule,
    generics: &[Box<str>],
    aliases: &BTreeMap<Box<str>, AliasDefinition>,
    max_depth: usize,
) -> Result<Box<[Field]>, TypeError> {
    children_vec(node, SyntaxKind::FieldDecl)
        .into_iter()
        .map(|field| {
            let name = declaration_name(&field).ok_or(TypeError::RejectedInput)?;
            let ty = child(&field, SyntaxKind::Type).ok_or(TypeError::RejectedInput)?;
            let raw = parse_source_type(&ty, module, generics)?;
            Ok(Field {
                normalized_name: normalize_identifier(&name).into_boxed_str(),
                name,
                ty: expand_alias_template(&raw, aliases, &mut AliasExpansion::new(), max_depth)?,
                public: field
                    .direct_tokens()
                    .any(|token| token.leaf_kind() == LeafKind::Token(TokenKind::KwPub)),
            })
        })
        .collect()
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum Pattern {
    Wild,
    Constructor(Constructor, Box<[Pattern]>),
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Constructor {
    key: Box<str>,
    display: Box<str>,
    fields: Box<[CanonicalType]>,
    style: ConstructorStyle,
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum ConstructorStyle {
    Atom,
    Tuple,
    Record(Box<[Box<str>]>),
}

pub(super) fn check_match(
    node: &SyntaxNode,
    expected: Option<&CanonicalType>,
    module: &ResolvedModule,
    generics: &[Box<str>],
    environment: &mut SourceEnvironment,
    checker: &mut TypeChecker,
) -> Option<CanonicalType> {
    checker.pattern_metrics.matches = checker.pattern_metrics.matches.saturating_add(1);
    let scrutinee_node = child(node, SyntaxKind::Expression)?;
    let scrutinee = check_source_expression(
        &scrutinee_node,
        None,
        module,
        generics,
        environment,
        checker,
    )?;
    let arm_nodes = children_vec(node, SyntaxKind::MatchArm);
    checker.pattern_metrics.arms = checker.pattern_metrics.arms.saturating_add(arm_nodes.len());
    let mut typed_arms = Vec::new();
    let mut match_valid = true;
    let mut result_type = expected.cloned();
    let open = expected.is_some_and(CanonicalType::is_open);

    let never = CanonicalType::Primitive(PrimitiveType::Never);
    let mut early = BTreeMap::new();
    let mut decided = None;
    for (index, arm) in arm_nodes.iter().enumerate() {
        let mut wanted = result_type.clone();
        if expected.is_none() {
            wanted = wanted.filter(|ty| *ty != never);
            if wanted.is_none() && arm_value(arm).is_some_and(|value| plain_number(&value)) {
                if decided.is_none() {
                    let later = arm_nodes.iter().enumerate().skip(index + 1);
                    decided = Some(look_ahead(
                        later,
                        &mut early,
                        &scrutinee,
                        module,
                        generics,
                        environment,
                        checker,
                    ));
                }
                wanted = decided.clone().flatten();
            }
        }
        let checked = match early.remove(&index) {
            Some(Some(mut checked)) => {
                if let (Some(ty), Some(wanted)) = (&checked.ty, &wanted)
                    && let Some(value) = arm_value(arm)
                {
                    checked.ty = checker.check_value(ty, wanted, &expression_id(module, &value));
                }
                Some(checked)
            }
            Some(None) => None,
            None => check_arm(
                arm,
                &scrutinee,
                wanted.as_ref(),
                module,
                generics,
                environment,
                checker,
            ),
        };
        let Some(checked) = checked else {
            match_valid = false;
            continue;
        };
        let body_type = checked.ty;
        if expected.is_none()
            && let Some(body_type) = &body_type
        {
            result_type = match result_type {
                Some(previous) => checker.join(&previous, body_type, &expression_id(module, arm)),
                None => Some(body_type.clone()),
            };
        }
        // The first arm with a value says what the others have where the type is left open.
        if open && let Some(ty) = body_type.as_ref().filter(|ty| **ty != never) {
            result_type = Some(ty.clone());
        }
        typed_arms.push((checked.pattern, has_guard(arm), checked.id));
        match_valid &= checked.guard_valid && body_type.is_some();
    }

    if match_valid && !checker.exhausted {
        let mut matrix = Vec::<Vec<Pattern>>::new();
        let mut budget = Budget::new(checker.pattern_config, checker.pattern_metrics);
        for (pattern, guarded, arm_id) in &typed_arms {
            match useful(
                &matrix,
                std::slice::from_ref(pattern),
                std::slice::from_ref(&scrutinee),
                environment,
                &mut budget,
            ) {
                Ok(None) => checker.emit_pattern_arm(arm_id),
                Ok(Some(_)) if !guarded => matrix.push(vec![pattern.clone()]),
                Ok(Some(_)) => {}
                Err(fact) => {
                    checker.pattern_metrics = budget.metrics;
                    checker.exhaust_pattern(fact);
                    return None;
                }
            }
        }
        match useful(
            &matrix,
            &[Pattern::Wild],
            std::slice::from_ref(&scrutinee),
            environment,
            &mut budget,
        ) {
            Ok(Some(witness)) => {
                let Some(witness) = witness.first() else {
                    checker.pattern_metrics = budget.metrics;
                    return None;
                };
                match render(witness, &mut budget) {
                    Ok(rendered) => {
                        budget.metrics.witnesses = budget.metrics.witnesses.saturating_add(1);
                        checker.emit_pattern_witness(&expression_id(module, node), &rendered);
                    }
                    Err(fact) => {
                        checker.pattern_metrics = budget.metrics;
                        checker.exhaust_pattern(fact);
                        return None;
                    }
                }
            }
            Ok(None) => {}
            Err(fact) => {
                checker.pattern_metrics = budget.metrics;
                checker.exhaust_pattern(fact);
                return None;
            }
        }
        checker.pattern_metrics = budget.metrics;
    }

    let result = result_type.filter(|ty| !ty.is_open());
    // Without a value from any arm, this never ends, unless a value was wrong.
    if result.is_none() && !match_valid {
        return None;
    }
    let result = result.unwrap_or(never);
    check_synthesized(result, expected, &expression_id(module, node), checker)
}

pub(super) fn check_binding_pattern(
    node: &SyntaxNode,
    value_type: &CanonicalType,
    module: &ResolvedModule,
    generics: &[Box<str>],
    environment: &mut SourceEnvironment,
    checker: &mut TypeChecker,
) {
    let mut bindings = BTreeSet::new();
    let Some(pattern) = build_pattern(
        node,
        value_type,
        module,
        generics,
        environment,
        &mut bindings,
        checker,
        1,
    ) else {
        return;
    };
    if checker.exhausted {
        return;
    }
    let matrix = [vec![pattern]];
    let mut budget = Budget::new(checker.pattern_config, checker.pattern_metrics);
    match useful(
        &matrix,
        &[Pattern::Wild],
        std::slice::from_ref(value_type),
        environment,
        &mut budget,
    ) {
        Ok(Some(witness)) => {
            let Some(witness) = witness.first() else {
                checker.pattern_metrics = budget.metrics;
                return;
            };
            match render(witness, &mut budget) {
                Ok(rendered) => {
                    budget.metrics.witnesses = budget.metrics.witnesses.saturating_add(1);
                    checker.emit_pattern_witness(&expression_id(module, node), &rendered);
                }
                Err(fact) => {
                    checker.pattern_metrics = budget.metrics;
                    checker.exhaust_pattern(fact);
                    return;
                }
            }
        }
        Ok(None) => {}
        Err(fact) => {
            checker.pattern_metrics = budget.metrics;
            checker.exhaust_pattern(fact);
            return;
        }
    }
    checker.pattern_metrics = budget.metrics;
}

/// One arm of a `match` whose pattern is right.
struct CheckedArm {
    pattern: Pattern,
    id: SourceExpressionId,
    guard_valid: bool,
    ty: Option<CanonicalType>,
}

/// Check the pattern, the guard and the value of an arm.
fn check_arm(
    arm: &SyntaxNode,
    scrutinee: &CanonicalType,
    wanted: Option<&CanonicalType>,
    module: &ResolvedModule,
    generics: &[Box<str>],
    environment: &SourceEnvironment,
    checker: &mut TypeChecker,
) -> Option<CheckedArm> {
    let node = child(arm, SyntaxKind::Pattern)?;
    let mut scope = environment.clone();
    let mut bindings = BTreeSet::new();
    // A wrong pattern does not establish its bindings. Checking the guard or the
    // value then would report names that nothing is wrong with.
    let pattern = build_pattern(
        &node,
        scrutinee,
        module,
        generics,
        &mut scope,
        &mut bindings,
        checker,
        1,
    )?;
    let bool = CanonicalType::Primitive(PrimitiveType::Bool);
    let mut check = |value: &SyntaxNode, wanted: Option<&CanonicalType>| {
        check_source_expression(value, wanted, module, generics, &mut scope, checker)
    };
    let guard = has_guard(arm).then(|| child(arm, SyntaxKind::Expression));
    let guard_valid = guard
        .flatten()
        .is_none_or(|guard| check(&guard, Some(&bool)).is_some());
    let ty = arm_value(arm).and_then(|value| check(&value, wanted));
    Some(CheckedArm {
        pattern,
        id: expression_id(module, &node),
        guard_valid,
        ty,
    })
}

fn arm_value(arm: &SyntaxNode) -> Option<SyntaxNode> {
    let mut values = children_vec(arm, SyntaxKind::Expression);
    if values.len() > usize::from(has_guard(arm)) {
        values.pop()
    } else {
        None
    }
}

/// The type that a plain number takes from a later arm: `0` before an arm that
/// gives `n` has the type of `n`. The arms checked for this are kept in `early`.
fn look_ahead<'a>(
    arms: impl Iterator<Item = (usize, &'a SyntaxNode)>,
    early: &mut BTreeMap<usize, Option<CheckedArm>>,
    scrutinee: &CanonicalType,
    module: &ResolvedModule,
    generics: &[Box<str>],
    environment: &SourceEnvironment,
    checker: &mut TypeChecker,
) -> Option<CanonicalType> {
    for (index, arm) in arms {
        let open =
            |value: &SyntaxNode| plain_number(value) || needs_context(value, module, environment);
        if arm_value(arm).is_none_or(|value| open(&value)) {
            continue;
        }
        let checked = check_arm(arm, scrutinee, None, module, generics, environment, checker);
        let ty = checked.as_ref().and_then(|arm| arm.ty.clone());
        early.insert(index, checked);
        if let Some(ty) = ty
            && ty != CanonicalType::Primitive(PrimitiveType::Never)
        {
            return numeric_type(&ty).then_some(ty);
        }
    }
    None
}

pub(super) fn has_guard(arm: &SyntaxNode) -> bool {
    // tokens() includes descendants: an if-expression in the BODY is not a guard.
    arm.children_with_tokens()
        .filter_map(SyntaxElement::into_token)
        .any(|token| token.leaf_kind() == LeafKind::Token(TokenKind::KwIf))
}

#[allow(clippy::too_many_arguments)]
fn build_pattern(
    node: &SyntaxNode,
    expected: &CanonicalType,
    module: &ResolvedModule,
    generics: &[Box<str>],
    environment: &mut SourceEnvironment,
    bindings: &mut BTreeSet<Box<str>>,
    checker: &mut TypeChecker,
    depth: usize,
) -> Option<Pattern> {
    if !checker.charge_operations(1) {
        return None;
    }
    checker.pattern_metrics.maximum_pattern_depth =
        checker.pattern_metrics.maximum_pattern_depth.max(depth);
    if depth > checker.pattern_config.max_pattern_depth {
        checker.exhaust_pattern(PatternLimitFact {
            resource: PatternLimit::PatternDepth,
            limit: checker.pattern_config.max_pattern_depth,
            attempted: depth,
        });
        return None;
    }
    match syntax_kind(node)? {
        SyntaxKind::Pattern => {
            if node.children_with_tokens().any(|element| {
                element.into_token().is_some_and(|token| {
                    token.leaf_kind() == LeafKind::Token(TokenKind::Underscore)
                })
            }) {
                checker
                    .source_match_patterns
                    .insert(expression_id(module, node), CheckedMatchPattern::Wildcard);
                return Some(Pattern::Wild);
            }
            build_pattern(
                &node.children().next()?,
                expected,
                module,
                generics,
                environment,
                bindings,
                checker,
                depth,
            )
        }
        SyntaxKind::Identifier => {
            bind(
                &identifier(node)?,
                expected,
                node,
                module,
                generics,
                environment,
                bindings,
                checker,
            )?;
            Some(Pattern::Wild)
        }
        SyntaxKind::Literal => {
            literal_pattern(node, expected, module, checker, environment.pointer_width)
        }
        SyntaxKind::TuplePattern => tuple_pattern(
            node,
            expected,
            module,
            generics,
            environment,
            bindings,
            checker,
            depth,
        ),
        SyntaxKind::VariantPattern => variant_pattern(
            node,
            expected,
            module,
            generics,
            environment,
            bindings,
            checker,
            depth,
        ),
        SyntaxKind::RecordPattern => record_pattern(
            node,
            expected,
            module,
            generics,
            environment,
            bindings,
            checker,
            depth,
        ),
        _ => invalid("T3001", node, expected, module, checker),
    }
}

#[allow(clippy::too_many_arguments)]
fn bind(
    name: &str,
    ty: &CanonicalType,
    node: &SyntaxNode,
    module: &ResolvedModule,
    generics: &[Box<str>],
    environment: &mut SourceEnvironment,
    bindings: &mut BTreeSet<Box<str>>,
    checker: &mut TypeChecker,
) -> Option<()> {
    if visible_name_conflict(environment, generics, name) {
        let suggested_name = suggest_name(environment, generics, name);
        checker.emit_name_conflict(&expression_id(module, node), suggested_name);
        return None;
    }
    bindings.insert(name.into());
    environment.values.insert(name.into(), ty.clone());
    checker
        .source_pattern_bindings
        .insert(expression_id(module, node), ty.clone());
    let id = expression_id(module, node);
    if let Some(descriptor) = environment.binder_descriptors.get(&id) {
        checker.source_binders.insert(id, descriptor.clone());
        environment
            .local_binders
            .insert(name.into(), descriptor.clone());
        checker
            .source_match_patterns
            .insert(id, CheckedMatchPattern::Bind(descriptor.clone()));
    }
    Some(())
}

fn literal_pattern(
    node: &SyntaxNode,
    expected: &CanonicalType,
    module: &ResolvedModule,
    checker: &mut TypeChecker,
    pointer_width: u16,
) -> Option<Pattern> {
    let id = expression_id(module, node);
    let mut literal = None;
    let (key, display) = if token_text(node, TokenKind::KwTrue).is_some() {
        check_synthesized(
            CanonicalType::Primitive(PrimitiveType::Bool),
            Some(expected),
            &id,
            checker,
        )?;
        literal = Some(CheckedScalarLiteral::Bool(true));
        ("bool:true".into(), "true".into())
    } else if token_text(node, TokenKind::KwFalse).is_some() {
        check_synthesized(
            CanonicalType::Primitive(PrimitiveType::Bool),
            Some(expected),
            &id,
            checker,
        )?;
        literal = Some(CheckedScalarLiteral::Bool(false));
        ("bool:false".into(), "false".into())
    } else if let Some(text) = token_text(node, TokenKind::IntegerLiteral) {
        checker.check_integer_literal(text, Some(expected), &id)?;
        literal = CheckedScalarLiteral::integer(expected, parse_integer(text)?, pointer_width);
        if literal.is_none() {
            // Only the target decides the range of a usize.
            checker.emit("T3002", &id, Some(expected.clone()), None, true);
            return None;
        }
        (
            format!("integer:{}", parse_integer(text)?).into(),
            text.into(),
        )
    } else if let Some(text) = token_text(node, TokenKind::FloatLiteral) {
        checker.check_float_literal(text, Some(expected), &id)?;
        let normalized = normalized_literal(text)?;
        let key = match (expected, normalized) {
            (
                CanonicalType::Primitive(PrimitiveType::F32),
                NormalizedValue::Float { spelling, .. },
            ) => format!("f32:{:08x}", spelling.parse::<f32>().ok()?.to_bits()),
            (
                CanonicalType::Primitive(PrimitiveType::F64),
                NormalizedValue::Float { spelling, .. },
            ) => format!("f64:{:016x}", spelling.parse::<f64>().ok()?.to_bits()),
            _ => return None,
        };
        (key.into(), text.into())
    } else if let Some(text) = token_text(node, TokenKind::CharacterLiteral) {
        check_synthesized(
            CanonicalType::Primitive(PrimitiveType::Char),
            Some(expected),
            &id,
            checker,
        )?;
        let NormalizedValue::Character(character) = normalized_literal(text)? else {
            return None;
        };
        literal = Some(CheckedScalarLiteral::Character(character));
        (format!("char:{:08x}", character as u32).into(), text.into())
    } else if let Some(text) = token_text(node, TokenKind::TextLiteral) {
        check_synthesized(
            CanonicalType::Primitive(PrimitiveType::Text),
            Some(expected),
            &id,
            checker,
        )?;
        let NormalizedValue::Text(value) = normalized_literal(text)? else {
            return None;
        };
        checker
            .source_match_patterns
            .insert(id, CheckedMatchPattern::Text(value.clone()));
        (format!("text:{value}").into(), text.into())
    } else {
        return invalid("T3001", node, expected, module, checker);
    };
    if let Some(literal) = literal {
        checker
            .source_match_patterns
            .insert(id, CheckedMatchPattern::Literal(literal));
    }
    Some(Pattern::Constructor(
        Constructor {
            key,
            display,
            fields: Box::new([]),
            style: ConstructorStyle::Atom,
        },
        Box::new([]),
    ))
}

pub(super) fn normalized_literal(text: &str) -> Option<NormalizedValue> {
    let source = SourceText::new(text.as_bytes());
    let lexed = lex(&source, LexLimits::new(text.len())).ok()?;
    lexed.items().first()?.value.clone()
}

#[allow(clippy::too_many_arguments)]
fn tuple_pattern(
    node: &SyntaxNode,
    expected: &CanonicalType,
    module: &ResolvedModule,
    generics: &[Box<str>],
    environment: &mut SourceEnvironment,
    bindings: &mut BTreeSet<Box<str>>,
    checker: &mut TypeChecker,
    depth: usize,
) -> Option<Pattern> {
    let nodes = children_vec(node, SyntaxKind::Pattern);
    if nodes.is_empty() {
        if expected != &CanonicalType::Primitive(PrimitiveType::Unit) {
            return invalid("T3001", node, expected, module, checker);
        }
        checker
            .source_match_patterns
            .insert(expression_id(module, node), CheckedMatchPattern::Unit);
        return Some(Pattern::Constructor(
            Constructor {
                key: "unit".into(),
                display: "()".into(),
                fields: Box::new([]),
                style: ConstructorStyle::Atom,
            },
            Box::new([]),
        ));
    }
    let CanonicalType::Tuple(types) = expected else {
        return invalid("T3001", node, expected, module, checker);
    };
    if nodes.len() != types.len() {
        return invalid("T3001", node, expected, module, checker);
    }
    let patterns = nodes
        .iter()
        .zip(types)
        .map(|(node, ty)| {
            build_pattern(
                node,
                ty,
                module,
                generics,
                environment,
                bindings,
                checker,
                depth + 1,
            )
        })
        .collect::<Option<Box<[_]>>>()?;
    checker
        .source_match_patterns
        .insert(expression_id(module, node), CheckedMatchPattern::Tuple);
    Some(Pattern::Constructor(
        Constructor {
            key: format!("tuple:{}", types.len()).into(),
            display: "tuple".into(),
            fields: types.clone(),
            style: ConstructorStyle::Tuple,
        },
        patterns,
    ))
}

#[allow(clippy::too_many_arguments)]
fn variant_pattern(
    node: &SyntaxNode,
    expected: &CanonicalType,
    module: &ResolvedModule,
    generics: &[Box<str>],
    environment: &mut SourceEnvironment,
    bindings: &mut BTreeSet<Box<str>>,
    checker: &mut TypeChecker,
    depth: usize,
) -> Option<Pattern> {
    let CanonicalType::Nominal { symbol, arguments } = expected else {
        return invalid("T3001", node, expected, module, checker);
    };
    let path = child(node, SyntaxKind::QualifiedPath)?;
    let segments = path_segments(&path);
    if segments.len() < 2 {
        return invalid("N2001", node, expected, module, checker);
    }
    let parent = segments[..segments.len() - 1].join("::");
    let Some(parent) = resolve_nominal(module, &parent) else {
        return no_type(&parent, node, expected, module, generics, checker);
    };
    if parent != symbol.as_ref() {
        return other_type(parent, node, expected, module, checker);
    }
    let definition = definition(environment, symbol)?.clone();
    let DefinitionKind::Enum(variants) = &definition.kind else {
        return invalid("T3001", node, expected, module, checker);
    };
    let variant_name = normalize_identifier(&segments[segments.len() - 1]);
    let Some((variant_ordinal, variant)) = variants
        .iter()
        .enumerate()
        .find(|(_, variant)| variant.normalized_name.as_ref() == variant_name)
    else {
        return no_case(
            symbol,
            &variant_name,
            variants,
            node,
            expected,
            module,
            checker,
        );
    };
    let has_tuple = node
        .tokens()
        .any(|token| token.leaf_kind() == LeafKind::Token(TokenKind::LeftParen));
    let nodes = children_vec(node, SyntaxKind::Pattern);
    let (templates, style) = match &variant.shape {
        Shape::Unit if !has_tuple => (Box::<[TypeTemplate]>::default(), ConstructorStyle::Atom),
        Shape::Tuple(fields) if has_tuple && fields.len() == nodes.len() => {
            (fields.clone(), ConstructorStyle::Tuple)
        }
        shape => {
            let wanted = match shape {
                Shape::Unit => 0,
                Shape::Tuple(fields) => fields.len(),
                Shape::Record(_) => {
                    let types = (None, Some(expected.clone()));
                    let place = expression_id(module, node);
                    checker.emit_mistake("T3001", &place, types, |_| TypeMistake::CaseHasFields);
                    return None;
                }
            };
            let given = nodes.len();
            let types = (None, Some(expected.clone()));
            checker.emit_mistake("T3001", &expression_id(module, node), types, |_| {
                TypeMistake::CaseValues { wanted, given }
            });
            return None;
        }
    };
    let fields = instantiate(&templates, arguments, definition.generic_arity)?;
    let patterns = nodes
        .iter()
        .zip(&fields)
        .map(|(node, ty)| {
            build_pattern(
                node,
                ty,
                module,
                generics,
                environment,
                bindings,
                checker,
                depth + 1,
            )
        })
        .collect::<Option<Box<[_]>>>()?;
    let type_name = display_name(environment, &definition);
    checker.source_match_patterns.insert(
        expression_id(module, node),
        CheckedMatchPattern::Variant {
            symbol: symbol.clone(),
            ordinal: variant_ordinal as u32,
            tuple_payload: has_tuple,
        },
    );
    Some(Pattern::Constructor(
        Constructor {
            key: format!("variant:{symbol}:{}", variant.normalized_name).into(),
            display: format!("{type_name}::{}", variant.name).into(),
            fields,
            style,
        },
        patterns,
    ))
}

#[allow(clippy::too_many_arguments)]
fn record_pattern(
    node: &SyntaxNode,
    expected: &CanonicalType,
    module: &ResolvedModule,
    generics: &[Box<str>],
    environment: &mut SourceEnvironment,
    bindings: &mut BTreeSet<Box<str>>,
    checker: &mut TypeChecker,
    depth: usize,
) -> Option<Pattern> {
    let CanonicalType::Nominal { symbol, arguments } = expected else {
        return invalid("T3001", node, expected, module, checker);
    };
    let path = child(node, SyntaxKind::Path)?;
    let segments = path_segments(&path);
    let definition = definition(environment, symbol)?.clone();
    let (fields, display, key, variant_ordinal) = match &definition.kind {
        DefinitionKind::Struct(fields) => {
            let parent = segments.join("::");
            let Some(parent) = resolve_nominal(module, &parent) else {
                return no_type(&parent, node, expected, module, generics, checker);
            };
            if parent != symbol.as_ref() {
                return other_type(parent, node, expected, module, checker);
            }
            (
                fields.as_ref(),
                display_name(environment, &definition).to_owned(),
                format!("record:{symbol}"),
                None,
            )
        }
        DefinitionKind::Enum(variants) if segments.len() >= 2 => {
            let parent = segments[..segments.len() - 1].join("::");
            let Some(parent) = resolve_nominal(module, &parent) else {
                return no_type(&parent, node, expected, module, generics, checker);
            };
            if parent != symbol.as_ref() {
                return other_type(parent, node, expected, module, checker);
            }
            let variant_name = normalize_identifier(segments.last()?);
            let Some((ordinal, variant)) = variants.iter().enumerate().find(|(_, variant)| {
                variant.normalized_name.as_ref() == variant_name
                    && matches!(variant.shape, Shape::Record(_))
            }) else {
                return no_case(
                    symbol,
                    &variant_name,
                    variants,
                    node,
                    expected,
                    module,
                    checker,
                );
            };
            let Shape::Record(fields) = &variant.shape else {
                unreachable!()
            };
            (
                fields.as_ref(),
                format!(
                    "{}::{}",
                    display_name(environment, &definition),
                    variant.name
                ),
                format!("variant:{symbol}:{}", variant.normalized_name),
                Some(ordinal as u32),
            )
        }
        _ => return invalid("T3001", node, expected, module, checker),
    };
    let types = instantiate_fields(fields, arguments, definition.generic_arity)?;
    let rest = child(node, SyntaxKind::RecordRestPattern).is_some();
    let mut supplied = BTreeMap::<Box<str>, SyntaxNode>::new();
    for field_pattern in children(node, SyntaxKind::FieldPattern) {
        let name_node = child(&field_pattern, SyntaxKind::Identifier)?;
        let name = token_text(&name_node, TokenKind::Identifier)?;
        if private_field(
            &environment.pattern_definitions,
            module,
            expected,
            Some(name),
        ) {
            checker.emit_reason(
                "N2005",
                &expression_id(module, &field_pattern),
                "private_field",
            );
            return None;
        }
        let normalized = normalize_identifier(name).into_boxed_str();
        let known = fields
            .iter()
            .any(|field| field.normalized_name == normalized);
        if !known || supplied.insert(normalized, field_pattern.clone()).is_some() {
            let types = (None, Some(expected.clone()));
            let place = expression_id(module, &field_pattern);
            checker.emit_mistake("T3001", &place, types, |checker| {
                if known {
                    return TypeMistake::FieldTwice(name.into());
                }
                let fields = fields.iter().map(|field| field.name.as_ref());
                TypeMistake::NoField(checker.unknown_name(name, fields))
            });
            return None;
        }
    }
    if !rest && supplied.len() != fields.len() {
        if private_field(&environment.pattern_definitions, module, expected, None) {
            checker.emit_reason("N2005", &expression_id(module, node), "private_field_rest");
            return None;
        }
        let missing = fields
            .iter()
            .filter(|field| !supplied.contains_key(&field.normalized_name));
        let missing = missing.map(|field| field.name.clone()).collect();
        let types = (None, Some(expected.clone()));
        checker.emit_mistake("T3001", &expression_id(module, node), types, |_| {
            TypeMistake::MissingFields {
                fields: missing,
                pattern: true,
            }
        });
        return None;
    }
    let mut patterns = Vec::new();
    for (field, ty) in fields.iter().zip(&types) {
        let Some(field_pattern) = supplied.get(&field.normalized_name) else {
            patterns.push(Pattern::Wild);
            continue;
        };
        if let Some(nested) = child(field_pattern, SyntaxKind::Pattern) {
            patterns.push(build_pattern(
                &nested,
                ty,
                module,
                generics,
                environment,
                bindings,
                checker,
                depth + 1,
            )?);
        } else {
            bind(
                &field.normalized_name,
                ty,
                field_pattern,
                module,
                generics,
                environment,
                bindings,
                checker,
            )?;
            patterns.push(Pattern::Wild);
        }
    }
    let ordinals = children_vec(node, SyntaxKind::FieldPattern)
        .iter()
        .map(|field| {
            let name = normalize_identifier(&declaration_name(field)?);
            fields
                .iter()
                .position(|field| field.normalized_name.as_ref() == name)
                .map(|ordinal| ordinal as u32)
        })
        .collect::<Option<Box<[_]>>>()?;
    checker.source_match_patterns.insert(
        expression_id(module, node),
        CheckedMatchPattern::Record {
            symbol: symbol.clone(),
            variant: variant_ordinal,
            field_count: fields.len() as u32,
            ordinals,
        },
    );
    Some(Pattern::Constructor(
        Constructor {
            key: key.into(),
            display: display.into(),
            fields: types,
            style: ConstructorStyle::Record(
                fields.iter().map(|field| field.name.clone()).collect(),
            ),
        },
        patterns.into_boxed_slice(),
    ))
}

fn invalid(
    code: &'static str,
    node: &SyntaxNode,
    expected: &CanonicalType,
    module: &ResolvedModule,
    checker: &mut TypeChecker,
) -> Option<Pattern> {
    checker.emit(
        code,
        &expression_id(module, node),
        Some(expected.clone()),
        None,
        true,
    );
    None
}

fn emit_no_case(
    expression: &SourceExpressionId,
    symbol: &str,
    name: &str,
    cases: &[Box<str>],
    expected: Option<&CanonicalType>,
    checker: &mut TypeChecker,
) {
    let types = (expected.cloned(), Some(bare_type(symbol)));
    checker.emit_mistake("N2001", expression, types, |checker| {
        TypeMistake::NoCase(checker.unknown_name(name, cases.iter().map(|case| case.as_ref())))
    });
}

fn no_case(
    symbol: &str,
    name: &str,
    variants: &[Variant],
    node: &SyntaxNode,
    expected: &CanonicalType,
    module: &ResolvedModule,
    checker: &mut TypeChecker,
) -> Option<Pattern> {
    let cases = variants.iter().map(|variant| variant.name.clone());
    let cases = cases.collect::<Vec<_>>();
    let place = expression_id(module, node);
    emit_no_case(&place, symbol, name, &cases, Some(expected), checker);
    None
}

fn no_type(
    name: &str,
    node: &SyntaxNode,
    expected: &CanonicalType,
    module: &ResolvedModule,
    generics: &[Box<str>],
    checker: &mut TypeChecker,
) -> Option<Pattern> {
    let place = expression_id(module, node);
    checker.emit_no_type(&place, name, Some(expected), module, generics);
    None
}

/// The pattern names another type than the one that is matched.
fn other_type(
    symbol: &str,
    node: &SyntaxNode,
    expected: &CanonicalType,
    module: &ResolvedModule,
    checker: &mut TypeChecker,
) -> Option<Pattern> {
    let place = expression_id(module, node);
    let types = (Some(expected.clone()), Some(bare_type(symbol)));
    checker.emit("T3001", &place, types.0, types.1, true);
    None
}

/// A type for a message, before its arguments are known.
fn bare_type(symbol: &str) -> CanonicalType {
    CanonicalType::Nominal {
        symbol: symbol.into(),
        arguments: Box::new([]),
    }
}

pub(super) fn path_segments(node: &SyntaxNode) -> Vec<Box<str>> {
    children_vec(node, SyntaxKind::Identifier)
        .into_iter()
        .filter_map(|name| identifier(&name).map(Box::<str>::from))
        .collect()
}

pub(super) fn resolve_nominal<'a>(module: &'a ResolvedModule, path: &str) -> Option<&'a str> {
    let name = local_name(path, module)?;
    module
        .symbol(name)
        .map(|symbol| symbol.id())
        .or_else(|| module.binding(name).map(|binding| binding.target_id()))
        .or_else(|| {
            PRELUDE_NOMINAL_TYPES
                .iter()
                .find(|nominal| nominal.name == name)
                .map(|nominal| nominal.symbol)
        })
}

/// The struct that a constructor names, or an enum and its case. It may be declared in
/// this module or imported.
pub(super) fn record_constructor<'a, 'b>(
    definitions: &[Definition],
    module: &'a ResolvedModule,
    segments: &'b [Box<str>],
) -> Option<(&'a str, Option<&'b str>)> {
    let declared = |path: &[Box<str>]| {
        let symbol = resolve_nominal(module, &path.join("::"))?;
        Some((symbol, &definition_of(definitions, symbol)?.kind))
    };
    if let Some((symbol, kind)) = declared(segments) {
        return matches!(kind, DefinitionKind::Struct(_)).then_some((symbol, None));
    }
    let (case, parent) = segments.split_last()?;
    let (symbol, kind) = declared(parent)?;
    matches!(kind, DefinitionKind::Enum(_)).then_some((symbol, Some(case)))
}

fn definition<'a>(environment: &'a SourceEnvironment, symbol: &str) -> Option<&'a Definition> {
    definition_of(&environment.pattern_definitions, symbol)
}

fn definition_of<'a>(definitions: &'a [Definition], symbol: &str) -> Option<&'a Definition> {
    definitions
        .binary_search_by(|definition| definition.symbol.as_ref().cmp(symbol))
        .ok()
        .map(|index| &definitions[index])
}

fn display_name<'a>(environment: &'a SourceEnvironment, definition: &'a Definition) -> &'a str {
    environment
        .pattern_names
        .get(definition.symbol.as_ref())
        .map_or(definition.name.as_ref(), Box::as_ref)
}

fn instantiate(
    templates: &[TypeTemplate],
    arguments: &[CanonicalType],
    arity: usize,
) -> Option<Box<[CanonicalType]>> {
    if arguments.len() != arity {
        return None;
    }
    let substitutions = arguments.iter().cloned().map(Some).collect::<Vec<_>>();
    templates
        .iter()
        .map(|template| template.instantiate(&substitutions))
        .collect()
}

fn instantiate_fields(
    fields: &[Field],
    arguments: &[CanonicalType],
    arity: usize,
) -> Option<Box<[CanonicalType]>> {
    if arguments.len() != arity {
        return None;
    }
    let substitutions = arguments.iter().cloned().map(Some).collect::<Vec<_>>();
    fields
        .iter()
        .map(|field| field.ty.instantiate(&substitutions))
        .collect()
}

fn constructors(ty: &CanonicalType, environment: &SourceEnvironment) -> Option<Vec<Constructor>> {
    match ty {
        CanonicalType::Primitive(PrimitiveType::Never) => Some(Vec::new()),
        CanonicalType::Primitive(PrimitiveType::Bool) => {
            Some(vec![atom("bool:false", "false"), atom("bool:true", "true")])
        }
        CanonicalType::Primitive(PrimitiveType::Unit) => Some(vec![atom("unit", "()")]),
        CanonicalType::Tuple(fields) => Some(vec![Constructor {
            key: format!("tuple:{}", fields.len()).into(),
            display: "tuple".into(),
            fields: fields.clone(),
            style: ConstructorStyle::Tuple,
        }]),
        CanonicalType::Nominal { symbol, arguments } => {
            let definition = definition(environment, symbol)?;
            match &definition.kind {
                DefinitionKind::Opaque => None,
                DefinitionKind::Struct(fields) => Some(vec![Constructor {
                    key: format!("record:{symbol}").into(),
                    display: display_name(environment, definition).into(),
                    fields: instantiate_fields(fields, arguments, definition.generic_arity)?,
                    style: ConstructorStyle::Record(
                        fields.iter().map(|field| field.name.clone()).collect(),
                    ),
                }]),
                DefinitionKind::Enum(variants) => variants
                    .iter()
                    .map(|variant| {
                        let (templates, style) = match &variant.shape {
                            Shape::Unit => (&[][..], ConstructorStyle::Atom),
                            Shape::Tuple(fields) => (fields.as_ref(), ConstructorStyle::Tuple),
                            Shape::Record(fields) => {
                                let types = instantiate_fields(
                                    fields,
                                    arguments,
                                    definition.generic_arity,
                                )?;
                                return Some(Constructor {
                                    key: format!("variant:{symbol}:{}", variant.normalized_name)
                                        .into(),
                                    display: format!(
                                        "{}::{}",
                                        display_name(environment, definition),
                                        variant.name
                                    )
                                    .into(),
                                    fields: types,
                                    style: ConstructorStyle::Record(
                                        fields.iter().map(|field| field.name.clone()).collect(),
                                    ),
                                });
                            }
                        };
                        Some(Constructor {
                            key: format!("variant:{symbol}:{}", variant.normalized_name).into(),
                            display: format!(
                                "{}::{}",
                                display_name(environment, definition),
                                variant.name
                            )
                            .into(),
                            fields: instantiate(templates, arguments, definition.generic_arity)?,
                            style,
                        })
                    })
                    .collect(),
            }
        }
        CanonicalType::Primitive(_)
        | CanonicalType::Array { .. }
        | CanonicalType::Function { .. }
        | CanonicalType::Parameter { .. } => None,
    }
}

fn atom(key: &str, display: &str) -> Constructor {
    Constructor {
        key: key.into(),
        display: display.into(),
        fields: Box::new([]),
        style: ConstructorStyle::Atom,
    }
}

struct Budget {
    config: PatternConfig,
    metrics: PatternMetrics,
    live_cells: usize,
}

impl Budget {
    const fn new(config: PatternConfig, metrics: PatternMetrics) -> Self {
        Self {
            config,
            metrics,
            live_cells: 0,
        }
    }

    fn step(&mut self) -> Result<(), PatternLimitFact> {
        let attempted =
            self.metrics
                .specialization_steps
                .checked_add(1)
                .ok_or(PatternLimitFact {
                    resource: PatternLimit::SpecializationSteps,
                    limit: self.config.max_specialization_steps,
                    attempted: usize::MAX,
                })?;
        if attempted > self.config.max_specialization_steps {
            return Err(PatternLimitFact {
                resource: PatternLimit::SpecializationSteps,
                limit: self.config.max_specialization_steps,
                attempted,
            });
        }
        self.metrics.specialization_steps = attempted;
        Ok(())
    }

    fn enter_cells(&mut self, amount: usize) -> Result<(), PatternLimitFact> {
        let attempted = self
            .live_cells
            .checked_add(amount)
            .ok_or(PatternLimitFact {
                resource: PatternLimit::LiveMatrixCells,
                limit: self.config.max_live_matrix_cells,
                attempted: usize::MAX,
            })?;
        if attempted > self.config.max_live_matrix_cells {
            return Err(PatternLimitFact {
                resource: PatternLimit::LiveMatrixCells,
                limit: self.config.max_live_matrix_cells,
                attempted,
            });
        }
        self.live_cells = attempted;
        self.metrics.maximum_live_matrix_cells =
            self.metrics.maximum_live_matrix_cells.max(attempted);
        Ok(())
    }

    fn leave_cells(&mut self, amount: usize) {
        self.live_cells = self.live_cells.saturating_sub(amount);
    }

    fn witness_node(&mut self) -> Result<(), PatternLimitFact> {
        let attempted = self
            .metrics
            .witness_nodes
            .checked_add(1)
            .ok_or(PatternLimitFact {
                resource: PatternLimit::WitnessNodes,
                limit: self.config.max_witness_nodes,
                attempted: usize::MAX,
            })?;
        if attempted > self.config.max_witness_nodes {
            return Err(PatternLimitFact {
                resource: PatternLimit::WitnessNodes,
                limit: self.config.max_witness_nodes,
                attempted,
            });
        }
        self.metrics.witness_nodes = attempted;
        Ok(())
    }
}

fn useful(
    matrix: &[Vec<Pattern>],
    vector: &[Pattern],
    types: &[CanonicalType],
    environment: &SourceEnvironment,
    budget: &mut Budget,
) -> Result<Option<Vec<Pattern>>, PatternLimitFact> {
    let cells = matrix
        .iter()
        .try_fold(0_usize, |total, row| total.checked_add(row.len()))
        .and_then(|total| total.checked_add(vector.len()))
        .and_then(|total| total.checked_add(types.len()))
        .ok_or(PatternLimitFact {
            resource: PatternLimit::LiveMatrixCells,
            limit: budget.config.max_live_matrix_cells,
            attempted: usize::MAX,
        })?;
    budget.enter_cells(cells)?;
    let result = useful_inner(matrix, vector, types, environment, budget);
    budget.leave_cells(cells);
    result
}

fn useful_inner(
    matrix: &[Vec<Pattern>],
    vector: &[Pattern],
    types: &[CanonicalType],
    environment: &SourceEnvironment,
    budget: &mut Budget,
) -> Result<Option<Vec<Pattern>>, PatternLimitFact> {
    budget.step()?;
    if vector.is_empty() {
        return Ok(matrix.is_empty().then(Vec::new));
    }
    let head_type = &types[0];
    let tail_types = &types[1..];
    match &vector[0] {
        Pattern::Constructor(constructor, arguments) => {
            let specialized = specialize_matrix(matrix, constructor, budget)?;
            let mut specialized_vector = arguments.to_vec();
            specialized_vector.extend_from_slice(&vector[1..]);
            let mut specialized_types = constructor.fields.to_vec();
            specialized_types.extend_from_slice(tail_types);
            let Some(witness) = useful(
                &specialized,
                &specialized_vector,
                &specialized_types,
                environment,
                budget,
            )?
            else {
                return Ok(None);
            };
            Ok(Some(rebuild(constructor, witness)))
        }
        Pattern::Wild => {
            if let Some(constructors) = constructors(head_type, environment) {
                for constructor in constructors {
                    budget.step()?;
                    let specialized = specialize_matrix(matrix, &constructor, budget)?;
                    let mut specialized_vector = vec![Pattern::Wild; constructor.fields.len()];
                    specialized_vector.extend_from_slice(&vector[1..]);
                    let mut specialized_types = constructor.fields.to_vec();
                    specialized_types.extend_from_slice(tail_types);
                    if let Some(witness) = useful(
                        &specialized,
                        &specialized_vector,
                        &specialized_types,
                        environment,
                        budget,
                    )? {
                        return Ok(Some(rebuild(&constructor, witness)));
                    }
                }
                Ok(None)
            } else {
                let default = default_matrix(matrix, budget)?;
                let Some(mut witness) =
                    useful(&default, &vector[1..], tail_types, environment, budget)?
                else {
                    return Ok(None);
                };
                witness.insert(0, Pattern::Wild);
                Ok(Some(witness))
            }
        }
    }
}

fn specialize_matrix(
    matrix: &[Vec<Pattern>],
    constructor: &Constructor,
    budget: &mut Budget,
) -> Result<Vec<Vec<Pattern>>, PatternLimitFact> {
    let mut output = Vec::new();
    for row in matrix {
        budget.step()?;
        let Some(head) = row.first() else {
            continue;
        };
        match head {
            Pattern::Wild => {
                let mut specialized = vec![Pattern::Wild; constructor.fields.len()];
                specialized.extend_from_slice(&row[1..]);
                output.push(specialized);
            }
            Pattern::Constructor(found, arguments) if found.key == constructor.key => {
                let mut specialized = arguments.to_vec();
                specialized.extend_from_slice(&row[1..]);
                output.push(specialized);
            }
            Pattern::Constructor(_, _) => {}
        }
    }
    Ok(output)
}

fn default_matrix(
    matrix: &[Vec<Pattern>],
    budget: &mut Budget,
) -> Result<Vec<Vec<Pattern>>, PatternLimitFact> {
    let mut output = Vec::new();
    for row in matrix {
        budget.step()?;
        if matches!(row.first(), Some(Pattern::Wild)) {
            output.push(row[1..].to_vec());
        }
    }
    Ok(output)
}

fn rebuild(constructor: &Constructor, witness: Vec<Pattern>) -> Vec<Pattern> {
    let arity = constructor.fields.len();
    let arguments = witness[..arity].to_vec().into_boxed_slice();
    let mut output = vec![Pattern::Constructor(constructor.clone(), arguments)];
    output.extend_from_slice(&witness[arity..]);
    output
}

fn render(pattern: &Pattern, budget: &mut Budget) -> Result<String, PatternLimitFact> {
    budget.witness_node()?;
    match pattern {
        Pattern::Wild => Ok("_".into()),
        Pattern::Constructor(constructor, arguments) => match &constructor.style {
            ConstructorStyle::Atom => Ok(constructor.display.to_string()),
            ConstructorStyle::Tuple => {
                let rendered = arguments
                    .iter()
                    .map(|argument| render(argument, budget))
                    .collect::<Result<Vec<_>, _>>()?;
                if constructor.display.as_ref() == "tuple" {
                    let suffix = if rendered.len() == 1 { "," } else { "" };
                    Ok(format!("({}{suffix})", rendered.join(", ")))
                } else {
                    Ok(format!("{}({})", constructor.display, rendered.join(", ")))
                }
            }
            ConstructorStyle::Record(fields) => {
                let mut rendered = Vec::new();
                let mut has_wild = false;
                for (field, argument) in fields.iter().zip(arguments) {
                    if argument == &Pattern::Wild {
                        has_wild = true;
                    } else {
                        rendered.push(format!("{field}: {}", render(argument, budget)?));
                    }
                }
                if has_wild {
                    rendered.push("..".into());
                }
                Ok(format!(
                    "{} {{ {} }}",
                    constructor.display,
                    rendered.join(", ")
                ))
            }
        },
    }
}
