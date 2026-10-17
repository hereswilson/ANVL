use super::*;

/// One checked use of a named function, with arguments in declaration order.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckedFunctionUse {
    pub(super) expression: Box<str>,
    pub(super) owner: Box<str>,
    pub(super) definition: Box<str>,
    pub(super) arguments: Box<[CanonicalType]>,
}

impl CheckedFunctionUse {
    pub fn expression(&self) -> &str {
        &self.expression
    }

    pub fn owner(&self) -> &str {
        &self.owner
    }

    pub fn definition(&self) -> &str {
        &self.definition
    }

    pub fn arguments(&self) -> &[CanonicalType] {
        &self.arguments
    }
}

pub(super) fn instantiate_canonical(
    ty: &CanonicalType,
    arguments: &[Option<CanonicalType>],
) -> Option<CanonicalType> {
    Some(match ty {
        CanonicalType::Parameter { ordinal } => arguments.get(*ordinal as usize)?.clone()?,
        CanonicalType::Nominal {
            symbol,
            arguments: nested,
        } => CanonicalType::Nominal {
            symbol: symbol.clone(),
            arguments: nested
                .iter()
                .map(|ty| instantiate_canonical(ty, arguments))
                .collect::<Option<Box<[_]>>>()?,
        },
        CanonicalType::Tuple(elements) => CanonicalType::Tuple(
            elements
                .iter()
                .map(|ty| instantiate_canonical(ty, arguments))
                .collect::<Option<Box<[_]>>>()?,
        ),
        CanonicalType::Array { element, length } => CanonicalType::Array {
            element: Box::new(instantiate_canonical(element, arguments)?),
            length: *length,
        },
        CanonicalType::Function {
            parameters,
            result,
            effects,
        } => CanonicalType::Function {
            parameters: parameters
                .iter()
                .map(|parameter| {
                    Some(FunctionParameter {
                        mode: parameter.mode,
                        ty: instantiate_canonical(&parameter.ty, arguments)?,
                    })
                })
                .collect::<Option<Box<[_]>>>()?,
            result: Box::new(instantiate_canonical(result, arguments)?),
            effects: effects.clone(),
        },
        CanonicalType::Primitive(_) => ty.clone(),
    })
}

pub(super) fn parameters_fit(ty: &CanonicalType, arity: usize) -> bool {
    let mut pending = vec![ty];
    while let Some(ty) = pending.pop() {
        match ty {
            CanonicalType::Parameter { ordinal } if *ordinal as usize >= arity => return false,
            CanonicalType::Nominal { arguments, .. } | CanonicalType::Tuple(arguments) => {
                pending.extend(arguments.iter())
            }
            CanonicalType::Array { element, .. } => pending.push(element),
            CanonicalType::Function {
                parameters, result, ..
            } => {
                pending.extend(parameters.iter().map(|parameter| &parameter.ty));
                pending.push(result);
            }
            _ => {}
        }
    }
    true
}

pub(super) fn collect_canonical_evidence(
    template: &CanonicalType,
    actual: &CanonicalType,
    expression: &str,
    substitutions: &mut [Option<CanonicalType>],
    checker: &mut TypeChecker,
) -> bool {
    if !checker.charge_operations(1) {
        return false;
    }
    let pairs = match (template, actual) {
        (CanonicalType::Parameter { ordinal }, actual) => {
            return checker.collect_evidence(
                &TypeTemplate::Parameter(*ordinal),
                actual,
                expression,
                substitutions,
            );
        }
        (
            CanonicalType::Nominal {
                symbol: left,
                arguments: lp,
            },
            CanonicalType::Nominal {
                symbol: right,
                arguments: rp,
            },
        ) if left == right && lp.len() == rp.len() => lp.iter().zip(rp.iter()).collect::<Vec<_>>(),
        (CanonicalType::Tuple(left), CanonicalType::Tuple(right)) if left.len() == right.len() => {
            left.iter().zip(right.iter()).collect()
        }
        (
            CanonicalType::Array {
                element: left,
                length: ll,
            },
            CanonicalType::Array {
                element: right,
                length: rl,
            },
        ) if ll == rl => vec![(left.as_ref(), right.as_ref())],
        (
            CanonicalType::Function {
                parameters: lp,
                result: lr,
                effects: le,
            },
            CanonicalType::Function {
                parameters: rp,
                result: rr,
                effects: re,
            },
        ) if le == re
            && lp.len() == rp.len()
            && lp.iter().zip(rp.iter()).all(|(l, r)| l.mode == r.mode) =>
        {
            lp.iter()
                .zip(rp.iter())
                .map(|(l, r)| (&l.ty, &r.ty))
                .chain(std::iter::once((lr.as_ref(), rr.as_ref())))
                .collect()
        }
        _ if template == actual => return true,
        _ => {
            checker.emit(
                "T3001",
                expression,
                Some(template.clone()),
                Some(actual.clone()),
                true,
            );
            return false;
        }
    };
    pairs.into_iter().all(|(template, actual)| {
        collect_canonical_evidence(template, actual, expression, substitutions, checker)
    })
}

