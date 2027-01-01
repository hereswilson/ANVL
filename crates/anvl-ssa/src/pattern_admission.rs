//! Borrowed pattern traversal with bounded, one-child-at-a-time type substitution.
use super::*;
use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimit, CheckedNominalContext};
use anvl_type::{CheckedDeclarationPayload, CheckedDeclarationShape};

#[derive(Clone, Copy)]
enum PatternRef<'a> {
    Shape(&'a PatternShape),
    Value(&'a PatternValue),
}

#[derive(Clone, Copy)]
enum Children<'a> {
    Shapes(&'a [PatternShape]),
    Values(&'a [PatternValue]),
    Fields(&'a [(u32, PatternShape)]),
}

impl<'a> Children<'a> {
    fn len(self) -> usize {
        match self {
            Self::Shapes(values) => values.len(),
            Self::Values(values) => values.len(),
            Self::Fields(values) => values.len(),
        }
    }

    fn get(self, index: usize) -> Option<(usize, PatternRef<'a>)> {
        match self {
            Self::Shapes(values) => values
                .get(index)
                .map(|value| (index, PatternRef::Shape(value))),
            Self::Values(values) => values
                .get(index)
                .map(|value| (index, PatternRef::Value(value))),
            Self::Fields(values) => values
                .get(index)
                .map(|(ordinal, value)| (*ordinal as usize, PatternRef::Shape(value))),
        }
    }
}

enum View<'a> {
    Wildcard,
    Scalar(PrimitiveType, bool),
    /// The literal's width, which must be the target's.
    Usize(u16, bool),
    Tuple(Children<'a>),
    Array(Children<'a>),
    Record(&'a DigestDescriptor, Children<'a>),
    Variant(&'a DigestDescriptor, u32, Option<PatternRef<'a>>),
}

impl<'a> PatternRef<'a> {
    fn view(self) -> View<'a> {
        match self {
            Self::Shape(PatternShape::Wildcard) => View::Wildcard,
            Self::Shape(PatternShape::Literal(value)) => Self::Value(value).view(),
            Self::Shape(PatternShape::Tuple(values)) => View::Tuple(Children::Shapes(values)),
            Self::Shape(PatternShape::Record { definition, fields }) => {
                View::Record(definition, Children::Fields(fields))
            }
            Self::Shape(PatternShape::Variant {
                definition,
                variant_ordinal,
                payload,
            }) => View::Variant(
                definition,
                *variant_ordinal,
                payload.as_deref().map(Self::Shape),
            ),
            Self::Value(value) => match value {
                PatternValue::Unit => View::Scalar(PrimitiveType::Unit, true),
                PatternValue::Bool(_) => View::Scalar(PrimitiveType::Bool, true),
                PatternValue::Character(_) => View::Scalar(PrimitiveType::Char, true),
                PatternValue::Float32(_) => View::Scalar(PrimitiveType::F32, true),
                PatternValue::Float64(_) => View::Scalar(PrimitiveType::F64, true),
                PatternValue::Text(_) => View::Scalar(PrimitiveType::Text, true),
                PatternValue::Signed { width, value } => {
                    let SsaType::Language(CanonicalType::Primitive(ty)) = (Constant::Signed {
                        width: *width,
                        value: *value,
                    })
                    .ssa_type() else {
                        unreachable!()
                    };
                    View::Scalar(ty, signed_fits(*width, *value))
                }
                PatternValue::Unsigned { width, value } => {
                    let SsaType::Language(CanonicalType::Primitive(ty)) = (Constant::Unsigned {
                        width: *width,
                        value: *value,
                    })
                    .ssa_type() else {
                        unreachable!()
                    };
                    View::Scalar(ty, unsigned_fits(*width, *value))
                }
                PatternValue::Usize { width, value } => {
                    View::Usize(*width, unsigned_fits(*width, *value))
                }
                PatternValue::Tuple(values) => View::Tuple(Children::Values(values)),
                PatternValue::Array(values) => View::Array(Children::Values(values)),
                PatternValue::Record { definition, fields } => {
                    View::Record(definition, Children::Values(fields))
                }
                PatternValue::Variant {
                    definition,
                    variant_ordinal,
                    payload,
                } => View::Variant(
                    definition,
                    *variant_ordinal,
                    payload.as_deref().map(Self::Value),
                ),
            },
        }
    }
}

struct Frame<'a> {
    pattern: PatternRef<'a>,
    ty: CanonicalType,
    next: usize,
    depth: usize,
    fields: BTreeSet<usize>,
    packed_variant: Option<u32>,
}

/// Extract a variant constraint at an exact path prefix without cloning a tree.
pub(super) fn variant_at<'a>(
    pattern: &'a PatternShape,
    path: &[PatternStep],
    budget: &mut AdmissionBudget,
) -> Result<Option<(&'a DigestDescriptor, u32)>, AdmissionError> {
    let mut current = PatternRef::Shape(pattern);
    let mut depth = 1_usize;
    for step in path {
        budget.charge(depth, false)?;
        let selected = match (step, current.view()) {
            (PatternStep::Tuple(ordinal), View::Tuple(children)) => {
                children.get(*ordinal as usize).map(|(_, value)| value)
            }
            (PatternStep::Field(ordinal), View::Record(_, Children::Fields(fields))) => {
                let mut found = None;
                for (candidate, value) in fields {
                    budget.charge(depth, false)?;
                    if candidate == ordinal {
                        found = Some(PatternRef::Shape(value));
                        break;
                    }
                }
                found
            }
            (PatternStep::Field(ordinal), View::Record(_, children)) => {
                children.get(*ordinal as usize).map(|(_, value)| value)
            }
            (PatternStep::VariantPayload, View::Variant(_, _, payload)) => payload,
            _ => None,
        };
        let Some(selected) = selected else {
            return Ok(None);
        };
        current = selected;
        depth = depth
            .checked_add(1)
            .ok_or(AdmissionError::Limit(AdmissionLimit::CounterOverflow))?;
    }
    budget.charge(depth, false)?;
    Ok(match current.view() {
        View::Variant(definition, ordinal, Some(_)) => Some((definition, ordinal)),
        _ => None,
    })
}

fn payload_at<'a>(
    context: &'a CheckedNominalContext,
    ty: &CanonicalType,
    ordinal: u32,
) -> Result<&'a CheckedDeclarationPayload, AdmissionError> {
    let CanonicalType::Nominal { symbol, .. } = ty else {
        return Err(AdmissionError::TypeMismatch);
    };
    let Some(CheckedDeclarationShape::Enum(variants)) =
        context.declaration(symbol).map(|decl| decl.shape())
    else {
        return Err(AdmissionError::TypeMismatch);
    };
    variants
        .get(ordinal as usize)
        .map(|(_, payload)| payload)
        .ok_or(AdmissionError::TypeMismatch)
}

