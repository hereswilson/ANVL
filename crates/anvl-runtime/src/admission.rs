//! Process-local typed values. Untyped payloads are never generic witnesses.

use crate::{IntegerWidth, RuntimeValue, TargetPointerWidth, signed_fits, unsigned_fits};
use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimit, CheckedNominalContext};
use anvl_type::{CanonicalType, CheckedDeclarationPayload, CheckedDeclarationShape, PrimitiveType};
use std::sync::Arc;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OutputValidationError {
    Admission(AdmissionError),
    ContradictoryObservation,
    Reservation,
}

#[derive(Debug)]
pub struct OutputValidationFailure {
    pub observation: crate::SemanticObservation,
    pub reason: OutputValidationError,
}

/// Structural validation only; neither variant asserts execution provenance.
#[derive(Debug)]
pub enum StructurallyValidatedOutput {
    Complete(TypedOutput),
    Stopped(crate::SemanticObservation),
}

#[derive(Debug)]
pub struct TypedOutput {
    // Original slots are retained, with Unit placeholders, for allocation-free
    // consuming recovery. Never expose this incomplete observation publicly.
    observation: crate::SemanticObservation,
    returned: Option<ValidatedValue>,
    inout: Vec<ValidatedValue>,
}

impl TypedOutput {
    pub fn into_parts(self) -> TypedOutputParts {
        let outcome = match self.observation.outcome {
            Some(crate::Outcome::Return(_)) => {
                TypedOutcome::Return(self.returned.expect("private complete return witness"))
            }
            Some(crate::Outcome::Panic(info)) => TypedOutcome::Panic(info),
            Some(crate::Outcome::ResourceAbort(reason)) => TypedOutcome::ResourceAbort(reason),
            None => unreachable!("private complete output invariant"),
        };
        TypedOutputParts {
            outcome,
            inout: self.inout,
            host_events: self.observation.host_events,
            allocation_events: self.observation.allocation_events,
        }
    }
    pub fn returned(&self) -> Option<&ValidatedValue> {
        self.returned.as_ref()
    }
    pub fn inout(&self) -> &[ValidatedValue] {
        &self.inout
    }
    pub fn into_observation(mut self) -> crate::SemanticObservation {
        if let Some(value) = self.returned {
            self.observation.outcome = Some(crate::Outcome::Return(value.payload));
        }
        for (slot, value) in self.observation.inout_outputs.iter_mut().zip(self.inout) {
            *slot = value.payload;
        }
        self.observation
    }
}

#[derive(Debug)]
pub enum TypedOutcome {
    Return(ValidatedValue),
    Panic(crate::PanicInfo),
    ResourceAbort(crate::ResourceAbort),
}

/// Transferring values forfeits raw reconstruction, not outcome/event history.
#[derive(Debug)]
pub struct TypedOutputParts {
    pub outcome: TypedOutcome,
    pub inout: Vec<ValidatedValue>,
    pub host_events: Box<[crate::HostEvent]>,
    pub allocation_events: Box<[crate::AllocationTranscriptEntry]>,
}

