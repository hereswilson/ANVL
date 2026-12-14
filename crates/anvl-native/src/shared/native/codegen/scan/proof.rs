//! Symbolically execute a bounded text scan. The vectorizer proves one
//! ASCII step behind range guards. The standalone plan additionally proves
//! the entry, all Unicode steps and the exit for every possible flag state.
use super::*;

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
mod whole;
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
pub(in crate::shared::native) use whole::whole_scan;

#[derive(Clone, Copy, PartialEq)]
enum Symbol {
    Unknown,
    Text,
    Pos,
    Count,
    NextPos,
    NextCount,
    Number(u64),
    Raw(u8),
    Variant(u32, u8),
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    Exit(whole::Tail),
}
use Symbol::*;

fn increment(a: Symbol, b: Symbol) -> Option<Symbol> {
    match (a, b) {
        (Pos, Number(1)) => Some(NextPos),
        (Count, Number(1)) => Some(NextCount),
        _ => None,
    }
}

fn eval(f: &Function, op: &Op, regs: &[Symbol], byte: u8) -> Option<(Reg, Symbol)> {
    let get = |r: Reg| regs[r as usize];
    let kind = |r: Reg| f.types[r as usize].and_then(Repr::scalar_kind);
    Some(match *op {
        Op::TextScalar {
            result,
            source,
            index,
        } if get(source) == Text && get(index) == Pos => (result, Raw(byte)),
        Op::FitsConversion {
            result,
            source,
            target: ScalarType::Char,
        } if matches!(get(source), Raw(_)) => (result, Number(1)),
        Op::CheckedCast {
            result,
            source,
            target: ScalarType::Char,
            guard,
        } if get(guard) == Number(1) => {
            let Raw(c) = get(source) else { return None };
            (result, Number(c.into()))
        }
        Op::Variant {
            result,
            ordinal,
            payload: Some(v),
        } if kind(v) == Some(ScalarType::Char) => {
            let Number(c) = get(v) else { return None };
            (result, Variant(ordinal, c.try_into().ok()?))
        }
        Op::ReadTag { result, base } => {
            let Variant(tag, _) = get(base) else {
                return None;
            };
            (result, Number(tag.into()))
        }
        Op::Payload {
            result,
            base,
            ordinal,
            guard,
        } if get(guard) == Number(1) => {
            let Variant(tag, c) = get(base) else {
                return None;
            };
            if tag != ordinal {
                return None;
            }
            (result, Number(c.into()))
        }
        Op::Constant { result, bits }
            if matches!(
                kind(result)?,
                ScalarType::Unit
                    | ScalarType::Bool
                    | ScalarType::Char
                    | ScalarType::Unsigned(32)
                    | ScalarType::Usize
            ) =>
        {
            (result, Number(constant_bits(&bits).try_into().ok()?))
        }
        Op::Copy { result, source } => (result, get(source)),
        Op::Primitive {
            result,
            ref primitive,
            ref arguments,
            ..
        } => {
            let a = get(arguments[0]);
            let b = || get(arguments[1]);
            let value = match primitive {
                Primitive::Binary(B::Add) => increment(a, b())?,
                Primitive::Binary(op @ (B::Equal | B::NotEqual)) => {
                    let (Number(x), Number(y)) = (a, b()) else {
                        return None;
                    };
                    Number(((x == y) == (*op == B::Equal)).into())
                }
                Primitive::Unary(U::LogicalNot) => match a {
                    Number(n @ 0..=1) => Number(1 - n),
                    _ => return None,
                },
                _ => return None,
            };
            (result, value)
        }
        // Including calls, memory effects, allocation and unproven checks.
        _ => return None,
    })
}

// Don't skip a definition that can be live across the header without
// appearing in its parameters. Every block we bypass must be dominated
// by the header, so exclude blocks reachable without going through it.
fn outside(f: &Function, header: usize) -> u128 {
    let mut reachable = 0_u128;
    let mut pending = 1_u128;
    while pending != 0 {
        let index = pending.trailing_zeros() as usize;
        pending &= pending - 1;
        if index == header {
            continue;
        }
        reachable |= 1_u128 << index;
        for edge in verify::edges(&f.blocks[index].end) {
            pending |= (1_u128 << edge.target) & !reachable;
        }
    }
    reachable
}

fn iteration(
    f: &Function,
    header: usize,
    regs: &mut [Symbol],
    byte: u8,
    mut visited: u128,
) -> Option<()> {
    let mut index = header;
    loop {
        let bit = 1_u128 << index;
        if visited & bit != 0 {
            return None;
        }
        visited |= bit;
        let block = &f.blocks[index];
        for op in &f.operations[block.operations.clone()] {
            let (result, value) = eval(f, op, regs, byte)?;
            regs[result as usize] = value;
        }
        index = advance(f, regs, &block.end)?;
        if index == header {
            return Some(());
        }
    }
}

fn advance(f: &Function, regs: &mut [Symbol], end: &End) -> Option<usize> {
    let edge = match end {
        End::Jump(edge) => edge,
        End::Branch { condition, yes, no } => match regs[*condition as usize] {
            Number(1) => yes,
            Number(0) => no,
            _ => return None,
        },
        End::Guard { check, yes, .. } => {
            let Predicate::BinaryFits {
                operation: B::Add,
                left,
                right,
            } = f.checks[*check as usize].predicate
            else {
                return None;
            };
            increment(regs[left as usize], regs[right as usize])?;
            yes
        }
        _ => return None,
    };
    let index = edge.target as usize;
    let args = f.operands(edge.arguments).ok()?;
    let params = f.operands(f.blocks[index].parameters).ok()?;
    // Block arguments are parallel assignments, including on backedges.
    let mut values = [Unknown; 8];
    for (v, &r) in values.get_mut(..args.len())?.iter_mut().zip(args) {
        *v = regs[r as usize];
    }
    for (&r, v) in params.iter().zip(values) {
        regs[r as usize] = v;
    }
    Some(index)
}