/// Each step uses actual path depth and shared fuel. Packed payload cursors keep
/// the enclosing enum type rather than allocating an eager field-type tuple.
pub(super) fn admit_projection<'a>(
    path: &[PatternStep],
    root: &CanonicalType,
    actual: &CanonicalType,
    context: &CheckedNominalContext,
    target: TargetPointerWidth,
    budget: &mut AdmissionBudget,
    mut guard: impl FnMut(
        &[PatternStep],
        &mut AdmissionBudget,
    ) -> Result<Option<(&'a DigestDescriptor, u32)>, AdmissionError>,
) -> Result<(), AdmissionError> {
    let width = u16::from(target.bits());
    let mut ty = context.instantiate_closed_type(root, &[], width, budget)?;
    let mut packed = None;
    let mut depth = 1_usize;
    for (index, step) in path.iter().enumerate() {
        budget.charge(depth, false)?;
        let child_depth = depth
            .checked_add(1)
            .ok_or(AdmissionError::Limit(AdmissionLimit::CounterOverflow))?;
        match step {
            PatternStep::Tuple(ordinal) => {
                let (template, arguments): (&CanonicalType, &[CanonicalType]) =
                    if let Some(variant) = packed {
                        let CanonicalType::Nominal { arguments, .. } = &ty else {
                            return Err(AdmissionError::TypeMismatch);
                        };
                        let template = match payload_at(context, &ty, variant)? {
                            CheckedDeclarationPayload::Tuple(fields) => {
                                fields.get(*ordinal as usize)
                            }
                            CheckedDeclarationPayload::Record(fields) => {
                                fields.get(*ordinal as usize).map(|(_, ty)| ty)
                            }
                            CheckedDeclarationPayload::Unit => None,
                        }
                        .ok_or(AdmissionError::TypeMismatch)?;
                        (template, arguments)
                    } else {
                        let CanonicalType::Tuple(fields) = &ty else {
                            return Err(AdmissionError::TypeMismatch);
                        };
                        (
                            fields
                                .get(*ordinal as usize)
                                .ok_or(AdmissionError::TypeMismatch)?,
                            &[],
                        )
                    };
                ty = context.instantiate_closed_type_at_depth(
                    template,
                    arguments,
                    width,
                    budget,
                    child_depth,
                )?;
                packed = None;
            }
            PatternStep::Field(ordinal) => {
                if packed.is_some() {
                    return Err(AdmissionError::TypeMismatch);
                }
                let CanonicalType::Nominal { symbol, arguments } = &ty else {
                    return Err(AdmissionError::TypeMismatch);
                };
                let Some(CheckedDeclarationShape::Record(fields)) =
                    context.declaration(symbol).map(|decl| decl.shape())
                else {
                    return Err(AdmissionError::TypeMismatch);
                };
                let (_, template) = fields
                    .get(*ordinal as usize)
                    .ok_or(AdmissionError::TypeMismatch)?;
                ty = context.instantiate_closed_type_at_depth(
                    template,
                    arguments,
                    width,
                    budget,
                    child_depth,
                )?;
            }
            PatternStep::VariantPayload => {
                if packed.is_some() {
                    return Err(AdmissionError::TypeMismatch);
                }
                let CanonicalType::Nominal { symbol, arguments } = &ty else {
                    return Err(AdmissionError::TypeMismatch);
                };
                let declaration = context
                    .declaration(symbol)
                    .ok_or(AdmissionError::TypeMismatch)?;
                let (definition, ordinal) =
                    guard(&path[..index], budget)?.ok_or(AdmissionError::TypeMismatch)?;
                if definition != declaration.subject() {
                    return Err(AdmissionError::TypeMismatch);
                }
                match payload_at(context, &ty, ordinal)? {
                    CheckedDeclarationPayload::Unit => return Err(AdmissionError::TypeMismatch),
                    CheckedDeclarationPayload::Tuple(fields) if fields.len() == 1 => {
                        ty = context.instantiate_closed_type_at_depth(
                            &fields[0],
                            arguments,
                            width,
                            budget,
                            child_depth,
                        )?;
                    }
                    _ => {
                        budget.charge(child_depth, false)?;
                        packed = Some(ordinal);
                    }
                }
            }
        }
        depth = child_depth;
    }
    if let Some(ordinal) = packed {
        budget.charge(depth, false)?;
        budget.charge(depth, false)?;
        let CanonicalType::Tuple(actual_fields) = actual else {
            return Err(AdmissionError::TypeMismatch);
        };
        let CanonicalType::Nominal { arguments, .. } = &ty else {
            return Err(AdmissionError::TypeMismatch);
        };
        let payload = payload_at(context, &ty, ordinal)?;
        let length = match payload {
            CheckedDeclarationPayload::Tuple(fields) => fields.len(),
            CheckedDeclarationPayload::Record(fields) => fields.len(),
            CheckedDeclarationPayload::Unit => return Err(AdmissionError::TypeMismatch),
        };
        if actual_fields.len() != length {
            return Err(AdmissionError::TypeMismatch);
        }
        let child_depth = depth
            .checked_add(1)
            .ok_or(AdmissionError::Limit(AdmissionLimit::CounterOverflow))?;
        for (index, actual) in actual_fields.iter().enumerate() {
            let template = match payload {
                CheckedDeclarationPayload::Tuple(fields) => &fields[index],
                CheckedDeclarationPayload::Record(fields) => &fields[index].1,
                CheckedDeclarationPayload::Unit => unreachable!(),
            };
            let expected = context.instantiate_closed_type_at_depth(
                template,
                arguments,
                width,
                budget,
                child_depth,
            )?;
            context.compare_closed_types_at_depth(actual, &expected, width, budget, child_depth)?;
        }
        Ok(())
    } else {
        context.compare_closed_types_at_depth(actual, &ty, width, budget, depth)
    }
}