impl crate::SemanticObservation {
    /// Validate caller-supplied evidence against a checked entry signature.
    /// This does not authenticate origin, assert external effects, or rerun code.
    #[allow(clippy::result_large_err)]
    pub fn validate_structure(
        mut self,
        context: Arc<CheckedNominalContext>,
        subject: &anvl_semantic::DigestDescriptor,
        target: TargetPointerWidth,
        budget: &mut AdmissionBudget,
    ) -> Result<StructurallyValidatedOutput, OutputValidationFailure> {
        let mut prepare = || -> Result<_, OutputValidationError> {
            if context.target_pointer_width() != u16::from(target.bits()) {
                return Err(OutputValidationError::Admission(
                    AdmissionError::ContextMismatch,
                ));
            }
            let Some(CanonicalType::Function {
                parameters, result, ..
            }) = context.function_type(subject)
            else {
                return Err(OutputValidationError::Admission(
                    AdmissionError::ContextMismatch,
                ));
            };
            if !self.complete {
                return if self.outcome.is_none() && self.limit.is_some() != self.invalid.is_some() {
                    Ok(None)
                } else {
                    Err(OutputValidationError::ContradictoryObservation)
                };
            }
            if self.outcome.is_none() || self.limit.is_some() || self.invalid.is_some() {
                return Err(OutputValidationError::ContradictoryObservation);
            }
            let inout_types = || {
                parameters
                    .iter()
                    .filter(|p| p.mode == anvl_type::ParameterMode::Write)
            };
            if self.inout_outputs.len() != inout_types().count() {
                return Err(OutputValidationError::Admission(
                    AdmissionError::TypeMismatch,
                ));
            }
            if let Some(crate::Outcome::Return(value)) = &self.outcome {
                validate_payload(value, result, &context, target, budget)
                    .map_err(OutputValidationError::Admission)?;
            }
            for (value, parameter) in self.inout_outputs.iter().zip(inout_types()) {
                validate_payload(value, &parameter.ty, &context, target, budget)
                    .map_err(OutputValidationError::Admission)?;
            }
            // Only validated types are copied. All preparation precedes payload
            // transfer; ordinary allocator aborts remain outside recoverable errors.
            let returned =
                matches!(self.outcome, Some(crate::Outcome::Return(_))).then(|| ValidatedValue {
                    payload: RuntimeValue::Unit,
                    root_type: result.as_ref().clone(),
                    context: context.clone(),
                });
            let mut inout = Vec::new();
            inout
                .try_reserve_exact(self.inout_outputs.len())
                .map_err(|_| OutputValidationError::Reservation)?;
            for parameter in inout_types() {
                inout.push(ValidatedValue {
                    payload: RuntimeValue::Unit,
                    root_type: parameter.ty.clone(),
                    context: context.clone(),
                });
            }
            Ok(Some((returned, inout)))
        };
        let prepared = match prepare() {
            Ok(value) => value,
            Err(reason) => {
                return Err(OutputValidationFailure {
                    observation: self,
                    reason,
                });
            }
        };
        let Some((mut returned, mut inout)) = prepared else {
            return Ok(StructurallyValidatedOutput::Stopped(self));
        };
        if let (Some(typed), Some(crate::Outcome::Return(value))) =
            (&mut returned, &mut self.outcome)
        {
            typed.payload = std::mem::replace(value, RuntimeValue::Unit);
        }
        for (typed, value) in inout.iter_mut().zip(self.inout_outputs.iter_mut()) {
            typed.payload = std::mem::replace(value, RuntimeValue::Unit);
        }
        Ok(StructurallyValidatedOutput::Complete(TypedOutput {
            observation: self,
            returned,
            inout,
        }))
    }
}

#[derive(Clone, Debug)]
pub(super) struct InputAdmission {
    context: Arc<CheckedNominalContext>,
    subject: anvl_semantic::DigestDescriptor,
}

impl PartialEq for InputAdmission {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.context, &other.context) && self.subject == other.subject
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TypedInputError {
    Admission(AdmissionError),
    Invalid(crate::InvalidInput),
    Reservation,
}

#[derive(Debug)]
pub struct TypedInputFailure {
    pub arguments: Vec<ValidatedValue>,
    pub reason: TypedInputError,
}

