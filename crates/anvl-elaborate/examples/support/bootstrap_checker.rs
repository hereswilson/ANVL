//! What the Rust compiler says each name stands for and which type each expression has,
//! in the formats of names.anvl and types.anvl. The answers are the facts that its type
//! checker keeps for the later steps, so this does not look up or infer anything itself.
//! The checker keeps none for names in types and in the values of constants.
use anvl_resolve::{
    ModuleInput, ResolveLimits, ResolvedModule, normalize_identifier, resolve_graph,
};
use anvl_spec::{PRELUDE_NOMINAL_TYPES, SyntaxKind as K, TokenKind};
use anvl_syntax::{
    LeafKind, LexLimits, NodeKind, ParseLimits, Parsed, SourceText, SyntaxNodeView as SyntaxNode,
    TreeLimits, lex, parse,
};
use anvl_type::{
    CanonicalType, CheckMode, CheckedBinderDescriptor, CheckedGraph, CheckedLoweringFacts,
    ConstConfig, ParameterMode, PatternConfig, TypeLimits, check_modules, source_expression_id,
};
use std::collections::{BTreeMap, BTreeSet};

type Span = (usize, usize);

/// What there is to say about the first file, or the code of each diagnostic in it and
/// the bytes it covers. The names of all files are connected before the types are checked.
pub enum Checked<T> {
    Accepted(T),
    Unconnected(Vec<(String, Span)>),
    Refused(Vec<(String, Span)>),
}

/// The lines for declarations and values, and the places of the other names.
pub type Names = Checked<(BTreeSet<String>, BTreeSet<Span>)>;

/// The type of every expression that the checker has recorded, and the bytes of each
/// constant, because it records none for their values.
pub type Types = Checked<(BTreeMap<Span, String>, Vec<Span>)>;

fn parsed(source: &str) -> Option<Parsed> {
    let text = SourceText::new(source.as_bytes());
    let lexed = lex(&text, LexLimits::new(source.len())).ok()?;
    let tree = TreeLimits::new(source.len(), 1_000_000, 512);
    let limits = ParseLimits::new(2_000_000, 500_000, 256, tree);
    let parsed = parse(&text, &lexed, limits).ok()?;
    (parsed.is_complete() && parsed.is_lexically_accepted() && !parsed.recovered())
        .then_some(parsed)
}

/// Check `(path, source)` files and describe the first one. `None` if one of them does
/// not parse. Without a diagnostic, the checker has stopped before it could say where.
fn check<T>(
    files: &[(&str, &str)],
    describe: impl FnOnce(&Parsed, &ResolvedModule, &[ResolvedModule], &CheckedGraph) -> T,
) -> Option<Checked<T>> {
    let parsed: Vec<_> = files
        .iter()
        .map(|(_, source)| parsed(source))
        .collect::<Option<_>>()?;
    let inputs: Vec<_> = std::iter::zip(files, &parsed)
        .map(|((path, _), parsed)| ModuleInput::new("names", path, parsed))
        .collect();
    let most = 10_000_000;
    let limits = ResolveLimits::new(most, most, most, most, most, most);
    let Ok(resolved) = resolve_graph(&inputs, limits) else {
        return None;
    };
    if !resolved.is_build_accepted() {
        let first = |found: &&anvl_resolve::ResolveDiagnostic| found.module_path() == files[0].0;
        let found = resolved.diagnostics().iter().filter(first);
        let found = found.map(|d| (d.code().into(), (d.span().start, d.span().end)));
        return Some(Checked::Unconnected(found.collect()));
    }
    let limits = TypeLimits::new(256, most, most, most, 128, most, 67_108_864).unwrap();
    let (constants, patterns) = (ConstConfig::core0(64).unwrap(), PatternConfig::core0());
    let Ok(checked) = check_modules(
        &inputs,
        &resolved,
        limits,
        CheckMode::Build,
        constants,
        patterns,
    ) else {
        return Some(Checked::Refused(Vec::new()));
    };
    let module = resolved
        .modules()
        .iter()
        .find(|module| module.module_path() == files[0].0)?;
    if !checked.is_build_accepted() {
        // A mistake about a whole declaration is at its name.
        let item = |label: &str| {
            let item = module.symbols().iter().find(|item| item.id() == label)?;
            Some((item.span().start, item.span().end))
        };
        let found = checked.diagnostics().iter().filter_map(|d| {
            let place = place(d.expression(), files[0].0);
            let place = place.or_else(|| item(d.expression()));
            let place = place.or_else(|| item(d.declaration()?));
            Some((d.code().into(), place?))
        });
        return Some(Checked::Refused(found.collect()));
    }
    let described = describe(&parsed[0], module, resolved.modules(), &checked);
    Some(Checked::Accepted(described))
}