// Effects are checked against the complete contextual type in the real pass.
pub(super) fn source_evidence_type(
    template: &TypeTemplate,
    mut actual: CanonicalType,
) -> CanonicalType {
    if let (
        TypeTemplate::Canonical(CanonicalType::Function {
            effects: expected, ..
        }),
        CanonicalType::Function { effects, .. },
    ) = (template, &mut actual)
    {
        *effects = expected.clone();
    }
    actual
}

pub(super) fn function_value_arguments(
    function: &SourceFunction,
    expected: Option<&CanonicalType>,
    expression: &str,
    checker: &mut TypeChecker,
) -> Option<Box<[CanonicalType]>> {
    if function.generic.generic_names.is_empty() {
        return Some(Box::new([]));
    }
    let Some(CanonicalType::Function {
        parameters, result, ..
    }) = expected
    else {
        checker.emit("T3004", expression, expected.cloned(), None, true);
        return None;
    };
    if parameters.len() != function.generic.parameters.len()
        || parameters
            .iter()
            .zip(function.generic.parameter_modes.iter())
            .any(|(p, m)| p.mode != *m)
    {
        checker.emit(
            "T3001",
            expression,
            expected.cloned(),
            Some(function.canonical.clone()),
            true,
        );
        return None;
    }
    if !checker.begin_inference(function.generic.generic_names.len()) {
        return None;
    }
    let mut substitutions = vec![None; function.generic.generic_names.len()];
    let valid = function
        .generic
        .parameters
        .iter()
        .zip(parameters.iter())
        .all(|(template, parameter)| {
            checker.collect_evidence(template, &parameter.ty, expression, &mut substitutions)
        })
        && checker.collect_evidence(
            &function.generic.result,
            result,
            expression,
            &mut substitutions,
        );
    checker.end_inference(function.generic.generic_names.len());
    if !valid {
        return None;
    }
    if let Some(ordinal) = substitutions.iter().position(Option::is_none) {
        checker.emit_for_parameter(ordinal as u32, "T3004", expression, expected.cloned(), None);
        return None;
    }
    substitutions.into_iter().collect()
}

type Parameter = (Box<str>, u32);
type FlowGraph = BTreeMap<Parameter, Vec<(Parameter, bool)>>;

