//! Private stream compiler sidecar. No state in the SSA identity or verification cache.
use super::*;
use anvl_type::CheckedDeclarationShape;

/// Transitions, elements, bytes, relative continuations, relative locals, frame (0/enter/exit).
pub type Debit = [i64; 6];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Event {
    Fixed(Debit),
    /// Read the verified live value at this position, after final SSA remapping.
    Shape {
        value: ValueId,
        node: u32,
    },
}

type Position = (u32, u32);
type Row = (u32, u32, usize);
type Scope = Arc<[(u32, u32)]>;

#[derive(Default, Debug)]
pub struct ProgramCharges(BTreeMap<DigestDescriptor, Box<Trace>>);

#[derive(Default, Debug)]
pub(super) struct Trace {
    events: BTreeMap<Position, Vec<Event>>,
    stack: Vec<Frame>,
    counts: Vec<u32>,
    recursive_site: Option<NodeIndex>,
    self_enter: Option<Row>,
    scopes: BTreeMap<Row, Scope>,
    shadow: BTreeMap<Row, u32>,
}

#[derive(Debug)]
struct Frame {
    node: NodeIndex,
    cont: i64,
    locals: i64,
    scope: Option<Scope>,
}

impl ProgramCharges {
    pub fn ordered(&self, subject: &DigestDescriptor, block: u32, pos: u32) -> &[Event] {
        let trace = &self.0[subject];
        assert!(
            pos <= trace.counts[block as usize],
            "invalid stream position"
        );
        trace.events.get(&(block, pos)).map_or(&[], Vec::as_slice)
    }

    pub fn is_recursive(&self, subject: &DigestDescriptor) -> bool {
        self.0[subject].self_enter.is_some()
    }

    /// The index is in the unfiltered ordered slice (including Shape events).
    pub fn recursive_locals(
        &self,
        subject: &DigestDescriptor,
        block: u32,
        pos: u32,
        index: usize,
    ) -> (u32, bool) {
        let trace = &self.0[subject];
        let row = (block, pos, index);
        (
            trace.shadow.get(&row).copied().unwrap_or(0),
            trace.self_enter == Some(row),
        )
    }

    pub(super) fn add(
        &mut self,
        function: &Function,
        mut trace: Box<Trace>,
    ) -> Result<(), LoweringError> {
        for block in function.blocks_ref() {
            trace.counts.push(
                u32::try_from(block.instructions().len()).map_err(|_| LoweringError::Signature)?,
            );
        }
        if !trace.stack.is_empty()
            || trace
                .events
                .keys()
                .any(|&(b, p)| trace.counts.get(b as usize).is_none_or(|&count| p > count))
            || trace.recursive_site.is_some() != trace.self_enter.is_some()
        {
            return Err(LoweringError::Signature);
        }
        // Only one direct recursive edge per function. Each such frame shadows
        // the same set S, so the number of new occupied keys is |live \ S|.
        if let Some(row) = trace.self_enter {
            let scopes = std::mem::take(&mut trace.scopes);
            let saved = scopes.get(&row).ok_or(LoweringError::Signature)?;
            for (&key, live) in &scopes {
                let n = live
                    .iter()
                    .filter(|id| saved.binary_search(id).is_ok())
                    .count();
                trace
                    .shadow
                    .insert(key, u32::try_from(n).map_err(|_| LoweringError::Signature)?);
            }
        }
        if self.0.insert(function.subject().clone(), trace).is_some() {
            return Err(LoweringError::Signature);
        }
        Ok(())
    }
}