pub(super) fn admit(
    pattern: &PatternShape,
    ty: &CanonicalType,
    context: &CheckedNominalContext,
    target: TargetPointerWidth,
    budget: &mut AdmissionBudget,
) -> Result<(), AdmissionError> {
    let width = u16::from(target.bits());
    let root = context.instantiate_closed_type_at_depth(ty, &[], width, budget, 1)?;
    budget.charge(1, matches!(root, CanonicalType::Nominal { .. }))?;
    let mut frames = vec![Frame {
        pattern: PatternRef::Shape(pattern),
        ty: root,
        next: 0,
        depth: 1,
        fields: BTreeSet::new(),
        packed_variant: None,
    }];
    while let Some(frame) = frames.last_mut() {
        let mut view = frame.pattern.view();
        let declaration = match &frame.ty {
            CanonicalType::Nominal { symbol, .. } => context.declaration(symbol),
            _ => None,
        };
        if frame.next == 0 {
            let valid = match (&view, &frame.ty) {
                (View::Wildcard, _) => true,
                (View::Scalar(expected, valid), CanonicalType::Primitive(actual)) => *valid && expected == actual,
                (View::Usize(literal, valid), CanonicalType::Primitive(PrimitiveType::Usize)) => *valid && *literal == width,
                (View::Tuple(children), CanonicalType::Tuple(types)) => children.len() == types.len(),
                (View::Array(children), CanonicalType::Array { length, .. }) => usize::try_from(*length) == Ok(children.len()),
                (View::Record(definition, children), _) => declaration.is_some_and(|decl| {
                    definition == &decl.subject() && matches!(decl.shape(), CheckedDeclarationShape::Record(fields)
                        if !matches!(children, Children::Values(_)) || children.len() == fields.len())
                }),
                (View::Variant(definition, ordinal, payload), _) => declaration.is_some_and(|decl| {
                    definition == &decl.subject() && matches!(decl.shape(), CheckedDeclarationShape::Enum(variants)
                        if variants.get(*ordinal as usize).is_some_and(|(_, expected)| matches!((expected, payload),
                            (CheckedDeclarationPayload::Unit, None) |
                            (CheckedDeclarationPayload::Tuple(_) | CheckedDeclarationPayload::Record(_), Some(_)))))
                }),
                _ => false,
            };
            if !valid {
                return Err(AdmissionError::TypeMismatch);
            }
            if let View::Variant(_, ordinal, Some(payload)) = view {
                let Some(CheckedDeclarationShape::Enum(variants)) =
                    declaration.map(|decl| decl.shape())
                else {
                    return Err(AdmissionError::TypeMismatch);
                };
                let packed_len = match &variants[ordinal as usize].1 {
                    CheckedDeclarationPayload::Tuple(fields) if fields.len() != 1 => {
                        Some(fields.len())
                    }
                    CheckedDeclarationPayload::Record(fields) => Some(fields.len()),
                    _ => None,
                };
                if let Some(length) = packed_len {
                    let depth = frame
                        .depth
                        .checked_add(1)
                        .ok_or(AdmissionError::Limit(AdmissionLimit::CounterOverflow))?;
                    budget.charge(depth, false)?;
                    view = payload.view();
                    match &view {
                        View::Wildcard => {
                            // The typed value boundary proves the packed shape;
                            // a wildcard intentionally imposes no field tests.
                            frames.pop();
                            continue;
                        }
                        View::Tuple(children) if children.len() == length => {}
                        _ => return Err(AdmissionError::TypeMismatch),
                    }
                    // Retain enum arguments without constructing an eager tuple
                    // type. Each child is substituted only when it is visited.
                    frame.pattern = payload;
                    frame.depth = depth;
                    frame.packed_variant = Some(ordinal);
                }
            }
        }
        let child = match &view {
            View::Tuple(children) | View::Array(children) | View::Record(_, children) => {
                children.get(frame.next)
            }
            View::Variant(_, _, payload) if frame.next == 0 => payload.map(|pattern| (0, pattern)),
            _ => None,
        };
        let Some((ordinal, pattern)) = child else {
            frames.pop();
            continue;
        };
        let depth = frame
            .depth
            .checked_add(1)
            .ok_or(AdmissionError::Limit(AdmissionLimit::CounterOverflow))?;
        let (template, arguments): (&CanonicalType, &[CanonicalType]) = if let Some(variant) =
            frame.packed_variant
        {
            let CanonicalType::Nominal { arguments, .. } = &frame.ty else {
                return Err(AdmissionError::TypeMismatch);
            };
            let Some(CheckedDeclarationShape::Enum(variants)) =
                declaration.map(|decl| decl.shape())
            else {
                return Err(AdmissionError::TypeMismatch);
            };
            let template = match &variants[variant as usize].1 {
                CheckedDeclarationPayload::Tuple(fields) => &fields[ordinal],
                CheckedDeclarationPayload::Record(fields) => &fields[ordinal].1,
                CheckedDeclarationPayload::Unit => return Err(AdmissionError::TypeMismatch),
            };
            (template, arguments)
        } else {
            match (&view, &frame.ty) {
                (View::Tuple(_), CanonicalType::Tuple(types)) => (&types[ordinal], &[]),
                (View::Array(_), CanonicalType::Array { element, .. }) => (element, &[]),
                (View::Record(_, _), CanonicalType::Nominal { arguments, .. }) => {
                    budget.charge(depth, false)?;
                    if !frame.fields.insert(ordinal) {
                        return Err(AdmissionError::TypeMismatch);
                    }
                    let Some(CheckedDeclarationShape::Record(fields)) =
                        declaration.map(|decl| decl.shape())
                    else {
                        return Err(AdmissionError::TypeMismatch);
                    };
                    (
                        &fields.get(ordinal).ok_or(AdmissionError::TypeMismatch)?.1,
                        arguments,
                    )
                }
                (View::Variant(_, variant, _), CanonicalType::Nominal { arguments, .. }) => {
                    let Some(CheckedDeclarationShape::Enum(variants)) =
                        declaration.map(|decl| decl.shape())
                    else {
                        return Err(AdmissionError::TypeMismatch);
                    };
                    let CheckedDeclarationPayload::Tuple(fields) = &variants[*variant as usize].1
                    else {
                        return Err(AdmissionError::TypeMismatch);
                    };
                    (&fields[0], arguments)
                }
                _ => return Err(AdmissionError::TypeMismatch),
            }
        };
        let ty =
            context.instantiate_closed_type_at_depth(template, arguments, width, budget, depth)?;
        budget.charge(depth, matches!(ty, CanonicalType::Nominal { .. }))?;
        frame.next = frame
            .next
            .checked_add(1)
            .ok_or(AdmissionError::Limit(AdmissionLimit::CounterOverflow))?;
        frames.push(Frame {
            pattern,
            ty,
            next: 0,
            depth,
            fields: BTreeSet::new(),
            packed_variant: None,
        });
    }
    Ok(())
}