pub(super) fn validate_source_types(
    resolved: &ResolvedGraph,
    nodes: &DeclarationNodes,
    checker: &mut TypeChecker,
) {
    for module in resolved.modules() {
        conversion::validate_import_names(module, resolved, checker);
        let Some(declarations) =
            nodes.get(&(module.package_id().into(), module.module_path().into()))
        else {
            continue;
        };
        for symbol in module.symbols() {
            let Some(declaration) = declarations.get(symbol.name()) else {
                continue;
            };
            conversion::validate_binding_names(symbol, declaration, module, checker);
            if symbol.kind() == DeclarationKind::Const
                && let Some(annotation) = child(declaration, SyntaxKind::Type)
                && annotation
                    .tokens()
                    .any(|token| token.leaf_kind() == LeafKind::Token(TokenKind::Underscore))
            {
                let previous = checker.current_declaration.replace(symbol.id().into());
                checker.emit_reason(
                    "T3001",
                    &expression_id(module.module_path(), &annotation),
                    "constant_requires_closed_type",
                );
                checker.current_declaration = previous;
                continue;
            }
            let generics = generic_names(declaration);
            let mut types = Vec::new();
            descendants(declaration, SyntaxKind::PrimaryType, &mut types);
            for ty in types {
                if !checker.charge_operations(1) {
                    return;
                }
                let Some(path) = child(&ty, SyntaxKind::Path) else {
                    continue;
                };
                let name = path.text().replace(char::is_whitespace, "");
                let local = name.rsplit("::").next().unwrap_or(&name);
                let target = module.symbol(local).or_else(|| {
                    module.binding(local).and_then(|binding| {
                        resolved
                            .modules()
                            .iter()
                            .flat_map(|module| module.symbols())
                            .find(|symbol| symbol.id() == binding.target_id())
                    })
                });
                let arity = if generics.iter().any(|generic| generic.as_ref() == name)
                    || PrimitiveType::parse(&name).is_some()
                {
                    Some(0)
                } else if let Some(target) = target.filter(|symbol| {
                    matches!(
                        symbol.kind(),
                        DeclarationKind::Struct | DeclarationKind::Enum | DeclarationKind::Type
                    )
                }) {
                    Some(target.generic_arity())
                } else {
                    PRELUDE_NOMINAL_TYPES
                        .iter()
                        .find(|nominal| nominal.name == local)
                        .map(|nominal| nominal.generic_arity)
                };
                let count = child(&ty, SyntaxKind::TypeArguments)
                    .map_or(0, |arguments| children(&arguments, SyntaxKind::Type).len());
                let code = match arity {
                    None => Some(if target.is_some() { "T3001" } else { "N2001" }),
                    Some(arity) if arity != count => Some("T3001"),
                    _ => None,
                };
                if let Some(code) = code {
                    let previous = checker.current_declaration.replace(symbol.id().into());
                    checker.emit(
                        code,
                        &expression_id(module.module_path(), &path),
                        None,
                        None,
                        true,
                    );
                    checker.current_declaration = previous;
                }
            }
        }
    }
}

