use super::*;

#[derive(Clone, Debug)]
pub(super) struct CopyDefinition {
    symbol: Box<str>,
    generic_arity: usize,
    fields: Box<[TypeTemplate]>,
    excluded: bool,
}

pub(super) fn copy_definitions(
    structural: &[EqualityDefinition],
) -> Result<Arc<[CopyDefinition]>, TypeError> {
    let mut definitions = PRELUDE_NOMINAL_TYPES
        .iter()
        .map(|nominal| CopyDefinition {
            symbol: nominal.symbol.into(),
            generic_arity: nominal.generic_arity,
            fields: match nominal.kind {
                PreludeNominalKind::Opaque => Box::new([]),
                PreludeNominalKind::Enum => nominal
                    .variants
                    .iter()
                    .flat_map(|variant| variant.parameter_ordinals.iter().copied())
                    .map(TypeTemplate::Parameter)
                    .collect(),
            },
            excluded: nominal.kind == PreludeNominalKind::Opaque,
        })
        .collect::<Vec<_>>();
    definitions.extend(structural.iter().map(|definition| CopyDefinition {
        symbol: definition.symbol.clone(),
        generic_arity: definition.generic_arity,
        fields: definition.fields.clone(),
        excluded: definition.excluded,
    }));
    definitions.sort_by(|left, right| left.symbol.cmp(&right.symbol));
    if definitions
        .windows(2)
        .any(|pair| pair[0].symbol == pair[1].symbol)
    {
        return Err(TypeError::InvalidCanonicalType);
    }
    Ok(definitions.into())
}

