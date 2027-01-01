//! Decision 0050 G1 facts. This pass records keys; it never shares bodies.
use super::*;
use rustc_hash::FxHashMap as Map;
use sha2::{Digest, Sha256};
use std::sync::Arc;
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct InstanceKey {
    pub generic: DigestDescriptor,
    pub target: Target,
    version: u8,
    abi: &'static str,
    runtime: &'static str,
    pub arguments: Box<[ArgumentKey]>,
    pub routines: Box<[Arc<RoutineKey>]>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct ArgumentKey {
    pub(super) size: usize,
    alignment: usize,
    wire: WireValue,
    enums: Arc<[u8]>,
}
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub(super) enum Kind {
    Enums,
    Copy,
    Move,
    Drop,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct RoutineKey {
    pub kind: Kind,
    pub(super) digest: [u8; 32],
    // Keep all fields: a digest match alone never establishes compatibility.
    pub(super) fields: Arc<[u8]>,
}
struct Node {
    data: Vec<u8>,
    children: Vec<u32>,
}
struct Scratch<'a> {
    reprs: &'a Representations,
    has_enums: Map<Repr, bool>,
    shapes: Map<(Kind, Repr), Arc<[u8]>>,
    routines: Map<(Kind, Repr), Arc<RoutineKey>>,
}
fn words(data: &mut Vec<u8>, values: &[usize], fuel: &mut Fuel) -> Result<(), Error> {
    fuel.charge(
        values
            .len()
            .checked_mul(8)
            .ok_or(Error::Limit("layout key bytes"))?,
    )?;
    for value in values {
        data.extend_from_slice(&(*value as u64).to_le_bytes());
    }
    Ok(())
}
impl<'a> Scratch<'a> {
    fn new(reprs: &'a Representations) -> Self {
        Self {
            reprs,
            has_enums: Map::default(),
            shapes: Map::default(),
            routines: Map::default(),
        }
    }
    fn contains_enum(&mut self, repr: Repr, fuel: &mut Fuel) -> Result<bool, Error> {
        fuel.charge(1)?;
        if let Some(known) = self.has_enums.get(&repr) {
            return Ok(*known);
        }
        let result = if let Some(id) = repr.aggregate_id() {
            let reprs = self.reprs;
            let l = &reprs.layouts[id as usize];
            if l.box_element.is_some() || l.callable.is_some() || l.is_text {
                false
            } else if l.enum_schema.is_some() {
                true
            } else if let Some(a) = l.array {
                a.count > 0 && self.contains_enum(a.element, fuel)?
            } else {
                let mut found = false;
                for field in &l.fields {
                    if self.contains_enum(field.repr, fuel)? {
                        found = true;
                        break;
                    }
                }
                found
            }
        } else {
            false
        };
        self.has_enums.insert(repr, result);
        Ok(result)
    }
    fn node(
        &mut self,
        kind: Kind,
        repr: Repr,
        fuel: &mut Fuel,
    ) -> Result<(Vec<u8>, Vec<Repr>), Error> {
        let reprs = self.reprs;
        let layouts = &reprs.layouts;
        let mut data = Vec::new();
        let mut children = Vec::new();
        words(
            &mut data,
            &[repr.size(layouts), repr.alignment(layouts)],
            fuel,
        )?;
        if let Some(scalar) = repr.scalar_kind() {
            let tag = match scalar {
                ScalarType::Unit => 0,
                ScalarType::Never => 1,
                ScalarType::Bool => 2,
                ScalarType::Char => 3,
                ScalarType::Usize => 4,
                ScalarType::F32 => 5,
                ScalarType::F64 => 6,
                ScalarType::Unsigned(_) => 7,
                ScalarType::Signed(_) => 8,
            };
            words(&mut data, &[0, tag, scalar.bits() as usize], fuel)?;
        } else {
            let l = &layouts[repr.aggregate_id().ok_or(Error::Invalid("key type"))? as usize];
            if l.is_text {
                words(&mut data, &[1, 3], fuel)?;
            } else if l.callable.is_some() {
                words(&mut data, &[2, 1], fuel)?;
            } else if let Some(element) = l.box_element {
                words(&mut data, &[3, 1], fuel)?;
                if kind == Kind::Drop {
                    words(
                        &mut data,
                        &[element.size(layouts), element.alignment(layouts)],
                        fuel,
                    )?;
                    children.push(element);
                }
            } else if let Some(a) = l.array {
                words(&mut data, &[4, a.count, a.stride], fuel)?;
                if a.count > 0 && (kind != Kind::Enums || self.contains_enum(a.element, fuel)?) {
                    children.push(a.element);
                }
            } else if let Some(e) = &l.enum_schema {
                words(&mut data, &[5, 4, e.payload_offset, e.variants.len()], fuel)?;
                for (ordinal, v) in e.variants.iter().enumerate() {
                    fuel.charge(1)?;
                    let child = if let Some(p) = v.payload {
                        let used = if kind == Kind::Enums {
                            self.contains_enum(p, fuel)?
                        } else {
                            p.size(layouts) > 0
                        };
                        used.then_some(p)
                    } else {
                        None
                    };
                    // Enum facts retain each declaration ordinal and payload layout.
                    let (size, alignment) = v
                        .payload
                        .map_or((0, 1), |p| (p.size(layouts), p.alignment(layouts)));
                    words(
                        &mut data,
                        &[ordinal, size, alignment, usize::from(child.is_some())],
                        fuel,
                    )?;
                    if let Some(child) = child {
                        children.push(child);
                    }
                }
            } else {
                words(&mut data, &[6], fuel)?;
                for field in &l.fields {
                    fuel.charge(1)?;
                    let used = match kind {
                        Kind::Enums => self.contains_enum(field.repr, fuel)?,
                        Kind::Drop => field.repr.size(layouts) > 0,
                        _ => field.repr.size(layouts) > 0,
                    };
                    if used {
                        words(&mut data, &[field.offset], fuel)?;
                        children.push(field.repr);
                    }
                }
            }
        }
        Ok((data, children))
    }
    fn shape(&mut self, kind: Kind, root: Repr, fuel: &mut Fuel) -> Result<Arc<[u8]>, Error> {
        fuel.charge(1)?;
        if let Some(shape) = self.shapes.get(&(kind, root)) {
            return Ok(shape.clone());
        }
        if kind == Kind::Enums && !self.contains_enum(root, fuel)? {
            return Ok(Arc::from([]));
        }
        let mut ids = Map::default();
        ids.insert(root, 0);
        let mut pending = vec![root];
        let mut nodes = Vec::new();
        let mut cursor = 0;
        while cursor < pending.len() {
            fuel.charge(1)?;
            let (data, children) = self.node(kind, pending[cursor], fuel)?;
            let mut edges = Vec::with_capacity(children.len());
            for child in children {
                let id = if let Some(id) = ids.get(&child) {
                    *id
                } else {
                    let id = u32::try_from(pending.len())
                        .map_err(|_| Error::Limit("layout key nodes"))?;
                    ids.insert(child, id);
                    pending.push(child);
                    id
                };
                edges.push(id);
            }
            nodes.push(Node {
                data,
                children: edges,
            });
            cursor += 1;
        }
        // Canonical partition refinement removes nominal names and alias topology,
        // including recursive Box graphs, without expanding repeated subtrees.
        let mut order = (0..nodes.len()).collect::<Vec<_>>();
        order.sort_by(|a, b| nodes[*a].data.cmp(&nodes[*b].data));
        let mut colors = vec![0u32; nodes.len()];
        let mut prior = None;
        let mut color = 0;
        for &i in &order {
            if prior.is_some_and(|p: usize| nodes[p].data != nodes[i].data) {
                color += 1;
            }
            colors[i] = color;
            prior = Some(i);
        }
        loop {
            fuel.charge(nodes.len())?;
            let children = nodes
                .iter()
                .map(|n| {
                    fuel.charge(n.children.len())?;
                    Ok(n.children
                        .iter()
                        .map(|c| colors[*c as usize])
                        .collect::<Vec<_>>())
                })
                .collect::<Result<Vec<_>, Error>>()?;
            order.sort_by(|a, b| {
                colors[*a]
                    .cmp(&colors[*b])
                    .then_with(|| children[*a].cmp(&children[*b]))
            });
            let mut next = vec![0u32; nodes.len()];
            let mut prior = None;
            let mut color = 0;
            for &i in &order {
                if prior
                    .is_some_and(|p: usize| colors[p] != colors[i] || children[p] != children[i])
                {
                    color += 1;
                }
                next[i] = color;
                prior = Some(i);
            }
            if next == colors {
                break;
            }
            colors = next;
        }
        let mut representatives =
            vec![None; colors.iter().copied().max().unwrap_or(0) as usize + 1];
        for (i, color) in colors.iter().enumerate() {
            representatives[*color as usize].get_or_insert(i);
        }
        let mut data = vec![1, kind as u8];
        words(
            &mut data,
            &[colors[0] as usize, representatives.len()],
            fuel,
        )?;
        for i in representatives.into_iter().flatten() {
            let n = &nodes[i];
            words(&mut data, &[n.data.len()], fuel)?;
            fuel.charge(n.data.len())?;
            data.extend_from_slice(&n.data);
            words(&mut data, &[n.children.len()], fuel)?;
            for c in &n.children {
                words(&mut data, &[colors[*c as usize] as usize], fuel)?;
            }
        }
        let shape = Arc::from(data);
        self.shapes.insert((kind, root), Arc::clone(&shape));
        Ok(shape)
    }
    fn routine(
        &mut self,
        kind: Kind,
        repr: Repr,
        fuel: &mut Fuel,
    ) -> Result<Arc<RoutineKey>, Error> {
        if let Some(key) = self.routines.get(&(kind, repr)) {
            fuel.charge(1)?;
            return Ok(key.clone());
        }
        let fields = self.shape(kind, repr, fuel)?;
        fuel.charge(fields.len())?;
        let mut hash = Sha256::new();
        hash.update(b"anvl-private-routine/1\0");
        hash.update(&fields);
        let key = Arc::new(RoutineKey {
            kind,
            digest: hash.finalize().into(),
            fields,
        });
        self.routines.insert((kind, repr), key.clone());
        Ok(key)
    }
    fn key(
        &mut self,
        generic: &DigestDescriptor,
        args: &[anvl_type::CanonicalType],
        target: Target,
        f: &Function,
        source: &anvl_ssa::VerifiedFunction,
        fuel: &mut Fuel,
    ) -> Result<InstanceKey, Error> {
        let mut arguments = Vec::new();
        for ty in args {
            let repr = self.reprs.language(ty)?;
            arguments.push(ArgumentKey {
                size: repr.size(&self.reprs.layouts),
                alignment: repr.alignment(&self.reprs.layouts),
                wire: repr.wire_value(&self.reprs.layouts, ParameterMode::Read),
                enums: self.shape(Kind::Enums, repr, fuel)?,
            });
        }
        let mut used = Vec::new();
        let active = f
            .origins
            .iter()
            .copied()
            .collect::<rustc_hash::FxHashSet<_>>();
        for (i, ins) in source
            .function()
            .blocks_ref()
            .iter()
            .flat_map(|b| b.instructions())
            .enumerate()
        {
            if !active.contains(&(i as u32 + 1)) {
                continue;
            }

            fuel.charge(1)?;
            let (kind, value) = match ins.operation() {
                anvl_ssa::Operation::Copy { value } => (Kind::Copy, *value),
                anvl_ssa::Operation::Move { value } => (Kind::Move, *value),
                anvl_ssa::Operation::Drop { value } => (Kind::Drop, *value),
                _ => continue,
            };
            if let Some(repr) = f
                .types
                .get(value.get() as usize)
                .copied()
                .flatten()
                .and_then(Repr::value)
                && repr.size(&self.reprs.layouts) > 0
                && (kind != Kind::Drop || repr.needs_drop(&self.reprs.layouts))
            {
                used.push((kind, repr));
            }
        }
        // Address ABI entry/exit and explicit storage transfers also use routines.
        // IndexAddress uses the inout array layout below (including stride).
        // Forming the address adds no element copy; loads and stores are keyed separately.
        for (repr, mode, wire) in &f.signature.parameters {
            if *mode == ParameterMode::Inout || wire.class == WireClass::Address {
                used.push((Kind::Copy, *repr));
            }
        }
        for block in &f.blocks {
            fuel.charge(1)?;
            if matches!(block.end, End::Return(_)) {
                used.push((Kind::Move, f.signature.result));
            }
        }
        for op in &f.operations {
            fuel.charge(1)?;
            if let Op::Drop { value, .. } = op
                && let Some(repr) = f.types[*value as usize].and_then(Repr::value)
            {
                used.push((Kind::Drop, repr));
            }
            let r = match op {
                Op::LocalAddress { initial, .. }
                | Op::Store { value: initial, .. }
                | Op::Repeat { seed: initial, .. } => Some(*initial),
                Op::Load { result, .. } => Some(*result),
                _ => None,
            };
            if let Some(repr) = r.and_then(|r| f.types[r as usize]).and_then(Repr::value) {
                used.push((Kind::Copy, repr));
            }
        }
        let mut routines = Vec::new();
        for (kind, repr) in used {
            if repr.size(&self.reprs.layouts) > 0 {
                routines.push(self.routine(kind, repr, fuel)?);
            }
        }
        routines.sort_by(|a, b| {
            a.kind
                .cmp(&b.kind)
                .then_with(|| a.digest.cmp(&b.digest))
                .then_with(|| a.fields.cmp(&b.fields))
        });
        routines.dedup();
        Ok(InstanceKey {
            generic: generic.clone(),
            target,
            version: 1,
            abi: target.abi_version(),
            runtime: target.runtime_abi_version(),
            arguments: arguments.into(),
            routines: routines.into(),
        })
    }
}
pub(super) fn attach(
    source: &anvl_ssa::VerifiedProgram,
    target: Target,
    functions: &mut [Function],
    reprs: &Representations,
    fuel: &mut Fuel,
) -> Result<(), Error> {
    let Some(context) = source.nominal_context() else {
        return Ok(());
    };
    let instances = context
        .function_instantiations()
        .map(|(s, g, a)| (s, (g, a)))
        .collect::<Map<_, _>>();
    if instances.is_empty() {
        return Ok(());
    }
    let mut scratch = Scratch::new(reprs);
    for f in functions {
        if let Some((generic, args)) = instances.get(&f.subject) {
            f.instance_key = Some(Box::new(scratch.key(
                generic,
                args,
                target,
                f,
                &source.functions()[f.source_index as usize],
                fuel,
            )?));
        }
    }
    Ok(())
}
pub(super) fn verify_all(
    source: &anvl_ssa::VerifiedProgram,
    target: Target,
    functions: &[Function],
    reprs: &Representations,
    fuel: &mut Fuel,
) -> Result<(), Error> {
    let context = source.nominal_context();
    let instances = context
        .as_ref()
        .map(|c| {
            c.function_instantiations()
                .map(|(s, g, a)| (s, (g, a)))
                .collect::<Map<_, _>>()
        })
        .unwrap_or_default();
    let mut scratch = Scratch::new(reprs);
    for f in functions {
        fuel.charge(1)?;
        let expected = instances
            .get(&f.subject)
            .map(|(generic, args)| {
                scratch.key(
                    generic,
                    args,
                    target,
                    f,
                    &source.functions()[f.source_index as usize],
                    fuel,
                )
            })
            .transpose()?;
        if f.instance_key.as_deref() != expected.as_ref() {
            return Err(Error::Invalid("instance layout key binding"));
        }
    }
    Ok(())
}
