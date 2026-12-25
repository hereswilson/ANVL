//! Which Wasm locals hold each value. A value keeps its cells from its
//! definition to its last read. Later values then take them over, so a
//! function needs as many cells as are ever live at once.
use anvl_ssa::{Block, Edge, EdgeArgument, Function, Operation, Terminator, ValueId};
use std::collections::{BTreeMap, BTreeSet};

type Values = BTreeSet<ValueId>;

pub struct Plan {
    /// Blocks to emit, each after every block that dominates it.
    pub order: Vec<usize>,
    /// A block parameter that nothing reads is absent.
    pub cells: BTreeMap<ValueId, Box<[u32]>>,
    pub count: u32,
}

/// These operations emit no code, so they read none of their operands.
pub fn silent(op: &Operation) -> bool {
    matches!(
        op,
        Operation::Drop { .. }
            | Operation::BeginAccess { .. }
            | Operation::EndAccess { .. }
            | Operation::CommitEntryInout { .. }
    )
}

/// A failed check traps at once, so its panic edge is never taken.
pub fn edges(end: &Terminator) -> impl Iterator<Item = &Edge> {
    let taken = match end {
        Terminator::CheckedSwitch { .. } => 1,
        _ => usize::MAX,
    };
    end.edges().take(taken)
}

fn argument(arg: &EdgeArgument) -> ValueId {
    match arg {
        EdgeArgument::Value(id)
        | EdgeArgument::CheckedSuccess(id)
        | EdgeArgument::CheckedPanic(id)
        | EdgeArgument::CheckedSuccessAt { outcome: id, .. }
        | EdgeArgument::CheckedPanicAt { outcome: id, .. } => *id,
    }
}

/// Reverse postorder over the edges that can be taken.
fn order(blocks: &[Block]) -> Vec<usize> {
    let next = |b: usize| {
        let ends = edges(blocks[b].terminator());
        ends.map(|e| e.target().get() as usize).collect::<Vec<_>>()
    };
    let mut seen = vec![false; blocks.len()];
    let mut order = Vec::new();
    let mut stack = vec![(0, next(0))];
    seen[0] = true;
    while let Some((block, pending)) = stack.last_mut() {
        if let Some(target) = pending.pop() {
            if !std::mem::replace(&mut seen[target], true) {
                stack.push((target, next(target)));
            }
        } else {
            order.push(*block);
            stack.pop();
        }
    }
    order.reverse();
    order
}

/// Walk a block backwards from the values live after it. Report the values
/// whose last read, or whose only appearance, is each instruction.
fn walk(block: &Block, live_in: &[Values], mut last: impl FnMut(usize, ValueId)) -> Values {
    let end = block.terminator();
    let mut live = match end {
        // The panic itself has already trapped.
        Terminator::Panic(_) | Terminator::PanicWithInout { .. } => Values::new(),
        _ => end.direct_operands().collect(),
    };
    for edge in edges(end) {
        live.extend(&live_in[edge.target().get() as usize]);
        live.extend(edge.arguments().iter().map(argument));
    }
    for (i, instruction) in block.instructions().iter().enumerate().rev() {
        for result in instruction.results() {
            if !live.remove(&result.id()) {
                last(i, result.id());
            }
        }
        if !silent(instruction.operation()) {
            for id in instruction.operation().operands() {
                if live.insert(id) {
                    last(i, id);
                }
            }
        }
    }
    live
}

struct Free {
    cells: BTreeSet<u32>,
    count: u32,
}

impl Free {
    fn take(&mut self, words: u32) -> Box<[u32]> {
        (0..words)
            .map(|_| {
                self.cells.pop_first().unwrap_or_else(|| {
                    self.count += 1;
                    self.count - 1
                })
            })
            .collect()
    }
}

