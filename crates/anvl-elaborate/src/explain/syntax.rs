//! Say in plain words where the parser stopped, and what helps after a common slip.
use anvl_spec::{KEYWORDS, TokenKind as T};
use anvl_syntax::{Lexed, LexicalKind, ParseDiagnostic};

struct Token<'a> {
    kind: T,
    text: &'a str,
    start: usize,
}

struct Stop<'a> {
    source: &'a str,
    tokens: Vec<Token<'a>>,
    /// The token that does not fit.
    at: usize,
}

pub(crate) fn message(source: &str, lexed: &Lexed, issue: &ParseDiagnostic) -> String {
    let tokens = lexed.items().iter().filter_map(|item| match item.kind {
        LexicalKind::Token(kind) => Some(Token {
            kind,
            text: &source[item.span.start..item.span.end],
            start: item.span.start,
        }),
        _ => None,
    });
    let tokens = tokens.collect::<Vec<_>>();
    let at = tokens.partition_point(|token| token.start < issue.span.start);
    let stop = Stop { source, tokens, at };
    if stop.kind(0) == Some(T::Eof)
        && let Some(open) = stop.open().last()
    {
        return format!("The file ends, but {} is still open.", stop.bracket(open));
    }
    match issue.expected {
        Some(expected) => stop.expected(expected),
        None => stop
            .advice()
            .unwrap_or_else(|| format!("Did not expect {} here.", stop.found())),
    }
}

fn is_arithmetic(kind: T) -> bool {
    matches!(
        kind,
        T::Plus
            | T::Minus
            | T::Star
            | T::Slash
            | T::Percent
            | T::Ampersand
            | T::Pipe
            | T::Caret
            | T::ShiftLeft
            | T::ShiftRight
    )
}

fn is_operator(kind: T) -> bool {
    is_arithmetic(kind)
        || matches!(
            kind,
            T::EqualEqual
                | T::BangEqual
                | T::Less
                | T::LessEqual
                | T::Greater
                | T::GreaterEqual
                | T::LogicalAnd
                | T::LogicalOr
                | T::Bang
                | T::Tilde
        )
}

const CLOSURE: &str = "ANVL has no closures. Declare a function and use its name.";

fn capital(text: &str) -> String {
    let mut letters = text.chars();
    let first = letters.next().map(|c| c.to_ascii_uppercase());
    first.into_iter().chain(letters).collect()
}