/// An expression is `MODULE:START:END`. Those in other modules do not count.
fn place(label: &str, module: &str) -> Option<Span> {
    let (label, end) = label.rsplit_once(':')?;
    let (path, start) = label.rsplit_once(':')?;
    (path == module).then_some((start.parse().ok()?, end.parse().ok()?))
}

/// What every name of the first file stands for.
pub fn names(files: &[(&str, &str)]) -> Option<Names> {
    check(files, |parsed, module, _, checked| {
        let mut walk = Walk {
            module,
            facts: checked.lowering_facts(),
            items: BTreeMap::new(),
            locals: BTreeMap::new(),
            lines: BTreeSet::new(),
            others: BTreeSet::new(),
            constant: false,
        };
        let root = parsed.root().view();
        walk.declarations(&root);
        walk.uses(&root);
        (walk.lines, walk.others)
    })
}

/// The type of every expression of the first file.
pub fn types(files: &[(&str, &str)]) -> Option<Types> {
    check(files, |parsed, module, modules, checked| {
        let expressions = checked.expressions().iter();
        let own = expressions
            .filter_map(|found| Some((place(found.id(), module.module_path())?, found.ty())));
        let types = own.map(|(place, ty)| (place, spelled(ty, modules)));
        let root = parsed.root().view();
        let items = children(&root, K::Item).filter_map(|item| child(&item, K::ConstDecl));
        let constants = items.map(|item| (item.text_range().start, item.text_range().end));
        (types.collect(), constants.collect())
    })
}

/// A type as a program writes it. `#0` is the first type parameter of the item.
fn spelled(ty: &CanonicalType, modules: &[ResolvedModule]) -> String {
    let list = |types: &[CanonicalType]| {
        let types = types.iter().map(|ty| spelled(ty, modules));
        types.collect::<Vec<_>>().join(", ")
    };
    match ty {
        CanonicalType::Primitive(primitive) => primitive.as_str().into(),
        CanonicalType::Nominal { symbol, arguments } => {
            let known = PRELUDE_NOMINAL_TYPES
                .iter()
                .find(|nominal| nominal.symbol == symbol.as_ref());
            let mut declared = modules.iter().flat_map(ResolvedModule::symbols);
            let name = match known {
                Some(known) => known.name,
                None => {
                    let found = declared.find(|found| found.id() == symbol.as_ref());
                    found.expect("a type is declared").normalized_name()
                }
            };
            if arguments.is_empty() {
                name.into()
            } else {
                format!("{name}<{}>", list(arguments))
            }
        }
        CanonicalType::Tuple(parts) if parts.len() == 1 => format!("({},)", list(parts)),
        CanonicalType::Tuple(parts) => format!("({})", list(parts)),
        CanonicalType::Array { element, length } => {
            format!("[{}; {length}]", spelled(element, modules))
        }
        CanonicalType::Function {
            parameters,
            result,
            effects,
        } => {
            let parameters = parameters.iter().map(|parameter| {
                let mode = match parameter.mode {
                    ParameterMode::Read => "",
                    ParameterMode::Write => "inout ",
                    ParameterMode::Take => "take ",
                };
                format!("{mode}{}", spelled(&parameter.ty, modules))
            });
            let effects: Vec<_> = effects.iter().map(|effect| effect.as_str()).collect();
            format!(
                "fn({}) -> {} !{{{}}}",
                parameters.collect::<Vec<_>>().join(", "),
                spelled(result, modules),
                effects.join(", ")
            )
        }
        CanonicalType::Parameter { ordinal } => format!("#{ordinal}"),
    }
}

