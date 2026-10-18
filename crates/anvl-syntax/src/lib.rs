#![forbid(unsafe_code)]

use std::{error::Error, fmt};

use anvl_diagnostic::{
    Completeness as DiagnosticCompleteness, DiagnosticDraft, DiagnosticError,
    Message as DiagnosticMessage, Phase as DiagnosticPhase, Severity as DiagnosticSeverity,
};
use anvl_spec::{
    DIAGNOSTICS, SOURCE_BARE_CR_DIAGNOSTIC, SOURCE_BOM_DIAGNOSTIC,
    SOURCE_INVALID_SEQUENCE_DIAGNOSTIC,
};

mod formatter;
mod lexer;
mod parser;
mod tree;
mod view;

pub use formatter::*;
pub use lexer::*;
pub use parser::*;
pub use tree::*;
pub use view::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ByteSpan {
    pub start: usize,
    pub end: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Severity {
    Error,
    Warning,
}

impl Severity {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warning => "warning",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SourceDiagnostic {
    pub code: &'static str,
    pub severity: Severity,
    pub span: ByteSpan,
}

impl SourceDiagnostic {
    pub fn diagnostic_draft(
        self,
        key: &str,
        origin: usize,
        rule_id: &str,
        completeness: DiagnosticCompleteness,
    ) -> Result<DiagnosticDraft, DiagnosticError> {
        DiagnosticDraft::new(
            key,
            self.code,
            match self.severity {
                Severity::Error => DiagnosticSeverity::Error,
                Severity::Warning => DiagnosticSeverity::Warning,
            },
            DiagnosticPhase::Source,
            diagnostic_category(self.code)?,
            [rule_id],
            origin,
            DiagnosticMessage::new(diagnostic_category(self.code)?, [])?,
            completeness,
        )
    }
}

pub(crate) fn diagnostic_category(code: &str) -> Result<&'static str, DiagnosticError> {
    DIAGNOSTICS
        .iter()
        .find(|diagnostic| diagnostic.code == code)
        .map(|diagnostic| diagnostic.category)
        .ok_or_else(|| DiagnosticError::producer("unknown_diagnostic_code"))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SourcePosition {
    pub line: usize,
    pub column: usize,
}

impl SourcePosition {
    pub const fn human(self) -> HumanPosition {
        HumanPosition {
            line: self.line + 1,
            column: self.column + 1,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HumanPosition {
    pub line: usize,
    pub column: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PositionError {
    InvalidUtf8,
    OutOfBounds,
    NotScalarBoundary,
}

impl PositionError {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InvalidUtf8 => "invalid_utf8",
            Self::OutOfBounds => "out_of_bounds",
            Self::NotScalarBoundary => "not_scalar_boundary",
        }
    }
}

impl fmt::Display for PositionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl Error for PositionError {}

#[derive(Clone, Debug)]
pub struct SourceText {
    storage: SourceStorage,
    line_starts: Option<Box<[usize]>>,
    diagnostics: Box<[SourceDiagnostic]>,
}

#[derive(Clone, Debug)]
enum SourceStorage {
    Valid(Box<str>),
    Invalid(Box<[u8]>),
}

impl SourceText {
    pub fn new(bytes: impl Into<Vec<u8>>) -> Self {
        let bytes = bytes.into();
        let mut diagnostics = Vec::new();

        if bytes.starts_with(&[0xef, 0xbb, 0xbf]) {
            diagnostics.push(SourceDiagnostic {
                code: SOURCE_BOM_DIAGNOSTIC,
                severity: Severity::Error,
                span: ByteSpan { start: 0, end: 3 },
            });
        }

        let (storage, line_starts) = match String::from_utf8(bytes) {
            Ok(text) => {
                let starts = scan_lines(text.as_bytes(), &mut diagnostics).into_boxed_slice();
                (SourceStorage::Valid(text.into_boxed_str()), Some(starts))
            }
            Err(error) => {
                let utf8_error = error.utf8_error();
                let start = utf8_error.valid_up_to();
                let end = utf8_error
                    .error_len()
                    .map_or(error.as_bytes().len(), |_| start + 1);
                diagnostics.push(SourceDiagnostic {
                    code: SOURCE_INVALID_SEQUENCE_DIAGNOSTIC,
                    severity: Severity::Error,
                    span: ByteSpan { start, end },
                });
                (
                    SourceStorage::Invalid(error.into_bytes().into_boxed_slice()),
                    None,
                )
            }
        };

        Self {
            storage,
            line_starts,
            diagnostics: diagnostics.into_boxed_slice(),
        }
    }

    pub fn bytes(&self) -> &[u8] {
        match &self.storage {
            SourceStorage::Valid(text) => text.as_bytes(),
            SourceStorage::Invalid(bytes) => bytes,
        }
    }

    pub fn text(&self) -> Option<&str> {
        match &self.storage {
            SourceStorage::Valid(text) => Some(text),
            SourceStorage::Invalid(_) => None,
        }
    }

    pub fn diagnostics(&self) -> &[SourceDiagnostic] {
        &self.diagnostics
    }

    pub fn is_accepted(&self) -> bool {
        self.diagnostics
            .iter()
            .all(|diagnostic| diagnostic.severity != Severity::Error)
    }

    pub fn line_count(&self) -> Option<usize> {
        self.line_starts.as_ref().map(|starts| starts.len())
    }

    pub fn position(&self, offset: usize) -> Result<SourcePosition, PositionError> {
        let text = self.text().ok_or(PositionError::InvalidUtf8)?;
        if offset > self.bytes().len() {
            return Err(PositionError::OutOfBounds);
        }
        if !text.is_char_boundary(offset) {
            return Err(PositionError::NotScalarBoundary);
        }

        let starts = self
            .line_starts
            .as_ref()
            .expect("valid UTF-8 has a line map");
        let line = starts.partition_point(|start| *start <= offset) - 1;
        // ponytail: scan one line; add scalar checkpoints only if profiling justifies them.
        let column = text[starts[line]..offset].chars().count();
        Ok(SourcePosition { line, column })
    }
}

fn scan_lines(bytes: &[u8], diagnostics: &mut Vec<SourceDiagnostic>) -> Vec<usize> {
    let mut starts = vec![0];
    let mut offset = 0;
    while offset < bytes.len() {
        match bytes[offset] {
            b'\n' => {
                offset += 1;
                starts.push(offset);
            }
            b'\r' if bytes.get(offset + 1) == Some(&b'\n') => {
                offset += 2;
                starts.push(offset);
            }
            b'\r' => {
                diagnostics.push(SourceDiagnostic {
                    code: SOURCE_BARE_CR_DIAGNOSTIC,
                    severity: Severity::Warning,
                    span: ByteSpan {
                        start: offset,
                        end: offset + 1,
                    },
                });
                offset += 1;
                starts.push(offset);
            }
            _ => offset += 1,
        }
    }
    starts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_bytes_and_rejects_source_encoding_errors() {
        let bytes = vec![0xef, 0xbb, 0xbf, b'a', 0x80];
        let source = SourceText::new(bytes.clone());
        assert_eq!(source.bytes(), bytes);
        assert!(!source.is_accepted());
        assert_eq!(
            source.diagnostics(),
            [
                SourceDiagnostic {
                    code: "L1003",
                    severity: Severity::Error,
                    span: ByteSpan { start: 0, end: 3 },
                },
                SourceDiagnostic {
                    code: "L1001",
                    severity: Severity::Error,
                    span: ByteSpan { start: 4, end: 5 },
                },
            ]
        );
    }

    #[test]
    fn source_diagnostics_normalize_without_inventing_nodes() {
        let draft = SourceText::new([b'a', 0x80]).diagnostics()[0]
            .diagnostic_draft(
                "invalid_utf8",
                0,
                "SRC-001",
                DiagnosticCompleteness::complete("source_scan_finished").unwrap(),
            )
            .unwrap();
        let mut report = anvl_diagnostic::ReportBuilder::new(
            anvl_diagnostic::AuthorityContext::new(
                anvl_diagnostic::HashValue::of_bytes(b"graph"),
                anvl_diagnostic::HashValue::of_bytes(b"rules"),
                anvl_diagnostic::HashValue::of_bytes(b"diagnostics"),
                anvl_diagnostic::HashValue::of_bytes(b"schemas"),
                "core0-2026",
            )
            .unwrap(),
            anvl_diagnostic::AnalysisScope::new(
                anvl_diagnostic::AnalysisMode::Build,
                anvl_diagnostic::SemanticView::Surface,
                [DiagnosticPhase::Source],
                ["test"],
            )
            .unwrap(),
            [anvl_diagnostic::DocumentInput::new("test", 0, [b'a', 0x80]).unwrap()],
            DiagnosticCompleteness::complete("source_scan_finished").unwrap(),
            anvl_diagnostic::ReportLimits::uniform(16).unwrap(),
            anvl_diagnostic::ExportPolicy::Canonical,
        )
        .unwrap();
        let origin = report
            .push_origin(
                anvl_diagnostic::Origin::primary(
                    "test",
                    anvl_diagnostic::ByteSpan::new(1, 2).unwrap(),
                    None,
                )
                .unwrap(),
            )
            .unwrap();
        assert_eq!(origin, 0);
        report.push_diagnostic(draft).unwrap();
        assert_eq!(report.publish().unwrap().diagnostics()[0].code(), "L1001");
    }

    #[test]
    fn invalid_utf8_spans_distinguish_offending_and_truncated_bytes() {
        assert_eq!(
            SourceText::new([b'a', 0x80]).diagnostics()[0].span,
            ByteSpan { start: 1, end: 2 }
        );
        assert_eq!(
            SourceText::new([b'a', 0xe2, 0x82]).diagnostics()[0].span,
            ByteSpan { start: 1, end: 3 }
        );
        assert_eq!(
            SourceText::new([0xc0, 0x80]).diagnostics()[0].span,
            ByteSpan { start: 0, end: 1 }
        );
    }

    #[test]
    fn maps_scalars_and_complete_line_endings() {
        let source = SourceText::new("aé\nb\r\nc\rd".as_bytes());
        assert_eq!(source.line_count(), Some(4));
        assert_eq!(
            source.position(3),
            Ok(SourcePosition { line: 0, column: 2 })
        );
        assert_eq!(
            source.position(6),
            Ok(SourcePosition { line: 1, column: 2 })
        );
        assert_eq!(
            source.position(7),
            Ok(SourcePosition { line: 2, column: 0 })
        );
        assert_eq!(source.diagnostics()[0].code, "L1004");
    }

    #[test]
    fn rejects_non_positions() {
        let source = SourceText::new("é".as_bytes());
        assert_eq!(source.position(1), Err(PositionError::NotScalarBoundary));
        assert_eq!(source.position(3), Err(PositionError::OutOfBounds));
        assert_eq!(
            SourceText::new([0x80]).position(0),
            Err(PositionError::InvalidUtf8)
        );
    }
}
