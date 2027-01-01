//! Read the steps that steps.anvl writes for a program, and link them. The verifier of the
//! Rust compiler decides whether they are right, and compares every step with the types that
//! the program declares. It knows nothing about who made them.
use anvl_elaborate::Compilation;
use anvl_resolve::{ModuleInput, ResolveLimits, normalize_identifier, resolve_graph};
use anvl_runtime::{
    AllocationOperation, BinaryOperator, ContractPhase, MachineInput, MachineLimits, NodeSubject,
    NumericConversion, Outcome, ParameterMode, RuntimeValue, TargetPointerWidth, TextQuery,
    UnaryOperator,
};
use anvl_semantic::{
    AdmissionBudget, AdmissionError, AdmissionLimits, CheckedNominalContext, DigestDescriptor,
};
use anvl_spec::PRELUDE_NOMINAL_TYPES;
use anvl_ssa::{
    AccessMode, Block, BlockId, CheckedOperation, Constant, Edge, EdgeArgument, EdgeId, Function,
    FunctionSignature, Instruction, LoweringError, Operation, Ownership, PatternShape, PatternStep,
    PatternValue, ProjectionKind, PureOperation, ResultDef, SsaLimits, SsaType, Terminator,
    ValueId, VerificationError, VerifiedProgram, link_foreign_program,
};
use anvl_syntax::{LexLimits, NormalizedValue, ParseLimits, SourceText, TreeLimits, lex, parse};
use anvl_type::{
    CanonicalType, CheckedDeclarationPayload, CheckedDeclarationShape, ConversionPolicy, Effect,
    FunctionParameter, PrimitiveType,
};
use std::{collections::HashMap, sync::Arc};

type Error = String;
const TARGET: TargetPointerWidth = TargetPointerWidth::W64;

/// The types and functions that a program declares, as the Rust compiler names them.
pub struct Declared {
    /// The symbol of each type, by its module and name.
    types: HashMap<String, Box<str>>,
    functions: HashMap<String, DigestDescriptor>,
    context: Arc<CheckedNominalContext>,
    runtime: Option<anvl_runtime::RuntimeNominalSubjects>,
}

/// What the values of a struct or an enum hold. A case that holds several values holds a tuple.
#[derive(Debug, PartialEq)]
pub enum Holds {
    Fields(Vec<CanonicalType>),
    Cases(Vec<Option<CanonicalType>>),
}

impl Declared {
    /// `files` are the paths and sources of the program that was compiled.
    pub fn of<S>(compiled: &Compilation<S>, files: &[(&str, &str)]) -> Self {
        let most = 10_000_000;
        let parsed = files.iter().map(|(_, source)| {
            let text = SourceText::new(source.as_bytes());
            let lexed = lex(&text, LexLimits::new(source.len())).unwrap();
            let tree = TreeLimits::new(source.len(), most, 512);
            parse(&text, &lexed, ParseLimits::new(most, most, 256, tree)).unwrap()
        });
        let parsed: Vec<_> = parsed.collect();
        let inputs = std::iter::zip(files, &parsed);
        let inputs = inputs.map(|((path, _), parsed)| ModuleInput::new("pkg:cli", path, parsed));
        let limits = ResolveLimits::new(most, most, most, most, most, most);
        let resolved = resolve_graph(&inputs.collect::<Vec<_>>(), limits).unwrap();
        let context = compiled.graph.nominal_context().unwrap();
        let mut types: HashMap<_, Box<str>> = HashMap::new();
        let mut functions = HashMap::new();
        for nominal in PRELUDE_NOMINAL_TYPES {
            types.insert(nominal.name.to_string(), nominal.symbol.into());
        }
        for module in resolved.modules() {
            for symbol in module.symbols() {
                let name = format!("{}::{}", module.module_path(), symbol.normalized_name());
                if context.declaration(symbol.id()).is_some() {
                    types.insert(name, symbol.id().into());
                }
            }
        }
        for (subject, place) in &compiled.function_places {
            let name = normalize_identifier(&place.name);
            functions.insert(format!("{}::{name}", files[place.file].0), subject.clone());
        }
        // A function of `text` that is used as a value has no declaration, only steps.
        for function in compiled.program.functions() {
            let function = function.function();
            let mut steps = function.blocks_ref().iter().flat_map(Block::instructions);
            if functions.values().any(|known| known == function.subject()) {
                continue;
            }
            if let Some(Operation::Pure {
                operation: PureOperation::TextQuery { operation, .. },
                ..
            }) = steps.next().map(Instruction::operation)
            {
                let name = match operation {
                    TextQuery::ByteLen => "text::byte_len",
                    TextQuery::ScalarCount => "text::scalar_count",
                    TextQuery::ScalarAt { .. } => "text::scalar_at",
                };
                functions.insert(name.to_string(), function.subject().clone());
            }
        }
        let runtime = compiled.graph.runtime_nominals().cloned();
        Self {
            types,
            functions,
            context,
            runtime,
        }
    }

    /// A function by its name. A generic one has the types in it that it is called with.
    pub fn function(&self, name: &str) -> Result<DigestDescriptor, Error> {
        let (plain, types) = name.split_at(name.find('<').unwrap_or(name.len()));
        let found = self.functions.get(plain);
        let found = found.ok_or_else(|| format!("no such function: {name}"))?;
        if types.is_empty() {
            return Ok(found.clone());
        }
        let (types, _) = self.types_until(&types[1..], '>')?;
        let mut copies = self.context.function_instantiations();
        let copy = copies.find(|(_, origin, given)| *origin == found && **given == *types);
        let copy = copy.ok_or_else(|| format!("no such copy: {name}"))?;
        Ok(copy.0.clone())
    }

