//! Prove that all versions of an array can share one buffer, also when a call changes
//! it. Without the proof, every version keeps a copy of its own.
use super::*;

// A local copy of a parameter can itself be updated without committing anything.
// Never change the caller's array in that case, even if no later read of the original
// is visible here. No panic or effect can come before the store, only names and numbers.
fn committed(addresses: &FxHashSet<Reg>, value: Reg, tail: &[Op]) -> bool {
    let mut names = SmallVec::<[Reg; 4]>::from_slice(&[value]);
    for op in tail {
        match *op {
            Op::Copy { result, source } => {
                if names.contains(&source) {
                    names.push(result);
                }
            }
            Op::Constant { .. } => {}
            Op::Store { address, value } => {
                return addresses.contains(&address) && names.contains(&value);
            }
            _ => return false,
        }
    }
    false
}

/// What the shared buffer holds at one point of the function.
#[derive(Clone, Copy, PartialEq)]
enum Held {
    Version(Reg),
    /// A call wrote through this address. The new contents have no name yet.
    Written(Reg),
    /// Different versions on different paths.
    Unknown,
}

// A copy is another name for the same version. A write consumes that version,
// and an edge can rename it to exactly one block parameter. Every read must
// see the version it names on *all* paths, including backedges. In particular
// the old version cannot be observed through a saved copy after a write.
//
// A call can get the address of the buffer. If it only reads, the version stays. If it
// writes, the reload after it names the next version, which is already in place. For an
// `inout` parameter the buffer is the caller's array. It holds what was committed on
// every path, even where no version is known.
pub(super) fn prove(
    p: &LoweredProgram,
    f: &Function,
    root: Reg,
    parameter: Option<u32>,
) -> Option<FxHashMap<Reg, Reg>> {
    let mut versions = FxHashMap::default();
    let mut entries = vec![None::<(Held, Option<Reg>)>; f.blocks.len()];
    let addresses = f.operations.iter().filter_map(|op| match *op {
        Op::ParameterAddress { result, ordinal } => (parameter == Some(ordinal)).then_some(result),
        _ => None,
    });
    let addresses: FxHashSet<Reg> = addresses.collect();
    // Other addresses of the buffer, each taken for one version. The arguments that are
    // evaluated before the call can end a block.
    let mut taken = FxHashMap::<Reg, Reg>::default();
    let initial = parameter.map(|_| root);
    let mut pending = vec![(0, initial.map_or(Held::Unknown, Held::Version), initial)];
    while let Some((id, mut held, phi)) = pending.pop() {
        if let Some((previous, previous_phi)) = entries[id] {
            // A join with another buffer (including a swap) needs snapshots.
            if previous_phi != phi {
                return None;
            }
            if previous == held || previous == Held::Unknown {
                continue;
            }
            // Different versions can meet where the array is dead. Propagate
            // unknown once, so any downstream use will reject this proof.
            held = Held::Unknown;
        }
        entries[id] = Some((held, phi));
        if let Some(param) = phi {
            versions.insert(param, param);
        }
        let block = &f.blocks[id];
        for i in block.operations.clone() {
            let op = &f.operations[i];
            match *op {
                Op::Point { .. } | Op::Stream { .. } => return None,
                Op::Repeat { result, .. } | Op::Compose { result, .. } if result == root => {
                    versions.insert(root, root);
                    held = Held::Version(root);
                }
                Op::Copy { result, source } => {
                    if let Some(&version) = versions.get(&source) {
                        versions.insert(result, version);
                    }
                }
                Op::Index { base, .. } | Op::Project { base, .. } | Op::ArraySet { base, .. } => {
                    if let Op::ArraySet { value, .. } = *op
                        && versions.contains_key(&value)
                    {
                        return None;
                    }
                    if let Some(&version) = versions.get(&base) {
                        if held != Held::Version(version) {
                            return None;
                        }
                        if let Op::ArraySet { result, .. } = *op {
                            let tail = &f.operations[i + 1..block.operations.end];
                            if parameter.is_some() && !committed(&addresses, result, tail) {
                                return None;
                            }
                            versions.insert(result, result);
                            held = Held::Version(result);
                        }
                    }
                }
                Op::IndexAddress { base, .. } => {
                    // An element write through the caller's address changes the array
                    // without a whole-array store. Keep snapshots of this parameter.
                    if addresses.contains(&base) {
                        return None;
                    }
                }
                Op::LocalAddress {
                    result, initial, ..
                } => {
                    if let Some(&version) = versions.get(&initial) {
                        if held != Held::Version(version) {
                            return None;
                        }
                        taken.insert(result, version);
                    }
                }
                Op::Call {
                    result,
                    function,
                    arguments,
                    ..
                } => {
                    let callee = match function {
                        Callee::Direct(id) => &p.functions[id as usize].signature,
                        Callee::Indirect(r) => {
                            let id = f.types[r as usize]?.aggregate_id()?;
                            p.layouts[id as usize].callable.as_ref()?
                        }
                    };
                    let mut read = false;
                    for (index, argument) in f.call_arguments(arguments).ok()?.iter().enumerate() {
                        let address = argument.value;
                        if versions.contains_key(&address) {
                            return None;
                        }
                        let ours = addresses.contains(&address);
                        if let Some(&version) = taken.get(&address) {
                            if held != Held::Version(version) {
                                return None;
                            }
                        } else if !ours {
                            continue;
                        }
                        if callee.parameters.get(index)?.1 != ParameterMode::Inout {
                            read = true;
                            continue;
                        }
                        // A saved copy can be read in the same call, which must not see
                        // the change. Nor must the caller of this function see a change
                        // to a copy of its array.
                        if read || (parameter.is_some() && !ours) {
                            return None;
                        }
                        held = Held::Written(address);
                    }
                    if result == root {
                        versions.insert(root, root);
                        held = Held::Version(root);
                    }
                }
                Op::Load { result, address } => {
                    let version = match held {
                        Held::Written(written) if written == address => result,
                        Held::Version(version) if addresses.contains(&address) => version,
                        _ if addresses.contains(&address) => result,
                        _ if taken.contains_key(&address) => return None,
                        _ => continue,
                    };
                    versions.insert(result, version);
                    held = Held::Version(version);
                }
                Op::Store { address, value } => {
                    if let Some(&version) = versions.get(&value) {
                        if !addresses.contains(&address) || held != Held::Version(version) {
                            return None;
                        }
                    } else if addresses.contains(&address) {
                        // Another array was copied into the buffer.
                        held = Held::Unknown;
                    } else if taken.contains_key(&address) {
                        return None;
                    }
                }
                // Do not follow arrays into aggregates or heap storage.
                Op::Compose { fields, .. } => {
                    if f.operands(fields)
                        .ok()?
                        .iter()
                        .any(|r| versions.contains_key(r))
                    {
                        return None;
                    }
                }
                Op::Repeat { seed: value, .. }
                | Op::Variant {
                    payload: Some(value),
                    ..
                }
                | Op::NewBox { initial: value, .. } => {
                    if versions.contains_key(&value) {
                        return None;
                    }
                }
                // Exhaustive so a new operation must declare how it uses
                // arrays. None of these can read a private array's elements.
                Op::Function { .. }
                | Op::FunctionView { .. }
                | Op::TextLiteral { .. }
                | Op::TextEqual { .. }
                | Op::TextLength { .. }
                | Op::TextScalar { .. }
                | Op::TextExtent { .. }
                | Op::SliceExtent { .. }
                | Op::Request { .. }
                | Op::Succeeded { .. }
                | Op::NewText { .. }
                | Op::NewSlice { .. }
                | Op::Unbox { .. }
                | Op::Contents { .. }
                | Op::Drop { .. }
                | Op::Constant { .. }
                | Op::Variant { payload: None, .. }
                | Op::ReadTag { .. }
                | Op::Payload { .. }
                | Op::Impossible { .. }
                | Op::FitsConversion { .. }
                | Op::CheckedCast { .. }
                | Op::Primitive { .. }
                | Op::CanonicalNaN { .. }
                | Op::ParameterAddress { .. }
                | Op::Release { .. } => {}
            }
        }
        if let End::Return(r) = block.end
            && let Some(&version) = versions.get(&r)
            && held != Held::Version(version)
        {
            return None;
        }
        if let Held::Written(_) = held {
            held = Held::Unknown;
        }
        for edge in verify::edges(&block.end) {
            let target = edge.target as usize;
            let params = f.operands(f.blocks[target].parameters).ok()?;
            let mut rename = None;
            for (r, &param) in f.operands(edge.arguments).ok()?.iter().zip(params) {
                if let Some(&version) = versions.get(r)
                    && (held != Held::Version(version) || rename.replace(param).is_some())
                {
                    return None;
                }
            }
            let next = rename.map_or(held, Held::Version);
            pending.push((target, next, rename));
        }
    }
    Some(versions)
}