impl crate::MachineInput {
    /// Retain typed arguments on recoverable preparation failure; no replay.
    #[allow(clippy::too_many_arguments)]
    pub fn from_typed_preserving(
        arguments: Vec<ValidatedValue>,
        allocator: impl IntoIterator<Item = crate::AllocationTranscriptEntry>,
        host: impl IntoIterator<Item = crate::HostTranscriptEntry>,
        limits: crate::MachineLimits,
        context: Arc<CheckedNominalContext>,
        subject: &anvl_semantic::DigestDescriptor,
        target: TargetPointerWidth,
        budget: &mut AdmissionBudget,
    ) -> Result<Self, TypedInputFailure> {
        let prepare = || -> Result<Self, TypedInputError> {
            if context.target_pointer_width() != u16::from(target.bits()) {
                return Err(TypedInputError::Admission(AdmissionError::ContextMismatch));
            }
            let Some(CanonicalType::Function { parameters, .. }) = context.function_type(subject)
            else {
                return Err(TypedInputError::Admission(AdmissionError::ContextMismatch));
            };
            if parameters.len() != arguments.len() {
                return Err(TypedInputError::Admission(AdmissionError::TypeMismatch));
            }
            for (value, parameter) in arguments.iter().zip(parameters) {
                value
                    .check_reuse(&context, &parameter.ty, target, budget)
                    .map_err(TypedInputError::Admission)?;
                validate_payload(&value.payload, &value.root_type, &context, target, budget)
                    .map_err(TypedInputError::Admission)?;
            }
            for _ in &arguments {
                budget
                    .charge(1, false)
                    .map_err(TypedInputError::Admission)?;
            }
            for value in &arguments {
                crate::validate_input_value(&value.payload, limits)
                    .map_err(TypedInputError::Invalid)?;
            }
            let mut payloads = Vec::new();
            payloads
                .try_reserve_exact(arguments.len())
                .map_err(|_| TypedInputError::Reservation)?;
            payloads.resize_with(arguments.len(), || RuntimeValue::Unit);
            // Transcript validation may fail, but no typed payload has moved.
            let mut input =
                Self::new(payloads, allocator, host, limits).map_err(TypedInputError::Invalid)?;
            input.admission = Some(Arc::new(InputAdmission {
                context: context.clone(),
                subject: subject.clone(),
            }));
            Ok(input)
        };
        let mut input = match prepare() {
            Ok(input) => input,
            Err(reason) => return Err(TypedInputFailure { arguments, reason }),
        };
        for (slot, value) in input.arguments.iter_mut().zip(arguments) {
            *slot = value.payload;
        }
        Ok(input)
    }
    /// Admit every argument before polling transcripts. Complete types remain
    /// bound through the trusted entry signature, including phantom arguments.
    #[allow(clippy::too_many_arguments)]
    pub fn from_typed(
        arguments: Vec<ValidatedValue>,
        allocator: impl IntoIterator<Item = crate::AllocationTranscriptEntry>,
        host: impl IntoIterator<Item = crate::HostTranscriptEntry>,
        limits: crate::MachineLimits,
        context: Arc<CheckedNominalContext>,
        subject: &anvl_semantic::DigestDescriptor,
        target: TargetPointerWidth,
        budget: &mut AdmissionBudget,
    ) -> Result<Self, TypedInputError> {
        Self::from_typed_preserving(
            arguments, allocator, host, limits, context, subject, target, budget,
        )
        .map_err(|failure| failure.reason)
    }

    /// Shared constant-size boundary check before either interpreter starts.
    /// Untyped input cannot acquire this private proof by attaching metadata.
    pub fn check_admission(
        &self,
        context: &Arc<CheckedNominalContext>,
        subject: &anvl_semantic::DigestDescriptor,
        target: TargetPointerWidth,
    ) -> Result<(), AdmissionError> {
        if context.target_pointer_width() != u16::from(target.bits())
            || !self.admission.as_ref().is_some_and(|proof| {
                Arc::ptr_eq(&proof.context, context) && &proof.subject == subject
            })
        {
            return Err(AdmissionError::ContextMismatch);
        }
        Ok(())
    }
}

impl crate::RuntimeNominalSubjects {
    /// Validate identities used to manufacture fallible allocation observations.
    /// This checks no payload and performs no allocation transcript activity.
    pub fn admit(
        &self,
        context: &CheckedNominalContext,
        target: TargetPointerWidth,
        budget: &mut AdmissionBudget,
    ) -> Result<(), AdmissionError> {
        if context.target_pointer_width() != u16::from(target.bits()) {
            return Err(AdmissionError::ContextMismatch);
        }
        for (name, actual) in [
            ("Result", self.result()),
            ("AllocError", self.alloc_error()),
        ] {
            budget.charge(1, false)?;
            if context.builtin_subject(name) != Some(actual) {
                return Err(AdmissionError::ContextMismatch);
            }
        }
        Ok(())
    }
}

/// Check the complete input vector before the caller starts execution. No
/// payload is stripped, copied or mutated and no host/allocator input is used.
/// All parameters share the caller's budget, in parameter order.
pub fn admit_typed_arguments(
    values: &[ValidatedValue],
    parameters: &[CanonicalType],
    context: &Arc<CheckedNominalContext>,
    target: TargetPointerWidth,
    budget: &mut AdmissionBudget,
) -> Result<(), AdmissionError> {
    admit_parameter_types(values, parameters.iter(), context, target, budget)
}