    /// The type at the start of a text, and what follows it.
    fn type_at<'a>(&self, text: &'a str) -> Result<(CanonicalType, &'a str), Error> {
        if let Some(rest) = text.strip_prefix('(') {
            let (parts, rest) = self.types_until(rest, ')')?;
            return Ok((CanonicalType::Tuple(parts.into()), rest));
        }
        if let Some(rest) = text.strip_prefix('[') {
            let (element, rest) = self.type_at(rest)?;
            let rest = rest.strip_prefix(';').ok_or("an array has a length")?;
            let (length, rest) = rest.split_once(']').ok_or("an array ends")?;
            let length = number(length)?;
            let element = Box::new(element);
            return Ok((CanonicalType::Array { element, length }, rest));
        }
        if let Some(mut rest) = text.strip_prefix("fn(") {
            // `fn(T,&T,^T)->T!aip` reads, changes and takes a value, and may do all things.
            let mut parameters = Vec::new();
            while !rest.starts_with(')') {
                rest = rest.strip_prefix(',').unwrap_or(rest);
                let (mode, name) = match rest.split_at(1) {
                    ("&", name) => (anvl_type::ParameterMode::Write, name),
                    ("^", name) => (anvl_type::ParameterMode::Take, name),
                    _ => (anvl_type::ParameterMode::Read, rest),
                };
                let (ty, after) = self.type_at(name)?;
                parameters.push(FunctionParameter { mode, ty });
                rest = after;
            }
            let rest = rest
                .strip_prefix(")->")
                .ok_or("a function gives something")?;
            let (result, rest) = self.type_at(rest)?;
            let rest = rest.strip_prefix('!').ok_or("a function has effects")?;
            let end = rest.find(|c| !"aip".contains(c)).unwrap_or(rest.len());
            let (letters, rest) = rest.split_at(end);
            let effects = letters.chars().map(|letter| match letter {
                'a' => Effect::Alloc,
                'i' => Effect::Io,
                _ => Effect::Panic,
            });
            let mut effects: Vec<_> = effects.collect();
            effects.sort();
            let ty = CanonicalType::Function {
                parameters: parameters.into(),
                result: Box::new(result),
                effects: effects.into(),
            };
            return Ok((ty, rest));
        }
        let end = text.find(|c| "<>(),;]!".contains(c)).unwrap_or(text.len());
        let (name, rest) = text.split_at(end);
        if let Some(primitive) = PrimitiveType::parse(name) {
            return Ok((CanonicalType::Primitive(primitive), rest));
        }
        let symbol = self.types.get(name).cloned();
        let symbol = symbol.ok_or_else(|| format!("no such type: {name}"))?;
        let (arguments, rest) = match rest.strip_prefix('<') {
            Some(rest) => self.types_until(rest, '>')?,
            None => (Vec::new(), rest),
        };
        let arguments = arguments.into();
        Ok((CanonicalType::Nominal { symbol, arguments }, rest))
    }

    fn types_until<'a>(
        &self,
        text: &'a str,
        end: char,
    ) -> Result<(Vec<CanonicalType>, &'a str), Error> {
        let mut found = Vec::new();
        let mut rest = text;
        loop {
            if let Some(rest) = rest.strip_prefix(end) {
                return Ok((found, rest));
            }
            let (ty, after) = self.type_at(rest)?;
            found.push(ty);
            rest = after.strip_prefix(',').unwrap_or(after);
        }
    }

    fn ty(&self, text: &str) -> Result<CanonicalType, Error> {
        match self.type_at(text)? {
            (ty, "") => Ok(ty),
            (_, rest) => Err(format!("{rest:?} follows a type")),
        }
    }

    /// The type of a value: one of the language, the right to use a value, or why a step failed.
    fn value_type(&self, text: &str) -> Result<SsaType, Error> {
        Ok(match text {
            "token" => SsaType::AccessToken,
            "reason" => SsaType::PanicInfo,
            _ => SsaType::Language(self.ty(text)?),
        })
    }

    /// The identity of a struct or an enum, by its name or as a type.
    fn definition(&self, name: &str) -> Result<DigestDescriptor, Error> {
        let symbol = self.types.get(name).map(|symbol| symbol.as_ref());
        let found = symbol.and_then(|symbol| self.context.declaration(symbol));
        let found = found.ok_or_else(|| format!("no such type: {name}"))?;
        Ok(found.subject().clone())
    }

    /// What a struct or an enum holds, as the Rust compiler knows it.
    pub fn holds(&self, ty: &CanonicalType) -> Result<Holds, Error> {
        let wrong = || format!("{ty:?} is no struct and no enum");
        let CanonicalType::Nominal { symbol, arguments } = ty else {
            return Err(wrong());
        };
        let declared = self.context.declaration(symbol).ok_or_else(wrong)?;
        let limit = AdmissionLimits::new(1_000_000, 1_000_000, 256).unwrap();
        let budget = &mut AdmissionBudget::new(limit);
        let mut closed = |ty: &CanonicalType| {
            let ty = self
                .context
                .instantiate_closed_type(ty, arguments, 64, budget);
            ty.map_err(|error| format!("{error:?}"))
        };
        Ok(match declared.shape() {
            CheckedDeclarationShape::Record(fields) => {
                let fields = fields.iter().map(|(_, ty)| closed(ty));
                Holds::Fields(fields.collect::<Result<_, _>>()?)
            }
            CheckedDeclarationShape::Enum(cases) => {
                let cases = cases.iter().map(|(_, held)| {
                    let parts: Vec<_> = match held {
                        CheckedDeclarationPayload::Unit => return Ok(None),
                        CheckedDeclarationPayload::Tuple(parts) => parts.iter().collect(),
                        CheckedDeclarationPayload::Record(fields) => {
                            fields.iter().map(|(_, ty)| ty).collect()
                        }
                    };
                    let mut parts = parts
                        .into_iter()
                        .map(&mut closed)
                        .collect::<Result<Vec<_>, _>>()?;
                    let one = parts.len() == 1;
                    let one = one && matches!(held, CheckedDeclarationPayload::Tuple(_));
                    Ok(Some(match one {
                        true => parts.remove(0),
                        false => CanonicalType::Tuple(parts.into()),
                    }))
                });
                Holds::Cases(cases.collect::<Result<_, Error>>()?)
            }
            CheckedDeclarationShape::Opaque => return Err(wrong()),
        })
    }

    /// The number of a plain type in the native runtime.
    pub fn plain_number(&self, name: &str) -> Result<u32, Error> {
        use PrimitiveType as P;
        let CanonicalType::Primitive(ty) = self.ty(name)? else {
            return Err(format!("{name} is no plain type"));
        };
        Ok(match ty {
            P::Unit | P::Never => 0,
            P::U8 => 8,
            P::U16 => 16,
            P::U32 => 32,
            P::U64 => 64,
            P::U128 => 128,
            P::I8 => 0x108,
            P::I16 => 0x110,
            P::I32 => 0x120,
            P::I64 => 0x140,
            P::I128 => 0x180,
            P::Usize => 0x240,
            P::Bool => 0x308,
            P::Char => 0x420,
            P::F32 => 0x520,
            P::F64 => 0x540,
            _ => return Err(format!("{name} is no plain type")),
        })
    }

    /// A value from the parts that the native runtime gives: numbers from their lowest byte on,
    /// the number of a case, and how long a text is or how many boxes there were before. `more`
    /// says whether something can come behind it.
    pub fn value(&self, name: &str, bytes: &[u8], more: bool) -> Result<RuntimeValue, Error> {
        let mut rest = bytes;
        let value = self.value_at(&self.ty(name)?, &mut rest)?;
        if !more && !rest.is_empty() {
            return Err(format!("{} bytes behind the value", rest.len()));
        }
        Ok(value)
    }

    fn value_at(&self, ty: &CanonicalType, rest: &mut &[u8]) -> Result<RuntimeValue, Error> {
        use PrimitiveType as P;
        use RuntimeValue as V;
        fn take<'a>(rest: &mut &'a [u8], size: usize) -> Result<&'a [u8], Error> {
            let (taken, more) = rest.split_at_checked(size).ok_or("a value ends too soon")?;
            *rest = more;
            Ok(taken)
        }
        let number = |rest: &mut &[u8], size| {
            let bytes = take(rest, size)?.iter().rev();
            Ok::<_, Error>(bytes.fold(0_u128, |all, byte| all << 8 | u128::from(*byte)))
        };
        let unsigned = |rest: &mut &[u8], width: anvl_runtime::IntegerWidth| {
            let value = number(rest, usize::from(width.bits() / 8))?;
            Ok::<_, Error>(V::Unsigned { width, value })
        };
        let signed = |rest: &mut &[u8], width: anvl_runtime::IntegerWidth| {
            let unused = 128 - u32::from(width.bits());
            let bits = number(rest, usize::from(width.bits() / 8))?;
            let value = (bits << unused) as i128 >> unused;
            Ok::<_, Error>(V::Signed { width, value })
        };
        use anvl_runtime::IntegerWidth as W;
        let all = |types: &[CanonicalType], rest: &mut &[u8]| {
            let values = types.iter().map(|ty| self.value_at(ty, rest));
            values.collect::<Result<Box<[_]>, Error>>()
        };
        Ok(match ty {
            CanonicalType::Primitive(ty) => match ty {
                P::Unit => V::Unit,
                P::Bool => match number(rest, 1)? {
                    0 => V::Bool(false),
                    1 => V::Bool(true),
                    other => return Err(format!("{other} is no truth")),
                },
                P::Char => {
                    let value = char::from_u32(number(rest, 4)? as u32);
                    V::Character(value.ok_or("no such character")?)
                }
                P::Text => {
                    let size = number(rest, 8)? as usize;
                    let text = std::str::from_utf8(take(rest, size)?);
                    V::Text(text.map_err(|error| error.to_string())?.into())
                }
                P::F32 => V::Float32(number(rest, 4)? as u32),
                P::F64 => V::Float64(number(rest, 8)? as u64),
                P::U8 => unsigned(rest, W::W8)?,
                P::U16 => unsigned(rest, W::W16)?,
                P::U32 => unsigned(rest, W::W32)?,
                P::U64 => unsigned(rest, W::W64)?,
                P::U128 => unsigned(rest, W::W128)?,
                P::Usize => unsigned(rest, W::Pointer64)?,
                P::I8 => signed(rest, W::W8)?,
                P::I16 => signed(rest, W::W16)?,
                P::I32 => signed(rest, W::W32)?,
                P::I64 => signed(rest, W::W64)?,
                P::I128 => signed(rest, W::W128)?,
                _ => return Err(format!("no value has the type {ty:?}")),
            },
            CanonicalType::Tuple(parts) => V::Tuple(all(parts, rest)?),
            CanonicalType::Array { element, length } => {
                let values = (0..*length).map(|_| self.value_at(element, rest));
                V::Array(values.collect::<Result<_, _>>()?)
            }
            CanonicalType::Nominal { symbol, arguments } => {
                if self.types.get("Box") == Some(symbol) {
                    let allocation_ordinal = number(rest, 8)? as u64;
                    let value = self.value_at(&arguments[0], rest)?;
                    let value = anvl_runtime::Boxed::new(value);
                    return Ok(V::LogicalBox {
                        allocation_ordinal,
                        value,
                    });
                }
                let definition = self.nominal(&SsaType::Language(ty.clone()))?;
                match self.holds(ty)? {
                    Holds::Fields(fields) => V::Record {
                        definition,
                        fields: all(&fields, rest)?,
                    },
                    Holds::Cases(cases) => {
                        let variant_ordinal = number(rest, 4)? as u32;
                        let held = cases.get(variant_ordinal as usize).ok_or("no such case")?;
                        let held = held.as_ref().map(|ty| self.value_at(ty, rest));
                        V::Variant {
                            definition,
                            variant_ordinal,
                            payload: held.transpose()?.map(Box::new),
                        }
                    }
                }
            }
            _ => return Err(format!("nobody can look at a value of the type {ty:?}")),
        })
    }

    /// The line `type NAME record TYPE...` or `type NAME cases -|TYPE...` is right.
    fn check_shape(&self, line: &str) -> Result<(), Error> {
        let words: Vec<_> = line.split(' ').collect();
        let [name, kind, held @ ..] = words.as_slice() else {
            return Err(format!("no such line: type {line}"));
        };
        let types = held.iter().map(|word| match *word {
            "-" => Ok(None),
            word => self.ty(word).map(Some),
        });
        let types = types.collect::<Result<Vec<_>, _>>()?;
        let right = match self.holds(&self.ty(name)?)? {
            Holds::Fields(fields) => {
                *kind == "record" && types == fields.into_iter().map(Some).collect::<Vec<_>>()
            }
            Holds::Cases(cases) => *kind == "cases" && types == cases,
        };
        right
            .then_some(())
            .ok_or_else(|| format!("{name} does not hold this: {line}"))
    }

    /// The type of the part that this way leads to. The verifier finds out which case it goes
    /// into, and does not look at the number of the case.
    fn part_type(&self, whole: &CanonicalType, path: &[&str]) -> Result<CanonicalType, Error> {
        let Some((step, rest)) = path.split_first() else {
            return Ok(whole.clone());
        };
        let wrong = || format!("{whole:?} has no part {step}");
        let (kind, place) = step.split_at(1);
        let place: usize = if kind == "i" { 0 } else { number(place)? };
        let part = match (kind, whole) {
            ("t", CanonicalType::Tuple(parts)) => parts.get(place).cloned(),
            ("i", CanonicalType::Array { element, .. }) => Some(element.as_ref().clone()),
            ("f" | "p", _) => match (kind, self.holds(whole)?) {
                ("f", Holds::Fields(mut fields)) if place < fields.len() => {
                    Some(fields.swap_remove(place))
                }
                ("p", Holds::Cases(mut cases)) if place < cases.len() => cases.swap_remove(place),
                _ => None,
            },
            _ => None,
        };
        self.part_type(&part.ok_or_else(wrong)?, rest)
    }

    fn nominal(&self, ty: &SsaType) -> Result<DigestDescriptor, Error> {
        let declared = match ty {
            SsaType::Language(CanonicalType::Nominal { symbol, .. }) => {
                self.context.declaration(symbol)
            }
            _ => None,
        };
        let declared = declared.ok_or_else(|| format!("{ty:?} is no struct and no enum"))?;
        Ok(declared.subject().clone())
    }

    fn pattern<'a>(
        &self,
        words: &mut impl Iterator<Item = &'a str>,
    ) -> Result<PatternShape, Error> {
        let mut next = || words.next().ok_or("a pattern ends too soon");
        Ok(match next()? {
            "any" => PatternShape::Wildcard,
            "text" => PatternShape::Literal(PatternValue::Text(message(next()?)?)),
            "is" => {
                let (name, value) = (next()?, next()?);
                PatternShape::Literal(match name {
                    "unit" => PatternValue::Unit,
                    "bool" => PatternValue::Bool(value == "1"),
                    _ => match constant(value, &self.value_type(name)?)? {
                        Constant::Signed { width, value } => PatternValue::Signed { width, value },
                        Constant::Unsigned { width, value } => {
                            PatternValue::Unsigned { width, value }
                        }
                        Constant::Usize { width, value } => PatternValue::Usize { width, value },
                        Constant::Character(value) => PatternValue::Character(value),
                        other => return Err(format!("no such pattern: {other:?}")),
                    },
                })
            }
            "tuple" => {
                let count = number::<u32>(next()?)?;
                let parts = (0..count).map(|_| self.pattern(words));
                PatternShape::Tuple(parts.collect::<Result<_, _>>()?)
            }
            "record" => {
                let (name, count) = (next()?, number::<u32>(next()?)?);
                let fields = (0..count).map(|_| {
                    let place = words.next().ok_or("a field has a place")?;
                    Ok::<_, Error>((number(place)?, self.pattern(words)?))
                });
                let fields = fields.collect::<Result<_, _>>()?;
                let definition = self.definition(name)?;
                PatternShape::Record { definition, fields }
            }
            "case" => {
                let (name, place, holds) = (next()?, number(next()?)?, next()?);
                let payload = match holds {
                    "none" => None,
                    _ => Some(Box::new(self.pattern(words)?)),
                };
                PatternShape::Variant {
                    definition: self.definition(name)?,
                    variant_ordinal: place,
                    payload,
                }
            }
            other => return Err(format!("no such pattern: {other}")),
        })
    }
}

