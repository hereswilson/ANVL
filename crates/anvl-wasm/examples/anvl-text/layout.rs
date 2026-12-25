//! Flat i64 cells in declaration order. A variant starts with its tag and
//! reserves room for the largest payload. Constructors zero unused cells.
use super::*;
use anvl_elaborate::{DisplayPayload, DisplayShape, NominalDisplay};
use anvl_semantic::{CheckedNominalContext, DigestDescriptor};
use anvl_type::{CheckedDeclarationPayload as Payload, CheckedDeclarationShape as Decl};
use serde_json::{Value, json};

pub enum Shape {
    Scalar(PrimitiveType),
    Record(String, Vec<(String, Shape)>),
    Enum(String, Vec<(String, Option<Shape>)>),
    Tuple(Vec<Shape>),
    // Every element has cells of its own, so a copy shares nothing.
    Array(Box<Shape>, u32),
    // A multi-argument variant is distinct from a single tuple argument.
    Arguments(Vec<Shape>),
    Boxed,
    Function,
    Call(Vec<Shape>),
    // Panics and access tokens exist only for the SSA verifier.
    Marker,
}

impl Shape {
    pub fn words(&self) -> u32 {
        match self {
            Self::Scalar(PrimitiveType::I128 | PrimitiveType::U128) => 2,
            Self::Record(_, fields) => fields.iter().map(|(_, f)| f.words()).sum::<u32>().max(1),
            Self::Enum(_, cases) => {
                1 + cases
                    .iter()
                    .filter_map(|(_, v)| v.as_ref().map(Self::words))
                    .max()
                    .unwrap_or(0)
            }
            Self::Tuple(parts) | Self::Arguments(parts) | Self::Call(parts) => {
                parts.iter().map(Self::words).sum()
            }
            Self::Array(element, length) => element.words() * length,
            Self::Marker => 0,
            _ => 1,
        }
    }

    /// The cells of a part that starts at an offset in a whole value.
    pub fn at<'a>(&self, cells: &'a [u32], offset: u32) -> Result<&'a [u32]> {
        let start = offset as usize;
        cells
            .get(start..start + self.words() as usize)
            .ok_or_else(|| "a part lies outside its value".into())
    }

    pub fn offset(&self, n: u32) -> Result<u32> {
        let n = n as usize;
        match self {
            Self::Record(_, fields) if n < fields.len() => {
                Ok(fields[..n].iter().map(|(_, f)| f.words()).sum())
            }
            Self::Tuple(parts) | Self::Arguments(parts) | Self::Call(parts) if n < parts.len() => {
                Ok(parts[..n].iter().map(Self::words).sum())
            }
            _ => Err("invalid field or call index".into()),
        }
    }

    pub fn field(&self, n: u32) -> Result<&Self> {
        match self {
            Self::Record(_, fields) => fields.get(n as usize).map(|(_, f)| f),
            Self::Tuple(parts) | Self::Arguments(parts) => parts.get(n as usize),
            _ => None,
        }
        .ok_or_else(|| "invalid field projection".into())
    }

    pub fn payload(&self, n: u32) -> Result<&Self> {
        let Self::Enum(_, cases) = self else {
            return Err("expected enum".into());
        };
        cases
            .get(n as usize)
            .and_then(|(_, shape)| shape.as_ref())
            .ok_or_else(|| "invalid payload".into())
    }

    pub fn describe(&self) -> Result<Value> {
        Ok(match self {
            Self::Scalar(p) => json!(format!("{p:?}")),
            Self::Tuple(items) => {
                json!({"tuple":items.iter().map(Self::describe).collect::<Result<Vec<_>>>()?})
            }
            Self::Array(element, length) => {
                json!({"array":element.describe()?,"length":length})
            }
            Self::Arguments(items) => {
                json!({"args":items.iter().map(Self::describe).collect::<Result<Vec<_>>>()?})
            }
            Self::Record(name, fields) => {
                let mut items = Vec::new();
                for (field, shape) in fields {
                    items.push((field, shape.describe()?));
                }
                json!({"name":name,"fields":items})
            }
            Self::Enum(name, cases) => {
                let mut items = Vec::new();
                for (variant, shape) in cases {
                    items.push((variant, shape.as_ref().map(Self::describe).transpose()?));
                }
                json!({"name":name,"cases":items,"words":self.words()})
            }
            _ => return Err("invalid entry return".into()),
        })
    }
}

const MAX_VALUE_WORDS: u64 = 256;

fn too_wide(words: u64) -> String {
    format!(
        "a value needs {words} storage cells and one value can have {MAX_VALUE_WORDS}. \
         Keep a large table in a Vec"
    )
}

