#![forbid(unsafe_code)]

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;
use std::{error::Error, fmt};

use anvl_diagnostic::{
    Completeness as DiagnosticCompleteness, DiagnosticDraft, DiagnosticError, Fact, FactKind,
    FactValue, Message as DiagnosticMessage, Phase as DiagnosticPhase,
    Severity as DiagnosticSeverity,
};
use anvl_resolve::{
    DeclarationKind, LogStreamOperation, ModuleInput, ResolvedGraph, ResolvedModule,
    TrustedLogStream, normalize_identifier,
};
use anvl_spec::{
    CONST_MAX_CAUSAL_PATH_ENTRIES, CONST_MAX_DEPENDENCY_EDGES, CONST_MAX_EXPRESSION_DEPTH,
    CONST_MAX_MATERIALIZED_VALUE_NODES, CONST_MAX_OPERATION_STEPS, CONST_TARGET_POINTER_WIDTHS,
    DIAGNOSTICS, EvaluationMode, FAILURE_MODES, FailureMode, OPERATORS, OperandConstraint,
    OperatorBinding, PATTERN_MAX_DEPTH, PATTERN_MAX_LIVE_MATRIX_CELLS,
    PATTERN_MAX_SPECIALIZATION_STEPS, PATTERN_MAX_WITNESS_NODES, PATTERN_MAX_WITNESSES_PER_MATCH,
    PRELUDE_FUNCTIONS, PRELUDE_INTEGER_CONSTANTS, PRELUDE_NOMINAL_TYPES, PreludeNominalKind,
    PreludeVariantShape, ResultConstraint, SyntaxKind, TYPE_FAMILIES, TokenKind, TypeFamily,
};
use anvl_syntax::{
    LeafKind, LexLimits, LexicalKind, NodeKind, NormalizedValue, SourceText,
    SyntaxElementView as SyntaxElement, SyntaxNodeView as SyntaxNode, lex,
};
use sha2::{Digest, Sha256};

mod expression_id;
pub mod parallel;
mod parallel_bodies;
pub use parallel_bodies::{BodyCache, BodyStats};
#[cfg(test)]
mod parallel_bodies_tests;
use expression_id::{ExpressionLabel, ExpressionModules};
pub use expression_id::{ExpressionSubject, SourceExpressionId, source_expression_id};
mod const_eval;
mod conversion;
mod numeric_conversion;
pub use conversion::{CheckedConversion, result_type as conversion_result_type};
pub use numeric_conversion::{
    ConversionPolicy, ConversionResult, NumericValue, conversion_can_fail, conversion_is_valid,
    convert_numeric,
};
#[cfg(test)]
mod body_parallel_bench;
mod effects;
mod instantiation;
pub use instantiation::CheckedFunctionUse;
mod mistake;
pub use mistake::{TypeMistake, UnknownName};
mod ownership;
mod pattern;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum PrimitiveType {
    Unit,
    Bool,
    I8,
    I16,
    I32,
    I64,
    I128,
    U8,
    U16,
    U32,
    U64,
    U128,
    Usize,
    F32,
    F64,
    Char,
    Text,
    Never,
}

impl PrimitiveType {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "unit" => Self::Unit,
            "bool" => Self::Bool,
            "i8" => Self::I8,
            "i16" => Self::I16,
            "i32" => Self::I32,
            "i64" => Self::I64,
            "i128" => Self::I128,
            "u8" => Self::U8,
            "u16" => Self::U16,
            "u32" => Self::U32,
            "u64" => Self::U64,
            "u128" => Self::U128,
            "usize" => Self::Usize,
            "f32" => Self::F32,
            "f64" => Self::F64,
            "char" => Self::Char,
            "text" => Self::Text,
            "never" => Self::Never,
            _ => return None,
        })
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unit => "unit",
            Self::Bool => "bool",
            Self::I8 => "i8",
            Self::I16 => "i16",
            Self::I32 => "i32",
            Self::I64 => "i64",
            Self::I128 => "i128",
            Self::U8 => "u8",
            Self::U16 => "u16",
            Self::U32 => "u32",
            Self::U64 => "u64",
            Self::U128 => "u128",
            Self::Usize => "usize",
            Self::F32 => "f32",
            Self::F64 => "f64",
            Self::Char => "char",
            Self::Text => "text",
            Self::Never => "never",
        }
    }

    fn is_numeric(self) -> bool {
        matches!(
            self,
            Self::I8
                | Self::I16
                | Self::I32
                | Self::I64
                | Self::I128
                | Self::U8
                | Self::U16
                | Self::U32
                | Self::U64
                | Self::U128
                | Self::Usize
                | Self::F32
                | Self::F64
        )
    }

    fn accepts_decimal_integer(self, value: u128) -> bool {
        match self {
            Self::U8 => value <= u8::MAX.into(),
            Self::U16 => value <= u16::MAX.into(),
            Self::U32 => value <= u32::MAX.into(),
            Self::U64 => value <= u64::MAX.into(),
            Self::U128 | Self::Usize => true,
            Self::I8 => value <= i8::MAX as u128,
            Self::I16 => value <= i16::MAX as u128,
            Self::I32 => value <= i32::MAX as u128,
            Self::I64 => value <= i64::MAX as u128,
            Self::I128 => value <= i128::MAX as u128,
            Self::F32 => exactly_representable_binary_integer(value, 24),
            Self::F64 => exactly_representable_binary_integer(value, 53),
            _ => false,
        }
    }
}