/// The lines about one function, cut into words.
#[derive(Default)]
struct Lines<'a> {
    name: &'a str,
    takes: Vec<(ParameterMode, Ownership, CanonicalType)>,
    gives: Option<CanonicalType>,
    does: Vec<Effect>,
    blocks: Vec<BlockLines<'a>>,
    /// The first block that only cleans up after a failure, and the steps of all of these.
    failures: Option<(usize, usize)>,
}

#[derive(Default)]
struct BlockLines<'a> {
    name: &'a str,
    inputs: Vec<Value<'a>>,
    steps: Vec<Step<'a>>,
    end: Vec<&'a str>,
}

/// The path is only there for one of several values.
#[derive(Clone)]
struct Value<'a> {
    name: &'a str,
    owned: Ownership,
    ty: SsaType,
    path: Vec<&'a str>,
}

struct Step<'a> {
    words: Vec<&'a str>,
    values: Vec<Value<'a>>,
    /// The type of the value that this step calls.
    called: Option<CanonicalType>,
}

fn number<T: std::str::FromStr>(word: &str) -> Result<T, Error> {
    word.parse().map_err(|_| format!("no such number: {word}"))
}

/// A text as it is written in a program. The Rust lexer says what it means.
fn message(literal: &str) -> Result<Box<str>, Error> {
    let source = SourceText::new(literal.as_bytes());
    let lexed = lex(&source, LexLimits::new(literal.len()));
    let lexed = lexed.map_err(|error| format!("{error:?}: {literal}"))?;
    let values = lexed.items().iter().filter_map(|item| item.value.as_ref());
    match values.collect::<Vec<_>>()[..] {
        [NormalizedValue::Text(text)] if lexed.is_complete() && literal.starts_with('"') => {
            Ok(text.clone())
        }
        _ => Err(format!("no text: {literal}")),
    }
}

