use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum PreludeOperation {
    Pure,
    InfallibleAllocation,
    FallibleAllocation,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct EffectSet(u8);

impl EffectSet {
    fn from_effects(effects: &[Effect]) -> Self {
        effects
            .iter()
            .copied()
            .fold(Self::default(), |mut set, effect| {
                set.insert(effect);
                set
            })
    }

    fn insert(&mut self, effect: Effect) -> bool {
        let bit = match effect {
            Effect::Alloc => 1,
            Effect::Io => 2,
            Effect::Panic => 4,
        };
        let changed = self.0 & bit == 0;
        self.0 |= bit;
        changed
    }

    fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    fn difference(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    fn contains(self, effect: Effect) -> bool {
        self.union(Self::from_effects(&[effect])) == self
    }

    fn effects(self) -> Box<[Effect]> {
        [Effect::Alloc, Effect::Io, Effect::Panic]
            .into_iter()
            .filter(|effect| self.contains(*effect))
            .collect()
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Origin {
    place: SourceExpressionId,
    expression: Box<str>,
    callee: Option<Box<str>>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ContractPhase {
    Requires,
    Ensures,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ContractStatus {
    Proved,
    Checked,
}

#[derive(Clone, Debug, PartialEq)]
struct ContractFact {
    source_id: SourceExpressionId,
    phase: ContractPhase,
    status: ContractStatus,
    expression: Box<str>,
}

#[derive(Clone, Debug, PartialEq)]
struct AllocationFact {
    source_id: SourceExpressionId,
    expression: Box<str>,
    fallibility: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
struct FunctionFact {
    declared: Option<EffectSet>,
    direct: EffectSet,
    inferred: EffectSet,
    /// The first call of each function, in source order.
    calls: BTreeMap<Box<str>, (SourceExpressionId, Box<str>)>,
    origins: BTreeMap<Effect, Origin>,
    contracts: Vec<ContractFact>,
    allocations: Vec<AllocationFact>,
}

#[derive(Clone, Debug, PartialEq)]
struct InclusionConstraint {
    actual_symbol: Box<str>,
    allowed: EffectSet,
    expression: Box<str>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct State {
    current: Option<Box<str>>,
    functions: BTreeMap<Box<str>, FunctionFact>,
    inclusions: Vec<InclusionConstraint>,
    metrics: EffectMetrics,
}

impl State {
    pub(super) fn for_function(&self, symbol: &str) -> Self {
        let (key, fact) = self
            .functions
            .get_key_value(symbol)
            .expect("registered source function");
        Self {
            functions: [(key.clone(), fact.clone())].into_iter().collect(),
            ..Self::default()
        }
    }

    pub(super) fn merge_body(&mut self, other: Self) {
        for (key, fact) in other.functions {
            self.functions.insert(key, fact);
        }
        self.inclusions.extend(other.inclusions);
        self.metrics.functions += other.metrics.functions;
        self.metrics.call_edges += other.metrics.call_edges;
        self.metrics.effect_insertions += other.metrics.effect_insertions;
        self.metrics.worklist_visits += other.metrics.worklist_visits;
    }

    pub(super) fn checked_contracts(&self) -> BTreeMap<SourceExpressionId, CheckedContract> {
        self.functions
            .values()
            .flat_map(|function| &function.contracts)
            .map(|contract| {
                (
                    contract.source_id,
                    CheckedContract {
                        phase: match contract.phase {
                            ContractPhase::Requires => CheckedContractPhase::Requires,
                            ContractPhase::Ensures => CheckedContractPhase::Ensures,
                        },
                        proved: contract.status == ContractStatus::Proved,
                    },
                )
            })
            .collect()
    }

    pub(super) fn metrics(&self) -> EffectMetrics {
        let mut metrics = self.metrics;
        for fact in self.functions.values() {
            for contract in &fact.contracts {
                match contract.status {
                    ContractStatus::Proved => metrics.contracts_proved += 1,
                    ContractStatus::Checked => metrics.contracts_checked += 1,
                }
                match contract.phase {
                    ContractPhase::Requires | ContractPhase::Ensures => {}
                }
            }
            for allocation in &fact.allocations {
                if allocation.expression.is_empty() {
                    continue;
                }
                match allocation.fallibility {
                    "resource_abort" => metrics.infallible_allocations += 1,
                    "alloc_error_result" => metrics.fallible_allocations += 1,
                    _ => {}
                }
            }
        }
        metrics
    }
}

impl TypeChecker {
    pub(super) fn begin_effect_function(&mut self, symbol: &str) {
        self.effect_state.current = Some(symbol.into());
    }

    pub(super) fn end_effect_function(&mut self) {
        self.effect_state.current = None;
    }

    pub(super) fn observe_effect(&mut self, effect: Effect, expression: &SourceExpressionId) {
        if !self.charge_operations(1) {
            return;
        }
        self.source_effects
            .entry(expression.into())
            .or_default()
            .insert(effect);
        let Some(symbol) = self.effect_state.current.as_ref() else {
            return;
        };
        let fact = self.effect_state.functions.get_mut(symbol).unwrap();
        if fact.direct.insert(effect) {
            self.effect_state.metrics.effect_insertions += 1;
        }
        // Operands are not always checked in source order.
        let known = fact.origins.get(&effect);
        if known.is_none_or(|known| *expression < known.place) {
            let origin = Origin {
                place: *expression,
                expression: expression.expression_text(&self.source_modules),
                callee: None,
            };
            fact.origins.insert(effect, origin);
        }
    }

    pub(super) fn observe_call(&mut self, callee: &str, expression: &SourceExpressionId) {
        if !self.charge_operations(1) {
            return;
        }
        let Some(symbol) = self.effect_state.current.as_ref() else {
            return;
        };
        let calls = &mut self.effect_state.functions.get_mut(symbol).unwrap().calls;
        let known = calls.get(callee);
        if known.is_none_or(|(place, _)| expression < place) {
            let text = expression.expression_text(&self.source_modules);
            if calls.insert(callee.into(), (*expression, text)).is_none() {
                self.effect_state.metrics.call_edges += 1;
            }
        }
    }

    pub(super) fn observe_function_value_effects(
        &mut self,
        effects: &[Effect],
        expression: &SourceExpressionId,
    ) {
        for effect in effects {
            self.observe_effect(*effect, expression);
        }
    }

    pub(super) fn observe_allocation(
        &mut self,
        operation: PreludeOperation,
        expression: &SourceExpressionId,
    ) {
        let fallibility = match operation {
            PreludeOperation::Pure => return,
            PreludeOperation::InfallibleAllocation => "resource_abort",
            PreludeOperation::FallibleAllocation => "alloc_error_result",
        };
        if !self.charge_operations(1) {
            return;
        }
        let Some(symbol) = self.effect_state.current.as_ref() else {
            return;
        };
        self.effect_state
            .functions
            .get_mut(symbol)
            .unwrap()
            .allocations
            .push(AllocationFact {
                source_id: *expression,
                expression: expression.expression_text(&self.source_modules),
                fallibility,
            });
    }

    pub(super) fn defer_function_inclusion(
        &mut self,
        actual_symbol: &str,
        allowed: &[Effect],
        expression: &SourceExpressionId,
    ) {
        self.effect_state.inclusions.push(InclusionConstraint {
            actual_symbol: actual_symbol.into(),
            allowed: EffectSet::from_effects(allowed),
            expression: expression.expression_text(&self.source_modules),
        });
    }

    fn record_contract(
        &mut self,
        phase: ContractPhase,
        status: ContractStatus,
        expression: &SourceExpressionId,
    ) {
        if !self.charge_operations(1) {
            return;
        }
        let Some(symbol) = self.effect_state.current.as_ref() else {
            return;
        };
        self.effect_state
            .functions
            .get_mut(symbol)
            .unwrap()
            .contracts
            .push(ContractFact {
                source_id: *expression,
                phase,
                status,
                expression: expression.expression_text(&self.source_modules),
            });
    }
}

pub(super) fn validate_clauses(
    function: &SyntaxNode,
    clauses: &[SyntaxNode],
    public: bool,
    module: &ResolvedModule,
    checker: &mut TypeChecker,
) {
    if public && child(function, SyntaxKind::EffectClause).is_none() {
        checker.emit_reason(
            "E5003",
            &expression_id(module, function),
            "missing_public_clause",
        );
    }
    for clause in clauses {
        let mut seen = BTreeSet::new();
        for name in children(clause, SyntaxKind::EffectName) {
            let text = name.code();
            let id = expression_id(module, &name);
            if !matches!(text.as_str(), "alloc" | "io" | "panic") {
                checker.emit_reason("E5003", &id, "unknown_effect");
            } else if !seen.insert(text) {
                checker.emit_reason("E5003", &id, "duplicate_effect");
            }
        }
    }
}

pub(super) fn register_external_function(function: &SourceFunction, checker: &mut TypeChecker) {
    let effects = EffectSet::from_effects(&function.generic.effects);
    checker.effect_state.functions.insert(
        function.generic.symbol().into(),
        FunctionFact {
            declared: Some(effects),
            direct: effects,
            inferred: effects,
            calls: BTreeMap::new(),
            origins: BTreeMap::new(),
            contracts: Vec::new(),
            allocations: Vec::new(),
        },
    );
    checker.effect_state.metrics.functions += 1;
}

pub(super) fn register_function(function: &SourceFunction, checker: &mut TypeChecker) {
    let node = function.node.as_ref().expect("source function has syntax");
    let declared = child(node, SyntaxKind::EffectClause)
        .is_some()
        .then(|| EffectSet::from_effects(&function.generic.effects));
    let has_contract = function
        .node
        .as_ref()
        .unwrap()
        .children()
        .any(|node| syntax_kind(&node) == Some(SyntaxKind::ContractClause));
    let mut direct = EffectSet::default();
    let mut origins = BTreeMap::new();
    if has_contract {
        direct.insert(Effect::Panic);
        let span = node.text_range();
        origins.insert(
            Effect::Panic,
            Origin {
                // Before everything inside the function.
                place: SourceExpressionId::new(0, span.start, span.end),
                expression: format!("contract:{:020}:{:020}", span.start, span.end).into(),
                callee: None,
            },
        );
    }
    checker.effect_state.functions.insert(
        function.generic.symbol().into(),
        FunctionFact {
            declared,
            direct,
            inferred: direct,
            calls: BTreeMap::new(),
            origins,
            contracts: Vec::new(),
            allocations: Vec::new(),
        },
    );
    checker.effect_state.metrics.functions += 1;
}

pub(super) fn check_contracts(
    function: &SourceFunction,
    module: &ResolvedModule,
    environment: &SourceEnvironment,
    checker: &mut TypeChecker,
) {
    let node = function.node.as_ref().expect("source function has syntax");
    let mut saw_ensures = false;
    for clause in children(node, SyntaxKind::ContractClause) {
        let requires = clause
            .tokens()
            .any(|token| token.leaf_kind() == LeafKind::Token(TokenKind::KwRequires));
        let phase = if requires {
            ContractPhase::Requires
        } else {
            saw_ensures = true;
            ContractPhase::Ensures
        };
        let id = expression_id(module, &clause);
        if requires && saw_ensures {
            checker.emit_reason("C6002", &id, "phase_order");
            continue;
        }
        let Some(expression) = child(&clause, SyntaxKind::ContractExpression) else {
            continue;
        };
        if requires && references_name(&expression, "result") {
            checker.emit_reason("C6002", &id, "result_scope");
            continue;
        }
        if let Some(reason) = forbidden_contract_reason(&expression) {
            checker.emit_reason("E5002", &id, reason);
            continue;
        }
        let mut contract_environment = environment.clone();
        if phase == ContractPhase::Ensures
            && let Ok(result) = function.generic.result.canonical_parameterized()
        {
            contract_environment.values.insert("result".into(), result);
            // The implicit result follows formal parameters in their scope;
            // body-local scopes cannot change the contract's binder identity.
            let descriptor = CheckedBinderDescriptor::new(
                function.generic.symbol(),
                0,
                function.generic.parameters.len() as u32,
            );
            contract_environment
                .local_binders
                .insert("result".into(), descriptor.clone());
            Arc::make_mut(&mut contract_environment.functions).remove("result");
            Arc::make_mut(&mut contract_environment.constant_symbols).remove("result");
            checker
                .source_contract_results
                .insert(function.generic.symbol().into(), descriptor);
        }
        let diagnostics_before = checker.diagnostics.len();
        checker.in_contract = true;
        let checked = check_source_expression(
            &expression,
            Some(&CanonicalType::Primitive(PrimitiveType::Bool)),
            module,
            &function.generic.generic_names,
            &mut contract_environment,
            checker,
        );
        checker.in_contract = false;
        for diagnostic in &mut checker.diagnostics[diagnostics_before..] {
            if matches!(diagnostic.code, "T3001" | "T3003") {
                diagnostic.code = "T3030";
            }
        }
        if checked.is_some() && checker.diagnostics.len() == diagnostics_before {
            let status = if exact_bool(&expression, &contract_environment) == Some(true) {
                ContractStatus::Proved
            } else {
                ContractStatus::Checked
            };
            checker.record_contract(phase, status, &id);
        }
    }
}

fn references_name(node: &SyntaxNode, expected: &str) -> bool {
    (syntax_kind(node) == Some(SyntaxKind::Path)
        && pattern::path_segments(node).join("::") == expected)
        || node
            .children()
            .any(|child| references_name(&child, expected))
}

fn forbidden_contract_reason(node: &SyntaxNode) -> Option<&'static str> {
    #[derive(Default)]
    struct Seen {
        loops: bool,
        mutation: bool,
        ownership: bool,
        panic: bool,
        calls: bool,
        propagation: bool,
    }
    fn visit(node: &SyntaxNode, seen: &mut Seen) {
        match syntax_kind(node) {
            Some(
                SyntaxKind::LoopExpression
                | SyntaxKind::WhileExpression
                | SyntaxKind::ForExpression,
            ) => seen.loops = true,
            Some(SyntaxKind::AssignmentStatement) => seen.mutation = true,
            Some(SyntaxKind::CallSuffix) => seen.calls = true,
            Some(SyntaxKind::TrySuffix) => seen.propagation = true,
            _ => {}
        }
        for element in node.children_with_tokens() {
            match element {
                SyntaxElement::Node(child) => visit(&child, seen),
                SyntaxElement::Token(token) => match token.leaf_kind() {
                    LeafKind::Token(TokenKind::KwTake | TokenKind::KwInout) => {
                        seen.ownership = true
                    }
                    LeafKind::Token(TokenKind::KwAssert | TokenKind::KwPanic) => seen.panic = true,
                    _ => {}
                },
            }
        }
    }
    let mut seen = Seen::default();
    visit(node, &mut seen);
    if seen.loops {
        return Some("loop");
    }
    if seen.mutation {
        return Some("mutation");
    }
    if seen.ownership {
        return Some("ownership");
    }
    if seen.panic {
        return Some("panic");
    }
    if seen.calls {
        let text = node.code();
        return Some(
            if text.contains("box(")
                || text.contains("try_box(")
                || text.contains("text::clone(")
                || text.contains("text::from_char(")
                || text.contains("text::try_clone(")
                || text.contains("text::concat(")
                || text.contains("text::try_concat(")
                || text.contains("text::slice(")
            {
                "alloc"
            } else {
                "call"
            },
        );
    }
    seen.propagation.then_some("propagation")
}

pub(super) fn known_usize(node: &SyntaxNode, environment: &SourceEnvironment) -> Option<u128> {
    exact_integer(node, environment).and_then(|value| u128::try_from(value).ok())
}

pub(super) fn check_typed_function_value(
    actual: &CanonicalType,
    expected: &CanonicalType,
    expression: &SourceExpressionId,
    checker: &mut TypeChecker,
) -> Option<CanonicalType> {
    if let (
        CanonicalType::Function {
            parameters: ap,
            result: ar,
            effects: ae,
        },
        CanonicalType::Function {
            parameters: ep,
            result: er,
            effects: ee,
        },
    ) = (actual, expected)
        && same_view((ap, ar), (ep, er))
    {
        let excess = EffectSet::from_effects(ae).difference(EffectSet::from_effects(ee));
        if excess.0 == 0 {
            return checker.accept(viewed(actual, expected));
        }
        checker.emit_effect(
            expression,
            "function_effect_inclusion",
            excess.effects(),
            vec![expression.expression_text(&checker.source_modules)].into_boxed_slice(),
        );
        return None;
    }
    checker.check_value(actual, expected, expression)
}

pub(super) fn check_function_value(
    function: &SourceFunction,
    expected: &CanonicalType,
    expression: &SourceExpressionId,
    checker: &mut TypeChecker,
) -> Option<CanonicalType> {
    let CanonicalType::Function {
        parameters: actual_parameters,
        result: actual_result,
        effects: actual_effects,
    } = &function.canonical
    else {
        return checker.check_value(&function.canonical, expected, expression);
    };
    let CanonicalType::Function {
        parameters: expected_parameters,
        result: expected_result,
        effects: expected_effects,
    } = expected
    else {
        return checker.check_value(&function.canonical, expected, expression);
    };
    if !same_view(
        (actual_parameters, actual_result),
        (expected_parameters, expected_result),
    ) {
        checker.emit(
            "T3001",
            expression,
            Some(expected.clone()),
            Some(function.canonical.clone()),
            true,
        );
        return None;
    }
    if function.prelude.is_some() {
        let excess = EffectSet::from_effects(actual_effects)
            .difference(EffectSet::from_effects(expected_effects));
        if excess.0 != 0 {
            checker.emit_effect(
                expression,
                "function_effect_inclusion",
                excess.effects(),
                vec![
                    function.generic.symbol().into(),
                    expression.expression_text(&checker.source_modules),
                ]
                .into_boxed_slice(),
            );
            return None;
        }
    } else {
        checker.defer_function_inclusion(function.generic.symbol(), expected_effects, expression);
    }
    checker.accept(viewed(&function.canonical, expected))
}

type FunctionParts<'a> = (&'a [FunctionParameter], &'a CanonicalType);

/// Whether a function takes and gives what is asked for. Its effects are another question.
fn same_view(own: FunctionParts, asked: FunctionParts) -> bool {
    own.0.len() == asked.0.len()
        && std::iter::zip(own.0, asked.0)
            .all(|(own, asked)| own.mode == asked.mode && own.ty.answers(&asked.ty))
        && own.1.answers(asked.1)
}

/// The type of a function where `expected` is asked for: with its effects, and with the
/// function's own types where it leaves them open.
fn viewed(own: &CanonicalType, expected: &CanonicalType) -> CanonicalType {
    if !expected.is_open() {
        return expected.clone();
    }
    let mut ty = own.clone();
    if let (
        CanonicalType::Function { effects, .. },
        CanonicalType::Function {
            effects: allowed, ..
        },
    ) = (&mut ty, expected)
    {
        *effects = allowed.clone();
    }
    ty
}

fn integer_primitive(ty: &CanonicalType) -> Option<PrimitiveType> {
    match ty {
        CanonicalType::Primitive(
            primitive @ (PrimitiveType::I8
            | PrimitiveType::I16
            | PrimitiveType::I32
            | PrimitiveType::I64
            | PrimitiveType::I128
            | PrimitiveType::U8
            | PrimitiveType::U16
            | PrimitiveType::U32
            | PrimitiveType::U64
            | PrimitiveType::U128
            | PrimitiveType::Usize),
        ) => Some(*primitive),
        _ => None,
    }
}

fn exact_bool(node: &SyntaxNode, environment: &SourceEnvironment) -> Option<bool> {
    match syntax_kind(node)? {
        SyntaxKind::Expression
        | SyntaxKind::ContractExpression
        | SyntaxKind::Primary
        | SyntaxKind::Postfix
        | SyntaxKind::TupleOrGroup => {
            let mut children = node.children();
            let first = children.next()?;
            children
                .next()
                .is_none()
                .then(|| exact_bool(&first, environment))?
        }
        SyntaxKind::Literal => {
            if token_text(node, TokenKind::KwTrue).is_some() {
                return Some(true);
            }
            if token_text(node, TokenKind::KwFalse).is_some() {
                return Some(false);
            }
            None
        }
        SyntaxKind::Unary => {
            let value = exact_bool(&node.children().next()?, environment)?;
            direct_operator_symbols(node, 1)
                .iter()
                .rev()
                .try_fold(value, |value, symbol| {
                    (symbol.as_ref() == "!").then_some(!value)
                })
        }
        SyntaxKind::Additive
        | SyntaxKind::Multiplicative
        | SyntaxKind::Shift
        | SyntaxKind::BitAnd
        | SyntaxKind::BitOr
        | SyntaxKind::BitXor => {
            if !direct_operator_symbols(node, 2).is_empty() {
                return None;
            }
            let mut children = node.children();
            let first = children.next()?;
            children
                .next()
                .is_none()
                .then(|| exact_bool(&first, environment))?
        }
        SyntaxKind::LogicalAnd | SyntaxKind::LogicalOr => {
            let operands = node.children().collect::<Vec<_>>();
            let symbols = direct_operator_symbols(node, 2);
            if symbols.is_empty() {
                return exact_bool(operands.first()?, environment);
            }
            let mut value = exact_bool(&operands[0], environment)?;
            for (symbol, operand) in symbols.iter().zip(&operands[1..]) {
                let right = exact_bool(operand, environment)?;
                value = if symbol.as_ref() == "&&" {
                    value && right
                } else {
                    value || right
                };
            }
            Some(value)
        }
        SyntaxKind::Equality | SyntaxKind::Comparison => {
            let operands = node.children().collect::<Vec<_>>();
            let symbols = direct_operator_symbols(node, 2);
            if operands.len() == 1 && symbols.is_empty() {
                return exact_bool(&operands[0], environment);
            }
            if operands.len() != 2 || symbols.len() != 1 {
                return None;
            }
            if let (Some(left), Some(right)) = (
                exact_integer(&operands[0], environment),
                exact_integer(&operands[1], environment),
            ) {
                return Some(match symbols[0].as_ref() {
                    "==" => left == right,
                    "!=" => left != right,
                    "<" => left < right,
                    "<=" => left <= right,
                    ">" => left > right,
                    ">=" => left >= right,
                    _ => return None,
                });
            }
            let left = exact_bool(&operands[0], environment)?;
            let right = exact_bool(&operands[1], environment)?;
            Some(if symbols[0].as_ref() == "==" {
                left == right
            } else if symbols[0].as_ref() == "!=" {
                left != right
            } else {
                return None;
            })
        }
        SyntaxKind::PathPrimary => {
            let path = child(node, SyntaxKind::Path)?;
            let name = pattern::path_segments(&path).join("::");
            match environment.constant_values.get(name.as_str())?.as_ref() {
                ConstValue::Bool(value) => Some(*value),
                _ => None,
            }
        }
        _ => None,
    }
}

fn exact_integer(node: &SyntaxNode, environment: &SourceEnvironment) -> Option<i128> {
    match syntax_kind(node)? {
        SyntaxKind::Expression
        | SyntaxKind::Primary
        | SyntaxKind::Literal
        | SyntaxKind::Postfix
        | SyntaxKind::TupleOrGroup => {
            let mut children = node.children();
            let first = children.next()?;
            children
                .next()
                .is_none()
                .then(|| exact_integer(&first, environment))?
        }
        SyntaxKind::IntegerLiteral => {
            let literal = token_text(node, TokenKind::IntegerLiteral)?;
            i128::try_from(parse_integer(literal)?).ok()
        }
        SyntaxKind::PathPrimary => {
            let path = child(node, SyntaxKind::Path)?;
            let name = pattern::path_segments(&path).join("::");
            match environment.constant_values.get(name.as_str())?.as_ref() {
                ConstValue::Signed(value) => Some(*value),
                ConstValue::Unsigned(value) => i128::try_from(*value).ok(),
                _ => None,
            }
        }
        SyntaxKind::Unary => {
            let operand = node.children().next()?;
            let value = exact_integer(&operand, environment)?;
            let symbols = direct_operator_symbols(node, 1);
            symbols
                .iter()
                .rev()
                .try_fold(value, |value, symbol| match symbol.as_ref() {
                    "+" => Some(value),
                    "-" => value.checked_neg(),
                    "~" => {
                        let primitive = known_integer_primitive(&operand, environment)?;
                        let value = if const_eval::is_signed_integer(primitive) {
                            ConstValue::Signed(value)
                        } else {
                            ConstValue::Unsigned(u128::try_from(value).ok()?)
                        };
                        match const_eval::numeric_unary(
                            symbol,
                            &CanonicalType::Primitive(primitive),
                            &value,
                            environment.pointer_width,
                        )
                        .ok()?
                        {
                            ConstValue::Signed(value) => Some(value),
                            ConstValue::Unsigned(value) => i128::try_from(value).ok(),
                            _ => None,
                        }
                    }
                    _ => None,
                })
        }
        SyntaxKind::Additive
        | SyntaxKind::Multiplicative
        | SyntaxKind::Shift
        | SyntaxKind::BitAnd
        | SyntaxKind::BitOr
        | SyntaxKind::BitXor
        | SyntaxKind::LogicalOr
        | SyntaxKind::LogicalAnd
        | SyntaxKind::Equality
        | SyntaxKind::Comparison => {
            let operands = node.children().collect::<Vec<_>>();
            let symbols = direct_operator_symbols(node, 2);
            if symbols.is_empty() {
                return exact_integer(operands.first()?, environment);
            }
            let mut value = exact_integer(&operands[0], environment)?;
            for (symbol, operand) in symbols.iter().zip(&operands[1..]) {
                let right = exact_integer(operand, environment)?;
                value = match symbol.as_ref() {
                    "+" => value.checked_add(right)?,
                    "-" => value.checked_sub(right)?,
                    "*" => value.checked_mul(right)?,
                    "/" => value.checked_div(right)?,
                    "%" | "<<" | ">>" => apply_integer(
                        symbol,
                        &[value, right],
                        known_integer_primitive(&operands[0], environment)?,
                        environment.pointer_width,
                    )?,
                    "&" => value & right,
                    "|" => value | right,
                    "^" => value ^ right,
                    _ => return None,
                };
            }
            Some(value)
        }
        _ => None,
    }
}

// Syntax-only facts do not know contextual types. Preserve explicit/typed anchors,
// but decline to prove a nested shift when its result width is unknown.
fn known_integer_primitive(
    node: &SyntaxNode,
    environment: &SourceEnvironment,
) -> Option<PrimitiveType> {
    match syntax_kind(node)? {
        SyntaxKind::IntegerLiteral => {
            integer_suffix_type(token_text(node, TokenKind::IntegerLiteral)?)
        }
        SyntaxKind::PathPrimary => {
            let path = child(node, SyntaxKind::Path)?;
            let name = pattern::path_segments(&path).join("::");
            integer_primitive(environment.values.get(name.as_str())?)
        }
        SyntaxKind::Additive
        | SyntaxKind::Multiplicative
        | SyntaxKind::Shift
        | SyntaxKind::BitAnd
        | SyntaxKind::BitOr
        | SyntaxKind::BitXor => known_integer_primitive(&node.children().next()?, environment),
        SyntaxKind::Expression
        | SyntaxKind::Primary
        | SyntaxKind::Literal
        | SyntaxKind::Postfix
        | SyntaxKind::TupleOrGroup
        | SyntaxKind::Unary
        | SyntaxKind::LogicalOr
        | SyntaxKind::LogicalAnd
        | SyntaxKind::Equality
        | SyntaxKind::Comparison => {
            let mut children = node.children();
            let first = children.next()?;
            children
                .next()
                .is_none()
                .then(|| known_integer_primitive(&first, environment))?
        }
        _ => None,
    }
}

fn apply_integer(
    symbol: &str,
    values: &[i128],
    primitive: PrimitiveType,
    pointer_width: u16,
) -> Option<i128> {
    if matches!(symbol, "<<" | ">>" | "%") {
        let [left, right] = values else { return None };
        let left = if const_eval::is_signed_integer(primitive) {
            ConstValue::Signed(*left)
        } else {
            ConstValue::Unsigned(u128::try_from(*left).ok()?)
        };
        let right = if const_eval::is_signed_integer(primitive) || symbol != "%" {
            ConstValue::Signed(*right)
        } else {
            ConstValue::Unsigned(u128::try_from(*right).ok()?)
        };
        return match const_eval::numeric_binary(
            symbol,
            &CanonicalType::Primitive(primitive),
            &left,
            &right,
            pointer_width,
        )
        .ok()?
        {
            ConstValue::Signed(value) => Some(value),
            ConstValue::Unsigned(value) => i128::try_from(value).ok(),
            _ => None,
        };
    }
    let value = match (symbol, values) {
        ("+", [left, right]) => left.checked_add(*right)?,
        ("-", [left, right]) => left.checked_sub(*right)?,
        ("*", [left, right]) => left.checked_mul(*right)?,
        ("/", [left, right]) => left.checked_div(*right)?,
        ("-", [value]) => value.checked_neg()?,
        _ => return None,
    };
    let (minimum, maximum) = integer_range(primitive, pointer_width)?;
    (minimum <= value && value <= maximum).then_some(value)
}

fn integer_range(primitive: PrimitiveType, pointer_width: u16) -> Option<(i128, i128)> {
    Some(match primitive {
        PrimitiveType::I8 => (i8::MIN.into(), i8::MAX.into()),
        PrimitiveType::I16 => (i16::MIN.into(), i16::MAX.into()),
        PrimitiveType::I32 => (i32::MIN.into(), i32::MAX.into()),
        PrimitiveType::I64 => (i64::MIN.into(), i64::MAX.into()),
        PrimitiveType::I128 => (i128::MIN, i128::MAX),
        PrimitiveType::U8 => (0, u8::MAX.into()),
        PrimitiveType::U16 => (0, u16::MAX.into()),
        PrimitiveType::U32 => (0, u32::MAX.into()),
        PrimitiveType::U64 => (0, i128::from(u64::MAX)),
        PrimitiveType::U128 => (0, i128::MAX),
        PrimitiveType::Usize if pointer_width == 32 => (0, i128::from(u32::MAX)),
        PrimitiveType::Usize if pointer_width == 64 => (0, i128::from(u64::MAX)),
        _ => return None,
    })
}

pub(super) fn finalize(
    functions: &mut BTreeMap<Box<str>, SourceFunction>,
    declarations: &mut [CheckedDeclaration],
    checker: &mut TypeChecker,
) {
    let mut state = std::mem::take(&mut checker.effect_state);
    let mut reverse = BTreeMap::<Box<str>, BTreeSet<Box<str>>>::new();
    for (caller, fact) in &state.functions {
        for callee in fact.calls.keys() {
            reverse
                .entry(callee.clone())
                .or_default()
                .insert(caller.clone());
        }
    }
    let mut queued = state.functions.keys().cloned().collect::<BTreeSet<_>>();
    while let Some(symbol) = queued.pop_first() {
        if !checker.charge_operations(1) {
            break;
        }
        state.metrics.worklist_visits += 1;
        let calls = state.functions[&symbol].calls.clone();
        let mut inferred = state.functions[&symbol].direct;
        let mut new_origins = state.functions[&symbol].origins.clone();
        for (callee, (place, expression)) in calls {
            if !checker.charge_operations(1) {
                break;
            }
            let Some(callee_fact) = state.functions.get(&callee) else {
                continue;
            };
            let summary = callee_fact.declared.unwrap_or(callee_fact.inferred);
            inferred = inferred.union(summary);
            for effect in summary.effects() {
                new_origins.entry(effect).or_insert(Origin {
                    place,
                    expression: expression.clone(),
                    callee: Some(callee.clone()),
                });
            }
        }
        let changed = inferred != state.functions[&symbol].inferred;
        if changed {
            let fact = state.functions.get_mut(&symbol).unwrap();
            state.metrics.effect_insertions +=
                (inferred.0 & !fact.inferred.0).count_ones() as usize;
            fact.inferred = inferred;
            fact.origins = new_origins;
            if fact.declared.is_none()
                && let Some(callers) = reverse.get(&symbol)
            {
                queued.extend(callers.iter().cloned());
            }
        }
    }
    if !checker.exhausted {
        let causal_path_limit = checker.limits.max_explanation_operations.max(1);
        for (symbol, fact) in &state.functions {
            let previous_declaration = checker.current_declaration.replace(symbol.clone());
            let has_primary = checker.diagnostics.iter().any(|diagnostic| {
                diagnostic.declaration.as_deref() == Some(symbol)
                    && !matches!(diagnostic.code, "C6001" | "E5001")
            });
            if !has_primary {
                if !fact.contracts.is_empty()
                    && fact
                        .declared
                        .is_some_and(|declared| !declared.contains(Effect::Panic))
                {
                    let expression = fact.contracts[0].expression.clone();
                    checker.emit("C6001", &expression, None, None, true);
                } else if let Some(declared) = fact.declared {
                    let mut inferred = fact.inferred;
                    if !fact.contracts.is_empty() {
                        inferred = inferred.difference(EffectSet::from_effects(&[Effect::Panic]));
                    }
                    if inferred.difference(declared).0 != 0 {
                        let excess = inferred.difference(declared).effects();
                        let path =
                            first_need(&state.functions, symbol, excess[0], causal_path_limit);
                        let expression = path.get(1).unwrap_or(symbol).clone();
                        checker.emit_effect(&expression, "declared_upper_bound", excess, path);
                    }
                }
            }
            checker.current_declaration = previous_declaration;
        }
        for inclusion in &state.inclusions {
            let Some(fact) = state.functions.get(&inclusion.actual_symbol) else {
                continue;
            };
            let actual = fact.declared.unwrap_or(fact.inferred);
            if actual.difference(inclusion.allowed).0 != 0 {
                let previous_declaration = checker
                    .current_declaration
                    .replace(inclusion.actual_symbol.clone());
                let excess = actual.difference(inclusion.allowed).effects();
                let path = causal_path(
                    &state.functions,
                    &inclusion.actual_symbol,
                    excess[0],
                    causal_path_limit,
                );
                checker.emit_effect(
                    &inclusion.expression,
                    "function_effect_inclusion",
                    excess,
                    path,
                );
                checker.current_declaration = previous_declaration;
            }
        }
    }
    if !checker.exhausted {
        let mut declaration_indexes = BTreeMap::new();
        for (index, declaration) in declarations.iter().enumerate() {
            declaration_indexes
                .entry(declaration.symbol.clone())
                .or_insert(index);
        }
        for (symbol, function) in functions.iter_mut() {
            let fact = &state.functions[symbol];
            let effects = fact.declared.unwrap_or(fact.inferred).effects();
            if fact.declared.is_none() {
                function.generic.effects = effects.clone();
                function.canonical = function.generic.canonical_type().unwrap();
            }
            if let Some(&index) = declaration_indexes.get(symbol) {
                declarations[index].ty = Some(function.canonical.clone());
            }
        }
        // The inference graph deduplicates edges by callee, but execution facts
        // must retain the effect summary at every source call site.
        for (expression, callee) in &checker.source_direct_calls {
            if let Some(callee) = state.functions.get(callee) {
                for effect in callee.declared.unwrap_or(callee.inferred).effects() {
                    checker
                        .source_effects
                        .entry(*expression)
                        .or_default()
                        .insert(effect);
                }
            }
        }
        for fact in state.functions.values() {
            for allocation in &fact.allocations {
                checker
                    .source_effects
                    .entry(allocation.source_id)
                    .or_default()
                    .insert(Effect::Alloc);
            }
        }
    }
    checker.effect_state = state;
}

/// The first place in the function that needs this effect, and why it does.
fn first_need(
    functions: &BTreeMap<Box<str>, FunctionFact>,
    symbol: &str,
    effect: Effect,
    limit: usize,
) -> Box<[Box<str>]> {
    let fact = &functions[symbol];
    let calls = fact
        .calls
        .iter()
        .filter_map(|(callee, (place, expression))| {
            let called = functions.get(callee)?;
            let does = called.declared.unwrap_or(called.inferred).contains(effect);
            does.then_some((place, expression, Some(callee)))
        });
    let direct = fact.origins.get(&effect);
    let direct = direct.map(|origin| (&origin.place, &origin.expression, origin.callee.as_ref()));
    let Some((_, expression, callee)) = calls.chain(direct).min_by_key(|(place, ..)| **place)
    else {
        return [symbol.into()].into();
    };
    let mut path = vec![symbol.into(), expression.clone()];
    if let Some(callee) = callee {
        path.extend(causal_path(functions, callee, effect, limit));
    }
    path.truncate(limit.max(2));
    path.into_boxed_slice()
}

fn causal_path(
    functions: &BTreeMap<Box<str>, FunctionFact>,
    start: &str,
    effect: Effect,
    limit: usize,
) -> Box<[Box<str>]> {
    let mut path = Vec::new();
    let mut current: Box<str> = start.into();
    let mut seen = BTreeSet::new();
    while path.len() < limit && seen.insert(current.clone()) {
        path.push(current.clone());
        let Some(origin) = functions
            .get(&current)
            .and_then(|fact| fact.origins.get(&effect))
        else {
            break;
        };
        if path.len() >= limit {
            break;
        }
        path.push(origin.expression.clone());
        let Some(callee) = &origin.callee else {
            break;
        };
        current = callee.clone();
    }
    path.into_boxed_slice()
}

pub(super) fn prelude_functions() -> Result<BTreeMap<Box<str>, SourceFunction>, TypeError> {
    let box_symbol = prelude_nominal("Box")?;
    let result_symbol = prelude_nominal("Result")?;
    let alloc_error = prelude_symbol("opaque", "AllocError", 0);
    let option_symbol = prelude_nominal("Option")?;
    let option = |inner: TypeTemplate| TypeTemplate::Nominal {
        symbol: option_symbol.into(),
        arguments: Box::new([inner]),
    };
    let usize_type = TypeTemplate::Canonical(CanonicalType::Primitive(PrimitiveType::Usize));
    let parameter = TypeTemplate::Parameter(0);
    let boxed = TypeTemplate::Nominal {
        symbol: box_symbol.into(),
        arguments: vec![parameter.clone()].into_boxed_slice(),
    };
    let fallible_box = TypeTemplate::Nominal {
        symbol: result_symbol.into(),
        arguments: vec![
            boxed.clone(),
            TypeTemplate::Nominal {
                symbol: alloc_error.clone().into(),
                arguments: Box::new([]),
            },
        ]
        .into_boxed_slice(),
    };
    let text = TypeTemplate::Canonical(CanonicalType::Primitive(PrimitiveType::Text));
    let fallible_text = TypeTemplate::Nominal {
        symbol: result_symbol.into(),
        arguments: vec![
            text.clone(),
            TypeTemplate::Nominal {
                symbol: alloc_error.into(),
                arguments: Box::new([]),
            },
        ]
        .into_boxed_slice(),
    };
    let mut output = BTreeMap::new();
    add_prelude(
        &mut output,
        "box",
        "fn(take T) -> Box<T> !{alloc}",
        &["T"],
        vec![parameter.clone()],
        vec![ParameterMode::Take],
        boxed.clone(),
        &[Effect::Alloc],
        PreludeOperation::InfallibleAllocation,
    )?;
    add_prelude(
        &mut output,
        "try_box",
        "fn(take T) -> Result<Box<T>,AllocError> !{alloc}",
        &["T"],
        vec![parameter.clone()],
        vec![ParameterMode::Take],
        fallible_box,
        &[Effect::Alloc],
        PreludeOperation::FallibleAllocation,
    )?;
    add_prelude(
        &mut output,
        "unbox",
        "fn(take Box<T>) -> T !{}",
        &["T"],
        vec![boxed],
        vec![ParameterMode::Take],
        parameter,
        &[],
        PreludeOperation::Pure,
    )?;
    for (name, signature, parameters, result, effects, operation) in [
        (
            "text::clone",
            "fn(read text) -> text !{alloc}",
            vec![text.clone()],
            text.clone(),
            &[Effect::Alloc][..],
            PreludeOperation::InfallibleAllocation,
        ),
        (
            "text::try_clone",
            "fn(read text) -> Result<text,AllocError> !{alloc}",
            vec![text.clone()],
            fallible_text.clone(),
            &[Effect::Alloc][..],
            PreludeOperation::FallibleAllocation,
        ),
        (
            "text::concat",
            "fn(read text, read text) -> text !{alloc}",
            vec![text.clone(), text.clone()],
            text.clone(),
            &[Effect::Alloc][..],
            PreludeOperation::InfallibleAllocation,
        ),
        (
            "text::try_concat",
            "fn(read text, read text) -> Result<text,AllocError> !{alloc}",
            vec![text.clone(), text.clone()],
            fallible_text,
            &[Effect::Alloc][..],
            PreludeOperation::FallibleAllocation,
        ),
        (
            "text::slice",
            "fn(read text, usize, usize) -> Option<text> !{alloc}",
            vec![text.clone(), usize_type.clone(), usize_type.clone()],
            option(text.clone()),
            &[Effect::Alloc][..],
            PreludeOperation::InfallibleAllocation,
        ),
        (
            "text::byte_len",
            "fn(read text) -> usize !{}",
            vec![text.clone()],
            TypeTemplate::Canonical(CanonicalType::Primitive(PrimitiveType::Usize)),
            &[][..],
            PreludeOperation::Pure,
        ),
        (
            "text::scalar_count",
            "fn(read text) -> usize !{}",
            vec![text.clone()],
            TypeTemplate::Canonical(CanonicalType::Primitive(PrimitiveType::Usize)),
            &[][..],
            PreludeOperation::Pure,
        ),
        (
            "text::scalar_at",
            "fn(read text, usize) -> Option<char> !{}",
            vec![text.clone(), usize_type.clone()],
            option(TypeTemplate::Canonical(CanonicalType::Primitive(
                PrimitiveType::Char,
            ))),
            &[][..],
            PreludeOperation::Pure,
        ),
    ] {
        add_prelude(
            &mut output,
            name,
            signature,
            &[],
            parameters.clone(),
            vec![ParameterMode::Read; parameters.len()],
            result,
            effects,
            operation,
        )?;
    }
    // Provisional library intrinsic, separate from the generated Core-0 prelude.
    let name = "text::from_char";
    let from_char = GenericFunction::new(
        prelude_symbol("fn", name, 0),
        std::iter::empty::<&str>(),
        [TypeTemplate::Canonical(CanonicalType::Primitive(
            PrimitiveType::Char,
        ))],
        text,
        [Effect::Alloc],
    )?;
    output.insert(
        name.into(),
        builtin_function(from_char, PreludeOperation::InfallibleAllocation)?,
    );
    Ok(output)
}

#[allow(clippy::too_many_arguments)]
fn add_prelude(
    output: &mut BTreeMap<Box<str>, SourceFunction>,
    name: &str,
    signature: &str,
    generics: &[&str],
    parameters: Vec<TypeTemplate>,
    modes: Vec<ParameterMode>,
    result: TypeTemplate,
    effects: &[Effect],
    operation: PreludeOperation,
) -> Result<(), TypeError> {
    let Some(binding) = PRELUDE_FUNCTIONS
        .iter()
        .find(|binding| binding.name == name)
    else {
        return Err(TypeError::InvalidGeneric);
    };
    if binding.signature != signature
        || binding.resource_abort != matches!(operation, PreludeOperation::InfallibleAllocation)
    {
        return Err(TypeError::InvalidGeneric);
    }
    let symbol = prelude_symbol("fn", name, generics.len());
    let generic = GenericFunction::new(
        symbol.clone(),
        generics.iter().copied(),
        parameters,
        result,
        effects.iter().copied(),
    )?
    .with_parameter_modes(modes.into_boxed_slice())?;
    output.insert(name.into(), builtin_function(generic, operation)?);
    Ok(())
}

fn builtin_function(
    generic: GenericFunction,
    operation: PreludeOperation,
) -> Result<SourceFunction, TypeError> {
    Ok(SourceFunction {
        binders: Arc::default(),
        node: None,
        canonical: generic.canonical_type()?,
        generic,
        parameter_names: Box::new([]),
        prelude: Some(operation),
    })
}

fn prelude_nominal(name: &str) -> Result<&'static str, TypeError> {
    PRELUDE_NOMINAL_TYPES
        .iter()
        .find(|nominal| nominal.name == name)
        .map(|nominal| nominal.symbol)
        .ok_or(TypeError::InvalidCanonicalType)
}

pub(super) fn prelude_symbol(kind: &str, name: &str, arity: usize) -> String {
    let mut digest = Sha256::new();
    digest.update(b"anvl:prelude-symbol:1");
    digest.update([0]);
    digest.update(kind.as_bytes());
    digest.update([0]);
    digest.update(name.as_bytes());
    digest.update([0]);
    digest.update(arity.to_string().as_bytes());
    format!("s:{}", sha256_text(digest.finalize().as_ref()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shift_effect_proofs_use_fixed_width_results_and_count_bounds() {
        for pointer_width in [32, 64] {
            for (primitive, symbol, operands, expected) in [
                (PrimitiveType::U8, "<<", [128, 1], Some(0)),
                (PrimitiveType::I8, "<<", [64, 1], Some(-128)),
                (PrimitiveType::I128, "<<", [i128::MAX, 1], Some(-2)),
                (PrimitiveType::I128, ">>", [i128::MIN, 127], Some(-1)),
                (PrimitiveType::U8, "<<", [0, 8], None),
                (PrimitiveType::U8, ">>", [1, -1], None),
                (PrimitiveType::U8, "<<", [1, 4294967296], None),
                (PrimitiveType::U8, "+", [255, 1], None),
            ] {
                assert_eq!(
                    apply_integer(symbol, &operands, primitive, pointer_width),
                    expected,
                    "{primitive:?} {symbol} {operands:?} target={pointer_width}"
                );
            }
        }
    }

    #[test]
    fn generated_prelude_rows_have_private_bindings() {
        let functions = prelude_functions().unwrap();
        for binding in PRELUDE_FUNCTIONS
            .iter()
            .filter(|binding| !matches!(binding.name, "assert" | "panic"))
        {
            assert!(functions.contains_key(binding.name), "{}", binding.name);
        }
    }

    #[test]
    fn three_bits_round_trip_in_canonical_order() {
        let set = EffectSet::from_effects(&[Effect::Panic, Effect::Alloc, Effect::Io]);
        assert_eq!(
            set.effects().as_ref(),
            [Effect::Alloc, Effect::Io, Effect::Panic]
        );
    }
}
