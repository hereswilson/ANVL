//! What exactly is wrong, for a code that covers several mistakes.
use super::*;

/// The types that go with a mistake are the diagnostic's own.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TypeMistake {
    /// Nothing that can be used here has this name. A path is given whole.
    NoName(UnknownName),
    /// The type found has no such field.
    NoField(UnknownName),
    /// The type found is an enum without such a case.
    NoCase(UnknownName),
    /// A new record, or a pattern for one, leaves these out.
    MissingFields {
        fields: Box<[Box<str>]>,
        pattern: bool,
    },
    FieldTwice(Box<str>),
    ArgumentCount {
        wanted: usize,
        given: usize,
    },
    /// A case of an enum has more or fewer values than are given.
    CaseValues {
        wanted: usize,
        given: usize,
    },
    /// A case with named fields is used like one with a list of values.
    CaseHasFields,
    /// A case is given named fields, and it has none.
    CaseHasNoFields,
    /// The parameter is `inout`, and the argument does not say so.
    NeedsInout,
    /// The argument says `inout`, and the parameter does not.
    UnwantedInout,
    NotAFunction,
    /// The operator with this sign does not take the type found.
    NoOperator(Box<str>),
    /// The type found has no elements to number.
    NotAnArray,
    /// A type is wanted here, and the name is one of a function or a constant.
    NotAType,
    /// A type with `<...>` takes another number of types.
    TypeCount {
        wanted: usize,
        given: usize,
    },
    /// `?` on the type found would return from a function that gives the type
    /// expected, which cannot hold what it returns.
    CannotReturnEarly,
    /// Two parts that give one value disagree, such as two branches. Neither
    /// type is the expected one.
    Disagree,
}

/// A name that was not found.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UnknownName {
    pub name: Box<str>,
    /// One that exists and is only a slip away. For a path, its last part. That
    /// is the same as in `name` if only the front is wrong.
    pub near: Option<Box<str>>,
    /// All that the name could have been, if no name is near and there are few.
    pub known: Box<[Box<str>]>,
}

impl TypeMistake {
    fn name_bytes(&self) -> usize {
        let all = |names: &[Box<str>]| names.iter().map(|name| name.len()).sum::<usize>();
        match self {
            Self::NoName(name) | Self::NoField(name) | Self::NoCase(name) => {
                let near = name.near.as_ref().map_or(0, |near| near.len());
                name.name.len() + near + all(&name.known)
            }
            Self::MissingFields { fields, .. } => all(fields),
            Self::FieldTwice(name) | Self::NoOperator(name) => name.len(),
            _ => 0,
        }
    }
}

impl TypeChecker {
    pub(super) fn emit_mistake(
        &mut self,
        code: &'static str,
        expression: &(impl ExpressionSubject + ?Sized),
        (expected, actual): (Option<CanonicalType>, Option<CanonicalType>),
        mistake: impl FnOnce(&mut Self) -> TypeMistake,
    ) {
        let index = self.diagnostics.len();
        self.emit(code, expression, expected, actual, true);
        if self.diagnostics.len() == index {
            return;
        }
        // Looking for a near name can use up the budget. The error stays first.
        let mistake = mistake(self);
        if self.charge_response_bytes(mistake.name_bytes()) {
            self.diagnostics[index].mistake = Some(mistake);
        }
    }