/// The words of a line. A text can have spaces in it.
fn words_of(line: &str) -> Vec<&str> {
    let (mut quoted, mut escaped) = (false, false);
    let ends = |c| {
        let was = std::mem::take(&mut escaped);
        match c {
            '\\' if quoted => escaped = !was,
            '"' if !was => quoted = !quoted,
            _ => {}
        }
        c == ' ' && !quoted
    };
    line.split(ends).collect()
}

fn constant(word: &str, ty: &SsaType) -> Result<Constant, Error> {
    let SsaType::Language(CanonicalType::Primitive(ty)) = ty else {
        return Err("a number has a plain type".into());
    };
    let signed = |width| {
        Ok::<_, Error>(Constant::Signed {
            width,
            value: number(word)?,
        })
    };
    let unsigned = |width| {
        Ok::<_, Error>(Constant::Unsigned {
            width,
            value: number(word)?,
        })
    };
    match ty {
        PrimitiveType::I8 => signed(8),
        PrimitiveType::I16 => signed(16),
        PrimitiveType::I32 => signed(32),
        PrimitiveType::I64 => signed(64),
        PrimitiveType::I128 => signed(128),
        PrimitiveType::U8 => unsigned(8),
        PrimitiveType::U16 => unsigned(16),
        PrimitiveType::U32 => unsigned(32),
        PrimitiveType::U64 => unsigned(64),
        PrimitiveType::U128 => unsigned(128),
        PrimitiveType::Usize => Ok(Constant::Usize {
            width: 64,
            value: number(word)?,
        }),
        PrimitiveType::Char => {
            let value = char::from_u32(number(word)?).ok_or("no such character")?;
            Ok(Constant::Character(value))
        }
        _ => Err(format!("{ty:?} is not the type of a number")),
    }
}

/// `SIGN 0/DIGITS POWER`: the value is DIGITS times two to the power of POWER minus 1200.
fn fraction(words: &[&str], ty: &SsaType) -> Result<Constant, Error> {
    let [sign, digits, power] = words else {
        return Err("a fraction has three parts".into());
    };
    let size = match *digits {
        "inf" => f64::INFINITY,
        _ if *sign == "nan" => f64::NAN,
        _ => {
            let power = number::<i32>(power)? - 1200;
            // Two steps, because the smallest numbers have fewer digits.
            let half = power / 2;
            number::<u64>(digits.trim_start_matches("0/"))? as f64
                * 2_f64.powi(half)
                * 2_f64.powi(power - half)
        }
    };
    let value = if *sign == "-" { -size } else { size };
    let short = SsaType::Language(CanonicalType::Primitive(PrimitiveType::F32));
    Ok(match *ty == short {
        true => Constant::Float32((value as f32).to_bits()),
        false => Constant::Float64(value.to_bits()),
    })
}

fn pattern_path(words: &[&str]) -> Result<Box<[PatternStep]>, Error> {
    let steps = words.iter().map(|word| {
        Ok(match word.split_at(1) {
            ("t", place) => PatternStep::Tuple(number(place)?),
            ("f", place) => PatternStep::Field(number(place)?),
            // The verifier finds out itself which case this is.
            ("p", _) => PatternStep::VariantPayload,
            _ => return Err(format!("no such step: {word}")),
        })
    });
    steps.collect()
}

/// The way to a part of a variable, and the words after it.
fn place_path<'a, 'b>(
    words: &'b [&'a str],
) -> Result<(Box<[ProjectionKind]>, &'b [&'a str]), Error> {
    let end = words
        .iter()
        .position(|word| word.starts_with(|c: char| c.is_ascii_digit()));
    let (path, rest) = words.split_at(end.unwrap_or(words.len()));
    let path = path.iter().map(|word| {
        Ok::<_, Error>(match word.split_at(1) {
            ("f", place) => ProjectionKind::Field(number(place)?),
            ("i", "") => ProjectionKind::Index,
            _ => return Err(format!("no such step: {word}")),
        })
    });
    Ok((path.collect::<Result<_, _>>()?, rest))
}

/// The way to a part of the value `whole` leads to a value of this type.
fn check_part(
    declared: &Declared,
    types: &HashMap<&str, SsaType>,
    whole: &str,
    path: &[&str],
    ty: &SsaType,
) -> Result<(), Error> {
    let Some(SsaType::Language(whole)) = types.get(whole) else {
        return Err(format!("no value {whole}"));
    };
    let part = declared.part_type(whole, path)?;
    (*ty == SsaType::Language(part.clone()))
        .then_some(())
        .ok_or_else(|| format!("{} leads to {part:?}, not to {ty:?}", path.join(" ")))
}