struct Walk<'a> {
    module: &'a ResolvedModule,
    facts: &'a CheckedLoweringFacts,
    items: BTreeMap<String, Span>,
    locals: BTreeMap<CheckedBinderDescriptor, Span>,
    lines: BTreeSet<String>,
    others: BTreeSet<Span>,
    constant: bool,
}

fn is(node: &SyntaxNode, kind: K) -> bool {
    node.kind() == NodeKind::Syntax(kind)
}

fn children(node: &SyntaxNode, kind: K) -> impl Iterator<Item = SyntaxNode> + '_ {
    node.children().filter(move |child| is(child, kind))
}

fn child(node: &SyntaxNode, kind: K) -> Option<SyntaxNode> {
    children(node, kind).next()
}

/// The identifiers of a node, without those of its parts except for a path.
fn identifiers(node: &SyntaxNode) -> Vec<(String, Span)> {
    let mut found = Vec::new();
    for part in node.children() {
        if is(&part, K::Path) || is(&part, K::QualifiedPath) {
            found.extend(identifiers(&part));
        } else if is(&part, K::Identifier) {
            let token = part
                .tokens()
                .find(|token| token.leaf_kind() == LeafKind::Token(TokenKind::Identifier));
            let token = token.expect("an identifier has its token");
            let range = token.text_range();
            found.push((normalize_identifier(token.text()), (range.start, range.end)));
        }
    }
    found
}

