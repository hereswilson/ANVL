//! Private Windows stream worker. Group consecutive fixed events at one verified
//! point only. Every row remains in order for replay at a limit or frame change.
use super::*;
use anvl_ssa::{VerifiedProgram, csv_meter::Event};
use anvl_type::{CanonicalType as C, PrimitiveType as P};
use std::collections::BTreeMap;
use std::fmt::Write;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Hook {
    Tick(usize, Option<[i64; 5]>),
    Shape(u32, Reg),
}

pub(super) type Hooks = BTreeMap<(u32, u32, u32), Vec<Hook>>;

fn shape(
    context: &anvl_semantic::CheckedNominalContext,
    f: &Function,
    r: Reg,
    layouts: &[Layout],
) -> Result<u32, Error> {
    let invalid = Error::Invalid("stream charge layout");
    let l = f
        .types
        .get(r as usize)
        .copied()
        .flatten()
        .and_then(Repr::aggregate_id)
        .and_then(|i| layouts.get(i as usize))
        .ok_or_else(|| invalid.clone())?;
    if l.source == C::Primitive(P::Text) && l.is_text && l.size == 24 && l.alignment == 8 {
        return Ok(1);
    }
    let C::Nominal { symbol, arguments } = &l.source else {
        return Err(invalid);
    };
    let Some(en) = &l.enum_schema else {
        return Err(invalid);
    };
    let [first, second] = en.variants.as_slice() else {
        return Err(invalid);
    };
    if l.size != 8 || l.alignment != 4 || en.payload_offset != 4 {
        return Err(invalid);
    }
    if context.is_builtin_nominal(symbol, "Option")
        && arguments.as_ref() == [C::Primitive(P::Char)]
        && first.name.as_ref() == "Some"
        && first.payload == Some(Repr::scalar(ScalarType::Char))
        && second.name.as_ref() == "None"
        && second.payload.is_none()
    {
        return Ok(2);
    }
    // The authenticated write result has exactly one scalar count or one
    // payload-free error variant. A matching tag spelling alone is insufficient.
    if context.is_log_stream_type(symbol)
        && arguments.is_empty()
        && first.name.as_ref() == "Accepted"
        && first.payload == Some(Repr::scalar(ScalarType::Unsigned(32)))
        && second.name.as_ref() == "Failed"
        && f.operations.iter().any(|op| {
            matches!(op, Op::Stream {op: 2, result, ..}
            if f.types.get(*result as usize) == f.types.get(r as usize))
        })
        && let Some(err) = second
            .payload
            .and_then(Repr::aggregate_id)
            .and_then(|id| layouts.get(id as usize))
        && err.size == 4
        && err.alignment == 4
        && let Some(tags) = &err.enum_schema
        && tags.variants.iter().all(|v| v.payload.is_none())
        && tags.variants.iter().map(|v| v.name.as_ref()).eq([
            "Interrupted",
            "Unavailable",
            "Failed",
        ])
    {
        return Ok(3);
    }
    Err(invalid)
}

// Only fixed runs with a stable frame are eligible. Keep even ineligible
// rows in the original table so C can replay every charge in order.
fn accumulate(sum: [i64; 5], row: [i64; 6]) -> Option<[i64; 5]> {
    let [t, e, b, c, l, k] = row;
    if k != 0 || row.iter().any(|&x| x < 0) || t > 1 || (t != 0 && (e != 0 || b != 0)) {
        return None;
    }
    let next = [
        sum[0].checked_add(t)?,
        sum[1].checked_add(e)?,
        sum[2].checked_add(b)?,
        sum[3].max(c),
        sum[4].max(l),
    ];
    // Upper bounds for the optional inline path only.
    let limits = [16_000_000, 768_000_000, 1_073_741_824, 65_536, 65_536];
    next.iter()
        .zip(limits)
        .all(|(&n, cap)| n <= cap)
        .then_some(next)
}

#[derive(Default)]
struct Events {
    ids: BTreeMap<[i64; 6], u32>,
    rows: Vec<[i64; 6]>,
    indices: Vec<u32>,
    shadow: Vec<u32>,
    self_call: Vec<u8>,
}

impl Events {
    fn push(&mut self, row: [i64; 6], overlap: u32, enter: bool) -> Result<(), Error> {
        let next = u32::try_from(self.rows.len()).map_err(|_| Error::Limit("stream events"))?;
        let id = self.ids.entry(row).or_insert_with(|| {
            self.rows.push(row);
            next
        });
        // Frame corrections belong to occurrences, not dictionary entries.
        self.indices.push(*id);
        self.shadow.push(overlap);
        self.self_call.push(u8::from(enter));
        Ok(())
    }
}