fn lines<'a>(text: &'a str, declared: &Declared) -> Result<Vec<Lines<'a>>, Error> {
    let mut found: Vec<Lines> = Vec::new();
    // The types of all values in the blocks before.
    let mut types: HashMap<&str, SsaType> = HashMap::new();
    let value = |text: &'a str, types: &HashMap<&str, SsaType>, words: &mut Vec<&'a str>| {
        // `V copy|owned WORD... : TYPE`, or only the type for an input.
        let (start, ty) = match text.rsplit_once(" : ") {
            Some((start, ty)) => (start, ty),
            None => text
                .match_indices(' ')
                .nth(1)
                .map_or(("", ""), |(end, _)| (&text[..end], &text[end + 1..])),
        };
        let mut start = words_of(start).into_iter();
        let (name, kind) = (start.next().unwrap_or(""), start.next().unwrap_or(""));
        words.extend(start);
        let owned = match kind {
            "copy" => Ownership::Copy,
            "owned" => Ownership::Affine,
            _ => return Err(format!("no such kind: {kind}")),
        };
        let ty = if ty == "of" {
            let parts = words[1..].iter().map(|part| match types.get(part) {
                Some(SsaType::Language(ty)) => Ok(ty.clone()),
                _ => Err(format!("no such part: {part}")),
            });
            SsaType::Language(CanonicalType::Tuple(parts.collect::<Result<_, _>>()?))
        } else {
            declared.value_type(ty)?
        };
        let path = Vec::new();
        Ok(Value {
            name,
            owned,
            ty,
            path,
        })
    };
    for line in text.lines() {
        let (word, rest) = line.split_once(' ').unwrap_or((line, ""));
        if word == "type" {
            declared.check_shape(rest)?;
            continue;
        }
        if word == "fn" {
            types.clear();
            found.push(Lines {
                name: rest,
                ..Lines::default()
            });
            continue;
        }
        let function = found.last_mut().ok_or("the first line names a function")?;
        match word {
            "takes" => {
                let (mode, rest) = rest.split_once(' ').ok_or("a parameter has a mode")?;
                let mode = match mode {
                    "read" => ParameterMode::Read,
                    "inout" => ParameterMode::Inout,
                    _ => ParameterMode::Take,
                };
                let (kind, ty) = rest.split_once(' ').ok_or("a parameter has a kind")?;
                let kind = if kind == "owned" {
                    Ownership::Affine
                } else {
                    Ownership::Copy
                };
                function.takes.push((mode, kind, declared.ty(ty)?));
            }
            "gives" => function.gives = Some(declared.ty(rest)?),
            "does" => {
                for effect in rest.split_whitespace() {
                    function.does.push(match effect {
                        "alloc" => Effect::Alloc,
                        "io" => Effect::Io,
                        _ => Effect::Panic,
                    });
                }
            }
            "failures" => {
                let steps = rest.parse().map_err(|_| "a number of steps")?;
                function.failures = Some((function.blocks.len(), steps));
            }
            "block" => function.blocks.push(BlockLines {
                name: rest,
                ..BlockLines::default()
            }),
            _ => {
                let block = function.blocks.last_mut().ok_or("a step is in a block")?;
                if !block.end.is_empty() {
                    return Err(format!("{}: a step after the end: {line}", function.name));
                }
                let mut words = Vec::new();
                match word {
                    "in" => {
                        let input = value(rest, &types, &mut words)?;
                        types.insert(input.name, input.ty.clone());
                        block.inputs.push(input);
                    }
                    "let" => {
                        let made = value(rest, &types, &mut words)?;
                        types.insert(made.name, made.ty.clone());
                        match words.as_slice() {
                            ["part", whole, path @ ..] | ["borrow", whole, _, path @ ..] => {
                                check_part(declared, &types, whole, path, &made.ty)?;
                            }
                            _ => {}
                        }
                        let values = vec![made];
                        let by_value = words[0].ends_with("call_by");
                        let called = match words.get(1).and_then(|name| types.get(name)) {
                            Some(SsaType::Language(ty)) if by_value => Some(ty.clone()),
                            _ => None,
                        };
                        block.steps.push(Step {
                            words,
                            values,
                            called,
                        });
                    }
                    "more" => {
                        let mut made = value(rest, &types, &mut words)?;
                        types.insert(made.name, made.ty.clone());
                        made.path = words;
                        let step = block.steps.last_mut().ok_or("no step before this")?;
                        if let ["unpack", whole] = step.words.as_slice() {
                            check_part(declared, &types, whole, &made.path, &made.ty)?;
                        }
                        step.values.push(made);
                    }
                    "do" => {
                        let words = rest.split(' ').collect();
                        block.steps.push(Step {
                            words,
                            values: Vec::new(),
                            called: None,
                        });
                    }
                    _ => block.end = line.split(' ').collect(),
                }
            }
        }
    }
    for function in &found {
        check_failures(function)?;
    }
    Ok(found)
}

/// Whoever leaves out the blocks behind `failures` has to know that each of them ends with a
/// failure, that only a step that fails leads there, and how many steps they have.
fn check_failures(function: &Lines) -> Result<(), Error> {
    let (first, count) = function.failures.unwrap_or((function.blocks.len(), 0));
    let (blocks, failures) = function.blocks.split_at(first);
    let steps: usize = failures.iter().map(|block| block.steps.len()).sum();
    let ends = failures
        .iter()
        .all(|block| block.end.first() == Some(&"raise"));
    let leads = blocks.iter().any(|block| {
        let mut ways = block.end.split(|word| *word == "/");
        let (one, other) = (ways.next().unwrap_or(&[]), ways.next().unwrap_or(&[]));
        let to = match block.end.first() {
            Some(&"jump") => [one.get(1), None],
            Some(&"branch") => [one.get(2), other.first()],
            Some(&"try") => [one.get(2), None],
            _ => [None, None],
        };
        let mut to = to.into_iter().flatten();
        to.any(|to| failures.iter().any(|block| block.name == *to))
    });
    if steps == count && ends && !leads {
        Ok(())
    } else {
        Err(format!("{}: not only failures at the end", function.name))
    }
}

fn binary(word: &str) -> Result<BinaryOperator, Error> {
    use BinaryOperator as B;
    Ok(match word {
        "add" => B::Add,
        "subtract" => B::Subtract,
        "multiply" => B::Multiply,
        "divide" => B::Divide,
        "remainder" => B::Remainder,
        "shift_left" => B::ShiftLeft,
        "shift_right" => B::ShiftRight,
        "and" => B::BitAnd,
        "or" => B::BitOr,
        "xor" => B::BitXor,
        "equal" => B::Equal,
        "unequal" => B::NotEqual,
        "less" => B::Less,
        "less_equal" => B::LessEqual,
        "greater" => B::Greater,
        "greater_equal" => B::GreaterEqual,
        _ => return Err(format!("no such operator: {word}")),
    })
}

fn policy(way: &str) -> Result<ConversionPolicy, Error> {
    use ConversionPolicy as P;
    Ok(match way {
        "exact" => P::Exact,
        "checked" => P::Checked,
        "wrapping" => P::Wrapping,
        "saturating" => P::Saturating,
        "trunc" => P::Trunc,
        "round" => P::Round,
        "floor" => P::Floor,
        "ceil" => P::Ceil,
        _ => return Err(format!("no such way to convert: {way}")),
    })
}

struct Reader<'a> {
    declared: &'a Declared,
    functions: HashMap<&'a str, &'a Lines<'a>>,
}

/// Why steps do not make a program.
#[derive(Debug)]
pub enum Refusal {
    /// There are more of them than the limits allow.
    TooMuch(String),
    Wrong(String),
}

impl From<Error> for Refusal {
    fn from(why: Error) -> Self {
        Self::Wrong(why)
    }
}

/// Read the steps of a program, verify them and link them. Only a test needs limits this high.
pub fn read(text: &str, declared: &Declared) -> Result<VerifiedProgram, Error> {
    let most = 10_000_000;
    let limits = SsaLimits::new(
        most,
        most,
        most,
        most,
        most,
        most,
        most,
        most * 10,
        most,
        64,
    );
    let limits = limits.map_err(|limit| format!("{limit:?}"))?;
    let admission = AdmissionLimits::new(100_000_000, 10_000_000, 256).unwrap();
    let read = read_within(text, declared, limits, admission);
    read.map_err(|(Refusal::TooMuch(why) | Refusal::Wrong(why))| why)
}

