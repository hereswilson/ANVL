use std::{error::Error, fmt};

use anvl_spec::{
    LEX_INVALID_CHARACTER_DIAGNOSTIC, LEX_INVALID_CHARACTER_LITERAL_DIAGNOSTIC,
    LEX_INVALID_ESCAPE_DIAGNOSTIC, LEX_MALFORMED_NUMBER_DIAGNOSTIC,
    LEX_NUMBER_OUT_OF_RANGE_DIAGNOSTIC, LEX_RESOURCE_LIMIT_DIAGNOSTIC,
    LEX_UNTERMINATED_BLOCK_COMMENT_DIAGNOSTIC, LEX_UNTERMINATED_CHARACTER_DIAGNOSTIC,
    LEX_UNTERMINATED_TEXT_DIAGNOSTIC, SOURCE_BIDI_CONTROL_DIAGNOSTIC, TokenKind, TriviaKind,
    token_kind_from_spelling,
};
use unicode_ident::{is_xid_continue, is_xid_start};
use unicode_normalization::UnicodeNormalization;

use crate::{ByteSpan, Severity, SourceDiagnostic, SourceText};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LexLimits {
    pub max_source_bytes: usize,
}

impl LexLimits {
    pub const fn new(max_source_bytes: usize) -> Self {
        Self { max_source_bytes }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LexError {
    SourceRejected,
}

impl fmt::Display for LexError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("source must pass encoding validation before tokenization")
    }
}