    /// Refuse a name in an expression.
    pub(super) fn emit_no_value(
        &mut self,
        expression: &(impl ExpressionSubject + ?Sized),
        name: &str,
        expected: Option<&CanonicalType>,
        environment: &SourceEnvironment,
    ) {
        self.emit_mistake("N2001", expression, (expected.cloned(), None), |checker| {
            let values = environment
                .values
                .keys()
                .chain(environment.functions.keys());
            let values = values.map(|name| name.as_ref());
            let mut unknown = match name.rsplit_once("::") {
                Some((front, last)) => {
                    let limits = PRELUDE_INTEGER_CONSTANTS.iter().map(|limit| limit.path);
                    let behind = |known: &'_ str| -> Option<Box<str>> {
                        Some(known.strip_prefix(front)?.strip_prefix("::")?.into())
                    };
                    let mut known = values.chain(limits).filter_map(behind).collect::<Vec<_>>();
                    if PrimitiveType::parse(front).is_some_and(PrimitiveType::is_numeric) {
                        known.extend(conversion::POLICIES.map(|(name, _)| name.into()));
                    }
                    let mut unknown =
                        checker.unknown_name(last, known.iter().map(|name| name.as_ref()));
                    let bare = environment.values.contains_key(last)
                        || environment.functions.contains_key(last);
                    if known.is_empty() && bare {
                        unknown.near = Some(last.into());
                    }
                    unknown
                }
                None => checker.unknown_name(name, values.filter(|known| !known.contains("::"))),
            };
            unknown.name = name.into();
            TypeMistake::NoName(unknown)
        });
    }

    /// Refuse a name in a type, or the one in front of a pattern.
    pub(super) fn emit_no_type(
        &mut self,
        expression: &(impl ExpressionSubject + ?Sized),
        name: &str,
        expected: Option<&CanonicalType>,
        module: &ResolvedModule,
        generics: &[Box<str>],
    ) {
        self.emit_mistake("N2001", expression, (expected.cloned(), None), |checker| {
            let declared = module.symbols().iter().filter(|symbol| {
                matches!(
                    symbol.kind(),
                    DeclarationKind::Struct | DeclarationKind::Enum | DeclarationKind::Type
                )
            });
            let names = PRIMITIVES
                .into_iter()
                .chain(PRELUDE_NOMINAL_TYPES.iter().map(|nominal| nominal.name))
                .chain(generics.iter().map(|name| name.as_ref()))
                .chain(declared.map(|symbol| symbol.name()))
                .chain(module.bindings().iter().map(|binding| binding.name()));
            let last = name.rsplit("::").next().unwrap_or(name);
            let mut unknown = checker.unknown_name(last, names);
            unknown.name = name.into();
            if let Some(usual) = usual_type(name) {
                unknown.near = Some(usual.into());
            }
            TypeMistake::NoName(unknown)
        });
    }

    pub(super) fn unknown_name<'a>(
        &mut self,
        name: &str,
        names: impl Iterator<Item = &'a str>,
    ) -> UnknownName {
        const LISTED: usize = 12;
        let mut known = names.collect::<Vec<_>>();
        let near = self.near_name(name, &known).map(Into::into);
        if near.is_some() || known.len() > LISTED {
            known.clear();
        }
        UnknownName {
            name: name.into(),
            near,
            known: known.into_iter().map(Into::into).collect(),
        }
    }

    fn near_name<'a>(&mut self, wrong: &str, names: &[&'a str]) -> Option<&'a str> {
        const LONGEST: usize = 40;
        let letters = wrong.chars().take(LONGEST + 1).collect::<Vec<_>>();
        if letters.len() > LONGEST || !self.charge_operations(names.len()) {
            return None;
        }
        let allowed = ((letters.len() + 1) / 3).min(3);
        let mut best = None;
        for name in names {
            let known = name.chars().take(LONGEST + allowed + 1).collect::<Vec<_>>();
            let same = name.eq_ignore_ascii_case(wrong);
            // One letter changed out of two is another name.
            let short = letters.len() < 3 && known.len() == letters.len();
            if !same && (short || known.len().abs_diff(letters.len()) > allowed) {
                continue;
            }
            if !self.charge_operations(known.len()) {
                return None;
            }
            let slips = if same { 0 } else { slips(&letters, &known) };
            if slips <= allowed && best.is_none_or(|best| (slips, *name) < best) {
                best = Some((slips, *name));
            }
        }
        best.map(|(_, name)| name)
    }
}

/// How many letters to add, drop, change or swap with the next one to get from
/// one name to the other.
fn slips(from: &[char], to: &[char]) -> usize {
    let mut row = (0..=to.len()).collect::<Vec<_>>();
    let mut before = row.clone();
    for i in 0..from.len() {
        let old = std::mem::replace(&mut row, vec![i + 1; to.len() + 1]);
        for j in 0..to.len() {
            let changed = old[j] + usize::from(from[i] != to[j]);
            row[j + 1] = changed.min(old[j + 1] + 1).min(row[j] + 1);
            if i > 0 && j > 0 && from[i] == to[j - 1] && from[i - 1] == to[j] {
                row[j + 1] = row[j + 1].min(before[j - 1] + 1);
            }
        }
        before = old;
    }
    row[to.len()]
}

/// The type that other languages call by this name.
fn usual_type(name: &str) -> Option<&'static str> {
    Some(match name {
        "String" | "string" | "str" => "text",
        "int" | "Int" | "integer" => "i64",
        "float" | "Float" | "double" => "f64",
        "boolean" | "Boolean" => "bool",
        "byte" => "u8",
        "void" => "unit",
        _ => return None,
    })
}

const PRIMITIVES: [&str; 18] = [
    "unit", "bool", "i8", "i16", "i32", "i64", "i128", "u8", "u16", "u32", "u64", "u128", "usize",
    "f32", "f64", "char", "text", "never",
];

#[cfg(test)]
mod tests {
    #[test]
    fn a_slip_is_a_letter_added_dropped_changed_or_swapped() {
        let slips = |from: &str, to: &str| {
            let letters = |name: &str| name.chars().collect::<Vec<_>>();
            super::slips(&letters(from), &letters(to))
        };
        for (from, to, expected) in [
            ("name", "name", 0),
            ("nmae", "name", 1),
            ("nam", "name", 1),
            ("names", "name", 1),
            ("nane", "name", 1),
            ("", "name", 4),
            ("kitten", "sitting", 3),
            ("ab", "ba", 1),
            // A swap and then another letter between the two is not one slip.
            ("ca", "abc", 3),
            ("größe", "grösse", 2),
        ] {
            assert_eq!(slips(from, to), expected, "{from} {to}");
            assert_eq!(slips(to, from), expected, "{to} {from}");
        }
    }
}