/// The same within these limits.
pub fn read_within(
    text: &str,
    declared: &Declared,
    limits: SsaLimits,
    admission: AdmissionLimits,
) -> Result<VerifiedProgram, Refusal> {
    let lines = lines(text, declared)?;
    let functions = lines.iter().map(|function| (function.name, function));
    let functions = functions.collect();
    let reader = Reader {
        declared,
        functions,
    };
    let functions = lines.iter().map(|function| {
        let made = reader.function(function);
        made.map_err(|why| format!("{}: {why}", function.name))
    });
    let functions = functions.collect::<Result<Vec<_>, _>>()?;
    let entry = declared.function("main::main")?;
    let link = |entry: &DigestDescriptor, functions| {
        link_foreign_program(
            entry.clone(),
            TARGET,
            declared.runtime.clone(),
            functions,
            declared.context.clone(),
            limits,
            &mut AdmissionBudget::new(admission),
        )
    };
    link(&entry, functions.clone()).map_err(|error| {
        // Each function is looked at before the calls. So the wrong one can be found alone.
        let mut named = std::iter::zip(&lines, functions);
        let wrong = named.find(|(_, function)| {
            let alone = link(&function.subject().clone(), vec![function.clone()]);
            alone.is_err_and(|alone| {
                std::mem::discriminant(&alone) == std::mem::discriminant(&error)
            })
        });
        let why = format!(
            "{}: {error:?}",
            wrong.map_or("the program", |(lines, _)| lines.name)
        );
        match error {
            LoweringError::Verification(VerificationError::Incomplete(_))
            | LoweringError::Admission(AdmissionError::Limit(_)) => Refusal::TooMuch(why),
            _ => Refusal::Wrong(why),
        }
    })
}

