//! Say in plain words what the type checker found and how to fix it.
mod plain;
pub(crate) mod syntax;
use anvl_resolve::{DeclarationKind, ResolvedModule};
use anvl_spec::TokenKind;
use anvl_syntax::{LeafKind, SyntaxToken};
use anvl_type::{
    CanonicalType, ParameterMode, PrimitiveType, TypeDiagnostic, TypeMistake as M, UnknownName,
};

pub(crate) struct Explained<'a> {
    pub issue: &'a TypeDiagnostic,
    /// The source name of a declared or built-in type.
    pub named: &'a dyn Fn(&str) -> Option<String>,
    /// The file with the error, without its blanks and comments.
    pub tokens: &'a [SyntaxToken],
    /// `--std` adds the library to this file only.
    pub main_file: bool,
    pub modules: &'a [ResolvedModule],
}

impl Explained<'_> {
    /// `None` leaves the general message of the diagnostic's code.
    pub fn message(&self) -> Option<String> {
        let issue = self.issue;
        if let Some(mistake) = issue.mistake() {
            return self.mistake(mistake);
        }
        if let Some(reason) = issue.reason() {
            return self.reason(reason);
        }
        if let Some(conflict) = issue.access_conflict() {
            // Both places start at one variable. Show only that, because a field
            // inside a pattern may have no name.
            let place = conflict.prior_place();
            let root = place.trim_start_matches("unbox(");
            let name = root.split(['.', '[', ')']).next()?;
            if conflict.prior_mode() != "read" {
                return Some(format!(
                    "`{name}` is already passed as `inout` here, so nothing else can use it yet."
                ));
            }
            let (start, _) = range(conflict.prior_expression())?;
            let read = self.position(start);
            let matched = self.kind(read.checked_sub(1)?) == Some(TokenKind::KwMatch);
            let advice = if matched {
                let taken = if root.len() < place.len() {
                    format!("unbox(take {name})")
                } else {
                    format!("take {name}")
                };
                format!(" Write `match {taken}`, and give `{name}` a new value in each branch.")
            } else {
                String::new()
            };
            return Some(format!(
                "`{name}` is still being read here, so it cannot be changed, taken or passed as `inout` yet.{advice}"
            ));
        }
        let found = || self.found();
        Some(match issue.code() {
            "T3001" => match (self.expected(), self.actual()) {
                (Some(expected), Some(actual)) if actual == "unit" && self.at_block() => {
                    format!("Expected `{expected}`, but this block ends without a value.")
                }
                (Some(_), Some(actual)) if self.is_alias(&actual) => self.alias(&actual),
                (Some(expected), Some(actual)) => {
                    format!("Expected `{expected}`, found `{actual}`.")
                }
                (Some(expected), None) if issue.actual().is_none() => {
                    format!("Expected `{expected}` here.")
                }
                _ => return None,
            },
            "T3002" => {
                let (expected, number) = (self.expected()?, found()?);
                if is_number(issue.expected()) {
                    format!("`{number}` does not fit in `{expected}`.")
                } else {
                    format!("Expected `{expected}`, found the number `{number}`.")
                }
            }
            "T3003" => self.conversion()?,
            "T3004" => "Nothing here says which type this is. Write it down, as in `let x: Option<i64> = ...;`.".into(),
            "O4001" => format!(
                "`{}` may have been moved already, so it has no value to use here.",
                found()?
            ),
            "O4002" | "O4006" => {
                let place = found()?;
                let copy = format!("copy it (`text::clone({place})` for a text)");
                if self.in_unbox() {
                    format!(
                        "`unbox({place})` only reads what the box holds. Write `unbox(take {place})` to take it out, or copy it (`text::clone(unbox({place}))` for a text)."
                    )
                } else if place.contains('[') {
                    format!("`{place}` cannot be moved out of its array. You can {copy}.")
                } else if place.contains('.') {
                    format!(
                        "`{place}` cannot be moved out on its own. You can {copy}, or take the whole record apart with `match take`."
                    )
                } else {
                    format!("`{place}` owns its value. Write `take {place}` to move it, or {copy}.")
                }
            }
            "O4003" => format!(
                "`{}` is only lent for reading here, so it cannot be changed. Lend it as `inout`, or copy it into a `var`.",
                variable(&found()?)?
            ),
            "O4005" => {
                let place = found()?;
                let name = variable(&place)?;
                if self.in_unbox() {
                    format!(
                        "`{name}` is only lent here, so what it holds has to stay in the box. Copy it (`text::clone(unbox({place}))` for a text), or ask for `{name}` with `take`."
                    )
                } else {
                    format!(
                        "`{name}` is only lent here, so it cannot be moved, kept or returned. Copy it, or ask for it with `take`."
                    )
                }
            }
            "O4007" => {
                let place = found()?;
                match variable(&place) {
                    Some(name) => format!(
                        "`{name}` cannot be changed, because it is not a `var`. Declare it as one, or put its value into one."
                    ),
                    None if place.starts_with("inout unbox(") => {
                        "What a box holds can only be read in place. Take it out with `unbox(take ...)`, change it, and put it back in a new box."
                            .into()
                    }
                    None => "Only a `var` can be changed, and this is just a value.".into(),
                }
            }
            "T3020" => format!(
                "This match does not handle every possible value. Missing case: {}",
                issue.pattern_witness()?
            ),
            _ => return None,
        })
    }

    fn reason(&self, reason: &str) -> Option<String> {
        let effects = || {
            let excess = self.issue.effect_excess()?;
            let effects = list(excess.iter().map(|effect| effect.as_str()));
            Some((effects, if excess.len() == 1 { "is" } else { "are" }))
        };
        Some(match reason {
            "declared_upper_bound" => {
                let (effects, are) = effects()?;
                format!(
                    "This needs {effects}, which {are} missing from the function's `!{{...}}`."
                )
            }
            "function_effect_inclusion" => {
                let (effects, _) = effects()?;
                format!(
                    "This function needs {effects}, which the function type expected here does not allow."
                )
            }
            "missing_public_clause" => {
                "A `pub` function lists what it can do. Write `!{}` before its body if that is nothing."
                    .into()
            }
            "unknown_effect" => format!(
                "`{}` is not an effect. The effects are `alloc`, `io` and `panic`.",
                self.found()?
            ),
            "duplicate_effect" => format!("`{}` is listed twice.", self.found()?),
            "alias_cycle" => "Type alias cycle has no finite expansion.".into(),
            "open_type" => {
                "Only a variable can leave its type open. Write the type here.".into()
            }
            "use_trunc_from_round_from_floor_from_or_ceil_from" => {
                "float-to-integer conversion requires trunc_from, round_from, floor_from, or ceil_from".into()
            }
            "unsupported_numeric_conversion" => {
                let (from, to) = (self.actual()?, self.expected()?);
                if to == "char" && is_number(self.issue.actual()) && !from.starts_with('f') {
                    "Not every number is a character. `char::checked_from(...)` gives an `Option<char>`."
                        .into()
                } else {
                    format!("`{from}` cannot be converted to `{to}`.")
                }
            }
            "private_field" => "This field is private to the file that declares its struct.".into(),
            "private_field_build" => {
                "This struct has a private field, so only the file that declares it can build one."
                    .into()
            }
            "private_field_rest" => {
                "This struct has a private field. End the pattern with `..` to skip it.".into()
            }
            "type_parts" => crate::pipeline::TYPE_TOO_LARGE.into(),
            "type_depth" => {
                "A type here has too many levels inside each other. A type that holds another one, as in `Option<T>`, adds one. A struct in between starts again.".into()
            }
            "range_of_integers" => {
                "A `for` loop counts, so both ends of its range must be integers.".into()
            }
            "branch_value" => {
                "A branch hands its value on, so it cannot end by only reading an owned value. Read it inside each branch, or move a whole variable with `take`.".into()
            }
            "inout_not_given_back" => {
                "An `inout` value was taken and has no new value here. Assign it one before this function returns.".into()
            }
            _ => return None,
        })
    }

    fn mistake(&self, mistake: &M) -> Option<String> {
        let actual = || self.actual();
        Some(match mistake {
            M::NoName(name) => self.no_name(name),
            M::NoField(name) => {
                let ty = actual()?;
                if self.is_called() {
                    return Some(format!(
                        "`{ty}` has no field `{}`, and ANVL has no methods. Call a function with the value instead.",
                        name.name
                    ));
                }
                format!("`{ty}` has no field {}", guess(name))
            }
            // A pattern with braces for a case that has none.
            M::NoCase(name) if name.near.as_ref() == Some(&name.name) => {
                self.mistake(&M::CaseHasNoFields)?
            }
            M::NoCase(name) => format!("`{}` has no case {}", actual()?, guess(name)),
            M::MissingFields { fields, pattern } => {
                let fields = list(fields.iter().map(|field| &**field));
                let skip = if *pattern {
                    " End the pattern with `..` to skip the rest."
                } else {
                    ""
                };
                format!("`{}` also has {fields}.{skip}", actual()?)
            }
            M::FieldTwice(field) => format!("`{field}` is given twice."),
            M::ArgumentCount { wanted, given } => format!(
                "The function takes {}, and this call gives {}.",
                count(*wanted, "argument"),
                count(*given, "argument")
            ),
            M::CaseValues { wanted, given } => format!(
                "This case holds {}, and {} given here.",
                count(*wanted, "value"),
                match given {
                    0 => "none is".into(),
                    1 => "1 is".into(),
                    _ => format!("{given} are"),
                }
            ),
            M::CaseHasFields => {
                "This case has named fields. Write them in braces, as in `Shape::Box { width: 1 }`."
                    .into()
            }
            M::CaseHasNoFields => {
                "This case has no named fields. Write its values in parentheses, as in `Shape::Round(1)`, or nothing if it has none."
                    .into()
            }
            M::NeedsInout => {
                "The function may change this argument, so write `inout` in front of it.".into()
            }
            M::UnwantedInout => {
                "The function does not change this argument, so leave out `inout`.".into()
            }
            M::NotAFunction => format!("`{}` is not a function.", actual()?),
            M::NotAnArray => {
                let ty = actual()?;
                let hint = match &*ty {
                    "text" => " `text::scalar_at` gives one of its characters.",
                    _ => "",
                };
                format!("Only an array has numbered elements, and this is `{ty}`.{hint}")
            }
            M::NotAType => {
                let name = self.found()?;
                let last = name.rsplit("::").next().unwrap_or(&name);
                let what = match self.declared(last)? {
                    DeclarationKind::Fn => "function",
                    _ => "constant",
                };
                format!("`{name}` is a {what}, not a type.")
            }
            M::TypeCount { wanted, given } => format!(
                "`{}` takes {}, and {} given here.",
                self.found()?,
                count(*wanted, "type"),
                match given {
                    0 => "none is".into(),
                    1 => "1 is".into(),
                    _ => format!("{given} are"),
                }
            ),
            M::NoOperator(sign) => {
                let ty = actual()?;
                let hint = match (&**sign, &*ty) {
                    ("+", "text") => " Join texts with `text::concat`.",
                    _ => "",
                };
                format!("`{sign}` does not work on `{ty}`.{hint}")
            }
            M::CannotReturnEarly => {
                let (found, result) = (actual()?, self.expected()?);
                let family = found.split('<').next().unwrap_or_default();
                if !matches!(family, "Option" | "Result") {
                    format!("`?` needs an `Option` or a `Result`, and this is `{found}`.")
                } else if result.split('<').next() == Some(family) {
                    format!(
                        "`?` can return the error early, so this function must have the same error type. It gives `{result}`, and this is `{found}`."
                    )
                } else {
                    format!(
                        "`?` can return early, so this function must give `{family}<...>`, not `{result}`."
                    )
                }
            }
            M::Disagree => {
                let gives = |ty: String| match &*ty {
                    "unit" => "no value".into(),
                    _ => format!("`{ty}`"),
                };
                let (one, other) = (gives(self.expected()?), gives(actual()?));
                format!("One part here gives {one} and another gives {other}. They must agree.")
            }
        })
    }

    fn no_name(&self, unknown: &UnknownName) -> String {
        let name = &*unknown.name;
        let (front, last) = match name.rsplit_once("::") {
            Some((front, last)) => (Some(front), last),
            None => (None, name),
        };
        // The name exists here, but it is another kind of type than the one needed.
        let known = unknown.near.as_deref() == Some(name);
        match front {
            None if known && self.is_alias(name) => return self.alias(name),
            None if known => {
                return format!(
                    "`{name}` is a type without named fields, so it cannot be used like this."
                );
            }
            Some(front) if self.is_alias(front) => return self.alias(front),
            _ => {}
        }
        let this = self.issue.expression().rsplitn(3, ':').nth(2);
        let others = self.modules.iter().filter(|module| {
            let path = module.module_path();
            Some(path) != this && front.is_none_or(|front| front == path)
        });
        let mut owners = others
            .filter_map(|module| Some((module.module_path(), module.symbol(last)?.is_public())));
        if front.is_none() && self.main_file && crate::library::declares(name) {
            return format!("`{name}` is in ANVL's library. Add `--std` to use it.");
        }
        if let Some((path, public)) = owners.find(|(_, public)| *public || front.is_some()) {
            return if public {
                format!("`{last}` is in the module `{path}`. Import it with `use {path}::{last};`.")
            } else {
                format!("`{last}` is private to the module `{path}`.")
            };
        }
        match front {
            Some(front)
                if !unknown.known.is_empty()
                    || unknown.near.as_deref().is_some_and(|near| near != last) =>
            {
                let last = UnknownName {
                    name: last.into(),
                    ..unknown.clone()
                };
                format!("`{front}` has no {}", guess(&last))
            }
            Some(front) if self.is_type(front) && self.is_called() => format!(
                "`{front}` has no `{last}`. In ANVL a function does not belong to a type, so call it by its own name."
            ),
            Some(front) if self.is_type(front) => format!("`{front}` has no case `{last}`."),
            _ => match &unknown.near {
                Some(near) => format!("Nothing here is named `{name}`. Did you mean `{near}`?"),
                None => format!("Nothing here is named `{name}`."),
            },
        }
    }

    /// What the file with the error declares or imports by this name.
    fn declared(&self, name: &str) -> Option<DeclarationKind> {
        let this = self.issue.expression().rsplitn(3, ':').nth(2)?;
        let mut modules = self.modules.iter();
        let module = modules.find(|module| module.module_path() == this)?;
        if let Some(symbol) = module.symbol(name) {
            return Some(symbol.kind());
        }
        let target = module.binding(name)?.target_id();
        let mut symbols = self.modules.iter().flat_map(|module| module.symbols());
        Some(symbols.find(|symbol| symbol.id() == target)?.kind())
    }

    fn is_alias(&self, name: &str) -> bool {
        self.declared(name) == Some(DeclarationKind::Type)
    }

    /// MAT-002 asks for the declared name of a type to build or match its values.
    fn alias(&self, name: &str) -> String {
        let is_this = |position: usize| {
            self.kind(position) == Some(TokenKind::KwType)
                && self.tokens[position + 1].text() == name
        };
        // An imported alias has no declaration here, and one with parameters is longer.
        let target = (0..self.tokens.len())
            .find(|position| is_this(*position))
            .filter(|position| self.kind(position + 2) == Some(TokenKind::Assign))
            .filter(|position| self.kind(position + 3) == Some(TokenKind::Identifier))
            .filter(|position| self.kind(position + 4) != Some(TokenKind::PathSeparator))
            .map(|position| self.tokens[position + 3].text());
        match target {
            Some(target) => {
                format!("`{name}` is another name for `{target}`. Write `{target}` here.")
            }
            None => format!("`{name}` is another name for a type. Use the type's own name here."),
        }
    }

    fn is_type(&self, name: &str) -> bool {
        use DeclarationKind::{Enum, Struct, Type};
        let mut declared = self.modules.iter().filter_map(|module| module.symbol(name));
        declared.any(|symbol| matches!(symbol.kind(), Struct | Enum | Type))
    }

    fn conversion(&self) -> Option<String> {
        let (expected, actual) = (self.expected()?, self.actual()?);
        let unsigned = expected.starts_with('u');
        if let Some(number) = self.found().filter(|text| {
            let digits = text.strip_prefix('-');
            unsigned && digits.is_some_and(|text| text.starts_with(|c: char| c.is_ascii_digit()))
        }) {
            return Some(format!(
                "`{number}` does not fit in `{expected}`, which has no negative numbers."
            ));
        }
        if let Some(start) = self.plain_variable() {
            return Some(format!("Expected `{expected}`, found `{actual}`. {start}"));
        }
        let float = |name: &str| name.starts_with('f');
        let how = if float(&actual) && !float(&expected) {
            format!("`{expected}::trunc_from(...)` or another way of rounding")
        } else {
            format!("`{expected}(...)`")
        };
        Some(format!(
            "Expected `{expected}`, found `{actual}`. Convert it with {how}."
        ))
    }

    fn expected(&self) -> Option<String> {
        self.type_text(self.issue.expected()?)
    }

    fn actual(&self) -> Option<String> {
        self.type_text(self.issue.actual()?)
    }

    fn type_text(&self, ty: &CanonicalType) -> Option<String> {
        type_text(ty, self.named).filter(|text| text.len() <= 160)
    }

    /// The first token at an offset or after it.
    fn position(&self, offset: usize) -> usize {
        self.tokens
            .partition_point(|token| token.text_range().start < offset)
    }

    fn kind(&self, position: usize) -> Option<TokenKind> {
        match self.tokens.get(position)?.leaf_kind() {
            LeafKind::Token(kind) => Some(kind),
            _ => None,
        }
    }

    /// The code at fault, if it is short.
    fn found(&self) -> Option<String> {
        let (start, end) = range(self.issue.expression())?;
        let mut text = String::new();
        for token in self.tokens.get(self.position(start)..self.position(end))? {
            // Only a word needs a blank before another word or a literal.
            let word = |c: char| c.is_alphanumeric() || c == '_';
            let next = |c: char| word(c) || matches!(c, '"' | '\'');
            if text.ends_with(word) && token.text().starts_with(next) {
                text.push(' ');
            }
            text.push_str(token.text());
            if text.len() > 60 {
                return None;
            }
        }
        (!text.is_empty() && !text.contains('\n')).then_some(text)
    }

    /// The place stands alone in the brackets of `unbox`, so there is no `take`.
    fn in_unbox(&self) -> bool {
        range(self.issue.expression()).is_some_and(|(start, end)| {
            let (first, next) = (self.position(start), self.position(end));
            let is = |at: usize, text: &str| self.tokens.get(at).is_some_and(|t| t.text() == text);
            first >= 2 && is(first - 1, "(") && is(first - 2, "unbox") && is(next, ")")
        })
    }
    fn at_block(&self) -> bool {
        let start = range(self.issue.expression()).map(|(start, _)| self.position(start));
        start.and_then(|start| self.kind(start)) == Some(TokenKind::LeftBrace)
    }

    fn is_called(&self) -> bool {
        let end = range(self.issue.expression()).map(|(_, end)| self.position(end));
        end.and_then(|end| self.kind(end)) == Some(TokenKind::LeftParen)
    }
}

