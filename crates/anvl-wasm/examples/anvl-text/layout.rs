//! Flat i64 cells in declaration order. A variant starts with its tag and
//! reserves room for the largest payload. Constructors zero unused cells.
use super::*;
use anvl_elaborate::{DisplayShape, NominalDisplay};
use anvl_semantic::{CheckedNominalContext, DigestDescriptor};
use anvl_type::{CheckedDeclarationPayload as Payload, CheckedDeclarationShape as Decl};
use serde_json::{Value, json};

pub enum Shape {
    Scalar(PrimitiveType),
    Record(String, Vec<(String, Shape)>),
    Enum(String, Vec<(String, Option<Shape>)>),
    Call(Vec<Shape>),
    Marker,
}

impl Shape {
    pub fn words(&self) -> u32 {
        match self {
            Self::Record(_, fields) => fields.iter().map(|(_, f)| f.words()).sum::<u32>().max(1),
            Self::Enum(_, cases) => {
                1 + cases
                    .iter()
                    .filter_map(|(_, v)| v.as_ref().map(Self::words))
                    .max()
                    .unwrap_or(0)
            }
            Self::Call(parts) => parts.iter().map(Self::words).sum(),
            _ => 1,
        }
    }

    pub fn offset(&self, n: u32) -> Result<u32> {
        let n = n as usize;
        match self {
            Self::Record(_, fields) if n < fields.len() => {
                Ok(fields[..n].iter().map(|(_, f)| f.words()).sum())
            }
            Self::Call(parts) if n < parts.len() => Ok(parts[..n].iter().map(Self::words).sum()),
            _ => Err("invalid field or call index".into()),
        }
    }

    pub fn describe(&self) -> Result<Value> {
        Ok(match self {
            Self::Scalar(PrimitiveType::Text) => return Err("text returns are unsupported".into()),
            Self::Scalar(p) => json!(format!("{p:?}")),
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
            CanonicalType::Primitive(
                p @ (PrimitiveType::Unit
                | PrimitiveType::U8
                | PrimitiveType::I64
                | PrimitiveType::Usize
                | PrimitiveType::Bool
                | PrimitiveType::Char
                | PrimitiveType::Text),
            ) => Shape::Scalar(*p),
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
                                _ => return Err("expected zero or one variant payload".into()),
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
        if layout.words() > 64 {
            return Err("value layout exceeds 64 words".into());
        }
        Ok(layout)
    }
}