impl Reader<'_> {
    fn function(&self, lines: &Lines) -> Result<Function, Error> {
        let owner = self.declared.function(lines.name)?;
        let result = lines.gives.clone().ok_or("no result")?;
        let types = lines
            .takes
            .iter()
            .map(|(_, _, ty)| SsaType::Language(ty.clone()));
        let signature = FunctionSignature::new(types, SsaType::Language(result));
        let signature = signature.with_parameter_metadata(
            lines.takes.iter().map(|(mode, ..)| *mode),
            lines.takes.iter().map(|(_, kind, _)| *kind),
        );
        // Values and blocks get their numbers in the order in which they stand here.
        let mut values = HashMap::new();
        let mut blocks = HashMap::new();
        for (index, block) in lines.blocks.iter().enumerate() {
            blocks.insert(block.name, BlockId::new(index as u32));
            let steps = block.steps.iter().flat_map(|step| &step.values);
            for value in block.inputs.iter().chain(steps) {
                let id = ValueId::new(values.len() as u32);
                if values.insert(value.name, id).is_some() {
                    return Err(format!("the value {} is made twice", value.name));
                }
            }
        }
        let value = |name: &str| {
            let found = values.get(name).copied();
            found.ok_or_else(|| format!("no value {name}"))
        };
        let given = lines.takes.iter();
        let lent = given
            .filter(|(mode, ..)| *mode == ParameterMode::Inout)
            .count();
        let mut edges = 0;
        let mut subjects = Vec::new();
        let mut made = Vec::new();
        for (index, block) in lines.blocks.iter().enumerate() {
            let result = |made: &Value| {
                Ok::<_, Error>(ResultDef::new(
                    value(made.name)?,
                    made.ty.clone(),
                    made.owned,
                ))
            };
            let inputs = block.inputs.iter().map(result);
            let inputs = inputs.collect::<Result<Vec<_>, Error>>()?;
            let mut steps = Vec::new();
            let mut calls = false;
            for step in &block.steps {
                let subject = NodeSubject::new(owner.clone(), subjects.len() as u32);
                subjects.push(subject.clone());
                let (operation, outcome) = self.step(step, &value)?;
                calls = matches!(outcome, Some(SsaType::CheckedCall { .. }));
                let mut results = step
                    .values
                    .iter()
                    .map(result)
                    .collect::<Result<Vec<_>, _>>()?;
                if let Some(outcome) = outcome {
                    // Owned values in the outcome make it owned.
                    let owned = match &operation {
                        Operation::Checked {
                            arguments,
                            argument_modes,
                            ..
                        } => {
                            let lent = argument_modes
                                .iter()
                                .map(|mode| *mode == ParameterMode::Inout);
                            let mut lent = arguments.iter().zip(lent).filter(|(_, lent)| *lent);
                            lent.any(|(argument, _)| self.is_owned(lines, &values, *argument))
                        }
                        _ => false,
                    };
                    let own = &step.values[0];
                    let owned = if owned { Ownership::Affine } else { own.owned };
                    results = vec![ResultDef::new(value(own.name)?, outcome, owned)];
                }
                steps.push(Instruction::new(results, operation, Some(subject), None));
            }
            let mut edge = |words: &[&str], tried: Option<ValueId>| {
                let (target, arguments) = words.split_first().ok_or("no block")?;
                let target = blocks.get(target).ok_or("no such block")?;
                let mut index = 0;
                let arguments = arguments.iter().map(|word| {
                    let part = index;
                    index += u32::from(matches!(*word, "ok" | "bad"));
                    Ok(match (*word, tried) {
                        ("ok", Some(outcome)) if calls => EdgeArgument::CheckedSuccessAt {
                            outcome,
                            index: part,
                        },
                        ("bad", Some(outcome)) if calls => EdgeArgument::CheckedPanicAt {
                            outcome,
                            index: part,
                        },
                        ("ok", Some(outcome)) => EdgeArgument::CheckedSuccess(outcome),
                        ("bad", Some(outcome)) => EdgeArgument::CheckedPanic(outcome),
                        _ => EdgeArgument::Value(value(word)?),
                    })
                });
                let arguments = arguments.collect::<Result<Vec<_>, Error>>()?;
                edges += 1;
                Ok::<_, Error>(Edge::new(EdgeId::new(edges - 1), *target, arguments))
            };
            let ways: Vec<&[&str]> = block.end.split(|word| *word == "/").collect();
            let end = match (block.end.first().copied().unwrap_or(""), ways.as_slice()) {
                ("return", [words]) if words.len() == 2 + lent => {
                    let result = value(words[1])?;
                    let inout = words[2..].iter().map(|word| value(word));
                    match lent {
                        0 => Terminator::Return(result),
                        _ => Terminator::ReturnWithInout {
                            result,
                            inout: inout.collect::<Result<_, _>>()?,
                        },
                    }
                }
                ("raise", [words]) if words.len() == 2 + lent => {
                    let info = value(words[1])?;
                    let back = words[2..].iter().enumerate();
                    let (empty, inout): (Vec<_>, Vec<_>) =
                        back.partition(|(_, word)| **word == "-");
                    let inout = inout.iter().map(|(_, word)| value(word));
                    match lent {
                        0 => Terminator::Panic(info),
                        _ => Terminator::PanicWithInout {
                            info,
                            inout: inout.collect::<Result<_, _>>()?,
                            empty: empty.iter().map(|(place, _)| *place as u32).collect(),
                        },
                    }
                }
                ("jump", [words]) => Terminator::Jump(edge(&words[1..], None)?),
                ("branch", [yes, no]) if yes.len() > 2 => Terminator::Branch {
                    condition: value(yes[1])?,
                    then_edge: edge(&yes[2..], None)?,
                    else_edge: edge(no, None)?,
                },
                ("try", [good, bad]) if good.len() > 2 => {
                    let outcome = value(good[1])?;
                    Terminator::CheckedSwitch {
                        outcome,
                        success: edge(&good[2..], Some(outcome))?,
                        panic: edge(bad, Some(outcome))?,
                    }
                }
                _ => return Err(format!("block {} ends with {:?}", block.name, block.end)),
            };
            made.push(Block::new(BlockId::new(index as u32), inputs, steps, end));
        }
        let function = Function::new(owner, signature, lines.does.iter().copied());
        Ok(function.source_subjects_unverified(subjects).blocks(made))
    }

    fn is_owned(&self, lines: &Lines, values: &HashMap<&str, ValueId>, wanted: ValueId) -> bool {
        let blocks = lines.blocks.iter();
        let made = blocks.flat_map(|block| {
            let steps = block.steps.iter().flat_map(|step| &step.values);
            block.inputs.iter().chain(steps)
        });
        let mut found = made.filter(|value| values[value.name] == wanted);
        found.any(|value| value.owned == Ownership::Affine)
    }

    /// The operation of a step. One that can fail also has the type of its outcome.
    fn step(
        &self,
        step: &Step,
        value: &impl Fn(&str) -> Result<ValueId, Error>,
    ) -> Result<(Operation, Option<SsaType>), Error> {
        let (name, rest) = step.words.split_first().ok_or("a step has a name")?;
        let values = |words: &[&str]| {
            let values = words.iter().map(|word| value(word));
            values.collect::<Result<Box<[_]>, Error>>()
        };
        match (*name, rest) {
            ("drop", [owned]) => {
                return Ok((
                    Operation::Drop {
                        value: value(owned)?,
                    },
                    None,
                ));
            }
            ("back", [token]) => {
                return Ok((
                    Operation::EndAccess {
                        token: value(token)?,
                    },
                    None,
                ));
            }
            ("commit", [ordinal, changed]) => {
                let (ordinal, value) = (number(ordinal)?, value(changed)?);
                return Ok((Operation::CommitEntryInout { ordinal, value }, None));
            }
            ("unpack", [whole]) => {
                let paths = step.values.iter().map(|part| pattern_path(&part.path));
                let paths = paths.collect::<Result<_, _>>()?;
                return Ok((
                    Operation::UnpackPattern {
                        value: value(whole)?,
                        paths,
                    },
                    None,
                ));
            }
            _ => {}
        }
        let made = step
            .values
            .first()
            .ok_or_else(|| format!("{name} gives nothing"))?;
        let ty = &made.ty;
        let pure = |operation, words: &[&str]| {
            let operation = Operation::Pure {
                operation,
                arguments: values(words)?,
                result_type: ty.clone(),
            };
            Ok::<_, Error>((operation, None))
        };
        let checked = |operation, words: &[&str]| {
            let operation = Operation::Checked {
                operation,
                arguments: values(words)?,
                argument_modes: Box::new([]),
                access_tokens: Box::new([]),
                result_type: ty.clone(),
                result_ownership: made.owned,
            };
            Ok::<_, Error>((operation, Some(SsaType::Checked(Box::new(ty.clone())))))
        };
        let allocates = |operation, words: &[&str]| {
            let operation = Operation::Allocate {
                operation,
                arguments: values(words)?,
                result_type: ty.clone(),
            };
            Ok::<_, Error>((operation, None))
        };
        let query = |operation, words: &[&str]| {
            let target = TARGET;
            pure(PureOperation::TextQuery { operation, target }, words)
        };
        let fixed = |constant| Ok((Operation::Constant(constant), None));
        match (*name, rest) {
            ("number", [digits]) => fixed(constant(digits, ty)?),
            ("fraction", words) => fixed(fraction(words, ty)?),
            ("truth", [word]) => fixed(Constant::Bool(*word == "1")),
            ("unit", []) => fixed(Constant::Unit),
            ("text", [literal]) => fixed(Constant::Text(message(literal)?)),
            ("nothing", []) => pure(PureOperation::MatchFailure, &[]),
            ("copy", [from]) => Ok((
                Operation::Copy {
                    value: value(from)?,
                },
                None,
            )),
            ("function", [name]) => {
                let SsaType::Language(signature) = ty else {
                    return Err("a function has a type".into());
                };
                fixed(Constant::Function {
                    definition: self.declared.function(name)?,
                    signature: signature.clone(),
                    target: TARGET,
                })
            }
            ("view", [from]) => {
                let SsaType::Language(signature) = ty.clone() else {
                    return Err("a function has a type".into());
                };
                pure(PureOperation::FunctionView { signature }, &[from])
            }
            ("binary", [operator, rest @ ..]) => {
                pure(PureOperation::Binary(binary(operator)?), rest)
            }
            ("try_binary", [operator, rest @ ..]) => {
                checked(CheckedOperation::Binary(binary(operator)?), rest)
            }
            ("not", rest) => pure(PureOperation::Unary(UnaryOperator::LogicalNot), rest),
            ("flip", rest) => pure(PureOperation::Unary(UnaryOperator::BitwiseNot), rest),
            ("negate", rest) => pure(PureOperation::Unary(UnaryOperator::Negate), rest),
            ("try_negate", rest) => checked(CheckedOperation::Unary(UnaryOperator::Negate), rest),
            ("next", rest) => pure(PureOperation::Next, rest),
            ("tuple", rest) => pure(PureOperation::Tuple, rest),
            ("array", rest) => pure(PureOperation::Array, rest),
            ("repeat", [seed, length]) => {
                let length = number(length)?;
                pure(PureOperation::ArrayRepeat { length }, &[seed])
            }
            ("record", rest) => {
                let field_ordinals = (0..rest.len() as u32).collect();
                let definition = self.declared.nominal(ty)?;
                let made = PureOperation::ConstructRecord {
                    definition,
                    field_ordinals,
                };
                pure(made, rest)
            }
            ("case", [place, rest @ ..]) => {
                let variant_ordinal = number(place)?;
                let definition = self.declared.nominal(ty)?;
                let made = PureOperation::ConstructVariant {
                    definition,
                    variant_ordinal,
                };
                pure(made, rest)
            }
            ("field", [whole, place]) => {
                let field_ordinal = number(place)?;
                pure(PureOperation::ProjectField { field_ordinal }, &[whole])
            }
            ("part", [whole, rest @ ..]) => {
                let path = pattern_path(rest)?;
                pure(PureOperation::PatternProject { path }, &[whole])
            }
            ("borrow", [whole, token, rest @ ..]) => {
                let path = pattern_path(rest)?;
                pure(PureOperation::PatternBorrow { path }, &[whole, token])
            }
            ("test", [whole, rest @ ..]) => {
                let pattern = self.declared.pattern(&mut rest.iter().copied())?;
                pure(PureOperation::PatternTest { pattern }, &[whole])
            }
            ("lend" | "change", [root]) => {
                let mode = match *name {
                    "lend" => AccessMode::Read,
                    _ => AccessMode::Inout,
                };
                let root = value(root)?;
                Ok((Operation::BeginAccess { root, mode }, None))
            }
            ("box", rest) => allocates(AllocationOperation::Box, rest),
            ("try_box", rest) => allocates(AllocationOperation::TryBox, rest),
            ("clone", rest) => allocates(AllocationOperation::TextClone, rest),
            ("try_clone", rest) => allocates(AllocationOperation::TryTextClone, rest),
            ("concat", rest) => allocates(AllocationOperation::TextConcat, rest),
            ("try_concat", rest) => allocates(AllocationOperation::TryTextConcat, rest),
            ("from_char", rest) => allocates(AllocationOperation::TextFromChar, rest),
            ("slice", rest) => allocates(AllocationOperation::TextSlice, rest),
            ("unbox", rest) => pure(PureOperation::Unbox, rest),
            ("contents", rest) => pure(PureOperation::Contents, rest),
            ("bytes", rest) => query(TextQuery::ByteLen, rest),
            ("scalars", rest) => query(TextQuery::ScalarCount, rest),
            ("scalar_at", rest) => {
                let definition = self.declared.nominal(ty)?;
                query(TextQuery::ScalarAt { definition }, rest)
            }
            ("try_index", rest) => checked(CheckedOperation::Bounds, rest),
            ("try_update", rest) => checked(CheckedOperation::ArrayUpdate, rest),
            ("try_in", [whole, rest @ ..]) => {
                let (path, rest) = place_path(rest)?;
                let words: Vec<_> = std::iter::once(*whole)
                    .chain(rest.iter().copied())
                    .collect();
                checked(CheckedOperation::PlaceBounds { path }, &words)
            }
            ("try_place", [whole, rest @ ..]) => {
                let (path, rest) = place_path(rest)?;
                let words: Vec<_> = std::iter::once(*whole)
                    .chain(rest.iter().copied())
                    .collect();
                checked(CheckedOperation::PlaceUpdate { path }, &words)
            }
            ("try_assert", rest) => checked(CheckedOperation::Assert, rest),
            ("try_clause", [test, phase, ordinal]) => {
                let ordinal = number(ordinal)?;
                let phase = match *phase {
                    "0" => ContractPhase::Requires,
                    _ => ContractPhase::Ensures,
                };
                checked(CheckedOperation::Contract { phase, ordinal }, &[test])
            }
            ("convert" | "try_convert", [source, way, from]) => {
                // A checked one gives an Option of the number.
                let (target, option_definition) = match ty {
                    SsaType::Language(CanonicalType::Primitive(target)) => (*target, None),
                    SsaType::Language(CanonicalType::Nominal { arguments, .. }) => {
                        let [CanonicalType::Primitive(target)] = **arguments else {
                            return Err("a conversion gives a plain type".into());
                        };
                        (target, Some(self.declared.nominal(ty)?))
                    }
                    _ => return Err("a conversion gives a plain type".into()),
                };
                let conversion = NumericConversion {
                    source: PrimitiveType::parse(source).ok_or("no such type")?,
                    target,
                    policy: policy(way)?,
                    option_definition,
                };
                match *name {
                    "convert" => pure(PureOperation::Convert(conversion), &[from]),
                    _ => checked(CheckedOperation::Convert(conversion), &[from]),
                }
            }
            ("panic", [text]) => {
                let (payload, message) = (None, Some(value(text)?));
                Ok((Operation::MakePanic { payload, message }, None))
            }
            ("call" | "try_call" | "call_by" | "try_call_by", rest) => self.call(step, rest, value),
            _ => Err(format!("no such step: {}", step.words.join(" "))),
        }
    }

    fn call(
        &self,
        step: &Step,
        words: &[&str],
        value: &impl Fn(&str) -> Result<ValueId, Error>,
    ) -> Result<(Operation, Option<SsaType>), Error> {
        // The first word is the function: its name, or the value that is called.
        let (called, words) = words.split_first().ok_or("a call has a function")?;
        let by_name = !step.words[0].ends_with("_by");
        let mut arguments = Vec::new();
        let mut access_tokens = Vec::new();
        let mut argument_modes = Vec::new();
        let (signature, callee) = if by_name {
            let function = self.functions.get(called);
            let function = function.ok_or_else(|| format!("no steps for {called}"))?;
            let takes = function
                .takes
                .iter()
                .map(|(mode, _, ty)| (*mode, ty.clone()));
            let mut effects = function.does.clone();
            effects.sort();
            let callee = Some(self.declared.function(called)?);
            (
                (takes.collect::<Vec<_>>(), effects.into_boxed_slice()),
                callee,
            )
        } else {
            let (parameters, effects) = match &step.called {
                Some(CanonicalType::Function {
                    parameters,
                    effects,
                    ..
                }) => (parameters, effects),
                other => return Err(format!("{called} is no function but {other:?}")),
            };
            arguments.push(value(called)?);
            access_tokens.push(None);
            argument_modes.push(ParameterMode::Read);
            let takes = parameters.iter().map(|parameter| {
                let mode = match parameter.mode {
                    anvl_type::ParameterMode::Read => ParameterMode::Read,
                    anvl_type::ParameterMode::Write => ParameterMode::Inout,
                    anvl_type::ParameterMode::Take => ParameterMode::Take,
                };
                (mode, parameter.ty.clone())
            });
            ((takes.collect(), effects.clone()), None)
        };
        let (takes, effects) = signature;
        // `VALUE@TOKEN` is an argument that the function changes.
        for word in words {
            let (argument, token) = match word.split_once('@') {
                Some((argument, token)) => (argument, Some(value(token)?)),
                None => (*word, None),
            };
            arguments.push(value(argument)?);
            access_tokens.push(token);
        }
        argument_modes.extend(takes.iter().map(|(mode, _)| *mode));
        let (arguments, access_tokens) = (arguments.into(), access_tokens.into());
        let argument_modes = argument_modes.into();
        let made = &step.values[0];
        let result_type = made.ty.clone();
        if !step.words[0].starts_with("try") {
            let operation = match (callee, step.called.clone()) {
                (Some(callee), _) => Operation::Call {
                    callee,
                    arguments,
                    argument_modes,
                    access_tokens,
                    result_type,
                    effects,
                },
                (None, signature) => Operation::IndirectCall {
                    signature: signature.ok_or("a call has a function")?,
                    arguments,
                    argument_modes,
                    access_tokens,
                    result_type,
                    effects,
                },
            };
            return Ok((operation, None));
        }
        let lent = takes
            .iter()
            .filter(|(mode, _)| *mode == ParameterMode::Inout);
        let outcome = SsaType::CheckedCall {
            result: Box::new(result_type.clone()),
            inout: lent.map(|(_, ty)| SsaType::Language(ty.clone())).collect(),
        };
        let operation = match (callee, step.called.clone()) {
            (Some(callee), _) => CheckedOperation::Call { callee, effects },
            (None, signature) => CheckedOperation::IndirectCall {
                signature: signature.ok_or("a call has a function")?,
                effects,
            },
        };
        let operation = Operation::Checked {
            operation,
            arguments,
            argument_modes,
            access_tokens,
            result_type,
            result_ownership: made.owned,
        };
        Ok((operation, Some(outcome)))
    }
}