/// The part of a file that a label such as `main:10:20` marks.
fn range(label: &str) -> Option<(usize, usize)> {
    let mut parts = label.rsplitn(3, ':');
    let end = parts.next()?.parse().ok()?;
    Some((parts.next()?.parse().ok()?, end))
}

/// The variable that a place such as `inout a.b[0]` starts with.
fn variable(place: &str) -> Option<&str> {
    let place = place.strip_prefix("inout ").unwrap_or(place).trim_start();
    let end = place
        .find(|c: char| !(c.is_alphanumeric() || c == '_'))
        .unwrap_or(place.len());
    let (name, rest) = place.split_at(end);
    let starts = name.starts_with(|c: char| c.is_alphabetic() || c == '_');
    (starts && !rest.trim_start().starts_with(['(', ':', '{'])).then_some(name)
}

fn is_number(ty: Option<&CanonicalType>) -> bool {
    matches!(ty, Some(CanonicalType::Primitive(ty)) if !matches!(
        ty,
        PrimitiveType::Unit
            | PrimitiveType::Bool
            | PrimitiveType::Char
            | PrimitiveType::Text
            | PrimitiveType::Never
    ))
}

/// The end of a sentence about a name that its type or path does not have.
fn guess(unknown: &UnknownName) -> String {
    let name = &unknown.name;
    match &unknown.near {
        Some(near) => format!("`{name}`. Did you mean `{near}`?"),
        None if unknown.known.is_empty() => format!("`{name}`."),
        None => format!(
            "`{name}`. It has {}.",
            list(unknown.known.iter().map(|name| &**name))
        ),
    }
}