// The fixed worker controllers have no contracts, indirect calls or mutual
// recursion. An unseen activation pattern cannot use additive local counts.
pub(super) fn validate(graph: &ExecutableGraph) -> Result<BTreeMap<u32, NodeIndex>, LoweringError> {
    let bad = LoweringError::UnsupportedOperation;
    if graph.target_pointer_width() != TargetPointerWidth::W64
        || graph.nominal_context().is_none()
        || graph.definitions().len() > 128
        || graph.nodes().len() > 8192
        || graph
            .definitions()
            .iter()
            .any(|d| !d.requires().is_empty() || !d.ensures().is_empty())
    {
        return Err(bad);
    }
    let indices: BTreeMap<_, _> = graph
        .definitions()
        .iter()
        .enumerate()
        .map(|(i, d)| (d.subject(), i as u32))
        .collect();
    let mut edges = vec![BTreeSet::new(); indices.len()];
    if indices.len() != graph.definitions().len() {
        return Err(bad);
    }
    let mut sites = BTreeMap::new();
    let mut host = false;
    for (i, node) in graph.nodes().iter().enumerate() {
        match node.operation() {
            SemanticOp::Call { definition, .. } => {
                let from = *indices
                    .get(node.subject().owner())
                    .ok_or(LoweringError::Signature)?;
                if from == definition.get() {
                    if sites.insert(from, NodeIndex::new(i as u32)).is_some() {
                        return Err(bad);
                    }
                } else {
                    edges[from as usize].insert(definition.get());
                }
            }
            SemanticOp::HostCall {
                capability,
                operation,
                ..
            } if capability.as_ref() == "log-stream-0.1"
                && matches!(operation.as_ref(), "read_chunk" | "write_chunk" | "flush") =>
            {
                host = true
            }
            SemanticOp::HostCall { .. } | SemanticOp::IndirectCall { .. } => return Err(bad),
            _ => {}
        }
    }
    if !host {
        return Err(bad);
    }
    let mut done = BTreeSet::new();
    while done.len() < edges.len() {
        let prior = done.len();
        for (i, children) in edges.iter().enumerate() {
            if children.is_subset(&done) {
                done.insert(i as u32);
            }
        }
        if done.len() == prior {
            return Err(bad);
        }
    }
    Ok(sites)
}

impl Trace {
    pub(super) fn new(recursive_site: Option<NodeIndex>) -> Box<Self> {
        Box::new(Self {
            recursive_site,
            ..Self::default()
        })
    }

    pub(super) fn remap(
        &mut self,
        values: &BTreeMap<ValueId, ValueId>,
    ) -> Result<(), LoweringError> {
        for event in self.events.values_mut().flatten() {
            if let Event::Shape { value, .. } = event {
                *value = *values.get(value).ok_or(LoweringError::InvalidNode)?;
            }
        }
        Ok(())
    }
}

fn size(
    graph: &ExecutableGraph,
    ty: &CanonicalType,
    depth: usize,
) -> Result<Option<(i64, i64)>, LoweringError> {
    use PrimitiveType::*;
    if depth > anvl_runtime::MachineLimits::generous().value_depth() {
        return Err(LoweringError::UnsupportedOperation);
    }
    let bad = LoweringError::UnsupportedOperation;
    let pair = match ty {
        CanonicalType::Primitive(p) => (
            1,
            match p {
                Bool | U8 | I8 => 1,
                U16 | I16 => 2,
                U32 | I32 | F32 | Char => 4,
                Usize | U64 | I64 | F64 => 8,
                I128 | U128 => 16,
                Unit => 0,
                Text => return Ok(None),
                Never => return Err(bad),
            },
        ),
        CanonicalType::Array { element, length } => {
            let n = i64::try_from(*length).map_err(|_| LoweringError::UnsupportedOperation)?;
            if n == 0 {
                return Ok(Some((1, 0)));
            }
            let Some((e, b)) = size(graph, element, depth + 1)? else {
                return Ok(None);
            };
            (
                n.checked_mul(e)
                    .and_then(|v| v.checked_add(1))
                    .ok_or(LoweringError::UnsupportedOperation)?,
                n.checked_mul(b).ok_or(bad)?,
            )
        }
        CanonicalType::Nominal { symbol, arguments } => {
            let ctx = graph.nominal_context().ok_or(LoweringError::Signature)?;
            if ctx.is_builtin_nominal(symbol, "Option") {
                return Ok(None);
            }
            let Some(decl) = ctx.declaration(symbol) else {
                return Err(LoweringError::Signature);
            };
            let CheckedDeclarationShape::Record(fields) = decl.shape() else {
                return Ok(None);
            };
            if !arguments.is_empty() {
                return Err(bad);
            }
            let (mut elements, mut bytes) = (1i64, 0i64);
            for (_, field) in fields {
                let Some((e, b)) = size(graph, field, depth + 1)? else {
                    return Ok(None);
                };
                elements = elements
                    .checked_add(e)
                    .ok_or(LoweringError::UnsupportedOperation)?;
                bytes = bytes
                    .checked_add(b)
                    .ok_or(LoweringError::UnsupportedOperation)?;
            }
            (elements, bytes)
        }
        _ => return Err(bad),
    };
    Ok(Some(pair))
}