/// Derive the closed type reached by `path` inside `root` under `pattern`.
pub(super) fn project_type(
    path: &[PatternStep],
    root: &CanonicalType,
    pattern: &PatternShape,
    context: &CheckedNominalContext,
    target: TargetPointerWidth,
    budget: &mut AdmissionBudget,
) -> Result<CanonicalType, AdmissionError> {
    let width = u16::from(target.bits());
    let mut ty = context.instantiate_closed_type(root, &[], width, budget)?;
    let mut packed = None;
    let mut depth = 1_usize;
    for (index, step) in path.iter().enumerate() {
        budget.charge(depth, false)?;
        let child_depth = depth
            .checked_add(1)
            .ok_or(AdmissionError::Limit(AdmissionLimit::CounterOverflow))?;
        match step {
            PatternStep::Tuple(ordinal) => {
                let (template, arguments): (&CanonicalType, &[CanonicalType]) =
                    if let Some(variant) = packed {
                        let CanonicalType::Nominal { arguments, .. } = &ty else {
                            return Err(AdmissionError::TypeMismatch);
                        };
                        let template = match payload_at(context, &ty, variant)? {
                            CheckedDeclarationPayload::Tuple(fields) => {
                                fields.get(*ordinal as usize)
                            }
                            CheckedDeclarationPayload::Record(fields) => {
                                fields.get(*ordinal as usize).map(|(_, ty)| ty)
                            }
                            CheckedDeclarationPayload::Unit => None,
                        }
                        .ok_or(AdmissionError::TypeMismatch)?;
                        (template, arguments)
                    } else {
                        let CanonicalType::Tuple(fields) = &ty else {
                            return Err(AdmissionError::TypeMismatch);
                        };
                        (
                            fields
                                .get(*ordinal as usize)
                                .ok_or(AdmissionError::TypeMismatch)?,
                            &[],
                        )
                    };
                ty = context.instantiate_closed_type_at_depth(
                    template,
                    arguments,
                    width,
                    budget,
                    child_depth,
                )?;
                packed = None;
            }
            PatternStep::Field(ordinal) => {
                if packed.is_some() {
                    return Err(AdmissionError::TypeMismatch);
                }
                let CanonicalType::Nominal { symbol, arguments } = &ty else {
                    return Err(AdmissionError::TypeMismatch);
                };
                let Some(CheckedDeclarationShape::Record(fields)) =
                    context.declaration(symbol).map(|decl| decl.shape())
                else {
                    return Err(AdmissionError::TypeMismatch);
                };
                let (_, template) = fields
                    .get(*ordinal as usize)
                    .ok_or(AdmissionError::TypeMismatch)?;
                ty = context.instantiate_closed_type_at_depth(
                    template,
                    arguments,
                    width,
                    budget,
                    child_depth,
                )?;
            }
            PatternStep::VariantPayload => {
                if packed.is_some() {
                    return Err(AdmissionError::TypeMismatch);
                }
                let CanonicalType::Nominal { symbol, arguments } = &ty else {
                    return Err(AdmissionError::TypeMismatch);
                };
                let declaration = context
                    .declaration(symbol)
                    .ok_or(AdmissionError::TypeMismatch)?;
                let (definition, ordinal) = variant_at(pattern, &path[..index], budget)?
                    .ok_or(AdmissionError::TypeMismatch)?;
                if definition != declaration.subject() {
                    return Err(AdmissionError::TypeMismatch);
                }
                match payload_at(context, &ty, ordinal)? {
                    CheckedDeclarationPayload::Unit => return Err(AdmissionError::TypeMismatch),
                    CheckedDeclarationPayload::Tuple(fields) if fields.len() == 1 => {
                        ty = context.instantiate_closed_type_at_depth(
                            &fields[0],
                            arguments,
                            width,
                            budget,
                            child_depth,
                        )?;
                    }
                    _ => {
                        budget.charge(child_depth, false)?;
                        packed = Some(ordinal);
                    }
                }
            }
        }
        depth = child_depth;
    }
    if let Some(ordinal) = packed {
        let CanonicalType::Nominal { arguments, .. } = &ty else {
            return Err(AdmissionError::TypeMismatch);
        };
        let child_depth = depth
            .checked_add(1)
            .ok_or(AdmissionError::Limit(AdmissionLimit::CounterOverflow))?;
        let templates: Vec<&CanonicalType> = match payload_at(context, &ty, ordinal)? {
            CheckedDeclarationPayload::Tuple(fields) => fields.iter().collect(),
            CheckedDeclarationPayload::Record(fields) => fields.iter().map(|(_, ty)| ty).collect(),
            CheckedDeclarationPayload::Unit => return Err(AdmissionError::TypeMismatch),
        };
        let fields = templates
            .into_iter()
            .map(|template| {
                context.instantiate_closed_type_at_depth(
                    template,
                    arguments,
                    width,
                    budget,
                    child_depth,
                )
            })
            .collect::<Result<Box<[_]>, _>>()?;
        ty = CanonicalType::Tuple(fields);
    }
    Ok(ty)
}