impl<'a> Stop<'a> {
    fn token(&self, from_here: isize) -> Option<&Token<'a>> {
        self.tokens.get(self.at.checked_add_signed(from_here)?)
    }

    fn kind(&self, from_here: isize) -> Option<T> {
        self.token(from_here).map(|token| token.kind)
    }

    fn found(&self) -> String {
        match self.token(0) {
            None => "the end of the file".into(),
            Some(token) => match token.kind {
                T::Eof => "the end of the file".into(),
                T::TextLiteral => "a text".into(),
                _ => format!("`{}`", token.text),
            },
        }
    }

    fn bracket(&self, bracket: &Token) -> String {
        let line = self.source[..bracket.start].matches('\n').count() + 1;
        format!("the `{}` in line {line}", bracket.text)
    }

    /// The brackets that are open here, from the outside in.
    fn open(&self) -> Vec<&Token<'a>> {
        let mut open = Vec::new();
        for token in &self.tokens[..self.at.min(self.tokens.len())] {
            match token.kind {
                T::LeftBrace | T::LeftParen | T::LeftBracket => open.push(token),
                T::RightBrace | T::RightParen | T::RightBracket => {
                    open.pop();
                }
                _ => {}
            }
        }
        open
    }

    fn keyword(&self) -> Option<String> {
        let text = self.token(0)?.text;
        KEYWORDS
            .contains(&text)
            .then(|| format!("`{text}` is a keyword, so it cannot be a name."))
    }

    fn expected(&self, expected: T) -> String {
        let found = self.found();
        let sign = match expected {
            T::DotDot => {
                // Other languages put a list here.
                return "Expected `..`. A `for` loop counts over a range, such as `0..n`.".into();
            }
            T::Identifier | T::Underscore => {
                let wanted = if expected == T::Identifier {
                    "a name"
                } else {
                    "a name or `_`"
                };
                return self
                    .keyword()
                    .unwrap_or_else(|| format!("Expected {wanted}, found {found}."));
            }
            T::IntegerLiteral => return format!("Expected a whole number, found {found}."),
            T::Semicolon => ";",
            T::Comma => ",",
            T::Colon => ":",
            T::Assign => "=",
            T::Greater => ">",
            T::ThinArrow => "->",
            T::FatArrow => "=>",
            T::KwIn => "in",
            T::LeftBrace => "{",
            T::RightBrace => "}",
            T::LeftParen => "(",
            T::RightParen => ")",
            T::LeftBracket => "[",
            T::RightBracket => "]",
            other => return format!("Expected {}.", other.as_str()),
        };
        format!("Expected `{sign}` before {found}.")
    }

    /// Only for what is certain from the tokens around it.
    fn advice(&self) -> Option<String> {
        let found = self.token(0)?;
        let previous = self.kind(-1);
        let open = self.open();
        // The end of a value. What follows it is no start of another one.
        let after_value = matches!(
            previous,
            Some(
                T::Identifier
                    | T::IntegerLiteral
                    | T::FloatLiteral
                    | T::CharacterLiteral
                    | T::TextLiteral
                    | T::KwTrue
                    | T::KwFalse
                    | T::RightParen
                    | T::RightBracket
            )
        );
        Some(match found.kind {
            T::KwAs if after_value => {
                "`as` only gives an import another name. Convert a number with the type you want, as in `u32(n)`."
                    .into()
            }
            T::KwUse if open.is_empty() && self.at > 0 => {
                "Imports come first in a file, before all other declarations.".into()
            }
            T::KwLet if matches!(previous, Some(T::KwIf | T::KwWhile)) => format!(
                "ANVL has no `{} let`. Take the value apart with `match`.",
                self.token(-1)?.text
            ),
            T::KwLet | T::KwVar if open.is_empty() => {
                "A variable belongs in a function. For the whole file, write `const limit: i64 = 10;`."
                    .into()
            }
            T::KwElse => "This `else` has no `if` in front of it.".into(),
            T::KwIf | T::KwMatch | T::KwLoop if previous.is_some_and(is_operator) => {
                format!("Put this `{}` in parentheses to use its value here.", found.text)
            }
            T::KwReturn | T::KwBreak | T::KwContinue
                if matches!(previous, Some(T::FatArrow | T::Assign)) =>
            {
                let word = found.text;
                format!("`{word}` is a statement and gives no value. Put it in a block, as in `{{ {word}; }}`.")
            }
            T::Assign => match previous? {
                sign if is_arithmetic(sign) => {
                    let sign = self.token(-1)?.text;
                    format!("ANVL has no `{sign}=`. Name the variable twice, as in `n = n {sign} 1`.")
                }
                T::Identifier if self.kind(-2) == Some(T::KwConst) => {
                    let name = self.token(-1)?.text;
                    format!("A constant needs its type, as in `const {name}: i64 = 1;`.")
                }
                _ if self.in_condition() => {
                    "`=` gives a variable a new value. Compare with `==`.".into()
                }
                _ => return None,
            },
            T::Pipe | T::LogicalOr if !after_value => CLOSURE.into(),
            T::KwFn if !after_value && self.kind(1) == Some(T::LeftParen) => CLOSURE.into(),
            T::Less if previous == Some(T::PathSeparator) => {
                "The types of a call follow from its values. Leave out `::<...>`.".into()
            }
            T::Colon if self.is_type_parameter() => {
                "A type parameter is only a name. ANVL has no bounds for it.".into()
            }
            T::Identifier
                if previous == Some(T::Semicolon)
                    && open.last().is_some_and(|open| open.kind == T::LeftBracket) =>
            {
                "The length of an array is a number, not a name.".into()
            }
            T::Identifier if open.is_empty() => match found.text {
                "impl" | "trait" | "class" | "interface" => format!(
                    "ANVL has no `{}`. Declare a `struct` and functions that take it.",
                    found.text
                ),
                "func" | "function" | "def" | "fun" => "A function starts with `fn`.".into(),
                "import" | "from" | "include" => {
                    "An import starts with `use`, as in `use lib::name;`.".into()
                }
                _ => return None,
            },
            T::Identifier
                if self.token(-1).is_some_and(|token| token.text == "mut")
                    && self.kind(-2) == Some(T::KwLet) =>
            {
                format!("Write `var {}` for a variable that changes.", found.text)
            }
            T::IntegerLiteral | T::FloatLiteral if previous == Some(T::Dot) => {
                "The parts of a tuple have no numbers. Take it apart with `match`, as in `match pair { (a, b) => a, }`."
                    .into()
            }
            T::LeftParen if previous == Some(T::KwFor) => {
                "A `for` loop has one name here, or `_`.".into()
            }
            T::LeftBrace if previous == Some(T::ThinArrow) => {
                "The type of the result is missing after `->`.".into()
            }
            T::Semicolon if open.is_empty() && previous == Some(T::RightBrace) => {
                "A declaration that ends with `}` needs no `;`.".into()
            }
            T::RightParen | T::Comma if self.is_bare_parameter(&open) => {
                let name = self.token(-1)?.text;
                format!("Every parameter needs its type, as in `{name}: i64`.")
            }
            T::RightParen | T::RightBrace | T::RightBracket => {
                let opens = match found.kind {
                    T::RightParen => T::LeftParen,
                    T::RightBrace => T::LeftBrace,
                    _ => T::LeftBracket,
                };
                if !open.iter().any(|token| token.kind == opens) {
                    return Some(format!("This `{}` closes nothing.", found.text));
                }
                let inner = open.last().filter(|inner| inner.kind != opens)?;
                format!("{} is still open here.", capital(&self.bracket(inner)))
            }
            T::Semicolon => {
                let round = |inner: &&&Token| inner.kind != T::LeftBrace;
                let inner = open.last().filter(round)?;
                format!("{} is still open here.", capital(&self.bracket(inner)))
            }
            _ => return self.keyword(),
        })
    }

    /// The name before this token comes first in the `<...>` of a declaration.
    fn is_type_parameter(&self) -> bool {
        let before = [self.kind(-1), self.kind(-2), self.kind(-3)];
        before == [Some(T::Identifier), Some(T::Less), Some(T::Identifier)]
            && matches!(
                self.kind(-4),
                Some(T::KwFn | T::KwStruct | T::KwEnum | T::KwType)
            )
    }

    /// Between an `if` or `while` and the block after it.
    fn in_condition(&self) -> bool {
        for token in self.tokens[..self.at].iter().rev() {
            match token.kind {
                T::KwIf | T::KwWhile => return true,
                T::LeftBrace | T::RightBrace | T::Semicolon | T::FatArrow => return false,
                _ => {}
            }
        }
        false
    }

    /// The name before this token is a parameter without a type.
    fn is_bare_parameter(&self, open: &[&Token<'a>]) -> bool {
        let Some(list) = open.last().filter(|token| token.kind == T::LeftParen) else {
            return false;
        };
        let start = self
            .tokens
            .partition_point(|token| token.start < list.start);
        // `fn name<A, B>(`
        let mut name = start;
        if name > 0 && self.tokens[name - 1].kind == T::Greater {
            while name > 0 && self.tokens[name].kind != T::Less {
                name -= 1;
            }
        }
        let declares = name >= 2
            && self.tokens[name - 1].kind == T::Identifier
            && self.tokens[name - 2].kind == T::KwFn;
        let before = self.kind(-2);
        declares
            && self.kind(-1) == Some(T::Identifier)
            && matches!(
                before,
                Some(T::LeftParen | T::Comma | T::KwInout | T::KwTake | T::KwRead)
            )
    }
}
