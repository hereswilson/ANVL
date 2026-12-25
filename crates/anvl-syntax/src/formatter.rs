use std::{error::Error, fmt};

use anvl_spec::{SyntaxKind, TokenKind, TriviaKind};

use crate::{LeafKind, NodeKind, Parsed, SyntaxToken};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FormatLimits {
    pub max_operations: usize,
    pub max_output_bytes: usize,
}

impl FormatLimits {
    pub const fn new(max_operations: usize, max_output_bytes: usize) -> Self {
        Self {
            max_operations,
            max_output_bytes,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FormatError {
    SyntaxRejected,
    LimitExceeded,
}

impl FormatError {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SyntaxRejected => "syntax_rejected",
            Self::LimitExceeded => "limit_exceeded",
        }
    }
}

impl fmt::Display for FormatError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl Error for FormatError {}

pub fn format(parsed: &Parsed, limits: FormatLimits) -> Result<String, FormatError> {
    if !parsed.is_build_accepted() {
        return Err(FormatError::SyntaxRejected);
    }

    Formatter::new(limits).run(parsed)
}

struct Formatter {
    writer: Writer,
    delimiters: Vec<TokenKind>,
    brace_depth: usize,
    previous: Option<TokenKind>,
}

impl Formatter {
    fn new(limits: FormatLimits) -> Self {
        Self {
            writer: Writer::new(limits),
            delimiters: Vec::new(),
            brace_depth: 0,
            previous: None,
        }
    }

    fn run(mut self, parsed: &Parsed) -> Result<String, FormatError> {
        for token in parsed.root().tokens() {
            match token.leaf_kind() {
                LeafKind::Token(TokenKind::Eof) => continue,
                LeafKind::Token(kind) => {
                    self.writer.charge()?;
                    self.token(&token, kind)?;
                    self.previous = Some(kind);
                }
                LeafKind::Trivia(
                    TriviaKind::LineComment
                    | TriviaKind::BlockComment
                    | TriviaKind::DocumentationLineComment
                    | TriviaKind::DocumentationBlockComment,
                ) => {
                    self.writer.charge()?;
                    self.comment(token.text())?;
                }
                LeafKind::Trivia(TriviaKind::HorizontalWhitespace | TriviaKind::LineBreak) => {
                    self.writer.charge()?
                }
                LeafKind::Missing(_) | LeafKind::Skipped(_) => {
                    return Err(FormatError::SyntaxRejected);
                }
            }
        }

        if !self.writer.output.is_empty() {
            self.writer.newline()?;
        }
        Ok(self.writer.output)
    }

    fn token(&mut self, token: &SyntaxToken, kind: TokenKind) -> Result<(), FormatError> {
        match kind {
            TokenKind::LeftBrace => {
                self.writer.pending_space()?;
                self.writer.piece(token.text(), self.brace_depth)?;
                self.writer.need_space = false;
                self.delimiters.push(kind);
                self.brace_depth += 1;
                self.writer.newline()
            }
            TokenKind::RightBrace => {
                self.writer.need_space = false;
                self.brace_depth = self.brace_depth.saturating_sub(1);
                self.writer.newline()?;
                self.writer.piece(token.text(), self.brace_depth)?;
                self.pop_delimiter(TokenKind::LeftBrace);
                self.writer.need_space = true;
                Ok(())
            }
            TokenKind::LeftParen => {
                if touches_before_paren(token) {
                    self.writer.need_space = false;
                } else {
                    self.writer.pending_space()?;
                }
                self.writer.piece(token.text(), self.brace_depth)?;
                self.writer.need_space = false;
                self.delimiters.push(kind);
                Ok(())
            }
            TokenKind::LeftBracket => {
                if parent_is(token, SyntaxKind::IndexSuffix) {
                    self.writer.need_space = false;
                } else {
                    self.writer.pending_space()?;
                }
                self.writer.piece(token.text(), self.brace_depth)?;
                self.writer.need_space = false;
                self.delimiters.push(kind);
                Ok(())
            }
            TokenKind::RightParen | TokenKind::RightBracket => {
                self.writer.need_space = false;
                self.writer.piece(token.text(), self.brace_depth)?;
                self.pop_delimiter(if kind == TokenKind::RightParen {
                    TokenKind::LeftParen
                } else {
                    TokenKind::LeftBracket
                });
                self.writer.need_space = true;
                Ok(())
            }
            TokenKind::Comma => {
                self.writer.need_space = false;
                self.writer.piece(token.text(), self.brace_depth)?;
                if self.delimiters.last() == Some(&TokenKind::LeftBrace) {
                    self.writer.newline()
                } else {
                    self.writer.need_space = true;
                    Ok(())
                }
            }
            TokenKind::Semicolon => {
                self.writer.need_space = false;
                self.writer.piece(token.text(), self.brace_depth)?;
                if self.delimiters.last() == Some(&TokenKind::LeftBracket) {
                    self.writer.need_space = true;
                    Ok(())
                } else {
                    self.writer.newline()
                }
            }
            TokenKind::Colon => {
                self.writer.need_space = false;
                self.writer.piece(token.text(), self.brace_depth)?;
                self.writer.need_space = true;
                Ok(())
            }
            TokenKind::PathSeparator | TokenKind::Dot | TokenKind::Question => {
                self.writer.need_space = false;
                self.writer.piece(token.text(), self.brace_depth)
            }
            TokenKind::DotDot if parent_is(token, SyntaxKind::ForExpression) => {
                self.writer.need_space = false;
                self.writer.piece(token.text(), self.brace_depth)
            }
            TokenKind::Less | TokenKind::Greater if is_generic_angle(token) => {
                self.writer.need_space = false;
                if kind == TokenKind::Greater && self.previous == Some(TokenKind::Greater) {
                    self.writer.space()?;
                }
                self.writer.piece(token.text(), self.brace_depth)?;
                self.writer.need_space = kind == TokenKind::Greater;
                Ok(())
            }
            TokenKind::Bang if parent_is(token, SyntaxKind::EffectClause) => {
                self.writer.pending_space()?;
                self.writer.piece(token.text(), self.brace_depth)?;
                self.writer.need_space = false;
                Ok(())
            }
            TokenKind::KwTake if parent_is(token, SyntaxKind::Unary) => {
                self.writer.pending_space()?;
                self.writer.piece(token.text(), self.brace_depth)?;
                // A keyword prefix needs a lexical boundary before its operand.
                self.writer.need_space = true;
                Ok(())
            }
            TokenKind::Bang | TokenKind::Minus | TokenKind::Tilde
                if parent_is(token, SyntaxKind::Unary) =>
            {
                self.writer.pending_space()?;
                self.writer.piece(token.text(), self.brace_depth)?;
                self.writer.need_space = false;
                Ok(())
            }
            _ if is_spaced_operator(token, kind) => {
                self.writer.space()?;
                self.writer.piece(token.text(), self.brace_depth)?;
                self.writer.need_space = true;
                Ok(())
            }
            _ => {
                if self.previous == Some(TokenKind::RightBrace)
                    && kind != TokenKind::KwElse
                    && !matches!(kind, TokenKind::LeftBrace)
                {
                    self.writer.newline()?;
                } else {
                    self.writer.pending_space()?;
                }
                self.writer.piece(token.text(), self.brace_depth)?;
                self.writer.need_space = true;
                Ok(())
            }
        }
    }

