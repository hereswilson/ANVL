//! Admit an entire function only when the bounded input and finite transition
//! table determine every branch, check and output. No generated code executes.
use super::*;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Tail {
    EndOfText,
    Absent(u32),
    Bytes,
    Record,
}

fn project(value: Symbol) -> Option<ScanField> {
    Some(match value {
        Exit(Tail::Bytes) => ScanField::Bytes,
        Pos => ScanField::Scalars,
        Count => ScanField::Count,
        _ => return None,
    })
}

// At end of input scalar_at returns None and pos equals the scalar length.
// Require a finite, check-free path to the same output for every state.
fn finish(
    f: &Function,
    mut index: usize,
    regs: &mut [Symbol],
    mut visited: u128,
) -> Option<Vec<ScanField>> {
    let mut record = None;
    loop {
        let bit = 1_u128 << index;
        if visited & bit != 0 {
            return None;
        }
        visited |= bit;
        let block = &f.blocks[index];
        for op in &f.operations[block.operations.clone()] {
            let get = |r: Reg| regs[r as usize];
            let (result, value) = match *op {
                Op::TextScalar {
                    result,
                    source,
                    index,
                } if get(source) == Text && get(index) == Pos => (result, Exit(Tail::EndOfText)),
                Op::FitsConversion {
                    result,
                    source,
                    target: ScalarType::Char,
                } if get(source) == Exit(Tail::EndOfText) => (result, Number(0)),
                Op::Variant {
                    result,
                    ordinal,
                    payload: None,
                } => (result, Exit(Tail::Absent(ordinal))),
                Op::ReadTag { result, base } => {
                    let Exit(Tail::Absent(tag)) = get(base) else {
                        return None;
                    };
                    (result, Number(tag.into()))
                }
                Op::TextLength {
                    result,
                    source,
                    scalars,
                } if get(source) == Text => (result, if scalars { Pos } else { Exit(Tail::Bytes) }),
                Op::Compose { result, fields }
                    if record.is_none() && f.types[result as usize] == Some(f.signature.result) =>
                {
                    record = Some(
                        f.operands(fields)
                            .ok()?
                            .iter()
                            .map(|&r| project(get(r)))
                            .collect::<Option<Vec<_>>>()?,
                    );
                    (result, Exit(Tail::Record))
                }
                Op::Constant { .. } | Op::Copy { .. } | Op::Primitive { .. } => {
                    eval(f, op, regs, 0)?
                }
                _ => return None,
            };
            regs[result as usize] = value;
        }
        match &block.end {
            End::Return(r) => {
                return match regs[*r as usize] {
                    Exit(Tail::Record) => record,
                    value => Some(vec![project(value)?]),
                };
            }
            End::Jump(_) | End::Branch { .. } => index = advance(f, regs, &block.end)?,
            _ => return None,
        }
    }
}

fn entry(f: &Function, regs: &mut [Symbol], params: &Header<'_>) -> Option<()> {
    let start = &f.blocks[0];
    let &[arg] = f.operands(start.parameters).ok()? else {
        return None;
    };
    regs[arg as usize] = Text;
    for op in &f.operations[start.operations.clone()] {
        if !matches!(op, Op::Constant { .. } | Op::Copy { .. }) {
            return None;
        }
        let (result, value) = eval(f, op, regs, 0)?;
        regs[result as usize] = value;
    }
    let header = advance(f, regs, &start.end)?;
    if regs[params.text as usize] != Text
        || regs[params.pos as usize] != Number(0)
        || regs[params.count as usize] != Number(0)
        || params.flags.iter().any(|&r| regs[r as usize] != Number(0))
    {
        return None;
    }
    let first = f.operations[f.blocks[header].operations.clone()].first()?;
    matches!(*first, Op::TextScalar { source, index, .. } if source == params.text && index == params.pos)
        .then_some(())
}

