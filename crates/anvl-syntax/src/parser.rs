use sha2::{Digest, Sha256};
use std::{collections::HashMap, error::Error, fmt};

use anvl_diagnostic::{
    Completeness as DiagnosticCompleteness, DiagnosticDraft, DiagnosticError, Fact, FactKind,
    FactValue, Message as DiagnosticMessage, Phase as DiagnosticPhase, SafeToken,
    Severity as DiagnosticSeverity,
};
use anvl_spec::{
    PARSER_EXPECTED_TOKEN_DIAGNOSTIC, PARSER_RESOURCE_LIMIT_DIAGNOSTIC,
    PARSER_UNEXPECTED_TOKEN_DIAGNOSTIC, SyntaxKind, TokenKind,
};

use crate::{
    ByteSpan, GreenElement, GreenNode, GreenToken, LeafKind, LexLimits, Lexed, LexicalItem,
    LexicalKind, NodeKind, NormalizedValue, Severity, SourceText, SyntaxNode, TreeError,
    TreeLimits, lex,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ParseLimits {
    pub max_operations: usize,
    pub max_nodes: usize,
    pub max_depth: usize,
    pub tree: TreeLimits,
}

impl ParseLimits {
    pub const fn new(
        max_operations: usize,
        max_nodes: usize,
        max_depth: usize,
        tree: TreeLimits,
    ) -> Self {
        Self {
            max_operations,
            max_nodes,
            max_depth,
            tree,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ParseDiagnostic {
    pub code: &'static str,
    pub span: ByteSpan,
    pub expected: Option<TokenKind>,
    pub found: Option<TokenKind>,
}

impl ParseDiagnostic {
    pub fn diagnostic_draft(
        self,
        key: &str,
        origin: usize,
        rule_id: &str,
        completeness: DiagnosticCompleteness,
    ) -> Result<DiagnosticDraft, DiagnosticError> {
        let mut facts = Vec::new();
        if let Some(expected) = self.expected {
            facts.push(Fact::new(
                FactKind::ExpectedToken,
                FactValue::TokenKind(SafeToken::new(expected.as_str())?),
            )?);
        }
        if let Some(found) = self.found {
            facts.push(Fact::new(
                FactKind::FoundToken,
                FactValue::TokenKind(SafeToken::new(found.as_str())?),
            )?);
        }
        Ok(DiagnosticDraft::new(
            key,
            self.code,
            DiagnosticSeverity::Error,
            DiagnosticPhase::Parser,
            crate::diagnostic_category(self.code)?,
            [rule_id],
            origin,
            DiagnosticMessage::new(crate::diagnostic_category(self.code)?, [])?,
            completeness,
        )?
        .with_facts(facts))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ParseError {
    SourceRejected,
    InvalidLexicalInput,
    Tree(TreeError),
}

impl ParseError {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SourceRejected => "source_rejected",
            Self::InvalidLexicalInput => "invalid_lexical_input",
            Self::Tree(error) => error.as_str(),
        }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl Error for ParseError {}

impl From<TreeError> for ParseError {
    fn from(error: TreeError) -> Self {
        Self::Tree(error)
    }
}

#[derive(Clone, Debug)]
pub struct Parsed {
    green: GreenNode,
    source_identity: [u8; 32],
    diagnostics: Box<[ParseDiagnostic]>,
    lexical_accepted: bool,
    complete: bool,
    recovered: bool,
    build_accepted: bool,
}

impl Parsed {
    /// SHA-256 of the lossless source bytes represented by this parse.
    pub const fn source_identity(&self) -> [u8; 32] {
        self.source_identity
    }

    pub fn root(&self) -> SyntaxNode {
        SyntaxNode::new_root(self.green.clone())
    }

    pub fn diagnostics(&self) -> &[ParseDiagnostic] {
        &self.diagnostics
    }

    pub const fn is_lexically_accepted(&self) -> bool {
        self.lexical_accepted
    }

    pub const fn is_complete(&self) -> bool {
        self.complete
    }

    pub const fn recovered(&self) -> bool {
        self.recovered
    }

    pub const fn is_build_accepted(&self) -> bool {
        self.build_accepted
    }
}

pub fn parse(
    source: &SourceText,
    lexed: &Lexed,
    limits: ParseLimits,
) -> Result<Parsed, ParseError> {
    if !source.is_accepted() {
        return Err(ParseError::SourceRejected);
    }
    let text = source.text().ok_or(ParseError::SourceRejected)?;
    validate_lexical_input(text, lexed.items())?;
    let lexical_accepted = lexed.is_complete()
        && lexed
            .diagnostics()
            .iter()
            .all(|diagnostic| diagnostic.severity != Severity::Error);
    let mut parser = Parser::new(text, lexed.items(), limits);
    match parser.source_file() {
        Ok(green) => {
            parser.diagnostics.sort_by(|left, right| {
                (left.span.start, left.code, left.span.end).cmp(&(
                    right.span.start,
                    right.code,
                    right.span.end,
                ))
            });
            let complete = lexed.is_complete();
            let recovered = parser.recovered;
            Ok(Parsed {
                source_identity: parsed_source_identity(text, &green),
                green,
                diagnostics: parser.diagnostics.into_boxed_slice(),
                lexical_accepted,
                complete,
                recovered,
                build_accepted: complete
                    && lexical_accepted
                    && !recovered
                    && !parser.has_typed_hole,
            })
        }
        Err(Stop::Budget { span, found }) => {
            let green = fallback_tree(text, lexed.items(), limits.tree)?;
            Ok(Parsed {
                source_identity: parsed_source_identity(text, &green),
                green,
                diagnostics: vec![ParseDiagnostic {
                    code: PARSER_RESOURCE_LIMIT_DIAGNOSTIC,
                    span: ByteSpan {
                        start: span.start,
                        end: span.start,
                    },
                    expected: None,
                    found,
                }]
                .into_boxed_slice(),
                lexical_accepted,
                complete: false,
                recovered: true,
                build_accepted: false,
            })
        }
        Err(Stop::Tree(error)) => Err(ParseError::Tree(error)),
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TextEdit {
    range: ByteSpan,
    replacement: Box<[u8]>,
}

impl TextEdit {
    pub fn new(range: ByteSpan, replacement: impl AsRef<[u8]>) -> Self {
        Self {
            range,
            replacement: replacement.as_ref().to_vec().into_boxed_slice(),
        }
    }

    pub const fn range(&self) -> ByteSpan {
        self.range
    }

    pub fn replacement(&self) -> &[u8] {
        &self.replacement
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReparseError {
    OldSourceRejected,
    PriorIncomplete,
    PriorMismatch,
    EditOutOfBounds,
    EditNotScalarBoundary,
    NewSourceRejected,
    LexError,
    ParseError,
}

impl ReparseError {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::OldSourceRejected => "old_source_rejected",
            Self::PriorIncomplete => "prior_incomplete",
            Self::PriorMismatch => "prior_mismatch",
            Self::EditOutOfBounds => "edit_out_of_bounds",
            Self::EditNotScalarBoundary => "edit_not_scalar_boundary",
            Self::NewSourceRejected => "new_source_rejected",
            Self::LexError => "lex_error",
            Self::ParseError => "parse_error",
        }
    }
}

impl fmt::Display for ReparseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl Error for ReparseError {}

#[derive(Clone, Debug)]
pub struct Reparsed {
    source: SourceText,
    parsed: Parsed,
    reused_nodes: usize,
    reused_bytes: usize,
}

impl Reparsed {
    pub const fn source(&self) -> &SourceText {
        &self.source
    }

    pub const fn parsed(&self) -> &Parsed {
        &self.parsed
    }

    pub const fn reused_nodes(&self) -> usize {
        self.reused_nodes
    }

    pub const fn reused_bytes(&self) -> usize {
        self.reused_bytes
    }
}

pub fn reparse(
    old_source: &SourceText,
    old_parsed: &Parsed,
    edit: TextEdit,
    lex_limits: LexLimits,
    parse_limits: ParseLimits,
) -> Result<Reparsed, ReparseError> {
    let old_text = old_source
        .text()
        .filter(|_| old_source.is_accepted())
        .ok_or(ReparseError::OldSourceRejected)?;
    if !old_parsed.is_complete() {
        return Err(ReparseError::PriorIncomplete);
    }
    if old_parsed.root().text().as_bytes() != old_source.bytes() {
        return Err(ReparseError::PriorMismatch);
    }

    let range = edit.range();
    if range.start > range.end || range.end > old_text.len() {
        return Err(ReparseError::EditOutOfBounds);
    }
    if !old_text.is_char_boundary(range.start) || !old_text.is_char_boundary(range.end) {
        return Err(ReparseError::EditNotScalarBoundary);
    }

    let capacity = old_text
        .len()
        .checked_sub(range.end - range.start)
        .and_then(|length| length.checked_add(edit.replacement().len()))
        .ok_or(ReparseError::NewSourceRejected)?;
    let mut bytes = Vec::with_capacity(capacity);
    bytes.extend_from_slice(&old_source.bytes()[..range.start]);
    bytes.extend_from_slice(edit.replacement());
    bytes.extend_from_slice(&old_source.bytes()[range.end..]);
    let source = SourceText::new(bytes);
    if !source.is_accepted() {
        return Err(ReparseError::NewSourceRejected);
    }

    let lexed = lex(&source, lex_limits).map_err(|_| ReparseError::LexError)?;
    let mut parsed = parse(&source, &lexed, parse_limits).map_err(|_| ReparseError::ParseError)?;
    let old_root = old_parsed.root();
    let mut old_nodes = HashMap::new();
    collect_nodes(&old_root, &mut old_nodes);
    let new_text = source.text().ok_or(ReparseError::NewSourceRejected)?;
    let new_edit_end = range
        .start
        .checked_add(edit.replacement().len())
        .ok_or(ReparseError::NewSourceRejected)?;
    let (green, reuse) = graft_reusable(
        parsed.green.clone(),
        0,
        old_text,
        new_text,
        range,
        new_edit_end,
        &old_nodes,
        parse_limits.tree,
    )?;
    parsed.green = green;

    Ok(Reparsed {
        source,
        parsed,
        reused_nodes: reuse.nodes,
        reused_bytes: reuse.bytes,
    })
}

type NodeKey = (usize, usize, NodeKind);

fn collect_nodes(node: &SyntaxNode, output: &mut HashMap<NodeKey, Vec<GreenNode>>) {
    let range = node.text_range();
    output
        .entry((range.start, range.end, node.kind()))
        .or_default()
        .push(node.green());
    for child in node.children() {
        collect_nodes(&child, output);
    }
}

#[derive(Clone, Copy, Default)]
struct ReuseCount {
    nodes: usize,
    bytes: usize,
}

#[allow(clippy::too_many_arguments)]
fn graft_reusable(
    new: GreenNode,
    new_start: usize,
    old_text: &str,
    new_text: &str,
    old_edit: ByteSpan,
    new_edit_end: usize,
    old_nodes: &HashMap<NodeKey, Vec<GreenNode>>,
    limits: TreeLimits,
) -> Result<(GreenNode, ReuseCount), ReparseError> {
    let new_end = new_start
        .checked_add(new.text_len())
        .ok_or(ReparseError::ParseError)?;
    if let Some(old_range) = mapped_old_range(new_start, new_end, old_edit, new_edit_end)
        && old_text.as_bytes().get(old_range.start..old_range.end)
            == new_text.as_bytes().get(new_start..new_end)
        && let Some(candidates) = old_nodes.get(&(old_range.start, old_range.end, new.kind()))
        && let Some(candidate) = candidates
            .iter()
            .find(|candidate| structurally_equal(candidate, &new))
    {
        return Ok((
            candidate.clone(),
            ReuseCount {
                nodes: 1,
                bytes: new.text_len(),
            },
        ));
    }

    let mut cursor = new_start;
    let mut changed = false;
    let mut count = ReuseCount::default();
    let mut children = Vec::with_capacity(new.child_count());
    for child in new.children() {
        let child_length = child.text_len();
        match child {
            GreenElement::Node(node) => {
                let (replacement, child_count) = graft_reusable(
                    node.clone(),
                    cursor,
                    old_text,
                    new_text,
                    old_edit,
                    new_edit_end,
                    old_nodes,
                    limits,
                )?;
                changed |= !replacement.shares_with(&node);
                count.nodes = count
                    .nodes
                    .checked_add(child_count.nodes)
                    .ok_or(ReparseError::ParseError)?;
                count.bytes = count
                    .bytes
                    .checked_add(child_count.bytes)
                    .ok_or(ReparseError::ParseError)?;
                children.push(replacement.into());
            }
            GreenElement::Token(token) => children.push(token.into()),
        }
        cursor = cursor
            .checked_add(child_length)
            .ok_or(ReparseError::ParseError)?;
    }

    if !changed {
        return Ok((new, count));
    }
    let rebuilt =
        GreenNode::new(new.kind(), children, limits).map_err(|_| ReparseError::ParseError)?;
    Ok((rebuilt, count))
}

fn mapped_old_range(
    new_start: usize,
    new_end: usize,
    old_edit: ByteSpan,
    new_edit_end: usize,
) -> Option<ByteSpan> {
    if new_end <= old_edit.start {
        return Some(ByteSpan {
            start: new_start,
            end: new_end,
        });
    }
    if new_start >= new_edit_end {
        let start = old_edit.end.checked_add(new_start - new_edit_end)?;
        let end = start.checked_add(new_end - new_start)?;
        return Some(ByteSpan { start, end });
    }
    None
}

fn structurally_equal(left: &GreenNode, right: &GreenNode) -> bool {
    if left.kind() != right.kind() || left.child_count() != right.child_count() {
        return false;
    }
    left.children()
        .zip(right.children())
        .all(|(left, right)| match (left, right) {
            (GreenElement::Node(left), GreenElement::Node(right)) => {
                structurally_equal(&left, &right)
            }
            (GreenElement::Token(left), GreenElement::Token(right)) => {
                left.kind() == right.kind() && left.text() == right.text()
            }
            _ => false,
        })
}

fn validate_lexical_input(text: &str, items: &[LexicalItem]) -> Result<(), ParseError> {
    let Some((last, body)) = items.split_last() else {
        return Err(ParseError::InvalidLexicalInput);
    };
    if last.kind != LexicalKind::Token(TokenKind::Eof)
        || last.span
            != (ByteSpan {
                start: text.len(),
                end: text.len(),
            })
    {
        return Err(ParseError::InvalidLexicalInput);
    }
    let mut cursor = 0;
    for item in body {
        if item.span.start != cursor
            || item.span.end <= item.span.start
            || item.span.end > text.len()
            || !text.is_char_boundary(item.span.start)
            || !text.is_char_boundary(item.span.end)
            || item.kind == LexicalKind::Token(TokenKind::Eof)
        {
            return Err(ParseError::InvalidLexicalInput);
        }
        if let LexicalKind::Token(kind) = item.kind
            && kind
                .spelling()
                .is_some_and(|spelling| spelling != &text[item.span.start..item.span.end])
        {
            return Err(ParseError::InvalidLexicalInput);
        }
        cursor = item.span.end;
    }
    (cursor == text.len())
        .then_some(())
        .ok_or(ParseError::InvalidLexicalInput)
}

#[derive(Debug)]
enum Stop {
    Budget {
        span: ByteSpan,
        found: Option<TokenKind>,
    },
    Tree(TreeError),
}

impl From<TreeError> for Stop {
    fn from(error: TreeError) -> Self {
        Self::Tree(error)
    }
}

type ParseResult<T> = Result<T, Stop>;

struct Parser<'a> {
    text: &'a str,
    items: &'a [LexicalItem],
    tokens: HashMap<(LeafKind, &'a str), GreenToken>,
    small_nodes: HashMap<u64, GreenNode>,
    chains: HashMap<u64, GreenNode>,
    index: usize,
    pending_greater: Option<ByteSpan>,
    limits: ParseLimits,
    operations: usize,
    nodes: usize,
    depth: usize,
    diagnostics: Vec<ParseDiagnostic>,
    recovered: bool,
    has_typed_hole: bool,
}

impl<'a> Parser<'a> {
    fn new(text: &'a str, items: &'a [LexicalItem], limits: ParseLimits) -> Self {
        Self {
            text,
            items,
            tokens: HashMap::new(),
            small_nodes: HashMap::new(),
            chains: HashMap::new(),
            index: 0,
            pending_greater: None,
            limits,
            operations: 0,
            nodes: 0,
            depth: 0,
            diagnostics: Vec::new(),
            recovered: false,
            has_typed_hole: false,
        }
    }

    fn source_file(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::with_capacity(self.items.len() / 16 + 1);
        if self.at(TokenKind::KwModule) {
            children.push(self.module_decl()?.into());
        }
        while self.at(TokenKind::KwUse)
            || (self.at(TokenKind::KwPub) && self.nth_kind(1) == Some(TokenKind::KwUse))
        {
            children.push(self.use_decl()?.into());
        }
        while !self.at(TokenKind::Eof) {
            if self.starts_item() {
                children.push(self.item()?.into());
            } else {
                self.skip_until(
                    &[
                        TokenKind::KwPub,
                        TokenKind::KwStruct,
                        TokenKind::KwEnum,
                        TokenKind::KwType,
                        TokenKind::KwConst,
                        TokenKind::KwFn,
                        TokenKind::Eof,
                    ],
                    &mut children,
                )?;
            }
        }
        self.bump(&mut children)?;
        self.node(SyntaxKind::SourceFile, children)
    }

    fn module_decl(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.expect(TokenKind::KwModule, &[], &mut children)?;
        children.push(self.path(false)?.into());
        self.expect(
            TokenKind::Semicolon,
            &[TokenKind::KwUse, TokenKind::KwPub, TokenKind::Eof],
            &mut children,
        )?;
        self.node(SyntaxKind::ModuleDecl, children)
    }

    fn use_decl(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        if self.at(TokenKind::KwPub) {
            self.bump(&mut children)?;
        }
        self.expect(TokenKind::KwUse, &[], &mut children)?;
        children.push(self.path(true)?.into());
        if self.at(TokenKind::KwAs) {
            self.bump(&mut children)?;
            children.push(self.identifier(&[TokenKind::Semicolon])?.into());
        } else if self.at(TokenKind::PathSeparator)
            && self.nth_kind(1) == Some(TokenKind::LeftBrace)
        {
            self.bump(&mut children)?;
            self.bump(&mut children)?;
            children.push(self.use_item()?.into());
            while self.at(TokenKind::Comma) {
                self.bump(&mut children)?;
                if self.at(TokenKind::RightBrace) {
                    break;
                }
                children.push(self.use_item()?.into());
            }
            self.expect(
                TokenKind::RightBrace,
                &[TokenKind::Semicolon, TokenKind::Eof],
                &mut children,
            )?;
        }
        self.expect(
            TokenKind::Semicolon,
            &[
                TokenKind::KwUse,
                TokenKind::KwPub,
                TokenKind::KwStruct,
                TokenKind::KwEnum,
                TokenKind::KwType,
                TokenKind::KwConst,
                TokenKind::KwFn,
                TokenKind::Eof,
            ],
            &mut children,
        )?;
        self.node(SyntaxKind::UseDecl, children)
    }

    fn use_item(&mut self) -> ParseResult<GreenNode> {
        let mut children = vec![
            self.identifier(&[TokenKind::KwAs, TokenKind::Comma, TokenKind::RightBrace])?
                .into(),
        ];
        if self.at(TokenKind::KwAs) {
            self.bump(&mut children)?;
            children.push(
                self.identifier(&[TokenKind::Comma, TokenKind::RightBrace])?
                    .into(),
            );
        }
        self.node(SyntaxKind::UseItem, children)
    }

    fn item(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        if self.at(TokenKind::KwPub) {
            self.bump(&mut children)?;
        }
        let declaration = match self.current_kind() {
            Some(TokenKind::KwStruct) => self.struct_decl()?,
            Some(TokenKind::KwEnum) => self.enum_decl()?,
            Some(TokenKind::KwType) => self.type_alias()?,
            Some(TokenKind::KwConst) => self.const_decl()?,
            Some(TokenKind::KwFn) => self.function_decl()?,
            _ => {
                self.skip_until(
                    &[
                        TokenKind::KwPub,
                        TokenKind::KwStruct,
                        TokenKind::KwEnum,
                        TokenKind::KwType,
                        TokenKind::KwConst,
                        TokenKind::KwFn,
                        TokenKind::Eof,
                    ],
                    &mut children,
                )?;
                return self.node(SyntaxKind::Item, children);
            }
        };
        children.push(declaration.into());
        self.node(SyntaxKind::Item, children)
    }

    fn struct_decl(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.expect(TokenKind::KwStruct, &[], &mut children)?;
        children.push(
            self.identifier(&[TokenKind::Less, TokenKind::LeftBrace])?
                .into(),
        );
        if self.at(TokenKind::Less) {
            children.push(self.generic_params()?.into());
        }
        self.expect(
            TokenKind::LeftBrace,
            &[TokenKind::RightBrace],
            &mut children,
        )?;
        while !self.at_any(&[TokenKind::RightBrace, TokenKind::Eof]) {
            if self.at(TokenKind::KwPub) || self.at(TokenKind::Identifier) {
                children.push(self.field_decl()?.into());
            } else {
                self.skip_until(
                    &[
                        TokenKind::KwPub,
                        TokenKind::Identifier,
                        TokenKind::RightBrace,
                    ],
                    &mut children,
                )?;
            }
        }
        self.expect(TokenKind::RightBrace, &[TokenKind::Eof], &mut children)?;
        self.node(SyntaxKind::StructDecl, children)
    }

    fn field_decl(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        if self.at(TokenKind::KwPub) {
            self.bump(&mut children)?;
        }
        children.push(self.identifier(&[TokenKind::Colon])?.into());
        self.expect(TokenKind::Colon, &[], &mut children)?;
        children.push(self.type_node()?.into());
        self.expect(
            TokenKind::Comma,
            &[
                TokenKind::KwPub,
                TokenKind::Identifier,
                TokenKind::RightBrace,
            ],
            &mut children,
        )?;
        self.node(SyntaxKind::FieldDecl, children)
    }

    fn enum_decl(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.expect(TokenKind::KwEnum, &[], &mut children)?;
        children.push(
            self.identifier(&[TokenKind::Less, TokenKind::LeftBrace])?
                .into(),
        );
        if self.at(TokenKind::Less) {
            children.push(self.generic_params()?.into());
        }
        self.expect(
            TokenKind::LeftBrace,
            &[TokenKind::RightBrace],
            &mut children,
        )?;
        while !self.at_any(&[TokenKind::RightBrace, TokenKind::Eof]) {
            if self.at(TokenKind::Identifier) {
                children.push(self.variant_decl()?.into());
            } else {
                self.skip_until(
                    &[TokenKind::Identifier, TokenKind::RightBrace],
                    &mut children,
                )?;
            }
        }
        self.expect(TokenKind::RightBrace, &[TokenKind::Eof], &mut children)?;
        self.node(SyntaxKind::EnumDecl, children)
    }

    fn variant_decl(&mut self) -> ParseResult<GreenNode> {
        let mut children = vec![
            self.identifier(&[TokenKind::LeftParen, TokenKind::LeftBrace, TokenKind::Comma])?
                .into(),
        ];
        if self.at(TokenKind::LeftParen) {
            self.bump(&mut children)?;
            if !self.at(TokenKind::RightParen) {
                children.push(self.type_list()?.into());
                if self.at(TokenKind::Comma) {
                    self.bump(&mut children)?;
                }
            }
            self.expect(TokenKind::RightParen, &[TokenKind::Comma], &mut children)?;
        } else if self.at(TokenKind::LeftBrace) {
            self.bump(&mut children)?;
            while !self.at_any(&[TokenKind::RightBrace, TokenKind::Eof]) {
                children.push(self.field_decl()?.into());
            }
            self.expect(TokenKind::RightBrace, &[TokenKind::Comma], &mut children)?;
        }
        self.expect(
            TokenKind::Comma,
            &[TokenKind::Identifier, TokenKind::RightBrace],
            &mut children,
        )?;
        self.node(SyntaxKind::VariantDecl, children)
    }

    fn type_alias(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.expect(TokenKind::KwType, &[], &mut children)?;
        children.push(
            self.identifier(&[TokenKind::Less, TokenKind::Assign])?
                .into(),
        );
        if self.at(TokenKind::Less) {
            children.push(self.generic_params()?.into());
        }
        self.expect(TokenKind::Assign, &[], &mut children)?;
        children.push(self.type_node()?.into());
        self.expect(TokenKind::Semicolon, &[TokenKind::Eof], &mut children)?;
        self.node(SyntaxKind::TypeAlias, children)
    }

    fn const_decl(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.expect(TokenKind::KwConst, &[], &mut children)?;
        children.push(self.identifier(&[TokenKind::Colon])?.into());
        self.expect(TokenKind::Colon, &[], &mut children)?;
        children.push(self.type_node()?.into());
        self.expect(TokenKind::Assign, &[], &mut children)?;
        children.push(self.expression(true)?.into());
        self.expect(TokenKind::Semicolon, &[TokenKind::Eof], &mut children)?;
        self.node(SyntaxKind::ConstDecl, children)
    }

    fn function_decl(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.expect(TokenKind::KwFn, &[], &mut children)?;
        children.push(
            self.identifier(&[TokenKind::Less, TokenKind::LeftParen])?
                .into(),
        );
        if self.at(TokenKind::Less) {
            children.push(self.generic_params()?.into());
        }
        self.expect(
            TokenKind::LeftParen,
            &[TokenKind::RightParen],
            &mut children,
        )?;
        if !self.at(TokenKind::RightParen) {
            children.push(self.parameter_list()?.into());
        }
        self.expect(
            TokenKind::RightParen,
            &[TokenKind::ThinArrow, TokenKind::Bang, TokenKind::LeftBrace],
            &mut children,
        )?;
        if self.at(TokenKind::ThinArrow) {
            self.bump(&mut children)?;
            children.push(self.type_node()?.into());
        }
        if self.at(TokenKind::Bang) {
            children.push(self.effect_clause()?.into());
        }
        while self.at_any(&[TokenKind::KwRequires, TokenKind::KwEnsures]) {
            children.push(self.contract_clause()?.into());
        }
        children.push(self.block()?.into());
        self.node(SyntaxKind::FunctionDecl, children)
    }

    fn generic_params(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.expect(TokenKind::Less, &[], &mut children)?;
        children.push(
            self.identifier(&[TokenKind::Comma, TokenKind::Greater])?
                .into(),
        );
        while self.at(TokenKind::Comma) {
            self.bump(&mut children)?;
            if self.at_greater_close() {
                break;
            }
            children.push(
                self.identifier(&[TokenKind::Comma, TokenKind::Greater])?
                    .into(),
            );
        }
        self.expect_greater(
            &[
                TokenKind::LeftParen,
                TokenKind::LeftBrace,
                TokenKind::Assign,
            ],
            &mut children,
        )?;
        self.node(SyntaxKind::GenericParams, children)
    }

    fn parameter_list(&mut self) -> ParseResult<GreenNode> {
        let mut children = vec![self.parameter()?.into()];
        while self.at(TokenKind::Comma) {
            self.bump(&mut children)?;
            if self.at(TokenKind::RightParen) {
                break;
            }
            children.push(self.parameter()?.into());
        }
        self.node(SyntaxKind::ParameterList, children)
    }

    fn parameter(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        if self.starts_access_mode() {
            children.push(self.access_mode()?.into());
        }
        children.push(self.identifier(&[TokenKind::Colon])?.into());
        self.expect(TokenKind::Colon, &[], &mut children)?;
        children.push(self.type_node()?.into());
        self.node(SyntaxKind::Parameter, children)
    }

    fn access_mode(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.bump(&mut children)?;
        self.node(SyntaxKind::AccessMode, children)
    }

    fn effect_clause(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.expect(TokenKind::Bang, &[], &mut children)?;
        self.expect(
            TokenKind::LeftBrace,
            &[TokenKind::RightBrace],
            &mut children,
        )?;
        if !self.at(TokenKind::RightBrace) {
            children.push(self.effect_name()?.into());
            while self.at(TokenKind::Comma) {
                self.bump(&mut children)?;
                if self.at(TokenKind::RightBrace) {
                    break;
                }
                children.push(self.effect_name()?.into());
            }
        }
        self.expect(TokenKind::RightBrace, &[], &mut children)?;
        self.node(SyntaxKind::EffectClause, children)
    }

    fn effect_name(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        if self.at_effect_name() {
            self.bump(&mut children)?;
        } else {
            self.expect(
                TokenKind::Identifier,
                &[TokenKind::Comma, TokenKind::RightBrace],
                &mut children,
            )?;
        }
        self.node(SyntaxKind::EffectName, children)
    }

    fn contract_clause(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.bump(&mut children)?;
        let logical = self.logical_or(true)?;
        children.push(
            self.node(SyntaxKind::ContractExpression, vec![logical.into()])?
                .into(),
        );
        self.expect(
            TokenKind::Semicolon,
            &[
                TokenKind::KwRequires,
                TokenKind::KwEnsures,
                TokenKind::LeftBrace,
            ],
            &mut children,
        )?;
        self.node(SyntaxKind::ContractClause, children)
    }

    fn block(&mut self) -> ParseResult<GreenNode> {
        self.nested(|parser| parser.block_inner())
    }

    fn block_inner(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.expect(
            TokenKind::LeftBrace,
            &[TokenKind::RightBrace],
            &mut children,
        )?;
        while !self.at_any(&[TokenKind::RightBrace, TokenKind::Eof]) {
            if self.at_any(&[
                TokenKind::KwLet,
                TokenKind::KwVar,
                TokenKind::KwReturn,
                TokenKind::KwBreak,
                TokenKind::KwContinue,
            ]) || self.looks_like_assignment()
            {
                children.push(self.statement()?.into());
                continue;
            }
            if self.starts_expression() {
                let expression = self.expression(true)?;
                if self.at(TokenKind::RightBrace) {
                    children.push(expression.into());
                    break;
                }
                let mut statement_children = vec![expression.into()];
                self.expect(TokenKind::Semicolon, &block_sync(), &mut statement_children)?;
                let expression_statement =
                    self.node(SyntaxKind::ExpressionStatement, statement_children)?;
                children.push(
                    self.node(SyntaxKind::Statement, vec![expression_statement.into()])?
                        .into(),
                );
                continue;
            }
            self.skip_until(&block_sync(), &mut children)?;
        }
        self.expect(TokenKind::RightBrace, &[TokenKind::Eof], &mut children)?;
        self.node(SyntaxKind::Block, children)
    }

    fn statement(&mut self) -> ParseResult<GreenNode> {
        let child = match self.current_kind() {
            Some(TokenKind::KwLet) => self.binding_statement(SyntaxKind::LetStatement)?,
            Some(TokenKind::KwVar) => self.binding_statement(SyntaxKind::VarStatement)?,
            Some(TokenKind::KwReturn) => self.return_statement()?,
            Some(TokenKind::KwBreak) => self.break_statement()?,
            Some(TokenKind::KwContinue) => self.continue_statement()?,
            _ => self.assignment_statement()?,
        };
        self.node(SyntaxKind::Statement, vec![child.into()])
    }

    fn binding_statement(&mut self, kind: SyntaxKind) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.bump(&mut children)?;
        children.push(self.pattern()?.into());
        if self.at(TokenKind::Colon) {
            self.bump(&mut children)?;
            children.push(self.type_node()?.into());
        }
        self.expect(TokenKind::Assign, &[], &mut children)?;
        children.push(self.expression(true)?.into());
        self.expect(TokenKind::Semicolon, &block_sync(), &mut children)?;
        self.node(kind, children)
    }

    fn assignment_statement(&mut self) -> ParseResult<GreenNode> {
        let mut children = vec![self.place()?.into()];
        self.expect(TokenKind::Assign, &[], &mut children)?;
        children.push(self.expression(true)?.into());
        self.expect(TokenKind::Semicolon, &block_sync(), &mut children)?;
        self.node(SyntaxKind::AssignmentStatement, children)
    }

    fn return_statement(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.bump(&mut children)?;
        if !self.at(TokenKind::Semicolon) && self.starts_expression() {
            children.push(self.expression(true)?.into());
        }
        self.expect(TokenKind::Semicolon, &block_sync(), &mut children)?;
        self.node(SyntaxKind::ReturnStatement, children)
    }

    fn break_statement(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.bump(&mut children)?;
        if !self.at(TokenKind::Semicolon) && self.starts_expression() {
            children.push(self.expression(true)?.into());
        }
        self.expect(TokenKind::Semicolon, &block_sync(), &mut children)?;
        self.node(SyntaxKind::BreakStatement, children)
    }

    fn continue_statement(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.bump(&mut children)?;
        self.expect(TokenKind::Semicolon, &block_sync(), &mut children)?;
        self.node(SyntaxKind::ContinueStatement, children)
    }

    fn expression(&mut self, allow_record: bool) -> ParseResult<GreenNode> {
        self.nested(|parser| parser.expression_inner(allow_record))
    }

    fn expression_inner(&mut self, allow_record: bool) -> ParseResult<GreenNode> {
        let child = match self.current_kind() {
            Some(TokenKind::KwIf) => self.if_expression()?,
            Some(TokenKind::KwMatch) => self.match_expression()?,
            Some(TokenKind::KwLoop) => self.loop_expression()?,
            Some(TokenKind::KwWhile) => self.while_expression()?,
            Some(TokenKind::KwFor) => self.for_expression()?,
            _ => self.logical_or(allow_record)?,
        };
        self.node(SyntaxKind::Expression, vec![child.into()])
    }

    fn if_expression(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.expect(TokenKind::KwIf, &[], &mut children)?;
        children.push(self.expression(false)?.into());
        children.push(self.block()?.into());
        if self.at(TokenKind::KwElse) {
            self.bump(&mut children)?;
            if self.at(TokenKind::KwIf) {
                children.push(self.nested(|parser| parser.if_expression())?.into());
            } else {
                children.push(self.block()?.into());
            }
        }
        self.node(SyntaxKind::IfExpression, children)
    }

    fn match_expression(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.expect(TokenKind::KwMatch, &[], &mut children)?;
        children.push(self.expression(false)?.into());
        self.expect(
            TokenKind::LeftBrace,
            &[TokenKind::RightBrace],
            &mut children,
        )?;
        while !self.at_any(&[TokenKind::RightBrace, TokenKind::Eof]) {
            if self.starts_pattern() {
                children.push(self.match_arm()?.into());
            } else {
                self.skip_until(
                    &[
                        TokenKind::Underscore,
                        TokenKind::Identifier,
                        TokenKind::IntegerLiteral,
                        TokenKind::FloatLiteral,
                        TokenKind::CharacterLiteral,
                        TokenKind::TextLiteral,
                        TokenKind::KwTrue,
                        TokenKind::KwFalse,
                        TokenKind::LeftParen,
                        TokenKind::RightBrace,
                    ],
                    &mut children,
                )?;
            }
        }
        self.expect(TokenKind::RightBrace, &[TokenKind::Eof], &mut children)?;
        self.node(SyntaxKind::MatchExpression, children)
    }

    fn match_arm(&mut self) -> ParseResult<GreenNode> {
        let mut children = vec![self.pattern()?.into()];
        if self.at(TokenKind::KwIf) {
            self.bump(&mut children)?;
            children.push(self.expression(true)?.into());
        }
        self.expect(TokenKind::FatArrow, &[], &mut children)?;
        children.push(self.expression(true)?.into());
        self.expect(
            TokenKind::Comma,
            &[
                TokenKind::RightBrace,
                TokenKind::Underscore,
                TokenKind::Identifier,
            ],
            &mut children,
        )?;
        self.node(SyntaxKind::MatchArm, children)
    }

    fn loop_expression(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.expect(TokenKind::KwLoop, &[], &mut children)?;
        children.push(self.block()?.into());
        self.node(SyntaxKind::LoopExpression, children)
    }

    fn while_expression(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.expect(TokenKind::KwWhile, &[], &mut children)?;
        children.push(self.expression(false)?.into());
        children.push(self.block()?.into());
        self.node(SyntaxKind::WhileExpression, children)
    }

    fn for_expression(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.expect(TokenKind::KwFor, &[], &mut children)?;
        if self.at(TokenKind::Underscore) {
            self.bump(&mut children)?;
        } else {
            children.push(self.identifier(&[TokenKind::KwIn])?.into());
        }
        self.expect(TokenKind::KwIn, &block_sync(), &mut children)?;
        children.push(self.expression(false)?.into());
        self.expect(TokenKind::DotDot, &block_sync(), &mut children)?;
        children.push(self.expression(false)?.into());
        children.push(self.block()?.into());
        self.node(SyntaxKind::ForExpression, children)
    }

    fn logical_or(&mut self, allow_record: bool) -> ParseResult<GreenNode> {
        self.binary(
            SyntaxKind::LogicalOr,
            allow_record,
            &[TokenKind::LogicalOr],
            Self::logical_and,
        )
    }

    fn logical_and(&mut self, allow_record: bool) -> ParseResult<GreenNode> {
        self.binary(
            SyntaxKind::LogicalAnd,
            allow_record,
            &[TokenKind::LogicalAnd],
            Self::equality,
        )
    }

    fn equality(&mut self, allow_record: bool) -> ParseResult<GreenNode> {
        self.binary(
            SyntaxKind::Equality,
            allow_record,
            &[TokenKind::EqualEqual, TokenKind::BangEqual],
            Self::comparison,
        )
    }

    fn comparison(&mut self, allow_record: bool) -> ParseResult<GreenNode> {
        self.binary(
            SyntaxKind::Comparison,
            allow_record,
            &[
                TokenKind::Less,
                TokenKind::LessEqual,
                TokenKind::Greater,
                TokenKind::GreaterEqual,
            ],
            Self::bit_or,
        )
    }

    fn bit_or(&mut self, allow_record: bool) -> ParseResult<GreenNode> {
        self.binary(
            SyntaxKind::BitOr,
            allow_record,
            &[TokenKind::Pipe],
            Self::bit_xor,
        )
    }

    fn bit_xor(&mut self, allow_record: bool) -> ParseResult<GreenNode> {
        self.binary(
            SyntaxKind::BitXor,
            allow_record,
            &[TokenKind::Caret],
            Self::bit_and,
        )
    }

    fn bit_and(&mut self, allow_record: bool) -> ParseResult<GreenNode> {
        self.binary(
            SyntaxKind::BitAnd,
            allow_record,
            &[TokenKind::Ampersand],
            Self::shift,
        )
    }

    fn shift(&mut self, allow_record: bool) -> ParseResult<GreenNode> {
        self.binary(
            SyntaxKind::Shift,
            allow_record,
            &[TokenKind::ShiftLeft, TokenKind::ShiftRight],
            Self::additive,
        )
    }

    fn additive(&mut self, allow_record: bool) -> ParseResult<GreenNode> {
        self.binary(
            SyntaxKind::Additive,
            allow_record,
            &[TokenKind::Plus, TokenKind::Minus],
            Self::multiplicative,
        )
    }

    fn multiplicative(&mut self, allow_record: bool) -> ParseResult<GreenNode> {
        self.binary(
            SyntaxKind::Multiplicative,
            allow_record,
            &[TokenKind::Star, TokenKind::Slash, TokenKind::Percent],
            Self::unary,
        )
    }

    fn binary(
        &mut self,
        kind: SyntaxKind,
        allow_record: bool,
        operators: &[TokenKind],
        operand: fn(&mut Self, bool) -> ParseResult<GreenNode>,
    ) -> ParseResult<GreenNode> {
        let mut children = vec![operand(self, allow_record)?.into()];
        while self.at_any(operators) {
            self.bump(&mut children)?;
            children.push(operand(self, allow_record)?.into());
        }
        self.node(kind, children)
    }

    fn unary(&mut self, allow_record: bool) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        while self.at_any(&[
            TokenKind::Bang,
            TokenKind::Minus,
            TokenKind::Tilde,
            TokenKind::KwTake,
        ]) {
            self.bump(&mut children)?;
        }
        children.push(self.postfix(allow_record)?.into());
        self.node(SyntaxKind::Unary, children)
    }

    fn postfix(&mut self, allow_record: bool) -> ParseResult<GreenNode> {
        let mut children = vec![self.primary(allow_record)?.into()];
        loop {
            let suffix = match self.current_kind() {
                Some(TokenKind::LeftParen) => self.call_suffix()?,
                Some(TokenKind::Dot) => self.field_suffix()?,
                Some(TokenKind::LeftBracket) => self.index_suffix()?,
                Some(TokenKind::Question) => self.try_suffix()?,
                _ => break,
            };
            children.push(suffix.into());
        }
        self.node(SyntaxKind::Postfix, children)
    }

    fn call_suffix(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.bump(&mut children)?;
        if !self.at(TokenKind::RightParen) {
            children.push(self.argument_list()?.into());
        }
        self.expect(TokenKind::RightParen, &[], &mut children)?;
        self.node(SyntaxKind::CallSuffix, children)
    }

    fn argument_list(&mut self) -> ParseResult<GreenNode> {
        let mut children = vec![self.argument()?.into()];
        while self.at(TokenKind::Comma) {
            self.bump(&mut children)?;
            if self.at(TokenKind::RightParen) {
                break;
            }
            children.push(self.argument()?.into());
        }
        self.node(SyntaxKind::ArgumentList, children)
    }

    fn argument(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        if self.at(TokenKind::KwInout) {
            self.bump(&mut children)?;
        }
        children.push(self.expression(true)?.into());
        self.node(SyntaxKind::Argument, children)
    }

    fn field_suffix(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.bump(&mut children)?;
        children.push(self.identifier(&[])?.into());
        self.node(SyntaxKind::FieldSuffix, children)
    }

    fn index_suffix(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.bump(&mut children)?;
        children.push(self.expression(true)?.into());
        self.expect(TokenKind::RightBracket, &[], &mut children)?;
        self.node(SyntaxKind::IndexSuffix, children)
    }

    fn try_suffix(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.bump(&mut children)?;
        self.node(SyntaxKind::TrySuffix, children)
    }

    fn primary(&mut self, allow_record: bool) -> ParseResult<GreenNode> {
        let child = match self.current_kind() {
            Some(
                TokenKind::IntegerLiteral
                | TokenKind::FloatLiteral
                | TokenKind::CharacterLiteral
                | TokenKind::TextLiteral
                | TokenKind::KwTrue
                | TokenKind::KwFalse,
            ) => self.literal()?,
            Some(TokenKind::Identifier) => self.path_primary(allow_record)?,
            Some(TokenKind::LeftParen) => self.tuple_or_group()?,
            Some(TokenKind::LeftBracket) => self.array_expression()?,
            Some(TokenKind::LeftBrace) => self.block()?,
            Some(TokenKind::Question) => self.typed_hole()?,
            Some(TokenKind::KwAssert | TokenKind::KwPanic) => {
                let mut children = Vec::new();
                self.bump(&mut children)?;
                self.expect(
                    TokenKind::LeftParen,
                    &[TokenKind::RightParen],
                    &mut children,
                )?;
                children.push(self.expression(true)?.into());
                self.expect(TokenKind::RightParen, &[], &mut children)?;
                return self.node(SyntaxKind::Primary, children);
            }
            _ => {
                let mut recovery = Vec::new();
                self.expect(
                    TokenKind::Identifier,
                    &[
                        TokenKind::Comma,
                        TokenKind::Semicolon,
                        TokenKind::RightParen,
                        TokenKind::RightBracket,
                        TokenKind::RightBrace,
                        TokenKind::FatArrow,
                        TokenKind::Eof,
                    ],
                    &mut recovery,
                )?;
                self.node(SyntaxKind::PathPrimary, recovery)?
            }
        };
        self.node(SyntaxKind::Primary, vec![child.into()])
    }

    fn path_primary(&mut self, allow_record: bool) -> ParseResult<GreenNode> {
        let mut children = vec![self.path(false)?.into()];
        if allow_record && self.at(TokenKind::LeftBrace) {
            children.push(self.record_initializer()?.into());
        }
        self.node(SyntaxKind::PathPrimary, children)
    }

    fn record_initializer(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.bump(&mut children)?;
        if !self.at(TokenKind::RightBrace) {
            children.push(self.field_init()?.into());
            while self.at(TokenKind::Comma) {
                self.bump(&mut children)?;
                if self.at(TokenKind::RightBrace) {
                    break;
                }
                children.push(self.field_init()?.into());
            }
        }
        self.expect(TokenKind::RightBrace, &[], &mut children)?;
        self.node(SyntaxKind::RecordInitializer, children)
    }

    fn field_init(&mut self) -> ParseResult<GreenNode> {
        let mut children = vec![
            self.identifier(&[TokenKind::Colon, TokenKind::Comma, TokenKind::RightBrace])?
                .into(),
        ];
        if self.at(TokenKind::Colon) {
            self.bump(&mut children)?;
            children.push(self.expression(true)?.into());
        }
        self.node(SyntaxKind::FieldInit, children)
    }

    fn tuple_or_group(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.bump(&mut children)?;
        if !self.at(TokenKind::RightParen) {
            children.push(self.expression(true)?.into());
            if self.at(TokenKind::Comma) {
                self.bump(&mut children)?;
                while !self.at_any(&[TokenKind::RightParen, TokenKind::Eof]) {
                    children.push(self.expression(true)?.into());
                    if !self.at(TokenKind::Comma) {
                        break;
                    }
                    self.bump(&mut children)?;
                }
            }
        }
        self.expect(TokenKind::RightParen, &[], &mut children)?;
        self.node(SyntaxKind::TupleOrGroup, children)
    }

    fn array_expression(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.bump(&mut children)?;
        if !self.at(TokenKind::RightBracket) {
            children.push(self.expression(true)?.into());
            if self.at(TokenKind::Semicolon) {
                self.bump(&mut children)?;
                let mut literal = Vec::new();
                self.expect(
                    TokenKind::IntegerLiteral,
                    &[TokenKind::RightBracket],
                    &mut literal,
                )?;
                children.push(self.node(SyntaxKind::IntegerLiteral, literal)?.into());
                self.expect(TokenKind::RightBracket, &[], &mut children)?;
                return self.node(SyntaxKind::ArrayRepeatExpression, children);
            }
            while self.at(TokenKind::Comma) {
                self.bump(&mut children)?;
                if self.at(TokenKind::RightBracket) {
                    break;
                }
                children.push(self.expression(true)?.into());
            }
        }
        self.expect(TokenKind::RightBracket, &[], &mut children)?;
        self.node(SyntaxKind::ArrayExpression, children)
    }

    fn typed_hole(&mut self) -> ParseResult<GreenNode> {
        self.has_typed_hole = true;
        let mut children = Vec::new();
        self.bump(&mut children)?;
        if self.at(TokenKind::Identifier) {
            children.push(self.identifier(&[])?.into());
        }
        self.node(SyntaxKind::TypedHole, children)
    }

    fn pattern(&mut self) -> ParseResult<GreenNode> {
        self.nested(|parser| parser.pattern_inner())
    }

    fn pattern_inner(&mut self) -> ParseResult<GreenNode> {
        if self.at(TokenKind::Underscore) {
            let mut children = Vec::new();
            self.bump(&mut children)?;
            return self.node(SyntaxKind::Pattern, children);
        }
        let child = match self.current_kind() {
            Some(
                TokenKind::IntegerLiteral
                | TokenKind::FloatLiteral
                | TokenKind::CharacterLiteral
                | TokenKind::TextLiteral
                | TokenKind::KwTrue
                | TokenKind::KwFalse,
            ) => self.literal()?,
            Some(TokenKind::LeftParen) => self.tuple_pattern()?,
            Some(TokenKind::Identifier) => {
                let (segments, after) = self.path_lookahead();
                if after == Some(TokenKind::LeftBrace) {
                    self.record_pattern()?
                } else if segments > 1 {
                    self.variant_pattern()?
                } else {
                    self.identifier(&[])?
                }
            }
            _ => {
                let mut children = Vec::new();
                self.expect(
                    TokenKind::Underscore,
                    &[TokenKind::Comma, TokenKind::FatArrow, TokenKind::Assign],
                    &mut children,
                )?;
                return self.node(SyntaxKind::Pattern, children);
            }
        };
        self.node(SyntaxKind::Pattern, vec![child.into()])
    }

    fn tuple_pattern(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.bump(&mut children)?;
        if !self.at(TokenKind::RightParen) {
            children.push(self.pattern()?.into());
            self.expect(TokenKind::Comma, &[TokenKind::RightParen], &mut children)?;
            while !self.at_any(&[TokenKind::RightParen, TokenKind::Eof]) {
                children.push(self.pattern()?.into());
                if !self.at(TokenKind::Comma) {
                    break;
                }
                self.bump(&mut children)?;
            }
        }
        self.expect(TokenKind::RightParen, &[], &mut children)?;
        self.node(SyntaxKind::TuplePattern, children)
    }

    fn variant_pattern(&mut self) -> ParseResult<GreenNode> {
        let mut children = vec![self.qualified_path()?.into()];
        if self.at(TokenKind::LeftParen) {
            self.bump(&mut children)?;
            if !self.at(TokenKind::RightParen) {
                children.push(self.pattern()?.into());
                while self.at(TokenKind::Comma) {
                    self.bump(&mut children)?;
                    if self.at(TokenKind::RightParen) {
                        break;
                    }
                    children.push(self.pattern()?.into());
                }
            }
            self.expect(TokenKind::RightParen, &[], &mut children)?;
        }
        self.node(SyntaxKind::VariantPattern, children)
    }

    fn record_pattern(&mut self) -> ParseResult<GreenNode> {
        let mut children = vec![self.path(false)?.into()];
        self.expect(
            TokenKind::LeftBrace,
            &[TokenKind::RightBrace],
            &mut children,
        )?;
        if !self.at(TokenKind::RightBrace) {
            if self.at(TokenKind::DotDot) {
                children.push(self.record_rest_pattern()?.into());
                if self.at(TokenKind::Comma) {
                    self.bump(&mut children)?;
                }
            } else {
                children.push(self.field_pattern()?.into());
                while self.at(TokenKind::Comma) {
                    self.bump(&mut children)?;
                    if self.at(TokenKind::RightBrace) {
                        break;
                    }
                    if self.at(TokenKind::DotDot) {
                        children.push(self.record_rest_pattern()?.into());
                        if self.at(TokenKind::Comma) {
                            self.bump(&mut children)?;
                        }
                        break;
                    }
                    children.push(self.field_pattern()?.into());
                }
            }
        }
        self.expect(TokenKind::RightBrace, &[], &mut children)?;
        self.node(SyntaxKind::RecordPattern, children)
    }

    fn record_rest_pattern(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.expect(TokenKind::DotDot, &[TokenKind::RightBrace], &mut children)?;
        self.node(SyntaxKind::RecordRestPattern, children)
    }

    fn field_pattern(&mut self) -> ParseResult<GreenNode> {
        let mut children = vec![
            self.identifier(&[TokenKind::Colon, TokenKind::Comma, TokenKind::RightBrace])?
                .into(),
        ];
        if self.at(TokenKind::Colon) {
            self.bump(&mut children)?;
            children.push(self.pattern()?.into());
        }
        self.node(SyntaxKind::FieldPattern, children)
    }

    fn place(&mut self) -> ParseResult<GreenNode> {
        let mut children = vec![
            self.identifier(&[TokenKind::Dot, TokenKind::LeftBracket, TokenKind::Assign])?
                .into(),
        ];
        loop {
            if self.at(TokenKind::Dot) {
                self.bump(&mut children)?;
                children.push(
                    self.identifier(&[TokenKind::Dot, TokenKind::LeftBracket, TokenKind::Assign])?
                        .into(),
                );
            } else if self.at(TokenKind::LeftBracket) {
                self.bump(&mut children)?;
                children.push(self.expression(true)?.into());
                self.expect(TokenKind::RightBracket, &[TokenKind::Assign], &mut children)?;
            } else {
                break;
            }
        }
        self.node(SyntaxKind::Place, children)
    }

    fn type_node(&mut self) -> ParseResult<GreenNode> {
        self.nested(|parser| {
            let child = if parser.at(TokenKind::KwFn) {
                parser.function_type()?
            } else {
                parser.primary_type()?
            };
            parser.node(SyntaxKind::Type, vec![child.into()])
        })
    }

    fn function_type(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.bump(&mut children)?;
        self.expect(
            TokenKind::LeftParen,
            &[TokenKind::RightParen],
            &mut children,
        )?;
        if !self.at(TokenKind::RightParen) {
            children.push(self.parameter_type_list()?.into());
        }
        self.expect(
            TokenKind::RightParen,
            &[TokenKind::ThinArrow],
            &mut children,
        )?;
        self.expect(TokenKind::ThinArrow, &[], &mut children)?;
        children.push(self.type_node()?.into());
        if self.at(TokenKind::Bang) {
            children.push(self.effect_clause()?.into());
        }
        self.node(SyntaxKind::FunctionType, children)
    }

    fn parameter_type_list(&mut self) -> ParseResult<GreenNode> {
        let mut children = vec![self.parameter_type()?.into()];
        while self.at(TokenKind::Comma) {
            self.bump(&mut children)?;
            if self.at(TokenKind::RightParen) {
                break;
            }
            children.push(self.parameter_type()?.into());
        }
        self.node(SyntaxKind::ParameterTypeList, children)
    }

    fn parameter_type(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        if self.starts_access_mode() {
            children.push(self.access_mode()?.into());
        }
        children.push(self.type_node()?.into());
        self.node(SyntaxKind::ParameterType, children)
    }

    fn primary_type(&mut self) -> ParseResult<GreenNode> {
        match self.current_kind() {
            Some(TokenKind::Identifier) => {
                let mut children = vec![self.path(false)?.into()];
                if self.at(TokenKind::Less) {
                    children.push(self.type_arguments()?.into());
                }
                self.node(SyntaxKind::PrimaryType, children)
            }
            Some(TokenKind::LeftParen) => {
                let child = self.tuple_type()?;
                self.node(SyntaxKind::PrimaryType, vec![child.into()])
            }
            Some(TokenKind::LeftBracket) => {
                let child = self.array_type()?;
                self.node(SyntaxKind::PrimaryType, vec![child.into()])
            }
            Some(TokenKind::Underscore) => {
                let mut children = Vec::new();
                self.bump(&mut children)?;
                self.node(SyntaxKind::PrimaryType, children)
            }
            _ => {
                let mut children = Vec::new();
                self.expect(
                    TokenKind::Identifier,
                    &[TokenKind::Comma, TokenKind::RightParen, TokenKind::Greater],
                    &mut children,
                )?;
                self.node(SyntaxKind::PrimaryType, children)
            }
        }
    }

    fn type_arguments(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.bump(&mut children)?;
        children.push(self.type_node()?.into());
        while self.at(TokenKind::Comma) {
            self.bump(&mut children)?;
            if self.at_greater_close() {
                break;
            }
            children.push(self.type_node()?.into());
        }
        self.expect_greater(&[], &mut children)?;
        self.node(SyntaxKind::TypeArguments, children)
    }

    fn tuple_type(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.bump(&mut children)?;
        if !self.at(TokenKind::RightParen) {
            children.push(self.type_node()?.into());
            self.expect(TokenKind::Comma, &[TokenKind::RightParen], &mut children)?;
            while !self.at_any(&[TokenKind::RightParen, TokenKind::Eof]) {
                children.push(self.type_node()?.into());
                if !self.at(TokenKind::Comma) {
                    break;
                }
                self.bump(&mut children)?;
            }
        }
        self.expect(TokenKind::RightParen, &[], &mut children)?;
        self.node(SyntaxKind::TupleType, children)
    }

    fn array_type(&mut self) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.bump(&mut children)?;
        children.push(self.type_node()?.into());
        self.expect(TokenKind::Semicolon, &[], &mut children)?;
        let mut literal = Vec::new();
        self.expect(
            TokenKind::IntegerLiteral,
            &[TokenKind::RightBracket],
            &mut literal,
        )?;
        children.push(self.node(SyntaxKind::IntegerLiteral, literal)?.into());
        self.expect(TokenKind::RightBracket, &[], &mut children)?;
        self.node(SyntaxKind::ArrayType, children)
    }

    fn type_list(&mut self) -> ParseResult<GreenNode> {
        let mut children = vec![self.type_node()?.into()];
        while self.at(TokenKind::Comma) && self.nth_kind(1) != Some(TokenKind::RightParen) {
            self.bump(&mut children)?;
            children.push(self.type_node()?.into());
        }
        self.node(SyntaxKind::TypeList, children)
    }

    fn literal(&mut self) -> ParseResult<GreenNode> {
        let kind = match self.current_kind() {
            Some(TokenKind::IntegerLiteral) => Some(SyntaxKind::IntegerLiteral),
            Some(TokenKind::FloatLiteral) => Some(SyntaxKind::FloatLiteral),
            Some(TokenKind::CharacterLiteral) => Some(SyntaxKind::CharLiteral),
            Some(TokenKind::TextLiteral) => Some(SyntaxKind::TextLiteral),
            _ => None,
        };
        let mut token = Vec::new();
        self.bump(&mut token)?;
        let children = if let Some(kind) = kind {
            vec![self.node(kind, token)?.into()]
        } else {
            token
        };
        self.node(SyntaxKind::Literal, children)
    }

    fn path(&mut self, stop_before_use_group: bool) -> ParseResult<GreenNode> {
        let mut children = vec![self.identifier(&[TokenKind::PathSeparator])?.into()];
        while self.at(TokenKind::PathSeparator) {
            if stop_before_use_group && self.nth_kind(1) == Some(TokenKind::LeftBrace) {
                break;
            }
            self.bump(&mut children)?;
            children.push(self.identifier(&[])?.into());
        }
        self.node(SyntaxKind::Path, children)
    }

    fn qualified_path(&mut self) -> ParseResult<GreenNode> {
        let mut children = vec![self.identifier(&[TokenKind::PathSeparator])?.into()];
        self.expect(TokenKind::PathSeparator, &[], &mut children)?;
        children.push(self.identifier(&[])?.into());
        while self.at(TokenKind::PathSeparator) {
            self.bump(&mut children)?;
            children.push(self.identifier(&[])?.into());
        }
        self.node(SyntaxKind::QualifiedPath, children)
    }

    fn identifier(&mut self, sync: &[TokenKind]) -> ParseResult<GreenNode> {
        let mut children = Vec::new();
        self.expect(TokenKind::Identifier, sync, &mut children)?;
        self.node(SyntaxKind::Identifier, children)
    }

    fn expect(
        &mut self,
        expected: TokenKind,
        sync: &[TokenKind],
        children: &mut Vec<GreenElement>,
    ) -> ParseResult<()> {
        if self.at(expected) {
            return self.bump(children);
        }
        if !self.at_any(sync) && !self.at(TokenKind::Eof) {
            self.skip_to_expected_or_sync(expected, sync, children)?;
            if self.at(expected) {
                return self.bump(children);
            }
        }
        self.insert_missing(expected, children)
    }

    fn expect_greater(
        &mut self,
        sync: &[TokenKind],
        children: &mut Vec<GreenElement>,
    ) -> ParseResult<()> {
        if self.at_greater_close() {
            return self.bump_greater(children);
        }
        self.expect(TokenKind::Greater, sync, children)
    }

    fn insert_missing(
        &mut self,
        expected: TokenKind,
        children: &mut Vec<GreenElement>,
    ) -> ParseResult<()> {
        self.charge_operation()?;
        let span = self.current_span();
        self.diagnostics.push(ParseDiagnostic {
            code: PARSER_EXPECTED_TOKEN_DIAGNOSTIC,
            span: ByteSpan {
                start: span.start,
                end: span.start,
            },
            expected: Some(expected),
            found: self.current_kind(),
        });
        self.recovered = true;
        children.push(self.token(LeafKind::Missing(expected), "")?.into());
        Ok(())
    }

    fn skip_to_expected_or_sync(
        &mut self,
        expected: TokenKind,
        sync: &[TokenKind],
        children: &mut Vec<GreenElement>,
    ) -> ParseResult<()> {
        let start = self.current_span().start;
        let found = self.current_kind();
        let mut end = start;
        let mut skipped = Vec::new();
        while !self.at(expected) && !self.at_any(sync) && !self.at(TokenKind::Eof) {
            end = self.current_span().end;
            self.bump_skipped(&mut skipped)?;
        }
        children.push(self.error_node(skipped)?.into());
        self.diagnostics.push(ParseDiagnostic {
            code: PARSER_UNEXPECTED_TOKEN_DIAGNOSTIC,
            span: ByteSpan { start, end },
            expected: None,
            found,
        });
        self.recovered = true;
        Ok(())
    }

    fn skip_until(
        &mut self,
        sync: &[TokenKind],
        children: &mut Vec<GreenElement>,
    ) -> ParseResult<()> {
        let start = self.current_span().start;
        let found = self.current_kind();
        let mut end = start;
        let mut skipped = Vec::new();
        while !self.at_any(sync) && !self.at(TokenKind::Eof) {
            end = self.current_span().end;
            self.bump_skipped(&mut skipped)?;
        }
        if skipped.is_empty() && !self.at(TokenKind::Eof) {
            end = self.current_span().end;
            self.bump_skipped(&mut skipped)?;
        }
        children.push(self.error_node(skipped)?.into());
        self.diagnostics.push(ParseDiagnostic {
            code: PARSER_UNEXPECTED_TOKEN_DIAGNOSTIC,
            span: ByteSpan { start, end },
            expected: None,
            found,
        });
        self.recovered = true;
        Ok(())
    }

    fn error_node(&mut self, children: Vec<GreenElement>) -> ParseResult<GreenNode> {
        self.construct_node(crate::NodeKind::Error, children)
    }

    fn node(&mut self, kind: SyntaxKind, children: Vec<GreenElement>) -> ParseResult<GreenNode> {
        self.construct_node(crate::NodeKind::Syntax(kind), children)
    }

    fn construct_node(
        &mut self,
        kind: crate::NodeKind,
        mut children: Vec<GreenElement>,
    ) -> ParseResult<GreenNode> {
        self.charge_operation()?;
        if self.nodes >= self.limits.max_nodes {
            return Err(self.budget());
        }
        self.nodes += 1;
        if children.len() == 1 && matches!(children[0], GreenElement::Node(_)) {
            return Ok(GreenNode::new(kind, children, self.limits.tree)?);
        }
        for child in &mut children {
            if let GreenElement::Node(node) = child
                && node.is_chain()
            {
                use std::hash::Hasher;
                let mut hasher = std::collections::hash_map::DefaultHasher::new();
                node.hash_chain(&mut hasher);
                use std::collections::hash_map::Entry;
                match self.chains.entry(hasher.finish()) {
                    Entry::Occupied(entry) if entry.get().same_chain(node) => {
                        *node = entry.get().clone()
                    }
                    Entry::Vacant(entry) => {
                        entry.insert(node.clone());
                    }
                    Entry::Occupied(_) => {}
                }
            }
        }
        // Cache position-free small subtrees; logical node/element budgets
        // still count every source occurrence before sharing storage.
        if children.len() <= 4
            && children
                .iter()
                .try_fold(0usize, |width, child| width.checked_add(child.text_len()))
                .is_some_and(|width| width <= 128)
        {
            use std::hash::{Hash, Hasher};
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            kind.hash(&mut hasher);
            children.hash(&mut hasher);
            use std::collections::hash_map::Entry;
            return match self.small_nodes.entry(hasher.finish()) {
                Entry::Occupied(entry)
                    if entry.get().kind() == kind && entry.get().children_equal(&children) =>
                {
                    Ok(entry.get().clone())
                }
                // A hash collision changes only the reuse opportunity.
                Entry::Occupied(_) => Ok(GreenNode::new(kind, children, self.limits.tree)?),
                Entry::Vacant(entry) => {
                    let node = GreenNode::new(kind, children, self.limits.tree)?;
                    entry.insert(node.clone());
                    Ok(node)
                }
            };
        }
        Ok(GreenNode::new(kind, children, self.limits.tree)?)
    }

    fn nested<T>(&mut self, parse: impl FnOnce(&mut Self) -> ParseResult<T>) -> ParseResult<T> {
        if self.depth >= self.limits.max_depth {
            return Err(self.budget());
        }
        self.depth += 1;
        let result = parse(self);
        self.depth -= 1;
        result
    }

    fn charge_operation(&mut self) -> ParseResult<()> {
        if self.operations >= self.limits.max_operations {
            return Err(self.budget());
        }
        self.operations += 1;
        Ok(())
    }

    fn budget(&self) -> Stop {
        Stop::Budget {
            span: self.current_span(),
            found: self.current_kind(),
        }
    }

    fn bump(&mut self, children: &mut Vec<GreenElement>) -> ParseResult<()> {
        self.charge_operation()?;
        if let Some(span) = self.pending_greater.take() {
            children.push(
                self.token(
                    LeafKind::Token(TokenKind::Greater),
                    &self.text[span.start..span.end],
                )?
                .into(),
            );
            return Ok(());
        }
        let token_index = self.token_index();
        let items = self.items;
        for item in &items[self.index..token_index] {
            children.push(self.element(item, false)?);
        }
        let item = &self.items[token_index];
        children.push(self.element(item, false)?);
        self.index = token_index + 1;
        Ok(())
    }

    fn bump_greater(&mut self, children: &mut Vec<GreenElement>) -> ParseResult<()> {
        if self.at(TokenKind::Greater) {
            return self.bump(children);
        }
        self.charge_operation()?;
        let token_index = self.token_index();
        let items = self.items;
        for item in &items[self.index..token_index] {
            children.push(self.element(item, false)?);
        }
        let item = &self.items[token_index];
        debug_assert_eq!(item.kind, LexicalKind::Token(TokenKind::ShiftRight));
        let midpoint = item.span.start + 1;
        children.push(
            self.token(
                LeafKind::Token(TokenKind::Greater),
                &self.text[item.span.start..midpoint],
            )?
            .into(),
        );
        self.pending_greater = Some(ByteSpan {
            start: midpoint,
            end: item.span.end,
        });
        self.index = token_index + 1;
        Ok(())
    }

    fn bump_skipped(&mut self, children: &mut Vec<GreenElement>) -> ParseResult<()> {
        self.charge_operation()?;
        if let Some(span) = self.pending_greater.take() {
            children.push(
                self.token(
                    LeafKind::Skipped(TokenKind::Greater),
                    &self.text[span.start..span.end],
                )?
                .into(),
            );
            return Ok(());
        }
        let token_index = self.token_index();
        let items = self.items;
        for item in &items[self.index..token_index] {
            children.push(self.element(item, false)?);
        }
        let item = &self.items[token_index];
        children.push(self.element(item, true)?);
        self.index = token_index + 1;
        Ok(())
    }

    fn element(&mut self, item: &LexicalItem, skipped: bool) -> Result<GreenElement, TreeError> {
        let kind = match item.kind {
            LexicalKind::Token(kind) if skipped => LeafKind::Skipped(kind),
            LexicalKind::Token(kind) => LeafKind::Token(kind),
            LexicalKind::Trivia(kind) => LeafKind::Trivia(kind),
        };
        Ok(self
            .token(kind, &self.text[item.span.start..item.span.end])?
            .into())
    }

    fn token_index(&self) -> usize {
        self.items[self.index..]
            .iter()
            .position(|item| matches!(item.kind, LexicalKind::Token(_)))
            .map_or(self.items.len() - 1, |relative| self.index + relative)
    }

    fn current_kind(&self) -> Option<TokenKind> {
        if self.pending_greater.is_some() {
            return Some(TokenKind::Greater);
        }
        match self.items.get(self.token_index())?.kind {
            LexicalKind::Token(kind) => Some(kind),
            LexicalKind::Trivia(_) => None,
        }
    }

    fn current_span(&self) -> ByteSpan {
        self.pending_greater
            .unwrap_or_else(|| self.items[self.token_index()].span)
    }

    fn nth_kind(&self, mut nth: usize) -> Option<TokenKind> {
        if self.pending_greater.is_some() {
            if nth == 0 {
                return Some(TokenKind::Greater);
            }
            nth -= 1;
        }
        self.items[self.index..]
            .iter()
            .filter_map(|item| match item.kind {
                LexicalKind::Token(kind) => Some(kind),
                LexicalKind::Trivia(_) => None,
            })
            .nth(nth)
    }

    fn at(&self, kind: TokenKind) -> bool {
        self.current_kind() == Some(kind)
    }

    fn at_any(&self, kinds: &[TokenKind]) -> bool {
        self.current_kind()
            .is_some_and(|kind| kinds.contains(&kind))
    }

    fn at_greater_close(&self) -> bool {
        self.at_any(&[TokenKind::Greater, TokenKind::ShiftRight])
    }

    fn starts_item(&self) -> bool {
        self.at_any(&[
            TokenKind::KwStruct,
            TokenKind::KwEnum,
            TokenKind::KwType,
            TokenKind::KwConst,
            TokenKind::KwFn,
        ]) || (self.at(TokenKind::KwPub)
            && matches!(
                self.nth_kind(1),
                Some(
                    TokenKind::KwStruct
                        | TokenKind::KwEnum
                        | TokenKind::KwType
                        | TokenKind::KwConst
                        | TokenKind::KwFn
                )
            ))
    }

    fn starts_access_mode(&self) -> bool {
        self.at_any(&[TokenKind::KwRead, TokenKind::KwInout, TokenKind::KwTake])
    }

    fn starts_expression(&self) -> bool {
        self.at_any(&[
            TokenKind::Identifier,
            TokenKind::IntegerLiteral,
            TokenKind::FloatLiteral,
            TokenKind::CharacterLiteral,
            TokenKind::TextLiteral,
            TokenKind::KwTrue,
            TokenKind::KwFalse,
            TokenKind::KwIf,
            TokenKind::KwMatch,
            TokenKind::KwLoop,
            TokenKind::KwWhile,
            TokenKind::KwFor,
            TokenKind::KwAssert,
            TokenKind::KwPanic,
            TokenKind::KwTake,
            TokenKind::LeftParen,
            TokenKind::LeftBracket,
            TokenKind::LeftBrace,
            TokenKind::Question,
            TokenKind::Bang,
            TokenKind::Minus,
            TokenKind::Tilde,
        ])
    }

    fn starts_pattern(&self) -> bool {
        self.at_any(&[
            TokenKind::Underscore,
            TokenKind::Identifier,
            TokenKind::IntegerLiteral,
            TokenKind::FloatLiteral,
            TokenKind::CharacterLiteral,
            TokenKind::TextLiteral,
            TokenKind::KwTrue,
            TokenKind::KwFalse,
            TokenKind::LeftParen,
        ])
    }

    fn at_effect_name(&self) -> bool {
        if self.at(TokenKind::KwPanic) {
            return true;
        }
        let item = &self.items[self.token_index()];
        matches!(
            item.value.as_ref(),
            Some(NormalizedValue::Identifier(value)) if value.as_ref() == "io" || value.as_ref() == "alloc"
        )
    }

    fn path_lookahead(&self) -> (usize, Option<TokenKind>) {
        let mut offset = 0;
        let mut segments = 0;
        if self.nth_kind(offset) == Some(TokenKind::Identifier) {
            segments = 1;
            offset += 1;
        }
        while self.nth_kind(offset) == Some(TokenKind::PathSeparator)
            && self.nth_kind(offset + 1) == Some(TokenKind::Identifier)
        {
            segments += 1;
            offset += 2;
        }
        (segments, self.nth_kind(offset))
    }

    fn looks_like_assignment(&self) -> bool {
        if self.nth_kind(0) != Some(TokenKind::Identifier) {
            return false;
        }
        let mut offset = 1;
        loop {
            if self.nth_kind(offset) == Some(TokenKind::Dot)
                && self.nth_kind(offset + 1) == Some(TokenKind::Identifier)
            {
                offset += 2;
                continue;
            }
            if self.nth_kind(offset) == Some(TokenKind::LeftBracket) {
                let mut round = 0usize;
                let mut square = 1usize;
                let mut curly = 0usize;
                offset += 1;
                while let Some(kind) = self.nth_kind(offset) {
                    match kind {
                        TokenKind::LeftParen => round += 1,
                        TokenKind::RightParen => round = round.saturating_sub(1),
                        TokenKind::LeftBracket => square += 1,
                        TokenKind::RightBracket => {
                            square -= 1;
                            offset += 1;
                            if square == 0 {
                                break;
                            }
                            continue;
                        }
                        TokenKind::LeftBrace => curly += 1,
                        TokenKind::RightBrace => curly = curly.saturating_sub(1),
                        TokenKind::Eof => return false,
                        _ => {}
                    }
                    offset += 1;
                }
                if square != 0 || round != 0 || curly != 0 {
                    return false;
                }
                continue;
            }
            break;
        }
        self.nth_kind(offset) == Some(TokenKind::Assign)
    }
    fn token(&mut self, kind: LeafKind, text: &'a str) -> Result<GreenToken, TreeError> {
        if let Some(token) = self.tokens.get(&(kind, text)) {
            return Ok(token.clone());
        }
        let token = GreenToken::new(kind, text)?;
        self.tokens.insert((kind, text), token.clone());
        Ok(token)
    }
}

fn block_sync() -> Vec<TokenKind> {
    vec![
        TokenKind::KwLet,
        TokenKind::KwVar,
        TokenKind::KwReturn,
        TokenKind::KwBreak,
        TokenKind::KwContinue,
        TokenKind::Identifier,
        TokenKind::IntegerLiteral,
        TokenKind::FloatLiteral,
        TokenKind::CharacterLiteral,
        TokenKind::TextLiteral,
        TokenKind::KwTrue,
        TokenKind::KwFalse,
        TokenKind::KwIf,
        TokenKind::KwMatch,
        TokenKind::KwLoop,
        TokenKind::KwWhile,
        TokenKind::KwFor,
        TokenKind::KwAssert,
        TokenKind::KwPanic,
        TokenKind::KwTake,
        TokenKind::LeftParen,
        TokenKind::LeftBracket,
        TokenKind::LeftBrace,
        TokenKind::Question,
        TokenKind::Bang,
        TokenKind::Minus,
        TokenKind::Tilde,
        TokenKind::RightBrace,
        TokenKind::Eof,
    ]
}

fn fallback_tree(
    text: &str,
    items: &[LexicalItem],
    limits: TreeLimits,
) -> Result<GreenNode, TreeError> {
    let mut error_children = Vec::new();
    let mut root_children = Vec::new();
    for item in items {
        match item.kind {
            LexicalKind::Token(TokenKind::Eof) => {
                root_children.push(
                    GreenNode::new(
                        crate::NodeKind::Error,
                        std::mem::take(&mut error_children),
                        limits,
                    )?
                    .into(),
                );
                root_children.push(GreenToken::new(LeafKind::Token(TokenKind::Eof), "")?.into());
            }
            LexicalKind::Token(kind) => error_children.push(
                GreenToken::new(
                    LeafKind::Skipped(kind),
                    &text[item.span.start..item.span.end],
                )?
                .into(),
            ),
            LexicalKind::Trivia(kind) => error_children.push(
                GreenToken::new(
                    LeafKind::Trivia(kind),
                    &text[item.span.start..item.span.end],
                )?
                .into(),
            ),
        }
    }
    GreenNode::new(
        crate::NodeKind::Syntax(SyntaxKind::SourceFile),
        root_children,
        limits,
    )
}

fn parsed_source_identity(text: &str, green: &GreenNode) -> [u8; 32] {
    if green.text_len() == text.len() {
        Sha256::digest(text.as_bytes()).into()
    } else {
        // A bounded lexical stream may represent only a prefix of the source.
        Sha256::digest(green.text().as_bytes()).into()
    }
}

#[cfg(test)]
mod storage_tests {
    use super::*;

    #[test]
    fn shared_subtrees_keep_source_positions_and_logical_node_limits() {
        let text = (0..64)
            .map(|i| format!("fn func{i}() -> u64 {{ 1_u64 }}\n"))
            .collect::<String>();
        let source = SourceText::new(text.as_bytes().to_vec());
        let lexed = crate::lex(&source, crate::LexLimits::new(1 << 20)).unwrap();
        let limits = ParseLimits::new(
            1 << 20,
            1 << 20,
            256,
            TreeLimits::new(1 << 20, 1 << 20, 256),
        );
        let parsed = parse(&source, &lexed, limits).unwrap();
        assert!(parsed.is_build_accepted());
        assert_eq!(parsed.root().text(), text);
        let mut pending = vec![parsed.root().view()];
        let mut literals = Vec::new();
        while let Some(node) = pending.pop() {
            if node.kind() == crate::NodeKind::Syntax(SyntaxKind::Literal) {
                literals.push(node.clone());
            }
            pending.extend(node.children());
        }
        assert_eq!(literals.len(), 64);
        assert!(literals[0].shares_green_with(&literals[1]));
        assert_ne!(literals[0].text_range(), literals[1].text_range());
        assert_eq!(literals[0].text(), " 1_u64");
        // Each declaration has more than eight logical syntax nodes even
        // though almost all of its small green subtrees can share storage.
        let bounded = parse(
            &source,
            &lexed,
            ParseLimits::new(1 << 20, 512, 256, limits.tree),
        )
        .unwrap();
        assert!(!bounded.is_build_accepted());
        assert!(
            bounded
                .diagnostics()
                .iter()
                .any(|issue| issue.code == PARSER_RESOURCE_LIMIT_DIAGNOSTIC)
        );
    }
}