pub(super) fn hooks(
    p: &LoweredProgram,
    source: &VerifiedProgram,
) -> Result<(Hooks, String), Error> {
    let charges = source
        .stream_charges()
        .ok_or(Error::Invalid("stream charges"))?;
    let context = source
        .nominal_context()
        .ok_or(Error::Invalid("stream context"))?;
    // Bind the supplied program to the private, verified source at the point
    // of emission. Retained functions keep their unpruned source indices.
    stream::verify_locations(source, p, &mut Fuel(Limits::default().work))?;
    if p.functions
        .get(p.entry as usize)
        .is_none_or(|f| &f.subject != source.entry())
    {
        return Err(Error::Invalid("stream charge entry"));
    }
    let mut hooks = Hooks::new();
    let mut fixed = Events::default();
    let mut offsets = vec![0u32];
    let mut slow = Vec::new();
    for f in &p.functions {
        let recursive = charges.is_recursive(&f.subject);
        for op in &f.operations {
            let Op::Point { block, pos } = *op else {
                continue;
            };
            let mut group = Vec::new();
            let events = charges.ordered(&f.subject, block, pos);
            let mut i = 0;
            while i < events.len() {
                if let Event::Shape { value, .. } = events[i] {
                    group.push(Hook::Shape(
                        shape(&context, f, value.get(), &p.layouts)?,
                        value.get(),
                    ));
                    i += 1;
                    continue;
                }
                let mut sum = (!recursive).then_some([0; 5]);
                while let Some(Event::Fixed(row)) = events.get(i) {
                    let [_, _, _, _, l, k] = *row;
                    let (overlap, enter) = charges.recursive_locals(&f.subject, block, pos, i);
                    if i64::from(overlap) > l
                        || (enter && k != 1)
                        || (!recursive && (overlap != 0 || enter))
                    {
                        return Err(Error::Invalid("stream recursive frame"));
                    }
                    sum = sum.and_then(|s| accumulate(s, *row));
                    fixed.push(*row, overlap, enter)?;
                    i += 1;
                }
                group.push(Hook::Tick(slow.len(), sum));
                slow.push(u8::from(recursive));
                offsets.push(
                    u32::try_from(fixed.indices.len())
                        .map_err(|_| Error::Limit("stream events"))?,
                );
            }
            if hooks.insert((f.source_index, block, pos), group).is_some() {
                return Err(Error::Invalid("duplicate stream point"));
            }
        }
    }
    if slow.is_empty() {
        return Err(Error::Invalid("empty stream meter"));
    }
    let mut rows = String::from("static const int64_t csv_events[][6] = {\n");
    for [t, e, b, c, l, k] in fixed.rows {
        writeln!(rows, " {{{t},{e},{b},{c},{l},{k}}},").unwrap();
    }
    rows.push_str("};\n");
    table(&mut rows, "uint32_t csv_indices", &fixed.indices);
    table(&mut rows, "uint32_t csv_offsets", &offsets);
    table(&mut rows, "uint32_t csv_shadow", &fixed.shadow);
    table(&mut rows, "uint8_t csv_self", &fixed.self_call);
    table(&mut rows, "uint8_t csv_slow", &slow);
    Ok((hooks, rows))
}

fn table(out: &mut String, declaration: &str, data: &[impl std::fmt::Display]) {
    writeln!(out, "static const {declaration}[] = {{").unwrap();
    for chunk in data.chunks(16) {
        for v in chunk {
            write!(out, " {v},").unwrap();
        }
        out.push('\n');
    }
    out.push_str("};\n");
}

#[test]
fn stream_meter_preserves_occurrence_order_and_frame_corrections() {
    let enter = [0, 0, 0, 3, 4, 1];
    let exit = [0, 0, 0, 3, 4, 2];
    let charge = [0, 1, 8, 0, 0, 0];
    let mut fixed = Events::default();
    fixed.push(enter, 0, false).unwrap();
    fixed.push(charge, 0, false).unwrap();
    fixed.push(exit, 2, false).unwrap();
    fixed.push(enter, 3, true).unwrap();
    fixed.push(exit, 0, false).unwrap();
    assert_eq!(fixed.rows, [enter, charge, exit]);
    assert_eq!(fixed.indices, [0, 1, 2, 0, 2]);
    assert_eq!(fixed.shadow, [0, 0, 2, 3, 0]);
    assert_eq!(fixed.self_call, [0, 0, 0, 1, 0]);
}
