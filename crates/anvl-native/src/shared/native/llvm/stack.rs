use super::*;

/// Upper bound on planned slots along one chain of verified hosted calls.
/// Includes the entry bridge once. This does not bound spills or runtime frames.
pub(super) fn peak(p: &LoweredProgram, frames: &[usize], bridge: usize) -> Option<usize> {
    walk(p, frames, bridge, false)
}

// Profiling tolerates unreachable functions. To justify dropping a
// duplicate charge, cover every emitted body and the entry bridge.
pub(super) fn proven_peak(p: &LoweredProgram, frames: &[usize], bridge: usize) -> Option<usize> {
    walk(p, frames, bridge, true).filter(|&size| size <= arrays::STACK_LIMIT)
}

fn walk(p: &LoweredProgram, frames: &[usize], bridge: usize, complete: bool) -> Option<usize> {
    enum State {
        New,
        Active,
        Done(usize),
    }

    if frames.len() != p.functions.len() {
        return None;
    }
    let mut states = Vec::new();
    states.try_reserve_exact(frames.len()).ok()?;
    states.resize_with(frames.len(), || State::New);
    let entry = p.entry as usize;
    *states.get_mut(entry)? = State::Active;

    // Each active function holds its next operation and largest completed child.
    // Resuming at that cursor visits each call once, even in a diamond.
    let mut path = Vec::new();
    path.try_reserve(1).ok()?;
    path.push((entry, 0usize, 0usize));
    loop {
        let (id, next, largest) = path.last_mut()?;
        let Some(op) = p.functions[*id].operations.get(*next) else {
            let total = frames[*id].checked_add(*largest)?;
            states[*id] = State::Done(total);
            path.pop();
            let Some((_, _, parent)) = path.last_mut() else {
                if complete && states.iter().any(|s| !matches!(s, State::Done(_))) {
                    return None;
                }
                return bridge.checked_add(total);
            };
            *parent = (*parent).max(total);
            continue;
        };
        *next += 1;
        let Op::Call { function, .. } = op else {
            continue;
        };
        let Callee::Direct(to) = *function else {
            return None;
        };
        let to = to as usize;
        let state = states.get_mut(to)?;
        match state {
            State::Active => return None,
            State::Done(total) => *largest = (*largest).max(*total),
            State::New => {
                *state = State::Active;
                path.try_reserve(1).ok()?;
                path.push((to, 0, 0));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::tests::{compile, draft};

    #[test]
    fn siblings_share_a_suffix_and_pay_the_bridge_once() {
        let p = draft(&compile(
            "module main;
             fn leaf(x:bool)->bool {x}
             fn left(x:bool)->bool {leaf(x)}
             fn right(x:bool)->bool {!leaf(x)}
             fn main(x:bool)->bool {left(right(x))}",
        ));
        let entry = p.entry as usize;
        let calls: Vec<_> = p.functions[entry]
            .operations
            .iter()
            .filter_map(|op| match op {
                Op::Call {
                    function: Callee::Direct(id),
                    ..
                } => Some(*id as usize),
                _ => None,
            })
            .collect();
        assert_eq!(p.functions.len(), 4);
        assert_eq!(calls.len(), 2);
        assert_ne!(calls[0], calls[1]);
        let mut frames = [7; 4]; // leaf
        frames[entry] = 10;
        frames[calls[0]] = 20;
        frames[calls[1]] = 40;
        // Bridge 3 + entry 10 + larger sibling 40 + leaf 7.
        assert_eq!(peak(&p, &frames, 3), Some(60));
        frames.swap(calls[0], calls[1]);
        assert_eq!(peak(&p, &frames, 3), Some(60));
    }

    fn pair() -> LoweredProgram {
        draft(&compile(
            "module main; fn leaf(x:bool)->bool {x} fn main(x:bool)->bool {leaf(x)}",
        ))
    }

    #[test]
    fn unknown_calls_only_block_reachable_chains() {
        let mut p = pair();
        assert_eq!(p.functions.len(), 2);
        let entry = p.entry;
        let leaf = 1 - entry;
        assert_eq!(peak(&p, &[5, 5], 2), Some(12));
        // Mutate only graph inputs. Never emit or run the changed program.
        for invalid in [
            Callee::Indirect(0),
            Callee::Direct(2),
            Callee::Direct(entry),
        ] {
            p.entry = entry;
            for op in &mut p.functions[entry as usize].operations {
                if let Op::Call { function, .. } = op {
                    *function = invalid;
                }
            }
            assert_eq!(peak(&p, &[5, 5], 2), None);
            p.entry = leaf;
            assert_eq!(peak(&p, &[5, 5], 2), Some(7));
        }
        p.entry = 2;
        assert_eq!(peak(&p, &[5, 5], 2), None);
    }

    #[test]
    fn credit_requires_complete_reachability_and_includes_the_bridge() {
        let mut p = pair();
        let entry = p.entry;
        let frames = [8_388_600, 8_388_600];
        assert_eq!(proven_peak(&p, &frames, 16), Some(16_777_216));
        assert_eq!(proven_peak(&p, &frames, 24), None);
        assert_eq!(proven_peak(&p, &[usize::MAX, 1], 0), None);
        // Profiling can ignore an unreachable caller. Credit cannot.
        p.entry = 1 - entry;
        assert_eq!(peak(&p, &frames, 0), Some(8_388_600));
        assert_eq!(proven_peak(&p, &frames, 0), None);
        p.entry = entry;
        for invalid in [Callee::Indirect(0), Callee::Direct(entry)] {
            for op in &mut p.functions[entry as usize].operations {
                if let Op::Call { function, .. } = op {
                    *function = invalid;
                }
            }
            assert_eq!(proven_peak(&p, &frames, 0), None);
        }
    }

    #[test]
    fn frame_inventory_and_both_additions_are_checked() {
        let p = pair();
        assert_eq!(peak(&p, &[1], 0), None);
        assert_eq!(peak(&p, &[1, 1, 1], 0), None);
        assert_eq!(peak(&p, &[0, 0], 0), Some(0));
        assert_eq!(peak(&p, &[usize::MAX, 0], 0), Some(usize::MAX));
        assert_eq!(peak(&p, &[usize::MAX, 1], 0), None);
        assert_eq!(peak(&p, &[usize::MAX, 0], 1), None);
    }
}
