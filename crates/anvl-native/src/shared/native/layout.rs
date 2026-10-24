use super::*;
use cranelift_codegen::ir::types;

#[derive(Clone, Copy)]
pub(super) struct Cell {
    pub ty: ir::Type,
    pub offset: usize,
    pub bytes: usize,
    pub indirect: Option<Repr>,
}
#[derive(Default)]
pub(super) struct ValueLayout {
    pub cells: Vec<Cell>,
    pub fields: Vec<std::ops::Range<usize>>,
    pub element_lanes: usize,
}
pub(super) fn cells(repr: Repr, layouts: &[ValueLayout]) -> Vec<Cell> {
    if repr.pointee().is_some() {
        return vec![Cell {
            ty: types::I64,
            offset: 0,
            bytes: 8,
            indirect: None,
        }];
    }
    match repr.shape() {
        Shape::Scalar(ScalarType::Unit | ScalarType::Never) => vec![],
        Shape::Scalar(ScalarType::Signed(128) | ScalarType::Unsigned(128)) => vec![
            Cell {
                ty: types::I64,
                offset: 0,
                bytes: 8,
                indirect: None,
            },
            Cell {
                ty: types::I64,
                offset: 8,
                bytes: 8,
                indirect: None,
            },
        ],
        Shape::Scalar(k) => vec![Cell {
            ty: super::codegen::ty(k).expect("admitted scalar"),
            offset: 0,
            bytes: k.bytes(),
            indirect: None,
        }],
        Shape::Aggregate(id) => layouts[id as usize].cells.clone(),
    }
}
pub(super) fn collect(program: &LoweredProgram) -> Result<Vec<ValueLayout>, NativeError> {
    fn visit(
        id: usize,
        p: &LoweredProgram,
        out: &mut [ValueLayout],
        done: &mut [bool],
    ) -> Result<(), NativeError> {
        if done[id] {
            return Ok(());
        }
        done[id] = true;
        let l = &p.layouts[id];
        if l.callable.is_some() {
            return Err(NativeError::Unsupported("callable layout"));
        }
        let mut result = ValueLayout::default();
        if l.wire == WireClass::Address && (l.array.is_some() || l.enum_schema.is_some()) {
            result.cells.push(Cell {
                ty: types::I64,
                offset: 0,
                bytes: l.size,
                indirect: Some(Repr::aggregate(id as u32)),
            });
        } else if l.box_element.is_some() {
            result.cells.push(Cell {
                ty: types::I64,
                offset: 0,
                bytes: 8,
                indirect: None,
            });
        } else if let Some(a) = l.array {
            if let Some(child) = a.element.aggregate_id() {
                visit(child as usize, p, out, done)?;
            }
            let element = cells(a.element, out);
            let len = element
                .len()
                .checked_mul(a.count)
                .filter(|n| *n <= 1_000_000)
                .ok_or(NativeError::Unsupported("native flattened layout budget"))?;
            result.cells.reserve(len);
            result.element_lanes = element.len();
            if !element.is_empty() {
                for i in 0..a.count {
                    result.cells.extend(element.iter().copied().map(|mut c| {
                        c.offset += i * a.stride;
                        c
                    }));
                }
            }
        } else if l.is_text {
            result.cells = (0..3)
                .map(|i| Cell {
                    ty: types::I64,
                    offset: i * 8,
                    bytes: 8,
                    indirect: None,
                })
                .collect();
        } else if let Some(e) = &l.enum_schema {
            result.cells.push(Cell {
                ty: types::I32,
                offset: 0,
                bytes: 4,
                indirect: None,
            });
            let size = e
                .variants
                .iter()
                .filter_map(|v| v.payload)
                .map(|r| r.size(&p.layouts))
                .max()
                .unwrap_or(0);
            if size.div_ceil(8) > 1_000_000 {
                return Err(NativeError::Unsupported("native flattened layout budget"));
            }
            for i in (0..size).step_by(8) {
                result.cells.push(Cell {
                    ty: types::I64,
                    offset: e.payload_offset + i,
                    bytes: (size - i).min(8),
                    indirect: None,
                });
            }
            for repr in e.variants.iter().filter_map(|v| v.payload) {
                if let Some(child) = repr.aggregate_id() {
                    visit(child as usize, p, out, done)?;
                }
            }
        } else {
            for f in &l.fields {
                if let Some(child) = f.repr.aggregate_id() {
                    visit(child as usize, p, out, done)?;
                }
                let start = result.cells.len();
                result
                    .cells
                    .extend(cells(f.repr, out).into_iter().map(|mut c| {
                        c.offset += f.offset;
                        c
                    }));
                result.fields.push(start..result.cells.len());
            }
        }
        out[id] = result;
        Ok(())
    }
    let mut out = (0..program.layouts.len())
        .map(|_| ValueLayout::default())
        .collect::<Vec<_>>();
    let mut done = vec![false; out.len()];
    for id in 0..out.len() {
        visit(id, program, &mut out, &mut done)?;
    }
    Ok(out)
}
pub(super) fn type_id(repr: Repr) -> u64 {
    match repr.shape() {
        Shape::Scalar(k) => u64::from(scalar_code(k)),
        Shape::Aggregate(id) => 0x80000000 | u64::from(id),
    }
}

pub(super) fn descriptors(p: &LoweredProgram) -> (Vec<u8>, Vec<u8>) {
    let mut types = Vec::new();
    let mut fields = Vec::<u64>::new();
    for l in &p.layouts {
        let start = fields.len() / 2;
        let kind = if let Some(e) = &l.enum_schema {
            for v in &e.variants {
                fields.extend([v.payload.map_or(u64::MAX, type_id), e.payload_offset as u64]);
            }
            3
        } else if l.is_text {
            5
        } else {
            for f in &l.fields {
                fields.extend([type_id(f.repr), f.offset as u64]);
            }
            if l.definition.is_some() { 2 } else { 1 }
        };
        let descriptor = if let Some(element) = l.box_element {
            [6, l.alignment as u64, l.size as u64, type_id(element), 0, 0]
        } else if let Some(a) = l.array {
            [
                4,
                l.alignment as u64,
                l.size as u64,
                type_id(a.element),
                a.count as u64,
                a.stride as u64,
            ]
        } else {
            [
                kind,
                l.alignment as u64,
                l.size as u64,
                start as u64,
                (fields.len() / 2 - start) as u64,
                0,
            ]
        };
        for n in descriptor {
            types.extend_from_slice(&n.to_le_bytes());
        }
    }
    (
        types,
        fields.into_iter().flat_map(u64::to_le_bytes).collect(),
    )
}