/// Resolve parameter types from the immutable checked build rather than
/// trusting a caller-supplied signature. Stale or unknown subjects reject.
pub fn admit_function_arguments(
    values: &[ValidatedValue],
    subject: &anvl_semantic::DigestDescriptor,
    context: &Arc<CheckedNominalContext>,
    target: TargetPointerWidth,
    budget: &mut AdmissionBudget,
) -> Result<(), AdmissionError> {
    if context.target_pointer_width() != u16::from(target.bits()) {
        return Err(AdmissionError::ContextMismatch);
    }
    let Some(CanonicalType::Function { parameters, .. }) = context.function_type(subject) else {
        return Err(AdmissionError::ContextMismatch);
    };
    admit_parameter_types(
        values,
        parameters.iter().map(|parameter| &parameter.ty),
        context,
        target,
        budget,
    )
}

fn admit_parameter_types<'a>(
    values: &[ValidatedValue],
    parameters: impl ExactSizeIterator<Item = &'a CanonicalType>,
    context: &Arc<CheckedNominalContext>,
    target: TargetPointerWidth,
    budget: &mut AdmissionBudget,
) -> Result<(), AdmissionError> {
    if context.target_pointer_width() != u16::from(target.bits()) {
        return Err(AdmissionError::ContextMismatch);
    }
    if values.len() != parameters.len() {
        return Err(AdmissionError::TypeMismatch);
    }
    for (value, parameter) in values.iter().zip(parameters) {
        value.check_reuse(context, parameter, target, budget)?;
    }
    Ok(())
}

#[derive(Debug)]
pub struct ValidatedValue {
    payload: RuntimeValue,
    root_type: CanonicalType,
    context: Arc<CheckedNominalContext>,
}

impl ValidatedValue {
    /// Check borrowed untyped host data without cloning its payload. Structural
    /// admissibility only: this neither mints a wrapper nor authenticates I/O.
    pub fn validate_untyped(
        payload: &RuntimeValue,
        root_type: &CanonicalType,
        context: &CheckedNominalContext,
        target: TargetPointerWidth,
        budget: &mut AdmissionBudget,
    ) -> Result<(), AdmissionError> {
        validate_payload(payload, root_type, context, target, budget)
    }

    /// Private stream accounting for a complete read result or the write buffer
    /// argument. Returns the last nonzero byte's exclusive end, or None for
    /// End/Failed. The caller enforces the grant, extent and read zero padding.
    #[doc(hidden)]
    pub fn validate_stream_buffer(
        payload: &RuntimeValue,
        subject: &anvl_semantic::DigestDescriptor,
        context: &CheckedNominalContext,
        target: TargetPointerWidth,
        budget: &mut AdmissionBudget,
    ) -> Result<Option<usize>, AdmissionError> {
        let (
            Some(op),
            Some(CanonicalType::Function {
                parameters, result, ..
            }),
        ) = (
            context.log_stream_operation(subject),
            context.function_type(subject),
        )
        else {
            return Err(AdmissionError::ContextMismatch);
        };
        let (root, depth) = match (op.name(), parameters.as_ref()) {
            ("read_chunk", [_]) => (result.as_ref(), 3),
            ("write_chunk", [_, buffer, _]) => (&buffer.ty, 1),
            _ => return Err(AdmissionError::ContextMismatch),
        };
        let end = walk_payload(payload, root, context, target, budget, Some(depth))?;
        let needs_buffer = op.name() == "write_chunk"
            || matches!(
                payload,
                RuntimeValue::Variant {
                    variant_ordinal: 0,
                    ..
                }
            );
        if needs_buffer != end.is_some() {
            return Err(AdmissionError::TypeMismatch);
        }
        Ok(end)
    }

    /// Establish admissibility as an explicitly requested type, not historical
    /// origin or caller authenticity. This API cannot accept a typed wrapper.
    pub fn from_untyped(
        payload: RuntimeValue,
        root_type: CanonicalType,
        context: Arc<CheckedNominalContext>,
        target: TargetPointerWidth,
        budget: &mut AdmissionBudget,
    ) -> Result<Self, AdmissionError> {
        validate_payload(&payload, &root_type, &context, target, budget)?;
        Ok(Self {
            payload,
            root_type,
            context,
        })
    }