    fn comment(&mut self, text: &str) -> Result<(), FormatError> {
        self.writer.need_space = false;
        self.writer.newline()?;
        let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
        self.writer.piece(&normalized, self.brace_depth)?;
        self.writer.newline()
    }

    fn pop_delimiter(&mut self, expected: TokenKind) {
        if self.delimiters.last() == Some(&expected) {
            self.delimiters.pop();
        }
    }
}

struct Writer {
    output: String,
    operations: usize,
    limits: FormatLimits,
    need_space: bool,
}

impl Writer {
    const fn new(limits: FormatLimits) -> Self {
        Self {
            output: String::new(),
            operations: 0,
            limits,
            need_space: false,
        }
    }

    fn charge(&mut self) -> Result<(), FormatError> {
        if self.operations >= self.limits.max_operations {
            return Err(FormatError::LimitExceeded);
        }
        self.operations += 1;
        Ok(())
    }

    fn append(&mut self, text: &str) -> Result<(), FormatError> {
        self.charge()?;
        let length = self
            .output
            .len()
            .checked_add(text.len())
            .ok_or(FormatError::LimitExceeded)?;
        if length > self.limits.max_output_bytes {
            return Err(FormatError::LimitExceeded);
        }
        self.output.push_str(text);
        Ok(())
    }

    fn piece(&mut self, text: &str, brace_depth: usize) -> Result<(), FormatError> {
        if self.at_line_start() && brace_depth > 0 {
            let width = brace_depth
                .checked_mul(4)
                .ok_or(FormatError::LimitExceeded)?;
            let indentation = " ".repeat(width);
            self.append(&indentation)?;
        }
        self.append(text)
    }

    fn pending_space(&mut self) -> Result<(), FormatError> {
        if self.need_space {
            self.space()?;
        }
        self.need_space = false;
        Ok(())
    }

    fn space(&mut self) -> Result<(), FormatError> {
        self.need_space = false;
        if !self.at_line_start() && !self.output.ends_with(' ') {
            self.append(" ")?;
        }
        Ok(())
    }

    fn newline(&mut self) -> Result<(), FormatError> {
        self.need_space = false;
        if !self.output.is_empty() && !self.output.ends_with('\n') {
            self.append("\n")?;
        }
        Ok(())
    }

    fn at_line_start(&self) -> bool {
        self.output.is_empty() || self.output.ends_with('\n')
    }
}

fn parent_is(token: &SyntaxToken, expected: SyntaxKind) -> bool {
    token.parent().kind() == NodeKind::Syntax(expected)
}

fn touches_before_paren(token: &SyntaxToken) -> bool {
    matches!(
        token.parent().kind(),
        NodeKind::Syntax(
            SyntaxKind::ArgumentList
                | SyntaxKind::CallSuffix
                | SyntaxKind::FunctionDecl
                | SyntaxKind::FunctionType
                | SyntaxKind::ParameterList
                | SyntaxKind::VariantDecl
                | SyntaxKind::VariantPattern
        )
    )
}

fn is_generic_angle(token: &SyntaxToken) -> bool {
    matches!(
        token.parent().kind(),
        NodeKind::Syntax(SyntaxKind::GenericParams | SyntaxKind::TypeArguments)
    )
}

fn is_spaced_operator(token: &SyntaxToken, kind: TokenKind) -> bool {
    if matches!(
        kind,
        TokenKind::Assign | TokenKind::ThinArrow | TokenKind::FatArrow
    ) {
        return true;
    }
    matches!(
        token.parent().kind(),
        NodeKind::Syntax(
            SyntaxKind::LogicalOr
                | SyntaxKind::LogicalAnd
                | SyntaxKind::Equality
                | SyntaxKind::Comparison
                | SyntaxKind::BitOr
                | SyntaxKind::BitXor
                | SyntaxKind::BitAnd
                | SyntaxKind::Shift
                | SyntaxKind::Additive
                | SyntaxKind::Multiplicative
        )
    )
}