pub(super) fn is_copy(
    ty: &CanonicalType,
    definitions: &[CopyDefinition],
    checker: &mut TypeChecker,
    depth: usize,
) -> bool {
    if depth > checker.limits.max_type_depth {
        checker.exhaust(TypeLimit::TypeDepth);
        return false;
    }
    if !checker.charge_operations(1) {
        return false;
    }
    match ty {
        CanonicalType::Primitive(PrimitiveType::Text) => false,
        CanonicalType::Primitive(_) => true,
        CanonicalType::Tuple(elements) => elements
            .iter()
            .all(|element| is_copy(element, definitions, checker, depth + 1)),
        CanonicalType::Array { element, .. } => is_copy(element, definitions, checker, depth + 1),
        CanonicalType::Nominal { symbol, arguments } => {
            let Ok(index) = definitions.binary_search_by(|item| item.symbol.cmp(symbol)) else {
                return false;
            };
            let definition = &definitions[index];
            if definition.excluded || definition.generic_arity != arguments.len() {
                return false;
            }
            // Repeated declarations can be finite instantiations (Pair<Pair<u8>>).
            // Storage validation is separate; a repeated symbol is not a cycle
            // proof. Depth/operation limits fail closed if this cannot finish.
            let substitutions = arguments.iter().cloned().map(Some).collect::<Vec<_>>();
            definition.fields.iter().all(|field| {
                checker
                    .instantiate(field, &substitutions)
                    .is_some_and(|field| is_copy(&field, definitions, checker, depth + 1))
            })
        }
        CanonicalType::Function { .. } | CanonicalType::Parameter { .. } => false,
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum UseContext {
    Read,
    /// Read by a statement, so nothing receives the value.
    Unused,
    /// Read after an `if` branch or a `match` arm hands it on. The branch gives
    /// up its value, so this is an owning position too (OWN-003).
    Branch,
    Own,
    Take,
}

impl UseContext {
    const fn owns(self) -> bool {
        matches!(self, Self::Branch | Self::Own | Self::Take)
    }

    const fn of_branch(self) -> Self {
        match self {
            Self::Read => Self::Branch,
            other => other,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum AccessMode {
    Shared,
    Exclusive,
}

impl AccessMode {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Shared => "read",
            Self::Exclusive => "inout",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum PlaceSegment {
    Field(Box<str>),
    Index(Option<u128>),
    /// What a box holds.
    Contents,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct NormalizedPlace {
    root: Box<str>,
    segments: Vec<PlaceSegment>,
}

impl NormalizedPlace {
    fn root(name: impl Into<Box<str>>) -> Self {
        Self {
            root: name.into(),
            segments: Vec::new(),
        }
    }

    fn field(mut self, name: impl Into<Box<str>>) -> Self {
        self.segments.push(PlaceSegment::Field(name.into()));
        self
    }

    fn display(&self) -> String {
        let mut output = self.root.to_string();
        for segment in &self.segments {
            match segment {
                PlaceSegment::Field(field) => {
                    output.push('.');
                    output.push_str(field);
                }
                PlaceSegment::Index(Some(index)) => {
                    output.push('[');
                    output.push_str(&index.to_string());
                    output.push(']');
                }
                PlaceSegment::Index(None) => output.push_str("[?]"),
                PlaceSegment::Contents => output = format!("unbox({output})"),
            }
        }
        output
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Capability {
    mode: AccessMode,
    place: NormalizedPlace,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ActiveAccess {
    mode: AccessMode,
    place: NormalizedPlace,
    source: SourceExpressionId,
}

struct BoxRead {
    call: SyntaxNode,
    argument: SyntaxNode,
    local_root: Box<str>,
    place: NormalizedPlace,
    held: CanonicalType,
}

enum PlaceDesignation {
    Place {
        local_root: Box<str>,
        normalized: NormalizedPlace,
    },
    Panics,
    NotPlace,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Root {
    initialized: bool,
    mutable: bool,
    copy: bool,
    owned: bool,
    poisoned: bool,
    capability: Option<Capability>,
}

impl Root {
    /// An `inout` parameter, which belongs to the caller.
    fn is_lent(&self) -> bool {
        self.capability
            .as_ref()
            .is_some_and(|capability| capability.mode == AccessMode::Exclusive)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct ScopedRoot {
    name: Box<str>,
    shadowed: Option<Root>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct Flow {
    roots: BTreeMap<Box<str>, Root>,
    scopes: Vec<Vec<ScopedRoot>>,
    reachable: bool,
}

impl Flow {
    fn entry() -> Self {
        Self {
            reachable: true,
            ..Self::default()
        }
    }

    fn begin_scope(&mut self) {
        self.scopes.push(Vec::new());
    }

    fn declare(
        &mut self,
        name: Box<str>,
        mutable: bool,
        copy: bool,
        owned: bool,
        capability: Option<Capability>,
    ) {
        let shadowed = self.roots.insert(
            name.clone(),
            Root {
                initialized: true,
                mutable,
                copy,
                owned,
                poisoned: false,
                capability,
            },
        );
        self.scopes
            .last_mut()
            .unwrap()
            .push(ScopedRoot { name, shadowed });
    }

    fn same_root_states(&self, other: &Self) -> bool {
        self.reachable == other.reachable && self.roots == other.roots
    }

    fn cleanup_roots(&self, roots: &[ScopedRoot]) -> Vec<Box<str>> {
        roots
            .iter()
            .rev()
            .filter(|root| self.roots.get(&root.name).is_some_and(needs_scope_cleanup))
            .map(|root| root.name.clone())
            .collect()
    }

    fn join_from(&mut self, alternatives: &[Self]) {
        let reachable = alternatives
            .iter()
            .filter(|alternative| alternative.reachable)
            .collect::<Vec<_>>();
        if reachable.is_empty() {
            self.reachable = false;
            return;
        }
        self.reachable = true;
        for (name, root) in &mut self.roots {
            root.initialized = reachable.iter().all(|alternative| {
                alternative
                    .roots
                    .get(name)
                    .is_some_and(|candidate| candidate.initialized)
            });
            root.poisoned = reachable.iter().any(|alternative| {
                alternative
                    .roots
                    .get(name)
                    .is_some_and(|candidate| candidate.poisoned)
            });
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CleanupKind {
    Drop,
    ReplacementDrop,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CleanupFact {
    root: Box<str>,
    kind: CleanupKind,
    site: SourceExpressionId,
}

struct LoopFrame {
    retained_scopes: usize,
    breaks: Vec<Flow>,
    continues: Vec<Flow>,
}

impl LoopFrame {
    fn new(retained_scopes: usize) -> Self {
        Self {
            retained_scopes,
            breaks: Vec::new(),
            continues: Vec::new(),
        }
    }
}

struct Walker<'a> {
    module: &'a ResolvedModule,
    environment: &'a SourceEnvironment,
    checker: &'a mut TypeChecker,
    cleanup: Vec<CleanupFact>,
    loops: Vec<LoopFrame>,
    active: Vec<ActiveAccess>,
    record_cleanup: bool,
    ensures: Vec<SyntaxNode>,
}

pub(super) fn check_function(
    function: &SourceFunction,
    module: &ResolvedModule,
    environment: &SourceEnvironment,
    checker: &mut TypeChecker,
) {
    let mut flow = Flow::entry();
    flow.begin_scope();
    let mut parameter_copy = Vec::new();
    for ((name, template), mode) in function
        .parameter_names
        .iter()
        .zip(function.generic.parameters.iter())
        .zip(function.generic.parameter_modes.iter())
    {
        let Ok(ty) = template.canonical_parameterized() else {
            return;
        };
        let copy = is_copy(&ty, &environment.copy_definitions, checker, 1);
        if checker.exhausted {
            return;
        }
        // is_copy has charged the type traversal before this result is retained.
        parameter_copy.push(copy);
        let capability = match mode {
            ParameterMode::Read => Some(Capability {
                mode: AccessMode::Shared,
                place: NormalizedPlace::root(name.clone()),
            }),
            ParameterMode::Write => Some(Capability {
                mode: AccessMode::Exclusive,
                place: NormalizedPlace::root(name.clone()),
            }),
            ParameterMode::Take => None,
        };
        flow.declare(
            name.clone(),
            *mode == ParameterMode::Write,
            copy,
            *mode == ParameterMode::Take,
            capability,
        );
    }
    if !checker.charge_operations(1) {
        return;
    }
    checker.source_parameter_copy.insert(
        function.generic.symbol().into(),
        parameter_copy.into_boxed_slice(),
    );
    let Some(block) = function
        .node
        .as_ref()
        .and_then(|node| child(node, SyntaxKind::Block))
    else {
        return;
    };
    let mut walker = Walker {
        module,
        environment,
        checker,
        cleanup: Vec::new(),
        loops: Vec::new(),
        active: Vec::new(),
        record_cleanup: true,
        ensures: function
            .node
            .as_ref()
            .map(|node| {
                children_vec(node, SyntaxKind::ContractClause)
                    .into_iter()
                    .filter(|clause| token_text(clause, TokenKind::KwEnsures).is_some())
                    .filter_map(|clause| child(&clause, SyntaxKind::ContractExpression))
                    .collect()
            })
            .unwrap_or_default(),
    };
    if walker.walk_block(&block, UseContext::Own, &mut flow) {
        let end = child(&block, SyntaxKind::Expression);
        walker.check_given_back(&flow, end.as_ref().unwrap_or(&block));
    }
    walker.check_ensures(&flow);
    walker.close_scope(&mut flow, &block);
    debug_assert!(flow.scopes.is_empty());
    let cleanup = std::mem::take(&mut walker.cleanup);
    for fact in cleanup {
        walker.checker.record_operation(
            &fact.site,
            match fact.kind {
                CleanupKind::Drop => CheckedOperationKind::Drop,
                CleanupKind::ReplacementDrop => CheckedOperationKind::ReplacementDrop,
            },
            &fact.root,
        );
    }
}

impl Walker<'_> {
    fn check_ensures(&mut self, flow: &Flow) -> bool {
        if !flow.reachable {
            return true;
        }
        let mut contract_flow = flow.clone();
        // `result` is an implicit read-only binding, separate from any body local.
        contract_flow.declare(
            "result".into(),
            false,
            false,
            false,
            Some(Capability {
                mode: AccessMode::Shared,
                place: NormalizedPlace::root("result"),
            }),
        );
        let clauses = self.ensures.clone();
        let mut valid = true;
        for clause in clauses {
            valid &= self.walk_expression(&clause, UseContext::Read, &mut contract_flow);
        }
        valid
    }

    /// The caller owns every `inout` value again when the function returns, so
    /// none of them may still be empty.
    fn check_given_back(&mut self, flow: &Flow, exit: &SyntaxNode) -> bool {
        let empty = flow.reachable
            && flow
                .roots
                .values()
                .any(|root| root.is_lent() && !root.initialized && !root.poisoned);
        if empty {
            let id = expression_id(self.module, exit);
            self.checker
                .emit_reason("O4001", &id, "inout_not_given_back");
        }
        !empty
    }

    fn charge(&mut self) -> bool {
        self.checker.charge_operations(1)
    }

    fn expression_type(&self, node: &SyntaxNode) -> Option<CanonicalType> {
        self.checker
            .source_types
            .get(&expression_id(self.module, node))
            .cloned()
    }

    fn emit(&mut self, code: &'static str, node: &SyntaxNode) {
        self.checker
            .emit(code, &expression_id(self.module, node), None, None, true);
    }

    /// Report an owned value that a place cannot give up as it stands.
    fn emit_owned(&mut self, code: &'static str, node: &SyntaxNode, context: UseContext) {
        if context == UseContext::Branch {
            let id = expression_id(self.module, node);
            self.checker.emit_reason(code, &id, "branch_value");
        } else {
            self.emit(code, node);
        }
    }

    fn use_root(
        &mut self,
        name: &str,
        context: UseContext,
        node: &SyntaxNode,
        flow: &mut Flow,
    ) -> bool {
        let Some(root) = flow.roots.get_mut(name) else {
            return true;
        };
        if root.poisoned {
            return false;
        }
        if !root.initialized {
            root.poisoned = true;
            self.emit("O4001", node);
            return false;
        }
        if !root.owned && context.owns() {
            if root.copy {
                return true;
            }
            // An `inout` value may be taken if it gets a new one before the
            // function returns. `check_given_back` looks at each way out.
            if !root.is_lent() {
                self.emit_owned("O4005", node, context);
                return false;
            }
        }
        if context == UseContext::Take && !root.copy {
            let place = root.capability.as_ref().map_or_else(
                || NormalizedPlace::root(name),
                |capability| capability.place.clone(),
            );
            if let Some(prior) = self
                .active
                .iter()
                .find(|active| places_overlap(&active.place, &place))
            {
                self.checker.emit_access_conflict(
                    &expression_id(self.module, node),
                    prior.mode.as_str(),
                    &prior.source,
                    &prior.place.display(),
                    AccessMode::Exclusive.as_str(),
                    &place.display(),
                );
                return false;
            }
        }
        let operation = match context {
            UseContext::Read | UseContext::Unused => None,
            UseContext::Branch | UseContext::Own if !root.copy => {
                self.emit_owned("O4002", node, context);
                return false;
            }
            UseContext::Branch => None,
            UseContext::Own => Some(CheckedOperationKind::Copy),
            UseContext::Take => {
                if !root.copy {
                    root.initialized = false;
                    Some(CheckedOperationKind::Move)
                } else {
                    Some(CheckedOperationKind::Copy)
                }
            }
        };
        if let Some(operation) = operation {
            self.checker
                .record_operation(&expression_id(self.module, node), operation, name);
        }
        true
    }

    fn walk_block(&mut self, block: &SyntaxNode, tail: UseContext, flow: &mut Flow) -> bool {
        if !self.charge() {
            return false;
        }
        flow.begin_scope();
        let expression_children = children_vec(block, SyntaxKind::Expression);
        let tail_id = expression_children
            .last()
            .map(|node| expression_id(self.module, node));
        let mut valid = true;
        for node in block.children() {
            if !flow.reachable || self.checker.exhausted {
                break;
            }
            match syntax_kind(&node) {
                Some(SyntaxKind::Statement) => {
                    valid &= self.walk_statement(&node, flow);
                }
                Some(SyntaxKind::Expression) => {
                    let context = if tail_id == Some(expression_id(self.module, &node)) {
                        tail
                    } else {
                        UseContext::Read
                    };
                    valid &= self.walk_expression(&node, context, flow);
                }
                _ => {}
            }
        }
        if valid && tail == UseContext::Read {
            valid = expression_children
                .last()
                .is_none_or(|value| self.outlives_scope(value, flow));
        }
        self.close_scope(flow, block);
        valid
    }

    /// A value that is only read stays in its variable. Refuse a block that
    /// would hand it on after that variable is gone.
    fn outlives_scope(&mut self, value: &SyntaxNode, flow: &Flow) -> bool {
        if !flow.reachable {
            return true;
        }
        if let Some((value, local_root, _)) = self.owned_place_read(value, flow)
            && flow
                .scopes
                .last()
                .is_some_and(|scope| scope.iter().any(|root| root.name == local_root))
        {
            self.emit("O4005", &value);
            return false;
        }
        !self.checker.exhausted
    }

    /// The affine place `value` reads, seen through any blocks around it.
    fn owned_place_read(
        &mut self,
        value: &SyntaxNode,
        flow: &Flow,
    ) -> Option<(SyntaxNode, Box<str>, NormalizedPlace)> {
        // Most values are numbers. Leave those out before spending any budget.
        if matches!(self.expression_type(value),
            Some(CanonicalType::Primitive(primitive)) if primitive != PrimitiveType::Text)
        {
            return None;
        }
        let mut value = value.clone();
        loop {
            if !self.charge() {
                return None;
            }
            if let PlaceDesignation::Place {
                local_root,
                normalized,
            } = self.designate_place(&value, flow)
            {
                let ty = self.expression_type(&value)?;
                return (!is_copy(&ty, &self.environment.copy_definitions, self.checker, 1))
                    .then_some((value, local_root, normalized));
            }
            value = block_value(&value)?;
        }
    }

    fn walk_statement(&mut self, statement: &SyntaxNode, flow: &mut Flow) -> bool {
        let Some(node) = statement.children().next() else {
            return true;
        };
        match syntax_kind(&node) {
            Some(SyntaxKind::LetStatement | SyntaxKind::VarStatement) => {
                self.walk_binding(&node, flow)
            }
            Some(SyntaxKind::AssignmentStatement) => self.walk_assignment(&node, flow),
            Some(SyntaxKind::ReturnStatement) => {
                let mut valid = child(&node, SyntaxKind::Expression)
                    .is_none_or(|value| self.walk_expression(&value, UseContext::Own, flow));
                valid = valid && self.check_given_back(flow, &node);
                valid &= self.check_ensures(flow);
                if valid {
                    self.record_exit_drops(flow, &node, 0);
                    flow.reachable = false;
                }
                valid
            }
            Some(SyntaxKind::BreakStatement) => {
                let valid = child(&node, SyntaxKind::Expression)
                    .is_none_or(|value| self.walk_expression(&value, UseContext::Own, flow));
                if valid {
                    let retained_scopes = self
                        .loops
                        .last()
                        .map_or(flow.scopes.len(), |frame| frame.retained_scopes);
                    self.record_exit_drops(flow, &node, retained_scopes);
                    if let Some(frame) = self.loops.last_mut() {
                        frame.breaks.push(flow.clone());
                    }
                    flow.reachable = false;
                }
                valid
            }
            Some(SyntaxKind::ContinueStatement) => {
                let retained_scopes = self
                    .loops
                    .last()
                    .map_or(flow.scopes.len(), |frame| frame.retained_scopes);
                self.record_exit_drops(flow, &node, retained_scopes);
                if let Some(frame) = self.loops.last_mut() {
                    frame.continues.push(flow.clone());
                }
                flow.reachable = false;
                true
            }
            Some(SyntaxKind::ExpressionStatement) => child(&node, SyntaxKind::Expression)
                .is_none_or(|expression| {
                    self.walk_expression(&expression, UseContext::Unused, flow)
                }),
            _ => true,
        }
    }

    fn walk_binding(&mut self, binding: &SyntaxNode, flow: &mut Flow) -> bool {
        let Some(value) = child(binding, SyntaxKind::Expression) else {
            return true;
        };
        if !self.walk_expression(&value, UseContext::Own, flow) {
            return false;
        }
        let Some(pattern) = child(binding, SyntaxKind::Pattern) else {
            return true;
        };
        let mutable = syntax_kind(binding) == Some(SyntaxKind::VarStatement);
        if let Some(name) = child(&pattern, SyntaxKind::Identifier)
            .and_then(|name| identifier(&name).map(Box::<str>::from))
        {
            let Some(ty) = self.expression_type(&value) else {
                return true;
            };
            let copy = is_copy(&ty, &self.environment.copy_definitions, self.checker, 1);
            if self.checker.exhausted {
                return false;
            }
            flow.declare(name, mutable, copy, true, None);
            return true;
        }
        for (name, ty) in self.pattern_bindings(&pattern) {
            let copy = is_copy(&ty, &self.environment.copy_definitions, self.checker, 1);
            if self.checker.exhausted {
                return false;
            }
            flow.declare(name, mutable, copy, true, None);
        }
        true
    }

    fn walk_assignment(&mut self, assignment: &SyntaxNode, flow: &mut Flow) -> bool {
        let Some(value) = child(assignment, SyntaxKind::Expression) else {
            return true;
        };
        if !self.walk_expression(&value, UseContext::Own, flow) {
            return false;
        }
        let Some(place) = child(assignment, SyntaxKind::Place) else {
            return true;
        };
        let Some((name, projection)) = place_root(&place) else {
            self.emit("O4007", &place);
            return false;
        };
        let Some(root) = flow.roots.get(&name) else {
            // The type checker has reported a name that does not exist.
            let environment = self.environment;
            if environment.values.contains_key(&name) || environment.functions.contains_key(&name) {
                self.emit("O4007", &place);
            }
            return false;
        };
        if root
            .capability
            .as_ref()
            .is_some_and(|capability| capability.mode == AccessMode::Shared)
        {
            self.emit("O4003", &place);
            return false;
        }
        if !root.mutable {
            self.emit("O4007", &place);
            return false;
        }
        if projection && !root.initialized {
            if !root.poisoned {
                flow.roots.get_mut(&name).unwrap().poisoned = true;
                self.emit("O4001", &place);
            }
            return false;
        }
        if projection {
            let affine = !root.copy;
            let mut valid = true;
            for index in children(&place, SyntaxKind::Expression) {
                valid &= self.walk_expression(&index, UseContext::Read, flow);
            }
            if !valid || !flow.reachable {
                return valid;
            }
            // An index can take the root and may also replace it. A partial
            // write needs the current value to preserve the other fields.
            if affine && !self.use_root(&name, UseContext::Read, &place, flow) {
                return false;
            }
        }
        // An earlier argument or a match binding may still be reading it.
        if !self.active.is_empty() {
            let assigned = self.assigned_place(&place, &name, flow);
            if !self.reserve(AccessMode::Exclusive, assigned, &place, true) {
                return false;
            }
            self.active.pop();
        }
        let root = flow.roots.get_mut(&name).unwrap();
        if needs_replacement_drop(root) && self.record_cleanup {
            self.cleanup.push(CleanupFact {
                root: name.clone(),
                kind: CleanupKind::ReplacementDrop,
                site: expression_id(self.module, assignment),
            });
        }
        root.initialized = true;
        root.poisoned = false;
        true
    }

    fn assigned_place(&mut self, place: &SyntaxNode, name: &str, flow: &Flow) -> NormalizedPlace {
        let mut assigned = flow
            .roots
            .get(name)
            .and_then(|root| root.capability.as_ref())
            .map_or_else(
                || NormalizedPlace::root(name),
                |capability| capability.place.clone(),
            );
        for segment in place.children().skip(1) {
            assigned.segments.push(match syntax_kind(&segment) {
                Some(SyntaxKind::Identifier) => {
                    let field = identifier(&segment).unwrap_or_default();
                    PlaceSegment::Field(field.into())
                }
                _ => PlaceSegment::Index(self.known_usize(&segment, flow)),
            });
        }
        assigned
    }

    fn walk_expression(&mut self, node: &SyntaxNode, context: UseContext, flow: &mut Flow) -> bool {
        if !flow.reachable {
            return true;
        }
        if !self.charge() {
            return false;
        }
        match syntax_kind(node) {
            Some(SyntaxKind::Primary)
                if node
                    .children_with_tokens()
                    .filter_map(SyntaxElement::into_token)
                    .any(|token| {
                        matches!(
                            token.leaf_kind(),
                            LeafKind::Token(TokenKind::KwAssert | TokenKind::KwPanic)
                        )
                    }) =>
            {
                let valid = child(node, SyntaxKind::Expression)
                    .is_none_or(|argument| self.walk_expression(&argument, UseContext::Read, flow));
                if valid
                    && flow.reachable
                    && node
                        .children_with_tokens()
                        .filter_map(SyntaxElement::into_token)
                        .any(|token| token.leaf_kind() == LeafKind::Token(TokenKind::KwPanic))
                {
                    self.record_exit_drops(flow, node, 0);
                    flow.reachable = false;
                }
                valid
            }
            Some(
                SyntaxKind::Expression
                | SyntaxKind::ContractExpression
                | SyntaxKind::Primary
                | SyntaxKind::Literal,
            ) => node
                .children()
                .next()
                .is_none_or(|nested| self.walk_expression(&nested, context, flow)),
            Some(SyntaxKind::PathPrimary) => self.walk_path(node, context, flow),
            Some(SyntaxKind::Postfix) => {
                let valid = self.walk_postfix(node, context, flow);
                if valid && child(node, SyntaxKind::TrySuffix).is_some() {
                    self.check_given_back(flow, node) && self.check_ensures(flow)
                } else {
                    valid
                }
            }
            Some(SyntaxKind::Unary) => {
                let operand = node.children().last();
                // An operand can be a block with operators of its own.
                let take = takes_operand(node);
                let operator = !direct_operator_symbols(node, 1).is_empty();
                operand.is_none_or(|operand| {
                    self.walk_expression(
                        &operand,
                        if take {
                            UseContext::Take
                        } else if operator {
                            UseContext::Read
                        } else {
                            context
                        },
                        flow,
                    )
                })
            }
            Some(
                SyntaxKind::LogicalOr
                | SyntaxKind::LogicalAnd
                | SyntaxKind::Equality
                | SyntaxKind::Comparison
                | SyntaxKind::BitOr
                | SyntaxKind::BitXor
                | SyntaxKind::BitAnd
                | SyntaxKind::Shift
                | SyntaxKind::Additive
                | SyntaxKind::Multiplicative,
            ) => self.walk_binary(node, context, flow),
            Some(SyntaxKind::TupleOrGroup) => self.walk_tuple(node, context, flow),
            Some(SyntaxKind::ArrayExpression | SyntaxKind::ArrayRepeatExpression) => {
                children_vec(node, SyntaxKind::Expression)
                    .iter()
                    .all(|element| self.walk_expression(element, UseContext::Own, flow))
            }
            Some(SyntaxKind::IfExpression) => self.walk_if(node, context, flow),
            Some(SyntaxKind::MatchExpression) => self.walk_match(node, context, flow),
            Some(SyntaxKind::WhileExpression) => self.walk_while(node, flow),
            Some(SyntaxKind::LoopExpression) => self.walk_loop(node, flow),
            Some(SyntaxKind::ForExpression) => self.walk_for(node, flow),
            Some(SyntaxKind::Block) => self.walk_block(node, context, flow),
            _ => true,
        }
    }

    fn walk_path(&mut self, node: &SyntaxNode, context: UseContext, flow: &mut Flow) -> bool {
        if let Some(initializer) = child(node, SyntaxKind::RecordInitializer) {
            return children_vec(&initializer, SyntaxKind::FieldInit)
                .iter()
                .all(|field| {
                    if let Some(value) = child(field, SyntaxKind::Expression) {
                        self.walk_expression(&value, UseContext::Own, flow)
                    } else {
                        child(field, SyntaxKind::Identifier).is_some_and(|name| {
                            let name = identifier(&name).unwrap_or_default();
                            self.use_root(&name, UseContext::Own, field, flow)
                        })
                    }
                });
        }
        let Some(path) = child(node, SyntaxKind::Path) else {
            return true;
        };
        let name = path_name(&path);
        let name = name.rsplit("::").next().unwrap_or(&name);
        self.use_root(name, context, node, flow)
    }

    /// `unbox(b)` without `take`, with the fields or elements read from it: the
    /// call, its argument and the place that `b` names.
    fn box_read(&mut self, node: &SyntaxNode, flow: &Flow) -> Option<BoxRead> {
        let mut suffixes = node.children().skip(1);
        let call = suffixes.next()?;
        let projection = |suffix: &SyntaxNode| {
            let kind = syntax_kind(suffix);
            kind == Some(SyntaxKind::FieldSuffix) || kind == Some(SyntaxKind::IndexSuffix)
        };
        let calls = &self.checker.source_builtin_calls;
        let built_in = calls.get(&expression_id(self.module, &call));
        if !matches!(
            built_in,
            Some(CheckedBuiltinCall::Unbox | CheckedBuiltinCall::Contents)
        ) || !suffixes.all(|suffix| projection(&suffix))
        {
            return None;
        }
        let argument = child(
            &child(&call, SyntaxKind::ArgumentList)?,
            SyntaxKind::Argument,
        )?;
        let argument = child(&argument, SyntaxKind::Expression)?;
        let PlaceDesignation::Place {
            local_root,
            normalized: mut place,
        } = self.designate_place(&argument, flow)
        else {
            return None;
        };
        place.segments.push(PlaceSegment::Contents);
        let held = match self.expression_type(&argument)? {
            CanonicalType::Nominal { arguments, .. } => arguments.first()?.clone(),
            _ => return None,
        };
        Some(BoxRead {
            call,
            argument,
            local_root,
            place,
            held,
        })
    }

    fn walk_postfix(&mut self, node: &SyntaxNode, context: UseContext, flow: &mut Flow) -> bool {
        let propagation_context = if child(node, SyntaxKind::TrySuffix).is_some() {
            UseContext::Own
        } else {
            context
        };
        // Giving away an owned value still needs `unbox(take b)`.
        if let Some(read) = self.box_read(node, flow)
            && (!context.owns()
                || self.expression_type(node).is_some_and(|ty| {
                    is_copy(&ty, &self.environment.copy_definitions, self.checker, 1)
                }))
        {
            let mut valid = self.walk_expression(&read.argument, UseContext::Read, flow);
            for index in children(node, SyntaxKind::IndexSuffix) {
                if let Some(index) = child(&index, SyntaxKind::Expression) {
                    valid &= self.walk_expression(&index, UseContext::Read, flow);
                }
            }
            for step in [node, &read.call] {
                let step = expression_id(self.module, step);
                let calls = &mut self.checker.source_builtin_calls;
                calls.insert(step, CheckedBuiltinCall::Contents);
            }
            return valid;
        }
        let calls = children_vec(node, SyntaxKind::CallSuffix);
        if !calls.is_empty() {
            let mut valid = child(node, SyntaxKind::Primary)
                .is_none_or(|primary| self.walk_expression(&primary, UseContext::Read, flow));
            for suffix in node.children().skip(1) {
                match syntax_kind(&suffix) {
                    Some(SyntaxKind::CallSuffix) => valid &= self.walk_call(node, &suffix, flow),
                    Some(SyntaxKind::IndexSuffix) => {
                        if let Some(index) = child(&suffix, SyntaxKind::Expression) {
                            valid &= self.walk_expression(&index, UseContext::Read, flow);
                        }
                    }
                    _ => {}
                }
            }
            let projected = node
                .children()
                .collect::<Vec<_>>()
                .iter()
                .rev()
                .take_while(|suffix| syntax_kind(suffix) != Some(SyntaxKind::CallSuffix))
                .any(|suffix| syntax_kind(suffix) == Some(SyntaxKind::FieldSuffix));
            if valid
                && projected
                && propagation_context.owns()
                && self.expression_type(node).is_some_and(|ty| {
                    !is_copy(&ty, &self.environment.copy_definitions, self.checker, 1)
                })
            {
                self.emit_owned("O4006", node, propagation_context);
                return false;
            }
            return valid;
        }
        let projected = node.children().any(|child| {
            matches!(
                syntax_kind(&child),
                Some(SyntaxKind::FieldSuffix | SyntaxKind::IndexSuffix)
            )
        });
        if projected {
            let root = root_name(node);
            let mut valid = if let Some(name) = root
                .as_ref()
                .filter(|name| flow.roots.contains_key(name.as_ref()))
            {
                self.use_root(name, UseContext::Read, node, flow)
            } else {
                child(node, SyntaxKind::Primary)
                    .is_none_or(|primary| self.walk_expression(&primary, UseContext::Read, flow))
            };
            for index in children(node, SyntaxKind::IndexSuffix) {
                if let Some(expression) = child(&index, SyntaxKind::Expression) {
                    valid &= self.walk_expression(&expression, UseContext::Read, flow);
                }
            }
            if !valid {
                return false;
            }
            if propagation_context.owns() {
                let projection_copy = self.projected_type(node).is_some_and(|ty| {
                    is_copy(&ty, &self.environment.copy_definitions, self.checker, 1)
                });
                if self.checker.exhausted {
                    return false;
                }
                if !projection_copy {
                    let named = root.as_ref().and_then(|name| flow.roots.get(name.as_ref()));
                    self.emit_owned(
                        if named.is_some_and(|root| root.capability.is_some() && !root.is_lent()) {
                            "O4005"
                        } else if named.is_none() || propagation_context == UseContext::Take {
                            "O4006"
                        } else {
                            "O4002"
                        },
                        node,
                        propagation_context,
                    );
                    return false;
                }
            }
            return true;
        }
        child(node, SyntaxKind::Primary)
            .is_none_or(|primary| self.walk_expression(&primary, propagation_context, flow))
    }

    fn projected_type(&self, node: &SyntaxNode) -> Option<CanonicalType> {
        let primary = child(node, SyntaxKind::Primary)?;
        let mut ty = self.expression_type(&primary)?;
        for suffix in node.children() {
            match syntax_kind(&suffix) {
                Some(SyntaxKind::FieldSuffix) => {
                    let name = token_text(&suffix, TokenKind::Identifier)?;
                    ty = pattern::field_type(&self.environment.pattern_definitions, &ty, name)?;
                }
                Some(SyntaxKind::IndexSuffix) => {
                    ty = match ty {
                        CanonicalType::Array { element, .. } => *element,
                        _ => return None,
                    };
                }
                _ => {}
            }
        }
        Some(ty)
    }

    fn designate_place(&mut self, node: &SyntaxNode, flow: &Flow) -> PlaceDesignation {
        self.designate_place_prefix(node, flow, false)
    }

    fn designate_place_prefix(
        &mut self,
        node: &SyntaxNode,
        flow: &Flow,
        callee: bool,
    ) -> PlaceDesignation {
        let Some(kind) = syntax_kind(node) else {
            return PlaceDesignation::NotPlace;
        };
        match kind {
            SyntaxKind::TupleOrGroup => match grouped(node) {
                Some(nested) => self.designate_place(&nested, flow),
                None => PlaceDesignation::NotPlace,
            },
            SyntaxKind::Expression | SyntaxKind::Primary => node
                .children()
                .next()
                .map_or(PlaceDesignation::NotPlace, |nested| {
                    self.designate_place(&nested, flow)
                }),
            SyntaxKind::LogicalOr
            | SyntaxKind::LogicalAnd
            | SyntaxKind::Equality
            | SyntaxKind::Comparison
            | SyntaxKind::BitOr
            | SyntaxKind::BitXor
            | SyntaxKind::BitAnd
            | SyntaxKind::Shift
            | SyntaxKind::Additive
            | SyntaxKind::Multiplicative => {
                let mut operands = node.children();
                let Some(operand) = operands.next() else {
                    return PlaceDesignation::NotPlace;
                };
                if operands.next().is_some() {
                    PlaceDesignation::NotPlace
                } else {
                    self.designate_place(&operand, flow)
                }
            }
            SyntaxKind::Unary => {
                let symbols = direct_operator_symbols(node, 1);
                if takes_operand(node) || !symbols.is_empty() {
                    PlaceDesignation::NotPlace
                } else {
                    node.children()
                        .last()
                        .map_or(PlaceDesignation::NotPlace, |operand| {
                            self.designate_place(&operand, flow)
                        })
                }
            }
            SyntaxKind::PathPrimary => {
                let Some(path) = child(node, SyntaxKind::Path) else {
                    return PlaceDesignation::NotPlace;
                };
                let name = path_name(&path);
                let name: Box<str> = name.rsplit("::").next().unwrap_or(&name).into();
                let Some(root) = flow.roots.get(name.as_ref()) else {
                    return PlaceDesignation::NotPlace;
                };
                let normalized = root.capability.as_ref().map_or_else(
                    || NormalizedPlace::root(name.clone()),
                    |capability| capability.place.clone(),
                );
                PlaceDesignation::Place {
                    local_root: name,
                    normalized,
                }
            }
            SyntaxKind::Postfix => {
                let (local_root, mut normalized, mut ty, first) =
                    if let Some(read) = self.box_read(node, flow) {
                        (read.local_root, read.place, Some(read.held), 2)
                    } else {
                        let Some(primary) = child(node, SyntaxKind::Primary) else {
                            return PlaceDesignation::NotPlace;
                        };
                        let PlaceDesignation::Place {
                            local_root,
                            normalized,
                        } = self.designate_place(&primary, flow)
                        else {
                            return PlaceDesignation::NotPlace;
                        };
                        (local_root, normalized, self.expression_type(&primary), 1)
                    };
                for suffix in node.children().skip(first) {
                    match syntax_kind(&suffix) {
                        Some(SyntaxKind::FieldSuffix) => {
                            let Some(field) = token_text(&suffix, TokenKind::Identifier) else {
                                return PlaceDesignation::NotPlace;
                            };
                            let Some(current) = ty.take() else {
                                return PlaceDesignation::NotPlace;
                            };
                            ty = pattern::field_type(
                                &self.environment.pattern_definitions,
                                &current,
                                field,
                            );
                            normalized.segments.push(PlaceSegment::Field(
                                normalize_identifier(field).into_boxed_str(),
                            ));
                        }
                        Some(SyntaxKind::IndexSuffix) => {
                            let Some(index) = child(&suffix, SyntaxKind::Expression) else {
                                return PlaceDesignation::NotPlace;
                            };
                            let Some(CanonicalType::Array { element, length }) = ty.take() else {
                                return PlaceDesignation::NotPlace;
                            };
                            let key = self.known_usize(&index, flow);
                            if key.is_some_and(|key| key >= u128::from(length)) {
                                return PlaceDesignation::Panics;
                            }
                            normalized.segments.push(PlaceSegment::Index(key));
                            ty = Some(*element);
                        }
                        Some(SyntaxKind::CallSuffix) if callee => break,
                        _ => return PlaceDesignation::NotPlace,
                    }
                }
                PlaceDesignation::Place {
                    local_root,
                    normalized,
                }
            }
            _ => PlaceDesignation::NotPlace,
        }
    }

    fn known_usize(&mut self, node: &SyntaxNode, flow: &Flow) -> Option<u128> {
        if !self.charge() {
            return None;
        }
        match syntax_kind(node)? {
            SyntaxKind::Expression | SyntaxKind::Primary | SyntaxKind::Literal => {
                self.known_usize(&node.children().next()?, flow)
            }
            SyntaxKind::IntegerLiteral => {
                let literal = token_text(node, TokenKind::IntegerLiteral)?;
                parse_integer(literal).filter(|value| *value <= self.usize_mask())
            }
            SyntaxKind::PathPrimary => {
                let name = root_name(node)?;
                if flow.roots.contains_key(name.as_ref()) {
                    return None;
                }
                match self
                    .environment
                    .constant_values
                    .get(name.as_ref())?
                    .as_ref()
                {
                    ConstValue::Unsigned(value) => Some(*value),
                    _ => None,
                }
            }
            SyntaxKind::Postfix => {
                let mut children = node.children();
                let primary = children.next()?;
                children
                    .next()
                    .is_none()
                    .then(|| self.known_usize(&primary, flow))?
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
                    return self.known_usize(operands.first()?, flow);
                }
                if operands.len() != symbols.len() + 1 {
                    return None;
                }
                let mut value = self.known_usize(&operands[0], flow)?;
                for (symbol, operand) in symbols.iter().zip(&operands[1..]) {
                    let right = self.known_usize(operand, flow)?;
                    value = self.apply_usize_binary(symbol, value, right)?;
                }
                Some(value)
            }
            SyntaxKind::Unary => {
                let operand = node.children().last()?;
                let symbols = direct_operator_symbols(node, 1);
                let mut value = self.known_usize(&operand, flow)?;
                for symbol in symbols.iter().rev() {
                    if symbol.as_ref() != "~" {
                        return None;
                    }
                    value = !value & self.usize_mask();
                }
                Some(value)
            }
            _ => None,
        }
    }

    fn apply_usize_binary(&self, symbol: &str, left: u128, right: u128) -> Option<u128> {
        let mask = self.usize_mask();
        let value = match symbol {
            "+" => left.checked_add(right)?,
            "-" => left.checked_sub(right)?,
            "*" => left.checked_mul(right)?,
            "/" => left.checked_div(right)?,
            "%" => left.checked_rem(right)?,
            "&" => left & right,
            "|" => left | right,
            "^" => left ^ right,
            "<<" => (right < u128::from(self.environment.pointer_width))
                .then(|| left.wrapping_shl(right as u32) & mask)?,
            ">>" => (right < u128::from(self.environment.pointer_width))
                .then(|| left >> right as u32)?,
            _ => return None,
        };
        (value <= mask).then_some(value)
    }

    fn usize_mask(&self) -> u128 {
        match self.environment.pointer_width {
            32 => u128::from(u32::MAX),
            64 => u128::from(u64::MAX),
            _ => 0,
        }
    }

    fn access_allowed(
        &mut self,
        local_root: &str,
        mode: AccessMode,
        node: &SyntaxNode,
        flow: &Flow,
    ) -> bool {
        let Some(root) = flow.roots.get(local_root) else {
            self.emit("O4007", node);
            return false;
        };
        if mode == AccessMode::Shared {
            return true;
        }
        match root.capability.as_ref().map(|capability| capability.mode) {
            Some(AccessMode::Shared) => {
                self.emit("O4003", node);
                false
            }
            Some(AccessMode::Exclusive) => true,
            None if root.mutable => true,
            None => {
                self.emit("O4007", node);
                false
            }
        }
    }

    fn reserve(
        &mut self,
        mode: AccessMode,
        place: NormalizedPlace,
        node: &SyntaxNode,
        report_conflict: bool,
    ) -> bool {
        let conflict = self.active.iter().find(|active| {
            places_overlap(&active.place, &place)
                && (active.mode == AccessMode::Exclusive || mode == AccessMode::Exclusive)
        });
        if let Some(prior) = conflict {
            if report_conflict {
                self.checker.emit_access_conflict(
                    &expression_id(self.module, node),
                    prior.mode.as_str(),
                    &prior.source,
                    &prior.place.display(),
                    mode.as_str(),
                    &place.display(),
                );
            }
            return false;
        }
        self.active.push(ActiveAccess {
            mode,
            place,
            source: expression_id(self.module, node),
        });
        true
    }

    /// Keep the affine place `value` reads as it is until its use is over.
    fn reserve_read(&mut self, value: &SyntaxNode, site: &SyntaxNode, flow: &Flow) -> bool {
        self.owned_place_read(value, flow)
            .is_none_or(|(_, _, place)| self.reserve(AccessMode::Shared, place, site, true))
    }

    fn walk_call(&mut self, node: &SyntaxNode, call: &SyntaxNode, flow: &mut Flow) -> bool {
        let path =
            child(node, SyntaxKind::Primary).and_then(|primary| direct_source_path(&primary));
        let function = path.as_ref().and_then(|path| {
            // Constructors own their payloads; a same-named function is not their signature.
            if pattern::variant_constructor(
                self.module,
                &self.environment.pattern_definitions,
                &pattern::path_segments(path),
            )
            .is_some()
            {
                return None;
            }
            let name = path_name(path);
            self.environment.functions.get(name.as_str()).or_else(|| {
                name.rsplit("::")
                    .next()
                    .and_then(|local| self.environment.functions.get(local))
            })
        });
        let arguments = child(call, SyntaxKind::ArgumentList)
            .map(|list| children_vec(&list, SyntaxKind::Argument))
            .unwrap_or_default();
        let access_start = self.active.len();
        let mut valid = true;
        let mut conflict_reported = false;
        if self
            .checker
            .source_indirect_calls
            .contains_key(&expression_id(self.module, call))
            && child(node, SyntaxKind::CallSuffix)
                .is_some_and(|first| first.text_range() == call.text_range())
            && let PlaceDesignation::Place { normalized, .. } =
                self.designate_place_prefix(node, flow, true)
        {
            valid &= self.reserve(AccessMode::Shared, normalized, call, true);
        }
        for (index, argument) in arguments.iter().enumerate() {
            let mode = match self
                .checker
                .source_indirect_calls
                .get(&expression_id(self.module, call))
            {
                Some(CanonicalType::Function { parameters, .. }) => {
                    parameters.get(index).map(|parameter| parameter.mode)
                }
                _ => function
                    .and_then(|function| function.generic.parameter_modes.get(index))
                    .copied(),
            };
            if let Some(expression) = child(argument, SyntaxKind::Expression) {
                match mode {
                    Some(ParameterMode::Read | ParameterMode::Write) => {
                        let evaluated = self.walk_expression(&expression, UseContext::Read, flow);
                        valid &= evaluated;
                        if !evaluated {
                            continue;
                        }
                        match self.designate_place(&expression, flow) {
                            PlaceDesignation::Place {
                                local_root,
                                normalized,
                            } => {
                                let access_mode = if mode == Some(ParameterMode::Write) {
                                    AccessMode::Exclusive
                                } else {
                                    AccessMode::Shared
                                };
                                // What a box holds can only be read in place so far.
                                if access_mode == AccessMode::Exclusive
                                    && normalized.segments.contains(&PlaceSegment::Contents)
                                {
                                    self.emit("O4007", argument);
                                    valid = false;
                                    continue;
                                }
                                if !self.access_allowed(&local_root, access_mode, argument, flow) {
                                    valid = false;
                                    continue;
                                }
                                let reserved = self.reserve(
                                    access_mode,
                                    normalized,
                                    argument,
                                    !conflict_reported,
                                );
                                if !reserved {
                                    conflict_reported = true;
                                    valid = false;
                                }
                            }
                            PlaceDesignation::Panics => flow.reachable = false,
                            PlaceDesignation::NotPlace if mode == Some(ParameterMode::Write) => {
                                self.emit("O4007", argument);
                                valid = false;
                            }
                            // A block can end by reading an owned variable. The
                            // call reads it as if it were the argument itself.
                            PlaceDesignation::NotPlace => {
                                valid &= self.reserve_read(&expression, argument, flow);
                            }
                        }
                    }
                    Some(ParameterMode::Take) | None => {
                        valid &= self.walk_expression(&expression, UseContext::Own, flow);
                    }
                }
            }
        }
        self.active.truncate(access_start);
        if valid
            && self.expression_type(node) == Some(CanonicalType::Primitive(PrimitiveType::Never))
        {
            flow.reachable = false;
        }
        valid
    }

    fn walk_binary(&mut self, node: &SyntaxNode, context: UseContext, flow: &mut Flow) -> bool {
        let operands = node.children().collect::<Vec<_>>();
        let short_circuit = matches!(
            syntax_kind(node),
            Some(SyntaxKind::LogicalAnd | SyntaxKind::LogicalOr)
        );
        let Some(first) = operands.first() else {
            return true;
        };
        if operands.len() == 1 {
            return self.walk_expression(first, context, flow);
        }
        let mut valid = self.walk_expression(first, UseContext::Read, flow);
        // OP-003. `==` and `!=` read an owned left side where it is stored, so
        // the right side cannot change it. A third operand sees only a `bool`.
        let access_start = self.active.len();
        if valid
            && syntax_kind(node) == Some(SyntaxKind::Equality)
            && let Some((_, _, place)) = self.owned_place_read(first, flow)
        {
            self.active.push(ActiveAccess {
                mode: AccessMode::Shared,
                place,
                source: expression_id(self.module, first),
            });
        }
        for operand in &operands[1..] {
            if short_circuit {
                let skipped = flow.clone();
                let mut evaluated = flow.clone();
                valid &= self.walk_expression(operand, UseContext::Read, &mut evaluated);
                flow.join_from(&[skipped, evaluated]);
            } else {
                valid &= self.walk_expression(operand, UseContext::Read, flow);
            }
            self.active.truncate(access_start);
        }
        valid
    }

    fn walk_tuple(&mut self, node: &SyntaxNode, context: UseContext, flow: &mut Flow) -> bool {
        if let Some(nested) = grouped(node) {
            self.walk_expression(&nested, context, flow)
        } else {
            children_vec(node, SyntaxKind::Expression)
                .iter()
                .all(|element| self.walk_expression(element, UseContext::Own, flow))
        }
    }

    fn walk_if(&mut self, node: &SyntaxNode, context: UseContext, flow: &mut Flow) -> bool {
        let Some(condition) = child(node, SyntaxKind::Expression) else {
            return true;
        };
        let mut valid = self.walk_expression(&condition, UseContext::Read, flow);
        let context = context.of_branch();
        let entry = flow.clone();
        let blocks = children_vec(node, SyntaxKind::Block);
        let Some(then_block) = blocks.first() else {
            return valid;
        };
        let mut then_flow = entry.clone();
        valid &= self.walk_block(then_block, context, &mut then_flow);
        let mut else_flow = entry.clone();
        if let Some(else_block) = blocks.get(1) {
            valid &= self.walk_block(else_block, context, &mut else_flow);
        } else if let Some(else_if) = child(node, SyntaxKind::IfExpression) {
            valid &= self.walk_if(&else_if, context, &mut else_flow);
        }
        flow.join_from(&[then_flow, else_flow]);
        valid
    }

    fn walk_match(&mut self, node: &SyntaxNode, context: UseContext, flow: &mut Flow) -> bool {
        let Some(scrutinee) = child(node, SyntaxKind::Expression) else {
            return true;
        };
        let arms = children_vec(node, SyntaxKind::MatchArm);
        let scrutinee_place = match self.designate_place(&scrutinee, flow) {
            PlaceDesignation::Place { normalized, .. } => Some(normalized),
            PlaceDesignation::Panics | PlaceDesignation::NotPlace => None,
        };
        let bindings = arms
            .iter()
            .map(|arm| {
                child(arm, SyntaxKind::Pattern)
                    .map(|pattern| self.pattern_bindings(&pattern))
                    .unwrap_or_default()
            })
            .collect::<Vec<_>>();
        let mut consuming = false;
        for (_, ty) in bindings.iter().flatten() {
            consuming |= !is_copy(ty, &self.environment.copy_definitions, self.checker, 1);
        }
        consuming &= scrutinee_place.is_none();
        if self.checker.exhausted {
            return false;
        }
        let mut valid = self.walk_expression(
            &scrutinee,
            if consuming {
                UseContext::Own
            } else {
                UseContext::Read
            },
            flow,
        );
        let mut fallthrough = flow.clone();
        let mut exits = Vec::new();
        for (arm, bindings) in arms.into_iter().zip(bindings) {
            let access_start = self.active.len();
            let binding_places = child(&arm, SyntaxKind::Pattern)
                .zip(scrutinee_place.as_ref())
                .map(|(pattern, source)| pattern_binding_places(&pattern, source))
                .unwrap_or_default();
            let mut arm_flow = fallthrough.clone();
            arm_flow.begin_scope();
            let binding_names = bindings
                .iter()
                .map(|(name, _)| name.clone())
                .collect::<Vec<_>>();
            for (name, ty) in bindings {
                let copy = is_copy(&ty, &self.environment.copy_definitions, self.checker, 1);
                let capability = (!consuming)
                    .then(|| binding_places.get(name.as_ref()).cloned())
                    .flatten()
                    .map(|place| Capability {
                        mode: AccessMode::Shared,
                        place,
                    });
                if let Some(capability) = &capability {
                    self.active.push(ActiveAccess {
                        mode: AccessMode::Shared,
                        place: capability.place.clone(),
                        source: expression_id(self.module, &scrutinee),
                    });
                }
                arm_flow.declare(name, false, copy, consuming, capability);
            }
            let expressions = children_vec(&arm, SyntaxKind::Expression);
            let guarded = pattern::has_guard(&arm);
            let body = if guarded {
                if let Some(guard) = expressions.first() {
                    // Candidate payloads are loans until the guard selects the arm.
                    for name in &binding_names {
                        arm_flow.roots.get_mut(name.as_ref()).unwrap().owned = false;
                    }
                    valid &= self.walk_expression(guard, UseContext::Read, &mut arm_flow);
                    let mut failed_guard = arm_flow.clone();
                    self.close_scope(&mut failed_guard, &arm);
                    fallthrough.join_from(&[fallthrough.clone(), failed_guard]);
                    for name in &binding_names {
                        arm_flow.roots.get_mut(name.as_ref()).unwrap().owned = consuming;
                    }
                }
                expressions.get(1)
            } else {
                expressions.first()
            };
            if let Some(body) = body {
                valid &= self.walk_expression(body, context.of_branch(), &mut arm_flow);
            }
            self.close_scope(&mut arm_flow, &arm);
            self.active.truncate(access_start);
            exits.push(arm_flow);
        }
        if !exits.is_empty() {
            flow.join_from(&exits);
        } else {
            flow.reachable = false;
        }
        valid
    }

    fn pattern_bindings(&self, pattern: &SyntaxNode) -> Vec<(Box<str>, CanonicalType)> {
        let mut identifiers = Vec::new();
        descendants(pattern, SyntaxKind::Identifier, &mut identifiers);
        identifiers
            .into_iter()
            .filter_map(|site| {
                let id = expression_id(self.module, &site);
                let ty = self.checker.source_pattern_bindings.get(&id)?;
                let name = identifier(&site)?;
                Some((name.into(), ty.clone()))
            })
            .collect()
    }

    // Each loop goes over its body until nothing changes. An error ends that at
    // once: what the body left behind is not reliable, so another pass would
    // blame correct lines or never settle.
    fn walk_while(&mut self, node: &SyntaxNode, flow: &mut Flow) -> bool {
        let Some(condition) = child(node, SyntaxKind::Expression) else {
            return true;
        };
        let Some(block) = child(node, SyntaxKind::Block) else {
            return true;
        };
        let preheader = flow.clone();
        let mut header = preheader.clone();
        let mut break_exits = Vec::new();
        let mut valid = true;
        let maximum = header.roots.len().saturating_add(2);
        let original_recording = self.record_cleanup;
        let mut converged = false;
        for iteration in 0..maximum {
            self.record_cleanup = original_recording && iteration == 0;
            let mut condition_flow = header.clone();
            valid &= self.walk_expression(&condition, UseContext::Read, &mut condition_flow);
            let mut body_flow = condition_flow.clone();
            self.loops.push(LoopFrame::new(body_flow.scopes.len()));
            valid &= self.walk_block(&block, UseContext::Unused, &mut body_flow);
            let frame = self.loops.pop().unwrap();
            break_exits.extend(frame.breaks);
            let mut backedges = frame.continues;
            if body_flow.reachable {
                backedges.push(body_flow);
            }
            let mut next = preheader.clone();
            if !backedges.is_empty() {
                let mut alternatives = vec![preheader.clone()];
                alternatives.extend(backedges);
                next.join_from(&alternatives);
            }
            let settled = next.same_root_states(&header);
            header = next;
            if settled || !valid {
                converged = true;
                break;
            }
        }
        self.record_cleanup = original_recording;
        if !converged && !self.checker.exhausted {
            self.checker.exhaust(TypeLimit::Operations);
            return false;
        }
        let mut condition_exit = header.clone();
        valid &= self.walk_expression(&condition, UseContext::Read, &mut condition_exit);
        break_exits.push(condition_exit);
        flow.join_from(&break_exits);
        valid
    }

    /// Both ends are read once. Then the body runs any number of times, also
    /// none, each time with a new counter.
    fn walk_for(&mut self, node: &SyntaxNode, flow: &mut Flow) -> bool {
        let ends = children_vec(node, SyntaxKind::Expression);
        let mut valid = ends
            .iter()
            .all(|end| self.walk_expression(end, UseContext::Read, flow));
        let Some(block) = child(node, SyntaxKind::Block) else {
            return valid;
        };
        if !flow.reachable {
            return valid;
        }
        let counter = child(node, SyntaxKind::Identifier)
            .and_then(|name| identifier(&name).map(Box::<str>::from));
        let preheader = flow.clone();
        let mut header = preheader.clone();
        let mut exits = Vec::new();
        let maximum = header.roots.len().saturating_add(2);
        let original_recording = self.record_cleanup;
        let mut converged = false;
        for iteration in 0..maximum {
            self.record_cleanup = original_recording && iteration == 0;
            let mut body = header.clone();
            self.loops.push(LoopFrame::new(body.scopes.len()));
            body.begin_scope();
            if let Some(name) = &counter {
                body.declare(name.clone(), false, true, true, None);
            }
            valid &= self.walk_block(&block, UseContext::Unused, &mut body);
            self.close_scope(&mut body, &block);
            let frame = self.loops.pop().unwrap();
            exits.extend(frame.breaks);
            let mut entries = vec![preheader.clone()];
            entries.extend(frame.continues);
            if body.reachable {
                entries.push(body);
            }
            let mut next = preheader.clone();
            next.join_from(&entries);
            converged = next.same_root_states(&header) || !valid;
            header = next;
            if converged {
                break;
            }
        }
        self.record_cleanup = original_recording;
        if !converged && !self.checker.exhausted {
            self.checker.exhaust(TypeLimit::Operations);
            return false;
        }
        exits.push(header);
        flow.join_from(&exits);
        valid
    }

    fn walk_loop(&mut self, node: &SyntaxNode, flow: &mut Flow) -> bool {
        let Some(block) = child(node, SyntaxKind::Block) else {
            flow.reachable = false;
            return true;
        };
        let preheader = flow.clone();
        let mut header = preheader.clone();
        let mut break_exits = Vec::new();
        let mut valid = true;
        let maximum = header.roots.len().saturating_add(2);
        let original_recording = self.record_cleanup;
        let mut converged = false;
        for iteration in 0..maximum {
            self.record_cleanup = original_recording && iteration == 0;
            let mut body_flow = header.clone();
            self.loops.push(LoopFrame::new(body_flow.scopes.len()));
            valid &= self.walk_block(&block, UseContext::Unused, &mut body_flow);
            let frame = self.loops.pop().unwrap();
            break_exits.extend(frame.breaks);
            let mut backedges = frame.continues;
            if body_flow.reachable {
                backedges.push(body_flow);
            }
            let mut next = preheader.clone();
            if !backedges.is_empty() {
                let mut alternatives = vec![preheader.clone()];
                alternatives.extend(backedges);
                next.join_from(&alternatives);
            } else {
                next.reachable = false;
            }
            if next.same_root_states(&header) || !valid {
                converged = true;
                break;
            }
            header = next;
        }
        self.record_cleanup = original_recording;
        if !converged && !self.checker.exhausted {
            self.checker.exhaust(TypeLimit::Operations);
            return false;
        }
        if break_exits.is_empty() {
            flow.reachable = false;
        } else {
            flow.join_from(&break_exits);
        }
        valid
    }

    fn close_scope(&mut self, flow: &mut Flow, site: &SyntaxNode) {
        let Some(roots) = flow.scopes.pop() else {
            return;
        };
        let cleanup = flow.cleanup_roots(&roots);
        for root in roots.into_iter().rev() {
            if let Some(shadowed) = root.shadowed {
                flow.roots.insert(root.name, shadowed);
            } else {
                flow.roots.remove(&root.name);
            }
        }
        if flow.reachable && self.record_cleanup {
            for name in cleanup {
                self.cleanup.push(CleanupFact {
                    root: name,
                    kind: CleanupKind::Drop,
                    site: expression_id(self.module, site),
                });
            }
        }
    }

    fn record_exit_drops(&mut self, flow: &Flow, site: &SyntaxNode, retained_scopes: usize) {
        if !self.record_cleanup {
            return;
        }
        for name in exit_cleanup_roots(flow, retained_scopes) {
            self.cleanup.push(CleanupFact {
                root: name,
                kind: CleanupKind::Drop,
                site: expression_id(self.module, site),
            });
        }
    }
}

fn needs_replacement_drop(root: &Root) -> bool {
    root.initialized && !root.copy
}

fn places_overlap(left: &NormalizedPlace, right: &NormalizedPlace) -> bool {
    if left.root != right.root {
        return false;
    }
    for (left, right) in left.segments.iter().zip(&right.segments) {
        match (left, right) {
            (PlaceSegment::Field(left), PlaceSegment::Field(right)) if left != right => {
                return false;
            }
            (PlaceSegment::Index(Some(left)), PlaceSegment::Index(Some(right)))
                if left != right =>
            {
                return false;
            }
            _ => {}
        }
    }
    true
}

fn pattern_binding_places(
    pattern: &SyntaxNode,
    source: &NormalizedPlace,
) -> BTreeMap<Box<str>, NormalizedPlace> {
    let mut output = BTreeMap::new();
    collect_pattern_binding_places(pattern, source, &mut output);
    output
}

fn collect_pattern_binding_places(
    pattern: &SyntaxNode,
    source: &NormalizedPlace,
    output: &mut BTreeMap<Box<str>, NormalizedPlace>,
) {
    match syntax_kind(pattern) {
        Some(SyntaxKind::Pattern) => {
            if let Some(nested) = pattern.children().next() {
                collect_pattern_binding_places(&nested, source, output);
            }
        }
        Some(SyntaxKind::Identifier) => {
            if let Some(name) = identifier(pattern) {
                output.insert(name.into(), source.clone());
            }
        }
        Some(SyntaxKind::RecordPattern) => {
            for field in children(pattern, SyntaxKind::FieldPattern) {
                let Some(name) = child(&field, SyntaxKind::Identifier)
                    .and_then(|name| identifier(&name).map(Box::<str>::from))
                else {
                    continue;
                };
                let projected = source.clone().field(name.clone());
                if let Some(nested) = child(&field, SyntaxKind::Pattern) {
                    collect_pattern_binding_places(&nested, &projected, output);
                } else {
                    output.insert(name, projected);
                }
            }
        }
        Some(SyntaxKind::TuplePattern | SyntaxKind::VariantPattern) => {
            for (index, nested) in children(pattern, SyntaxKind::Pattern).enumerate() {
                collect_pattern_binding_places(
                    &nested,
                    &source.clone().field(format!("#{index}")),
                    output,
                );
            }
        }
        _ => {}
    }
}

fn needs_scope_cleanup(root: &Root) -> bool {
    root.initialized && root.owned && !root.copy
}

fn exit_cleanup_roots(flow: &Flow, retained_scopes: usize) -> Vec<Box<str>> {
    flow.scopes
        .iter()
        .skip(retained_scopes)
        .rev()
        .flat_map(|scope| scope.iter().rev())
        .filter(|root| flow.roots.get(&root.name).is_some_and(needs_scope_cleanup))
        .map(|root| root.name.clone())
        .collect()
}

/// The expression that gives a block its value, if `value` is a block.
fn block_value(value: &SyntaxNode) -> Option<SyntaxNode> {
    let mut current = value.clone();
    while syntax_kind(&current) != Some(SyntaxKind::Block) {
        let operator = current.direct_tokens().any(|token| {
            matches!(token.leaf_kind(), LeafKind::Token(kind)
                if !matches!(kind, TokenKind::LeftParen | TokenKind::RightParen))
        });
        let mut nested = current.children();
        let only = nested.next().filter(|_| nested.next().is_none())?;
        if operator {
            return None;
        }
        current = only;
    }
    children_vec(&current, SyntaxKind::Expression).pop()
}

/// The expression inside plain parentheses, as opposed to a tuple.
fn grouped(node: &SyntaxNode) -> Option<SyntaxNode> {
    let mut elements = children(node, SyntaxKind::Expression);
    let only = elements.next().filter(|_| elements.next().is_none())?;
    let tuple = node
        .direct_tokens()
        .any(|token| token.leaf_kind() == LeafKind::Token(TokenKind::Comma));
    (!tuple).then_some(only)
}

fn takes_operand(unary: &SyntaxNode) -> bool {
    unary
        .direct_tokens()
        .any(|token| token.leaf_kind() == LeafKind::Token(TokenKind::KwTake))
}

fn root_name(node: &SyntaxNode) -> Option<Box<str>> {
    let primary = child(node, SyntaxKind::Primary);
    let path = direct_source_path(primary.as_ref().unwrap_or(node))?;
    let name = path_name(&path);
    name.rsplit("::").next().map(Into::into)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn must_join_and_copy_take_are_minimal() {
        let mut entry = Flow::entry();
        entry.begin_scope();
        entry.declare("affine".into(), true, false, true, None);
        entry.declare("copy".into(), false, true, true, None);
        let mut moved = entry.clone();
        moved.roots.get_mut("affine").unwrap().initialized = false;
        moved.roots.get_mut("copy").unwrap().initialized = true;
        entry.join_from(&[entry.clone(), moved]);
        assert!(!entry.roots["affine"].initialized);
        assert!(entry.roots["copy"].initialized);
    }

    #[test]
    fn cleanup_is_reverse_declaration_order_and_omits_copy_and_moved_roots() {
        let mut flow = Flow::entry();
        flow.begin_scope();
        flow.declare("first".into(), false, false, true, None);
        flow.declare("copy".into(), false, true, true, None);
        flow.declare("borrowed".into(), false, false, false, None);
        flow.declare("moved".into(), false, false, true, None);
        flow.declare("last".into(), false, false, true, None);
        flow.roots.get_mut("moved").unwrap().initialized = false;
        assert_eq!(
            flow.cleanup_roots(&flow.scopes[0]),
            [Box::<str>::from("last"), Box::<str>::from("first")]
        );
        assert!(needs_replacement_drop(&flow.roots["first"]));
        assert!(!needs_replacement_drop(&flow.roots["copy"]));
        assert!(!needs_replacement_drop(&flow.roots["moved"]));
        assert!(!needs_scope_cleanup(&flow.roots["borrowed"]));

        flow.begin_scope();
        flow.declare("inner".into(), false, false, true, None);
        assert_eq!(exit_cleanup_roots(&flow, 1), [Box::<str>::from("inner")]);
    }
}