fn count(n: usize, what: &str) -> String {
    match n {
        0 => format!("no {what}s"),
        1 => format!("1 {what}"),
        _ => format!("{n} {what}s"),
    }
}

fn list<'a>(names: impl Iterator<Item = &'a str>) -> String {
    let names = names.map(|name| format!("`{name}`")).collect::<Vec<_>>();
    match names.split_last() {
        Some((only, [])) => only.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
        None => String::new(),
    }
}

/// A type as source code. `None` if a part of it has no name to show.
fn type_text(ty: &CanonicalType, named: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    let all = |types: &[CanonicalType]| {
        let texts = types.iter().map(|ty| type_text(ty, named));
        Some(texts.collect::<Option<Vec<_>>>()?.join(", "))
    };
    Some(match ty {
        CanonicalType::Primitive(ty) => ty.as_str().into(),
        CanonicalType::Tuple(parts) if parts.len() == 1 => format!("({},)", all(parts)?),
        CanonicalType::Tuple(parts) => format!("({})", all(parts)?),
        CanonicalType::Array { element, length } => {
            format!("[{}; {length}]", type_text(element, named)?)
        }
        CanonicalType::Nominal { symbol, arguments } if arguments.is_empty() => named(symbol)?,
        CanonicalType::Nominal { symbol, arguments } => {
            format!("{}<{}>", named(symbol)?, all(arguments)?)
        }
        CanonicalType::Function {
            parameters,
            result,
            effects,
        } => {
            let parameters = parameters.iter().map(|parameter| {
                let ty = type_text(&parameter.ty, named)?;
                Some(match parameter.mode {
                    ParameterMode::Read => ty,
                    ParameterMode::Write => format!("inout {ty}"),
                    ParameterMode::Take => format!("take {ty}"),
                })
            });
            let parameters = parameters.collect::<Option<Vec<_>>>()?.join(", ");
            let effects = effects.iter().map(|effect| effect.as_str());
            let effects = effects.collect::<Vec<_>>().join(", ");
            let result = type_text(result, named)?;
            format!("fn({parameters}) -> {result} !{{{effects}}}")
        }
        CanonicalType::Parameter { .. } if ty.is_open() => "_".into(),
        CanonicalType::Parameter { .. } => return None,
    })
}