// One bit per ASCII character for each output of an incoming Boolean state.
#[derive(Default)]
struct Row {
    increment: u128,
    flags: [u128; 3],
}

struct Header<'a> {
    text: Reg,
    pos: Reg,
    count: Reg,
    flags: &'a [Reg],
}

impl Header<'_> {
    fn seed(&self, regs: &mut [Symbol], state: usize) {
        regs.fill(Unknown);
        regs[self.text as usize] = Text;
        regs[self.pos as usize] = Pos;
        regs[self.count as usize] = Count;
        for (i, &r) in self.flags.iter().enumerate() {
            regs[r as usize] = Number(((state >> i) & 1) as u64);
        }
    }
}

fn parameters(f: &Function, header: usize) -> Option<Header<'_>> {
    // Bound compiler work even for large functions with many branches.
    if f.blocks.len() > 128 || f.types.len() > 512 || f.operations.len() > 512 {
        return None;
    }
    let block = &f.blocks[header];
    let &[text, pos, count, ref flags @ ..] = f.operands(block.parameters).ok()? else {
        return None;
    };
    if flags.len() > 3
        || [pos, count]
            .iter()
            .any(|&r| f.types[r as usize] != Some(Repr::scalar(ScalarType::Usize)))
        || flags
            .iter()
            .any(|&r| f.types[r as usize] != Some(Repr::scalar(ScalarType::Bool)))
    {
        return None;
    }
    Some(Header {
        text,
        pos,
        count,
        flags,
    })
}

pub(super) fn prove(f: &Function, header: usize) -> Option<Plan> {
    let params @ Header {
        text,
        pos,
        count,
        flags,
    } = parameters(f, header)?;
    let mut rows = Vec::new();
    let excluded = outside(f, header);
    let mut regs = vec![Unknown; f.types.len()];
    for state in 0..1_usize << flags.len() {
        let mut row = Row::default();
        for byte in 0..128 {
            params.seed(&mut regs, state);
            iteration(f, header, &mut regs, byte, excluded)?;
            if regs[text as usize] != Text || regs[pos as usize] != NextPos {
                return None;
            }
            let bit = 1_u128 << byte;
            match regs[count as usize] {
                Count => (),
                NextCount => row.increment |= bit,
                _ => return None,
            }
            for (i, &r) in flags.iter().enumerate() {
                match regs[r as usize] {
                    Number(0) => (),
                    Number(1) => row.flags[i] |= bit,
                    _ => return None,
                }
            }
        }
        rows.push(row);
    }
    classify(&rows, flags.len()).filter(Plan::cheap)
}

fn classify(rows: &[Row], n: usize) -> Option<Plan> {
    if n == 0 {
        return Some(Plan::Count(rows[0].increment));
    }
    let class = rows[0].flags[0];
    if n == 1 && rows[1].flags[0] == class && rows[0].increment == class && rows[1].increment == 0 {
        return Some(Plan::Runs(class));
    }

    // The first flags remember successive prefixes. The final flag
    // suppresses repeat hits until a delimiter clears it.
    let last = n - 1;
    let predecessor = |i: usize| (1_usize << i) >> 1;
    let prefixes: Vec<_> = (0..last).map(|i| rows[predecessor(i)].flags[i]).collect();
    let hit = rows[predecessor(last)].increment;
    let keep = rows[1 << last].flags[last];
    if hit & !keep != 0 {
        return None;
    }
    for (state, row) in rows.iter().enumerate() {
        let active = |i| i == 0 || state & predecessor(i) != 0;
        for (i, &prefix) in prefixes.iter().enumerate() {
            if row.flags[i] != if active(i) { prefix } else { 0 } {
                return None;
            }
        }
        let matched = state & (1 << last) != 0;
        let add = if !matched && active(last) { hit } else { 0 };
        if row.increment != add || row.flags[last] != if matched { keep } else { add } {
            return None;
        }
    }
    Some(Plan::FirstHit {
        prefixes,
        hit,
        keep,
    })
}

#[test]
fn cannot_skip_a_block_that_also_precedes_the_header() {
    let p = super::super::test_support::lowered(include_str!(
        "../../../../../../../examples/word_count.anvl"
    ))
    .program;
    let mut f = p.functions[p.entry as usize].clone();
    let End::Jump(entry) = &f.blocks[0].end else {
        panic!("missing loop")
    };
    let header = entry.target as usize;
    assert!(prove(&f, header).is_some());

    // Insert a forwarding block on both the initial edge and backedge.
    // Its definitions could be used after the loop, even if they aren't
    // parameters of the scan header. Its incoming values must stay live.
    let forward = f.blocks.len() as u32;
    let params = f.blocks[header].parameters;
    let start = f.operand_data.len() as u32;
    for r in f.operands(params).unwrap().to_vec() {
        f.operand_data.push(f.types.len() as u32);
        f.types.push(f.types[r as usize]);
    }
    let arguments = Operands {
        start,
        count: params.count,
    };
    let mut n = 0;
    for block in &mut f.blocks {
        if let End::Jump(e) = &mut block.end
            && e.target as usize == header
        {
            e.target = forward;
            n += 1;
        }
    }
    assert_eq!(n, 2);
    f.blocks.push(Block {
        parameters: arguments,
        operations: f.operations.len()..f.operations.len(),
        end: End::Jump(Edge {
            target: header as u32,
            arguments,
        }),
    });
    assert!(prove(&f, header).is_none());
}