/// What a program without parameters gets, with the limits of `anvl run`.
pub fn no_input() -> MachineInput {
    let limits = MachineLimits::development();
    let input = MachineInput::new([], [], [], limits).unwrap();
    input.with_sufficient_resources()
}

/// A result without the identities of its types: a case is `#`, its number and what it holds.
pub fn shown(outcome: &Outcome) -> String {
    match outcome {
        Outcome::Return(value) => plain(value),
        Outcome::Panic(info) => format!("panicked: {:?}", info.payload()),
        other => format!("{other:?}"),
    }
}

fn plain(value: &RuntimeValue) -> String {
    use RuntimeValue as V;
    let list = |values: &[V]| values.iter().map(plain).collect::<Vec<_>>().join(", ");
    match value {
        V::Unit => "()".into(),
        V::Bool(value) => value.to_string(),
        V::Signed { value, .. } => value.to_string(),
        V::Unsigned { value, .. } => value.to_string(),
        V::Float32(bits) => format!("{:?}", f32::from_bits(*bits)),
        V::Float64(bits) => format!("{:?}", f64::from_bits(*bits)),
        V::Character(value) => format!("{value:?}"),
        V::Text(value) => format!("{value:?}"),
        V::Tuple(values) => format!("({})", list(values)),
        V::Array(values) => format!("[{}]", list(values)),
        V::Record { fields, .. } => format!("{{{}}}", list(fields)),
        V::Variant {
            variant_ordinal,
            payload,
            ..
        } => {
            let payload = payload
                .as_deref()
                .map(|value| format!("({})", plain(value)));
            format!("#{variant_ordinal}{}", payload.unwrap_or_default())
        }
        V::LogicalBox { value, .. } => format!("box {}", plain(value)),
        V::Function { .. } => "a function".into(),
    }
}