fn exactly_representable_binary_integer(value: u128, precision: u32) -> bool {
    if value == 0 {
        return true;
    }
    let significant_bits = u128::BITS - value.leading_zeros();
    significant_bits <= precision || value.trailing_zeros() >= significant_bits - precision
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ParameterMode {
    Read,
    Write,
    Take,
}

impl ParameterMode {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Write => "write",
            Self::Take => "take",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum Effect {
    Alloc,
    Io,
    Panic,
}

impl Effect {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Alloc => "alloc",
            Self::Io => "io",
            Self::Panic => "panic",
        }
    }
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct FunctionParameter {
    pub mode: ParameterMode,
    pub ty: CanonicalType,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum CanonicalType {
    Primitive(PrimitiveType),
    Nominal {
        symbol: Box<str>,
        arguments: Box<[CanonicalType]>,
    },
    Tuple(Box<[CanonicalType]>),
    Array {
        element: Box<CanonicalType>,
        length: u64,
    },
    Function {
        parameters: Box<[FunctionParameter]>,
        result: Box<CanonicalType>,
        effects: Box<[Effect]>,
    },
    Parameter {
        ordinal: u32,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TypeLimit {
    TypeDepth,
    TypeParts,
    Operations,
    InferenceVariables,
    Evidence,
    Diagnostics,
    ExplanationOperations,
    ResponseBytes,
}

impl TypeLimit {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TypeDepth => "type_depth",
            Self::TypeParts => "type_parts",
            Self::Operations => "operations",
            Self::InferenceVariables => "inference_variables",
            Self::Evidence => "evidence",
            Self::Diagnostics => "diagnostics",
            Self::ExplanationOperations => "explanation_operations",
            Self::ResponseBytes => "response_bytes",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TypeError {
    BodyCacheMismatch,
    InvalidLimits,
    InvalidConstConfiguration,
    InvalidPatternConfiguration,
    InvalidGeneric,
    InvalidCanonicalType,
    LimitExceeded(TypeLimit),
    RejectedInput,
}

impl fmt::Display for TypeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BodyCacheMismatch => {
                formatter.write_str("cached body disagrees with fresh check")
            }
            Self::LimitExceeded(limit) => write!(formatter, "limit_exceeded:{}", limit.as_str()),
            Self::InvalidLimits => formatter.write_str("invalid_limits"),
            Self::InvalidConstConfiguration => formatter.write_str("invalid_const_configuration"),
            Self::InvalidPatternConfiguration => {
                formatter.write_str("invalid_pattern_configuration")
            }
            Self::InvalidGeneric => formatter.write_str("invalid_generic"),
            Self::InvalidCanonicalType => formatter.write_str("invalid_canonical_type"),
            Self::RejectedInput => formatter.write_str("rejected_input"),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum PatternLimit {
    PatternDepth,
    SpecializationSteps,
    LiveMatrixCells,
    WitnessNodes,
}

impl PatternLimit {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::PatternDepth => "pattern_depth",
            Self::SpecializationSteps => "specialization_steps",
            Self::LiveMatrixCells => "live_matrix_cells",
            Self::WitnessNodes => "witness_nodes",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PatternConfig {
    max_pattern_depth: usize,
    max_specialization_steps: usize,
    max_live_matrix_cells: usize,
    max_witness_nodes: usize,
    max_witnesses_per_match: usize,
}

impl PatternConfig {
    pub const fn core0() -> Self {
        Self {
            max_pattern_depth: PATTERN_MAX_DEPTH,
            max_specialization_steps: PATTERN_MAX_SPECIALIZATION_STEPS,
            max_live_matrix_cells: PATTERN_MAX_LIVE_MATRIX_CELLS,
            max_witness_nodes: PATTERN_MAX_WITNESS_NODES,
            max_witnesses_per_match: PATTERN_MAX_WITNESSES_PER_MATCH,
        }
    }

    pub fn new(
        max_pattern_depth: usize,
        max_specialization_steps: usize,
        max_live_matrix_cells: usize,
        max_witness_nodes: usize,
        max_witnesses_per_match: usize,
    ) -> Result<Self, TypeError> {
        if max_pattern_depth == 0
            || max_specialization_steps == 0
            || max_live_matrix_cells == 0
            || max_witness_nodes == 0
            || max_witnesses_per_match != 1
        {
            return Err(TypeError::InvalidPatternConfiguration);
        }
        Ok(Self {
            max_pattern_depth,
            max_specialization_steps,
            max_live_matrix_cells,
            max_witness_nodes,
            max_witnesses_per_match,
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ConstLimit {
    OperationSteps,
    DependencyEdges,
    ExpressionDepth,
    MaterializedValueNodes,
    CausalPathEntries,
}

impl ConstLimit {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::OperationSteps => "operation_steps",
            Self::DependencyEdges => "dependency_edges",
            Self::ExpressionDepth => "expression_depth",
            Self::MaterializedValueNodes => "materialized_value_nodes",
            Self::CausalPathEntries => "causal_path_entries",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ConstConfig {
    pointer_width: u16,
    max_operation_steps: usize,
    max_dependency_edges: usize,
    max_expression_depth: usize,
    max_materialized_value_nodes: usize,
    max_causal_path_entries: usize,
}

impl ConstConfig {
    pub fn core0(pointer_width: u16) -> Result<Self, TypeError> {
        Self::new(
            pointer_width,
            CONST_MAX_OPERATION_STEPS,
            CONST_MAX_DEPENDENCY_EDGES,
            CONST_MAX_EXPRESSION_DEPTH,
            CONST_MAX_MATERIALIZED_VALUE_NODES,
            CONST_MAX_CAUSAL_PATH_ENTRIES,
        )
    }

    pub fn new(
        pointer_width: u16,
        max_operation_steps: usize,
        max_dependency_edges: usize,
        max_expression_depth: usize,
        max_materialized_value_nodes: usize,
        max_causal_path_entries: usize,
    ) -> Result<Self, TypeError> {
        if !CONST_TARGET_POINTER_WIDTHS.contains(&pointer_width) {
            return Err(TypeError::InvalidConstConfiguration);
        }
        Ok(Self {
            pointer_width,
            max_operation_steps,
            max_dependency_edges,
            max_expression_depth,
            max_materialized_value_nodes,
            max_causal_path_entries,
        })
    }

    pub const fn pointer_width(self) -> u16 {
        self.pointer_width
    }
}

impl Error for TypeError {}

/// `_` in the type of a variable: a part that the value decides. It is only in a type that an
/// expression is asked for, never in the type that an expression has.
const OPEN: CanonicalType = CanonicalType::Parameter {
    ordinal: OPEN_ORDINAL,
};
const OPEN_ORDINAL: u32 = u32::MAX;

impl CanonicalType {
    /// Whether a part of this type is left open.
    pub fn is_open(&self) -> bool {
        match self {
            Self::Parameter { .. } => *self == OPEN,
            Self::Primitive(_) => false,
            Self::Nominal { arguments, .. } | Self::Tuple(arguments) => {
                arguments.iter().any(Self::is_open)
            }
            Self::Array { element, .. } => element.is_open(),
            Self::Function {
                parameters, result, ..
            } => result.is_open() || parameters.iter().any(|own| own.ty.is_open()),
        }
    }

    /// Whether this is the type that `expected` asks for, in every part that is not left open.
    fn answers(&self, expected: &Self) -> bool {
        let all = |ours: &[Self], theirs: &[Self]| {
            ours.len() == theirs.len()
                && std::iter::zip(ours, theirs).all(|(own, other)| own.answers(other))
        };
        match (self, expected) {
            (_, other) if *other == OPEN => true,
            (
                Self::Nominal { symbol, arguments },
                Self::Nominal {
                    symbol: other,
                    arguments: theirs,
                },
            ) => symbol == other && all(arguments, theirs),
            (Self::Tuple(ours), Self::Tuple(theirs)) => all(ours, theirs),
            (
                Self::Array { element, length },
                Self::Array {
                    element: other,
                    length: size,
                },
            ) => length == size && element.answers(other),
            (
                Self::Function {
                    parameters,
                    result,
                    effects,
                },
                Self::Function {
                    parameters: theirs,
                    result: other,
                    effects: allowed,
                },
            ) => {
                effects == allowed
                    && parameters.len() == theirs.len()
                    && std::iter::zip(parameters, theirs)
                        .all(|(own, other)| own.mode == other.mode && own.ty.answers(&other.ty))
                    && result.answers(other)
            }
            _ => self == expected,
        }
    }

    pub fn canonical_bytes(&self, max_depth: usize) -> Result<Vec<u8>, TypeError> {
        if max_depth == 0 {
            return Err(TypeError::LimitExceeded(TypeLimit::TypeDepth));
        }
        let mut output = String::new();
        self.write_canonical(&mut output, 1, max_depth)?;
        Ok(output.into_bytes())
    }

    pub fn type_hash(&self, max_depth: usize) -> Result<String, TypeError> {
        let bytes = self.canonical_bytes(max_depth)?;
        let mut digest = Sha256::new();
        digest.update(b"anvl:type:1");
        digest.update([0]);
        digest.update(bytes);
        Ok(sha256_text(digest.finalize().as_ref()))
    }

    /// Whether this type has at most `left` parts, counting every occurrence.
    /// `parameter` counts what replaces a type parameter.
    fn fits(&self, left: &mut usize, parameter: &dyn Fn(u32, &mut usize) -> bool) -> bool {
        let Some(rest) = left.checked_sub(1) else {
            return false;
        };
        *left = rest;
        match self {
            Self::Primitive(_) => true,
            Self::Parameter { ordinal } => parameter(*ordinal, left),
            Self::Nominal { arguments, .. } | Self::Tuple(arguments) => {
                arguments.iter().all(|ty| ty.fits(left, parameter))
            }
            Self::Array { element, .. } => element.fits(left, parameter),
            Self::Function {
                parameters, result, ..
            } => {
                parameters.iter().all(|own| own.ty.fits(left, parameter))
                    && result.fits(left, parameter)
            }
        }
    }

    fn write_canonical(
        &self,
        output: &mut String,
        depth: usize,
        max_depth: usize,
    ) -> Result<(), TypeError> {
        if depth > max_depth {
            return Err(TypeError::LimitExceeded(TypeLimit::TypeDepth));
        }
        match self {
            Self::Primitive(primitive) => {
                output.push_str("[\"primitive\",\"");
                output.push_str(primitive.as_str());
                output.push_str("\"]");
            }
            Self::Nominal { symbol, arguments } => {
                if !valid_symbol(symbol) {
                    return Err(TypeError::InvalidCanonicalType);
                }
                output.push_str("[\"nominal\",");
                write_json_string(output, symbol);
                output.push_str(",[");
                write_types(arguments, output, depth + 1, max_depth)?;
                output.push_str("]]");
            }
            Self::Tuple(elements) => {
                output.push_str("[\"tuple\",[");
                write_types(elements, output, depth + 1, max_depth)?;
                output.push_str("]]");
            }
            Self::Array { element, length } => {
                output.push_str("[\"array\",");
                element.write_canonical(output, depth + 1, max_depth)?;
                output.push_str(",\"");
                output.push_str(&length.to_string());
                output.push_str("\"]");
            }
            Self::Function {
                parameters,
                result,
                effects,
            } => {
                output.push_str("[\"function\",[");
                for (index, parameter) in parameters.iter().enumerate() {
                    if index != 0 {
                        output.push(',');
                    }
                    output.push_str("[\"");
                    output.push_str(parameter.mode.as_str());
                    output.push_str("\",");
                    parameter.ty.write_canonical(output, depth + 1, max_depth)?;
                    output.push(']');
                }
                output.push_str("],");
                result.write_canonical(output, depth + 1, max_depth)?;
                output.push_str(",[");
                let normalized = [Effect::Alloc, Effect::Io, Effect::Panic]
                    .into_iter()
                    .filter(|effect| effects.contains(effect));
                for (index, effect) in normalized.enumerate() {
                    if index != 0 {
                        output.push(',');
                    }
                    output.push('"');
                    output.push_str(effect.as_str());
                    output.push('"');
                }
                output.push_str("]]");
            }
            Self::Parameter { ordinal } => {
                output.push_str("[\"parameter\",\"");
                output.push_str(&ordinal.to_string());
                output.push_str("\"]");
            }
        }
        Ok(())
    }
}

fn valid_symbol(symbol: &str) -> bool {
    symbol.strip_prefix("s:sha256:").is_some_and(|digest| {
        digest.len() == 64
            && digest
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    })
}

fn write_types(
    types: &[CanonicalType],
    output: &mut String,
    depth: usize,
    max_depth: usize,
) -> Result<(), TypeError> {
    for (index, ty) in types.iter().enumerate() {
        if index != 0 {
            output.push(',');
        }
        ty.write_canonical(output, depth, max_depth)?;
    }
    Ok(())
}

fn write_json_string(output: &mut String, value: &str) {
    output.push('"');
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\u{08}' => output.push_str("\\b"),
            '\u{0c}' => output.push_str("\\f"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            character if character <= '\u{1f}' => {
                output.push_str(&format!("\\u{:04x}", character as u32));
            }
            character => output.push(character),
        }
    }
    output.push('"');
}

/// The most parts one type may have. Each line of `let b = (a, a);` doubles a
/// type, so without a limit a short program can ask for more than any memory.
pub const MAX_TYPE_PARTS: usize = 65_536;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TypeLimits {
    max_type_depth: usize,
    max_operations: usize,
    max_inference_variables: usize,
    max_evidence: usize,
    max_diagnostics: usize,
    max_explanation_operations: usize,
    max_response_bytes: usize,
}

impl TypeLimits {
    pub fn new(
        max_type_depth: usize,
        max_operations: usize,
        max_inference_variables: usize,
        max_evidence: usize,
        max_diagnostics: usize,
        max_explanation_operations: usize,
        max_response_bytes: usize,
    ) -> Result<Self, TypeError> {
        if [
            max_type_depth,
            max_operations,
            max_inference_variables,
            max_evidence,
            max_diagnostics,
            max_explanation_operations,
            max_response_bytes,
        ]
        .contains(&0)
        {
            return Err(TypeError::InvalidLimits);
        }
        Ok(Self {
            max_type_depth,
            max_operations,
            max_inference_variables,
            max_evidence,
            max_diagnostics,
            max_explanation_operations,
            max_response_bytes,
        })
    }

    pub const fn max_type_depth(self) -> usize {
        self.max_type_depth
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CheckMode {
    Build,
    Analysis,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct DiagnosticToken(u64);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ErrorType(DiagnosticToken);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ConstantLimitFact {
    resource: ConstLimit,
    limit: usize,
    attempted: usize,
}

impl ConstantLimitFact {
    pub const fn resource(self) -> ConstLimit {
        self.resource
    }

    pub const fn limit(self) -> usize {
        self.limit
    }

    pub const fn attempted(self) -> usize {
        self.attempted
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PatternLimitFact {
    resource: PatternLimit,
    limit: usize,
    attempted: usize,
}

impl PatternLimitFact {
    pub const fn resource(self) -> PatternLimit {
        self.resource
    }

    pub const fn limit(self) -> usize {
        self.limit
    }

    pub const fn attempted(self) -> usize {
        self.attempted
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum ConstantDiagnosticDetail {
    Cycle {
        path: Box<[Box<str>]>,
        truncated: bool,
    },
    Failure(Box<str>),
    Limit(ConstantLimitFact),
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum PatternDiagnosticDetail {
    Witness(Box<str>),
    Arm(Box<str>),
    Limit(PatternLimitFact),
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct EffectDiagnosticDetail {
    excess: Box<[Effect]>,
    causal_path: Box<[Box<str>]>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AccessConflictFact {
    prior_mode: &'static str,
    prior_expression: Box<str>,
    prior_place: Box<str>,
    later_mode: &'static str,
    later_place: Box<str>,
}

impl AccessConflictFact {
    pub const fn prior_mode(&self) -> &'static str {
        self.prior_mode
    }

    pub fn prior_expression(&self) -> &str {
        &self.prior_expression
    }

    pub fn prior_place(&self) -> &str {
        &self.prior_place
    }

    pub const fn later_mode(&self) -> &'static str {
        self.later_mode
    }

    pub fn later_place(&self) -> &str {
        &self.later_place
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TypeDiagnostic {
    code: &'static str,
    expression: Box<str>,
    suggested_name: Option<Box<str>>,
    expected: Option<CanonicalType>,
    actual: Option<CanonicalType>,
    complete: bool,
    declaration: Option<Box<str>>,
    parameter_ordinal: Option<u32>,
    causes: Box<[ErrorType]>,
    poison: Option<ErrorType>,
    constant_detail: Option<ConstantDiagnosticDetail>,
    pattern_detail: Option<PatternDiagnosticDetail>,
    access_conflict: Option<AccessConflictFact>,
    reason: Option<&'static str>,
    mistake: Option<TypeMistake>,
    effect_detail: Option<EffectDiagnosticDetail>,
}

impl TypeDiagnostic {
    pub const fn mistake(&self) -> Option<&TypeMistake> {
        self.mistake.as_ref()
    }

    pub const fn code(&self) -> &'static str {
        self.code
    }

    pub fn expression(&self) -> &str {
        &self.expression
    }

    pub fn suggested_name(&self) -> Option<&str> {
        self.suggested_name.as_deref()
    }

    pub const fn expected(&self) -> Option<&CanonicalType> {
        self.expected.as_ref()
    }

    pub const fn actual(&self) -> Option<&CanonicalType> {
        self.actual.as_ref()
    }

    pub const fn complete(&self) -> bool {
        self.complete
    }

    pub fn declaration(&self) -> Option<&str> {
        self.declaration.as_deref()
    }

    pub const fn parameter_ordinal(&self) -> Option<u32> {
        self.parameter_ordinal
    }

    pub const fn cause_count(&self) -> usize {
        self.causes.len()
    }

    pub const fn poison(&self) -> Option<ErrorType> {
        self.poison
    }

    pub fn causal_path(&self) -> Option<&[Box<str>]> {
        match &self.constant_detail {
            Some(ConstantDiagnosticDetail::Cycle { path, .. }) => Some(path),
            _ => None,
        }
    }

    pub fn causal_path_truncated(&self) -> bool {
        matches!(
            &self.constant_detail,
            Some(ConstantDiagnosticDetail::Cycle {
                truncated: true,
                ..
            })
        )
    }

    pub fn constant_failure(&self) -> Option<&str> {
        match &self.constant_detail {
            Some(ConstantDiagnosticDetail::Failure(reason)) => Some(reason),
            _ => None,
        }
    }

    pub fn constant_limit(&self) -> Option<ConstantLimitFact> {
        match &self.constant_detail {
            Some(ConstantDiagnosticDetail::Limit(fact)) => Some(*fact),
            _ => None,
        }
    }

    pub fn pattern_witness(&self) -> Option<&str> {
        match &self.pattern_detail {
            Some(PatternDiagnosticDetail::Witness(witness)) => Some(witness),
            _ => None,
        }
    }

    pub fn pattern_arm(&self) -> Option<&str> {
        match &self.pattern_detail {
            Some(PatternDiagnosticDetail::Arm(arm)) => Some(arm),
            _ => None,
        }
    }

    pub fn pattern_limit(&self) -> Option<PatternLimitFact> {
        match &self.pattern_detail {
            Some(PatternDiagnosticDetail::Limit(fact)) => Some(*fact),
            _ => None,
        }
    }

    pub const fn access_conflict(&self) -> Option<&AccessConflictFact> {
        self.access_conflict.as_ref()
    }

    pub const fn reason(&self) -> Option<&'static str> {
        self.reason
    }

    pub fn effect_excess(&self) -> Option<&[Effect]> {
        self.effect_detail
            .as_ref()
            .map(|detail| detail.excess.as_ref())
    }

    pub fn effect_causal_path(&self) -> Option<&[Box<str>]> {
        self.effect_detail
            .as_ref()
            .map(|detail| detail.causal_path.as_ref())
    }

    pub fn diagnostic_draft(
        &self,
        key: &str,
        origin: usize,
        rule_id: &str,
        completeness: DiagnosticCompleteness,
    ) -> Result<DiagnosticDraft, DiagnosticError> {
        let category = DIAGNOSTICS
            .iter()
            .find(|diagnostic| diagnostic.code == self.code)
            .map(|diagnostic| diagnostic.category)
            .ok_or_else(|| DiagnosticError::producer("unknown_diagnostic_code"))?;
        let mut facts = vec![Fact::new(
            FactKind::Complete,
            FactValue::Boolean(self.complete),
        )?];
        for (kind, ty) in [
            (FactKind::ExpectedType, self.expected.as_ref()),
            (FactKind::ActualType, self.actual.as_ref()),
        ] {
            if let Some(ty) = ty {
                let bytes = ty
                    .canonical_bytes(128)
                    .map_err(|_| DiagnosticError::producer("canonical_type_failed"))?;
                let text = String::from_utf8(bytes)
                    .map_err(|_| DiagnosticError::producer("canonical_type_not_utf8"))?;
                facts.push(Fact::new(
                    kind,
                    FactValue::CanonicalType(text.into_boxed_str()),
                )?);
            }
        }
        if let Some(ordinal) = self.parameter_ordinal {
            facts.push(Fact::new(
                FactKind::ParameterOrdinal,
                FactValue::Integer(i64::from(ordinal)),
            )?);
        }
        facts.push(Fact::new(
            FactKind::CausalCount,
            FactValue::Integer(
                i64::try_from(self.causes.len())
                    .map_err(|_| DiagnosticError::producer("cause_count_overflow"))?,
            ),
        )?);
        DiagnosticDraft::new(
            key,
            self.code,
            DiagnosticSeverity::Error,
            match self.code.as_bytes().first() {
                Some(b'K') => DiagnosticPhase::Constant,
                Some(b'O') if self.code == "O4004" || self.code == "O4005" => {
                    DiagnosticPhase::Access
                }
                Some(b'O') => DiagnosticPhase::Ownership,
                Some(b'E') => DiagnosticPhase::Effect,
                Some(b'C') => DiagnosticPhase::Contract,
                _ if self.code == "T3020" || self.code == "T3021" => DiagnosticPhase::Pattern,
                _ => DiagnosticPhase::Type,
            },
            category,
            [rule_id],
            origin,
            DiagnosticMessage::new(category, [])?,
            completeness,
        )
        .map(|draft| draft.with_facts(facts))
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HoleObligation {
    name: Box<str>,
    expression: Box<str>,
    expected: Option<CanonicalType>,
}

impl HoleObligation {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn expression(&self) -> &str {
        &self.expression
    }

    pub const fn expected(&self) -> Option<&CanonicalType> {
        self.expected.as_ref()
    }

    pub const fn complete(&self) -> bool {
        false
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TypeMetrics {
    pub operations: usize,
    pub inference_variables: usize,
    pub evidence: usize,
    pub diagnostics: usize,
    pub explanation_operations: usize,
    pub response_bytes: usize,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct EffectMetrics {
    pub functions: usize,
    pub call_edges: usize,
    pub effect_insertions: usize,
    pub worklist_visits: usize,
    pub contracts_proved: usize,
    pub contracts_checked: usize,
    pub infallible_allocations: usize,
    pub fallible_allocations: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TypeTemplate {
    Canonical(CanonicalType),
    Parameter(u32),
    Nominal {
        symbol: Box<str>,
        arguments: Box<[TypeTemplate]>,
    },
    Tuple(Box<[TypeTemplate]>),
    Array {
        element: Box<TypeTemplate>,
        length: u64,
    },
}

impl TypeTemplate {
    /// Whether this type parameter stands somewhere in the type.
    fn mentions(&self, parameter: u32) -> bool {
        match self {
            Self::Canonical(_) => false,
            Self::Parameter(ordinal) => *ordinal == parameter,
            Self::Nominal { arguments, .. } | Self::Tuple(arguments) => arguments
                .iter()
                .any(|argument| argument.mentions(parameter)),
            Self::Array { element, .. } => element.mentions(parameter),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EqualityDefinition {
    symbol: Box<str>,
    generic_arity: usize,
    fields: Box<[TypeTemplate]>,
    excluded: bool,
}

impl EqualityDefinition {
    pub fn structural<I>(
        symbol: impl Into<Box<str>>,
        generic_arity: usize,
        fields: I,
    ) -> Result<Self, TypeError>
    where
        I: IntoIterator<Item = TypeTemplate>,
    {
        let symbol = symbol.into();
        let fields = fields.into_iter().collect::<Box<[_]>>();
        if !valid_symbol(&symbol) || fields.iter().any(|field| !field.valid_for(generic_arity)) {
            return Err(TypeError::InvalidCanonicalType);
        }
        Ok(Self {
            symbol,
            generic_arity,
            fields,
            excluded: false,
        })
    }

    pub fn excluded(symbol: impl Into<Box<str>>) -> Self {
        Self {
            symbol: symbol.into(),
            generic_arity: 0,
            fields: Box::new([]),
            excluded: true,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TypedOperator {
    source_id: Option<SourceExpressionId>,
    expression: ExpressionLabel,
    symbol: Box<str>,
    arity: usize,
    result: CanonicalType,
    evaluation: EvaluationMode,
    failures: Box<[FailureMode]>,
    const_eligible: bool,
}

impl TypedOperator {
    pub const fn source_id(&self) -> Option<SourceExpressionId> {
        self.source_id
    }

    pub fn expression(&self) -> &str {
        self.expression.as_str()
    }

    pub fn symbol(&self) -> &str {
        &self.symbol
    }

    pub const fn arity(&self) -> usize {
        self.arity
    }

    pub const fn result(&self) -> &CanonicalType {
        &self.result
    }

    pub const fn evaluation(&self) -> EvaluationMode {
        self.evaluation
    }

    pub fn failures(&self) -> &[FailureMode] {
        &self.failures
    }

    pub const fn const_eligible(&self) -> bool {
        self.const_eligible
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GenericFunction {
    symbol: Arc<str>,
    generic_names: Box<[Box<str>]>,
    parameters: Box<[TypeTemplate]>,
    parameter_modes: Box<[ParameterMode]>,
    result: TypeTemplate,
    effects: Box<[Effect]>,
}

impl GenericFunction {
    pub fn new<N, NI, PI, EI>(
        symbol: impl Into<Box<str>>,
        generic_names: NI,
        parameters: PI,
        result: TypeTemplate,
        effects: EI,
    ) -> Result<Self, TypeError>
    where
        N: Into<Box<str>>,
        NI: IntoIterator<Item = N>,
        PI: IntoIterator<Item = TypeTemplate>,
        EI: IntoIterator<Item = Effect>,
    {
        let symbol = symbol.into();
        let generic_names = generic_names
            .into_iter()
            .map(Into::into)
            .collect::<Box<[_]>>();
        let parameters = parameters.into_iter().collect::<Box<[_]>>();
        let effects = effects.into_iter().collect::<Box<[_]>>();
        if !valid_symbol(&symbol)
            || generic_names.iter().any(|name| name.is_empty())
            || generic_names.iter().collect::<BTreeSet<_>>().len() != generic_names.len()
            || parameters
                .iter()
                .any(|template| !template.valid_for(generic_names.len()))
            || !result.valid_for(generic_names.len())
        {
            return Err(TypeError::InvalidGeneric);
        }
        Ok(Self {
            symbol: symbol.into(),
            generic_names,
            parameter_modes: vec![ParameterMode::Read; parameters.len()].into_boxed_slice(),
            parameters,
            result,
            effects,
        })
    }

    pub fn canonical_type(&self) -> Result<CanonicalType, TypeError> {
        let parameters = self
            .parameters
            .iter()
            .zip(&self.parameter_modes)
            .map(|(template, mode)| {
                Ok(FunctionParameter {
                    mode: *mode,
                    ty: template.canonical_parameterized()?,
                })
            })
            .collect::<Result<Box<[_]>, TypeError>>()?;
        Ok(CanonicalType::Function {
            parameters,
            result: Box::new(self.result.canonical_parameterized()?),
            effects: self.effects.clone(),
        })
    }

    pub fn symbol(&self) -> &str {
        &self.symbol
    }

    fn with_parameter_modes(mut self, modes: Box<[ParameterMode]>) -> Result<Self, TypeError> {
        if modes.len() != self.parameters.len() {
            return Err(TypeError::InvalidGeneric);
        }
        self.parameter_modes = modes;
        Ok(self)
    }
}

impl TypeTemplate {
    fn valid_for(&self, arity: usize) -> bool {
        match self {
            Self::Canonical(ty) => instantiation::parameters_fit(ty, arity),
            Self::Parameter(ordinal) => (*ordinal as usize) < arity,
            Self::Nominal { arguments, .. } | Self::Tuple(arguments) => {
                arguments.iter().all(|argument| argument.valid_for(arity))
            }
            Self::Array { element, .. } => element.valid_for(arity),
        }
    }

    fn has_parameter(&self) -> bool {
        match self {
            Self::Canonical(ty) => !instantiation::parameters_fit(ty, 0),
            Self::Parameter(_) => true,
            Self::Nominal { arguments, .. } | Self::Tuple(arguments) => {
                arguments.iter().any(Self::has_parameter)
            }
            Self::Array { element, .. } => element.has_parameter(),
        }
    }

    fn canonical_parameterized(&self) -> Result<CanonicalType, TypeError> {
        Ok(match self {
            Self::Canonical(ty) => ty.clone(),
            Self::Parameter(ordinal) => CanonicalType::Parameter { ordinal: *ordinal },
            Self::Nominal { symbol, arguments } => CanonicalType::Nominal {
                symbol: symbol.clone(),
                arguments: arguments
                    .iter()
                    .map(Self::canonical_parameterized)
                    .collect::<Result<Box<[_]>, _>>()?,
            },
            Self::Tuple(elements) => CanonicalType::Tuple(
                elements
                    .iter()
                    .map(Self::canonical_parameterized)
                    .collect::<Result<Box<[_]>, _>>()?,
            ),
            Self::Array { element, length } => CanonicalType::Array {
                element: Box::new(element.canonical_parameterized()?),
                length: *length,
            },
        })
    }

    fn instantiate(&self, substitutions: &[Option<CanonicalType>]) -> Option<CanonicalType> {
        if !self.instance_fits(substitutions) {
            return None;
        }
        self.substitute(substitutions)
    }

    /// Whether a type stays within `MAX_TYPE_PARTS` once its parameters are
    /// replaced. Ask before building it, because one step can multiply its size.
    fn instance_fits(&self, substitutions: &[Option<CanonicalType>]) -> bool {
        self.fits(&mut { MAX_TYPE_PARTS }, &|ordinal, left| {
            substitutions
                .get(ordinal as usize)
                .and_then(Option::as_ref)
                .is_none_or(|ty| ty.fits(left, &|_, _| true))
        })
    }

    fn fits(&self, left: &mut usize, parameter: &dyn Fn(u32, &mut usize) -> bool) -> bool {
        if let Self::Canonical(ty) = self {
            return ty.fits(left, parameter);
        }
        let Some(rest) = left.checked_sub(1) else {
            return false;
        };
        *left = rest;
        match self {
            Self::Canonical(_) => true,
            Self::Parameter(ordinal) => parameter(*ordinal, left),
            Self::Nominal { arguments, .. } | Self::Tuple(arguments) => {
                arguments.iter().all(|ty| ty.fits(left, parameter))
            }
            Self::Array { element, .. } => element.fits(left, parameter),
        }
    }

    fn substitute(&self, substitutions: &[Option<CanonicalType>]) -> Option<CanonicalType> {
        Some(match self {
            Self::Canonical(ty) => instantiation::instantiate_canonical(ty, substitutions)?,
            Self::Parameter(ordinal) => substitutions.get(*ordinal as usize)?.clone()?,
            Self::Nominal { symbol, arguments } => CanonicalType::Nominal {
                symbol: symbol.clone(),
                arguments: arguments
                    .iter()
                    .map(|argument| argument.substitute(substitutions))
                    .collect::<Option<Box<[_]>>>()?,
            },
            Self::Tuple(elements) => CanonicalType::Tuple(
                elements
                    .iter()
                    .map(|element| element.substitute(substitutions))
                    .collect::<Option<Box<[_]>>>()?,
            ),
            Self::Array { element, length } => CanonicalType::Array {
                element: Box::new(element.substitute(substitutions)?),
                length: *length,
            },
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CallArgument {
    expression: Box<str>,
    ty: CanonicalType,
}

impl CallArgument {
    pub fn typed(expression: impl Into<Box<str>>, ty: CanonicalType) -> Self {
        Self {
            expression: expression.into(),
            ty,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TypeChecker {
    limits: TypeLimits,
    mode: CheckMode,
    metrics: TypeMetrics,
    diagnostics: Vec<TypeDiagnostic>,
    holes: Vec<HoleObligation>,
    accepted_types: Vec<CanonicalType>,
    retain_accepted_types: bool,
    canonical_scratch: String,
    expression_ranges: Vec<anvl_syntax::ByteSpan>,
    operators: Vec<TypedOperator>,
    exhausted: bool,
    next_diagnostic_token: u64,
    current_declaration: Option<Box<str>>,
    current_parameter: Option<u32>,
    live_inference_variables: usize,
    pattern_config: PatternConfig,
    pattern_metrics: PatternMetrics,
    source_modules: ExpressionModules,
    /// Where the name of each declaration is, as a label.
    places: BTreeMap<Box<str>, Box<str>>,
    source_types: BTreeMap<SourceExpressionId, CanonicalType>,
    /// What never finishes although the code around it asked for a value.
    never_finished: BTreeSet<SourceExpressionId>,
    source_effects: BTreeMap<SourceExpressionId, BTreeSet<Effect>>,
    source_operations: Vec<CheckedOperation>,
    source_pattern_bindings: BTreeMap<SourceExpressionId, CanonicalType>,
    source_match_patterns: BTreeMap<SourceExpressionId, CheckedMatchPattern>,
    source_literals: BTreeMap<SourceExpressionId, CheckedScalarLiteral>,
    source_conversions: BTreeMap<SourceExpressionId, CheckedConversion>,
    source_text_literals: BTreeMap<SourceExpressionId, Box<str>>,
    source_record_fields: BTreeMap<SourceExpressionId, Box<[u32]>>,
    source_field_projections: BTreeMap<SourceExpressionId, u32>,
    source_binders: BTreeMap<SourceExpressionId, CheckedBinderDescriptor>,
    source_contract_results: BTreeMap<Box<str>, CheckedBinderDescriptor>,
    source_parameter_copy: BTreeMap<Box<str>, Box<[bool]>>,
    source_local_reads: BTreeMap<SourceExpressionId, CheckedBinderDescriptor>,
    source_constant_reads: BTreeMap<SourceExpressionId, Box<str>>,
    source_assignment_targets: BTreeMap<SourceExpressionId, CheckedBinderDescriptor>,
    source_index_assignment_targets: BTreeMap<SourceExpressionId, (CheckedBinderDescriptor, bool)>,
    source_field_assignment_targets: BTreeMap<SourceExpressionId, CheckedFieldAssignment>,
    source_indexed_places: BTreeMap<SourceExpressionId, CheckedIndexedPlace>,
    source_direct_calls: BTreeMap<SourceExpressionId, Box<str>>,
    source_function_uses: BTreeMap<SourceExpressionId, CheckedFunctionUse>,
    source_function_values: BTreeMap<SourceExpressionId, Box<str>>,
    source_builtin_function_values: BTreeMap<Box<str>, (CanonicalType, CheckedTextQuery)>,
    source_function_view_inputs: BTreeMap<SourceExpressionId, CanonicalType>,
    source_indirect_calls: BTreeMap<SourceExpressionId, CanonicalType>,
    source_variant_constructors: BTreeMap<SourceExpressionId, CheckedVariantConstructor>,
    source_postfix_types: BTreeMap<SourceExpressionId, CanonicalType>,
    source_text_queries: BTreeMap<SourceExpressionId, CheckedTextQuery>,
    source_builtin_calls: BTreeMap<SourceExpressionId, CheckedBuiltinCall>,
    effect_state: effects::State,
    in_contract: bool,
}

impl TypeChecker {
    pub fn new(limits: TypeLimits, mode: CheckMode) -> Result<Self, TypeError> {
        Ok(Self {
            limits,
            mode,
            metrics: TypeMetrics::default(),
            diagnostics: Vec::new(),
            holes: Vec::new(),
            accepted_types: Vec::new(),
            retain_accepted_types: true,
            canonical_scratch: String::new(),
            expression_ranges: Vec::new(),
            operators: Vec::new(),
            exhausted: false,
            next_diagnostic_token: 1,
            current_declaration: None,
            current_parameter: None,
            live_inference_variables: 0,
            pattern_config: PatternConfig::core0(),
            pattern_metrics: PatternMetrics::default(),
            source_modules: ExpressionModules::default(),
            places: BTreeMap::new(),
            source_types: BTreeMap::new(),
            never_finished: BTreeSet::new(),
            source_effects: BTreeMap::new(),
            source_operations: Vec::new(),
            source_pattern_bindings: BTreeMap::new(),
            source_match_patterns: BTreeMap::new(),
            source_literals: BTreeMap::new(),
            source_conversions: BTreeMap::new(),
            source_text_literals: BTreeMap::new(),
            source_record_fields: BTreeMap::new(),
            source_field_projections: BTreeMap::new(),
            source_binders: BTreeMap::new(),
            source_contract_results: BTreeMap::new(),
            source_parameter_copy: BTreeMap::new(),
            source_local_reads: BTreeMap::new(),
            source_constant_reads: BTreeMap::new(),
            source_assignment_targets: BTreeMap::new(),
            source_index_assignment_targets: BTreeMap::new(),
            source_field_assignment_targets: BTreeMap::new(),
            source_indexed_places: BTreeMap::new(),
            source_direct_calls: BTreeMap::new(),
            source_function_uses: BTreeMap::new(),
            source_function_values: BTreeMap::new(),
            source_builtin_function_values: BTreeMap::new(),
            source_function_view_inputs: BTreeMap::new(),
            source_indirect_calls: BTreeMap::new(),
            source_variant_constructors: BTreeMap::new(),
            source_postfix_types: BTreeMap::new(),
            source_text_queries: BTreeMap::new(),
            source_builtin_calls: BTreeMap::new(),
            effect_state: effects::State::default(),
            in_contract: false,
        })
    }

    fn record_operation(
        &mut self,
        expression: &(impl ExpressionSubject + ?Sized),
        kind: CheckedOperationKind,
        subject: &str,
    ) {
        self.source_operations.push(CheckedOperation {
            source_id: expression.source_id(),
            expression: ExpressionLabel::new(expression, &self.source_modules),
            kind,
            subject: subject.into(),
        });
    }

    pub fn diagnostics(&self) -> &[TypeDiagnostic] {
        &self.diagnostics
    }

    pub fn diagnostic_codes(&self) -> Vec<&'static str> {
        self.diagnostics.iter().map(TypeDiagnostic::code).collect()
    }

    pub fn holes(&self) -> &[HoleObligation] {
        &self.holes
    }

    pub fn accepted_types(&self) -> &[CanonicalType] {
        &self.accepted_types
    }

    pub fn operators(&self) -> &[TypedOperator] {
        &self.operators
    }

    pub const fn metrics(&self) -> TypeMetrics {
        self.metrics
    }

    pub fn is_build_accepted(&self) -> bool {
        self.mode == CheckMode::Build
            && !self.exhausted
            && self.diagnostics.is_empty()
            && self.holes.is_empty()
    }

    pub fn check_value(
        &mut self,
        actual: &CanonicalType,
        expected: &CanonicalType,
        expression: &(impl ExpressionSubject + ?Sized),
    ) -> Option<CanonicalType> {
        if !self.charge_operations(1)
            || !self.validate_depth(actual)
            || !self.validate_depth(expected)
        {
            return None;
        }
        let never = actual == &CanonicalType::Primitive(PrimitiveType::Never);
        if actual == expected || never || actual.answers(expected) {
            if never {
                self.never_finished.extend(expression.source_id());
            }
            // What `_` left open is what the value has there.
            let ty = if expected.is_open() { actual } else { expected };
            return self.accept(ty.clone());
        }
        let numeric = matches!(actual, CanonicalType::Primitive(value) if value.is_numeric())
            && matches!(expected, CanonicalType::Primitive(value) if value.is_numeric());
        self.emit(
            if numeric { "T3003" } else { "T3001" },
            expression,
            Some(expected.clone()),
            Some(actual.clone()),
            true,
        );
        None
    }

    pub fn check_integer_literal(
        &mut self,
        literal: &str,
        expected: Option<&CanonicalType>,
        expression: &(impl ExpressionSubject + ?Sized),
    ) -> Option<CanonicalType> {
        if !self.charge_operations(1) {
            return None;
        }
        let explicit = integer_suffix_type(literal).map(CanonicalType::Primitive);
        let actual = explicit.clone().unwrap_or_else(|| {
            expected
                .cloned()
                .unwrap_or(CanonicalType::Primitive(PrimitiveType::I32))
        });
        if !self.validate_depth(&actual) {
            return None;
        }
        let value = parse_integer(literal);
        let in_range = match (&actual, value) {
            (CanonicalType::Primitive(primitive), Some(value)) => {
                primitive.accepts_decimal_integer(value)
            }
            _ => false,
        };
        if !in_range {
            self.emit("T3002", expression, Some(actual), None, true);
            return None;
        }
        if explicit.is_some()
            && let Some(expected) = expected
        {
            return self.check_value(&actual, expected, expression);
        }
        self.accept(actual)
    }

    pub fn check_float_literal(
        &mut self,
        literal: &str,
        expected: Option<&CanonicalType>,
        expression: &(impl ExpressionSubject + ?Sized),
    ) -> Option<CanonicalType> {
        if !self.charge_operations(1) {
            return None;
        }
        let explicit = float_suffix_type(literal).map(CanonicalType::Primitive);
        let contextual = expected.filter(|expected| {
            matches!(
                expected,
                CanonicalType::Primitive(PrimitiveType::F32 | PrimitiveType::F64)
            )
        });
        let actual = explicit.clone().unwrap_or_else(|| {
            contextual
                .cloned()
                .unwrap_or(CanonicalType::Primitive(PrimitiveType::F64))
        });
        if !self.validate_depth(&actual) {
            return None;
        }
        // LIT-004. The nearest value of the type must be finite.
        if let Some(NormalizedValue::Float { spelling, .. }) = pattern::normalized_literal(literal)
            && match actual {
                CanonicalType::Primitive(PrimitiveType::F32) => {
                    spelling.parse::<f32>().is_ok_and(f32::is_infinite)
                }
                _ => spelling.parse::<f64>().is_ok_and(f64::is_infinite),
            }
        {
            self.emit("T3002", expression, Some(actual), None, true);
            return None;
        }
        if (explicit.is_some() || contextual.is_none())
            && let Some(expected) = expected
        {
            return self.check_value(&actual, expected, expression);
        }
        self.accept(actual)
    }

    pub fn check_operator(
        &mut self,
        symbol: &str,
        operands: &[CanonicalType],
        definitions: &[EqualityDefinition],
        expression: &(impl ExpressionSubject + ?Sized),
    ) -> Option<TypedOperator> {
        if !self.charge_operations(1)
            || operands.iter().any(|operand| !self.validate_depth(operand))
        {
            return None;
        }
        let no_operator = |_: &mut Self| TypeMistake::NoOperator(symbol.into());
        let Some(binding) = operator_binding(symbol, operands.len()) else {
            let types = (None, operands.first().cloned());
            self.emit_mistake("T3040", expression, types, no_operator);
            return None;
        };
        if let Some((code, expected, actual)) =
            self.operator_mismatch(binding, operands, definitions)
        {
            if code == "T3040" && !self.exhausted {
                self.emit_mistake(code, expression, (expected, actual), no_operator);
            } else if !self.exhausted {
                self.emit(code, expression, expected, actual, true);
            }
            return None;
        }
        let result = match binding.result {
            ResultConstraint::Exact(name) => CanonicalType::Primitive(PrimitiveType::parse(name)?),
            ResultConstraint::SameTypeAs(index) => operands.get(index as usize)?.clone(),
        };
        let result = self.accept(result)?;
        let typed = TypedOperator {
            source_id: expression.source_id(),
            expression: ExpressionLabel::new(expression, &self.source_modules),
            symbol: symbol.into(),
            arity: operands.len(),
            result,
            evaluation: binding.evaluation,
            failures: applicable_failures(binding, operands),
            const_eligible: binding.const_eligible,
        };
        self.operators.push(typed.clone());
        Some(typed)
    }

    fn operator_mismatch(
        &mut self,
        binding: &OperatorBinding,
        operands: &[CanonicalType],
        definitions: &[EqualityDefinition],
    ) -> Option<(&'static str, Option<CanonicalType>, Option<CanonicalType>)> {
        let mut mismatch = None;
        let mut conversion_only = true;
        for (index, constraint) in binding.operands.iter().enumerate() {
            let actual = &operands[index];
            let matches = match constraint {
                OperandConstraint::Exact(name) => {
                    actual == &CanonicalType::Primitive(PrimitiveType::parse(name)?)
                }
                OperandConstraint::Family(family) => {
                    self.type_in_family(actual, *family, definitions, &mut BTreeSet::new(), 1)
                }
                OperandConstraint::SameTypeAs(other) => actual == &operands[*other as usize],
            };
            if self.exhausted {
                return Some(("T3007", None, None));
            }
            if matches {
                continue;
            }
            let (expected, numeric_conversion) = match constraint {
                OperandConstraint::Exact(name) => {
                    let expected = CanonicalType::Primitive(PrimitiveType::parse(name)?);
                    let conversion = is_numeric_type(actual) && is_numeric_type(&expected);
                    (Some(expected), conversion)
                }
                OperandConstraint::Family(_) => (None, false),
                OperandConstraint::SameTypeAs(other) => {
                    let expected = operands[*other as usize].clone();
                    let conversion = is_numeric_type(actual)
                        && is_numeric_type(&expected)
                        && constraint_accepts_primitive(&binding.operands[*other as usize], actual);
                    (Some(expected), conversion)
                }
            };
            mismatch.get_or_insert_with(|| (expected, Some(actual.clone())));
            conversion_only &= numeric_conversion;
        }
        mismatch.map(|(expected, actual)| {
            (
                if conversion_only { "T3003" } else { "T3040" },
                expected,
                actual,
            )
        })
    }

    fn type_in_family(
        &mut self,
        ty: &CanonicalType,
        family: TypeFamily,
        definitions: &[EqualityDefinition],
        visiting: &mut BTreeSet<Vec<u8>>,
        depth: usize,
    ) -> bool {
        if depth > self.limits.max_type_depth {
            self.exhaust(TypeLimit::TypeDepth);
            return false;
        }
        if !self.charge_operations(1) {
            return false;
        }
        if let CanonicalType::Primitive(primitive) = ty {
            return primitive_in_family(*primitive, family);
        }
        if family != TypeFamily::EqualityComparable {
            return false;
        }
        let Some(binding) = TYPE_FAMILIES
            .iter()
            .find(|binding| binding.family == family)
        else {
            return false;
        };
        match ty {
            CanonicalType::Tuple(elements) => binding.derived.is_some_and(|derived| {
                derived.constructors.contains(&"tuple")
                    && elements.iter().all(|element| {
                        self.type_in_family(
                            element,
                            derived.required_family,
                            definitions,
                            visiting,
                            depth + 1,
                        )
                    })
            }),
            CanonicalType::Array { element, .. } => binding.derived.is_some_and(|derived| {
                derived.constructors.contains(&"array")
                    && self.type_in_family(
                        element,
                        derived.required_family,
                        definitions,
                        visiting,
                        depth + 1,
                    )
            }),
            CanonicalType::Nominal { symbol, arguments } => {
                if let Some(nominal) = PRELUDE_NOMINAL_TYPES
                    .iter()
                    .find(|nominal| nominal.symbol == symbol.as_ref())
                {
                    return nominal.kind == PreludeNominalKind::Enum
                        && nominal.generic_arity == arguments.len()
                        && arguments.iter().all(|argument| {
                            self.type_in_family(argument, family, definitions, visiting, depth + 1)
                        });
                }
                let Some(definition) = definitions
                    .iter()
                    .find(|definition| definition.symbol == *symbol)
                else {
                    return false;
                };
                if definition.excluded || definition.generic_arity != arguments.len() {
                    return false;
                }
                let key = ty
                    .canonical_bytes(self.limits.max_type_depth)
                    .unwrap_or_default();
                if !visiting.insert(key.clone()) {
                    return false;
                }
                let substitutions = arguments.iter().cloned().map(Some).collect::<Vec<_>>();
                let comparable = definition.fields.iter().all(|field| {
                    self.instantiate(field, &substitutions)
                        .is_some_and(|field| {
                            self.type_in_family(
                                &field,
                                TypeFamily::EqualityComparable,
                                definitions,
                                visiting,
                                depth + 1,
                            )
                        })
                });
                visiting.remove(&key);
                comparable
            }
            CanonicalType::Function { .. } | CanonicalType::Parameter { .. } => false,
            CanonicalType::Primitive(_) => unreachable!(),
        }
    }

    pub fn join(
        &mut self,
        left: &CanonicalType,
        right: &CanonicalType,
        expression: &(impl ExpressionSubject + ?Sized),
    ) -> Option<CanonicalType> {
        if !self.charge_operations(1) || !self.validate_depth(left) || !self.validate_depth(right) {
            return None;
        }
        let never = CanonicalType::Primitive(PrimitiveType::Never);
        let result = if left == &never {
            Some(right.clone())
        } else if right == &never || left == right {
            Some(left.clone())
        } else {
            None
        };
        if let Some(result) = result {
            self.accept(result)
        } else {
            let (expected, actual) = stable_pair(left, right, self.limits.max_type_depth);
            let types = (Some(expected), Some(actual));
            self.emit_mistake("T3001", expression, types, |_| TypeMistake::Disagree);
            None
        }
    }

    pub fn check_hole(
        &mut self,
        name: &str,
        expected: Option<&CanonicalType>,
        expression: &(impl ExpressionSubject + ?Sized),
    ) -> Option<CanonicalType> {
        if !self.charge_operations(1) {
            return None;
        }
        if expected.is_some_and(|ty| !self.validate_depth(ty)) {
            return None;
        }
        self.holes.push(HoleObligation {
            name: name.into(),
            expression: expression.expression_text(&self.source_modules),
            expected: expected.cloned(),
        });
        self.emit_hole(expression, expected.cloned());
        None
    }

    pub fn check_call(
        &mut self,
        function: &GenericFunction,
        arguments: &[CallArgument],
        expected_result: Option<&CanonicalType>,
        expression: &(impl ExpressionSubject + ?Sized),
    ) -> Option<CanonicalType> {
        if !self.begin_inference(function.generic_names.len()) {
            return None;
        }
        let result = self.check_call_inner(function, arguments, expected_result, expression);
        self.end_inference(function.generic_names.len());
        result
    }

    fn check_call_inner(
        &mut self,
        function: &GenericFunction,
        arguments: &[CallArgument],
        expected_result: Option<&CanonicalType>,
        expression: &(impl ExpressionSubject + ?Sized),
    ) -> Option<CanonicalType> {
        if self.exhausted || !self.charge_operations(1) {
            return None;
        }
        if arguments.len() != function.parameters.len() {
            self.emit("T3001", expression, None, None, true);
            return None;
        }
        let mut substitutions = vec![None; function.generic_names.len()];
        for (template, argument) in function.parameters.iter().zip(arguments) {
            if !self.collect_evidence(
                template,
                &argument.ty,
                &argument.expression,
                &mut substitutions,
            ) {
                return None;
            }
        }
        if let Some(expected) = expected_result
            && !self.collect_evidence(&function.result, expected, expression, &mut substitutions)
        {
            return None;
        }
        if substitutions.iter().any(Option::is_none) {
            let ordinal = substitutions.iter().position(Option::is_none).unwrap_or(0) as u32;
            self.emit_for_parameter(ordinal, "T3004", expression, expected_result.cloned(), None);
            return None;
        }
        let mut inference_roots = (0..substitutions.len())
            .map(InferenceTerm::Variable)
            .collect::<Vec<_>>();
        for (ordinal, substitution) in substitutions.iter().enumerate() {
            let term = inference_term(substitution.as_ref()?);
            inference_roots[ordinal] = bind_inference_variable(ordinal, &term, self, expression)?;
        }
        let result = self.instantiate(&function.result, &substitutions)?;
        if expected_result.is_some_and(|expected| expected != &result) {
            self.emit(
                "T3001",
                expression,
                expected_result.cloned(),
                Some(result),
                true,
            );
            return None;
        }
        self.accept(result)
    }

    fn collect_evidence(
        &mut self,
        template: &TypeTemplate,
        actual: &CanonicalType,
        expression: &(impl ExpressionSubject + ?Sized),
        substitutions: &mut [Option<CanonicalType>],
    ) -> bool {
        if !self.charge_operations(1) || !self.validate_depth(actual) {
            return false;
        }
        if *actual == OPEN {
            return true;
        }
        match template {
            TypeTemplate::Parameter(ordinal) => {
                if !self.charge_evidence(1) {
                    return false;
                }
                let Some(slot) = substitutions.get_mut(*ordinal as usize) else {
                    self.emit_for_parameter(
                        *ordinal,
                        "T3005",
                        expression,
                        None,
                        Some(actual.clone()),
                    );
                    return false;
                };
                if let Some(existing) = slot {
                    if existing.is_open() && actual.answers(existing) {
                        *slot = Some(actual.clone());
                    } else if existing != actual {
                        let (expected, actual) =
                            stable_pair(existing, actual, self.limits.max_type_depth);
                        self.emit_for_parameter(
                            *ordinal,
                            "T3001",
                            expression,
                            Some(expected),
                            Some(actual),
                        );
                        return false;
                    }
                } else {
                    *slot = Some(actual.clone());
                }
                true
            }
            TypeTemplate::Canonical(expected) if !instantiation::parameters_fit(expected, 0) => {
                instantiation::collect_canonical_evidence(
                    expected,
                    actual,
                    expression,
                    substitutions,
                    self,
                )
            }
            TypeTemplate::Canonical(expected) => {
                if expected == actual || expected.answers(actual) {
                    true
                } else {
                    self.emit(
                        "T3001",
                        expression,
                        Some(expected.clone()),
                        Some(actual.clone()),
                        true,
                    );
                    false
                }
            }
            TypeTemplate::Nominal { symbol, arguments } => {
                let CanonicalType::Nominal {
                    symbol: actual_symbol,
                    arguments: actual_arguments,
                } = actual
                else {
                    self.emit("T3001", expression, None, Some(actual.clone()), true);
                    return false;
                };
                if symbol != actual_symbol || arguments.len() != actual_arguments.len() {
                    self.emit("T3001", expression, None, Some(actual.clone()), true);
                    return false;
                }
                arguments
                    .iter()
                    .zip(actual_arguments)
                    .all(|(template, actual)| {
                        self.collect_evidence(template, actual, expression, substitutions)
                    })
            }
            TypeTemplate::Tuple(elements) => {
                let CanonicalType::Tuple(actual_elements) = actual else {
                    self.emit("T3001", expression, None, Some(actual.clone()), true);
                    return false;
                };
                if elements.len() != actual_elements.len() {
                    self.emit("T3001", expression, None, Some(actual.clone()), true);
                    return false;
                }
                elements
                    .iter()
                    .zip(actual_elements)
                    .all(|(template, actual)| {
                        self.collect_evidence(template, actual, expression, substitutions)
                    })
            }
            TypeTemplate::Array { element, length } => {
                let CanonicalType::Array {
                    element: actual_element,
                    length: actual_length,
                } = actual
                else {
                    self.emit("T3001", expression, None, Some(actual.clone()), true);
                    return false;
                };
                if length != actual_length {
                    self.emit("T3001", expression, None, Some(actual.clone()), true);
                    return false;
                }
                self.collect_evidence(element, actual_element, expression, substitutions)
            }
        }
    }

    /// Replace a template's parameters. A type with too many parts ends the
    /// check, because `None` alone would read as a type that is not known yet.
    fn instantiate(
        &mut self,
        template: &TypeTemplate,
        substitutions: &[Option<CanonicalType>],
    ) -> Option<CanonicalType> {
        if !template.instance_fits(substitutions) {
            self.exhaust(TypeLimit::TypeParts);
            return None;
        }
        template.substitute(substitutions)
    }

    fn accept(&mut self, ty: CanonicalType) -> Option<CanonicalType> {
        if self.exhausted {
            return None;
        }
        // TYP-006. A part that is left open never gets into a checked type.
        debug_assert!(!ty.is_open());
        if !ty.fits(&mut { MAX_TYPE_PARTS }, &|ordinal, _| {
            ordinal != OPEN_ORDINAL
        }) {
            self.exhaust(TypeLimit::TypeParts);
            return None;
        }
        self.canonical_scratch.clear();
        let response_bytes =
            match ty.write_canonical(&mut self.canonical_scratch, 1, self.limits.max_type_depth) {
                Ok(()) => self.canonical_scratch.len(),
                Err(TypeError::LimitExceeded(limit)) => {
                    self.exhaust(limit);
                    return None;
                }
                Err(_) => {
                    self.emit("T3001", "type", None, None, true);
                    return None;
                }
            };
        if !self.charge_response_bytes(response_bytes) {
            return None;
        }
        if self.retain_accepted_types {
            self.accepted_types.push(ty.clone());
        }
        Some(ty)
    }

    fn validate_depth(&mut self, ty: &CanonicalType) -> bool {
        self.canonical_scratch.clear();
        match ty.write_canonical(&mut self.canonical_scratch, 1, self.limits.max_type_depth) {
            Ok(()) => true,
            Err(TypeError::LimitExceeded(TypeLimit::TypeDepth)) => {
                self.exhaust(TypeLimit::TypeDepth);
                false
            }
            Err(_) => {
                self.emit("T3001", "type", None, Some(ty.clone()), true);
                false
            }
        }
    }

    fn emit(
        &mut self,
        code: &'static str,
        expression: &(impl ExpressionSubject + ?Sized),
        expected: Option<CanonicalType>,
        actual: Option<CanonicalType>,
        complete: bool,
    ) -> ErrorType {
        let token = ErrorType(DiagnosticToken(self.next_diagnostic_token));
        self.next_diagnostic_token = self.next_diagnostic_token.saturating_add(1);
        self.push_diagnostic(code, expression, expected, actual, complete, Some(token));
        token
    }

    fn emit_name_conflict(
        &mut self,
        expression: &(impl ExpressionSubject + ?Sized),
        suggested_name: Box<str>,
    ) {
        if !self.charge_response_bytes(suggested_name.len()) {
            return;
        }
        let diagnostic_count = self.diagnostics.len();
        self.emit("N2002", expression, None, None, true);
        if self.diagnostics.len() > diagnostic_count {
            self.diagnostics
                .last_mut()
                .expect("a diagnostic was appended")
                .suggested_name = Some(suggested_name);
        }
    }

    fn emit_hole(
        &mut self,
        expression: &(impl ExpressionSubject + ?Sized),
        expected: Option<CanonicalType>,
    ) {
        self.push_diagnostic("A7001", expression, expected, None, false, None);
    }

    fn emit_for_parameter(
        &mut self,
        ordinal: u32,
        code: &'static str,
        expression: &(impl ExpressionSubject + ?Sized),
        expected: Option<CanonicalType>,
        actual: Option<CanonicalType>,
    ) {
        let previous = self.current_parameter.replace(ordinal);
        self.emit(code, expression, expected, actual, true);
        self.current_parameter = previous;
    }

    fn push_diagnostic(
        &mut self,
        code: &'static str,
        expression: &(impl ExpressionSubject + ?Sized),
        expected: Option<CanonicalType>,
        actual: Option<CanonicalType>,
        complete: bool,
        poison: Option<ErrorType>,
    ) {
        if self.exhausted {
            return;
        }
        if self.metrics.diagnostics >= self.limits.max_diagnostics {
            self.exhaust(TypeLimit::Diagnostics);
            return;
        }
        if self.metrics.explanation_operations >= self.limits.max_explanation_operations {
            self.exhaust(TypeLimit::ExplanationOperations);
            return;
        }
        let response_bytes = code.len()
            + expression.expression_text(&self.source_modules).len()
            + expected
                .as_ref()
                .and_then(|ty| ty.canonical_bytes(self.limits.max_type_depth).ok())
                .map_or(0, |bytes| bytes.len())
            + actual
                .as_ref()
                .and_then(|ty| ty.canonical_bytes(self.limits.max_type_depth).ok())
                .map_or(0, |bytes| bytes.len());
        if !self.charge_response_bytes(response_bytes) {
            return;
        }
        self.metrics.diagnostics += 1;
        self.metrics.explanation_operations += 1;
        self.diagnostics.push(TypeDiagnostic {
            code,
            expression: expression.expression_text(&self.source_modules),
            suggested_name: None,
            expected,
            actual,
            complete,
            declaration: self.current_declaration.clone(),
            parameter_ordinal: self.current_parameter,
            causes: Box::new([]),
            poison,
            constant_detail: None,
            pattern_detail: None,
            access_conflict: None,
            reason: None,
            mistake: None,
            effect_detail: None,
        });
    }

    /// Where a diagnostic is: at the name of the declaration that it is about, or where its
    /// label says.
    fn place<'a>(&'a self, label: &'a str) -> &'a str {
        self.places.get(label).map_or(label, |place| place)
    }

    fn emit_reason(
        &mut self,
        code: &'static str,
        expression: &(impl ExpressionSubject + ?Sized),
        reason: &'static str,
    ) {
        if !self.charge_response_bytes(reason.len()) {
            return;
        }
        let before = self.diagnostics.len();
        self.emit(code, expression, None, None, true);
        if self.diagnostics.len() > before {
            self.diagnostics.last_mut().unwrap().reason = Some(reason);
        }
    }

    fn emit_effect(
        &mut self,
        expression: &(impl ExpressionSubject + ?Sized),
        reason: &'static str,
        excess: Box<[Effect]>,
        causal_path: Box<[Box<str>]>,
    ) {
        let detail_operations = excess.len().saturating_add(causal_path.len());
        if self
            .metrics
            .explanation_operations
            .saturating_add(detail_operations)
            >= self.limits.max_explanation_operations
        {
            self.exhaust(TypeLimit::ExplanationOperations);
            return;
        }
        let detail_bytes = excess
            .iter()
            .map(|effect| effect.as_str().len())
            .sum::<usize>()
            .saturating_add(causal_path.iter().map(|entry| entry.len()).sum::<usize>());
        if !self.charge_response_bytes(detail_bytes) {
            return;
        }
        self.metrics.explanation_operations += detail_operations;
        let before = self.diagnostics.len();
        self.emit_reason("E5001", expression, reason);
        if self.diagnostics.len() > before {
            self.diagnostics.last_mut().unwrap().effect_detail = Some(EffectDiagnosticDetail {
                excess,
                causal_path,
            });
        }
    }

    fn emit_access_conflict(
        &mut self,
        expression: &(impl ExpressionSubject + ?Sized),
        prior_mode: &'static str,
        prior_expression: &(impl ExpressionSubject + ?Sized),
        prior_place: &str,
        later_mode: &'static str,
        later_place: &str,
    ) {
        let detail_bytes = prior_mode.len()
            + prior_expression.expression_text(&self.source_modules).len()
            + prior_place.len()
            + later_mode.len()
            + later_place.len();
        if !self.charge_response_bytes(detail_bytes) {
            return;
        }
        let before = self.diagnostics.len();
        self.emit("O4004", expression, None, None, true);
        if self.diagnostics.len() > before {
            self.diagnostics.last_mut().unwrap().access_conflict = Some(AccessConflictFact {
                prior_mode,
                prior_expression: prior_expression.expression_text(&self.source_modules),
                prior_place: prior_place.into(),
                later_mode,
                later_place: later_place.into(),
            });
        }
    }

    fn emit_constant(
        &mut self,
        code: &'static str,
        expression: &(impl ExpressionSubject + ?Sized),
        detail: ConstantDiagnosticDetail,
    ) {
        let before = self.diagnostics.len();
        self.emit(code, expression, None, None, true);
        if self.diagnostics.len() > before {
            self.diagnostics.last_mut().unwrap().constant_detail = Some(detail);
        }
    }

    fn emit_pattern_witness(
        &mut self,
        expression: &(impl ExpressionSubject + ?Sized),
        witness: &str,
    ) {
        if !self.charge_response_bytes(witness.len()) {
            return;
        }
        let before = self.diagnostics.len();
        self.emit("T3020", expression, None, None, true);
        if self.diagnostics.len() > before {
            self.diagnostics.last_mut().unwrap().pattern_detail =
                Some(PatternDiagnosticDetail::Witness(witness.into()));
        }
    }

    fn emit_pattern_arm(&mut self, expression: &(impl ExpressionSubject + ?Sized)) {
        let before = self.diagnostics.len();
        self.emit("T3021", expression, None, None, true);
        if self.diagnostics.len() > before {
            self.diagnostics.last_mut().unwrap().pattern_detail = Some(
                PatternDiagnosticDetail::Arm(expression.expression_text(&self.source_modules)),
            );
        }
    }

    fn exhaust_pattern(&mut self, fact: PatternLimitFact) {
        if self.exhausted {
            return;
        }
        self.exhaust(TypeLimit::Operations);
        self.diagnostics.last_mut().unwrap().pattern_detail =
            Some(PatternDiagnosticDetail::Limit(fact));
    }

    fn charge_operations(&mut self, amount: usize) -> bool {
        self.charge(amount, TypeLimit::Operations)
    }

    fn begin_inference(&mut self, amount: usize) -> bool {
        if self.exhausted {
            return false;
        }
        let Some(live) = self.live_inference_variables.checked_add(amount) else {
            self.exhaust(TypeLimit::InferenceVariables);
            return false;
        };
        if live > self.limits.max_inference_variables {
            self.exhaust(TypeLimit::InferenceVariables);
            return false;
        }
        self.live_inference_variables = live;
        self.metrics.inference_variables = self.metrics.inference_variables.max(live);
        true
    }

    fn end_inference(&mut self, amount: usize) {
        self.live_inference_variables = self.live_inference_variables.saturating_sub(amount);
    }

    fn charge_evidence(&mut self, amount: usize) -> bool {
        self.charge(amount, TypeLimit::Evidence)
    }

    fn charge_response_bytes(&mut self, amount: usize) -> bool {
        self.charge(amount, TypeLimit::ResponseBytes)
    }

    fn charge(&mut self, amount: usize, limit: TypeLimit) -> bool {
        if self.exhausted {
            return false;
        }
        let (counter, maximum) = match limit {
            TypeLimit::Operations => (&mut self.metrics.operations, self.limits.max_operations),
            TypeLimit::Evidence => (&mut self.metrics.evidence, self.limits.max_evidence),
            TypeLimit::ResponseBytes => (
                &mut self.metrics.response_bytes,
                self.limits.max_response_bytes,
            ),
            _ => unreachable!("charged by dedicated paths"),
        };
        let Some(next) = counter.checked_add(amount) else {
            self.exhaust(limit);
            return false;
        };
        if next > maximum {
            self.exhaust(limit);
            false
        } else {
            *counter = next;
            true
        }
    }

    /// The result, or `None` if it breaks a limit. That ends the check at this declaration.
    fn within_limits<T>(
        &mut self,
        symbol: &str,
        result: Result<T, TypeError>,
    ) -> Result<Option<T>, TypeError> {
        let Err(TypeError::LimitExceeded(limit)) = result else {
            return result.map(Some);
        };
        self.current_declaration = Some(symbol.into());
        self.exhaust(limit);
        Ok(None)
    }

    fn exhaust(&mut self, limit: TypeLimit) {
        if self.exhausted {
            return;
        }
        self.exhausted = true;
        self.accepted_types.clear();
        self.operators.clear();
        self.holes.clear();
        self.diagnostics.clear();
        let token = ErrorType(DiagnosticToken(self.next_diagnostic_token));
        self.next_diagnostic_token = self.next_diagnostic_token.saturating_add(1);
        self.diagnostics.push(TypeDiagnostic {
            code: "T3007",
            expression: "type-check".into(),
            suggested_name: None,
            expected: None,
            actual: None,
            complete: true,
            declaration: self.current_declaration.clone(),
            parameter_ordinal: self.current_parameter,
            causes: Box::new([]),
            poison: Some(token),
            constant_detail: None,
            pattern_detail: None,
            access_conflict: None,
            reason: matches!(limit, TypeLimit::TypeParts | TypeLimit::TypeDepth)
                .then_some(limit.as_str()),
            mistake: None,
            effect_detail: None,
        });
    }
}

fn operator_binding(symbol: &str, arity: usize) -> Option<&'static OperatorBinding> {
    OPERATORS
        .iter()
        .find(|binding| binding.operands.len() == arity && binding.symbols.contains(&symbol))
}

fn applicable_failures(
    binding: &OperatorBinding,
    operands: &[CanonicalType],
) -> Box<[FailureMode]> {
    binding
        .failures
        .iter()
        .copied()
        .filter(|mode| {
            FAILURE_MODES
                .iter()
                .find(|definition| definition.mode == *mode)
                .is_some_and(|definition| {
                    definition.family.is_none_or(|family| {
                        operands
                            .get(definition.operand.unwrap_or(0) as usize)
                            .is_some_and(|operand| type_in_primitive_family(operand, family))
                    }) && definition.left_family.is_none_or(|family| {
                        operands
                            .first()
                            .is_some_and(|operand| type_in_primitive_family(operand, family))
                    })
                })
        })
        .collect()
}

fn type_in_primitive_family(ty: &CanonicalType, family: TypeFamily) -> bool {
    matches!(ty, CanonicalType::Primitive(primitive) if primitive_in_family(*primitive, family))
}

fn primitive_in_family(primitive: PrimitiveType, family: TypeFamily) -> bool {
    TYPE_FAMILIES
        .iter()
        .find(|binding| binding.family == family)
        .is_some_and(|binding| {
            binding.primitive_members.contains(&primitive.as_str())
                || binding
                    .union_of
                    .iter()
                    .any(|nested| primitive_in_family(primitive, *nested))
        })
}

fn is_numeric_type(ty: &CanonicalType) -> bool {
    matches!(ty, CanonicalType::Primitive(primitive) if primitive_in_family(*primitive, TypeFamily::Numeric))
}

fn constraint_accepts_primitive(constraint: &OperandConstraint, ty: &CanonicalType) -> bool {
    let CanonicalType::Primitive(primitive) = ty else {
        return false;
    };
    match constraint {
        OperandConstraint::Exact(name) => primitive.as_str() == *name,
        OperandConstraint::Family(family) => primitive_in_family(*primitive, *family),
        OperandConstraint::SameTypeAs(_) => false,
    }
}

fn integer_suffix_type(literal: &str) -> Option<PrimitiveType> {
    [
        ("_i128", PrimitiveType::I128),
        ("_u128", PrimitiveType::U128),
        ("_usize", PrimitiveType::Usize),
        ("_i64", PrimitiveType::I64),
        ("_u64", PrimitiveType::U64),
        ("_i32", PrimitiveType::I32),
        ("_u32", PrimitiveType::U32),
        ("_i16", PrimitiveType::I16),
        ("_u16", PrimitiveType::U16),
        ("_i8", PrimitiveType::I8),
        ("_u8", PrimitiveType::U8),
    ]
    .into_iter()
    .find_map(|(suffix, primitive)| literal.ends_with(suffix).then_some(primitive))
}

fn float_suffix_type(literal: &str) -> Option<PrimitiveType> {
    if literal.ends_with("_f32") {
        Some(PrimitiveType::F32)
    } else if literal.ends_with("_f64") {
        Some(PrimitiveType::F64)
    } else {
        None
    }
}

fn parse_integer(literal: &str) -> Option<u128> {
    let digits = literal.split('_').next().unwrap_or(literal);
    if literal.contains('_')
        && !literal
            .as_bytes()
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || *byte == b'_')
    {
        return None;
    }
    let normalized = literal.replace('_', "");
    let numeric = normalized
        .split_once(['i', 'u'])
        .map_or(normalized.as_str(), |(value, _)| value);
    let (radix, value) = if let Some(value) = numeric
        .strip_prefix("0x")
        .or_else(|| numeric.strip_prefix("0X"))
    {
        (16, value)
    } else if let Some(value) = numeric
        .strip_prefix("0o")
        .or_else(|| numeric.strip_prefix("0O"))
    {
        (8, value)
    } else if let Some(value) = numeric
        .strip_prefix("0b")
        .or_else(|| numeric.strip_prefix("0B"))
    {
        (2, value)
    } else {
        (10, numeric)
    };
    let _ = digits;
    u128::from_str_radix(value, radix).ok()
}

fn stable_pair(
    left: &CanonicalType,
    right: &CanonicalType,
    max_depth: usize,
) -> (CanonicalType, CanonicalType) {
    let left_bytes = left.canonical_bytes(max_depth).unwrap_or_default();
    let right_bytes = right.canonical_bytes(max_depth).unwrap_or_default();
    if left_bytes <= right_bytes {
        (left.clone(), right.clone())
    } else {
        (right.clone(), left.clone())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StoredType {
    Canonical(CanonicalType),
    Nominal {
        symbol: Box<str>,
        arguments: Box<[StoredType]>,
    },
    Tuple(Box<[StoredType]>),
    Array {
        element: Box<StoredType>,
        length: u64,
    },
    Boxed(Box<StoredType>),
}

impl StoredType {
    pub fn nominal<I>(symbol: impl Into<Box<str>>, arguments: I) -> Self
    where
        I: IntoIterator<Item = StoredType>,
    {
        Self::Nominal {
            symbol: symbol.into(),
            arguments: arguments.into_iter().collect(),
        }
    }

    pub fn boxed(inner: StoredType) -> Self {
        Self::Boxed(Box::new(inner))
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NominalDefinition {
    symbol: Box<str>,
    external_layout: bool,
    fields: Box<[StoredType]>,
}

impl NominalDefinition {
    pub fn new<I>(symbol: impl Into<Box<str>>, external_layout: bool, fields: I) -> Self
    where
        I: IntoIterator<Item = StoredType>,
    {
        Self {
            symbol: symbol.into(),
            external_layout,
            fields: fields.into_iter().collect(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct StorageValidation {
    checker: TypeChecker,
}

impl StorageValidation {
    pub fn diagnostic_codes(&self) -> Vec<&'static str> {
        self.checker.diagnostic_codes()
    }

    pub fn diagnostics(&self) -> &[TypeDiagnostic] {
        self.checker.diagnostics()
    }

    pub fn is_build_accepted(&self) -> bool {
        self.checker.is_build_accepted()
    }
}

pub fn validate_storage(
    definitions: &[NominalDefinition],
    limits: TypeLimits,
) -> StorageValidation {
    let mut checker = TypeChecker::new(limits, CheckMode::Build)
        .expect("TypeLimits can only be constructed when valid");
    validate_storage_into(definitions, &mut checker);
    StorageValidation { checker }
}

fn validate_storage_into(definitions: &[NominalDefinition], checker: &mut TypeChecker) {
    let mut summaries = BTreeMap::new();
    for definition in definitions {
        if !checker.charge_operations(1) {
            return;
        }
        summaries.insert(definition.symbol.as_ref(), StorageSummary::default());
    }
    // Least fixed point: only parameters which reach actual inline fields
    // propagate storage through a nominal application. Phantom and boxed
    // parameters therefore never manufacture edges in the storage graph.
    loop {
        let mut changed = false;
        for definition in definitions {
            if !checker.charge_operations(1) {
                return;
            }
            let mut summary = StorageSummary::default();
            if !definition.external_layout {
                for field in &definition.fields {
                    storage_summary(
                        StorageRef::Stored(field),
                        &summaries,
                        &mut summary,
                        checker,
                        1,
                    );
                    if checker.exhausted {
                        return;
                    }
                }
            }
            if summaries[definition.symbol.as_ref()] != summary {
                summaries.insert(definition.symbol.as_ref(), summary);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    // Of several types that hold each other, the first one in the files has the error.
    let mut roots = summaries.keys().copied().collect::<Vec<_>>();
    roots.sort_by_key(|root| checker.place(root).to_owned());
    for root in &roots {
        let mut pending = vec![*root];
        let mut visited = BTreeSet::new();
        while let Some(current) = pending.pop() {
            if !checker.charge_operations(1) {
                return;
            }
            if !visited.insert(current) {
                continue;
            }
            if let Some(summary) = summaries.get(current) {
                for next in &summary.nominals {
                    if !checker.charge_operations(1) {
                        return;
                    }
                    if next.as_ref() == *root {
                        checker.emit("T3006", root, None, None, true);
                        return;
                    }
                    pending.push(next.as_ref());
                }
            }
        }
    }
}

#[derive(Default, Eq, PartialEq)]
struct StorageSummary {
    nominals: BTreeSet<Box<str>>,
    parameters: BTreeSet<u32>,
}

#[derive(Clone, Copy)]
enum StorageRef<'a> {
    Stored(&'a StoredType),
    Canonical(&'a CanonicalType),
}

fn storage_summary(
    ty: StorageRef<'_>,
    summaries: &BTreeMap<&str, StorageSummary>,
    output: &mut StorageSummary,
    checker: &mut TypeChecker,
    depth: usize,
) {
    if depth > checker.limits.max_type_depth {
        checker.exhaust(TypeLimit::TypeDepth);
        return;
    }
    if !checker.charge_operations(1) {
        return;
    }
    match ty {
        StorageRef::Stored(StoredType::Canonical(ty)) => {
            storage_summary(StorageRef::Canonical(ty), summaries, output, checker, depth)
        }
        StorageRef::Stored(StoredType::Boxed(_)) => {}
        StorageRef::Canonical(CanonicalType::Primitive(_) | CanonicalType::Function { .. }) => {}
        StorageRef::Canonical(CanonicalType::Parameter { ordinal }) => {
            output.parameters.insert(*ordinal);
        }
        StorageRef::Stored(StoredType::Nominal { symbol, arguments }) => storage_nominal_summary(
            symbol,
            arguments.iter().map(StorageRef::Stored),
            summaries,
            output,
            checker,
            depth,
        ),
        StorageRef::Canonical(CanonicalType::Nominal { symbol, arguments }) => {
            storage_nominal_summary(
                symbol,
                arguments.iter().map(StorageRef::Canonical),
                summaries,
                output,
                checker,
                depth,
            )
        }
        StorageRef::Stored(StoredType::Tuple(elements)) => {
            for element in elements {
                storage_summary(
                    StorageRef::Stored(element),
                    summaries,
                    output,
                    checker,
                    depth + 1,
                );
                if checker.exhausted {
                    return;
                }
            }
        }
        StorageRef::Canonical(CanonicalType::Tuple(elements)) => {
            for element in elements {
                storage_summary(
                    StorageRef::Canonical(element),
                    summaries,
                    output,
                    checker,
                    depth + 1,
                );
                if checker.exhausted {
                    return;
                }
            }
        }
        StorageRef::Stored(StoredType::Array { element, .. }) => storage_summary(
            StorageRef::Stored(element),
            summaries,
            output,
            checker,
            depth + 1,
        ),
        StorageRef::Canonical(CanonicalType::Array { element, .. }) => storage_summary(
            StorageRef::Canonical(element),
            summaries,
            output,
            checker,
            depth + 1,
        ),
    }
}

fn storage_nominal_summary<'a>(
    symbol: &str,
    arguments: impl Iterator<Item = StorageRef<'a>>,
    summaries: &BTreeMap<&str, StorageSummary>,
    output: &mut StorageSummary,
    checker: &mut TypeChecker,
    depth: usize,
) {
    if PRELUDE_NOMINAL_TYPES
        .iter()
        .any(|nominal| nominal.name == "Box" && nominal.symbol == symbol)
    {
        return;
    }
    output.nominals.insert(symbol.into());
    for (ordinal, argument) in arguments.enumerate() {
        if !checker.charge_operations(1) {
            return;
        }
        // Unknown/external catalogs remain conservative. Source catalogs
        // include every user declaration; Option/Result store all parameters.
        if summaries.get(symbol).is_none_or(|summary| {
            u32::try_from(ordinal).is_ok_and(|ordinal| summary.parameters.contains(&ordinal))
        }) {
            storage_summary(argument, summaries, output, checker, depth + 1);
            if checker.exhausted {
                return;
            }
        }
    }
}

fn stored_type(template: &TypeTemplate) -> Result<StoredType, TypeError> {
    Ok(match template {
        TypeTemplate::Canonical(ty) => StoredType::Canonical(ty.clone()),
        TypeTemplate::Parameter(ordinal) => {
            StoredType::Canonical(CanonicalType::Parameter { ordinal: *ordinal })
        }
        TypeTemplate::Nominal { symbol, arguments }
            if PRELUDE_NOMINAL_TYPES
                .iter()
                .any(|nominal| nominal.name == "Box" && nominal.symbol == symbol.as_ref()) =>
        {
            let [inner] = arguments.as_ref() else {
                return Err(TypeError::InvalidCanonicalType);
            };
            StoredType::boxed(stored_type(inner)?)
        }
        TypeTemplate::Nominal { symbol, arguments } => StoredType::nominal(
            symbol.clone(),
            arguments
                .iter()
                .map(stored_type)
                .collect::<Result<Box<[_]>, _>>()?,
        ),
        TypeTemplate::Tuple(elements) => StoredType::Tuple(
            elements
                .iter()
                .map(stored_type)
                .collect::<Result<Box<[_]>, _>>()?,
        ),
        TypeTemplate::Array { element, length } => StoredType::Array {
            element: Box::new(stored_type(element)?),
            length: *length,
        },
    })
}

fn storage_definitions(
    definitions: &[EqualityDefinition],
) -> Result<Vec<NominalDefinition>, TypeError> {
    definitions
        .iter()
        .map(|definition| {
            Ok(NominalDefinition::new(
                definition.symbol.clone(),
                definition.excluded,
                definition
                    .fields
                    .iter()
                    .map(stored_type)
                    .collect::<Result<Box<[_]>, _>>()?,
            ))
        })
        .collect()
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PublicDeclaration {
    symbol: Box<str>,
    public: bool,
    ty: CanonicalType,
}

impl PublicDeclaration {
    pub fn new(symbol: impl Into<Box<str>>, public: bool, ty: CanonicalType) -> Self {
        Self {
            symbol: symbol.into(),
            public,
            ty,
        }
    }
}

pub fn provisional_interface_fingerprint(
    declarations: &[PublicDeclaration],
    max_depth: usize,
) -> Result<String, TypeError> {
    let mut public = declarations
        .iter()
        .filter(|declaration| declaration.public)
        .collect::<Vec<_>>();
    public.sort_by(|left, right| left.symbol.cmp(&right.symbol));
    let mut digest = Sha256::new();
    digest.update(b"anvl:provisional-interface:1");
    digest.update([0]);
    for declaration in public {
        digest.update(declaration.symbol.as_bytes());
        digest.update([0]);
        digest.update(declaration.ty.canonical_bytes(max_depth)?);
        digest.update([0]);
    }
    Ok(sha256_text(digest.finalize().as_ref()))
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckedDeclaration {
    symbol: Box<str>,
    ty: Option<CanonicalType>,
}

impl CheckedDeclaration {
    pub fn symbol(&self) -> &str {
        &self.symbol
    }

    pub const fn ty(&self) -> Option<&CanonicalType> {
        self.ty.as_ref()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConstValue {
    Unit,
    Bool(bool),
    Signed(i128),
    Unsigned(u128),
    F32(u32),
    F64(u64),
    Char(char),
    Tuple(Box<[Arc<ConstValue>]>),
    Array(Box<[Arc<ConstValue>]>),
    Record {
        symbol: Box<str>,
        fields: Box<[(Box<str>, Arc<ConstValue>)]>,
    },
    Variant {
        symbol: Box<str>,
        name: Box<str>,
        fields: VariantConstFields,
    },
}

type VariantConstFields = Box<[(Option<Box<str>>, Arc<ConstValue>)]>;

#[derive(Clone, Debug)]
pub struct CheckedConstant {
    symbol: Box<str>,
    ty: CanonicalType,
    value: Arc<ConstValue>,
}

impl CheckedConstant {
    /// The immutable result of bounded checking, never a runtime initializer.
    pub fn value(&self) -> &ConstValue {
        &self.value
    }

    pub fn symbol(&self) -> &str {
        &self.symbol
    }

    pub const fn ty(&self) -> Option<&CanonicalType> {
        Some(&self.ty)
    }

    pub fn as_bool(&self) -> Option<bool> {
        match &*self.value {
            ConstValue::Bool(value) => Some(*value),
            _ => None,
        }
    }

    pub fn as_signed(&self) -> Option<i128> {
        match &*self.value {
            ConstValue::Signed(value) => Some(*value),
            _ => None,
        }
    }

    pub fn as_unsigned(&self) -> Option<u128> {
        match &*self.value {
            ConstValue::Unsigned(value) => Some(*value),
            _ => None,
        }
    }

    pub fn as_f32_bits(&self) -> Option<u32> {
        match &*self.value {
            ConstValue::F32(bits) => Some(*bits),
            _ => None,
        }
    }

    pub fn as_f64_bits(&self) -> Option<u64> {
        match &*self.value {
            ConstValue::F64(bits) => Some(*bits),
            _ => None,
        }
    }

    pub fn as_char(&self) -> Option<char> {
        match &*self.value {
            ConstValue::Char(value) => Some(*value),
            _ => None,
        }
    }

    pub fn is_aggregate(&self) -> bool {
        matches!(
            &*self.value,
            ConstValue::Unit
                | ConstValue::Tuple(_)
                | ConstValue::Array(_)
                | ConstValue::Record { .. }
                | ConstValue::Variant { .. }
        )
    }

    pub fn kind(&self) -> &'static str {
        match &*self.value {
            ConstValue::Unit => "unit",
            ConstValue::Bool(_) => "bool",
            ConstValue::Signed(_) => "signed",
            ConstValue::Unsigned(_) => "unsigned",
            ConstValue::F32(_) => "f32",
            ConstValue::F64(_) => "f64",
            ConstValue::Char(_) => "char",
            ConstValue::Tuple(_) => "tuple",
            ConstValue::Array(_) => "array",
            ConstValue::Record { .. } => "record",
            ConstValue::Variant { .. } => "variant",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ConstMetrics {
    pub operation_steps: usize,
    pub dependency_edges: usize,
    pub materialized_value_nodes: usize,
    pub maximum_expression_depth: usize,
    pub causal_path_entries: usize,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct PatternMetrics {
    pub matches: usize,
    pub arms: usize,
    pub specialization_steps: usize,
    pub maximum_live_matrix_cells: usize,
    pub maximum_pattern_depth: usize,
    pub witness_nodes: usize,
    pub witnesses: usize,
}

#[derive(Clone, Copy, Eq, PartialEq)]
/// The closed language effect set, stored without an allocation.
pub struct ClosedEffects {
    values: [Effect; 3],
    len: u8,
}

impl Default for ClosedEffects {
    fn default() -> Self {
        Self {
            values: [Effect::Alloc; 3],
            len: 0,
        }
    }
}

impl FromIterator<Effect> for ClosedEffects {
    fn from_iter<T: IntoIterator<Item = Effect>>(effects: T) -> Self {
        let mut result = Self::default();
        for effect in effects {
            if !result.as_slice().contains(&effect) {
                result.values[usize::from(result.len)] = effect;
                result.len += 1;
            }
        }
        result.values[..usize::from(result.len)].sort();
        result
    }
}

impl From<BTreeSet<Effect>> for ClosedEffects {
    fn from(effects: BTreeSet<Effect>) -> Self {
        effects.into_iter().collect()
    }
}

impl ClosedEffects {
    pub fn as_slice(&self) -> &[Effect] {
        &self.values[..usize::from(self.len)]
    }
}

impl fmt::Debug for ClosedEffects {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.as_slice().fmt(formatter)
    }
}

#[cfg(test)]
mod closed_effect_tests {
    use super::*;

    #[test]
    fn compact_effects_sort_deduplicate_and_keep_every_member() {
        let effects: ClosedEffects = [
            Effect::Panic,
            Effect::Io,
            Effect::Panic,
            Effect::Alloc,
            Effect::Io,
        ]
        .into_iter()
        .collect();
        assert_eq!(
            effects.as_slice(),
            &[Effect::Alloc, Effect::Io, Effect::Panic]
        );
        assert!(ClosedEffects::default().as_slice().is_empty());
        assert_eq!(
            [Effect::Io]
                .into_iter()
                .collect::<ClosedEffects>()
                .as_slice(),
            &[Effect::Io]
        );
    }
}

#[derive(Clone)]
pub struct CheckedExpression {
    id: ExpressionLabel,
    ty: Arc<CanonicalType>,
    effects: ClosedEffects,
}

impl PartialEq for CheckedExpression {
    fn eq(&self, other: &Self) -> bool {
        self.key() == other.key()
            && self.id == other.id
            && self.ty == other.ty
            && self.effects == other.effects
    }
}
impl Eq for CheckedExpression {}
impl fmt::Debug for CheckedExpression {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("CheckedExpression")
            .field("key", &self.key())
            .field("id", &self.id)
            .field("ty", &self.ty)
            .field("effects", &self.effects)
            .finish()
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum CheckedOperationKind {
    Copy,
    Move,
    Drop,
    ReplacementDrop,
}

#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct CheckedOperation {
    source_id: Option<SourceExpressionId>,
    expression: ExpressionLabel,
    kind: CheckedOperationKind,
    subject: Box<str>,
}

impl CheckedOperation {
    pub const fn source_id(&self) -> Option<SourceExpressionId> {
        self.source_id
    }

    pub fn expression(&self) -> &str {
        self.expression.as_str()
    }

    pub const fn kind(&self) -> CheckedOperationKind {
        self.kind
    }

    pub fn subject(&self) -> &str {
        &self.subject
    }
}

impl CheckedExpression {
    pub fn key(&self) -> SourceExpressionId {
        self.id.source_key().expect("checked source expression")
    }

    pub fn id(&self) -> &str {
        self.id.as_str()
    }

    pub fn ty(&self) -> &CanonicalType {
        &self.ty
    }

    pub fn effects(&self) -> &[Effect] {
        self.effects.as_slice()
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CheckedScalarLiteral {
    Bool(bool),
    Character(char),
    I8(i8),
    I16(i16),
    I32(i32),
    I64(i64),
    I128(i128),
    U8(u8),
    U16(u16),
    U32(u32),
    U64(u64),
    U128(u128),
    F32(u32),
    F64(u64),
    Usize32(u32),
    Usize64(u64),
}

impl CheckedScalarLiteral {
    fn integer(ty: &CanonicalType, value: u128, pointer_width: u16) -> Option<Self> {
        match ty {
            CanonicalType::Primitive(PrimitiveType::I8) => {
                i8::try_from(value).ok().map(CheckedScalarLiteral::I8)
            }
            CanonicalType::Primitive(PrimitiveType::I16) => {
                i16::try_from(value).ok().map(CheckedScalarLiteral::I16)
            }
            CanonicalType::Primitive(PrimitiveType::I32) => {
                i32::try_from(value).ok().map(CheckedScalarLiteral::I32)
            }
            CanonicalType::Primitive(PrimitiveType::I64) => {
                i64::try_from(value).ok().map(CheckedScalarLiteral::I64)
            }
            CanonicalType::Primitive(PrimitiveType::I128) => {
                i128::try_from(value).ok().map(CheckedScalarLiteral::I128)
            }
            CanonicalType::Primitive(PrimitiveType::U8) => {
                u8::try_from(value).ok().map(CheckedScalarLiteral::U8)
            }
            CanonicalType::Primitive(PrimitiveType::U16) => {
                u16::try_from(value).ok().map(CheckedScalarLiteral::U16)
            }
            CanonicalType::Primitive(PrimitiveType::U32) => {
                u32::try_from(value).ok().map(CheckedScalarLiteral::U32)
            }
            CanonicalType::Primitive(PrimitiveType::U64) => {
                u64::try_from(value).ok().map(CheckedScalarLiteral::U64)
            }
            CanonicalType::Primitive(PrimitiveType::U128) => Some(Self::U128(value)),
            CanonicalType::Primitive(PrimitiveType::F32) => {
                Some(Self::F32((value as f32).to_bits()))
            }
            CanonicalType::Primitive(PrimitiveType::F64) => {
                Some(Self::F64((value as f64).to_bits()))
            }
            CanonicalType::Primitive(PrimitiveType::Usize) => match pointer_width {
                32 => u32::try_from(value).ok().map(CheckedScalarLiteral::Usize32),
                64 => u64::try_from(value).ok().map(CheckedScalarLiteral::Usize64),
                _ => None,
            },
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckedFieldAssignment {
    pub root: CheckedBinderDescriptor,
    pub root_type: CanonicalType,
    pub field_ordinals: Box<[u32]>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CheckedPlaceProjection {
    Field(u32),
    Index(SourceExpressionId),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckedIndexedPlace {
    pub root: CheckedBinderDescriptor,
    pub root_type: CanonicalType,
    pub projections: Box<[CheckedPlaceProjection]>,
    pub bounds_panic: bool,
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct CheckedBinderDescriptor {
    owner_symbol: Arc<str>,
    scope_ordinal: u32,
    binder_ordinal: u32,
}

impl CheckedBinderDescriptor {
    fn new(owner_symbol: &str, scope_ordinal: u32, binder_ordinal: u32) -> Self {
        Self {
            owner_symbol: owner_symbol.into(),
            scope_ordinal,
            binder_ordinal,
        }
    }

    pub fn owner_symbol(&self) -> &str {
        &self.owner_symbol
    }

    pub const fn scope_ordinal(&self) -> u32 {
        self.scope_ordinal
    }

    pub const fn binder_ordinal(&self) -> u32 {
        self.binder_ordinal
    }
}

/// Checked constructor identity/shape, never re-resolved by spelling in lowering.
/// Children remain in the bound source tree, avoiding quadratic nested snapshots.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CheckedMatchPattern {
    Wildcard,
    Literal(CheckedScalarLiteral),
    Text(Box<str>),
    Bind(CheckedBinderDescriptor),
    Unit,
    Tuple,
    Record {
        symbol: Box<str>,
        variant: Option<u32>,
        field_count: u32,
        ordinals: Box<[u32]>,
    },
    Variant {
        symbol: Box<str>,
        ordinal: u32,
        tuple_payload: bool,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckedVariantConstructor {
    pub symbol: Box<str>,
    pub ordinal: u32,
    pub tuple_payload: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CheckedTextQuery {
    ByteLen,
    ScalarCount,
    ScalarAt,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CheckedBuiltinCall {
    Box,
    TryBox,
    Unbox,
    /// `unbox(b)` without `take`: what the box holds, read where it is.
    Contents,
    TextClone,
    TryTextClone,
    TextFromChar,
    TextConcat,
    TryTextConcat,
    TextSlice,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CheckedContractPhase {
    Requires,
    Ensures,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CheckedContract {
    phase: CheckedContractPhase,
    proved: bool,
}

impl CheckedContract {
    pub const fn phase(self) -> CheckedContractPhase {
        self.phase
    }

    pub const fn proved(self) -> bool {
        self.proved
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct CheckedLoweringFacts {
    contracts: BTreeMap<SourceExpressionId, CheckedContract>,
    match_patterns: BTreeMap<SourceExpressionId, CheckedMatchPattern>,
    parameter_copy: BTreeMap<Box<str>, Box<[bool]>>,
    literals: BTreeMap<SourceExpressionId, CheckedScalarLiteral>,
    conversions: BTreeMap<SourceExpressionId, CheckedConversion>,
    text_literals: BTreeMap<SourceExpressionId, Box<str>>,
    record_fields: BTreeMap<SourceExpressionId, Box<[u32]>>,
    field_projections: BTreeMap<SourceExpressionId, u32>,
    binders: BTreeMap<SourceExpressionId, CheckedBinderDescriptor>,
    contract_results: BTreeMap<Box<str>, CheckedBinderDescriptor>,
    local_reads: BTreeMap<SourceExpressionId, CheckedBinderDescriptor>,
    constant_reads: BTreeMap<SourceExpressionId, Box<str>>,
    assignment_targets: BTreeMap<SourceExpressionId, CheckedBinderDescriptor>,
    index_assignment_targets: BTreeMap<SourceExpressionId, (CheckedBinderDescriptor, bool)>,
    field_assignment_targets: BTreeMap<SourceExpressionId, CheckedFieldAssignment>,
    indexed_places: BTreeMap<SourceExpressionId, CheckedIndexedPlace>,
    direct_calls: BTreeMap<SourceExpressionId, Box<str>>,
    function_uses: BTreeMap<SourceExpressionId, CheckedFunctionUse>,
    function_arities: BTreeMap<Box<str>, usize>,
    function_values: BTreeMap<SourceExpressionId, Box<str>>,
    builtin_function_values: BTreeMap<Box<str>, (CanonicalType, CheckedTextQuery)>,
    function_view_inputs: BTreeMap<SourceExpressionId, CanonicalType>,
    indirect_calls: BTreeMap<SourceExpressionId, CanonicalType>,
    variant_constructors: BTreeMap<SourceExpressionId, CheckedVariantConstructor>,
    postfix_types: BTreeMap<SourceExpressionId, CanonicalType>,
    text_queries: BTreeMap<SourceExpressionId, CheckedTextQuery>,
    builtin_calls: BTreeMap<SourceExpressionId, CheckedBuiltinCall>,
}

impl CheckedLoweringFacts {
    pub fn conversion(&self, expression: &SourceExpressionId) -> Option<&CheckedConversion> {
        self.conversions.get(expression)
    }
    pub fn function_use(&self, expression: &SourceExpressionId) -> Option<&CheckedFunctionUse> {
        self.function_uses.get(expression)
    }
    pub fn function_uses(&self) -> impl Iterator<Item = &CheckedFunctionUse> {
        self.function_uses.values()
    }
    pub fn function_arity(&self, definition: &str) -> Option<usize> {
        self.function_arities.get(definition).copied()
    }
    pub fn function_arities(&self) -> impl Iterator<Item = (&str, usize)> {
        self.function_arities
            .iter()
            .map(|(symbol, arity)| (symbol.as_ref(), *arity))
    }
    pub fn builtin_function_values(
        &self,
    ) -> impl Iterator<Item = (&str, &CanonicalType, CheckedTextQuery)> {
        self.builtin_function_values
            .iter()
            .map(|(symbol, (ty, query))| (symbol.as_ref(), ty, *query))
    }
    pub fn builtin_function_type(&self, symbol: &str) -> Option<&CanonicalType> {
        self.builtin_function_values.get(symbol).map(|(ty, _)| ty)
    }
    pub fn function_view_input(&self, expression: &SourceExpressionId) -> Option<&CanonicalType> {
        self.function_view_inputs.get(expression)
    }
    pub fn function_value(&self, expression: &SourceExpressionId) -> Option<&str> {
        self.function_values.get(expression).map(AsRef::as_ref)
    }
    pub fn indirect_call(&self, expression: &SourceExpressionId) -> Option<&CanonicalType> {
        self.indirect_calls.get(expression)
    }
    pub fn contract_result(&self, symbol: &str) -> Option<&CheckedBinderDescriptor> {
        self.contract_results.get(symbol)
    }
    pub fn contract(&self, clause: &SourceExpressionId) -> Option<CheckedContract> {
        self.contracts.get(clause).copied()
    }
    pub fn builtin_call(&self, expression: &SourceExpressionId) -> Option<CheckedBuiltinCall> {
        self.builtin_calls.get(expression).copied()
    }
    pub fn text_query(&self, expression: &SourceExpressionId) -> Option<CheckedTextQuery> {
        self.text_queries.get(expression).copied()
    }
    pub fn postfix_type(&self, suffix: &SourceExpressionId) -> Option<&CanonicalType> {
        self.postfix_types.get(suffix)
    }
    pub fn variant_constructor(
        &self,
        expression: &SourceExpressionId,
    ) -> Option<&CheckedVariantConstructor> {
        self.variant_constructors.get(expression)
    }
    pub fn match_pattern(&self, pattern: &SourceExpressionId) -> Option<&CheckedMatchPattern> {
        self.match_patterns.get(pattern)
    }

    /// Ownership-checker results in declaration parameter order. Consumers must
    /// require an accepted checked graph; absence is not a conservative guess.
    pub fn parameter_copy(&self, function: &str) -> Option<&[bool]> {
        self.parameter_copy.get(function).map(AsRef::as_ref)
    }

    pub fn text_literal(&self, expression: &SourceExpressionId) -> Option<&str> {
        self.text_literals.get(expression).map(AsRef::as_ref)
    }

    /// Declaration ordinals in source evaluation order, after complete field checking.
    pub fn record_fields(&self, expression: &SourceExpressionId) -> Option<&[u32]> {
        self.record_fields.get(expression).map(AsRef::as_ref)
    }

    pub fn field_projection(&self, expression: &SourceExpressionId) -> Option<u32> {
        self.field_projections.get(expression).copied()
    }
    pub fn literal(&self, expression: &SourceExpressionId) -> Option<CheckedScalarLiteral> {
        self.literals.get(expression).copied()
    }

    pub fn binder(&self, declaration: &SourceExpressionId) -> Option<&CheckedBinderDescriptor> {
        self.binders.get(declaration)
    }

    pub fn local_read(&self, expression: &SourceExpressionId) -> Option<&CheckedBinderDescriptor> {
        self.local_reads.get(expression)
    }

    pub fn constant_read(&self, expression: &SourceExpressionId) -> Option<&str> {
        self.constant_reads.get(expression).map(AsRef::as_ref)
    }

    /// The checked root binder, not a spelling that a later stage must resolve again.
    /// Projected places are deliberately absent from the bounded scalar elaboration slice.
    pub fn assignment_target(
        &self,
        statement: &SourceExpressionId,
    ) -> Option<&CheckedBinderDescriptor> {
        self.assignment_targets.get(statement)
    }

    /// Checked single-index fixed-array root; other projected places are absent.
    /// The boolean records whether designation contributes a bounds panic effect.
    pub fn index_assignment_target(
        &self,
        statement: &SourceExpressionId,
    ) -> Option<&(CheckedBinderDescriptor, bool)> {
        self.index_assignment_targets.get(statement)
    }

    pub fn field_assignment_target(
        &self,
        statement: &SourceExpressionId,
    ) -> Option<&CheckedFieldAssignment> {
        self.field_assignment_targets.get(statement)
    }

    pub fn indexed_place(&self, statement: &SourceExpressionId) -> Option<&CheckedIndexedPlace> {
        self.indexed_places.get(statement)
    }

    pub fn direct_call(&self, expression: &SourceExpressionId) -> Option<&str> {
        self.direct_calls.get(expression).map(AsRef::as_ref)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CheckedVariantShape {
    Unit,
    Tuple(Box<[CanonicalType]>),
    Record(Box<[CanonicalType]>),
}

pub type CheckedDeclarationFields = Box<[(Box<str>, CanonicalType)]>;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CheckedDeclarationShape {
    Record(CheckedDeclarationFields),
    Enum(Box<[(Box<str>, CheckedDeclarationPayload)]>),
    Opaque,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CheckedDeclarationPayload {
    Unit,
    Tuple(Box<[CanonicalType]>),
    Record(CheckedDeclarationFields),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CheckedNominalShape {
    Record(Box<[CanonicalType]>),
    Enum(Box<[CheckedVariantShape]>),
    Opaque,
}

type SourceSnapshots = BTreeMap<(Box<str>, Box<str>), Box<str>>;

/// Immutable source/target binding minted only by an accepted type check.
/// This contains no solver state and is not by itself a nominal admission context.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckedSourceBinding {
    snapshots: Arc<SourceSnapshots>,
    target_pointer_width: u16,
    trusted_log_stream: Option<TrustedLogStream>,
}

impl CheckedSourceBinding {
    pub fn matches(&self, input: ModuleInput<'_>, target_pointer_width: u16) -> bool {
        self.target_pointer_width == target_pointer_width
            && self
                .snapshots
                .get(&(input.package_id.into(), input.module_path.into()))
                .is_some_and(|expected| {
                    expected == &source_snapshot(input, self.trusted_log_stream.as_ref())
                })
    }

    /// Declaration identity only, never host permission.
    pub fn trusted_log_stream(&self) -> Option<&TrustedLogStream> {
        self.trusted_log_stream.as_ref()
    }
}

#[derive(Clone, Debug)]
pub struct CheckedGraph {
    target_pointer_width: u16,
    nominal_definitions: Arc<[pattern::Definition]>,
    nominal_type_depth: usize,
    declarations: Box<[CheckedDeclaration]>,
    constants: Box<[CheckedConstant]>,
    operators: Vec<TypedOperator>,
    expressions: Box<[CheckedExpression]>,
    operations: Vec<CheckedOperation>,
    diagnostics: Box<[TypeDiagnostic]>,
    holes: Box<[HoleObligation]>,
    build_accepted: bool,
    metrics: TypeMetrics,
    const_metrics: ConstMetrics,
    pattern_metrics: PatternMetrics,
    effect_metrics: EffectMetrics,
    lowering_facts: CheckedLoweringFacts,
    source_snapshots: Arc<SourceSnapshots>,
    trusted_log_stream: Option<TrustedLogStream>,
    external_functions: BTreeMap<Box<str>, LogStreamOperation>,
}

impl CheckedGraph {
    pub fn source_binding(&self) -> Option<CheckedSourceBinding> {
        self.build_accepted.then(|| CheckedSourceBinding {
            snapshots: self.source_snapshots.clone(),
            target_pointer_width: self.target_pointer_width,
            trusted_log_stream: self.trusted_log_stream.clone(),
        })
    }

    /// Available only after an accepted check; this does not grant live I/O.
    pub fn trusted_log_stream(&self) -> Option<&TrustedLogStream> {
        self.build_accepted
            .then_some(self.trusted_log_stream.as_ref())
            .flatten()
    }

    pub fn external_function(&self, symbol: &str) -> Option<LogStreamOperation> {
        self.build_accepted
            .then(|| self.external_functions.get(symbol).copied())
            .flatten()
    }

    pub const fn target_pointer_width(&self) -> u16 {
        self.target_pointer_width
    }

    /// Complete declaration metadata with canonical parameter ordinals.
    /// Available only from an accepted checker; not a runtime validation witness.
    pub fn nominal_declaration(&self, symbol: &str) -> Option<(u32, CheckedDeclarationShape)> {
        if !self.build_accepted {
            return None;
        }
        pattern::nominal_declaration(&self.nominal_definitions, symbol)
    }
    /// Declared field order and instantiated variant shapes, never inferred
    /// from executable constructors. This is not a runtime identity binding.
    pub fn nominal_shape(&self, ty: &CanonicalType) -> Option<CheckedNominalShape> {
        if !self.build_accepted || ty.canonical_bytes(self.nominal_type_depth).is_err() {
            return None;
        }
        let shape = pattern::nominal_shape(&self.nominal_definitions, ty)?;
        let fields_fit = |fields: &[CanonicalType]| {
            fields
                .iter()
                .all(|field| field.canonical_bytes(self.nominal_type_depth).is_ok())
        };
        let fits = match &shape {
            CheckedNominalShape::Record(fields) => fields_fit(fields),
            CheckedNominalShape::Enum(variants) => variants.iter().all(|variant| match variant {
                CheckedVariantShape::Unit => true,
                CheckedVariantShape::Tuple(fields) | CheckedVariantShape::Record(fields) => {
                    fields_fit(fields)
                }
            }),
            CheckedNominalShape::Opaque => true,
        };
        fits.then_some(shape)
    }

    pub fn declarations(&self) -> &[CheckedDeclaration] {
        &self.declarations
    }

    pub fn declaration(&self, symbol: &str) -> Option<&CheckedDeclaration> {
        self.declarations
            .binary_search_by(|declaration| declaration.symbol.as_ref().cmp(symbol))
            .ok()
            .map(|index| &self.declarations[index])
    }

    pub fn diagnostics(&self) -> &[TypeDiagnostic] {
        &self.diagnostics
    }

    pub fn constant(&self, symbol: &str) -> Option<&CheckedConstant> {
        self.constants
            .binary_search_by(|constant| constant.symbol.as_ref().cmp(symbol))
            .ok()
            .map(|index| &self.constants[index])
    }

    pub fn constants(&self) -> &[CheckedConstant] {
        &self.constants
    }

    pub const fn constant_count(&self) -> usize {
        self.constants.len()
    }

    pub const fn const_metrics(&self) -> ConstMetrics {
        self.const_metrics
    }

    pub const fn pattern_metrics(&self) -> PatternMetrics {
        self.pattern_metrics
    }

    pub const fn effect_metrics(&self) -> EffectMetrics {
        self.effect_metrics
    }

    pub fn operators(&self) -> &[TypedOperator] {
        &self.operators
    }

    pub fn expressions(&self) -> &[CheckedExpression] {
        &self.expressions
    }

    pub fn source_expression(&self, id: &SourceExpressionId) -> Option<&CheckedExpression> {
        self.expressions
            .binary_search_by_key(id, |expression| expression.key())
            .ok()
            .map(|index| &self.expressions[index])
    }

    pub fn expression(&self, id: &str) -> Option<&CheckedExpression> {
        self.expressions
            .iter()
            .find(|expression| expression.id() == id)
    }

    pub fn operations(&self) -> &[CheckedOperation] {
        &self.operations
    }

    pub fn diagnostic_codes(&self) -> Vec<&'static str> {
        self.diagnostics.iter().map(TypeDiagnostic::code).collect()
    }

    pub fn holes(&self) -> &[HoleObligation] {
        &self.holes
    }

    pub const fn metrics(&self) -> TypeMetrics {
        self.metrics
    }

    pub const fn is_build_accepted(&self) -> bool {
        self.build_accepted
    }

    pub const fn lowering_facts(&self) -> &CheckedLoweringFacts {
        &self.lowering_facts
    }

    /// Number of distinct source modules considered, not an acceptance proof.
    /// Combine with acceptance, unique inputs and per-source matching when a
    /// consumer requires the complete checked source set rather than membership.
    pub fn source_count(&self) -> usize {
        self.source_snapshots.len()
    }

    pub fn matches_source(&self, input: ModuleInput<'_>) -> bool {
        self.source_snapshots
            .get(&(input.package_id.into(), input.module_path.into()))
            .is_some_and(|expected| {
                expected == &source_snapshot(input, self.trusted_log_stream.as_ref())
            })
    }
}

#[derive(Clone)]
struct SourceFunction {
    binders: Arc<BTreeMap<SourceExpressionId, CheckedBinderDescriptor>>,
    node: Option<SyntaxNode>,
    generic: GenericFunction,
    parameter_names: Box<[Box<str>]>,
    canonical: CanonicalType,
    prelude: Option<effects::PreludeOperation>,
}

#[derive(Clone, Default)]
struct SourceEnvironment {
    // Module-level tables are shared between scopes (cloning a scope must not
    // copy every module item); `values` layers local names over module values.
    values: ScopedValues,
    constant_values: Arc<BTreeMap<Box<str>, Arc<ConstValue>>>,
    constant_symbols: Arc<BTreeMap<Box<str>, Box<str>>>,
    functions: Arc<BTreeMap<Box<str>, SourceFunction>>,
    equality_definitions: Arc<[EqualityDefinition]>,
    copy_definitions: Arc<[ownership::CopyDefinition]>,
    aliases: Arc<BTreeMap<Box<str>, AliasDefinition>>,
    pattern_definitions: Arc<[pattern::Definition]>,
    pattern_names: Arc<BTreeMap<Box<str>, Box<str>>>,
    return_type: Option<CanonicalType>,
    pointer_width: u16,
    local_binders: BTreeMap<Box<str>, CheckedBinderDescriptor>,
    binder_descriptors: Arc<BTreeMap<SourceExpressionId, CheckedBinderDescriptor>>,
    loop_results: Vec<LoopExit>,
}

/// What a loop gives through `break`. The scopes inside it share the result.
#[derive(Clone)]
struct LoopExit {
    expected: Option<CanonicalType>,
    result: std::rc::Rc<std::cell::RefCell<Option<CanonicalType>>>,
    /// Whether the value of a `break` was wrong. Then the loop has no type.
    wrong: std::rc::Rc<std::cell::Cell<bool>>,
}

impl LoopExit {
    fn new(expected: Option<CanonicalType>, result: Option<CanonicalType>) -> Self {
        Self {
            expected,
            result: std::rc::Rc::new(std::cell::RefCell::new(result)),
            wrong: std::rc::Rc::default(),
        }
    }

    /// What the next `break` is asked for. An earlier one has decided what is left open.
    fn wanted(&self) -> Option<CanonicalType> {
        let expected = self.expected.as_ref()?;
        let known = self.result.borrow().clone().filter(|ty| {
            expected.is_open() && *ty != CanonicalType::Primitive(PrimitiveType::Never)
        });
        known.or_else(|| Some(expected.clone()))
    }

    /// The exit of a `while` or `for`, which gives no value.
    fn unit() -> Self {
        Self::new(None, Some(CanonicalType::Primitive(PrimitiveType::Unit)))
    }

    /// A copy whose result no longer reaches the loop.
    fn detached(&self) -> Self {
        Self::new(self.expected.clone(), self.result.borrow().clone())
    }
}

/// Value types visible in a scope: locals shadow shared module-level values.
#[derive(Clone, Default)]
struct ScopedValues {
    module: Arc<BTreeMap<Box<str>, CanonicalType>>,
    local: BTreeMap<Box<str>, CanonicalType>,
}

impl ScopedValues {
    fn get(&self, name: &str) -> Option<&CanonicalType> {
        self.local.get(name).or_else(|| self.module.get(name))
    }

    fn contains_key(&self, name: &str) -> bool {
        self.local.contains_key(name) || self.module.contains_key(name)
    }

    /// Local names first, then module names; a shadowed name appears twice.
    fn keys(&self) -> impl Iterator<Item = &Box<str>> {
        self.local.keys().chain(self.module.keys())
    }

    fn insert(&mut self, name: Box<str>, ty: CanonicalType) {
        self.local.insert(name, ty);
    }

    fn insert_module(&mut self, name: Box<str>, ty: CanonicalType) {
        Arc::make_mut(&mut self.module).insert(name, ty);
    }
}

fn syntax_kind(node: &SyntaxNode) -> Option<SyntaxKind> {
    match node.kind() {
        NodeKind::Syntax(kind) => Some(kind),
        NodeKind::Error => None,
    }
}

fn child(node: &SyntaxNode, kind: SyntaxKind) -> Option<SyntaxNode> {
    node.children()
        .find(|child| syntax_kind(child) == Some(kind))
}

fn children_vec(node: &SyntaxNode, kind: SyntaxKind) -> Vec<SyntaxNode> {
    children(node, kind).collect()
}

fn children(node: &SyntaxNode, kind: SyntaxKind) -> impl Iterator<Item = SyntaxNode> + '_ {
    node.children()
        .filter(move |child| syntax_kind(child) == Some(kind))
}

fn descendants(node: &SyntaxNode, kind: SyntaxKind, output: &mut Vec<SyntaxNode>) {
    for child in node.children() {
        if syntax_kind(&child) == Some(kind) {
            output.push(child.clone());
        }
        descendants(&child, kind, output);
    }
}

fn token_text(node: &SyntaxNode, kind: TokenKind) -> Option<&str> {
    node.first_token_text(LeafKind::Token(kind))
}

/// Two spellings with one normal form are the same name (SRC-003), so names are only
/// compared in that form.
fn normal_form(name: &str) -> Cow<'_, str> {
    if name.is_ascii() {
        name.into()
    } else {
        normalize_identifier(name).into()
    }
}

/// The name of an identifier, to compare with others.
fn identifier(node: &SyntaxNode) -> Option<Cow<'_, str>> {
    token_text(node, TokenKind::Identifier).map(normal_form)
}

/// The names of a path, to compare with others.
fn path_name(path: &SyntaxNode) -> String {
    normal_form(&path.code()).into_owned()
}

/// The declared name as it is spelled, for display.
fn declaration_name(node: &SyntaxNode) -> Option<Box<str>> {
    child(node, SyntaxKind::Identifier)
        .and_then(|identifier| token_text(&identifier, TokenKind::Identifier).map(Box::<str>::from))
}

fn generic_names(node: &SyntaxNode) -> Box<[Box<str>]> {
    child(node, SyntaxKind::GenericParams).map_or_else(Box::<[Box<str>]>::default, |parameters| {
        children(&parameters, SyntaxKind::Identifier)
            .filter_map(|name| identifier(&name).map(Box::<str>::from))
            .collect()
    })
}

fn parse_source_type(
    node: &SyntaxNode,
    module: &ResolvedModule,
    generics: &[Box<str>],
) -> Result<TypeTemplate, TypeError> {
    let kind = syntax_kind(node).ok_or(TypeError::InvalidCanonicalType)?;
    match kind {
        SyntaxKind::Type => parse_source_type(
            &node
                .children()
                .next()
                .ok_or(TypeError::InvalidCanonicalType)?,
            module,
            generics,
        ),
        SyntaxKind::PrimaryType => {
            if let Some(tuple) = child(node, SyntaxKind::TupleType) {
                return parse_source_type(&tuple, module, generics);
            }
            if let Some(array) = child(node, SyntaxKind::ArrayType) {
                return parse_source_type(&array, module, generics);
            }
            // Only a variable can leave a part of its type open. Others have been refused.
            let blank = LeafKind::Token(TokenKind::Underscore);
            if node.direct_tokens().any(|token| token.leaf_kind() == blank) {
                return Ok(TypeTemplate::Canonical(OPEN));
            }
            let path = child(node, SyntaxKind::Path).ok_or(TypeError::InvalidCanonicalType)?;
            let name = path_name(&path);
            if let Some(ordinal) = generics.iter().position(|generic| generic.as_ref() == name) {
                return Ok(TypeTemplate::Parameter(ordinal as u32));
            }
            if let Some(primitive) = PrimitiveType::parse(&name) {
                return Ok(TypeTemplate::Canonical(CanonicalType::Primitive(primitive)));
            }
            let local_name = local_name(&name, module).ok_or(TypeError::InvalidCanonicalType)?;
            let symbol = module
                .symbol(local_name)
                .map(|symbol| symbol.id())
                .or_else(|| {
                    module
                        .binding(local_name)
                        .map(|binding| binding.target_id())
                })
                .or_else(|| {
                    PRELUDE_NOMINAL_TYPES
                        .iter()
                        .find(|nominal| nominal.name == local_name)
                        .map(|nominal| nominal.symbol)
                })
                .ok_or(TypeError::InvalidCanonicalType)?;
            let arguments = child(node, SyntaxKind::TypeArguments).map_or_else(
                || Ok(Box::<[TypeTemplate]>::default()),
                |arguments| {
                    children_vec(&arguments, SyntaxKind::Type)
                        .iter()
                        .map(|argument| parse_source_type(argument, module, generics))
                        .collect::<Result<Box<[_]>, _>>()
                },
            )?;
            Ok(TypeTemplate::Nominal {
                symbol: symbol.into(),
                arguments,
            })
        }
        SyntaxKind::TupleType => {
            let elements = children_vec(node, SyntaxKind::Type);
            if elements.is_empty() {
                Ok(TypeTemplate::Canonical(CanonicalType::Primitive(
                    PrimitiveType::Unit,
                )))
            } else {
                Ok(TypeTemplate::Tuple(
                    elements
                        .iter()
                        .map(|element| parse_source_type(element, module, generics))
                        .collect::<Result<Box<[_]>, _>>()?,
                ))
            }
        }
        SyntaxKind::ArrayType => {
            let element = child(node, SyntaxKind::Type).ok_or(TypeError::InvalidCanonicalType)?;
            let length = child(node, SyntaxKind::IntegerLiteral)
                .and_then(|literal| {
                    token_text(&literal, TokenKind::IntegerLiteral).and_then(parse_integer)
                })
                .and_then(|length| u64::try_from(length).ok())
                .ok_or(TypeError::InvalidCanonicalType)?;
            Ok(TypeTemplate::Array {
                element: Box::new(parse_source_type(&element, module, generics)?),
                length,
            })
        }
        SyntaxKind::FunctionType => {
            let parameters = child(node, SyntaxKind::ParameterTypeList)
                .map(|list| children_vec(&list, SyntaxKind::ParameterType))
                .unwrap_or_default();
            let mut canonical_parameters = Vec::new();
            for parameter in parameters {
                let ty =
                    child(&parameter, SyntaxKind::Type).ok_or(TypeError::InvalidCanonicalType)?;
                canonical_parameters.push(FunctionParameter {
                    mode: source_parameter_mode(&parameter),
                    ty: parse_source_type(&ty, module, generics)?.canonical_parameterized()?,
                });
            }
            let result = children(node, SyntaxKind::Type)
                .next()
                .ok_or(TypeError::InvalidCanonicalType)?;
            Ok(TypeTemplate::Canonical(CanonicalType::Function {
                parameters: canonical_parameters.into_boxed_slice(),
                result: Box::new(
                    parse_source_type(&result, module, generics)?.canonical_parameterized()?,
                ),
                effects: source_effects(node),
            }))
        }
        _ => Err(TypeError::InvalidCanonicalType),
    }
}

fn source_parameter_mode(node: &SyntaxNode) -> ParameterMode {
    child(node, SyntaxKind::AccessMode)
        .and_then(|mode| {
            if token_text(&mode, TokenKind::KwRead).is_some() {
                Some(ParameterMode::Read)
            } else if token_text(&mode, TokenKind::KwInout).is_some() {
                Some(ParameterMode::Write)
            } else if token_text(&mode, TokenKind::KwTake).is_some() {
                Some(ParameterMode::Take)
            } else {
                None
            }
        })
        .unwrap_or(ParameterMode::Read)
}

fn source_effects(node: &SyntaxNode) -> Box<[Effect]> {
    let Some(clause) = child(node, SyntaxKind::EffectClause) else {
        return Box::new([]);
    };
    let mut effects = children(&clause, SyntaxKind::EffectName)
        .filter_map(|effect| match effect.code().as_str() {
            "alloc" => Some(Effect::Alloc),
            "io" => Some(Effect::Io),
            "panic" => Some(Effect::Panic),
            _ => None,
        })
        .collect::<Vec<_>>();
    effects.sort();
    effects.dedup();
    effects.into_boxed_slice()
}

fn parse_source_function(
    node: &IndexedDeclaration,
    symbol: &str,
    module: &ResolvedModule,
) -> Result<SourceFunction, TypeError> {
    let generic_names = generic_names(node);
    let parameter_nodes = child(node, SyntaxKind::ParameterList)
        .map(|list| children_vec(&list, SyntaxKind::Parameter))
        .unwrap_or_default();
    let mut parameter_names = Vec::with_capacity(parameter_nodes.len());
    let mut parameter_types = Vec::with_capacity(parameter_nodes.len());
    let mut modes = Vec::with_capacity(parameter_nodes.len());
    for parameter in parameter_nodes {
        parameter_names.push(
            child(&parameter, SyntaxKind::Identifier)
                .and_then(|name| identifier(&name).map(Box::<str>::from))
                .ok_or(TypeError::InvalidCanonicalType)?,
        );
        let ty = child(&parameter, SyntaxKind::Type).ok_or(TypeError::InvalidCanonicalType)?;
        parameter_types.push(parse_source_type(&ty, module, &generic_names)?);
        modes.push(source_parameter_mode(&parameter));
    }
    let result = children(node, SyntaxKind::Type).next().map_or(
        Ok(TypeTemplate::Canonical(CanonicalType::Primitive(
            PrimitiveType::Unit,
        ))),
        |ty| parse_source_type(&ty, module, &generic_names),
    )?;
    let generic = GenericFunction::new(
        symbol,
        generic_names.iter().cloned(),
        parameter_types,
        result,
        source_effects(node),
    )?
    .with_parameter_modes(modes.into_boxed_slice())?;
    let canonical = generic.canonical_type()?;
    Ok(SourceFunction {
        binders: Arc::new(function_binder_descriptors(node, module, symbol)),
        node: Some(node.node.clone()),
        generic,
        parameter_names: parameter_names.into_boxed_slice(),
        canonical,
        prelude: None,
    })
}

/// The closed catalog was authenticated by resolution. These are declarations,
/// not fabricated source bodies or prelude functions.
fn log_stream_function(
    operation: LogStreamOperation,
    symbol: &str,
    module: &ResolvedModule,
) -> Result<SourceFunction, TypeError> {
    let u8_type = CanonicalType::Primitive(PrimitiveType::U8);
    let u32_type = CanonicalType::Primitive(PrimitiveType::U32);
    let (result, parameters) = match operation {
        LogStreamOperation::ReadChunk => ("ReadResult", vec![("max", u32_type)]),
        LogStreamOperation::WriteChunk => (
            "WriteResult",
            vec![
                ("channel", u8_type.clone()),
                (
                    "bytes",
                    CanonicalType::Array {
                        element: Box::new(u8_type),
                        length: 4096,
                    },
                ),
                ("used", u32_type),
            ],
        ),
        LogStreamOperation::Flush => ("FlushResult", vec![("channel", u8_type)]),
    };
    let result = module
        .symbol(result)
        .filter(|symbol| symbol.kind() == DeclarationKind::Enum)
        .ok_or(TypeError::RejectedInput)?;
    let generic = GenericFunction::new(
        symbol,
        std::iter::empty::<&str>(),
        parameters
            .iter()
            .map(|(_, ty)| TypeTemplate::Canonical(ty.clone())),
        TypeTemplate::Canonical(CanonicalType::Nominal {
            symbol: result.id().into(),
            arguments: Box::new([]),
        }),
        [Effect::Io],
    )?;
    // Unmarked catalog parameters use the same Read mode as source parameters.
    let canonical = generic.canonical_type()?;
    Ok(SourceFunction {
        binders: Arc::default(),
        node: None,
        generic,
        parameter_names: parameters
            .into_iter()
            .map(|(name, _)| name.into())
            .collect(),
        canonical,
        prelude: None,
    })
}

fn expression_id(module: &ResolvedModule, node: &SyntaxNode) -> SourceExpressionId {
    source_expression_id(module, node)
}

fn function_binder_descriptors(
    node: &IndexedDeclaration,
    module: &ResolvedModule,
    owner_symbol: &str,
) -> BTreeMap<SourceExpressionId, CheckedBinderDescriptor> {
    let owner_symbol: Arc<str> = owner_symbol.into();
    let descriptor = |scope_ordinal, binder_ordinal| CheckedBinderDescriptor {
        owner_symbol: owner_symbol.clone(),
        scope_ordinal,
        binder_ordinal,
    };
    let mut output = BTreeMap::new();
    if let Some(parameters) = child(node, SyntaxKind::ParameterList) {
        for (ordinal, parameter) in children(&parameters, SyntaxKind::Parameter).enumerate() {
            output.insert(
                expression_id(module, &parameter),
                descriptor(0, ordinal as u32),
            );
        }
    }
    let blocks = &node.blocks;
    let match_scope_start = blocks.len() as u32 + 1;
    let mut pattern_bindings = Vec::new();
    for (scope, block) in blocks.iter().enumerate() {
        let bindings = block
            .children()
            .filter(|node| syntax_kind(node) == Some(SyntaxKind::Statement))
            .filter_map(|statement| statement.children().next())
            .filter(|binding| {
                matches!(
                    syntax_kind(binding),
                    Some(SyntaxKind::LetStatement | SyntaxKind::VarStatement)
                )
            });
        for (ordinal, binding) in bindings.enumerate() {
            output.insert(
                expression_id(module, &binding),
                descriptor(scope as u32 + 1, ordinal as u32),
            );
            if let Some(pattern) = child(&binding, SyntaxKind::Pattern)
                && child(&pattern, SyntaxKind::Identifier).is_none()
                && !is_wildcard_pattern(&pattern)
            {
                pattern_bindings.push(pattern);
            }
        }
    }
    fn collect_pattern_sites(pattern: &SyntaxNode) -> Vec<SyntaxNode> {
        let mut sites = Vec::new();
        let mut fields = Vec::new();
        fn visit(node: &SyntaxNode, sites: &mut Vec<SyntaxNode>, fields: &mut Vec<SyntaxNode>) {
            match syntax_kind(node) {
                Some(SyntaxKind::Identifier) => sites.push(node.clone()),
                Some(SyntaxKind::FieldPattern) => fields.push(node.clone()),
                _ => {}
            }
            for child in node.children() {
                visit(&child, sites, fields);
            }
        }
        visit(pattern, &mut sites, &mut fields);
        sites.extend(fields);
        sites
    }
    // Match arms introduce scopes separate from parameters and block locals.
    // Only successfully checked binding sites are later published. Qualified
    // constructor-name identifiers cannot become executable binders by spelling.
    for (scope, arm) in node.arms.iter().enumerate() {
        if let Some(pattern) = child(arm, SyntaxKind::Pattern) {
            for (ordinal, site) in collect_pattern_sites(&pattern).into_iter().enumerate() {
                output.insert(
                    expression_id(module, &site),
                    descriptor(match_scope_start + scope as u32, ordinal as u32),
                );
            }
        }
    }
    let counted_scope_start = match_scope_start + node.arms.len() as u32;
    for (scope, counted) in node.counted.iter().enumerate() {
        if let Some(name) = child(counted, SyntaxKind::Identifier) {
            output.insert(
                expression_id(module, &name),
                descriptor(counted_scope_start + scope as u32, 0),
            );
        }
    }
    let binding_pattern_scope_start = counted_scope_start + node.counted.len() as u32;
    for (scope, pattern) in pattern_bindings.into_iter().enumerate() {
        for (ordinal, site) in collect_pattern_sites(&pattern).into_iter().enumerate() {
            output.insert(
                expression_id(module, &site),
                descriptor(binding_pattern_scope_start + scope as u32, ordinal as u32),
            );
        }
    }
    output
}

fn check_source_function_body(
    function: &SourceFunction,
    module: &ResolvedModule,
    module_environment: &SourceEnvironment,
    checker: &mut TypeChecker,
) {
    let node = function.node.as_ref().expect("source function has syntax");
    let previous_declaration = checker
        .current_declaration
        .replace(function.generic.symbol().into());
    checker.begin_effect_function(function.generic.symbol());
    let mut environment = module_environment.clone();
    environment.binder_descriptors = function.binders.clone();
    let parameter_nodes = child(node, SyntaxKind::ParameterList)
        .map(|list| children_vec(&list, SyntaxKind::Parameter))
        .unwrap_or_default();
    for ((name, template), parameter) in function
        .parameter_names
        .iter()
        .zip(function.generic.parameters.iter())
        .zip(parameter_nodes)
    {
        // NAM-005. Conversion names are reported with the declarations.
        let generics = &function.generic.generic_names;
        if !conversion::reserved_name(name) && visible_name_conflict(&environment, generics, name) {
            let place = child(&parameter, SyntaxKind::Identifier).unwrap_or(parameter.clone());
            let suggested_name = suggest_name(&environment, generics, name);
            checker.emit_name_conflict(&expression_id(module, &place), suggested_name);
        }
        if let Ok(ty) = template.canonical_parameterized() {
            environment.values.insert(name.clone(), ty);
        }
        let declaration = expression_id(module, &parameter);
        if let Some(descriptor) = environment.binder_descriptors.get(&declaration) {
            checker
                .source_binders
                .insert(declaration, descriptor.clone());
            environment
                .local_binders
                .insert(name.clone(), descriptor.clone());
        }
    }
    let Some(block) = child(node, SyntaxKind::Block) else {
        checker.emit("T3001", &expression_id(module, node), None, None, true);
        checker.end_effect_function();
        checker.current_declaration = previous_declaration;
        return;
    };
    let expected = function
        .generic
        .result
        .canonical_parameterized()
        .unwrap_or(CanonicalType::Primitive(PrimitiveType::Unit));
    environment.return_type = Some(expected.clone());
    let diagnostics_before = checker.diagnostics.len();
    effects::check_contracts(function, module, &environment, checker);
    let _ = check_source_block(
        &block,
        Some(&expected),
        module,
        &function.generic.generic_names,
        &mut environment,
        checker,
    );
    if !checker.exhausted
        && checker.diagnostics.len() == diagnostics_before
        && !checker
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "T3006")
    {
        // Ownership derivation requires a valid storage graph. Do not erase a
        // storage-cycle diagnostic by exhausting Copy traversal on that cycle.
        ownership::check_function(function, module, module_environment, checker);
    }
    checker.end_effect_function();
    checker.current_declaration = previous_declaration;
}

fn check_source_block(
    block: &SyntaxNode,
    expected: Option<&CanonicalType>,
    module: &ResolvedModule,
    generics: &[Box<str>],
    environment: &mut SourceEnvironment,
    checker: &mut TypeChecker,
) -> Option<CanonicalType> {
    if !checker.charge_operations(1) {
        return None;
    }
    // Every block owns its declarations. Outer bindings remain visible, but
    // nested declarations must not leak into a sibling or enclosing scope.
    let mut block_environment = environment.clone();
    let environment = &mut block_environment;
    let mut tail = None;
    let mut terminated = false;
    let mut nodes = block.children();
    while let Some(node) = nodes.next() {
        if terminated {
            instantiation::collect_unreachable_calls(
                std::iter::once(node).chain(nodes),
                module,
                generics,
                environment,
                checker,
            );
            break;
        }
        match syntax_kind(&node) {
            Some(SyntaxKind::Statement) => {
                terminated = check_source_statement(&node, module, generics, environment, checker);
            }
            Some(SyntaxKind::Expression) => tail = Some(node),
            _ => {}
        }
    }
    if let Some(tail) = tail {
        check_source_expression(&tail, expected, module, generics, environment, checker)
    } else if terminated {
        check_synthesized(
            CanonicalType::Primitive(PrimitiveType::Never),
            expected,
            &expression_id(module, block),
            checker,
        )
    } else {
        let unit = CanonicalType::Primitive(PrimitiveType::Unit);
        if let Some(expected) = expected {
            checker.check_value(&unit, expected, &expression_id(module, block))
        } else {
            checker.accept(unit)
        }
    }
}

fn check_source_statement(
    node: &SyntaxNode,
    module: &ResolvedModule,
    generics: &[Box<str>],
    environment: &mut SourceEnvironment,
    checker: &mut TypeChecker,
) -> bool {
    let mut terminated = false;
    if let Some(binding) = node.children().next().filter(|binding| {
        matches!(
            syntax_kind(binding),
            Some(SyntaxKind::LetStatement | SyntaxKind::VarStatement)
        )
    }) {
        check_source_binding(&binding, module, generics, environment, checker);
    } else if let Some(return_statement) = child(node, SyntaxKind::ReturnStatement) {
        let return_type = environment.return_type.clone();
        if let Some(expression) = child(&return_statement, SyntaxKind::Expression) {
            let _ = check_source_expression(
                &expression,
                return_type.as_ref(),
                module,
                generics,
                environment,
                checker,
            );
        } else if let Some(expected) = return_type.as_ref() {
            let _ = checker.check_value(
                &CanonicalType::Primitive(PrimitiveType::Unit),
                expected,
                &expression_id(module, &return_statement),
            );
        }
        terminated = true;
    } else if let Some(break_statement) = child(node, SyntaxKind::BreakStatement) {
        let exit = environment.loop_results.last().cloned();
        let result = if let Some(expression) = child(&break_statement, SyntaxKind::Expression) {
            let wanted = exit.as_ref().and_then(LoopExit::wanted);
            let ty = check_source_expression(
                &expression,
                wanted.as_ref(),
                module,
                generics,
                environment,
                checker,
            );
            // `break { return x; }` gives the loop no value.
            if ty.is_some() && never_finishes(&expression, module, checker) {
                Some(CanonicalType::Primitive(PrimitiveType::Never))
            } else {
                ty
            }
        } else {
            Some(CanonicalType::Primitive(PrimitiveType::Unit))
        };
        if let (Some(exit), None) = (&exit, &result) {
            exit.wrong.set(true);
        }
        if let (Some(exit), Some(result)) = (exit.map(|exit| exit.result), result) {
            let previous = exit.borrow().clone();
            let joined = previous.map_or_else(
                || Some(result.clone()),
                |previous| {
                    checker.join(&previous, &result, &expression_id(module, &break_statement))
                },
            );
            *exit.borrow_mut() = joined;
        }
        terminated = true;
    } else if child(node, SyntaxKind::ContinueStatement).is_some() {
        terminated = true;
    } else if let Some(expression_statement) = child(node, SyntaxKind::ExpressionStatement)
        && let Some(expression) = child(&expression_statement, SyntaxKind::Expression)
    {
        let ty = check_source_expression(&expression, None, module, generics, environment, checker);
        terminated = ty
            .as_ref()
            .is_some_and(|ty| *ty == CanonicalType::Primitive(PrimitiveType::Never));
        refuse_ignored_result(ty, &expression, module, checker);
    } else if let Some(assignment) = child(node, SyntaxKind::AssignmentStatement) {
        check_source_assignment(&assignment, module, generics, environment, checker);
    }
    terminated
}

/// Whether a checked expression never finishes. If so, it and its branches keep
/// the type `never` where the code around them asked for another one.
fn never_finishes(node: &SyntaxNode, module: &ResolvedModule, checker: &mut TypeChecker) -> bool {
    let id = expression_id(module, node);
    let never = CanonicalType::Primitive(PrimitiveType::Never);
    let mut found =
        checker.never_finished.contains(&id) || checker.source_types.get(&id) == Some(&never);
    let results = branch_results(node);
    if !results.is_empty() {
        // Go into each branch, also after the first one that finishes.
        let finished = results
            .iter()
            .filter(|result| !never_finishes(result, module, checker));
        found |= finished.count() == 0;
    }
    let mut parts = node.children();
    if let (Some(only), None) = (parts.next(), parts.next())
        && node.direct_tokens().all(|token| match token.leaf_kind() {
            LeafKind::Token(kind) => kind == TokenKind::LeftParen || kind == TokenKind::RightParen,
            _ => true,
        })
    {
        found |= never_finishes(&only, module, checker);
    }
    if found {
        // A call also has a type for each of its steps.
        if syntax_kind(node) == Some(SyntaxKind::Postfix)
            && let Some(last) = node.children().last()
        {
            let step = expression_id(module, &last);
            checker.source_postfix_types.insert(step, never.clone());
        }
        checker.source_types.insert(id, never);
    }
    found
}

/// Whether a value is made of numbers that say nothing about their type.
pub fn is_plain_number(value: &SyntaxNode) -> bool {
    plain_number(value)
}

/// Whether `pattern` is `_` on its own, which binds nothing.
pub fn is_wildcard_pattern(pattern: &SyntaxNode) -> bool {
    pattern
        .direct_tokens()
        .any(|token| token.leaf_kind() == LeafKind::Token(TokenKind::Underscore))
}

/// ERR-006. Nothing receives this value, so a `Result` would lose its error.
fn refuse_ignored_result(
    ty: Option<CanonicalType>,
    value: &SyntaxNode,
    module: &ResolvedModule,
    checker: &mut TypeChecker,
) {
    let ignored = matches!(&ty, Some(CanonicalType::Nominal { symbol, .. })
        if PRELUDE_NOMINAL_TYPES
            .iter()
            .any(|nominal| nominal.name == "Result" && nominal.symbol == symbol.as_ref()));
    if ignored {
        checker.emit("T3012", &expression_id(module, value), None, ty, true);
    }
}

fn check_source_binding(
    binding: &SyntaxNode,
    module: &ResolvedModule,
    generics: &[Box<str>],
    environment: &mut SourceEnvironment,
    checker: &mut TypeChecker,
) {
    let Some(pattern) = child(binding, SyntaxKind::Pattern) else {
        return;
    };
    let name = child(&pattern, SyntaxKind::Identifier)
        .and_then(|name| identifier(&name).map(Box::<str>::from));
    let wildcard = is_wildcard_pattern(&pattern);
    if let Some(name) = name.as_deref()
        && visible_name_conflict(environment, generics, name)
    {
        let suggested_name = suggest_name(environment, generics, name);
        checker.emit_name_conflict(&expression_id(module, binding), suggested_name);
        return;
    }
    let annotation = child(binding, SyntaxKind::Type)
        .and_then(|ty| parse_source_type(&ty, module, generics).ok())
        .and_then(|ty| ty.canonical_parameterized().ok())
        .and_then(|ty| {
            let expanded = expand_alias_type(
                &ty,
                &environment.aliases,
                &mut AliasExpansion::new(),
                1,
                checker.limits.max_type_depth,
            );
            if let Err(TypeError::LimitExceeded(limit)) = expanded {
                checker.exhaust(limit);
            }
            expanded.ok()
        });
    let value = child(binding, SyntaxKind::Expression).and_then(|expression| {
        check_source_expression(
            &expression,
            annotation.as_ref(),
            module,
            generics,
            environment,
            checker,
        )
    });
    let Some(value) = value else {
        return;
    };
    if let Some(name) = name {
        let declaration = expression_id(module, binding);
        if let Some(descriptor) = environment.binder_descriptors.get(&declaration) {
            checker
                .source_binders
                .insert(declaration, descriptor.clone());
            environment
                .local_binders
                .insert(name.clone(), descriptor.clone());
        }
        environment.values.insert(name, value);
    } else if !wildcard {
        pattern::check_binding_pattern(&pattern, &value, module, generics, environment, checker);
    }
}

/// Whether a new variable must not have this name. The names of types are free.
fn visible_name_conflict(
    environment: &SourceEnvironment,
    generics: &[Box<str>],
    name: &str,
) -> bool {
    conversion::reserved_name(name)
        || environment.values.contains_key(name)
        || environment.functions.contains_key(name)
        || generics.iter().any(|generic| generic.as_ref() == name)
}

fn suggest_name(environment: &SourceEnvironment, generics: &[Box<str>], name: &str) -> Box<str> {
    let visible = environment
        .values
        .keys()
        .chain(environment.functions.keys())
        .chain(generics);
    distinct_source_name(name, &visible.cloned().collect())
}

fn normalized_source_names<'a>(names: impl IntoIterator<Item = &'a str>) -> BTreeSet<Box<str>> {
    names
        .into_iter()
        .map(|name| normalize_identifier(name).into_boxed_str())
        .collect()
}

fn distinct_source_name(normalized: &str, visible: &BTreeSet<Box<str>>) -> Box<str> {
    for suffix in 1..=visible.len().saturating_add(1) {
        let candidate = format!("{normalized}_{suffix}");
        if !visible.contains(candidate.as_str()) {
            return candidate.into_boxed_str();
        }
    }
    unreachable!("a finite visible-name set always leaves a distinct numeric suffix")
}

/// The name that a path ends in, if the path can stand for it. Only the path
/// of this module, or the one that a `use` gave the name with, comes in front.
fn local_name<'a>(path: &'a str, module: &ResolvedModule) -> Option<&'a str> {
    let Some((front, name)) = path.rsplit_once("::") else {
        return Some(path);
    };
    let declared = front == module.module_path() && module.symbol(name).is_some();
    let imported = || {
        let binding = module.binding(name);
        binding.is_some_and(|binding| binding.path() == normalize_identifier(path))
    };
    (declared || imported()).then_some(name)
}

fn place_root(place: &SyntaxNode) -> Option<(Box<str>, bool)> {
    let identifiers = children_vec(place, SyntaxKind::Identifier);
    let name = identifiers.first().and_then(identifier)?;
    let projection = identifiers.len() > 1 || child(place, SyntaxKind::Expression).is_some();
    Some((name.into(), projection))
}

fn check_source_place_type(
    place: &SyntaxNode,
    module: &ResolvedModule,
    generics: &[Box<str>],
    environment: &mut SourceEnvironment,
    checker: &mut TypeChecker,
) -> Option<CanonicalType> {
    let mut elements = place.children();
    let root = elements.next()?;
    let name = identifier(&root)?;
    let Some(mut ty) = environment.values.get(&name).cloned() else {
        // The ownership check refuses a built-in function.
        if !environment.functions.contains_key(name.as_ref()) {
            checker.emit_no_value(&expression_id(module, &root), &name, None, environment);
        }
        return None;
    };
    for element in elements {
        match syntax_kind(&element)? {
            SyntaxKind::Identifier => {
                let field = token_text(&element, TokenKind::Identifier)?;
                let place = expression_id(module, &element);
                let (_, field) = check_field(&ty, field, &place, module, environment, checker)?;
                ty = field;
            }
            SyntaxKind::Expression => {
                let diagnostics_before = checker.diagnostics.len();
                let index_type = check_source_expression(
                    &element,
                    Some(&CanonicalType::Primitive(PrimitiveType::Usize)),
                    module,
                    generics,
                    environment,
                    checker,
                );
                for diagnostic in &mut checker.diagnostics[diagnostics_before..] {
                    if diagnostic.code == "T3003" {
                        diagnostic.code = "T3001";
                    }
                }
                index_type?;
                check_source_index_effect(&ty, &element, place, module, environment, checker);
                ty = element_type(ty, &expression_id(module, &element), checker)?;
            }
            _ => return None,
        }
    }
    Some(ty)
}

/// The position and type of a field that this module can use.
fn check_field(
    base: &CanonicalType,
    field: &str,
    place: &SourceExpressionId,
    module: &ResolvedModule,
    environment: &SourceEnvironment,
    checker: &mut TypeChecker,
) -> Option<(usize, CanonicalType)> {
    let definitions = &environment.pattern_definitions;
    if pattern::private_field(definitions, module, base, Some(field)) {
        checker.emit_reason("N2005", place, "private_field");
        return None;
    }
    let found = pattern::field_with_ordinal(definitions, base, field);
    if found.is_none() {
        let fields = pattern::record_fields(definitions, base).unwrap_or_default();
        let fields = fields.iter().map(|(name, _)| name.as_ref());
        checker.emit_mistake("T3001", place, (None, Some(base.clone())), |checker| {
            TypeMistake::NoField(checker.unknown_name(field, fields))
        });
    }
    found
}

fn element_type(
    base: CanonicalType,
    place: &SourceExpressionId,
    checker: &mut TypeChecker,
) -> Option<CanonicalType> {
    if let CanonicalType::Array { element, .. } = base {
        return Some(*element);
    }
    checker.emit_mistake("T3001", place, (None, Some(base)), |_| {
        TypeMistake::NotAnArray
    });
    None
}

fn check_source_assignment(
    assignment: &SyntaxNode,
    module: &ResolvedModule,
    generics: &[Box<str>],
    environment: &mut SourceEnvironment,
    checker: &mut TypeChecker,
) {
    let Some(place) = child(assignment, SyntaxKind::Place) else {
        return;
    };
    let Some(expression) = child(assignment, SyntaxKind::Expression) else {
        return;
    };
    let expected = check_source_place_type(&place, module, generics, environment, checker);
    let actual = check_source_expression(
        &expression,
        expected.as_ref(),
        module,
        generics,
        environment,
        checker,
    );
    if expected.is_some()
        && actual.is_some()
        && children_vec(&place, SyntaxKind::Identifier).len() > 1
        && children_vec(&place, SyntaxKind::Expression).is_empty()
        && let Some((name, true)) = place_root(&place)
        && let (Some(root), Some(root_type)) = (
            environment.local_binders.get(&name),
            environment.values.get(&name),
        )
    {
        let mut ty = root_type.clone();
        let mut ordinals = Vec::new();
        for field in children(&place, SyntaxKind::Identifier).skip(1) {
            if !checker.charge_operations(1) {
                return;
            }
            let Some(name) = token_text(&field, TokenKind::Identifier) else {
                return;
            };
            let Some((ordinal, field_type)) =
                pattern::field_with_ordinal(&environment.pattern_definitions, &ty, name)
            else {
                return;
            };
            let Ok(index) = u32::try_from(ordinal) else {
                return;
            };
            ty = field_type;
            ordinals.push(index);
        }
        checker.source_field_assignment_targets.insert(
            expression_id(module, assignment),
            CheckedFieldAssignment {
                root: root.clone(),
                root_type: root_type.clone(),
                field_ordinals: ordinals.into_boxed_slice(),
            },
        );
    }
    if expected.is_some()
        && actual.is_some()
        && let Some((name, false)) = place_root(&place)
        && let Some(descriptor) = environment.local_binders.get(&name)
    {
        checker
            .source_assignment_targets
            .insert(expression_id(module, assignment), descriptor.clone());
    }
    if expected.is_some()
        && actual.is_some()
        && children_vec(&place, SyntaxKind::Identifier).len() == 1
        && children_vec(&place, SyntaxKind::Expression).len() == 1
        && let Some((name, true)) = place_root(&place)
        && let Some(descriptor) = environment.local_binders.get(&name)
        && matches!(
            environment.values.get(&name),
            Some(CanonicalType::Array { .. })
        )
    {
        checker.source_index_assignment_targets.insert(
            expression_id(module, assignment),
            (
                descriptor.clone(),
                checker
                    .source_effects
                    .get(&expression_id(module, &place))
                    .is_some_and(|effects| effects.contains(&Effect::Panic)),
            ),
        );
    }
    if expected.is_some()
        && actual.is_some()
        && (children_vec(&place, SyntaxKind::Expression).len() > 1
            || (children_vec(&place, SyntaxKind::Expression).len() == 1
                && children_vec(&place, SyntaxKind::Identifier).len() > 1))
        && let Some((name, _)) = place_root(&place)
        && let (Some(root), Some(root_type)) = (
            environment.local_binders.get(&name),
            environment.values.get(&name),
        )
    {
        let mut ty = root_type.clone();
        let mut projections = Vec::new();
        for element in place.children().skip(1) {
            if !checker.charge_operations(1) {
                return;
            }
            match syntax_kind(&element) {
                Some(SyntaxKind::Identifier) => {
                    let Some(name) = token_text(&element, TokenKind::Identifier) else {
                        return;
                    };
                    let Some((ordinal, field_type)) =
                        pattern::field_with_ordinal(&environment.pattern_definitions, &ty, name)
                    else {
                        return;
                    };
                    ty = field_type;
                    projections.push(CheckedPlaceProjection::Field(ordinal as u32));
                }
                Some(SyntaxKind::Expression) => {
                    let CanonicalType::Array {
                        element: element_type,
                        ..
                    } = ty
                    else {
                        return;
                    };
                    ty = *element_type;
                    projections.push(CheckedPlaceProjection::Index(expression_id(
                        module, &element,
                    )));
                }
                _ => return,
            }
        }
        checker.source_indexed_places.insert(
            expression_id(module, assignment),
            CheckedIndexedPlace {
                root: root.clone(),
                root_type: root_type.clone(),
                projections: projections.into_boxed_slice(),
                bounds_panic: checker
                    .source_effects
                    .get(&expression_id(module, &place))
                    .is_some_and(|effects| effects.contains(&Effect::Panic)),
            },
        );
    }
}

fn check_source_index_effect(
    base: &CanonicalType,
    index: &SyntaxNode,
    subject: &SyntaxNode,
    module: &ResolvedModule,
    environment: &SourceEnvironment,
    checker: &mut TypeChecker,
) {
    let safe = matches!(base, CanonicalType::Array { length, .. }
        if effects::known_usize(index, environment)
            .is_some_and(|index| index < u128::from(*length)));
    let id = expression_id(module, subject);
    if checker.in_contract {
        if !safe {
            checker.emit_reason("E5002", &id, "partial_operator");
        }
    } else if !safe {
        checker.observe_effect(Effect::Panic, &id);
    }
}

/// The position of the field that each initializer gives. All fields need one.
fn field_ordinals(
    initializers: &[SyntaxNode],
    fields: &[(Box<str>, CanonicalType)],
    ty: &CanonicalType,
    record: &SourceExpressionId,
    module: &ResolvedModule,
    checker: &mut TypeChecker,
) -> Option<Vec<u32>> {
    // Avoid hashing small records, but cap repeated linear scans at 32 fields.
    let field_index = (fields.len() > 32).then(|| {
        let mut index = std::collections::HashMap::<&str, usize>::with_capacity(fields.len());
        for (ordinal, (name, _)) in fields.iter().enumerate() {
            index.entry(name.as_ref()).or_insert(ordinal);
        }
        index
    });
    let mut seen = vec![false; fields.len()];
    let mut ordinals = Vec::with_capacity(initializers.len());
    for field in initializers {
        let site = child(field, SyntaxKind::Identifier)?;
        let name = identifier(&site)?;
        let ordinal = match &field_index {
            Some(index) => index.get(name.as_ref()).copied(),
            None => fields.iter().position(|(field, _)| **field == *name),
        };
        let Some(ordinal) = ordinal.filter(|ordinal| !seen[*ordinal]) else {
            let place = expression_id(module, field);
            checker.emit_mistake("T3001", &place, (None, Some(ty.clone())), |checker| {
                if ordinal.is_some() {
                    return TypeMistake::FieldTwice(name.as_ref().into());
                }
                let fields = fields.iter().map(|(field, _)| field.as_ref());
                TypeMistake::NoField(checker.unknown_name(&name, fields))
            });
            return None;
        };
        seen[ordinal] = true;
        ordinals.push(ordinal as u32);
    }
    if ordinals.len() != fields.len() {
        let missing = fields.iter().zip(&seen).filter(|(_, seen)| !**seen);
        let missing = missing.map(|((name, _), _)| name.clone()).collect();
        checker.emit_mistake("T3001", record, (None, Some(ty.clone())), |_| {
            TypeMistake::MissingFields {
                fields: missing,
                pattern: false,
            }
        });
        return None;
    }
    Some(ordinals)
}

#[allow(clippy::too_many_arguments)]
fn check_source_record(
    node: &SyntaxNode,
    initializer: &SyntaxNode,
    expected: Option<&CanonicalType>,
    module: &ResolvedModule,
    generics: &[Box<str>],
    environment: &mut SourceEnvironment,
    checker: &mut TypeChecker,
) -> Option<CanonicalType> {
    let id = expression_id(module, node);
    let path = child(node, SyntaxKind::Path)?;
    let segments = pattern::path_segments(&path);
    let Some((symbol, case)) =
        pattern::record_constructor(&environment.pattern_definitions, module, &segments)
    else {
        checker.emit_no_type(&id, &segments.join("::"), expected, module, &[]);
        return None;
    };
    let ty = match expected {
        Some(
            ty @ CanonicalType::Nominal {
                symbol: expected_symbol,
                ..
            },
        ) if expected_symbol.as_ref() == symbol => ty.clone(),
        _ => CanonicalType::Nominal {
            symbol: symbol.into(),
            arguments: Box::new([]),
        },
    };
    if pattern::private_field(&environment.pattern_definitions, module, &ty, None) {
        checker.emit_reason("N2005", &id, "private_field_build");
        return None;
    }
    let definitions = &environment.pattern_definitions;
    let found = match case.map(|case| pattern::record_variant_fields(definitions, &ty, case)) {
        None => pattern::record_fields(definitions, &ty).map(|fields| (None, fields)),
        Some(Some(Err(problem))) => {
            pattern::emit_not_a_variant(problem, &id, expected, checker);
            return None;
        }
        Some(found) => found
            .and_then(Result::ok)
            .map(|(ordinal, fields)| (Some(ordinal), fields)),
    };
    let Some((variant, fields)) = found else {
        // A generic record takes its types from the place that expects it.
        let code = if expected.is_none() { "T3004" } else { "T3001" };
        checker.emit(code, &id, expected.cloned(), Some(ty), true);
        return None;
    };
    let initializers = children_vec(initializer, SyntaxKind::FieldInit);
    let ordinals = field_ordinals(&initializers, &fields, &ty, &id, module, checker)?;
    // Where the type is left open, the fields decide what the type parameters stand for.
    let mut open = pattern::OpenRecord::new(definitions, &ty, case);
    for (field, ordinal) in initializers.iter().zip(&ordinals) {
        let ordinal = *ordinal as usize;
        let known = open.as_ref().and_then(|open| open.field(ordinal));
        let expected = known.as_ref().unwrap_or(&fields[ordinal].1);
        let actual = if let Some(value) = child(field, SyntaxKind::Expression) {
            check_source_expression(
                &value,
                Some(expected),
                module,
                generics,
                environment,
                checker,
            )?
        } else {
            let site = child(field, SyntaxKind::Identifier)?;
            let name = identifier(&site)?;
            let field_id = expression_id(module, field);
            let Some(actual) = environment.values.get(name.as_ref()).cloned() else {
                checker.emit_no_value(&field_id, &name, Some(expected), environment);
                return None;
            };
            let actual = check_synthesized(actual, Some(expected), &field_id, checker)?;
            checker.source_types.insert(field_id, actual.clone());
            if let Some(binder) = environment.local_binders.get(name.as_ref()) {
                checker.source_local_reads.insert(field_id, binder.clone());
            } else if let Some(symbol) = environment.constant_symbols.get(name.as_ref()) {
                checker
                    .source_constant_reads
                    .insert(field_id, symbol.clone());
            }
            actual
        };
        if let Some(open) = &mut open {
            let place = expression_id(module, field);
            open.learn(ordinal, &actual, &place, checker)?;
        }
    }
    let ty = match open {
        None => ty,
        Some(open) => {
            let Some(ty) = open.closed() else {
                checker.emit("T3004", &id, expected.cloned(), None, true);
                return None;
            };
            ty
        }
    };
    let result = check_synthesized(ty, expected, &id, checker)?;
    if let Some(ordinal) = variant {
        checker.source_variant_constructors.insert(
            id,
            CheckedVariantConstructor {
                symbol: symbol.into(),
                ordinal,
                tuple_payload: false,
            },
        );
    }
    checker
        .source_record_fields
        .insert(id, ordinals.into_boxed_slice());
    Some(result)
}

fn check_source_expression(
    node: &SyntaxNode,
    expected: Option<&CanonicalType>,
    module: &ResolvedModule,
    generics: &[Box<str>],
    environment: &mut SourceEnvironment,
    checker: &mut TypeChecker,
) -> Option<CanonicalType> {
    // Where a type is left open, nothing is asked for.
    let expected = expected.filter(|ty| **ty != OPEN);
    // Walk transparent precedence wrappers once. They commonly share one span,
    // so recording the same type at every level only repeats allocation and lookup.
    let range_start = checker.expression_ranges.len();
    let result = (|| {
        let mut current = node.clone();
        loop {
            if !matches!(
                syntax_kind(&current),
                Some(
                    SyntaxKind::Expression
                        | SyntaxKind::ContractExpression
                        | SyntaxKind::LogicalOr
                        | SyntaxKind::LogicalAnd
                        | SyntaxKind::Equality
                        | SyntaxKind::Comparison
                        | SyntaxKind::BitOr
                        | SyntaxKind::BitXor
                        | SyntaxKind::BitAnd
                        | SyntaxKind::Shift
                        | SyntaxKind::Additive
                        | SyntaxKind::Multiplicative
                        | SyntaxKind::Unary
                        | SyntaxKind::Postfix
                        | SyntaxKind::Primary
                        | SyntaxKind::Literal
                )
            ) || current
                .direct_tokens()
                .any(|token| matches!(token.leaf_kind(), LeafKind::Token(_)))
            {
                break;
            }
            let mut children = current.children();
            let Some(nested) = children.next() else { break };
            if children.next().is_some() {
                break;
            }
            if checker.exhausted || !checker.charge_operations(1) {
                return None;
            }
            let range = current.text_range();
            if checker.expression_ranges.len() == range_start
                || checker.expression_ranges.last() != Some(&range)
            {
                checker.expression_ranges.push(range);
            }
            current = nested;
        }
        let result = check_source_expression_inner(
            &current,
            expected,
            module,
            generics,
            environment,
            checker,
        );
        if let Some(ty) = &result {
            let range = current.text_range();
            if checker.expression_ranges.len() == range_start
                || checker.expression_ranges.last() != Some(&range)
            {
                checker.expression_ranges.push(range);
            }
            for range in &checker.expression_ranges[range_start..] {
                let id = SourceExpressionId::new(module.source_ordinal(), range.start, range.end);
                // Diverging expressions retain their bottom type under context.
                if checker.source_types.get(&id)
                    != Some(&CanonicalType::Primitive(PrimitiveType::Never))
                {
                    checker.source_types.insert(id, ty.clone());
                }
            }
        }
        result
    })();
    checker.expression_ranges.truncate(range_start);
    result
}

fn check_source_expression_inner(
    node: &SyntaxNode,
    expected: Option<&CanonicalType>,
    module: &ResolvedModule,
    generics: &[Box<str>],
    environment: &mut SourceEnvironment,
    checker: &mut TypeChecker,
) -> Option<CanonicalType> {
    if checker.exhausted || !checker.charge_operations(1) {
        return None;
    }
    let id = expression_id(module, node);
    match syntax_kind(node)? {
        SyntaxKind::Expression | SyntaxKind::ContractExpression => {
            let nested = node.children().next()?;
            check_source_expression(&nested, expected, module, generics, environment, checker)
        }
        SyntaxKind::Primary => {
            let builtin = node.children_with_tokens().find_map(|element| {
                let token = element.into_token()?;
                match token.leaf_kind() {
                    LeafKind::Token(kind @ (TokenKind::KwAssert | TokenKind::KwPanic)) => {
                        Some(kind)
                    }
                    _ => None,
                }
            });
            if let Some(builtin) = builtin {
                let argument = child(node, SyntaxKind::Expression)?;
                let argument_type = if builtin == TokenKind::KwAssert {
                    PrimitiveType::Bool
                } else {
                    PrimitiveType::Text
                };
                check_source_expression(
                    &argument,
                    Some(&CanonicalType::Primitive(argument_type)),
                    module,
                    generics,
                    environment,
                    checker,
                )?;
                if checker.in_contract {
                    checker.emit_reason("E5002", &id, "panic");
                    return None;
                }
                checker.observe_effect(Effect::Panic, &id);
                let result = if builtin == TokenKind::KwPanic {
                    PrimitiveType::Never
                } else {
                    PrimitiveType::Unit
                };
                check_synthesized(CanonicalType::Primitive(result), expected, &id, checker)
            } else {
                let nested = node.children().next()?;
                check_source_expression(&nested, expected, module, generics, environment, checker)
            }
        }
        SyntaxKind::LogicalOr
        | SyntaxKind::LogicalAnd
        | SyntaxKind::Equality
        | SyntaxKind::Comparison
        | SyntaxKind::BitOr
        | SyntaxKind::BitXor
        | SyntaxKind::BitAnd
        | SyntaxKind::Shift
        | SyntaxKind::Additive
        | SyntaxKind::Multiplicative => {
            check_source_binary(node, expected, module, generics, environment, checker)
        }
        SyntaxKind::Unary => {
            check_source_unary(node, expected, module, generics, environment, checker)
        }
        SyntaxKind::Postfix => {
            check_source_postfix(node, expected, module, generics, environment, checker)
        }
        SyntaxKind::Literal => {
            if token_text(node, TokenKind::KwTrue).is_some()
                || token_text(node, TokenKind::KwFalse).is_some()
            {
                let result = check_synthesized(
                    CanonicalType::Primitive(PrimitiveType::Bool),
                    expected,
                    &id,
                    checker,
                );
                if result.is_some() {
                    checker.source_literals.insert(
                        id,
                        CheckedScalarLiteral::Bool(token_text(node, TokenKind::KwTrue).is_some()),
                    );
                }
                result
            } else {
                let nested = node.children().next()?;
                check_source_expression(&nested, expected, module, generics, environment, checker)
            }
        }
        SyntaxKind::IntegerLiteral => {
            let literal = token_text(node, TokenKind::IntegerLiteral)?;
            let result = checker.check_integer_literal(literal, expected, &id);
            if let Some(value) = parse_integer(literal) {
                if result == Some(CanonicalType::Primitive(PrimitiveType::Usize))
                    && value > ((1_u128 << environment.pointer_width) - 1)
                {
                    checker.emit("T3002", &id, result, None, true);
                    return None;
                }
                let fact = result.as_ref().and_then(|ty| {
                    CheckedScalarLiteral::integer(ty, value, environment.pointer_width)
                });
                if let Some(fact) = fact {
                    checker.source_literals.insert(id, fact);
                }
            }
            result
        }
        SyntaxKind::FloatLiteral => {
            let literal = token_text(node, TokenKind::FloatLiteral)?;
            let result = checker.check_float_literal(literal, expected, &id)?;
            let NormalizedValue::Float { spelling, .. } = pattern::normalized_literal(literal)?
            else {
                return None;
            };
            let fact = match result {
                CanonicalType::Primitive(PrimitiveType::F32) => {
                    CheckedScalarLiteral::F32(spelling.parse::<f32>().ok()?.to_bits())
                }
                CanonicalType::Primitive(PrimitiveType::F64) => {
                    CheckedScalarLiteral::F64(spelling.parse::<f64>().ok()?.to_bits())
                }
                _ => return None,
            };
            checker.source_literals.insert(id, fact);
            Some(result)
        }
        SyntaxKind::CharLiteral => {
            let literal = token_text(node, TokenKind::CharacterLiteral)?;
            let NormalizedValue::Character(value) = pattern::normalized_literal(literal)? else {
                return None;
            };
            let result = check_synthesized(
                CanonicalType::Primitive(PrimitiveType::Char),
                expected,
                &id,
                checker,
            );
            if result.is_some() {
                checker
                    .source_literals
                    .insert(id, CheckedScalarLiteral::Character(value));
            }
            result
        }
        SyntaxKind::TextLiteral => {
            let literal = token_text(node, TokenKind::TextLiteral)?;
            let NormalizedValue::Text(value) = pattern::normalized_literal(literal)? else {
                return None;
            };
            let ty = check_synthesized(
                CanonicalType::Primitive(PrimitiveType::Text),
                expected,
                &id,
                checker,
            )?;
            checker.source_text_literals.insert(id, value);
            Some(ty)
        }
        SyntaxKind::PathPrimary => {
            if let Some(initializer) = child(node, SyntaxKind::RecordInitializer) {
                return check_source_record(
                    node,
                    &initializer,
                    expected,
                    module,
                    generics,
                    environment,
                    checker,
                );
            }
            let path = child(node, SyntaxKind::Path)?;
            let name = pattern::path_segments(&path).join("::");
            if let Some(binding) = PRELUDE_INTEGER_CONSTANTS
                .iter()
                .find(|constant| constant.path == name)
            {
                let primitive = PrimitiveType::parse(binding.ty)?;
                let ty =
                    check_synthesized(CanonicalType::Primitive(primitive), expected, &id, checker)?;
                let text = if environment.pointer_width == 32 {
                    binding.value_32
                } else {
                    binding.value_64
                };
                let value = if binding.ty.starts_with('i') {
                    ConstValue::Signed(text.parse().ok()?)
                } else {
                    ConstValue::Unsigned(text.parse().ok()?)
                };
                let literal = conversion::scalar_literal(&ty, &value, environment.pointer_width)?;
                checker.source_literals.insert(id, literal);
                return Some(ty);
            }
            let local_name = local_name(&name, module).unwrap_or_default();
            if matches!(local_name, "null" | "undefined" | "nil") {
                checker.emit("T3011", &id, None, None, true);
                return None;
            }
            if let Some(constructor) = pattern::variant_constructor(
                module,
                &environment.pattern_definitions,
                &pattern::path_segments(&path),
            ) {
                return pattern::check_variant_constructor(
                    constructor,
                    None,
                    expected,
                    module,
                    generics,
                    environment,
                    checker,
                    &id,
                );
            }
            if let Some(mut function) = environment
                .functions
                .get(name.as_str())
                .or_else(|| environment.functions.get(local_name))
                .cloned()
            {
                let type_arguments =
                    instantiation::function_value_arguments(&function, expected, &id, checker)?;
                let template = TypeTemplate::Canonical(function.canonical);
                let substitutions = type_arguments.iter().cloned().map(Some).collect::<Vec<_>>();
                function.canonical = checker.instantiate(&template, &substitutions)?;
                let actual = function.canonical.clone();
                let result = if let Some(expected) = expected {
                    effects::check_function_value(&function, expected, &id, checker)
                } else {
                    checker.accept(function.canonical)
                };
                if result.is_some() {
                    if function.prelude.is_none()
                        && let Some(owner) = &checker.current_declaration
                    {
                        checker.source_function_uses.insert(
                            id,
                            CheckedFunctionUse {
                                expression: ExpressionLabel::new(&id, &checker.source_modules),
                                owner: owner.clone(),
                                definition: function.generic.symbol().into(),
                                arguments: type_arguments,
                            },
                        );
                    }
                    checker
                        .source_function_values
                        .insert(id, function.generic.symbol().into());
                    let query = match name.as_str() {
                        "text::byte_len" => Some(CheckedTextQuery::ByteLen),
                        "text::scalar_count" => Some(CheckedTextQuery::ScalarCount),
                        "text::scalar_at" => Some(CheckedTextQuery::ScalarAt),
                        _ => None,
                    };
                    if let Some(query) = query.filter(|_| function.prelude.is_some()) {
                        if let CanonicalType::Function { parameters, .. } = &actual {
                            let copy = parameters
                                .iter()
                                .map(|parameter| {
                                    ownership::is_copy(
                                        &parameter.ty,
                                        &environment.copy_definitions,
                                        checker,
                                        1,
                                    )
                                })
                                .collect();
                            checker
                                .source_parameter_copy
                                .insert(function.generic.symbol().into(), copy);
                        }
                        checker
                            .source_builtin_function_values
                            .insert(function.generic.symbol().into(), (actual, query));
                    }
                }
                return result;
            }
            let Some(ty) = environment.values.get(local_name).cloned() else {
                checker.emit_no_value(&id, &name, expected, environment);
                return None;
            };
            let result = if let Some(expected) = expected {
                if matches!(
                    (&ty, expected),
                    (
                        CanonicalType::Function { .. },
                        CanonicalType::Function { .. }
                    )
                ) && ty != *expected
                {
                    checker.source_function_view_inputs.insert(id, ty.clone());
                }
                effects::check_typed_function_value(&ty, expected, &id, checker)
            } else {
                checker.accept(ty)
            };
            if result.is_some() {
                if let Some(descriptor) = environment.local_binders.get(local_name) {
                    checker.source_local_reads.insert(id, descriptor.clone());
                } else if let Some(symbol) = environment.constant_symbols.get(local_name) {
                    checker.source_constant_reads.insert(id, symbol.clone());
                }
            }
            result
        }
        SyntaxKind::TupleOrGroup => {
            check_source_tuple(node, expected, module, generics, environment, checker)
        }
        SyntaxKind::ArrayExpression | SyntaxKind::ArrayRepeatExpression => {
            check_source_array(node, expected, module, generics, environment, checker)
        }
        SyntaxKind::IfExpression => {
            check_source_if(node, expected, module, generics, environment, checker)
        }
        SyntaxKind::MatchExpression => {
            pattern::check_match(node, expected, module, generics, environment, checker)
        }
        SyntaxKind::LoopExpression => {
            let mut loop_environment = environment.clone();
            let exit = LoopExit::new(expected.cloned(), None);
            loop_environment.loop_results.push(exit.clone());
            if let Some(block) = child(node, SyntaxKind::Block) {
                let ty = check_source_block(
                    &block,
                    None,
                    module,
                    generics,
                    &mut loop_environment,
                    checker,
                );
                if let Some(value) = children_vec(&block, SyntaxKind::Expression).last() {
                    refuse_ignored_result(ty, value, module, checker);
                }
            }
            if exit.wrong.get() {
                return None;
            }
            let result = exit
                .result
                .borrow()
                .clone()
                .unwrap_or(CanonicalType::Primitive(PrimitiveType::Never));
            checker.source_types.insert(id, result.clone());
            check_synthesized(result, expected, &id, checker)
        }
        SyntaxKind::WhileExpression => {
            let condition = child(node, SyntaxKind::Expression)?;
            check_source_expression(
                &condition,
                Some(&CanonicalType::Primitive(PrimitiveType::Bool)),
                module,
                generics,
                environment,
                checker,
            )?;
            let block = child(node, SyntaxKind::Block)?;
            let unit = CanonicalType::Primitive(PrimitiveType::Unit);
            let mut loop_environment = environment.clone();
            loop_environment.loop_results.push(LoopExit::unit());
            let _ = check_source_block(
                &block,
                Some(&unit),
                module,
                generics,
                &mut loop_environment,
                checker,
            )?;
            check_synthesized(unit, expected, &id, checker)
        }
        SyntaxKind::ForExpression => {
            let unit = check_source_for(node, module, generics, environment, checker)?;
            check_synthesized(unit, expected, &id, checker)
        }
        SyntaxKind::Block => {
            check_source_block(node, expected, module, generics, environment, checker)
        }
        SyntaxKind::TypedHole => {
            let name = child(node, SyntaxKind::Identifier)
                .and_then(|identifier| {
                    token_text(&identifier, TokenKind::Identifier).map(Box::<str>::from)
                })
                .unwrap_or_default();
            checker.check_hole(&name, expected, &id)
        }
        _ => None,
    }
}

/// EXP-007. Both ends share one integer type. The counter is new in each pass
/// and only the body sees it.
fn check_source_for(
    node: &SyntaxNode,
    module: &ResolvedModule,
    generics: &[Box<str>],
    environment: &mut SourceEnvironment,
    checker: &mut TypeChecker,
) -> Option<CanonicalType> {
    let ends = children_vec(node, SyntaxKind::Expression);
    let [start, end] = ends.as_slice() else {
        return None;
    };
    // `0..count` counts in the type of `count`, so look at that end first.
    let (first, second) = if plain_number(start) && !plain_number(end) {
        (end, start)
    } else {
        (start, end)
    };
    let ty = check_source_expression(first, None, module, generics, environment, checker)?;
    let integer = OperandConstraint::Family(TypeFamily::Integer);
    if !constraint_accepts_primitive(&integer, &ty) {
        checker.emit_reason("T3001", &expression_id(module, first), "range_of_integers");
        return None;
    }
    check_source_expression(second, Some(&ty), module, generics, environment, checker)?;
    let mut inner = environment.clone();
    if let Some(site) = child(node, SyntaxKind::Identifier) {
        let name: Box<str> = identifier(&site)?.into();
        let id = expression_id(module, &site);
        if visible_name_conflict(environment, generics, &name) {
            let suggested_name = suggest_name(environment, generics, &name);
            checker.emit_name_conflict(&id, suggested_name);
            return None;
        }
        if let Some(descriptor) = environment.binder_descriptors.get(&id).cloned() {
            inner.local_binders.insert(name.clone(), descriptor.clone());
            checker.source_binders.insert(id, descriptor);
        }
        inner.values.insert(name, ty);
    }
    let unit = CanonicalType::Primitive(PrimitiveType::Unit);
    inner.loop_results.push(LoopExit::unit());
    let body = child(node, SyntaxKind::Block)?;
    check_source_block(&body, Some(&unit), module, generics, &mut inner, checker)?;
    Some(unit)
}

/// OP-002 and EXP-008. A number that says nothing about its own type, such as
/// `0`, `-3` or `2 * (1 + 1)`, or a branch that can only give such numbers. It
/// takes the type of whatever it is used with.
fn plain_number(node: &SyntaxNode) -> bool {
    match syntax_kind(node) {
        Some(SyntaxKind::IntegerLiteral) => token_text(node, TokenKind::IntegerLiteral)
            .is_some_and(|text| integer_suffix_type(text).is_none()),
        Some(SyntaxKind::FloatLiteral) => token_text(node, TokenKind::FloatLiteral)
            .is_some_and(|text| float_suffix_type(text).is_none()),
        Some(SyntaxKind::Block | SyntaxKind::IfExpression | SyntaxKind::MatchExpression) => {
            let results = branch_results(node);
            !results.is_empty() && results.iter().all(plain_number)
        }
        // An operator, parentheses or a step of the grammar.
        _ => {
            let signs = node.direct_tokens().all(|token| match token.leaf_kind() {
                LeafKind::Token(kind) => matches!(
                    kind,
                    TokenKind::Plus
                        | TokenKind::Minus
                        | TokenKind::Star
                        | TokenKind::Slash
                        | TokenKind::Percent
                        | TokenKind::Ampersand
                        | TokenKind::Pipe
                        | TokenKind::Caret
                        | TokenKind::Tilde
                        | TokenKind::ShiftLeft
                        | TokenKind::ShiftRight
                        | TokenKind::LeftParen
                        | TokenKind::RightParen
                ),
                _ => true,
            });
            let mut parts = node.children().peekable();
            signs && parts.peek().is_some() && parts.all(|part| plain_number(&part))
        }
    }
}

/// What a block, an `if` or a `match` can give. An `if` without `else` gives no
/// value, and neither does a block that ends in a statement.
fn branch_results(node: &SyntaxNode) -> Vec<SyntaxNode> {
    match syntax_kind(node) {
        Some(SyntaxKind::Block) => {
            let value = child(node, SyntaxKind::Expression);
            value.into_iter().collect()
        }
        Some(SyntaxKind::IfExpression) => {
            let branch = |part: &SyntaxNode| {
                let kind = syntax_kind(part);
                kind == Some(SyntaxKind::Block) || kind == Some(SyntaxKind::IfExpression)
            };
            let branches = node.children().filter(branch).collect::<Vec<_>>();
            if branches.len() == 2 {
                branches
            } else {
                Vec::new()
            }
        }
        Some(SyntaxKind::MatchExpression) => children_vec(node, SyntaxKind::MatchArm)
            .iter()
            .filter_map(|arm| children_vec(arm, SyntaxKind::Expression).pop())
            .collect(),
        _ => Vec::new(),
    }
}

/// Which operand decides the type of the plain numbers to its left, if one does.
fn deciding_operand(symbols: &[Box<str>], operands: &[SyntaxNode]) -> Option<usize> {
    if !plain_number(operands.first()?) {
        return None;
    }
    for (symbol, position) in symbols.iter().zip(1..) {
        let same = operator_binding(symbol, 2)?.operands.get(1);
        if same != Some(&OperandConstraint::SameTypeAs(0)) {
            return None;
        }
        if !plain_number(&operands[position]) {
            return Some(position);
        }
    }
    None
}

/// Whether something in `node` learns its type only from how the result is used,
/// as in `0 < make()` for `fn make<T>() -> T`, or `Option::None`.
fn needs_context(
    node: &SyntaxNode,
    module: &ResolvedModule,
    environment: &SourceEnvironment,
) -> bool {
    let open = |part: &SyntaxNode| needs_context(part, module, environment);
    match syntax_kind(node) {
        // Statements, conditions and patterns stand on their own.
        Some(SyntaxKind::Block | SyntaxKind::IfExpression | SyntaxKind::MatchExpression) => {
            branch_results(node).iter().any(open)
        }
        Some(SyntaxKind::LoopExpression) => {
            let mut exits = Vec::new();
            descendants(node, SyntaxKind::BreakStatement, &mut exits);
            exits.iter().any(open)
        }
        Some(SyntaxKind::TypedHole) => true,
        Some(SyntaxKind::ArrayExpression) if node.children().next().is_none() => true,
        Some(SyntaxKind::Path) => open_path(node, module, environment),
        _ => node.children().any(|part| open(&part)),
    }
}

/// Whether what this path names leaves one of its type parameters open.
fn open_path(path: &SyntaxNode, module: &ResolvedModule, environment: &SourceEnvironment) -> bool {
    fn parameters(template: &TypeTemplate, found: &mut BTreeSet<u32>) {
        match template {
            TypeTemplate::Canonical(_) => {}
            TypeTemplate::Parameter(index) => {
                found.insert(*index);
            }
            TypeTemplate::Nominal {
                arguments: parts, ..
            }
            | TypeTemplate::Tuple(parts) => {
                parts.iter().for_each(|part| parameters(part, found));
            }
            TypeTemplate::Array { element, .. } => parameters(element, found),
        }
    }
    let mut given = BTreeSet::new();
    let mut wanted = BTreeSet::new();
    let definitions = &environment.pattern_definitions;
    if let Some((arity, payload)) =
        pattern::constructor_types(definitions, module, &pattern::path_segments(path))
    {
        payload.for_each(|template| parameters(template, &mut given));
        wanted.extend(0..arity as u32);
    } else {
        let name = path_name(path);
        let local = name.rsplit("::").next().unwrap_or(&name);
        let functions = &environment.functions;
        let Some(function) = functions
            .get(name.as_str())
            .or_else(|| functions.get(local))
        else {
            return false;
        };
        let known = function.generic.parameters.iter();
        known.for_each(|template| parameters(template, &mut given));
        parameters(&function.generic.result, &mut wanted);
    }
    !wanted.is_subset(&given)
}

fn numeric_type(ty: &CanonicalType) -> bool {
    matches!(ty, CanonicalType::Primitive(value) if value.is_numeric())
}

fn direct_operator_symbols(node: &SyntaxNode, arity: usize) -> Vec<Box<str>> {
    node.children_with_tokens()
        .filter_map(|element| match element {
            SyntaxElement::Token(token)
                if matches!(token.leaf_kind(), LeafKind::Token(_))
                    && operator_binding(token.text(), arity).is_some() =>
            {
                Some(token.text().into())
            }
            _ => None,
        })
        .collect()
}

fn source_operand_context(
    binding: &OperatorBinding,
    index: usize,
    operands: &[CanonicalType],
    expected_result: Option<&CanonicalType>,
) -> Option<CanonicalType> {
    match binding.operands.get(index)? {
        OperandConstraint::Exact(name) => {
            PrimitiveType::parse(name).map(CanonicalType::Primitive)
        }
        OperandConstraint::SameTypeAs(other) => operands.get(*other as usize).cloned(),
        constraint @ OperandConstraint::Family(_) => {
            matches!(binding.result, ResultConstraint::SameTypeAs(result) if result as usize == index)
                .then(|| expected_result.filter(|expected| constraint_accepts_primitive(constraint, expected)).cloned())
                .flatten()
        }
    }
}

// Follow the result-synthesis spine for count context. Known types are hints,
// never conversions; only an untyped literal/result hole defaults to usize.
fn shift_count_context(
    node: &SyntaxNode,
    environment: Option<&SourceEnvironment>,
    checker: &mut TypeChecker,
) -> Option<CanonicalType> {
    let mut current = node.clone();
    loop {
        if !checker.charge_operations(1) {
            return None;
        }
        match syntax_kind(&current)? {
            SyntaxKind::IntegerLiteral => {
                let text = token_text(&current, TokenKind::IntegerLiteral)?;
                return Some(CanonicalType::Primitive(
                    integer_suffix_type(text).unwrap_or(PrimitiveType::Usize),
                ));
            }
            SyntaxKind::PathPrimary => {
                let path = child(&current, SyntaxKind::Path)?;
                let name = path_name(&path);
                return environment?.values.get(name.as_str()).cloned();
            }
            SyntaxKind::Postfix => {
                let primary = child(&current, SyntaxKind::Primary)?;
                let suffixes = current.children().skip(1).collect::<Vec<_>>();
                if suffixes.is_empty() {
                    current = primary;
                    continue;
                }
                let [suffix] = suffixes.as_slice() else {
                    return None;
                };
                if syntax_kind(suffix) != Some(SyntaxKind::CallSuffix) {
                    return None;
                }
                let mut paths = Vec::new();
                descendants(&primary, SyntaxKind::Path, &mut paths);
                let name = path_name(paths.first()?);
                let scope = environment?;
                let local = name.rsplit("::").next().unwrap_or(&name);
                let Some(function) = scope
                    .functions
                    .get(name.as_str())
                    .or_else(|| scope.functions.get(local))
                else {
                    return match scope.values.get(name.as_str())? {
                        CanonicalType::Function { result, .. } => Some((**result).clone()),
                        _ => None,
                    };
                };
                if let TypeTemplate::Canonical(result) = &function.generic.result {
                    return Some(result.clone());
                }
                // A directly returned generic parameter can inherit a typed
                // argument, or the established usize context when unresolved.
                if let TypeTemplate::Parameter(result) = function.generic.result {
                    let arguments = child(suffix, SyntaxKind::ArgumentList)
                        .map(|list| children_vec(&list, SyntaxKind::Argument))
                        .unwrap_or_default();
                    if let Some(argument) =
                        function.generic.parameters.iter().zip(&arguments).find_map(
                            |(parameter, argument)| {
                                (parameter == &function.generic.result).then_some(argument)
                            },
                        )
                    {
                        current = child(argument, SyntaxKind::Expression)?;
                        continue;
                    }
                    // `unbox(b)` has the type that `b` holds.
                    let mut parameters = function.generic.parameters.iter();
                    if parameters.any(|parameter| parameter.mentions(result)) {
                        return None;
                    }
                    return Some(CanonicalType::Primitive(PrimitiveType::Usize));
                }
                return None;
            }
            SyntaxKind::IfExpression => {
                // A typed/indexed branch need not expose a syntactic anchor;
                // another branch's literal still receives the count context.
                for branch in current.children().filter(|branch| {
                    matches!(
                        syntax_kind(branch),
                        Some(SyntaxKind::Block | SyntaxKind::IfExpression)
                    )
                }) {
                    if let Some(context) = shift_count_context(&branch, environment, checker) {
                        return Some(context);
                    }
                }
                return None;
            }
            SyntaxKind::Block => {
                current = child(&current, SyntaxKind::Expression)?;
            }
            SyntaxKind::Additive
            | SyntaxKind::Multiplicative
            | SyntaxKind::Shift
            | SyntaxKind::BitAnd
            | SyntaxKind::BitOr
            | SyntaxKind::BitXor
            | SyntaxKind::Unary => {
                let next = current.children().next()?;
                current = next;
            }
            SyntaxKind::Expression
            | SyntaxKind::ContractExpression
            | SyntaxKind::Primary
            | SyntaxKind::Literal
            | SyntaxKind::TupleOrGroup
            | SyntaxKind::LogicalOr
            | SyntaxKind::LogicalAnd
            | SyntaxKind::Equality
            | SyntaxKind::Comparison => {
                let first = {
                    let mut children = current.children();
                    let first = children.next()?;
                    if children.next().is_some() {
                        return None;
                    }
                    first
                };
                current = first;
            }
            _ => return None,
        }
    }
}

fn check_source_binary(
    node: &SyntaxNode,
    expected: Option<&CanonicalType>,
    module: &ResolvedModule,
    generics: &[Box<str>],
    environment: &mut SourceEnvironment,
    checker: &mut TypeChecker,
) -> Option<CanonicalType> {
    let operands = node.children().collect::<Vec<_>>();
    let symbols = direct_operator_symbols(node, 2);
    let first = operands.first()?;
    if symbols.is_empty() {
        return check_source_expression(first, expected, module, generics, environment, checker);
    }
    if operands.len() != symbols.len() + 1 {
        return None;
    }
    let first_binding = operator_binding(&symbols[0], 2)?;
    let mut left_context = source_operand_context(first_binding, 0, &[], expected);
    // `0 < count` compares in the type of `count`, so look at that side first.
    let mut decided = None;
    if left_context.is_none()
        && let Some(position) = deciding_operand(&symbols, &operands)
        && !needs_context(&operands[position], module, environment)
    {
        let operand = &operands[position];
        let ty = check_source_expression(operand, None, module, generics, environment, checker)?;
        left_context = numeric_type(&ty).then(|| ty.clone());
        decided = Some((position, ty));
    }
    let mut current = check_source_expression(
        first,
        left_context.as_ref(),
        module,
        generics,
        environment,
        checker,
    )?;
    let mut exact_current = conversion::known_value(first, module, environment, checker);
    for (position, (symbol, right)) in symbols.iter().zip(&operands[1..]).enumerate() {
        let binding = operator_binding(symbol, 2)?;
        let right_context = if binding
            .failures
            .contains(&FailureMode::ShiftCountOutOfRange)
        {
            shift_count_context(right, Some(environment), checker)
        } else {
            source_operand_context(binding, 1, &[current.clone()], expected)
        };
        let right = match (&decided, &right_context) {
            (Some((at, ty)), Some(wanted)) if *at == position + 1 => {
                checker.check_value(ty, wanted, &expression_id(module, right))?
            }
            _ => check_source_expression(
                right,
                right_context.as_ref(),
                module,
                generics,
                environment,
                checker,
            )?,
        };
        let operand_types = [current.clone(), right.clone()];
        let exact_right =
            conversion::known_value(&operands[position + 1], module, environment, checker);
        let exact_result =
            exact_current
                .as_ref()
                .zip(exact_right.as_ref())
                .and_then(|(left, right)| {
                    const_eval::numeric_binary(
                        symbol,
                        &current,
                        left,
                        right,
                        environment.pointer_width,
                    )
                    .ok()
                });
        let id = expression_id(module, node);
        let typed = checker.check_operator(
            symbol,
            &operand_types,
            &environment.equality_definitions,
            &id,
        )?;
        if !typed.failures().is_empty() {
            let safe = exact_result.is_some();
            if checker.in_contract {
                if !safe {
                    checker.emit_reason("E5002", &id, "partial_operator");
                }
            } else if !safe {
                checker.observe_effect(Effect::Panic, &id);
            }
        }
        exact_current = exact_result;
        current = typed.result.clone();
    }
    if let Some(value) = exact_current
        && let Some(literal) =
            conversion::scalar_literal(&current, &value, environment.pointer_width)
    {
        checker
            .source_literals
            .insert(expression_id(module, node), literal);
    }
    check_synthesized(current, expected, &expression_id(module, node), checker)
}

fn check_source_unary(
    node: &SyntaxNode,
    expected: Option<&CanonicalType>,
    module: &ResolvedModule,
    generics: &[Box<str>],
    environment: &mut SourceEnvironment,
    checker: &mut TypeChecker,
) -> Option<CanonicalType> {
    let operand = node.children().next()?;
    let symbols = direct_operator_symbols(node, 1);
    if symbols.is_empty() {
        return check_source_expression(&operand, expected, module, generics, environment, checker);
    }
    let innermost = operator_binding(symbols.last()?, 1)?;
    let operand_context = source_operand_context(innermost, 0, &[], expected);
    let mut current = check_source_expression(
        &operand,
        operand_context.as_ref(),
        module,
        generics,
        environment,
        checker,
    )?;
    let mut exact_current = conversion::known_value(&operand, module, environment, checker);
    for symbol in symbols.iter().rev() {
        let operand_types = [current.clone()];
        let id = expression_id(module, node);
        let typed = checker.check_operator(
            symbol,
            &operand_types,
            &environment.equality_definitions,
            &id,
        )?;
        let exact_result = exact_current.as_ref().and_then(|value| {
            const_eval::numeric_unary(symbol, &current, value, environment.pointer_width).ok()
        });
        if !typed.failures().is_empty() {
            let safe = exact_result.is_some();
            if checker.in_contract {
                if !safe {
                    checker.emit_reason("E5002", &id, "partial_operator");
                }
            } else if !safe {
                checker.observe_effect(Effect::Panic, &id);
            }
        }
        exact_current = exact_result;
        current = typed.result.clone();
    }
    if let Some(value) = exact_current
        && let Some(literal) =
            conversion::scalar_literal(&current, &value, environment.pointer_width)
    {
        checker
            .source_literals
            .insert(expression_id(module, node), literal);
    }
    check_synthesized(current, expected, &expression_id(module, node), checker)
}

fn check_synthesized(
    actual: CanonicalType,
    expected: Option<&CanonicalType>,
    expression: &(impl ExpressionSubject + ?Sized),
    checker: &mut TypeChecker,
) -> Option<CanonicalType> {
    if let Some(expected) = expected {
        checker.check_value(&actual, expected, expression)
    } else {
        checker.accept(actual)
    }
}

fn check_source_postfix(
    node: &SyntaxNode,
    expected: Option<&CanonicalType>,
    module: &ResolvedModule,
    generics: &[Box<str>],
    environment: &mut SourceEnvironment,
    checker: &mut TypeChecker,
) -> Option<CanonicalType> {
    let primary = child(node, SyntaxKind::Primary)?;
    let suffixes = node.children().skip(1).collect::<Vec<_>>();
    if suffixes.is_empty() {
        return check_source_expression(&primary, expected, module, generics, environment, checker);
    }
    let mut current = None;
    for (index, suffix) in suffixes.iter().enumerate() {
        let diagnostics_before = checker.diagnostics.len();
        current = match syntax_kind(suffix)? {
            SyntaxKind::CallSuffix => {
                let path = (index == 0).then(|| direct_source_path(&primary)).flatten();
                let name = path.as_ref().map(path_name).unwrap_or_default();
                let local_name = local_name(&name, module).unwrap_or_default();
                let arguments = child(suffix, SyntaxKind::ArgumentList)
                    .map(|list| children_vec(&list, SyntaxKind::Argument))
                    .unwrap_or_default();
                let expected = (index + 1 == suffixes.len()).then_some(expected).flatten();
                if let Some((target, policy)) = path.as_ref().and_then(|path| {
                    conversion::target(
                        path,
                        module,
                        &environment.aliases,
                        checker.limits.max_type_depth,
                    )
                }) {
                    conversion::check_call(
                        node,
                        suffix,
                        target,
                        policy,
                        expected,
                        module,
                        generics,
                        environment,
                        checker,
                    )
                } else if let Some(constructor) = path.as_ref().and_then(|path| {
                    pattern::variant_constructor(
                        module,
                        &environment.pattern_definitions,
                        &pattern::path_segments(path),
                    )
                }) {
                    pattern::check_variant_constructor(
                        constructor,
                        Some(&arguments),
                        expected,
                        module,
                        generics,
                        environment,
                        checker,
                        &expression_id(module, node),
                    )
                } else if let Some(function) = environment
                    .functions
                    .get(name.as_str())
                    .or_else(|| environment.functions.get(local_name))
                    .cloned()
                {
                    check_source_call(
                        &function,
                        &arguments,
                        expected,
                        module,
                        generics,
                        environment,
                        checker,
                        &expression_id(module, node),
                    )
                } else {
                    let callable = match current.take() {
                        Some(callable) => callable,
                        None => check_source_expression(
                            &primary,
                            None,
                            module,
                            generics,
                            environment,
                            checker,
                        )?,
                    };
                    checker
                        .source_indirect_calls
                        .insert(expression_id(module, suffix), callable.clone());
                    check_source_function_type_call(
                        &callable,
                        &arguments,
                        expected,
                        module,
                        generics,
                        environment,
                        checker,
                        &expression_id(module, node),
                    )
                }
            }
            SyntaxKind::FieldSuffix => {
                let base = match current.take() {
                    Some(base) => base,
                    None => check_source_expression(
                        &primary,
                        None,
                        module,
                        generics,
                        environment,
                        checker,
                    )?,
                };
                let field = token_text(suffix, TokenKind::Identifier)?;
                let place = expression_id(module, suffix);
                let (ordinal, field_type) =
                    check_field(&base, field, &place, module, environment, checker)?;
                checker
                    .source_field_projections
                    .insert(place, ordinal as u32);
                Some(field_type)
            }
            SyntaxKind::IndexSuffix => {
                let base = match current.take() {
                    Some(base) => base,
                    None => check_source_expression(
                        &primary,
                        None,
                        module,
                        generics,
                        environment,
                        checker,
                    )?,
                };
                let index_expression = child(suffix, SyntaxKind::Expression)?;
                let diagnostics_before = checker.diagnostics.len();
                let index_type = check_source_expression(
                    &index_expression,
                    Some(&CanonicalType::Primitive(PrimitiveType::Usize)),
                    module,
                    generics,
                    environment,
                    checker,
                );
                for diagnostic in &mut checker.diagnostics[diagnostics_before..] {
                    if diagnostic.code == "T3003" {
                        diagnostic.code = "T3001";
                    }
                }
                index_type?;
                check_source_index_effect(
                    &base,
                    &index_expression,
                    suffix,
                    module,
                    environment,
                    checker,
                );
                let place = expression_id(module, suffix);
                let element = element_type(base, &place, checker)?;
                checker.source_types.insert(place, element.clone());
                Some(element)
            }
            SyntaxKind::TrySuffix => {
                let base = match current.take() {
                    Some(base) => base,
                    None => check_source_expression(
                        &primary,
                        None,
                        module,
                        generics,
                        environment,
                        checker,
                    )?,
                };
                let propagated = propagation_payload(&base, environment.return_type.as_ref());
                if propagated.is_none() {
                    let types = (environment.return_type.clone(), Some(base));
                    checker.emit_mistake("T3001", &expression_id(module, suffix), types, |_| {
                        TypeMistake::CannotReturnEarly
                    });
                }
                propagated
            }
            _ => None,
        };
        if current.is_none() {
            if checker.diagnostics.len() == diagnostics_before {
                checker.emit("T3001", &expression_id(module, suffix), None, None, true);
            }
            return None;
        }
        if syntax_kind(suffix) == Some(SyntaxKind::CallSuffix) && index == 0 {
            let node_id = expression_id(module, node);
            let suffix_id = expression_id(module, suffix);
            if let Some(site) = checker.source_function_uses.remove(&node_id) {
                checker.source_function_uses.insert(suffix_id, site);
            }
            if let Some(target) = checker.source_direct_calls.get(&node_id).cloned() {
                checker.source_direct_calls.insert(suffix_id, target);
            }
            if let Some(call) = checker.source_builtin_calls.get(&node_id).copied() {
                checker.source_builtin_calls.insert(suffix_id, call);
            }
            if let Some(query) = checker.source_text_queries.get(&node_id).copied() {
                checker.source_text_queries.insert(suffix_id, query);
            }
        }
        checker
            .source_postfix_types
            .insert(expression_id(module, suffix), current.clone()?);
    }
    check_synthesized(current?, expected, &expression_id(module, node), checker)
}

fn direct_source_path(node: &SyntaxNode) -> Option<SyntaxNode> {
    let mut current = node.clone();
    loop {
        if syntax_kind(&current) == Some(SyntaxKind::PathPrimary) {
            return child(&current, SyntaxKind::Path);
        }
        if current.direct_tokens().any(|token| {
            matches!(token.leaf_kind(), LeafKind::Token(kind) if !matches!(kind, TokenKind::LeftParen | TokenKind::RightParen))
        }) { return None; }
        let mut children = current.children();
        let nested = children.next()?;
        if children.next().is_some() {
            return None;
        }
        current = nested;
    }
}

fn propagation_payload(
    operand: &CanonicalType,
    return_type: Option<&CanonicalType>,
) -> Option<CanonicalType> {
    let CanonicalType::Nominal {
        symbol: operand_symbol,
        arguments: operand_arguments,
    } = operand
    else {
        return None;
    };
    let CanonicalType::Nominal {
        symbol: return_symbol,
        arguments: return_arguments,
    } = return_type?
    else {
        return None;
    };
    if operand_symbol != return_symbol {
        return None;
    }
    let family = PRELUDE_NOMINAL_TYPES
        .iter()
        .find(|nominal| nominal.symbol == operand_symbol.as_ref())?;
    match (
        family.name,
        operand_arguments.as_ref(),
        return_arguments.as_ref(),
    ) {
        ("Option", [payload], [_]) => Some(payload.clone()),
        ("Result", [payload, operand_error], [_, return_error])
            if operand_error == return_error =>
        {
            Some(payload.clone())
        }
        _ => None,
    }
}

#[allow(clippy::too_many_arguments)]
fn check_source_call(
    function: &SourceFunction,
    arguments: &[SyntaxNode],
    expected: Option<&CanonicalType>,
    module: &ResolvedModule,
    generics: &[Box<str>],
    environment: &mut SourceEnvironment,
    checker: &mut TypeChecker,
    expression: &SourceExpressionId,
) -> Option<CanonicalType> {
    if !checker.begin_inference(function.generic.generic_names.len()) {
        return None;
    }
    let result = check_source_call_inner(
        function,
        arguments,
        expected,
        module,
        generics,
        environment,
        checker,
        expression,
    );
    checker.end_inference(function.generic.generic_names.len());
    result
}

/// The first type parameter that still stands for nothing, or for a type with an open part.
fn first_open(substitutions: &[Option<CanonicalType>]) -> Option<usize> {
    let mut known = substitutions.iter();
    known.position(|ty| ty.as_ref().is_none_or(CanonicalType::is_open))
}

#[allow(clippy::too_many_arguments)]
fn check_source_call_inner(
    function: &SourceFunction,
    arguments: &[SyntaxNode],
    expected: Option<&CanonicalType>,
    module: &ResolvedModule,
    generics: &[Box<str>],
    environment: &mut SourceEnvironment,
    checker: &mut TypeChecker,
    expression: &SourceExpressionId,
) -> Option<CanonicalType> {
    if arguments.len() != function.generic.parameters.len() {
        let (wanted, given) = (function.generic.parameters.len(), arguments.len());
        checker.emit_mistake("T3001", expression, (None, None), |_| {
            TypeMistake::ArgumentCount { wanted, given }
        });
        return None;
    }
    let mut substitutions = vec![None; function.generic.generic_names.len()];
    // Without a type parameter the result says nothing about the arguments. It is
    // compared at the end, like that of any other function.
    let result = &function.generic.result;
    if let Some(expected) = expected
        && result.has_parameter()
    {
        let index = checker.diagnostics.len();
        if !checker.collect_evidence(result, expected, expression, &mut substitutions) {
            // What is expected stood in for an argument here.
            if let Some(issue) = checker.diagnostics.get_mut(index) {
                std::mem::swap(&mut issue.expected, &mut issue.actual);
            }
            return None;
        }
    }
    // shortcut: evidence needs a complete argument type; extend for mutually incomplete constructors.
    for (template, argument) in function.generic.parameters.iter().zip(arguments) {
        if first_open(&substitutions).is_none() {
            break;
        }
        let argument_expression = child(argument, SyntaxKind::Expression)?;
        let mut probe = checker.clone();
        let mut probe_environment = environment.clone();
        let contextual = checker.instantiate(template, &substitutions);
        let actual = check_source_expression(
            &argument_expression,
            contextual.as_ref(),
            module,
            generics,
            &mut probe_environment,
            &mut probe,
        );
        if !checker.charge_operations(
            probe
                .metrics
                .operations
                .saturating_sub(checker.metrics.operations),
        ) {
            return None;
        }
        if let Some(actual) =
            actual.map(|actual| instantiation::source_evidence_type(template, actual))
            && !checker.collect_evidence(
                template,
                &actual,
                &expression_id(module, argument),
                &mut substitutions,
            )
        {
            return None;
        }
    }
    for ((template, mode), argument) in function
        .generic
        .parameters
        .iter()
        .zip(function.generic.parameter_modes.iter())
        .zip(arguments)
    {
        let marked_inout = argument
            .tokens()
            .find(|token| matches!(token.leaf_kind(), LeafKind::Token(_)))
            .is_some_and(|token| token.leaf_kind() == LeafKind::Token(TokenKind::KwInout));
        if marked_inout != (*mode == ParameterMode::Write) {
            let place = expression_id(module, argument);
            checker.emit_mistake("T3001", &place, (None, None), |_| {
                if marked_inout {
                    TypeMistake::UnwantedInout
                } else {
                    TypeMistake::NeedsInout
                }
            });
            return None;
        }
        let argument_expression = child(argument, SyntaxKind::Expression)?;
        let contextual = checker.instantiate(template, &substitutions);
        if contextual.is_none()
            && direct_source_path(&argument_expression).is_some_and(|path| {
                let name = path_name(&path);
                let functions = &environment.functions;
                functions
                    .get(name.as_str())
                    .or_else(|| functions.get(local_name(&name, module)?))
                    .is_some_and(|function| !function.generic.generic_names.is_empty())
            })
        {
            // A polymorphic value supplies no standalone type to infer this call.
            let ordinal = first_open(&substitutions).unwrap_or(0) as u32;
            checker.emit_for_parameter(ordinal, "T3004", expression, expected.cloned(), None);
            return None;
        }
        let actual = check_source_expression(
            &argument_expression,
            contextual.as_ref(),
            module,
            generics,
            environment,
            checker,
        )?;
        if !checker.collect_evidence(
            template,
            &actual,
            &expression_id(module, argument),
            &mut substitutions,
        ) {
            return None;
        }
    }
    if let Some(ordinal) = first_open(&substitutions) {
        let ordinal = ordinal as u32;
        checker.emit_for_parameter(ordinal, "T3004", expression, expected.cloned(), None);
        return None;
    }
    if let Some(operation) = function.prelude {
        for (name, arity, call) in [
            ("box", 1, CheckedBuiltinCall::Box),
            ("try_box", 1, CheckedBuiltinCall::TryBox),
            ("unbox", 1, CheckedBuiltinCall::Unbox),
            ("text::clone", 0, CheckedBuiltinCall::TextClone),
            ("text::try_clone", 0, CheckedBuiltinCall::TryTextClone),
            ("text::from_char", 0, CheckedBuiltinCall::TextFromChar),
            ("text::concat", 0, CheckedBuiltinCall::TextConcat),
            ("text::try_concat", 0, CheckedBuiltinCall::TryTextConcat),
            ("text::slice", 0, CheckedBuiltinCall::TextSlice),
        ] {
            if function.generic.symbol() == effects::prelude_symbol("fn", name, arity) {
                checker.source_builtin_calls.insert(expression.into(), call);
            }
        }
        for (name, query) in [
            ("text::byte_len", CheckedTextQuery::ByteLen),
            ("text::scalar_count", CheckedTextQuery::ScalarCount),
            ("text::scalar_at", CheckedTextQuery::ScalarAt),
        ] {
            if function.generic.symbol() == effects::prelude_symbol("fn", name, 0) {
                checker.source_text_queries.insert(expression.into(), query);
            }
        }
        if checker.in_contract {
            let reason = if operation == effects::PreludeOperation::Pure {
                "call"
            } else {
                "alloc"
            };
            checker.emit_reason("E5002", expression, reason);
            return None;
        }
        checker.observe_function_value_effects(&function.generic.effects, expression);
        checker.observe_allocation(operation, expression);
    } else {
        checker.observe_call(function.generic.symbol(), expression);
        checker
            .source_direct_calls
            .insert(expression.into(), function.generic.symbol().into());
    }
    if function.prelude.is_none()
        && let Some(owner) = &checker.current_declaration
    {
        checker.source_function_uses.insert(
            expression.into(),
            CheckedFunctionUse {
                expression: ExpressionLabel::new(&expression, &checker.source_modules),
                owner: owner.clone(),
                definition: function.generic.symbol().into(),
                arguments: substitutions
                    .iter()
                    .cloned()
                    .collect::<Option<Box<[_]>>>()?,
            },
        );
    }
    let result = checker.instantiate(&function.generic.result, &substitutions)?;
    check_synthesized(result, expected, expression, checker)
}

#[allow(clippy::too_many_arguments)]
fn check_source_function_type_call(
    callable: &CanonicalType,
    arguments: &[SyntaxNode],
    expected: Option<&CanonicalType>,
    module: &ResolvedModule,
    generics: &[Box<str>],
    environment: &mut SourceEnvironment,
    checker: &mut TypeChecker,
    expression: &SourceExpressionId,
) -> Option<CanonicalType> {
    let CanonicalType::Function {
        parameters,
        result,
        effects,
    } = callable
    else {
        let found = (None, Some(callable.clone()));
        checker.emit_mistake("T3001", expression, found, |_| TypeMistake::NotAFunction);
        return None;
    };
    if arguments.len() != parameters.len() {
        let (wanted, given) = (parameters.len(), arguments.len());
        checker.emit_mistake("T3001", expression, (None, None), |_| {
            TypeMistake::ArgumentCount { wanted, given }
        });
        return None;
    }
    for (parameter, argument) in parameters.iter().zip(arguments) {
        let marked_inout = argument
            .tokens()
            .find(|token| matches!(token.leaf_kind(), LeafKind::Token(_)))
            .is_some_and(|token| token.leaf_kind() == LeafKind::Token(TokenKind::KwInout));
        if marked_inout != (parameter.mode == ParameterMode::Write) {
            let place = expression_id(module, argument);
            checker.emit_mistake("T3001", &place, (None, None), |_| {
                if marked_inout {
                    TypeMistake::UnwantedInout
                } else {
                    TypeMistake::NeedsInout
                }
            });
            return None;
        }
        let argument_expression = child(argument, SyntaxKind::Expression)?;
        check_source_expression(
            &argument_expression,
            Some(&parameter.ty),
            module,
            generics,
            environment,
            checker,
        )?;
    }
    if checker.in_contract {
        checker.emit_reason("E5002", expression, "call");
        return None;
    }
    checker.observe_function_value_effects(effects, expression);
    check_synthesized((**result).clone(), expected, expression, checker)
}

fn check_source_tuple(
    node: &SyntaxNode,
    expected: Option<&CanonicalType>,
    module: &ResolvedModule,
    generics: &[Box<str>],
    environment: &mut SourceEnvironment,
    checker: &mut TypeChecker,
) -> Option<CanonicalType> {
    let expressions = children_vec(node, SyntaxKind::Expression);
    if expressions.is_empty() {
        return check_synthesized(
            CanonicalType::Primitive(PrimitiveType::Unit),
            expected,
            &expression_id(module, node),
            checker,
        );
    }
    let has_comma = node
        .direct_tokens()
        .any(|token| token.leaf_kind() == LeafKind::Token(TokenKind::Comma));
    if expressions.len() == 1 && !has_comma {
        return check_source_expression(
            &expressions[0],
            expected,
            module,
            generics,
            environment,
            checker,
        );
    }
    let contextual = match expected {
        Some(CanonicalType::Tuple(elements)) if elements.len() == expressions.len() => {
            Some(elements.as_ref())
        }
        Some(expected) => {
            checker.emit(
                "T3001",
                &expression_id(module, node),
                Some(expected.clone()),
                None,
                true,
            );
            return None;
        }
        None => None,
    };
    let elements = expressions
        .iter()
        .enumerate()
        .map(|(index, expression)| {
            check_source_expression(
                expression,
                contextual.map(|elements| &elements[index]),
                module,
                generics,
                environment,
                checker,
            )
        })
        .collect::<Option<Box<[_]>>>()?;
    check_synthesized(
        CanonicalType::Tuple(elements),
        expected,
        &expression_id(module, node),
        checker,
    )
}

fn check_source_array(
    node: &SyntaxNode,
    expected: Option<&CanonicalType>,
    module: &ResolvedModule,
    generics: &[Box<str>],
    environment: &mut SourceEnvironment,
    checker: &mut TypeChecker,
) -> Option<CanonicalType> {
    let expressions = children_vec(node, SyntaxKind::Expression);
    let repeat = syntax_kind(node) == Some(SyntaxKind::ArrayRepeatExpression);
    let length = if repeat {
        source_repeat_length(node, environment.pointer_width, module, checker)?
    } else {
        expressions.len() as u64
    };
    let contextual = match expected {
        Some(CanonicalType::Array {
            element,
            length: expected_length,
        }) if *expected_length == length => Some(element.as_ref()),
        Some(expected) => {
            checker.emit(
                "T3001",
                &expression_id(module, node),
                Some(expected.clone()),
                None,
                true,
            );
            return None;
        }
        None => None,
    };
    let mut element_type = contextual.filter(|ty| **ty != OPEN).cloned();
    // `[0, n]` holds what `n` is, so look at that element first.
    let mut early = BTreeMap::new();
    if element_type.is_none() && expressions.first().is_some_and(plain_number) {
        for (position, value) in expressions.iter().enumerate() {
            if plain_number(value) || needs_context(value, module, environment) {
                continue;
            }
            let ty = check_source_expression(value, None, module, generics, environment, checker)?;
            early.insert(position, ty.clone());
            if ty != CanonicalType::Primitive(PrimitiveType::Never) {
                element_type = numeric_type(&ty).then_some(ty);
                break;
            }
        }
    }
    for (position, expression) in expressions.iter().enumerate() {
        let actual = match (early.remove(&position), &element_type) {
            (Some(ty), Some(wanted)) => {
                checker.check_value(&ty, wanted, &expression_id(module, expression))?
            }
            _ => check_source_expression(
                expression,
                element_type.as_ref(),
                module,
                generics,
                environment,
                checker,
            )?,
        };
        if let Some(current) = element_type.as_ref().filter(|ty| !ty.is_open()) {
            if current != &actual {
                return None;
            }
        } else {
            element_type = Some(actual);
        }
    }
    let Some(element) = element_type else {
        checker.emit(
            "T3004",
            &expression_id(module, node),
            expected.cloned(),
            None,
            true,
        );
        return None;
    };
    if repeat && !ownership::is_copy(&element, &environment.copy_definitions, checker, 1) {
        checker.emit(
            "T3001",
            &expression_id(module, node),
            expected.cloned(),
            Some(element),
            true,
        );
        return None;
    }
    check_synthesized(
        CanonicalType::Array {
            element: Box::new(element),
            length,
        },
        expected,
        &expression_id(module, node),
        checker,
    )
}

fn source_repeat_length(
    node: &SyntaxNode,
    pointer_width: u16,
    module: &ResolvedModule,
    checker: &mut TypeChecker,
) -> Option<u64> {
    let length = child(node, SyntaxKind::IntegerLiteral)
        .and_then(|literal| token_text(&literal, TokenKind::IntegerLiteral).and_then(parse_integer))
        .and_then(|length| u64::try_from(length).ok())
        .filter(|length| pointer_width == 64 || *length <= u64::from(u32::MAX));
    if length.is_none() {
        checker.emit("T3002", &expression_id(module, node), None, None, true);
    }
    length
}

fn check_source_if(
    node: &SyntaxNode,
    expected: Option<&CanonicalType>,
    module: &ResolvedModule,
    generics: &[Box<str>],
    environment: &mut SourceEnvironment,
    checker: &mut TypeChecker,
) -> Option<CanonicalType> {
    let condition = child(node, SyntaxKind::Expression)?;
    check_source_expression(
        &condition,
        Some(&CanonicalType::Primitive(PrimitiveType::Bool)),
        module,
        generics,
        environment,
        checker,
    )?;
    let blocks = children_vec(node, SyntaxKind::Block);
    let then_block = blocks.first()?;
    let else_branch = blocks
        .get(1)
        .cloned()
        .or_else(|| child(node, SyntaxKind::IfExpression));
    let mut check = |branch: &SyntaxNode, wanted: Option<&CanonicalType>| {
        if syntax_kind(branch) == Some(SyntaxKind::Block) {
            return check_source_block(branch, wanted, module, generics, environment, checker);
        }
        let mut scope = environment.clone();
        check_source_expression(branch, wanted, module, generics, &mut scope, checker)
    };
    let open = expected.is_some_and(CanonicalType::is_open);
    // `if c { 0 } else { n }` has the type of `n`, so look at that branch first.
    let plain = |branch: &SyntaxNode| expected.is_none() && plain_number(branch);
    let (then_type, else_type) = match &else_branch {
        Some(other) if plain(then_block) && !plain(other) => {
            let ty = check(other, None)?;
            let wanted = Some(&ty).filter(|ty| numeric_type(ty));
            (check(then_block, wanted)?, ty)
        }
        Some(other) => {
            let ty = check(then_block, expected)?;
            let decides = numeric_type(&ty) && !plain(then_block) && plain(other);
            // The first branch says what the other one has where the type is left open.
            let never = ty == CanonicalType::Primitive(PrimitiveType::Never);
            let decides = decides || (open && !never);
            let wanted = if decides { Some(&ty) } else { expected };
            let other = check(other, wanted)?;
            (ty, other)
        }
        None => {
            let ty = check(then_block, expected)?;
            let unit = CanonicalType::Primitive(PrimitiveType::Unit);
            let id = expression_id(module, node);
            (ty, check_synthesized(unit, expected, &id, checker)?)
        }
    };
    if expected.is_some() && !open {
        expected.cloned()
    } else {
        checker.join(&then_type, &else_type, &expression_id(module, node))
    }
}

#[derive(Clone)]
struct AliasDefinition {
    arity: usize,
    target: CanonicalType,
}

/// One expansion of a type's aliases: those being expanded, and how many more
/// parts it may visit.
struct AliasExpansion {
    visiting: BTreeSet<Box<str>>,
    left: usize,
}

impl AliasExpansion {
    fn new() -> Self {
        Self {
            visiting: BTreeSet::new(),
            left: MAX_TYPE_PARTS,
        }
    }

    /// Expand the target of this alias, so that meeting it again is a cycle.
    fn of(symbol: impl Into<Box<str>>) -> Self {
        let mut expansion = Self::new();
        expansion.visiting.insert(symbol.into());
        expansion
    }

    fn visit(&mut self) -> Result<(), TypeError> {
        self.left = self
            .left
            .checked_sub(1)
            .ok_or(TypeError::LimitExceeded(TypeLimit::TypeParts))?;
        Ok(())
    }

    /// Start expanding one use. `parameter` counts the argument of a parameter.
    fn enter(
        &mut self,
        symbol: &str,
        alias: &AliasDefinition,
        arguments: usize,
        parameter: &dyn Fn(u32, &mut usize) -> bool,
    ) -> Result<(), TypeError> {
        if arguments != alias.arity || !self.visiting.insert(symbol.into()) {
            return Err(TypeError::InvalidCanonicalType);
        }
        if !alias.target.fits(&mut { MAX_TYPE_PARTS }, parameter) {
            return Err(TypeError::LimitExceeded(TypeLimit::TypeParts));
        }
        Ok(())
    }
}

fn expand_alias_type(
    ty: &CanonicalType,
    aliases: &BTreeMap<Box<str>, AliasDefinition>,
    visiting: &mut AliasExpansion,
    depth: usize,
    max_depth: usize,
) -> Result<CanonicalType, TypeError> {
    if depth > max_depth {
        return Err(TypeError::LimitExceeded(TypeLimit::TypeDepth));
    }
    visiting.visit()?;
    Ok(match ty {
        CanonicalType::Nominal { symbol, arguments } if aliases.contains_key(symbol) => {
            let alias = &aliases[symbol];
            visiting.enter(symbol, alias, arguments.len(), &|ordinal, left| {
                arguments
                    .get(ordinal as usize)
                    .is_none_or(|ty| ty.fits(left, &|_, _| true))
            })?;
            let substituted = substitute_alias_type(&alias.target, arguments)?;
            let expanded =
                expand_alias_type(&substituted, aliases, visiting, depth + 1, max_depth)?;
            visiting.visiting.remove(symbol);
            expanded
        }
        CanonicalType::Nominal { symbol, arguments } => CanonicalType::Nominal {
            symbol: symbol.clone(),
            arguments: arguments
                .iter()
                .map(|argument| {
                    expand_alias_type(argument, aliases, visiting, depth + 1, max_depth)
                })
                .collect::<Result<Box<[_]>, _>>()?,
        },
        CanonicalType::Tuple(elements) => CanonicalType::Tuple(
            elements
                .iter()
                .map(|element| expand_alias_type(element, aliases, visiting, depth + 1, max_depth))
                .collect::<Result<Box<[_]>, _>>()?,
        ),
        CanonicalType::Array { element, length } => CanonicalType::Array {
            element: Box::new(expand_alias_type(
                element,
                aliases,
                visiting,
                depth + 1,
                max_depth,
            )?),
            length: *length,
        },
        CanonicalType::Function {
            parameters,
            result,
            effects,
        } => CanonicalType::Function {
            parameters: parameters
                .iter()
                .map(|parameter| {
                    Ok(FunctionParameter {
                        mode: parameter.mode,
                        ty: expand_alias_type(
                            &parameter.ty,
                            aliases,
                            visiting,
                            depth + 1,
                            max_depth,
                        )?,
                    })
                })
                .collect::<Result<Box<[_]>, TypeError>>()?,
            result: Box::new(expand_alias_type(
                result,
                aliases,
                visiting,
                depth + 1,
                max_depth,
            )?),
            effects: effects.clone(),
        },
        CanonicalType::Primitive(_) | CanonicalType::Parameter { .. } => ty.clone(),
    })
}

fn substitute_alias_type(
    ty: &CanonicalType,
    arguments: &[CanonicalType],
) -> Result<CanonicalType, TypeError> {
    Ok(match ty {
        CanonicalType::Parameter { ordinal } => arguments
            .get(*ordinal as usize)
            .cloned()
            .ok_or(TypeError::InvalidCanonicalType)?,
        CanonicalType::Nominal {
            symbol,
            arguments: nested,
        } => CanonicalType::Nominal {
            symbol: symbol.clone(),
            arguments: nested
                .iter()
                .map(|nested| substitute_alias_type(nested, arguments))
                .collect::<Result<Box<[_]>, _>>()?,
        },
        CanonicalType::Tuple(elements) => CanonicalType::Tuple(
            elements
                .iter()
                .map(|element| substitute_alias_type(element, arguments))
                .collect::<Result<Box<[_]>, _>>()?,
        ),
        CanonicalType::Array { element, length } => CanonicalType::Array {
            element: Box::new(substitute_alias_type(element, arguments)?),
            length: *length,
        },
        CanonicalType::Function {
            parameters,
            result,
            effects,
        } => CanonicalType::Function {
            parameters: parameters
                .iter()
                .map(|parameter| {
                    Ok(FunctionParameter {
                        mode: parameter.mode,
                        ty: substitute_alias_type(&parameter.ty, arguments)?,
                    })
                })
                .collect::<Result<Box<[_]>, TypeError>>()?,
            result: Box::new(substitute_alias_type(result, arguments)?),
            effects: effects.clone(),
        },
        CanonicalType::Primitive(_) => ty.clone(),
    })
}

fn expand_alias_template(
    template: &TypeTemplate,
    aliases: &BTreeMap<Box<str>, AliasDefinition>,
    visiting: &mut AliasExpansion,
    max_depth: usize,
) -> Result<TypeTemplate, TypeError> {
    visiting.visit()?;
    Ok(match template {
        TypeTemplate::Canonical(ty) => {
            TypeTemplate::Canonical(expand_alias_type(ty, aliases, visiting, 1, max_depth)?)
        }
        TypeTemplate::Parameter(_) => template.clone(),
        TypeTemplate::Nominal { symbol, arguments } if aliases.contains_key(symbol) => {
            let alias = &aliases[symbol];
            visiting.enter(symbol, alias, arguments.len(), &|ordinal, left| {
                arguments
                    .get(ordinal as usize)
                    .is_none_or(|ty| ty.fits(left, &|_, _| true))
            })?;
            let substituted = alias_type_to_template(&alias.target, arguments)?;
            let expanded = expand_alias_template(&substituted, aliases, visiting, max_depth)?;
            visiting.visiting.remove(symbol);
            expanded
        }
        TypeTemplate::Nominal { symbol, arguments } => TypeTemplate::Nominal {
            symbol: symbol.clone(),
            arguments: arguments
                .iter()
                .map(|argument| expand_alias_template(argument, aliases, visiting, max_depth))
                .collect::<Result<Box<[_]>, _>>()?,
        },
        TypeTemplate::Tuple(elements) => TypeTemplate::Tuple(
            elements
                .iter()
                .map(|element| expand_alias_template(element, aliases, visiting, max_depth))
                .collect::<Result<Box<[_]>, _>>()?,
        ),
        TypeTemplate::Array { element, length } => TypeTemplate::Array {
            element: Box::new(expand_alias_template(
                element, aliases, visiting, max_depth,
            )?),
            length: *length,
        },
    })
}

fn alias_type_to_template(
    ty: &CanonicalType,
    arguments: &[TypeTemplate],
) -> Result<TypeTemplate, TypeError> {
    Ok(match ty {
        CanonicalType::Parameter { ordinal } => arguments
            .get(*ordinal as usize)
            .cloned()
            .ok_or(TypeError::InvalidCanonicalType)?,
        CanonicalType::Nominal {
            symbol,
            arguments: nested,
        } => TypeTemplate::Nominal {
            symbol: symbol.clone(),
            arguments: nested
                .iter()
                .map(|nested| alias_type_to_template(nested, arguments))
                .collect::<Result<Box<[_]>, _>>()?,
        },
        CanonicalType::Tuple(elements) => TypeTemplate::Tuple(
            elements
                .iter()
                .map(|element| alias_type_to_template(element, arguments))
                .collect::<Result<Box<[_]>, _>>()?,
        ),
        CanonicalType::Array { element, length } => TypeTemplate::Array {
            element: Box::new(alias_type_to_template(element, arguments)?),
            length: *length,
        },
        CanonicalType::Primitive(_) | CanonicalType::Function { .. } => {
            TypeTemplate::Canonical(ty.clone())
        }
    })
}

fn expand_source_function_aliases(
    mut function: SourceFunction,
    aliases: &BTreeMap<Box<str>, AliasDefinition>,
    max_depth: usize,
) -> Result<SourceFunction, TypeError> {
    function.generic.parameters = function
        .generic
        .parameters
        .iter()
        .map(|parameter| {
            expand_alias_template(parameter, aliases, &mut AliasExpansion::new(), max_depth)
        })
        .collect::<Result<Box<[_]>, _>>()?;
    function.generic.result = expand_alias_template(
        &function.generic.result,
        aliases,
        &mut AliasExpansion::new(),
        max_depth,
    )?;
    function.canonical = function.generic.canonical_type()?;
    Ok(function)
}

fn source_equality_fields(
    declaration: &SyntaxNode,
    module: &ResolvedModule,
    generics: &[Box<str>],
) -> Result<Vec<TypeTemplate>, TypeError> {
    let mut fields = Vec::new();
    for field in children(declaration, SyntaxKind::FieldDecl) {
        let ty = child(&field, SyntaxKind::Type).ok_or(TypeError::InvalidCanonicalType)?;
        fields.push(parse_source_type(&ty, module, generics)?);
    }
    for variant in children(declaration, SyntaxKind::VariantDecl) {
        for field in children(&variant, SyntaxKind::FieldDecl) {
            let ty = child(&field, SyntaxKind::Type).ok_or(TypeError::InvalidCanonicalType)?;
            fields.push(parse_source_type(&ty, module, generics)?);
        }
        if let Some(types) = child(&variant, SyntaxKind::TypeList) {
            for ty in children(&types, SyntaxKind::Type) {
                fields.push(parse_source_type(&ty, module, generics)?);
            }
        }
    }
    Ok(fields)
}

pub fn check_modules(
    inputs: &[ModuleInput<'_>],
    resolved: &ResolvedGraph,
    limits: TypeLimits,
    mode: CheckMode,
    const_config: ConstConfig,
    pattern_config: PatternConfig,
) -> Result<CheckedGraph, TypeError> {
    check_modules_with_workers(
        inputs,
        resolved,
        limits,
        mode,
        const_config,
        pattern_config,
        std::num::NonZeroUsize::MIN,
    )
}

pub fn check_modules_with_workers(
    inputs: &[ModuleInput<'_>],
    resolved: &ResolvedGraph,
    limits: TypeLimits,
    mode: CheckMode,
    const_config: ConstConfig,
    pattern_config: PatternConfig,
    workers: std::num::NonZeroUsize,
) -> Result<CheckedGraph, TypeError> {
    check_modules_inner(
        inputs,
        resolved,
        limits,
        mode,
        const_config,
        pattern_config,
        workers,
        None,
    )
}

/// By place, so that the first one is the first in the file.
/// The declarations of a file from its start to its end. The resolver keeps them by name.
fn in_file(module: &ResolvedModule) -> Vec<&anvl_resolve::Symbol> {
    let mut symbols = module.symbols().iter().collect::<Vec<_>>();
    symbols.sort_by_key(|symbol| symbol.span().start);
    symbols
}

/// The first one is what a user sees. A diagnostic about a whole declaration counts as one at
/// its name.
fn sort_diagnostics(checker: &mut TypeChecker) {
    let mut diagnostics = std::mem::take(&mut checker.diagnostics);
    diagnostics.sort_by(|left, right| {
        let place = |found: &TypeDiagnostic| checker.place(found.expression()).to_owned();
        (place(left), left.code()).cmp(&(place(right), right.code()))
    });
    checker.diagnostics = diagnostics;
}

#[allow(clippy::too_many_arguments)]
fn check_modules_inner(
    inputs: &[ModuleInput<'_>],
    resolved: &ResolvedGraph,
    limits: TypeLimits,
    mode: CheckMode,
    const_config: ConstConfig,
    pattern_config: PatternConfig,
    workers: std::num::NonZeroUsize,
    mut cache: Option<&mut BodyCache>,
) -> Result<CheckedGraph, TypeError> {
    let source_rejected = inputs.iter().any(|input| {
        if mode == CheckMode::Build {
            !input.parsed.is_build_accepted()
        } else {
            !input.parsed.is_lexically_accepted()
                || !input.parsed.is_complete()
                || input.parsed.recovered()
                || !input.parsed.diagnostics().is_empty()
        }
    });
    if !resolved.is_build_accepted()
        || source_rejected
        || inputs.len() != resolved.modules().len()
        || inputs.iter().any(|input| !resolved.matches_source(*input))
    {
        return Err(TypeError::RejectedInput);
    }
    let mut checker = TypeChecker::new(limits, mode)?;
    checker.source_modules = resolved
        .modules()
        .iter()
        .map(|module| module.module_path().into())
        .collect();
    for module in resolved.modules() {
        for symbol in module.symbols() {
            let (ordinal, span) = (module.source_ordinal(), symbol.span());
            let place = SourceExpressionId::new(ordinal, span.start, span.end);
            let place = place.expression_text(&checker.source_modules);
            checker.places.insert(symbol.id().into(), place);
        }
    }
    checker.retain_accepted_types = false;
    checker.pattern_config = pattern_config;
    let mut declarations = Vec::new();
    let mut functions_by_id = BTreeMap::<Box<str>, SourceFunction>::new();
    let prelude_functions = effects::prelude_functions()?;
    let mut values_by_id = BTreeMap::<Box<str>, CanonicalType>::new();
    let mut module_nodes = BTreeMap::<(Box<str>, Box<str>), SyntaxNode>::new();

    for input in inputs {
        module_nodes.insert(
            (input.package_id.into(), input.module_path.into()),
            input.parsed.root().view(),
        );
    }
    let declaration_nodes: DeclarationNodes = module_nodes
        .iter()
        .map(|(key, root)| (key.clone(), index_declarations(root)))
        .collect::<BTreeMap<_, _>>();
    instantiation::validate_source_types(resolved, &declaration_nodes, &mut checker);
    let rejected = |checker: TypeChecker| {
        let width = const_config.pointer_width();
        Ok(instantiation::rejected_graph(
            inputs, resolved, checker, width,
        ))
    };
    if !checker.diagnostics.is_empty() || checker.exhausted {
        return rejected(checker);
    }
    let mut aliases = BTreeMap::<Box<str>, AliasDefinition>::new();
    for module in resolved.modules() {
        let declarations_for_module = declaration_nodes
            .get(&(module.package_id().into(), module.module_path().into()))
            .ok_or(TypeError::RejectedInput)?;
        for symbol in module
            .symbols()
            .iter()
            .filter(|symbol| symbol.kind() == DeclarationKind::Type)
        {
            let declaration_node = declarations_for_module
                .get(symbol.name())
                .filter(|node| syntax_kind(node) == Some(SyntaxKind::TypeAlias))
                .ok_or(TypeError::RejectedInput)?;
            let generics = generic_names(declaration_node);
            let target =
                child(declaration_node, SyntaxKind::Type).ok_or(TypeError::InvalidCanonicalType)?;
            aliases.insert(
                symbol.id().into(),
                AliasDefinition {
                    arity: generics.len(),
                    target: parse_source_type(&target, module, &generics)?
                        .canonical_parameterized()?,
                },
            );
        }
    }
    // The first one that is too large ends the check, so go by the place in the files.
    let mut in_files = aliases.iter().collect::<Vec<_>>();
    in_files.sort_by_key(|(symbol, _)| checker.place(symbol).to_owned());
    for (symbol, alias) in in_files {
        if !checker.charge_operations(1) {
            break;
        }
        match expand_alias_type(
            &alias.target,
            &aliases,
            &mut AliasExpansion::of(symbol.clone()),
            1,
            limits.max_type_depth,
        ) {
            Ok(_) => {}
            Err(TypeError::InvalidCanonicalType) => {
                checker.emit_reason("T3001", symbol, "alias_cycle")
            }
            Err(TypeError::LimitExceeded(limit)) => {
                checker.current_declaration = Some(symbol.clone());
                checker.exhaust(limit);
            }
            Err(error) => return Err(error),
        }
    }
    if !checker.diagnostics.is_empty() || checker.exhausted {
        return rejected(checker);
    }
    let mut equality_definitions = Vec::new();
    for module in resolved.modules() {
        let declarations_for_module = declaration_nodes
            .get(&(module.package_id().into(), module.module_path().into()))
            .ok_or(TypeError::RejectedInput)?;
        for symbol in in_file(module).into_iter().filter(|symbol| {
            matches!(
                symbol.kind(),
                DeclarationKind::Struct | DeclarationKind::Enum
            )
        }) {
            let declaration = declarations_for_module
                .get(symbol.name())
                .filter(|node| {
                    syntax_kind(node)
                        == Some(match symbol.kind() {
                            DeclarationKind::Struct => SyntaxKind::StructDecl,
                            DeclarationKind::Enum => SyntaxKind::EnumDecl,
                            _ => unreachable!(),
                        })
                })
                .ok_or(TypeError::RejectedInput)?;
            let generics = generic_names(declaration);
            let fields = source_equality_fields(declaration, module, &generics)?
                .iter()
                .map(|field| {
                    expand_alias_template(
                        field,
                        &aliases,
                        &mut AliasExpansion::new(),
                        limits.max_type_depth,
                    )
                })
                .collect::<Result<Box<[_]>, _>>();
            let Some(fields) = checker.within_limits(symbol.id(), fields)? else {
                return rejected(checker);
            };
            equality_definitions.push(EqualityDefinition::structural(
                symbol.id(),
                generics.len(),
                fields,
            )?);
        }
    }
    let pattern_definitions = pattern::definitions(
        resolved,
        &declaration_nodes,
        &aliases,
        limits.max_type_depth,
    )?;
    validate_storage_into(&storage_definitions(&equality_definitions)?, &mut checker);
    if checker.diagnostics.is_empty() {
        let mut in_files = equality_definitions.iter().collect::<Vec<_>>();
        in_files.sort_by_key(|definition| checker.place(&definition.symbol).to_owned());
        instantiation::check_type_cycles(&in_files, &mut checker);
    }
    let endless = |diagnostic: &TypeDiagnostic| matches!(diagnostic.code, "T3006" | "T3008");
    if checker.exhausted || checker.diagnostics.iter().any(endless) {
        // The rest of the check expands these types, so it needs them to end.
        return rejected(checker);
    }
    let copy_definitions = ownership::copy_definitions(&equality_definitions)?;
    for module in resolved.modules() {
        let declarations_for_module = declaration_nodes
            .get(&(module.package_id().into(), module.module_path().into()))
            .ok_or(TypeError::RejectedInput)?;
        for symbol in in_file(module) {
            if !checker.charge_operations(1) {
                // The symbol is resolved even when its type cannot be checked.
                declarations.push(CheckedDeclaration {
                    symbol: symbol.id().into(),
                    ty: None,
                });
                break;
            }
            if let Some(operation) = resolved.external_function(symbol.id()) {
                let function = log_stream_function(operation, symbol.id(), module)?;
                effects::register_external_function(&function, &mut checker);
                let ty = checker.accept(function.canonical.clone());
                functions_by_id.insert(symbol.id().into(), function);
                declarations.push(CheckedDeclaration {
                    symbol: symbol.id().into(),
                    ty,
                });
                continue;
            }
            let declaration_node = declarations_for_module
                .get(symbol.name())
                .ok_or(TypeError::RejectedInput)?;
            let ty = match symbol.kind() {
                DeclarationKind::Struct | DeclarationKind::Enum => CanonicalType::Nominal {
                    symbol: symbol.id().into(),
                    arguments: (0..symbol.generic_arity())
                        .map(|ordinal| CanonicalType::Parameter {
                            ordinal: ordinal as u32,
                        })
                        .collect(),
                },
                DeclarationKind::Type => {
                    let alias = aliases
                        .get(symbol.id())
                        .ok_or(TypeError::InvalidCanonicalType)?;
                    expand_alias_type(
                        &alias.target,
                        &aliases,
                        &mut AliasExpansion::of(symbol.id()),
                        1,
                        limits.max_type_depth,
                    )?
                }
                DeclarationKind::Const => {
                    let annotation = child(declaration_node, SyntaxKind::Type)
                        .ok_or(TypeError::InvalidCanonicalType)?;
                    let raw =
                        parse_source_type(&annotation, module, &[])?.canonical_parameterized()?;
                    let expanded = expand_alias_type(
                        &raw,
                        &aliases,
                        &mut AliasExpansion::new(),
                        1,
                        limits.max_type_depth,
                    );
                    let Some(ty) = checker.within_limits(symbol.id(), expanded)? else {
                        return rejected(checker);
                    };
                    ty
                }
                DeclarationKind::Fn => {
                    let previous_declaration =
                        checker.current_declaration.replace(symbol.id().into());
                    effects::validate_clauses(
                        declaration_node,
                        &declaration_node.effect_clauses,
                        symbol.is_public(),
                        module,
                        &mut checker,
                    );
                    checker.current_declaration = previous_declaration;
                    let expanded = expand_source_function_aliases(
                        parse_source_function(declaration_node, symbol.id(), module)?,
                        &aliases,
                        limits.max_type_depth,
                    );
                    let Some(function) = checker.within_limits(symbol.id(), expanded)? else {
                        return rejected(checker);
                    };
                    let ty = function.canonical.clone();
                    effects::register_function(&function, &mut checker);
                    functions_by_id.insert(symbol.id().into(), function);
                    ty
                }
            };
            if symbol.kind() == DeclarationKind::Const {
                values_by_id.insert(symbol.id().into(), ty.clone());
            }
            // All parameters of a function together can still be too much.
            let previous = checker.current_declaration.replace(symbol.id().into());
            let accepted = checker.accept(ty);
            checker.current_declaration = previous;
            declarations.push(CheckedDeclaration {
                symbol: symbol.id().into(),
                ty: accepted,
            });
        }
    }

    let (constants, const_metrics) = const_eval::check_constants(
        resolved,
        &declaration_nodes,
        &aliases,
        &values_by_id,
        &equality_definitions,
        &pattern_definitions,
        limits,
        const_config,
        &mut checker,
    );

    let body_seed = checker.clone();
    let declaration_seed = declarations.clone();
    let initial_effects = functions_by_id
        .iter()
        .map(|(symbol, function)| (symbol.clone(), function.generic.effects.clone()))
        .collect::<BTreeMap<_, _>>();
    if let Some(cache) = cache.as_deref_mut() {
        cache.prepare(
            inputs[0],
            &resolved.modules()[0],
            limits,
            const_config,
            &functions_by_id,
        );
    }
    let mut check_bodies = |functions_by_id: &BTreeMap<Box<str>, SourceFunction>,
                            checker: &mut TypeChecker|
     -> Result<(), TypeError> {
        for module in resolved.modules() {
            let mut environment = SourceEnvironment {
                equality_definitions: equality_definitions.clone().into(),
                copy_definitions: copy_definitions.clone(),
                aliases: Arc::new(aliases.clone()),
                pattern_definitions: pattern_definitions.clone(),
                pointer_width: const_config.pointer_width(),
                ..SourceEnvironment::default()
            };
            Arc::make_mut(&mut environment.functions).extend(prelude_functions.clone());
            for nominal in PRELUDE_NOMINAL_TYPES {
                Arc::make_mut(&mut environment.pattern_names)
                    .insert(nominal.symbol.into(), nominal.name.into());
            }
            for symbol in module.symbols() {
                if let Some(function) = functions_by_id.get(symbol.id()) {
                    Arc::make_mut(&mut environment.functions)
                        .insert(symbol.normalized_name().into(), function.clone());
                    environment
                        .values
                        .insert_module(symbol.normalized_name().into(), function.canonical.clone());
                }
                if let Some(value) = values_by_id.get(symbol.id()) {
                    // A constant of this file comes before a built-in function.
                    Arc::make_mut(&mut environment.functions).remove(symbol.normalized_name());
                    environment
                        .values
                        .insert_module(symbol.normalized_name().into(), value.clone());
                }
                if let Some(constant) = constants
                    .iter()
                    .find(|constant| constant.symbol.as_ref() == symbol.id())
                {
                    Arc::make_mut(&mut environment.constant_values)
                        .insert(symbol.normalized_name().into(), constant.value.clone());
                    Arc::make_mut(&mut environment.constant_symbols)
                        .insert(symbol.normalized_name().into(), symbol.id().into());
                }
                if matches!(
                    symbol.kind(),
                    DeclarationKind::Struct | DeclarationKind::Enum
                ) {
                    Arc::make_mut(&mut environment.pattern_names)
                        .insert(symbol.id().into(), symbol.name().into());
                }
            }
            for binding in module.bindings() {
                if let Some(function) = functions_by_id.get(binding.target_id()) {
                    Arc::make_mut(&mut environment.functions)
                        .insert(binding.normalized_name().into(), function.clone());
                    environment.values.insert_module(
                        binding.normalized_name().into(),
                        function.canonical.clone(),
                    );
                }
                if let Some(value) = values_by_id.get(binding.target_id()) {
                    Arc::make_mut(&mut environment.functions).remove(binding.normalized_name());
                    environment
                        .values
                        .insert_module(binding.normalized_name().into(), value.clone());
                }
                if let Some(constant) = constants
                    .iter()
                    .find(|constant| constant.symbol.as_ref() == binding.target_id())
                {
                    Arc::make_mut(&mut environment.constant_values)
                        .insert(binding.normalized_name().into(), constant.value.clone());
                    Arc::make_mut(&mut environment.constant_symbols)
                        .insert(binding.normalized_name().into(), binding.target_id().into());
                }
                if pattern_definitions
                    .iter()
                    .any(|definition| definition.symbol.as_ref() == binding.target_id())
                {
                    Arc::make_mut(&mut environment.pattern_names)
                        .insert(binding.target_id().into(), binding.name().into());
                }
            }
            #[cfg(test)]
            body_parallel_bench::measure(module, &environment, checker, functions_by_id);
            parallel_bodies::check(
                module,
                &environment,
                checker,
                functions_by_id,
                resolved,
                workers,
                // Only the initial pass starts with source-declared effects.
                // All fixed-point passes must see the latest inferred summaries.
                cache.take(),
            )?;
        }
        Ok(())
    };
    check_bodies(&functions_by_id, &mut checker)?;
    debug_assert!(checker.expression_ranges.is_empty());
    effects::finalize(&mut functions_by_id, &mut declarations, &mut checker);
    // Private summaries also flow through inferred function-value types. Recheck
    // their uses until the three closed effect bits reach the same fixed point;
    // keep every pass charged, and retain only final diagnostics and facts.
    if !checker.source_function_values.is_empty() && !checker.exhausted {
        let mut previous = initial_effects;
        let mut converged = false;
        for _ in 0..functions_by_id.len().saturating_mul(3).saturating_add(1) {
            let current = functions_by_id
                .iter()
                .map(|(symbol, function)| (symbol.clone(), function.generic.effects.clone()))
                .collect::<BTreeMap<_, _>>();
            if previous == current {
                converged = true;
                break;
            }
            previous = current;
            let spent = checker
                .metrics
                .operations
                .saturating_sub(body_seed.metrics.operations);
            let mut next = body_seed.clone();
            if !next.charge_operations(spent) {
                checker = next;
                break;
            }
            check_bodies(&functions_by_id, &mut next)?;
            declarations = declaration_seed.clone();
            effects::finalize(&mut functions_by_id, &mut declarations, &mut next);
            checker = next;
            if checker.exhausted {
                break;
            }
        }
        if !converged && !checker.exhausted {
            checker.exhaust(TypeLimit::Operations);
        }
    }
    if checker.diagnostics.is_empty() && !checker.exhausted {
        instantiation::check_cycles(&mut checker);
    }
    drop(body_seed);
    drop(declaration_seed);
    let function_arities = functions_by_id
        .iter()
        .map(|(id, function)| (id.clone(), function.generic.generic_names.len()))
        .collect();
    drop(functions_by_id);
    drop(declaration_nodes);
    drop(module_nodes);
    drop(values_by_id);
    drop(aliases);
    drop(prelude_functions);
    declarations.sort_by(|left, right| left.symbol.cmp(&right.symbol));
    if checker.exhausted {
        declarations
            .iter_mut()
            .for_each(|declaration| declaration.ty = None);
    }
    let build_accepted = checker.is_build_accepted();
    sort_diagnostics(&mut checker);
    let mut expression_types = std::collections::HashMap::new();
    let expressions = checker
        .source_types
        .into_iter()
        .map(|(id, ty)| CheckedExpression {
            id: ExpressionLabel::new(&id, &checker.source_modules),
            ty: expression_types
                .entry(ty)
                .or_insert_with_key(|ty| Arc::new(ty.clone()))
                .clone(),
            effects: checker
                .source_effects
                .remove(&id)
                .map(ClosedEffects::from)
                .unwrap_or_default(),
        })
        .collect();
    let lowering_facts = CheckedLoweringFacts {
        contracts: checker.effect_state.checked_contracts(),
        match_patterns: checker.source_match_patterns,
        parameter_copy: checker.source_parameter_copy,
        literals: checker.source_literals,
        conversions: checker.source_conversions,
        text_literals: checker.source_text_literals,
        record_fields: checker.source_record_fields,
        field_projections: checker.source_field_projections,
        binders: checker.source_binders,
        contract_results: checker.source_contract_results,
        local_reads: checker.source_local_reads,
        constant_reads: checker.source_constant_reads,
        assignment_targets: checker.source_assignment_targets,
        index_assignment_targets: checker.source_index_assignment_targets,
        field_assignment_targets: checker.source_field_assignment_targets,
        indexed_places: checker.source_indexed_places,
        direct_calls: checker.source_direct_calls,
        function_uses: checker.source_function_uses,
        function_arities,
        function_values: checker.source_function_values,
        builtin_function_values: checker.source_builtin_function_values,
        function_view_inputs: checker.source_function_view_inputs,
        indirect_calls: checker.source_indirect_calls,
        variant_constructors: checker.source_variant_constructors,
        postfix_types: checker.source_postfix_types,
        text_queries: checker.source_text_queries,
        builtin_calls: checker.source_builtin_calls,
    };
    let source_snapshots = inputs
        .iter()
        .map(|input| {
            (
                (input.package_id.into(), input.module_path.into()),
                source_snapshot(*input, resolved.trusted_log_stream()),
            )
        })
        .collect();
    checker.source_operations.sort();
    checker.source_operations.dedup();
    Ok(CheckedGraph {
        target_pointer_width: const_config.pointer_width(),
        nominal_definitions: pattern_definitions,
        nominal_type_depth: limits.max_type_depth,
        declarations: declarations.into_boxed_slice(),
        constants,
        operators: checker.operators,
        expressions,
        operations: checker.source_operations,
        diagnostics: checker.diagnostics.into_boxed_slice(),
        holes: checker.holes.into_boxed_slice(),
        build_accepted,
        metrics: checker.metrics,
        const_metrics,
        pattern_metrics: checker.pattern_metrics,
        effect_metrics: checker.effect_state.metrics(),
        lowering_facts,
        source_snapshots: Arc::new(source_snapshots),
        trusted_log_stream: resolved.trusted_log_stream().cloned(),
        external_functions: resolved
            .modules()
            .iter()
            .flat_map(|module| module.symbols())
            .filter_map(|symbol| {
                resolved
                    .external_function(symbol.id())
                    .map(|operation| (symbol.id().into(), operation))
            })
            .collect(),
    })
}

type DeclarationNodes = BTreeMap<(Box<str>, Box<str>), BTreeMap<Box<str>, IndexedDeclaration>>;

struct IndexedDeclaration {
    node: SyntaxNode,
    primary_types: Vec<SyntaxNode>,
    binding_names: Vec<SyntaxNode>,
    effect_clauses: Vec<SyntaxNode>,
    blocks: Vec<SyntaxNode>,
    arms: Vec<SyntaxNode>,
    counted: Vec<SyntaxNode>,
}

impl std::ops::Deref for IndexedDeclaration {
    type Target = SyntaxNode;
    fn deref(&self) -> &Self::Target {
        &self.node
    }
}

impl IndexedDeclaration {
    fn new(node: SyntaxNode) -> Self {
        let mut index = Self {
            node,
            primary_types: Vec::new(),
            binding_names: Vec::new(),
            effect_clauses: Vec::new(),
            blocks: Vec::new(),
            arms: Vec::new(),
            counted: Vec::new(),
        };
        let mut patterns = Vec::new();
        let mut fields = Vec::new();
        fn visit(
            node: &SyntaxNode,
            index: &mut IndexedDeclaration,
            patterns: &mut Vec<SyntaxNode>,
            fields: &mut Vec<SyntaxNode>,
        ) {
            match syntax_kind(node) {
                Some(SyntaxKind::PrimaryType) => index.primary_types.push(node.clone()),
                Some(SyntaxKind::EffectClause) => index.effect_clauses.push(node.clone()),
                Some(SyntaxKind::Pattern) => patterns.push(node.clone()),
                Some(SyntaxKind::FieldPattern) => fields.push(node.clone()),
                Some(SyntaxKind::Block) => index.blocks.push(node.clone()),
                Some(SyntaxKind::MatchArm) => index.arms.push(node.clone()),
                Some(SyntaxKind::ForExpression) => index.counted.push(node.clone()),
                _ => {}
            }
            for child in node.children() {
                visit(&child, index, patterns, fields);
            }
        }
        visit(&index.node.clone(), &mut index, &mut patterns, &mut fields);
        if matches!(
            syntax_kind(&index.node),
            Some(SyntaxKind::FunctionDecl | SyntaxKind::ConstDecl)
        ) && let Some(name) = child(&index.node, SyntaxKind::Identifier)
        {
            index.binding_names.push(name);
        }
        if let Some(parameters) = child(&index.node, SyntaxKind::ParameterList) {
            index.binding_names.extend(
                children_vec(&parameters, SyntaxKind::Parameter)
                    .iter()
                    .filter_map(|parameter| child(parameter, SyntaxKind::Identifier)),
            );
        }
        if syntax_kind(&index.node) == Some(SyntaxKind::FunctionDecl) {
            index.binding_names.extend(
                patterns
                    .into_iter()
                    .chain(fields)
                    .filter(|pattern| {
                        syntax_kind(pattern) != Some(SyntaxKind::FieldPattern)
                            || child(pattern, SyntaxKind::Pattern).is_none()
                    })
                    .filter_map(|pattern| child(&pattern, SyntaxKind::Identifier)),
            );
            let counted = index.counted.iter();
            let counters = counted.filter_map(|node| child(node, SyntaxKind::Identifier));
            index.binding_names.extend(counters);
        }
        index
    }
}

fn index_declarations(root: &SyntaxNode) -> BTreeMap<Box<str>, IndexedDeclaration> {
    fn priority(node: &SyntaxNode) -> Option<u8> {
        Some(match syntax_kind(node)? {
            SyntaxKind::StructDecl => 0,
            SyntaxKind::EnumDecl => 1,
            SyntaxKind::TypeAlias => 2,
            SyntaxKind::ConstDecl => 3,
            SyntaxKind::FunctionDecl => 4,
            _ => return None,
        })
    }
    fn visit(node: &SyntaxNode, output: &mut BTreeMap<Box<str>, IndexedDeclaration>) {
        if let Some(rank) = priority(node)
            && let Some(name) = declaration_name(node)
        {
            if output
                .get(&name)
                .is_none_or(|previous| priority(&previous.node).unwrap() <= rank)
            {
                output.insert(name, IndexedDeclaration::new(node.clone()));
            }
            return;
        }
        for child in node.children() {
            visit(&child, output);
        }
    }
    let mut output = BTreeMap::new();
    visit(root, &mut output);
    output
}

fn sha256_text(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity("sha256:".len() + bytes.len() * 2);
    output.push_str("sha256:");
    for byte in bytes {
        output.push(HEX[(byte >> 4) as usize] as char);
        output.push(HEX[(byte & 0x0f) as usize] as char);
    }
    output
}

fn source_snapshot(input: ModuleInput<'_>, profile: Option<&TrustedLogStream>) -> Box<str> {
    let digest = profile.map_or_else(
        || input.parsed.source_identity(),
        |profile| profile.source_identity(input),
    );
    sha256_text(&digest).into()
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum InferenceTerm {
    Variable(usize),
    Canonical(CanonicalType),
    Tuple(Box<[InferenceTerm]>),
}

fn bind_inference_variable(
    variable: usize,
    term: &InferenceTerm,
    checker: &mut TypeChecker,
    expression: &(impl ExpressionSubject + ?Sized),
) -> Option<InferenceTerm> {
    if term == &InferenceTerm::Variable(variable) {
        return Some(term.clone());
    }
    if occurs(variable, term, checker) {
        checker.emit("T3005", expression, None, None, true);
        None
    } else {
        Some(term.clone())
    }
}

fn inference_term(ty: &CanonicalType) -> InferenceTerm {
    match ty {
        CanonicalType::Tuple(elements) => {
            InferenceTerm::Tuple(elements.iter().map(inference_term).collect::<Box<[_]>>())
        }
        _ => InferenceTerm::Canonical(ty.clone()),
    }
}

fn occurs(variable: usize, term: &InferenceTerm, checker: &mut TypeChecker) -> bool {
    if !checker.charge_operations(1) {
        return false;
    }
    match term {
        InferenceTerm::Variable(candidate) => variable == *candidate,
        InferenceTerm::Canonical(_) => false,
        InferenceTerm::Tuple(elements) => elements
            .iter()
            .any(|element| occurs(variable, element, checker)),
    }
}

#[cfg(test)]
mod internal_tests {
    use super::*;

    #[test]
    fn declaration_index_preserves_repeated_scan_order_and_scope_facts() {
        let text = "module sample; struct Pair { left: u8, right: u8, } enum Choice<T> { One(T), Empty, } type Number = u8; const VALUE: [u8;2] = [1_u8,2_u8]; fn probe(x: u8, cb: fn(u8)->u8 !{panic}) -> u8 !{panic} requires x>0_u8; { let (left,right)=(x,2_u8); let Pair{left,right}=Pair{left:x,right:2_u8}; match Choice::One(left) { Choice::One(value)=>cb(value)+right, Choice::Empty=>0_u8, } }";
        let source = SourceText::new(text.as_bytes());
        let lexical = lex(&source, LexLimits::new(text.len())).unwrap();
        let parsed = anvl_syntax::parse(
            &source,
            &lexical,
            anvl_syntax::ParseLimits::new(
                20_000,
                20_000,
                256,
                anvl_syntax::TreeLimits::new(text.len(), 20_000, 256),
            ),
        )
        .unwrap();
        assert!(parsed.is_build_accepted(), "{:?}", parsed.diagnostics());
        let root = parsed.root().view();
        let indexed = index_declarations(&root);
        assert_eq!(indexed.len(), 5);
        let mut repeated = BTreeMap::new();
        for kind in [
            SyntaxKind::StructDecl,
            SyntaxKind::EnumDecl,
            SyntaxKind::TypeAlias,
            SyntaxKind::ConstDecl,
            SyntaxKind::FunctionDecl,
        ] {
            let mut nodes = Vec::new();
            descendants(&root, kind, &mut nodes);
            assert_eq!(nodes.len(), 1);
            for node in nodes {
                repeated.insert(declaration_name(&node).unwrap(), node);
            }
        }
        let ranges =
            |nodes: &[SyntaxNode]| nodes.iter().map(SyntaxNode::text_range).collect::<Vec<_>>();
        for (name, node) in repeated {
            let index = &indexed[&name];
            assert_eq!(index.node.kind(), node.kind());
            assert_eq!(index.node.text_range(), node.text_range());
            for (kind, actual) in [
                (SyntaxKind::PrimaryType, &index.primary_types),
                (SyntaxKind::EffectClause, &index.effect_clauses),
                (SyntaxKind::Block, &index.blocks),
                (SyntaxKind::MatchArm, &index.arms),
                (SyntaxKind::ForExpression, &index.counted),
            ] {
                let mut expected = Vec::new();
                descendants(&node, kind, &mut expected);
                assert_eq!(ranges(actual), ranges(&expected), "{name}: {kind:?}");
            }
        }
        let function = &indexed["probe"];
        assert_eq!(function.effect_clauses.len(), 2);
        assert_eq!(
            function
                .binding_names
                .iter()
                .map(|node| node.text().trim().to_owned())
                .collect::<Vec<_>>(),
            [
                "probe", "x", "cb", "left", "right", "value", "left", "right"
            ]
        );
    }

    #[test]
    fn canonical_scratch_reuses_storage_without_changing_charges_or_validation() {
        let u8_type = CanonicalType::Primitive(PrimitiveType::U8);
        let mut checker = TypeChecker::new(limits(), CheckMode::Build).unwrap();
        let pair = CanonicalType::Tuple(vec![u8_type.clone(); 2].into_boxed_slice());
        assert_eq!(checker.accept(pair.clone()), Some(pair.clone()));
        assert_eq!(
            checker.canonical_scratch,
            "[\"tuple\",[[\"primitive\",\"u8\"],[\"primitive\",\"u8\"]]]"
        );
        let capacity = checker.canonical_scratch.capacity();
        assert_eq!(checker.accept(u8_type.clone()), Some(u8_type.clone()));
        assert_eq!(checker.canonical_scratch, "[\"primitive\",\"u8\"]");
        assert_eq!(checker.canonical_scratch.capacity(), capacity);
        // Independent literal transcript lengths, including both accepted types.
        assert_eq!(checker.metrics.response_bytes, 49 + 18);
        assert_eq!(checker.accepted_types(), &[pair, u8_type.clone()]);
        let invalid = CanonicalType::Tuple(
            vec![CanonicalType::Nominal {
                symbol: "invalid".into(),
                arguments: Box::new([]),
            }]
            .into_boxed_slice(),
        );
        assert!(!checker.validate_depth(&invalid));
        assert!(checker.validate_depth(&u8_type));
        assert_eq!(checker.canonical_scratch, "[\"primitive\",\"u8\"]");
        assert_eq!(checker.diagnostic_codes(), ["T3001"]);
        let mut bounded = TypeChecker::new(
            TypeLimits::new(32, 100, 8, 16, 8, 16, 35).unwrap(),
            CheckMode::Build,
        )
        .unwrap();
        bounded.retain_accepted_types = false;
        assert_eq!(bounded.accept(u8_type.clone()), Some(u8_type.clone()));
        assert!(bounded.accepted_types().is_empty());
        assert!(bounded.accept(u8_type).is_none());
        assert!(bounded.exhausted);
    }

    fn limits() -> TypeLimits {
        TypeLimits::new(32, 100, 8, 16, 8, 16, 4_096).unwrap()
    }

    #[test]
    fn recursive_inference_emits_a_causal_poison() {
        let mut checker = TypeChecker::new(limits(), CheckMode::Build).unwrap();
        let recursive = InferenceTerm::Tuple(vec![InferenceTerm::Variable(0)].into_boxed_slice());
        assert!(bind_inference_variable(0, &recursive, &mut checker, "e:recursive").is_none());
        assert_eq!(checker.diagnostic_codes(), vec!["T3005"]);
        assert_eq!(checker.diagnostics()[0].poison().unwrap().0.0, 1);
    }

    #[test]
    fn non_recursive_inference_binding_succeeds() {
        let mut checker = TypeChecker::new(limits(), CheckMode::Build).unwrap();
        let term = InferenceTerm::Canonical(CanonicalType::Primitive(PrimitiveType::U8));
        assert_eq!(
            bind_inference_variable(0, &term, &mut checker, "e:value"),
            Some(term)
        );
        assert!(checker.diagnostics().is_empty());
    }

    #[test]
    fn type_diagnostics_normalize_typed_causal_facts() {
        let mut checker = TypeChecker::new(limits(), CheckMode::Build).unwrap();
        let recursive = InferenceTerm::Tuple(vec![InferenceTerm::Variable(0)].into_boxed_slice());
        assert!(bind_inference_variable(0, &recursive, &mut checker, "e:recursive").is_none());
        assert!(
            checker.diagnostics()[0]
                .diagnostic_draft(
                    "recursive",
                    0,
                    "TYP-009",
                    DiagnosticCompleteness::complete("type_check_finished").unwrap(),
                )
                .is_ok()
        );
    }
}