pub struct Layouts<'a> {
    pub context: &'a CheckedNominalContext,
    pub names: &'a BTreeMap<DigestDescriptor, NominalDisplay>,
    pub budget: &'a mut AdmissionBudget,
}

impl Layouts<'_> {
    pub fn layout(&mut self, ty: &SsaType) -> Result<Shape> {
        match ty {
            SsaType::Language(ty) => self.language(ty, 1),
            SsaType::Checked(inner) => self.layout(inner),
            SsaType::CheckedCall { result, inout } => {
                let parts = std::iter::once(result.as_ref())
                    .chain(inout.iter())
                    .map(|t| self.layout(t))
                    .collect::<Result<Vec<_>>>()?;
                Ok(Shape::Call(parts))
            }
            SsaType::PanicInfo | SsaType::AccessToken => Ok(Shape::Marker),
        }
    }

    fn language(&mut self, ty: &CanonicalType, depth: usize) -> Result<Shape> {
        if depth > 16 {
            return Err("nested type budget exceeded".into());
        }
        let layout = match ty {
            // Nothing ever makes a value of this type.
            CanonicalType::Primitive(PrimitiveType::Never) => Shape::Marker,
            CanonicalType::Primitive(p) => Shape::Scalar(*p),
            CanonicalType::Function { .. } => Shape::Function,
            CanonicalType::Tuple(parts) => Shape::Tuple(
                parts
                    .iter()
                    .map(|t| self.language(t, depth + 1))
                    .collect::<Result<_>>()?,
            ),
            CanonicalType::Array { element, length } => {
                let element = self.language(element, depth + 1)?;
                let words = length.saturating_mul(element.words().into());
                if words > MAX_VALUE_WORDS {
                    return Err(too_wide(words));
                }
                // An element without cells can still have any count.
                let length = u32::try_from(*length).map_err(|_| too_wide(*length))?;
                Shape::Array(Box::new(element), length)
            }
            // A box is a single arena address, even for recursive definitions.
            CanonicalType::Nominal { symbol, .. }
                if self.context.is_builtin_nominal(symbol, "Box") =>
            {
                Shape::Boxed
            }
            CanonicalType::Nominal { symbol, arguments } => {
                let decl = self
                    .context
                    .declaration(symbol)
                    .ok_or("missing declaration")?;
                let display = self
                    .names
                    .get(decl.subject())
                    .ok_or("missing display name")?;
                let name = display.name.to_string();
                let mut resolve = |t: &CanonicalType| {
                    let concrete = self
                        .context
                        .instantiate_closed_type_at_depth(t, arguments, 32, self.budget, depth + 1)
                        .map_err(|e| format!("type admission: {e:?}"))?;
                    self.language(&concrete, depth + 1)
                };
                match (decl.shape(), &display.shape) {
                    (Decl::Record(fields), DisplayShape::Record(labels))
                        if (1..=32).contains(&fields.len()) && labels.len() == fields.len() =>
                    {
                        let mut items = Vec::new();
                        for ((_, t), field) in fields.iter().zip(labels) {
                            items.push((field.to_string(), resolve(t)?));
                        }
                        Shape::Record(name, items)
                    }
                    (Decl::Enum(cases), DisplayShape::Enum(labels))
                        if cases.len() <= 64 && labels.len() == cases.len() =>
                    {
                        let mut items = Vec::new();
                        for ((_, payload), variant) in cases.iter().zip(labels) {
                            let shape = match payload {
                                Payload::Unit => None,
                                Payload::Tuple(ts) if ts.len() == 1 => Some(resolve(&ts[0])?),
                                Payload::Tuple(ts) => Some(Shape::Arguments(
                                    ts.iter().map(&mut resolve).collect::<Result<_>>()?,
                                )),
                                Payload::Record(fields) => {
                                    let DisplayPayload::Record(names) = &variant.payload else {
                                        return Err("missing payload names".into());
                                    };
                                    // A record without a name prints after its variant.
                                    let mut items = Vec::new();
                                    for ((_, t), field) in fields.iter().zip(names) {
                                        items.push((field.to_string(), resolve(t)?));
                                    }
                                    Some(Shape::Record(String::new(), items))
                                }
                            };
                            items.push((variant.name.to_string(), shape));
                        }
                        Shape::Enum(name, items)
                    }
                    _ => return Err("unsupported nominal layout".into()),
                }
            }
            _ => return Err("unsupported type in text program".into()),
        };
        if u64::from(layout.words()) > MAX_VALUE_WORDS {
            return Err(too_wide(layout.words().into()));
        }
        Ok(layout)
    }
}