impl Lowerer<'_> {
    fn at_csv(&mut self, block: BlockId, event: Event) {
        let Some(trace) = &mut self.csv else { return };
        let pos = self.blocks[block.get() as usize].instructions.len();
        let key = (block.get(), u32::try_from(pos).expect("bounded SSA block"));
        let events = trace.events.entry(key).or_default();
        if let Event::Fixed(row) = event
            && (row[0] == 1 || row[5] == 1)
            && let Some(scope) = &trace.stack.last().expect("live stream frame").scope
        {
            trace
                .scopes
                .insert((key.0, key.1, events.len()), Arc::clone(scope));
        }
        events.push(event);
    }

    pub(super) fn csv_charge(&mut self, block: BlockId, e: i64, b: i64) {
        self.at_csv(block, Event::Fixed([0, e, b, 0, 0, 0]));
    }

    pub(super) fn csv_call(&mut self, block: BlockId) -> Result<(), LoweringError> {
        let Some(trace) = &mut self.csv else {
            return Ok(());
        };
        let f = trace.stack.last().ok_or(LoweringError::InvalidNode)?;
        if Some(f.node) == trace.recursive_site {
            let pos = u32::try_from(self.blocks[block.get() as usize].instructions.len())
                .map_err(|_| LoweringError::Signature)?;
            let index = trace.events.get(&(block.get(), pos)).map_or(0, Vec::len);
            if trace
                .self_enter
                .replace((block.get(), pos, index))
                .is_some()
            {
                return Err(LoweringError::UnsupportedOperation);
            }
        }
        let row = [0, 0, 0, f.cont, f.locals, 1];
        self.at_csv(block, Event::Fixed(row));
        Ok(())
    }

    pub(super) fn csv_fold(&mut self, block: BlockId, node: NodeIndex) {
        let Some(trace) = &mut self.csv else { return };
        let f = trace.stack.last_mut().expect("block frame");
        f.node = node;
        let row = [1, 0, 0, f.cont, f.locals, 0];
        self.at_csv(block, Event::Fixed(row));
    }

    pub(super) fn csv_enter(
        &mut self,
        node: NodeIndex,
        block: BlockId,
        env: &LoweringEnvironment,
    ) -> Result<(), LoweringError> {
        let trace = self.csv.as_mut().ok_or(LoweringError::InvalidNode)?;
        let owner = self
            .graph
            .nodes()
            .get(node.get() as usize)
            .ok_or(LoweringError::InvalidNode)?
            .subject()
            .owner();
        let cont = trace.stack.last().map_or(1, |parent| {
            let pushed = match self.graph.nodes()[parent.node.get() as usize].operation() {
                SemanticOp::If { condition, .. } => node == *condition,
                SemanticOp::ShortCircuit { left, .. } => node == *left,
                SemanticOp::Block { tail, .. } => Some(node) != *tail,
                SemanticOp::Copy { .. } => false,
                _ => true,
            };
            parent.cont + i64::from(pushed)
        });
        let mut locals = 0;
        let mut scope = trace.recursive_site.map(|_| Vec::new());
        for key in env.keys() {
            if let LoweringBinding::Source(binder) = key {
                if binder.owner() != owner {
                    return Err(LoweringError::Signature);
                }
                locals += 1;
                if let Some(scope) = &mut scope {
                    scope.push((binder.scope_ordinal(), binder.binder_ordinal()));
                }
            }
        }
        trace.stack.push(Frame {
            node,
            cont,
            locals,
            scope: scope.map(Arc::from),
        });
        // The reference has already pushed its continuation and installed the
        // bindings even when this transition is the first to exceed its limit.
        self.at_csv(block, Event::Fixed([1, 0, 0, cont, locals, 0]));
        Ok(())
    }

    fn csv_value(
        &mut self,
        block: BlockId,
        node: NodeIndex,
        value: ValueId,
    ) -> Result<(), LoweringError> {
        let executable = &self.graph.nodes()[node.get() as usize];
        let shape = match executable.operation() {
            SemanticOp::Literal(RuntimeValue::Text(text)) => Some((1, text.len() as i64)),
            _ => size(self.graph, executable.facts().canonical_type(), 1)?,
        };
        if let Some((e, b)) = shape {
            self.csv_charge(block, e, b);
        } else {
            self.at_csv(
                block,
                Event::Shape {
                    value,
                    node: executable.subject().structural_ordinal(),
                },
            );
        }
        Ok(())
    }

    pub(super) fn csv_leave(&mut self, flow: &CompileFlow) -> Result<(), LoweringError> {
        use SemanticOp::*;
        let trace = self.csv.as_mut().ok_or(LoweringError::InvalidNode)?;
        let frame = trace.stack.pop().ok_or(LoweringError::InvalidNode)?;
        let node = frame.node;
        let CompileFlow::Open(block, result) = *flow else {
            return Ok(());
        };
        let graph = self.graph;
        let get = |id: NodeIndex| graph.nodes()[id.get() as usize].operation();
        let parent = trace.stack.last().map(|p| get(p.node));
        let projected =
            matches!(parent, Some(Index { base, .. } | ProjectField { base, .. }) if *base == node);
        match get(node) {
            LocalRead { binder } => {
                let ty = graph.nodes()[node.get() as usize].facts().canonical_type();
                let aggregate = matches!(
                    ty,
                    CanonicalType::Array { .. } | CanonicalType::Nominal { .. }
                );
                let inout = if let Some(Call { arguments, .. }) = parent {
                    arguments.iter().any(|arg| {
                        arg.value() == node
                            && arg.mode() == RuntimeParameterMode::Inout
                            && arg.place() == Some(binder)
                    })
                } else {
                    false
                };
                if aggregate && (projected || inout) {
                    // Snapshot validation still checks the full logical depth.
                    if size(graph, ty, 1)?.is_none() {
                        return Err(LoweringError::UnsupportedOperation);
                    }
                    if inout {
                        self.csv_charge(block, 1, 0);
                    }
                } else {
                    self.csv_value(block, node, result)?;
                }
            }
            Index { .. } | ProjectField { .. } => {
                // Only an uninterrupted projection rooted at a local uses the
                // snapshot path. Intermediate fields are free, indices cost one.
                let mut root = node;
                while let Index { base, .. } | ProjectField { base, .. } = get(root) {
                    root = *base;
                }
                if projected && matches!(get(root), LocalRead { .. }) {
                    if matches!(get(node), Index { .. }) {
                        self.csv_charge(block, 1, 0);
                    }
                } else {
                    self.csv_value(block, node, result)?;
                }
            }
            Literal(_)
            | Move { .. }
            | Unary { .. }
            | Binary { .. }
            | Convert { .. }
            | TextQuery { .. }
            | Loop { .. } => {
                self.csv_value(block, node, result)?;
            }
            Block { tail: None, .. }
            | While { .. }
            | IndexWrite { .. }
            | ProjectedWrite { .. }
            | Drop { .. }
            | ConstructRecord { .. }
            | Tuple(_)
            | Array(_) => self.csv_charge(block, 1, 0),
            Call { .. } => self.at_csv(block, Event::Fixed([0, 0, 0, 0, 0, 2])),
            // Repetition is debited before reservation. Host response charges
            // belong solely to anvl_stream. No second debit on a V2 forward.
            ArrayRepeat { .. }
            | HostCall { .. }
            | Copy { .. }
            | LocalWrite { .. }
            | Let { .. }
            | Block { tail: Some(_), .. }
            | If { .. }
            | ShortCircuit { .. }
            | Match { .. } => {}
            _ => return Err(LoweringError::UnsupportedOperation),
        }
        Ok(())
    }

    pub(super) fn csv_repeat(
        &mut self,
        block: BlockId,
        node: NodeIndex,
    ) -> Result<(), LoweringError> {
        if self.csv.is_none() {
            return Ok(());
        }
        let (e, b) = size(
            self.graph,
            self.graph.nodes()[node.get() as usize]
                .facts()
                .canonical_type(),
            1,
        )?
        .ok_or(LoweringError::UnsupportedOperation)?;
        self.csv_charge(block, e, b);
        Ok(())
    }

    pub(super) fn csv_arm(
        &mut self,
        node: NodeIndex,
        flow: &CompileFlow,
    ) -> Result<(), LoweringError> {
        if self.csv.is_none() {
            return Ok(());
        }
        if let CompileFlow::Open(block, result) = *flow {
            // MatchScope, unlike LetScope, calls value again.
            self.csv_value(block, node, result)?;
        }
        Ok(())
    }
}