impl Error for LexError {}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LexicalKind {
    Token(TokenKind),
    Trivia(TriviaKind),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IntegerSuffix {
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
}

impl IntegerSuffix {
    pub const fn as_str(self) -> &'static str {
        match self {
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
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FloatSuffix {
    F32,
    F64,
}

impl FloatSuffix {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::F32 => "f32",
            Self::F64 => "f64",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum NormalizedValue {
    Identifier(Box<str>),
    Integer {
        radix: u8,
        digits: Box<str>,
        suffix: Option<IntegerSuffix>,
    },
    Float {
        spelling: Box<str>,
        suffix: Option<FloatSuffix>,
    },
    Character(char),
    Text(Box<str>),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LexicalItem {
    pub kind: LexicalKind,
    pub span: ByteSpan,
    pub value: Option<NormalizedValue>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Lexed {
    items: Vec<LexicalItem>,
    diagnostics: Box<[SourceDiagnostic]>,
    complete: bool,
}

impl Lexed {
    pub fn items(&self) -> &[LexicalItem] {
        &self.items
    }

    pub fn diagnostics(&self) -> &[SourceDiagnostic] {
        &self.diagnostics
    }

    pub const fn is_complete(&self) -> bool {
        self.complete
    }
}

pub fn lex(source: &SourceText, limits: LexLimits) -> Result<Lexed, LexError> {
    if !source.is_accepted() {
        return Err(LexError::SourceRejected);
    }
    let text = source.text().ok_or(LexError::SourceRejected)?;
    if text.len() > limits.max_source_bytes {
        let mut diagnostics = source.diagnostics().to_vec();
        diagnostics.push(SourceDiagnostic {
            code: LEX_RESOURCE_LIMIT_DIAGNOSTIC,
            severity: Severity::Error,
            span: ByteSpan {
                start: 0,
                end: text.len(),
            },
        });
        sort_diagnostics(&mut diagnostics);
        return Ok(Lexed {
            items: vec![
                LexicalItem {
                    kind: LexicalKind::Token(TokenKind::Error),
                    span: ByteSpan {
                        start: 0,
                        end: text.len(),
                    },
                    value: None,
                },
                LexicalItem {
                    kind: LexicalKind::Token(TokenKind::Eof),
                    span: ByteSpan {
                        start: text.len(),
                        end: text.len(),
                    },
                    value: None,
                },
            ],
            diagnostics: diagnostics.into_boxed_slice(),
            complete: false,
        });
    }

    let mut lexer = Lexer::new(text, source.diagnostics());
    if text.len() >= 65_536 {
        // Count boundaries without normalized values before allocating the
        // large contiguous token table, avoiding retained growth buffers.
        let count = Lexer::count_items(text);
        lexer.items = Vec::with_capacity(count);
    }
    Ok(lexer.run())
}

struct Lexer<'a> {
    text: &'a str,
    bytes: &'a [u8],
    offset: usize,
    items: Vec<LexicalItem>,
    count_only: bool,
    item_count: usize,
    diagnostics: Vec<SourceDiagnostic>,
}

impl<'a> Lexer<'a> {
    fn new(text: &'a str, source_diagnostics: &[SourceDiagnostic]) -> Self {
        Self {
            text,
            bytes: text.as_bytes(),
            offset: 0,
            items: Vec::new(),
            count_only: false,
            item_count: 0,
            diagnostics: source_diagnostics.to_vec(),
        }
    }

    fn count_items(text: &'a str) -> usize {
        let mut lexer = Self::new(text, &[]);
        lexer.count_only = true;
        lexer.scan();
        lexer.item_count
    }

    fn scan(&mut self) {
        while self.offset < self.bytes.len() {
            let start = self.offset;
            match self.bytes[start] {
                b' ' | b'\t' => self.scan_horizontal_whitespace(),
                b'\n' | b'\r' => self.scan_line_break(),
                b'/' if self.bytes.get(start + 1) == Some(&b'/') => self.scan_line_comment(),
                b'/' if self.bytes.get(start + 1) == Some(&b'*') => self.scan_block_comment(),
                b'"' => self.scan_quoted(b'"'),
                b'\'' => self.scan_quoted(b'\''),
                byte if byte.is_ascii_digit() => self.scan_number(),
                _ if self.starts_identifier() => self.scan_identifier(),
                _ => self.scan_punctuation_or_error(),
            }
            debug_assert!(self.offset > start);
        }
        self.token(TokenKind::Eof, self.offset, self.offset, None);
    }

    fn run(mut self) -> Lexed {
        self.scan();
        sort_diagnostics(&mut self.diagnostics);
        Lexed {
            items: self.items,
            diagnostics: self.diagnostics.into_boxed_slice(),
            complete: true,
        }
    }

    fn scan_horizontal_whitespace(&mut self) {
        let start = self.offset;
        while matches!(self.bytes.get(self.offset), Some(b' ' | b'\t')) {
            self.offset += 1;
        }
        self.trivia(TriviaKind::HorizontalWhitespace, start, self.offset);
    }

    fn scan_line_break(&mut self) {
        let start = self.offset;
        self.offset += if self.bytes[start] == b'\r' && self.bytes.get(start + 1) == Some(&b'\n') {
            2
        } else {
            1
        };
        self.trivia(TriviaKind::LineBreak, start, self.offset);
    }

    fn scan_line_comment(&mut self) {
        let start = self.offset;
        let documentation =
            self.bytes.get(start + 2) == Some(&b'/') && self.bytes.get(start + 3) != Some(&b'/');
        self.offset += 2;
        while !matches!(self.bytes.get(self.offset), None | Some(b'\r' | b'\n')) {
            self.offset += 1;
        }
        self.trivia(
            if documentation {
                TriviaKind::DocumentationLineComment
            } else {
                TriviaKind::LineComment
            },
            start,
            self.offset,
        );
    }

    fn scan_block_comment(&mut self) {
        let start = self.offset;
        let documentation =
            self.bytes.get(start + 2) == Some(&b'*') && self.bytes.get(start + 3) != Some(&b'*');
        self.offset += 2;
        let mut depth = 1usize;
        while self.offset < self.bytes.len() {
            if self.bytes.get(self.offset..self.offset + 2) == Some(b"/*") {
                depth += 1;
                self.offset += 2;
            } else if self.bytes.get(self.offset..self.offset + 2) == Some(b"*/") {
                depth -= 1;
                self.offset += 2;
                if depth == 0 {
                    break;
                }
            } else {
                self.offset += 1;
            }
        }
        if depth != 0 {
            self.diagnostic(
                LEX_UNTERMINATED_BLOCK_COMMENT_DIAGNOSTIC,
                start,
                self.offset,
            );
        }
        self.trivia(
            if documentation {
                TriviaKind::DocumentationBlockComment
            } else {
                TriviaKind::BlockComment
            },
            start,
            self.offset,
        );
    }

    fn starts_identifier(&self) -> bool {
        let character = self.text[self.offset..]
            .chars()
            .next()
            .expect("offset is before EOF");
        if character != '_' {
            return is_xid_start(character);
        }
        self.text[self.offset + 1..]
            .chars()
            .next()
            .is_some_and(is_xid_continue)
    }

    fn scan_identifier(&mut self) {
        let start = self.offset;
        let mut characters = self.text[start..].char_indices();
        let (_, first) = characters.next().expect("identifier has a first scalar");
        self.offset = start + first.len_utf8();
        for (relative, character) in characters {
            if !is_xid_continue(character) {
                break;
            }
            self.offset = start + relative + character.len_utf8();
        }
        if self.count_only {
            self.token(TokenKind::Identifier, start, self.offset, None);
            return;
        }
        let identity: String = self.text[start..self.offset].nfc().collect();
        let kind = token_kind_from_spelling(&identity).unwrap_or(TokenKind::Identifier);
        let value = (kind == TokenKind::Identifier)
            .then(|| NormalizedValue::Identifier(identity.into_boxed_str()));
        self.token(kind, start, self.offset, value);
    }

    fn scan_number(&mut self) {
        let start = self.offset;
        self.offset = number_candidate_end(self.bytes, start);
        if self.count_only {
            self.token(TokenKind::IntegerLiteral, start, self.offset, None);
            return;
        }
        let candidate = &self.text[start..self.offset];
        let (integer_suffix, integer_body) = split_integer_suffix(candidate);
        let nondecimal = candidate.starts_with("0b")
            || candidate.starts_with("0B")
            || candidate.starts_with("0o")
            || candidate.starts_with("0O")
            || candidate.starts_with("0x")
            || candidate.starts_with("0X");
        // `f32` and `f64` are also hexadecimal digits, as in `0x1_f32`. Only a
        // decimal form can have a float suffix.
        let (float_suffix, float_body) = if nondecimal {
            (None, candidate)
        } else {
            split_float_suffix(candidate)
        };
        let float_shape = !nondecimal
            && (float_suffix.is_some()
                || integer_body.contains('.')
                || integer_body.contains('e')
                || integer_body.contains('E'));

        if float_shape {
            let value = if integer_suffix.is_some() {
                None
            } else {
                normalize_float(float_body, float_suffix)
            };
            if value.is_none() {
                self.diagnostic(LEX_MALFORMED_NUMBER_DIAGNOSTIC, start, self.offset);
            }
            self.token(TokenKind::FloatLiteral, start, self.offset, value);
            return;
        }

        let value = match normalize_integer(integer_body, integer_suffix) {
            Ok(value) => Some(value),
            Err(NumberError::Malformed) => {
                self.diagnostic(LEX_MALFORMED_NUMBER_DIAGNOSTIC, start, self.offset);
                None
            }
            Err(NumberError::OutOfRange) => {
                self.diagnostic(LEX_NUMBER_OUT_OF_RANGE_DIAGNOSTIC, start, self.offset);
                None
            }
        };
        self.token(TokenKind::IntegerLiteral, start, self.offset, value);
    }

    fn scan_quoted(&mut self, delimiter: u8) {
        let start = self.offset;
        self.offset += 1;
        let mut decoded = String::new();
        let mut valid = true;
        let mut terminated = false;

        while self.offset < self.bytes.len() {
            match self.bytes[self.offset] {
                byte if byte == delimiter => {
                    self.offset += 1;
                    terminated = true;
                    break;
                }
                b'\r' | b'\n' => break,
                b'\\' => {
                    let escape_start = self.offset;
                    match decode_escape(self.text, self.offset) {
                        Ok((character, end)) => {
                            decoded.push(character);
                            self.offset = end;
                        }
                        Err(end) => {
                            valid = false;
                            self.offset = end.max(escape_start + 1);
                            self.diagnostic(
                                LEX_INVALID_ESCAPE_DIAGNOSTIC,
                                escape_start,
                                self.offset,
                            );
                        }
                    }
                }
                _ => {
                    let character = self.text[self.offset..]
                        .chars()
                        .next()
                        .expect("offset is before EOF");
                    decoded.push(character);
                    self.offset += character.len_utf8();
                }
            }
        }

        let kind = if delimiter == b'"' {
            TokenKind::TextLiteral
        } else {
            TokenKind::CharacterLiteral
        };
        if !terminated {
            valid = false;
            self.diagnostic(
                if delimiter == b'"' {
                    LEX_UNTERMINATED_TEXT_DIAGNOSTIC
                } else {
                    LEX_UNTERMINATED_CHARACTER_DIAGNOSTIC
                },
                start,
                self.offset,
            );
        }

        let value = if !valid {
            None
        } else if delimiter == b'"' {
            Some(NormalizedValue::Text(decoded.into_boxed_str()))
        } else {
            let mut characters = decoded.chars();
            match (characters.next(), characters.next()) {
                (Some(character), None) => Some(NormalizedValue::Character(character)),
                _ => {
                    self.diagnostic(LEX_INVALID_CHARACTER_LITERAL_DIAGNOSTIC, start, self.offset);
                    None
                }
            }
        };
        self.token(kind, start, self.offset, value);
    }

    fn scan_punctuation_or_error(&mut self) {
        let start = self.offset;
        let character = self.text[start..]
            .chars()
            .next()
            .expect("offset is before EOF");
        if is_bidi_control(character) {
            self.offset += character.len_utf8();
            self.diagnostic(SOURCE_BIDI_CONTROL_DIAGNOSTIC, start, self.offset);
            self.token(TokenKind::Error, start, self.offset, None);
            return;
        }

        for width in [2, 1] {
            let Some(bytes) = self.bytes.get(start..start + width) else {
                continue;
            };
            let Ok(spelling) = std::str::from_utf8(bytes) else {
                continue;
            };
            if let Some(kind) = token_kind_from_spelling(spelling) {
                self.offset += width;
                self.token(kind, start, self.offset, None);
                return;
            }
        }

        self.offset += character.len_utf8();
        self.diagnostic(LEX_INVALID_CHARACTER_DIAGNOSTIC, start, self.offset);
        self.token(TokenKind::Error, start, self.offset, None);
    }

    fn token(&mut self, kind: TokenKind, start: usize, end: usize, value: Option<NormalizedValue>) {
        if self.count_only {
            self.item_count += 1;
            return;
        }
        self.items.push(LexicalItem {
            kind: LexicalKind::Token(kind),
            span: ByteSpan { start, end },
            value,
        });
    }

    fn trivia(&mut self, kind: TriviaKind, start: usize, end: usize) {
        if self.count_only {
            self.item_count += 1;
            return;
        }
        self.items.push(LexicalItem {
            kind: LexicalKind::Trivia(kind),
            span: ByteSpan { start, end },
            value: None,
        });
    }

    fn diagnostic(&mut self, code: &'static str, start: usize, end: usize) {
        if self.count_only {
            return;
        }
        self.diagnostics.push(SourceDiagnostic {
            code,
            severity: Severity::Error,
            span: ByteSpan { start, end },
        });
    }
}

fn number_candidate_end(bytes: &[u8], start: usize) -> usize {
    let nondecimal = matches!(
        bytes.get(start..start + 2),
        Some(b"0b" | b"0B" | b"0o" | b"0O" | b"0x" | b"0X")
    );
    let mut end = start;
    while end < bytes.len() {
        let byte = bytes[end];
        let continues = byte.is_ascii_alphanumeric()
            || byte == b'_'
            || !nondecimal && byte == b'.' && bytes.get(end + 1).is_some_and(u8::is_ascii_digit)
            || !nondecimal
                && matches!(byte, b'+' | b'-')
                && end > start
                && matches!(bytes[end - 1], b'e' | b'E')
                // The `e` that ends a `_usize` suffix starts no exponent.
                && !bytes[start..end].ends_with(b"_usize");
        if !continues {
            break;
        }
        end += 1;
    }
    end
}

fn split_integer_suffix(candidate: &str) -> (Option<IntegerSuffix>, &str) {
    const SUFFIXES: &[(&str, IntegerSuffix)] = &[
        ("_i128", IntegerSuffix::I128),
        ("_u128", IntegerSuffix::U128),
        ("_usize", IntegerSuffix::Usize),
        ("_i16", IntegerSuffix::I16),
        ("_i32", IntegerSuffix::I32),
        ("_i64", IntegerSuffix::I64),
        ("_u16", IntegerSuffix::U16),
        ("_u32", IntegerSuffix::U32),
        ("_u64", IntegerSuffix::U64),
        ("_i8", IntegerSuffix::I8),
        ("_u8", IntegerSuffix::U8),
    ];
    for &(spelling, suffix) in SUFFIXES {
        if let Some(body) = candidate.strip_suffix(spelling) {
            return (Some(suffix), body);
        }
    }
    (None, candidate)
}

fn split_float_suffix(candidate: &str) -> (Option<FloatSuffix>, &str) {
    for (spelling, suffix) in [("_f32", FloatSuffix::F32), ("_f64", FloatSuffix::F64)] {
        if let Some(body) = candidate.strip_suffix(spelling) {
            return (Some(suffix), body);
        }
    }
    (None, candidate)
}

enum NumberError {
    Malformed,
    OutOfRange,
}

fn normalize_integer(
    body: &str,
    suffix: Option<IntegerSuffix>,
) -> Result<NormalizedValue, NumberError> {
    let (radix, digits) =
        if let Some(digits) = body.strip_prefix("0b").or_else(|| body.strip_prefix("0B")) {
            (2, digits)
        } else if let Some(digits) = body.strip_prefix("0o").or_else(|| body.strip_prefix("0O")) {
            (8, digits)
        } else if let Some(digits) = body.strip_prefix("0x").or_else(|| body.strip_prefix("0X")) {
            (16, digits)
        } else {
            (10, body)
        };
    let digits = normalize_digits(digits, radix).ok_or(NumberError::Malformed)?;
    let magnitude = u128::from_str_radix(&digits, radix).map_err(|_| NumberError::OutOfRange)?;
    if suffix.is_some_and(|suffix| magnitude > integer_suffix_max(suffix)) {
        return Err(NumberError::OutOfRange);
    }
    Ok(NormalizedValue::Integer {
        radix: radix as u8,
        digits: digits.into_boxed_str(),
        suffix,
    })
}

fn integer_suffix_max(suffix: IntegerSuffix) -> u128 {
    match suffix {
        IntegerSuffix::I8 => i8::MAX as u128,
        IntegerSuffix::I16 => i16::MAX as u128,
        IntegerSuffix::I32 => i32::MAX as u128,
        IntegerSuffix::I64 => i64::MAX as u128,
        IntegerSuffix::I128 => i128::MAX as u128,
        IntegerSuffix::U8 => u8::MAX as u128,
        IntegerSuffix::U16 => u16::MAX as u128,
        IntegerSuffix::U32 => u32::MAX as u128,
        IntegerSuffix::U64 => u64::MAX as u128,
        IntegerSuffix::U128 | IntegerSuffix::Usize => u128::MAX,
    }
}

fn normalize_float(body: &str, suffix: Option<FloatSuffix>) -> Option<NormalizedValue> {
    let mut exponent_parts = body.split(['e', 'E']);
    let mantissa = exponent_parts.next()?;
    let exponent = exponent_parts.next();
    if exponent_parts.next().is_some() {
        return None;
    }

    let mut mantissa_parts = mantissa.split('.');
    let integral = normalize_digits(mantissa_parts.next()?, 10)?;
    let fractional = mantissa_parts
        .next()
        .map(|digits| normalize_digits(digits, 10));
    if mantissa_parts.next().is_some() || (fractional.is_none() && exponent.is_none()) {
        return None;
    }

    let mut normalized = integral;
    if let Some(fractional) = fractional {
        normalized.push('.');
        normalized.push_str(&fractional?);
    }
    if let Some(exponent) = exponent {
        normalized.push('e');
        let (sign, digits) = exponent
            .strip_prefix('+')
            .map_or_else(
                || exponent.strip_prefix('-').map(|digits| (Some('-'), digits)),
                |digits| Some((Some('+'), digits)),
            )
            .unwrap_or((None, exponent));
        if let Some(sign) = sign {
            normalized.push(sign);
        }
        normalized.push_str(&normalize_digits(digits, 10)?);
    }
    Some(NormalizedValue::Float {
        spelling: normalized.into_boxed_str(),
        suffix,
    })
}

fn normalize_digits(digits: &str, radix: u32) -> Option<String> {
    if digits.is_empty() {
        return None;
    }
    let bytes = digits.as_bytes();
    let mut normalized = String::with_capacity(digits.len());
    for (index, byte) in bytes.iter().copied().enumerate() {
        if byte == b'_' {
            if index == 0
                || index + 1 == bytes.len()
                || !(bytes[index - 1] as char).is_digit(radix)
                || !(bytes[index + 1] as char).is_digit(radix)
            {
                return None;
            }
        } else if (byte as char).is_digit(radix) {
            normalized.push((byte as char).to_ascii_lowercase());
        } else {
            return None;
        }
    }
    Some(normalized)
}

fn decode_escape(text: &str, start: usize) -> Result<(char, usize), usize> {
    let bytes = text.as_bytes();
    // The literal ends at a line break, so a backslash there escapes nothing.
    let Some(next) = text[start + 1..]
        .chars()
        .next()
        .filter(|next| !matches!(next, '\r' | '\n'))
    else {
        return Err(start + 1);
    };
    let simple = match next {
        '\\' => Some('\\'),
        '"' => Some('"'),
        '\'' => Some('\''),
        'n' => Some('\n'),
        'r' => Some('\r'),
        't' => Some('\t'),
        '0' => Some('\0'),
        _ => None,
    };
    if let Some(character) = simple {
        return Ok((character, start + 2));
    }
    if next != 'u' || bytes.get(start + 2) != Some(&b'{') {
        return Err(start + 1 + next.len_utf8());
    }

    let mut end = start + 3;
    while end < bytes.len()
        && bytes[end] != b'}'
        && bytes[end] != b'"'
        && bytes[end] != b'\''
        && bytes[end] != b'\r'
        && bytes[end] != b'\n'
    {
        end += 1;
    }
    if bytes.get(end) != Some(&b'}') {
        return Err(end);
    }
    let digits = &text[start + 3..end];
    if digits.is_empty() || digits.len() > 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit())
    {
        return Err(end + 1);
    }
    let value = u32::from_str_radix(digits, 16).ok();
    value
        .and_then(char::from_u32)
        .map(|character| (character, end + 1))
        .ok_or(end + 1)
}

fn is_bidi_control(character: char) -> bool {
    matches!(
        character,
        '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'
    )
}

fn sort_diagnostics(diagnostics: &mut [SourceDiagnostic]) {
    diagnostics.sort_by(|left, right| {
        (left.span.start, left.span.end, left.code).cmp(&(
            right.span.start,
            right.span.end,
            right.code,
        ))
    });
}

#[cfg(test)]
mod capacity_tests {
    use super::*;
    #[test]
    fn boundary_count_handles_trivia_quotes_suffixes_and_unicode() {
        for (source, expected) in [
            ("a b", 4),
            ("/*x*/\n\"a b\"", 4),
            ("x::y(0x10_u8, 1.25_f64)", 10),
            ("/// doc\r\n'λ' // end", 6),
        ] {
            assert_eq!(Lexer::count_items(source), expected);
            assert_eq!(Lexer::new(source, &[]).run().items.len(), expected);
        }
    }
}