pub(in crate::shared::native) fn whole_scan(program: &VerifiedLoweredProgram) -> Option<ScanPlan> {
    let p = &program.program;
    let f = &p.functions[p.entry as usize];
    if !text_entry(p) || f.effects & !effect_mask(&[anvl_type::Effect::Panic]) != 0 {
        return None;
    }
    let size = Repr::scalar(ScalarType::Usize);
    if f.signature.result != size {
        let layout = &p.layouts[f.signature.result.aggregate_id()? as usize];
        if layout.definition.is_none()
            || !(1..=8).contains(&layout.fields.len())
            || layout.fields.iter().any(|field| field.repr != size)
        {
            return None;
        }
    }

    let End::Jump(edge) = &f.blocks[0].end else {
        return None;
    };
    let header = edge.target as usize;
    let params @ Header {
        text,
        pos,
        count,
        flags,
    } = parameters(f, header)?;
    let mut regs = vec![Unknown; f.types.len()];
    entry(f, &mut regs, &params)?;

    // Only equality/inequality on char is supported, and every read is of
    // the current scalar. With ASCII literals, class 128 represents every
    // other Unicode scalar, including those encoded by four UTF-8 bytes.
    if f.operations.iter().any(|op| {
        matches!(op, Op::Constant { result, bits }
            if f.types[*result as usize] == Some(Repr::scalar(ScalarType::Char))
                && constant_bits(bits) >= 128)
    }) {
        return None;
    }
    let excluded = outside(f, header);
    let states = 1_usize << flags.len();
    let mut transitions = vec![0; 129 * states];
    let mut output = Vec::new();
    for state in 0..states {
        params.seed(&mut regs, state);
        let result = finish(f, header, &mut regs, excluded)?;
        if state == 0 {
            output = result;
        } else if output != result {
            return None;
        }

        // Starting from zero, count <= pos <= input scalars. Every step
        // consumes one scalar and increments count at most once. Both
        // checked additions fit even on the final step of a bounded input.
        for class in 0..=128u8 {
            params.seed(&mut regs, state);
            iteration(f, header, &mut regs, class, excluded)?;
            if regs[text as usize] != Text || regs[pos as usize] != NextPos {
                return None;
            }
            let mut bits = match regs[count as usize] {
                Count => 0,
                NextCount => 8,
                _ => return None,
            };
            for (i, &r) in flags.iter().enumerate() {
                match regs[r as usize] {
                    Number(0) => (),
                    Number(1) => bits |= 1 << i,
                    _ => return None,
                }
            }
            transitions[usize::from(class) * states + state] = bits;
        }
    }
    Some(ScanPlan {
        transitions,
        output,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::native::codegen::test_support::lowered;

    const WORDS: &str = include_str!("../../../../../../../../examples/word_count.anvl");
    const SEARCH: &str = include_str!("../../../../../../../../examples/native-tools/search.anvl");

    fn check(plan: &ScanPlan, input: &str, expected: &[u64]) {
        assert!(plan.valid());
        let (result, len) = plan.evaluate(input);
        let bytes: Vec<_> = expected.iter().flat_map(|n| n.to_le_bytes()).collect();
        assert_eq!(&result[..len], bytes);
    }

    #[test]
    fn derives_transitions_and_output_from_the_program() {
        let words = whole_scan(&lowered(WORDS)).unwrap();
        check(&words, "", &[0, 0, 0]);
        check(&words, "  hello\t水🍐\r\nlast", &[21, 16, 3]);
        check(&words, &"🍐".repeat(16384), &[65536, 16384, 1]);
        let search = whole_scan(&lowered(SEARCH)).unwrap();
        check(&search, "ffn fn \nf水n \n🍐fn ", &[2]);

        let changed = WORDS
            .replace("c == ' '", "c == '|'")
            .replace("scalars: pos, words: words", "scalars: words, words: pos");
        let other = whole_scan(&lowered(&changed)).unwrap();
        check(&other, "a b|c|🍐", &[10, 3, 7]);
        check(&words, "a b|c|🍐", &[10, 7, 2]);
    }

    #[test]
    fn rejects_unproven_prefix_steps_and_exit() {
        for (from, to) in [
            ("var pos = 0", "var pos = 1"),
            ("var words = 0", "var words = 18446744073709551615"),
            ("var in_word = false", "var in_word = true"),
            ("pos + 1", "pos + 0"),
            ("pos + 1", "pos + 2"),
            ("words + 1", "words + 2"),
            ("c == ' '", "c == '水'"),
            (
                "!separator && !in_word",
                "!separator && words == 0_usize && !in_word",
            ),
            ("let separator", "if c == 'z' { break; }; let separator"),
            (
                "words: words }",
                "words: if in_word { pos } else { words } }",
            ),
            ("words: words }", "words: words + 1_usize }"),
        ] {
            let changed = WORDS.replace(from, to);
            assert_ne!(changed, WORDS);
            assert!(whole_scan(&lowered(&changed)).is_none(), "{to}");
        }
    }
}