    pub fn payload(&self) -> &RuntimeValue {
        &self.payload
    }
    pub fn root_type(&self) -> &CanonicalType {
        &self.root_type
    }

    /// Reuse retains the original complete type, including phantom arguments.
    pub fn check_reuse(
        &self,
        context: &Arc<CheckedNominalContext>,
        requested: &CanonicalType,
        target: TargetPointerWidth,
        budget: &mut AdmissionBudget,
    ) -> Result<(), AdmissionError> {
        if !Arc::ptr_eq(&self.context, context)
            || context.target_pointer_width() != u16::from(target.bits())
        {
            return Err(AdmissionError::ContextMismatch);
        }
        context.compare_closed_types(&self.root_type, requested, u16::from(target.bits()), budget)
    }
}

struct Frame<'a> {
    value: &'a RuntimeValue,
    ty: CanonicalType,
    depth: usize,
    next: usize,
    packed_variant: Option<u32>,
}

fn validate_payload(
    payload: &RuntimeValue,
    root: &CanonicalType,
    context: &CheckedNominalContext,
    target: TargetPointerWidth,
    budget: &mut AdmissionBudget,
) -> Result<(), AdmissionError> {
    walk_payload(payload, root, context, target, budget, None).map(|_| ())
}

fn walk_payload(
    payload: &RuntimeValue,
    root: &CanonicalType,
    context: &CheckedNominalContext,
    target: TargetPointerWidth,
    budget: &mut AdmissionBudget,
    stream_depth: Option<usize>,
) -> Result<Option<usize>, AdmissionError> {
    let mut buffer_end = None;
    // Checks target before any traversal and charges the complete closed root
    // type before copying it into traversal storage.
    let ty = context.instantiate_closed_type(root, &[], u16::from(target.bits()), budget)?;
    let mut pending = vec![Frame {
        value: payload,
        ty,
        depth: 1,
        next: 0,
        packed_variant: None,
    }];
    while let Some(mut frame) = pending.pop() {
        if frame.next == 0 {
            budget.charge(
                frame.depth,
                matches!(frame.ty, CanonicalType::Nominal { .. }),
            )?;
            check_node(frame.value, &frame.ty, context, target, budget)?;
            // The closed array type and exact length have already been checked.
            // Reuse its u8 type without rebuilding a traversal frame for each byte.
            if let (RuntimeValue::Array(values), CanonicalType::Array { element, length }) =
                (frame.value, &frame.ty)
                && !values.is_empty()
                && matches!(
                    element.as_ref(),
                    CanonicalType::Primitive(PrimitiveType::U8)
                )
            {
                let depth = frame
                    .depth
                    .checked_add(1)
                    .ok_or(AdmissionError::Limit(AdmissionLimit::CounterOverflow))?;
                if let Some(expected) = stream_depth {
                    if frame.depth != expected || *length != 4096 || buffer_end.is_some() {
                        return Err(AdmissionError::TypeMismatch);
                    }
                    buffer_end = Some(0);
                }
                for (index, value) in values.iter().enumerate() {
                    if stream_depth.is_none() {
                        budget.charge(depth, false)?; // Closed primitive type.
                    }
                    budget.charge(depth, false)?; // Value, before inspecting it.
                    check_node(value, element, context, target, budget)?;
                    if let Some(end) = &mut buffer_end
                        && matches!(value, RuntimeValue::Unsigned { value: 1.., .. })
                    {
                        *end = index + 1;
                    }
                }
                continue;
            }
            if let (
                RuntimeValue::Variant {
                    variant_ordinal,
                    payload: Some(value),
                    ..
                },
                CanonicalType::Nominal { symbol, .. },
            ) = (frame.value, &frame.ty)
            {
                let payload = variant_payload(context, symbol, *variant_ordinal)?;
                let packed_len = match payload {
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
                    let RuntimeValue::Tuple(values) = value.as_ref() else {
                        return Err(AdmissionError::TypeMismatch);
                    };
                    if values.len() != length {
                        return Err(AdmissionError::TypeMismatch);
                    }
                    // Reuse the enclosing enum type/arguments. No eager tuple
                    // type or cloned/substituted field list is constructed.
                    frame.value = value;
                    frame.depth = depth;
                    frame.packed_variant = Some(*variant_ordinal);
                }
            }
        }
        let child = if let Some(ordinal) = frame.packed_variant {
            let (RuntimeValue::Tuple(values), CanonicalType::Nominal { symbol, arguments }) =
                (frame.value, &frame.ty)
            else {
                return Err(AdmissionError::TypeMismatch);
            };
            match values.get(frame.next) {
                Some(value) => {
                    let template = match variant_payload(context, symbol, ordinal)? {
                        CheckedDeclarationPayload::Tuple(fields) => &fields[frame.next],
                        CheckedDeclarationPayload::Record(fields) => &fields[frame.next].1,
                        CheckedDeclarationPayload::Unit => {
                            return Err(AdmissionError::TypeMismatch);
                        }
                    };
                    Some((value, template, arguments.as_ref()))
                }
                None => None,
            }
        } else {
            match (frame.value, &frame.ty) {
                (RuntimeValue::Tuple(values), CanonicalType::Tuple(types)) => values
                    .get(frame.next)
                    .map(|value| (value, &types[frame.next], &[][..])),
                (RuntimeValue::Array(values), CanonicalType::Array { element, .. }) => values
                    .get(frame.next)
                    .map(|value| (value, element.as_ref(), &[][..])),
                (
                    RuntimeValue::LogicalBox { value, .. },
                    CanonicalType::Nominal { arguments, .. },
                ) => (frame.next == 0).then_some((value.as_ref(), &arguments[0], &[][..])),
                (
                    RuntimeValue::Record { fields, .. },
                    CanonicalType::Nominal { symbol, arguments },
                ) => {
                    let declaration = context
                        .declaration(symbol)
                        .ok_or(AdmissionError::TypeMismatch)?;
                    let CheckedDeclarationShape::Record(types) = declaration.shape() else {
                        return Err(AdmissionError::TypeMismatch);
                    };
                    fields
                        .get(frame.next)
                        .map(|value| (value, &types[frame.next].1, arguments.as_ref()))
                }
                (
                    RuntimeValue::Variant {
                        variant_ordinal,
                        payload: Some(value),
                        ..
                    },
                    CanonicalType::Nominal { symbol, arguments },
                ) if frame.next == 0 => {
                    let CheckedDeclarationPayload::Tuple(types) =
                        variant_payload(context, symbol, *variant_ordinal)?
                    else {
                        return Err(AdmissionError::TypeMismatch);
                    };
                    Some((value.as_ref(), &types[0], arguments.as_ref()))
                }
                _ => None,
            }
        };
        if let Some((value, template, arguments)) = child {
            let depth = frame
                .depth
                .checked_add(1)
                .ok_or(AdmissionError::Limit(AdmissionLimit::CounterOverflow))?;
            let ty = context.instantiate_closed_type_at_depth(
                template,
                arguments,
                u16::from(target.bits()),
                budget,
                depth,
            )?;
            frame.next = frame
                .next
                .checked_add(1)
                .ok_or(AdmissionError::Limit(AdmissionLimit::CounterOverflow))?;
            pending.push(frame);
            pending.push(Frame {
                value,
                ty,
                depth,
                next: 0,
                packed_variant: None,
            });
        }
    }
    Ok(buffer_end)
}