pub(super) fn rejected_graph(
    inputs: &[ModuleInput<'_>],
    resolved: &ResolvedGraph,
    checker: TypeChecker,
    pointer_width: u16,
) -> CheckedGraph {
    CheckedGraph {
        target_pointer_width: pointer_width,
        nominal_definitions: Vec::new().into(),
        nominal_type_depth: checker.limits.max_type_depth,
        declarations: Box::new([]),
        constants: Box::new([]),
        operators: Box::new([]),
        expressions: Box::new([]),
        operations: Box::new([]),
        diagnostics: checker.diagnostics.into_boxed_slice(),
        holes: checker.holes.into_boxed_slice(),
        build_accepted: false,
        metrics: checker.metrics,
        const_metrics: ConstMetrics::default(),
        pattern_metrics: checker.pattern_metrics,
        effect_metrics: checker.effect_state.metrics(),
        lowering_facts: CheckedLoweringFacts::default(),
        source_snapshots: Arc::new(
            inputs
                .iter()
                .map(|input| {
                    (
                        (input.package_id.into(), input.module_path.into()),
                        source_snapshot(*input, resolved.trusted_log_stream()),
                    )
                })
                .collect(),
        ),
        trusted_log_stream: resolved.trusted_log_stream().cloned(),
        external_functions: BTreeMap::new(),
    }
}

pub(super) fn check_cycles(checker: &mut TypeChecker) {
    let mut graph: FlowGraph = BTreeMap::new();
    let mut uses = checker
        .source_function_uses
        .iter()
        .map(|(id, site)| (id.clone(), site.clone()))
        .collect::<Vec<_>>();
    uses.sort_by_key(|(_, site)| {
        (
            site.expression
                .rsplit(':')
                .nth(1)
                .and_then(|start| start.parse::<usize>().ok())
                .unwrap_or(0),
            site.expression.clone(),
        )
    });
    for (_, site) in uses {
        for (destination, argument) in site.arguments.iter().enumerate() {
            let mut pending = vec![(argument, false)];
            while let Some((ty, grows)) = pending.pop() {
                if !checker.charge_operations(1) {
                    return;
                }
                match ty {
                    CanonicalType::Parameter { ordinal } => {
                        let from = (site.owner.clone(), *ordinal);
                        let to = (site.definition.clone(), destination as u32);
                        if closes_growing_cycle(&graph, &from, &to, grows, checker) {
                            let previous = checker.current_declaration.replace(site.owner.clone());
                            checker.emit_reason(
                                "T3008",
                                &site.expression,
                                "growing_instantiation_cycle",
                            );
                            checker.current_declaration = previous;
                            return;
                        }
                        if checker.exhausted {
                            return;
                        }
                        let edges = graph.entry(from).or_default();
                        if !edges.contains(&(to.clone(), grows)) {
                            edges.push((to, grows));
                        }
                    }
                    CanonicalType::Nominal { arguments, .. } | CanonicalType::Tuple(arguments) => {
                        pending.extend(arguments.iter().map(|ty| (ty, true)))
                    }
                    CanonicalType::Array { element, .. } => pending.push((element, true)),
                    CanonicalType::Function {
                        parameters, result, ..
                    } => {
                        pending.extend(parameters.iter().map(|p| (&p.ty, true)));
                        pending.push((result, true));
                    }
                    CanonicalType::Primitive(_) => {}
                }
            }
        }
    }
}

fn closes_growing_cycle(
    graph: &FlowGraph,
    from: &Parameter,
    to: &Parameter,
    grows: bool,
    checker: &mut TypeChecker,
) -> bool {
    let mut pending = vec![(to.clone(), grows)];
    let mut visited = BTreeSet::new();
    while let Some((node, grew)) = pending.pop() {
        if !checker.charge_operations(1) {
            return false;
        }
        if &node == from && grew {
            return true;
        }
        if visited.insert((node.clone(), grew))
            && let Some(edges) = graph.get(&node)
        {
            pending.extend(
                edges
                    .iter()
                    .map(|(next, grows)| (next.clone(), grew || *grows)),
            );
        }
    }
    false
}

// Preserve static instantiation edges without adding dead-code effects or loop exits.
pub(super) fn collect_unreachable_calls(
    nodes: impl Iterator<Item = SyntaxNode>,
    module: &ResolvedModule,
    generics: &[Box<str>],
    environment: &SourceEnvironment,
    checker: &mut TypeChecker,
) {
    if checker.exhausted {
        return;
    }
    let remaining = checker
        .limits
        .max_operations
        .saturating_sub(checker.metrics.operations);
    if remaining == 0 {
        checker.exhaust(TypeLimit::Operations);
        return;
    }
    let mut limits = checker.limits;
    limits.max_operations = remaining;
    let mut probe = TypeChecker::new(limits, checker.mode).expect("bounded source probe");
    probe.current_declaration = checker.current_declaration.clone();
    probe.live_inference_variables = checker.live_inference_variables;
    probe.pattern_config = checker.pattern_config;
    let mut environment = environment.clone();
    environment.loop_results = environment
        .loop_results
        .iter()
        .map(|result| std::rc::Rc::new(std::cell::RefCell::new(result.borrow().clone())))
        .collect();
    for node in nodes {
        match syntax_kind(&node) {
            Some(SyntaxKind::Statement) => {
                check_source_statement(&node, module, generics, &mut environment, &mut probe);
            }
            Some(SyntaxKind::Expression) => {
                check_source_expression(
                    &node,
                    None,
                    module,
                    generics,
                    &mut environment,
                    &mut probe,
                );
            }
            _ => {}
        }
    }
    if !checker.charge_operations(probe.metrics.operations) {
        return;
    }
    if probe.exhausted {
        checker.exhaust(TypeLimit::Operations);
        return;
    }
    checker
        .source_function_uses
        .extend(probe.source_function_uses);
}