pub fn plan(fun: &Function, words: impl Fn(ValueId) -> u32) -> Plan {
    let blocks = fun.blocks_ref();
    let order = order(blocks);
    // Values read in a block, or in one after it, before being defined there.
    let mut live_in = vec![Values::new(); blocks.len()];
    let mut changed = true;
    while changed {
        changed = false;
        for &b in order.iter().rev() {
            let mut live = walk(&blocks[b], &live_in, |_, _| {});
            for parameter in blocks[b].parameters() {
                live.remove(&parameter.id());
            }
            if live != live_in[b] {
                live_in[b] = live;
                changed = true;
            }
        }
    }
    let mut free = Free {
        cells: BTreeSet::new(),
        count: 0,
    };
    let mut cells = BTreeMap::<ValueId, Box<[u32]>>::new();
    // A value is defined in a block that dominates its reads, so the values
    // live into a block already have cells, and no two of them share one.
    for &b in &order {
        let mut dying = vec![Vec::new(); blocks[b].instructions().len()];
        let live = walk(&blocks[b], &live_in, |i, id| dying[i].push(id));
        free.cells = (0..free.count).collect();
        for cell in live_in[b].iter().flat_map(|id| &cells[id]) {
            free.cells.remove(cell);
        }
        let mut unread = Vec::new();
        for parameter in blocks[b].parameters() {
            let id = parameter.id();
            if live.contains(&id) {
                cells.insert(id, free.take(words(id)));
            } else if b == 0 {
                // Wasm passes the entry's parameters in its first locals.
                unread.extend(free.take(words(id)));
            }
        }
        free.cells.extend(unread);
        // An instruction reads its operands before it writes its results, so
        // a result may take the cells of an operand read here for the last time.
        for (instruction, dying) in blocks[b].instructions().iter().zip(dying) {
            for id in dying.iter().filter(|id| cells.contains_key(*id)) {
                free.cells.extend(&cells[id]);
            }
            for result in instruction.results() {
                cells.insert(result.id(), free.take(words(result.id())));
            }
            for result in instruction.results() {
                if dying.contains(&result.id()) {
                    free.cells.extend(&cells[&result.id()]);
                }
            }
        }
    }
    Plan {
        order,
        cells,
        count: free.count,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AdmissionBudget, AdmissionLimits, Layouts, TargetPointerWidth};
    use std::{fs, path::Path};

    /// Follow every path and check that each read finds the value it asks for.
    /// This knows nothing about liveness: it only tracks what a cell holds.
    fn check(fun: &Function, plan: &Plan) -> usize {
        let blocks = fun.blocks_ref();
        let write = |held: &mut BTreeMap<u32, ValueId>, id: ValueId| {
            for cell in plan.cells.get(&id).into_iter().flatten() {
                held.insert(*cell, id);
            }
        };
        let mut entry = BTreeMap::new();
        for parameter in blocks[0].parameters() {
            write(&mut entry, parameter.id());
        }
        let mut before = BTreeMap::from([(0, entry)]);
        let mut pending = vec![0];
        let mut reads = 0;
        while let Some(at) = pending.pop() {
            let mut held = before[&at].clone();
            let mut read = |held: &BTreeMap<u32, ValueId>, id: ValueId| {
                for cell in &plan.cells[&id] {
                    assert_eq!(held.get(cell), Some(&id), "cell {cell} in block {at}");
                    reads += 1;
                }
            };
            for instruction in blocks[at].instructions() {
                if silent(instruction.operation()) {
                    continue;
                }
                for id in instruction.operation().operands() {
                    read(&held, id);
                }
                let mut own = BTreeSet::new();
                for result in instruction.results() {
                    for cell in &plan.cells[&result.id()] {
                        assert!(own.insert(*cell), "two results share cell {cell}");
                    }
                    write(&mut held, result.id());
                }
            }
            let end = blocks[at].terminator();
            if matches!(
                end,
                Terminator::Panic(_) | Terminator::PanicWithInout { .. }
            ) {
                continue;
            }
            for id in end.direct_operands() {
                read(&held, id);
            }
            for edge in edges(end) {
                let target = edge.target().get() as usize;
                let mut after = held.clone();
                for (argument, parameter) in
                    edge.arguments().iter().zip(blocks[target].parameters())
                {
                    if plan.cells.contains_key(&parameter.id()) {
                        read(&held, super::argument(argument));
                    }
                    write(&mut after, parameter.id());
                }
                // Keep only what every way into the block agrees on.
                if let Some(known) = before.get_mut(&target) {
                    let agreed = known.len();
                    known.retain(|cell, id| after.get(cell) == Some(id));
                    if known.len() == agreed {
                        continue;
                    }
                } else {
                    before.insert(target, after);
                }
                pending.push(target);
            }
        }
        reads
    }

    #[test]
    fn every_read_finds_its_own_value_after_cells_are_shared() {
        let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
        let (mut functions, mut reads, mut shared) = (0, 0, 0);
        for folder in ["", "basics", "basics/programs", "basics/generics"] {
            for file in fs::read_dir(examples.join(folder)).unwrap() {
                let path = file.unwrap().path();
                if path.extension().is_none_or(|kind| kind != "anvl") {
                    continue;
                }
                let mut source = fs::read(&path).unwrap();
                if folder.is_empty() {
                    crate::library::append(&mut source);
                }
                let limits = AdmissionLimits::new(100_000_000, 10_000_000, 256).unwrap();
                let mut budget = AdmissionBudget::new(limits);
                let compiled = anvl_elaborate::compile_source_with_admission_and_diagnostics(
                    &source,
                    TargetPointerWidth::W32,
                    &mut budget,
                    &mut None,
                );
                // Some samples are rejected on purpose or name a library type.
                let Ok(compiled) = compiled else { continue };
                let context = compiled.program.nominal_context().unwrap();
                let mut layouts = Layouts {
                    context: &context,
                    names: &compiled.display_names,
                    budget: &mut budget,
                };
                for verified in compiled.program.functions() {
                    let fun = verified.function();
                    let blocks = fun.blocks_ref().iter();
                    let words = blocks
                        .flat_map(|block| {
                            let results = block.instructions().iter().flat_map(|i| i.results());
                            block.parameters().iter().chain(results)
                        })
                        .map(|def| Ok((def.id(), layouts.layout(def.ty())?.words())))
                        .collect::<crate::Result<BTreeMap<_, _>>>();
                    let Ok(words) = words else { continue };
                    let plan = plan(fun, |id| words[&id]);
                    reads += check(fun, &plan);
                    shared += usize::from(plan.count < words.values().sum());
                    functions += 1;
                }
            }
        }
        // The samples must keep exercising what this test is for.
        let counts = format!("{functions} functions, {shared} share cells, {reads} reads");
        assert!(functions > 200 && shared > 150 && reads > 5_000, "{counts}");
    }
}
