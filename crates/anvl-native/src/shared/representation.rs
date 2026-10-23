//! Pinned layouts and scalar component bundles; padding never becomes a value.
use super::*;
use anvl_semantic::{AdmissionBudget, AdmissionLimits, CheckedNominalContext};
use anvl_ssa::{SsaType, VerifiedProgram};
use anvl_type::{CanonicalType, CheckedDeclarationShape};
use rustc_hash::FxHashMap;

/// One nonzero word, including the address bit, keeps Option<Ty> four bytes.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(super) struct Repr(std::num::NonZeroU32);
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Shape {
    Scalar(ScalarType),
    Aggregate(u32),
}
impl Repr {
    const ADDRESS: u32 = 1 << 31;
    pub fn scalar(k: ScalarType) -> Self {
        let code = match k {
            ScalarType::Unit => 1,
            ScalarType::Never => 2,
            ScalarType::Bool => 3,
            ScalarType::Char => 4,
            ScalarType::Usize => 5,
            ScalarType::F32 => 6,
            ScalarType::F64 => 7,
            ScalarType::Unsigned(n) => (u32::from(n) << 5) | 8,
            ScalarType::Signed(n) => (u32::from(n) << 5) | 9,
        };
        Self(std::num::NonZeroU32::new(code).unwrap())
    }
    pub fn aggregate(id: u32) -> Self {
        assert!(id < 1 << 26);
        Self(std::num::NonZeroU32::new((id << 5) | 16).unwrap())
    }
    pub fn address(repr: Self) -> Self {
        Self(std::num::NonZeroU32::new(repr.0.get() | Self::ADDRESS).unwrap())
    }
    pub fn value(self) -> Option<Self> {
        (self.0.get() & Self::ADDRESS == 0).then_some(self)
    }
    pub fn pointee(self) -> Option<Self> {
        (self.0.get() & Self::ADDRESS != 0)
            .then(|| Self(std::num::NonZeroU32::new(self.0.get() & !Self::ADDRESS).unwrap()))
    }
    pub fn scalar_kind(self) -> Option<ScalarType> {
        self.value()?;
        Some(match self.0.get() {
            1 => ScalarType::Unit,
            2 => ScalarType::Never,
            3 => ScalarType::Bool,
            4 => ScalarType::Char,
            5 => ScalarType::Usize,
            6 => ScalarType::F32,
            7 => ScalarType::F64,
            code if code & 31 == 8 => ScalarType::Unsigned(u8::try_from(code >> 5).ok()?),
            code if code & 31 == 9 => ScalarType::Signed(u8::try_from(code >> 5).ok()?),
            _ => return None,
        })
    }
    pub fn aggregate_id(self) -> Option<u32> {
        (self.value().is_some() && self.0.get() & 31 == 16).then_some(self.0.get() >> 5)
    }
    pub fn shape(self) -> Shape {
        if let Some(k) = self.scalar_kind() {
            Shape::Scalar(k)
        } else {
            Shape::Aggregate(self.aggregate_id().expect("admitted value representation"))
        }
    }
    pub fn ty(self) -> Ty {
        self
    }
    pub fn extension(self) -> Extension {
        self.scalar_kind()
            .map_or(Extension::None, ScalarType::extension)
    }
    pub fn size(self, layouts: &[Layout]) -> usize {
        match self.shape() {
            Shape::Scalar(k) => k.bytes(),
            Shape::Aggregate(id) => layouts[id as usize].size,
        }
    }
    pub fn alignment(self, layouts: &[Layout]) -> usize {
        match self.shape() {
            Shape::Scalar(k) => k.bytes().max(1),
            Shape::Aggregate(id) => layouts[id as usize].alignment,
        }
    }
    pub fn wire(self, layouts: &[Layout]) -> WireClass {
        match self.shape() {
            Shape::Scalar(k) => k.wire_class(),
            Shape::Aggregate(id) => layouts[id as usize].wire,
        }
    }
    pub fn needs_drop(self, layouts: &[Layout]) -> bool {
        let Some(id) = self.aggregate_id() else {
            return false;
        };
        let layout = &layouts[id as usize];
        layout.is_text
            || layout.box_element.is_some()
            || layout
                .array
                .is_some_and(|a| a.count > 0 && a.element.needs_drop(layouts))
            || if let Some(schema) = &layout.enum_schema {
                schema
                    .variants
                    .iter()
                    .any(|v| v.payload.is_some_and(|p| p.needs_drop(layouts)))
            } else {
                layout.fields.iter().any(|f| f.repr.needs_drop(layouts))
            }
    }
    pub fn wire_value(self, layouts: &[Layout], mode: ParameterMode) -> WireValue {
        let class = if mode == ParameterMode::Inout {
            WireClass::Address
        } else {
            self.wire(layouts)
        };
        let mut lanes = [None; 2];
        if class != WireClass::Address {
            self.lanes(layouts, &mut lanes, &mut 0);
        }
        WireValue { class, lanes }
    }
    fn lanes(
        self,
        layouts: &[Layout],
        result: &mut [Option<(ScalarType, Extension)>; 2],
        next: &mut usize,
    ) {
        match self.shape() {
            Shape::Scalar(ScalarType::Unit | ScalarType::Never) => {}
            Shape::Scalar(k) => {
                let count = if k.bits() == 128 { 2 } else { 1 };
                let lane = if count == 2 {
                    (ScalarType::Unsigned(64), Extension::None)
                } else {
                    (k, k.extension())
                };
                for _ in 0..count {
                    result[*next] = Some(lane);
                    *next += 1;
                }
            }
            Shape::Aggregate(id) => {
                if layouts[id as usize].box_element.is_some()
                    || layouts[id as usize].callable.is_some()
                {
                    result[*next] = Some((ScalarType::Unsigned(64), Extension::None));
                    *next += 1;
                    return;
                }
                if let Some(schema) = &layouts[id as usize].enum_schema {
                    result[*next] = Some((ScalarType::Unsigned(32), Extension::Zero));
                    *next += 1;
                    if schema.payload_lanes != 0 {
                        result[*next] = Some((ScalarType::Unsigned(64), Extension::None));
                        *next += 1;
                    }
                    return;
                }
                for field in layouts[id as usize].components() {
                    field.repr.lanes(layouts, result, next);
                }
            }
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Field {
    pub repr: Repr,
    pub offset: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct VariantLayout {
    pub name: Box<str>,
    pub payload: Option<Repr>,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct EnumLayout {
    pub variants: Vec<VariantLayout>,
    pub payload_offset: usize,
    // Register unions use a u32 tag and one raw, zero-padded u64 payload lane.
    pub payload_lanes: usize,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct ArrayLayout {
    pub element: Repr,
    pub count: usize,
    pub stride: usize,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Layout {
    pub source: CanonicalType,
    pub definition: Option<DigestDescriptor>,
    pub fields: Vec<Field>,
    pub enum_schema: Option<EnumLayout>,
    pub box_element: Option<Repr>,
    pub array: Option<ArrayLayout>,
    pub callable: Option<std::sync::Arc<Signature>>,
    pub is_text: bool,
    pub size: usize,
    pub alignment: usize,
    pub lanes: usize,
    pub wire: WireClass,
}

impl Layout {
    pub fn component_count(&self) -> usize {
        self.array.map_or(self.fields.len(), |a| a.count)
    }
    pub fn component(&self, index: usize) -> Option<Field> {
        if let Some(a) = self.array {
            (index < a.count).then(|| Field {
                repr: a.element,
                offset: index * a.stride,
            })
        } else {
            self.fields.get(index).cloned()
        }
    }
    pub fn components(&self) -> impl DoubleEndedIterator<Item = Field> + ExactSizeIterator {
        (0..self.component_count()).map(|i| self.component(i).unwrap())
    }
}
pub(super) struct Representations {
    pub layouts: Vec<Layout>,
    ids: FxHashMap<CanonicalType, u32>,
    pub work: usize,
    admission: AdmissionBudget,
}
impl Representations {
    pub fn empty() -> Self {
        Self {
            layouts: Vec::new(),
            ids: FxHashMap::default(),
            work: 0,
            admission: AdmissionBudget::new(AdmissionLimits::new(1, 1, 64).unwrap()),
        }
    }
    pub fn collect(source: &VerifiedProgram, limits: Limits) -> Result<Self, Error> {
        let mut result = Self {
            layouts: Vec::new(),
            ids: FxHashMap::default(),
            work: 0,
            admission: AdmissionBudget::new(
                AdmissionLimits::new(limits.work.max(1), limits.work.max(1), 64).unwrap(),
            ),
        };
        let context = source.nominal_context();
        let mut fuel = Fuel(limits.work);
        for f in source.functions() {
            for ty in f.layout_types() {
                if let Err(e) = result.add(ty, context.as_deref(), &mut fuel, 0)
                    && !matches!(e, Error::Unsupported(_))
                {
                    return Err(e);
                }
            }
        }
        if let Some(context) = &context {
            for (_, _, arguments) in context.function_instantiations() {
                for argument in arguments {
                    result.add(argument, Some(context), &mut fuel, 0)?;
                }
            }
        }
        result.work = limits.work - fuel.0;
        Ok(result)
    }
    pub fn get(&self, ty: &SsaType) -> Result<Repr, Error> {
        match ty {
            SsaType::Language(t) => self.language(t),
            SsaType::Checked(t) | SsaType::CheckedCall { result: t, .. } => self.get(t),
            _ => Err(Error::Unsupported("non-value type")),
        }
    }
    pub(super) fn language(&self, ty: &CanonicalType) -> Result<Repr, Error> {
        if let CanonicalType::Primitive(p) = ty
            && *p != anvl_type::PrimitiveType::Text
        {
            return ScalarType::primitive(*p).map(Repr::scalar);
        }
        self.ids
            .get(ty)
            .copied()
            .map(Repr::aggregate)
            .ok_or(Error::Unsupported("representation family"))
    }
    fn add(
        &mut self,
        ty: &CanonicalType,
        context: Option<&CheckedNominalContext>,
        fuel: &mut Fuel,
        depth: usize,
    ) -> Result<Repr, Error> {
        fuel.charge(1)?;
        if depth > 64 {
            return Err(Error::Limit("layout depth"));
        }
        if let Ok(repr) = self.language(ty) {
            return Ok(repr);
        }
        if *ty == CanonicalType::Primitive(anvl_type::PrimitiveType::Text) {
            let id = u32::try_from(self.layouts.len()).map_err(|_| Error::Limit("layouts"))?;
            if id >= 1 << 26 {
                return Err(Error::Limit("layouts"));
            }
            self.layouts.push(Layout {
                source: ty.clone(),
                definition: None,
                fields: Vec::new(),
                enum_schema: None,
                box_element: None,
                array: None,
                callable: None,
                is_text: true,
                size: 24,
                alignment: 8,
                lanes: 3,
                wire: WireClass::Address,
            });
            self.ids.insert(ty.clone(), id);
            return Ok(Repr::aggregate(id));
        }
        if let CanonicalType::Nominal { symbol, arguments } = ty
            && context.is_some_and(|c| c.is_builtin_nominal(symbol, "Box"))
        {
            let [element] = arguments.as_ref() else {
                return Err(Error::Invalid("Box argument"));
            };
            let marker = self.layouts.len();
            let id = u32::try_from(marker).map_err(|_| Error::Limit("layouts"))?;
            if id >= 1 << 26 {
                return Err(Error::Limit("layouts"));
            }
            self.layouts.push(Layout {
                source: ty.clone(),
                definition: None,
                fields: Vec::new(),
                enum_schema: None,
                box_element: Some(Repr::scalar(ScalarType::Never)),
                array: None,
                callable: None,
                is_text: false,
                size: 8,
                alignment: 8,
                lanes: 1,
                wire: WireClass::Integer,
            });
            self.ids.insert(ty.clone(), id);
            match self.add(element, context, fuel, depth + 1) {
                Ok(element) => self.layouts[marker].box_element = Some(element),
                Err(error) => {
                    self.layouts.truncate(marker);
                    self.ids.retain(|_, id| (*id as usize) < marker);
                    return Err(error);
                }
            }
            return Ok(Repr::aggregate(id));
        }
        if let CanonicalType::Array { element, length } = ty {
            let element = self.add(element, context, fuel, depth + 1)?;
            let count = usize::try_from(*length).map_err(|_| Error::Limit("array count"))?;
            let alignment = element.alignment(&self.layouts);
            let stride = aligned(element.size(&self.layouts), alignment)?;
            let size = stride
                .checked_mul(count)
                .ok_or(Error::Limit("array size"))?;
            let lanes = match element.shape() {
                Shape::Scalar(k) => {
                    usize::from(!matches!(k, ScalarType::Unit | ScalarType::Never))
                        * if k.bits() == 128 { 2 } else { 1 }
                }
                Shape::Aggregate(id) => self.layouts[id as usize].lanes,
            }
            .checked_mul(count)
            .ok_or(Error::Limit("array lanes"))?;
            let wire = if size == 0 {
                WireClass::Erased
            } else if size < 24 && lanes <= 2 {
                WireClass::ScalarPair
            } else {
                WireClass::Address
            };
            let id = u32::try_from(self.layouts.len()).map_err(|_| Error::Limit("layouts"))?;
            if id >= 1 << 26 {
                return Err(Error::Limit("layouts"));
            }
            self.layouts.push(Layout {
                source: ty.clone(),
                definition: None,
                fields: Vec::new(),
                enum_schema: None,
                box_element: None,
                callable: None,
                array: Some(ArrayLayout {
                    element,
                    count,
                    stride,
                }),
                is_text: false,
                size,
                alignment,
                lanes,
                wire,
            });
            self.ids.insert(ty.clone(), id);
            return Ok(Repr::aggregate(id));
        }
        if let CanonicalType::Function {
            parameters, result, ..
        } = ty
        {
            let marker = self.layouts.len();
            let id = u32::try_from(marker).map_err(|_| Error::Limit("layouts"))?;
            if id >= 1 << 26 {
                return Err(Error::Limit("layouts"));
            }
            let never = Repr::scalar(ScalarType::Never);
            self.layouts.push(Layout {
                source: ty.clone(),
                definition: None,
                fields: Vec::new(),
                enum_schema: None,
                box_element: None,
                array: None,
                callable: Some(std::sync::Arc::new(Signature {
                    parameters: Vec::new(),
                    result: never,
                    result_wire: never.wire_value(&self.layouts, ParameterMode::Read),
                })),
                is_text: false,
                size: 8,
                alignment: 8,
                lanes: 1,
                wire: WireClass::Integer,
            });
            self.ids.insert(ty.clone(), id);
            let signature = (|| {
                let mut inputs = Vec::with_capacity(parameters.len());
                for p in parameters {
                    let repr = self.add(&p.ty, context, fuel, depth + 1)?;
                    let mode = match p.mode {
                        anvl_type::ParameterMode::Read => ParameterMode::Read,
                        anvl_type::ParameterMode::Write => ParameterMode::Inout,
                        anvl_type::ParameterMode::Take => ParameterMode::Take,
                    };
                    inputs.push((repr, mode, repr.wire_value(&self.layouts, mode)));
                }
                let result = self.add(result, context, fuel, depth + 1)?;
                Ok(Signature {
                    parameters: inputs,
                    result,
                    result_wire: result.wire_value(&self.layouts, ParameterMode::Read),
                })
            })();
            match signature {
                Ok(signature) => {
                    self.layouts[marker].callable = Some(std::sync::Arc::new(signature))
                }
                Err(error) => {
                    self.layouts.truncate(marker);
                    self.ids.retain(|_, id| (*id as usize) < marker);
                    return Err(error);
                }
            }
            return Ok(Repr::aggregate(id));
        }
        let (definition, types) = match ty {
            CanonicalType::Tuple(fields) => (None, fields.to_vec()),
            CanonicalType::Nominal { symbol, arguments } => {
                let context = context.ok_or(Error::Unsupported("nominal context"))?;
                let declaration = context
                    .declaration(symbol)
                    .ok_or(Error::Invalid("layout declaration"))?;
                if matches!(declaration.shape(), CheckedDeclarationShape::Enum(_)) {
                    return self.add_enum(ty, context, fuel, depth);
                }
                let CheckedDeclarationShape::Record(fields) = declaration.shape() else {
                    return Err(Error::Unsupported("enum or opaque layout"));
                };
                let types = fields
                    .iter()
                    .map(|(_, t)| {
                        context
                            .instantiate_closed_type(t, arguments, 64, &mut self.admission)
                            .map_err(|_| Error::Limit("layout instantiation"))
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                (Some(declaration.subject().clone()), types)
            }
            _ => return Err(Error::Unsupported("representation family")),
        };
        let (mut size, mut alignment, mut lanes) = (0usize, 1usize, 0usize);
        let mut fields = Vec::with_capacity(types.len());
        for ty in types {
            let repr = self.add(&ty, context, fuel, depth + 1)?;
            let align = repr.alignment(&self.layouts);
            size = aligned(size, align)?;
            fields.push(Field { repr, offset: size });
            size = size
                .checked_add(repr.size(&self.layouts))
                .ok_or(Error::Limit("layout size"))?;
            alignment = alignment.max(align);
            lanes = lanes
                .checked_add(match repr.shape() {
                    Shape::Scalar(k) => {
                        if k == ScalarType::Unit {
                            0
                        } else if k.bits() == 128 {
                            2
                        } else {
                            1
                        }
                    }
                    Shape::Aggregate(id) => self.layouts[id as usize].lanes,
                })
                .ok_or(Error::Limit("layout lanes"))?;
        }
        size = aligned(size, alignment)?;
        let wire = if size == 0 {
            WireClass::Erased
        } else if size < 24 && lanes <= 2 {
            WireClass::ScalarPair
        } else {
            WireClass::Address
        };
        if let Some(id) = self.ids.get(ty) {
            return Ok(Repr::aggregate(*id));
        }
        let id = u32::try_from(self.layouts.len()).map_err(|_| Error::Limit("layouts"))?;
        if id >= 1 << 26 {
            return Err(Error::Limit("layouts"));
        }
        self.layouts.push(Layout {
            source: ty.clone(),
            definition,
            fields,
            enum_schema: None,
            box_element: None,
            array: None,
            callable: None,
            is_text: false,
            size,
            alignment,
            lanes,
            wire,
        });
        self.ids.insert(ty.clone(), id);
        Ok(Repr::aggregate(id))
    }
    fn add_enum(
        &mut self,
        ty: &CanonicalType,
        context: &CheckedNominalContext,
        fuel: &mut Fuel,
        depth: usize,
    ) -> Result<Repr, Error> {
        use anvl_type::CheckedDeclarationPayload as Payload;
        let CanonicalType::Nominal { symbol, arguments } = ty else {
            return Err(Error::Invalid("enum type"));
        };
        let declaration = context
            .declaration(symbol)
            .ok_or(Error::Invalid("enum declaration"))?;
        let CheckedDeclarationShape::Enum(source_variants) = declaration.shape() else {
            return Err(Error::Invalid("enum declaration"));
        };
        let mut variants = Vec::with_capacity(source_variants.len());
        let (mut payload_size, mut payload_alignment, mut payload_lanes) = (0usize, 1usize, 0usize);
        for (name, payload) in source_variants {
            fuel.charge(1)?;
            let fields = match payload {
                Payload::Unit => None,
                Payload::Tuple(fields) => Some(fields.to_vec()),
                Payload::Record(fields) => Some(fields.iter().map(|(_, t)| t.clone()).collect()),
            };
            let repr = if let Some(fields) = fields {
                let fields = fields
                    .iter()
                    .map(|t| {
                        context
                            .instantiate_closed_type(t, arguments, 64, &mut self.admission)
                            .map_err(|_| Error::Limit("enum instantiation"))
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                let ty = if matches!(payload, Payload::Tuple(_)) && fields.len() == 1 {
                    fields.into_iter().next().unwrap()
                } else {
                    CanonicalType::Tuple(fields.into_boxed_slice())
                };
                let repr = self.add(&ty, Some(context), fuel, depth + 1)?;
                payload_size = payload_size.max(repr.size(&self.layouts));
                payload_alignment = payload_alignment.max(repr.alignment(&self.layouts));
                let lanes = match repr.shape() {
                    Shape::Scalar(k) => {
                        usize::from(!matches!(k, ScalarType::Unit | ScalarType::Never))
                            * (if k.bits() == 128 { 2 } else { 1 })
                    }
                    Shape::Aggregate(id) => self.layouts[id as usize].lanes,
                };
                payload_lanes = payload_lanes.max(lanes);
                Some(repr)
            } else {
                None
            };
            variants.push(VariantLayout {
                name: name.clone(),
                payload: repr,
            });
        }
        let alignment = payload_alignment.max(4);
        let payload_offset = aligned(4, payload_alignment)?;
        let size = aligned(
            payload_offset
                .checked_add(payload_size)
                .ok_or(Error::Limit("enum size"))?,
            alignment,
        )?;
        let lanes = payload_lanes
            .checked_add(1)
            .ok_or(Error::Limit("enum lanes"))?;
        let wire = if size < 24 && lanes <= 2 {
            WireClass::ScalarPair
        } else {
            WireClass::Address
        };
        if let Some(id) = self.ids.get(ty) {
            return Ok(Repr::aggregate(*id));
        }
        let id = u32::try_from(self.layouts.len()).map_err(|_| Error::Limit("layouts"))?;
        if id >= 1 << 26 {
            return Err(Error::Limit("layouts"));
        }
        self.layouts.push(Layout {
            source: ty.clone(),
            definition: Some(declaration.subject().clone()),
            fields: Vec::new(),
            box_element: None,
            array: None,
            callable: None,
            is_text: false,
            enum_schema: Some(EnumLayout {
                variants,
                payload_offset,
                payload_lanes,
            }),
            size,
            alignment,
            lanes,
            wire,
        });
        self.ids.insert(ty.clone(), id);
        Ok(Repr::aggregate(id))
    }
}
fn aligned(value: usize, alignment: usize) -> Result<usize, Error> {
    value
        .checked_add(alignment - 1)
        .map(|v| v & !(alignment - 1))
        .ok_or(Error::Limit("layout size"))
}
