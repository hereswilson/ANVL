//! Target-specific compiler-private memory shapes, not an execution permit.
use crate::NativeInput;
use crate::scalar::ScalarKind;
use anvl_runtime::IntegerWidth;
use anvl_semantic::{AdmissionBudget, AdmissionError, CheckedNominalContext, DigestDescriptor};
use anvl_type::{CanonicalType, CheckedDeclarationShape, PrimitiveType};

pub const MEMORY_VERSION: &str = "anvl-private-native-memory/1";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LayoutError {
    Admission(AdmissionError),
    UnsupportedType,
    Limit,
    SizeOverflow,
}

#[derive(Debug)]
pub struct MemoryLayout {
    size: u64,
    alignment: u64,
    llvm: String,
    fields: Box<[MemoryField]>,
    element: Option<Box<MemoryLayout>>,
    definition: Option<DigestDescriptor>,
    length: Option<u64>,
    scalar: Option<ScalarKind>,
}

#[derive(Debug)]
pub struct MemoryField {
    offset: u64,
    layout: MemoryLayout,
}

impl MemoryField {
    pub const fn offset(&self) -> u64 {
        self.offset
    }
    pub fn layout(&self) -> &MemoryLayout {
        &self.layout
    }
}
impl MemoryLayout {
    pub const fn size(&self) -> u64 {
        self.size
    }
    pub const fn alignment(&self) -> u64 {
        self.alignment
    }
    pub fn llvm_type(&self) -> &str {
        &self.llvm
    }
    pub fn fields(&self) -> &[MemoryField] {
        &self.fields
    }
    pub fn element(&self) -> Option<&MemoryLayout> {
        self.element.as_deref()
    }
    pub fn definition(&self) -> Option<&DigestDescriptor> {
        self.definition.as_ref()
    }
    pub const fn length(&self) -> Option<u64> {
        self.length
    }
    pub const fn scalar(&self) -> Option<ScalarKind> {
        self.scalar
    }
    pub fn node_count(&self) -> usize {
        1 + self
            .fields
            .iter()
            .map(|field| field.layout.node_count())
            .sum::<usize>()
            + self
                .element
                .as_ref()
                .map_or(0, |element| element.node_count())
    }
}

#[derive(Debug)]
pub struct TypeLayout<'a> {
    input: &'a NativeInput,
    root: MemoryLayout,
}
impl TypeLayout<'_> {
    pub fn input(&self) -> &NativeInput {
        self.input
    }
    pub fn root(&self) -> &MemoryLayout {
        &self.root
    }
}

pub fn layout_for<'a>(
    input: &'a NativeInput,
    ty: &CanonicalType,
    budget: &mut AdmissionBudget,
) -> Result<TypeLayout<'a>, LayoutError> {
    let context = input
        .program()
        .nominal_context()
        .ok_or(LayoutError::UnsupportedType)?;
    context
        .validate_closed_type(ty, 64, budget)
        .map_err(LayoutError::Admission)?;
    let root = build(&context, ty, budget, 1, &mut 0)?;
    Ok(TypeLayout { input, root })
}

fn aligned(value: u64, alignment: u64) -> Result<u64, LayoutError> {
    value
        .checked_add(alignment - 1)
        .map(|value| value & !(alignment - 1))
        .ok_or(LayoutError::SizeOverflow)
}

fn build(
    context: &CheckedNominalContext,
    ty: &CanonicalType,
    budget: &mut AdmissionBudget,
    depth: usize,
    nodes: &mut usize,
) -> Result<MemoryLayout, LayoutError> {
    budget
        .charge(depth, matches!(ty, CanonicalType::Nominal { .. }))
        .map_err(LayoutError::Admission)?;
    *nodes = nodes.checked_add(1).ok_or(LayoutError::Limit)?;
    if depth > 64 || *nodes > 4096 {
        return Err(LayoutError::Limit);
    }
    let mut layout = MemoryLayout {
        size: 0,
        alignment: 1,
        llvm: String::new(),
        fields: Box::new([]),
        element: None,
        definition: None,
        length: None,
        scalar: None,
    };
    match ty {
        CanonicalType::Primitive(primitive) => {
            let (size, alignment, llvm, scalar) = match primitive {
                PrimitiveType::Unit => (0, 1, "[0 x i8]", ScalarKind::Unit),
                PrimitiveType::Bool => (1, 1, "i8", ScalarKind::Bool),
                PrimitiveType::U8 => (1, 1, "i8", ScalarKind::Unsigned(IntegerWidth::W8)),
                PrimitiveType::U32 => (4, 4, "i32", ScalarKind::Unsigned(IntegerWidth::W32)),
                PrimitiveType::U64 => (8, 8, "i64", ScalarKind::Unsigned(IntegerWidth::W64)),
                PrimitiveType::Usize => {
                    (8, 8, "i64", ScalarKind::Unsigned(IntegerWidth::Pointer64))
                }
                _ => return Err(LayoutError::UnsupportedType),
            };
            layout.size = size;
            layout.alignment = alignment;
            layout.llvm = llvm.into();
            layout.scalar = Some(scalar);
        }
        CanonicalType::Array { element, length } => {
            if *length > 65536 {
                return Err(LayoutError::Limit);
            }
            let element = build(context, element, budget, depth + 1, nodes)?;
            layout.size = element
                .size
                .checked_mul(*length)
                .ok_or(LayoutError::SizeOverflow)?;
            layout.alignment = element.alignment;
            layout.llvm = format!("[{length} x {}]", element.llvm);
            layout.element = Some(Box::new(element));
            layout.length = Some(*length);
        }
        CanonicalType::Nominal { symbol, arguments } => {
            let declaration = context
                .declaration(symbol)
                .ok_or(LayoutError::UnsupportedType)?;
            if !arguments.is_empty() || declaration.generic_arity() != 0 {
                return Err(LayoutError::UnsupportedType);
            }
            let CheckedDeclarationShape::Record(fields) = declaration.shape() else {
                return Err(LayoutError::UnsupportedType);
            };
            let mut layouts = Vec::new();
            let mut llvm = Vec::new();
            for (_, ty) in fields {
                let field = build(context, ty, budget, depth + 1, nodes)?;
                let offset = aligned(layout.size, field.alignment)?;
                layout.size = offset
                    .checked_add(field.size)
                    .ok_or(LayoutError::SizeOverflow)?;
                layout.alignment = layout.alignment.max(field.alignment);
                llvm.push(field.llvm.clone());
                layouts.push(MemoryField {
                    offset,
                    layout: field,
                });
            }
            layout.size = aligned(layout.size, layout.alignment)?;
            layout.llvm = format!("{{ {} }}", llvm.join(", "));
            layout.fields = layouts.into_boxed_slice();
            layout.definition = Some(declaration.subject().clone());
        }
        _ => return Err(LayoutError::UnsupportedType),
    }
    if layout.size > 8_388_608 {
        return Err(LayoutError::Limit);
    }
    Ok(layout)
}