fn check_node(
    value: &RuntimeValue,
    ty: &CanonicalType,
    context: &CheckedNominalContext,
    target: TargetPointerWidth,
    budget: &mut AdmissionBudget,
) -> Result<(), AdmissionError> {
    if let RuntimeValue::Function { signature, .. } = value {
        context.validate_closed_type(signature, u16::from(target.bits()), budget)?;
    }
    let valid = match (value, ty) {
        (
            RuntimeValue::Function {
                definition,
                signature,
                target: actual,
            },
            CanonicalType::Function { .. },
        ) => {
            *actual == target
                && signature.as_ref() == ty
                && context
                    .function_type(definition)
                    .is_some_and(|actual| crate::function_signatures_compatible(actual, signature))
        }
        (RuntimeValue::Unit, CanonicalType::Primitive(PrimitiveType::Unit))
        | (RuntimeValue::Bool(_), CanonicalType::Primitive(PrimitiveType::Bool))
        | (RuntimeValue::Character(_), CanonicalType::Primitive(PrimitiveType::Char))
        | (RuntimeValue::Float32(_), CanonicalType::Primitive(PrimitiveType::F32))
        | (RuntimeValue::Float64(_), CanonicalType::Primitive(PrimitiveType::F64))
        | (RuntimeValue::Text(_), CanonicalType::Primitive(PrimitiveType::Text)) => true,
        (RuntimeValue::Signed { width, value }, CanonicalType::Primitive(primitive)) => {
            signed_fits(*width, *value)
                && matches!(
                    (width, primitive),
                    (IntegerWidth::W8, PrimitiveType::I8)
                        | (IntegerWidth::W16, PrimitiveType::I16)
                        | (IntegerWidth::W32, PrimitiveType::I32)
                        | (IntegerWidth::W64, PrimitiveType::I64)
                        | (IntegerWidth::W128, PrimitiveType::I128)
                )
        }
        (RuntimeValue::Unsigned { width, value }, CanonicalType::Primitive(primitive)) => {
            unsigned_fits(*width, *value)
                && match (width, primitive) {
                    (IntegerWidth::W8, PrimitiveType::U8)
                    | (IntegerWidth::W16, PrimitiveType::U16)
                    | (IntegerWidth::W32, PrimitiveType::U32)
                    | (IntegerWidth::W64, PrimitiveType::U64)
                    | (IntegerWidth::W128, PrimitiveType::U128) => true,
                    (IntegerWidth::Pointer32, PrimitiveType::Usize) => {
                        target == TargetPointerWidth::W32
                    }
                    (IntegerWidth::Pointer64, PrimitiveType::Usize) => {
                        target == TargetPointerWidth::W64
                    }
                    _ => false,
                }
        }
        (RuntimeValue::Tuple(values), CanonicalType::Tuple(types)) => values.len() == types.len(),
        (RuntimeValue::Array(values), CanonicalType::Array { length, .. }) => {
            u64::try_from(values.len()).ok() == Some(*length)
        }
        (
            RuntimeValue::Record { definition, fields },
            CanonicalType::Nominal { symbol, arguments },
        ) => {
            let declaration = context
                .declaration(symbol)
                .ok_or(AdmissionError::TypeMismatch)?;
            definition == declaration.subject()
                && usize::try_from(declaration.generic_arity()).ok() == Some(arguments.len())
                && matches!(declaration.shape(), CheckedDeclarationShape::Record(types) if fields.len() == types.len())
        }
        (RuntimeValue::LogicalBox { .. }, CanonicalType::Nominal { symbol, arguments }) => {
            arguments.len() == 1 && context.is_builtin_box(symbol)
        }
        (
            RuntimeValue::Variant {
                definition,
                variant_ordinal,
                payload,
            },
            CanonicalType::Nominal { symbol, arguments },
        ) => {
            let declaration = context
                .declaration(symbol)
                .ok_or(AdmissionError::TypeMismatch)?;
            definition == declaration.subject()
                && usize::try_from(declaration.generic_arity()).ok() == Some(arguments.len())
                && matches!(
                    (variant_payload(context, symbol, *variant_ordinal)?, payload),
                    (CheckedDeclarationPayload::Unit, None)
                        | (
                            CheckedDeclarationPayload::Tuple(_)
                                | CheckedDeclarationPayload::Record(_),
                            Some(_),
                        )
                )
        }
        // No runtime-kind fallback. Packed containers are charged and checked
        // by the walker before it descends into declaration-ordered fields.
        _ => false,
    };
    if valid {
        Ok(())
    } else {
        Err(AdmissionError::TypeMismatch)
    }
}

fn variant_payload<'a>(
    context: &'a CheckedNominalContext,
    symbol: &str,
    ordinal: u32,
) -> Result<&'a CheckedDeclarationPayload, AdmissionError> {
    let declaration = context
        .declaration(symbol)
        .ok_or(AdmissionError::TypeMismatch)?;
    let CheckedDeclarationShape::Enum(variants) = declaration.shape() else {
        return Err(AdmissionError::TypeMismatch);
    };
    variants
        .get(usize::try_from(ordinal).map_err(|_| AdmissionError::TypeMismatch)?)
        .map(|(_, payload)| payload)
        .ok_or(AdmissionError::TypeMismatch)
}