impl Walk<'_> {
    fn declares(&mut self, (start, end): Span) {
        assert!(self.lines.insert(format!("declares {start} {end}")));
    }

    fn declarations(&mut self, node: &SyntaxNode) {
        let NodeKind::Syntax(kind) = node.kind() else {
            return;
        };
        match kind {
            K::FunctionDecl | K::StructDecl | K::EnumDecl | K::ConstDecl | K::TypeAlias => {
                let (name, span) = identifiers(node).swap_remove(0);
                self.declares(span);
                self.items.insert(name, span);
            }
            K::UseItem => self.import(node),
            K::UseDecl if child(node, K::UseItem).is_none() => self.import(node),
            K::GenericParams => identifiers(node)
                .into_iter()
                .for_each(|(_, span)| self.declares(span)),
            K::Parameter
            | K::LetStatement
            | K::VarStatement
            | K::Pattern
            | K::FieldPattern
            | K::ForExpression => {
                if let Some(binder) = self.facts.binder(&source_expression_id(self.module, node)) {
                    let named = child(node, K::Pattern).filter(|_| kind != K::FieldPattern);
                    self.local(binder, named.as_ref().unwrap_or(node));
                } else if kind == K::ForExpression
                    && let Some(counter) = child(node, K::Identifier)
                {
                    let binder = self
                        .facts
                        .binder(&source_expression_id(self.module, &counter));
                    self.local(binder.expect("a counter is a local variable"), node);
                }
            }
            _ => {}
        }
        for part in node.children() {
            self.declarations(&part);
        }
    }

    /// `use` gives the last of its names.
    fn import(&mut self, node: &SyntaxNode) {
        let (name, span) = identifiers(node).pop().expect("an import has a name");
        self.declares(span);
        self.items.insert(name, span);
    }

    fn local(&mut self, binder: &CheckedBinderDescriptor, node: &SyntaxNode) {
        let (_, span) = identifiers(node).swap_remove(0);
        // A pattern that is one name covers the same bytes as the name.
        if self.locals.insert(binder.clone(), span) != Some(span) {
            self.declares(span);
        }
    }

    fn uses(&mut self, node: &SyntaxNode) {
        let NodeKind::Syntax(kind) = node.kind() else {
            return;
        };
        let id = source_expression_id(self.module, node);
        match kind {
            K::ConstDecl => {
                self.constant = true;
                node.children().for_each(|part| self.uses(&part));
                self.constant = false;
                return;
            }
            K::PathPrimary if child(node, K::RecordInitializer).is_none() => {
                let local = self.facts.local_read(&id);
                let item = self
                    .facts
                    .constant_read(&id)
                    .or_else(|| self.facts.function_value(&id));
                self.value(node, local, item);
            }
            K::FieldInit if child(node, K::Expression).is_none() => {
                self.value(
                    node,
                    self.facts.local_read(&id),
                    self.facts.constant_read(&id),
                );
            }
            // The function of a call is recorded with its arguments.
            K::Postfix => {
                let mut parts = node.children();
                let callee = parts
                    .next()
                    .and_then(|primary| child(&primary, K::PathPrimary));
                let suffix = parts.next().filter(|suffix| is(suffix, K::CallSuffix));
                if let (Some(callee), Some(suffix)) = (callee, suffix)
                    && child(&callee, K::RecordInitializer).is_none()
                {
                    let id = source_expression_id(self.module, &suffix);
                    let read = self
                        .facts
                        .local_read(&source_expression_id(self.module, &callee));
                    self.value(&callee, read, self.facts.direct_call(&id));
                    // Everything but the function itself still follows.
                    self.uses(&suffix);
                    parts.for_each(|part| self.uses(&part));
                    return;
                }
            }
            K::AssignmentStatement => {
                let place = child(node, K::Place).expect("an assignment has a place");
                let facts = self.facts;
                let root = facts
                    .assignment_target(&id)
                    .or_else(|| facts.index_assignment_target(&id).map(|(root, _)| root))
                    .or_else(|| facts.field_assignment_target(&id).map(|place| &place.root))
                    .or_else(|| facts.indexed_place(&id).map(|place| &place.root));
                self.name(
                    identifiers(&place)[0].1,
                    root.expect("an assignment has a variable"),
                );
            }
            K::PrimaryType | K::PathPrimary | K::RecordPattern | K::VariantPattern => {
                self.others
                    .extend(identifiers(node).into_iter().map(|(_, span)| span));
            }
            _ => {}
        }
        for part in node.children() {
            self.uses(&part);
        }
    }

    fn name(&mut self, (start, end): Span, binder: &CheckedBinderDescriptor) {
        let line = match self.locals.get(binder) {
            Some((first, last)) => format!("name {start} {end} {first} {last}"),
            // The only variable without a declaration.
            None => format!("result {start} {end}"),
        };
        assert!(self.lines.insert(line));
    }

    fn value(
        &mut self,
        node: &SyntaxNode,
        local: Option<&CheckedBinderDescriptor>,
        item: Option<&str>,
    ) {
        let mut path = identifiers(node);
        if self.constant {
            return self.others.extend(path.into_iter().map(|(_, span)| span));
        }
        let (name, (start, end)) = path.pop().expect("a path has a name");
        if let Some(binder) = local {
            return self.name((start, end), binder);
        }
        let symbol = self
            .module
            .symbols()
            .iter()
            .find(|symbol| symbol.normalized_name() == name);
        let import = self
            .module
            .bindings()
            .iter()
            .find(|import| import.normalized_name() == name);
        let target = symbol
            .map(|symbol| symbol.id())
            .or(import.map(|import| import.target_id()));
        let line = if item.is_some() && item == target {
            let (first, last) = self.items[&name];
            format!("name {start} {end} {first} {last}")
        } else if path.is_empty() {
            format!("built_in {start} {end}")
        } else {
            self.others.extend(path.into_iter().map(|(_, span)| span));
            format!("member {start} {end}")
        };
        assert!(self.lines.insert(line));
    }
}
