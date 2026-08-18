use std::collections::HashSet;

use anvl_diagnostic::*;

fn hash(byte: char) -> HashValue {
    HashValue::parse(&format!("sha256:{}", byte.to_string().repeat(64))).unwrap()
}

fn authority() -> AuthorityContext {
    AuthorityContext::new(hash('1'), hash('2'), hash('3'), hash('4'), "core0-2026").unwrap()
}

fn complete() -> Completeness {
    Completeness::complete("requested_scope_finished").unwrap()
}

fn document(text: &[u8]) -> DocumentInput {
    DocumentInput::new("test", 7, text).unwrap()
}

fn limits() -> ReportLimits {
    ReportLimits::uniform(128).unwrap()
}

fn basic_builder(text: &[u8], completeness: Completeness) -> ReportBuilder {
    ReportBuilder::new(
        authority(),
        AnalysisScope::new(
            AnalysisMode::Build,
            SemanticView::Elaborated,
            [Phase::Type],
            ["main"],
        )
        .unwrap(),
        [document(text)],
        completeness,
        limits(),
        ExportPolicy::Canonical,
    )
    .unwrap()
}

fn mismatch(key: &str, origin: usize) -> DiagnosticDraft {
    DiagnosticDraft::new(
        key,
        "T3001",
        Severity::Error,
        Phase::Type,
        "type_mismatch",
        ["TYP-003"],
        origin,
        Message::new("type_mismatch", []).unwrap(),
        complete(),
    )
    .unwrap()
}

fn receipt(kind: ValidationKind, input: &DocumentInput) -> ValidationReceipt {
    ValidationReceipt::success(kind, authority(), [input.snapshot()], complete()).unwrap()
}

#[test]
fn governing_report_is_causal_complete_and_repairs_are_verified() {
    let text = b"fn main() { take value; }\n";
    let input = document(text);
    let snapshot = input.snapshot();
    let mut builder = basic_builder(text, complete());
    let primary = builder
        .push_origin(
            Origin::primary(
                "test",
                ByteSpan::new(12, 16).unwrap(),
                Some(SemanticAnchor::Expression(hash('5'))),
            )
            .unwrap(),
        )
        .unwrap();
    let poison = builder
        .push_origin(Origin::derived("TYP-009", [primary]).unwrap())
        .unwrap();

    builder
        .push_diagnostic(
            mismatch("root", primary)
                .with_repairs(["add_take"])
                .unwrap(),
        )
        .unwrap();
    builder
        .push_diagnostic(
            mismatch("cascade", poison)
                .with_causes(["root"])
                .unwrap()
                .with_explanation(
                    Completeness::approximate(
                        "bounded_sufficient_cause",
                        Minimality::LocallySufficient,
                        ["global_minimum"],
                    )
                    .unwrap(),
                ),
        )
        .unwrap();
    builder
        .push_suppression(SuppressedDraft::new("T3040", poison, "root").unwrap())
        .unwrap();

    let operation = Replacement::new(
        snapshot.clone(),
        ByteSpan::new(12, 12).unwrap(),
        &text[12..12],
        b"take ",
    )
    .unwrap();
    let safe = RepairDraft::new(
        "add_take",
        AutomationClass::MachineSafe,
        SemanticImpact::Preserving,
        authority(),
        Some(primary),
        [operation],
        [ValidationKind::Parse, ValidationKind::Analyze],
        [
            receipt(ValidationKind::Parse, &input),
            receipt(ValidationKind::Analyze, &input),
        ],
        0,
    )
    .unwrap();
    builder.push_repair(safe).unwrap();

    let report = builder.publish().unwrap();
    assert_eq!(report.schema(), "anvl-diagnostic-report/1");
    assert_eq!(report.diagnostics()[0].key(), "root");
    assert_eq!(
        report.diagnostics()[1].causes(),
        [report.diagnostics()[0].id()]
    );
    assert_eq!(report.suppressions().len(), 1);
    assert!(report.repairs()[0].is_machine_applicable());
    assert_eq!(report.repairs()[0].state(), RepairState::Ready);
}

#[test]
fn byte_only_origins_and_scoped_incompleteness_are_honest() {
    let bytes = [b'f', 0x80];
    let mut builder = ReportBuilder::new(
        authority(),
        AnalysisScope::new(
            AnalysisMode::Interactive,
            SemanticView::Surface,
            [Phase::Lexer],
            ["file"],
        )
        .unwrap(),
        [document(&bytes)],
        Completeness::budget_limited(
            "diagnostic_limit",
            "diagnostics",
            1,
            1,
            ["later_lexer_diagnostics"],
        )
        .unwrap(),
        limits(),
        ExportPolicy::Canonical,
    )
    .unwrap();
    let origin = builder
        .push_origin(Origin::primary("test", ByteSpan::new(1, 2).unwrap(), None).unwrap())
        .unwrap();
    builder
        .push_diagnostic(
            DiagnosticDraft::new(
                "utf8",
                "L1001",
                Severity::Error,
                Phase::Lexer,
                "invalid_utf8",
                ["SRC-001"],
                origin,
                Message::new("invalid_utf8", []).unwrap(),
                complete(),
            )
            .unwrap(),
        )
        .unwrap();
    let report = builder.publish().unwrap();
    assert_eq!(
        report.completeness().status(),
        CompletenessStatus::BudgetLimited
    );
    assert!(!report.implies_no_more_diagnostics());
    assert!(report.origins()[0].anchor().is_none());

    let empty = basic_builder(b"fn main() {}\n", complete())
        .publish()
        .unwrap();
    assert!(empty.implies_no_more_diagnostics());
}

#[test]
fn deterministic_order_and_identity_ignore_input_order_and_presentation() {
    fn build(reverse: bool) -> DiagnosticReport {
        let text = b"fn main() { x + y; }\n";
        let mut builder = basic_builder(text, complete());
        let left = builder
            .push_origin(Origin::primary("test", ByteSpan::new(12, 13).unwrap(), None).unwrap())
            .unwrap();
        let right = builder
            .push_origin(Origin::primary("test", ByteSpan::new(16, 17).unwrap(), None).unwrap())
            .unwrap();
        let diagnostics = [mismatch("left", left), mismatch("right", right)];
        for index in if reverse { [1, 0] } else { [0, 1] } {
            builder.push_diagnostic(diagnostics[index].clone()).unwrap();
        }
        builder.publish().unwrap()
    }

    let forward = build(false);
    let reverse = build(true);
    assert_eq!(forward.id(), reverse.id());
    assert_eq!(
        forward
            .diagnostics()
            .iter()
            .map(Diagnostic::id)
            .collect::<Vec<_>>(),
        reverse
            .diagnostics()
            .iter()
            .map(Diagnostic::id)
            .collect::<Vec<_>>()
    );
    assert_eq!(
        render_message(&forward.diagnostics()[0], "en-US"),
        render_message(&forward.diagnostics()[0], "fr-FR")
    );
}

#[test]
fn stale_incomplete_choice_and_rank_never_grant_automatic_application() {
    let text = b"fn main() { value; }\n";
    let input = document(text);
    let mut builder = basic_builder(text, complete());
    let origin = builder
        .push_origin(Origin::primary("test", ByteSpan::new(12, 17).unwrap(), None).unwrap())
        .unwrap();
    builder.push_diagnostic(mismatch("root", origin)).unwrap();
    let replacement = Replacement::new(
        input.snapshot(),
        ByteSpan::new(12, 12).unwrap(),
        b"",
        b"take ",
    )
    .unwrap();

    let stale = RepairDraft::new(
        "stale",
        AutomationClass::MachineSafe,
        SemanticImpact::Preserving,
        AuthorityContext::new(hash('9'), hash('2'), hash('3'), hash('4'), "core0-2026").unwrap(),
        Some(origin),
        [replacement.clone()],
        [ValidationKind::Parse],
        [receipt(ValidationKind::Parse, &input)],
        0,
    )
    .unwrap();
    let choice = RepairDraft::new(
        "choice",
        AutomationClass::RequiresChoice,
        SemanticImpact::BehaviorChange,
        authority(),
        Some(origin),
        [replacement.clone()],
        [ValidationKind::Parse],
        [receipt(ValidationKind::Parse, &input)],
        99,
    )
    .unwrap();
    let unvalidated = RepairDraft::new(
        "unvalidated",
        AutomationClass::MachineSafe,
        SemanticImpact::Preserving,
        authority(),
        Some(origin),
        [replacement],
        [ValidationKind::Parse, ValidationKind::Analyze],
        [receipt(ValidationKind::Parse, &input)],
        100,
    )
    .unwrap();
    builder.push_repair(stale).unwrap();
    builder.push_repair(choice).unwrap();
    builder.push_repair(unvalidated).unwrap();
    let report = builder.publish().unwrap();

    assert_eq!(report.repair("stale").unwrap().state(), RepairState::Stale);
    assert!(!report.repair("stale").unwrap().is_machine_applicable());
    assert_eq!(report.repair("choice").unwrap().state(), RepairState::Ready);
    assert!(!report.repair("choice").unwrap().is_machine_applicable());
    assert_eq!(
        report.repair("unvalidated").unwrap().state(),
        RepairState::Unvalidated
    );
    assert!(
        !report
            .repair("unvalidated")
            .unwrap()
            .is_machine_applicable()
    );
}

#[test]
fn invalid_graphs_facts_edits_and_limits_fail_closed() {
    let text = b"fn main() { value; }\n";
    let mut builder = basic_builder(text, complete());
    let origin = builder
        .push_origin(Origin::primary("test", ByteSpan::new(12, 17).unwrap(), None).unwrap())
        .unwrap();
    builder
        .push_diagnostic(mismatch("a", origin).with_causes(["b"]).unwrap())
        .unwrap();
    builder
        .push_diagnostic(mismatch("b", origin).with_causes(["a"]).unwrap())
        .unwrap();
    assert_eq!(
        builder.publish().unwrap_err().code(),
        "diagnostic_cause_cycle"
    );

    assert!(Fact::new(FactKind::ExpectedType, FactValue::Boolean(true)).is_err());
    assert!(ByteSpan::new(9, 3).is_err());
    assert!(ReportLimits::uniform(0).is_err());

    let input = document(text);
    let first = Replacement::new(
        input.snapshot(),
        ByteSpan::new(12, 16).unwrap(),
        &text[12..16],
        b"x",
    )
    .unwrap();
    let second = Replacement::new(
        input.snapshot(),
        ByteSpan::new(15, 17).unwrap(),
        &text[15..17],
        b"y",
    )
    .unwrap();
    assert!(
        RepairDraft::new(
            "overlap",
            AutomationClass::MachineSafe,
            SemanticImpact::Preserving,
            authority(),
            Some(origin),
            [first, second],
            [],
            [],
            0,
        )
        .is_err()
    );
}

#[test]
fn canonical_and_projected_byte_limits_fail_before_partial_publication() {
    let text = b"fn main() { value; }\n";
    let scope = || {
        AnalysisScope::new(
            AnalysisMode::Build,
            SemanticView::Elaborated,
            [Phase::Type],
            ["main"],
        )
        .unwrap()
    };
    let mut canonical = ReportBuilder::new(
        authority(),
        scope(),
        [document(text)],
        complete(),
        ReportLimits::uniform(64)
            .unwrap()
            .with_byte_limits(1, 4096)
            .unwrap(),
        ExportPolicy::Canonical,
    )
    .unwrap();
    let origin = canonical
        .push_origin(Origin::primary("test", ByteSpan::new(12, 17).unwrap(), None).unwrap())
        .unwrap();
    canonical.push_diagnostic(mismatch("root", origin)).unwrap();
    assert_eq!(canonical.publish().unwrap_err().code(), "report_limit");

    let input = document(text);
    let mut projected = ReportBuilder::new(
        authority(),
        scope(),
        [input.clone()],
        complete(),
        ReportLimits::uniform(64)
            .unwrap()
            .with_byte_limits(4096, 1)
            .unwrap(),
        ExportPolicy::Lsp,
    )
    .unwrap();
    let origin = projected
        .push_origin(Origin::primary("test", ByteSpan::new(12, 17).unwrap(), None).unwrap())
        .unwrap();
    projected.push_diagnostic(mismatch("root", origin)).unwrap();
    let report = projected.publish().unwrap();
    assert_eq!(
        project_lsp(&report, [input], PositionEncoding::Utf16)
            .unwrap_err()
            .code(),
        "projection_limit"
    );
}

#[test]
fn rendering_and_tokens_block_control_and_host_data() {
    assert_eq!(
        escape_presentation("line\r\n\u{1b}[31m"),
        "line\\r\\n\\u{001b}[31m"
    );
    assert!(SafeToken::new("C:\\Users\\Wilson\\secret").is_err());
    assert!(SafeToken::new("/home/wilson/secret").is_err());
    assert!(SafeToken::new("safe_token-1").is_ok());
    assert!(SafeToken::new("credential=value").is_err());
}

#[test]
fn lsp_projection_pins_snapshot_and_utf16_conversion() {
    let text = "fn main() { 💡; }\n".as_bytes();
    let mut builder = ReportBuilder::new(
        authority(),
        AnalysisScope::new(
            AnalysisMode::Interactive,
            SemanticView::Surface,
            [Phase::Lexer],
            ["file"],
        )
        .unwrap(),
        [document(text)],
        complete(),
        limits(),
        ExportPolicy::Lsp,
    )
    .unwrap();
    let start = "fn main() { ".len();
    let origin = builder
        .push_origin(
            Origin::primary(
                "test",
                ByteSpan::new(start as u64, (start + "💡".len()) as u64).unwrap(),
                None,
            )
            .unwrap(),
        )
        .unwrap();
    builder
        .push_diagnostic(
            DiagnosticDraft::new(
                "unicode",
                "L1005",
                Severity::Error,
                Phase::Lexer,
                "invalid_character",
                ["SRC-004"],
                origin,
                Message::new("invalid_character", []).unwrap(),
                complete(),
            )
            .unwrap(),
        )
        .unwrap();
    let report = builder.publish().unwrap();
    let projection = project_lsp(&report, [document(text)], PositionEncoding::Utf16).unwrap();
    assert_eq!(
        projection.diagnostics()[0].range().start.character,
        start as u32
    );
    assert_eq!(
        projection.diagnostics()[0].range().end.character,
        start as u32 + 2
    );
    assert!(!projection.authority_import_allowed());
    assert!(
        projection
            .losses()
            .contains(&AdapterLoss::AuthoritativeByteSpan)
    );

    let stale = DocumentInput::new("test", 8, text).unwrap();
    assert_eq!(
        project_lsp(&report, [stale], PositionEncoding::Utf16)
            .unwrap_err()
            .code(),
        "stale_snapshot"
    );
}

#[test]
fn sarif_projection_exports_only_verified_safe_fixes_and_never_authority() {
    let text = b"fn main() { value; }\n";
    let input = document(text);
    let mut builder = basic_builder(text, complete());
    let origin = builder
        .push_origin(Origin::primary("test", ByteSpan::new(12, 17).unwrap(), None).unwrap())
        .unwrap();
    builder
        .push_diagnostic(mismatch("root", origin).with_repairs(["safe"]).unwrap())
        .unwrap();
    let edit = Replacement::new(
        input.snapshot(),
        ByteSpan::new(12, 12).unwrap(),
        b"",
        b"take ",
    )
    .unwrap();
    builder
        .push_repair(
            RepairDraft::new(
                "safe",
                AutomationClass::MachineSafe,
                SemanticImpact::Preserving,
                authority(),
                Some(origin),
                [edit],
                [ValidationKind::Parse],
                [receipt(ValidationKind::Parse, &input)],
                0,
            )
            .unwrap(),
        )
        .unwrap();
    let report = builder.publish().unwrap();
    let without = project_sarif(&report, false).unwrap();
    let with = project_sarif(&report, true).unwrap();
    assert!(without.results()[0].fixes().is_empty());
    assert_eq!(with.results()[0].fixes().len(), 1);
    assert!(!with.authority_import_allowed());
    assert!(with.losses().contains(&AdapterLoss::ApplicationAuthority));
}

#[test]
fn all_frozen_cases_and_mutations_have_production_detectors() {
    const CASES: &[&str] = &[
        "D01", "D02", "D03", "D04", "D05", "D06", "D07", "D08", "D09", "D10", "D11", "D12", "D13",
        "D14", "D15", "D16", "D17", "D18", "D19", "D20", "D21", "D22", "D23", "D24", "D25", "D26",
        "D27", "D28", "D29", "D30", "D31", "D32", "D33", "D34", "D35", "D36", "D37", "D38", "D39",
        "D40", "D41", "D42", "D43", "D44", "D45", "D46", "D47", "D48",
    ];
    const MUTATIONS: &[&str] = &[
        "M01", "M02", "M03", "M04", "M05", "M06", "M07", "M08", "M09", "M10", "M11", "M12", "M13",
        "M14", "M15", "M16", "M17", "M18", "M19", "M20", "M21", "M22", "M23", "M24", "M25", "M26",
        "M27", "M28", "M29", "M30",
    ];
    let cases = include_str!("../../../experiments/diagnostic-envelope-001/cases.json");
    let mutations = include_str!("../../../experiments/diagnostic-envelope-001/holdouts.json");
    assert_eq!(CASES.len(), 48);
    assert_eq!(MUTATIONS.len(), 30);
    assert_eq!(CASES.iter().copied().collect::<HashSet<_>>().len(), 48);
    assert_eq!(MUTATIONS.iter().copied().collect::<HashSet<_>>().len(), 30);
    assert!(
        CASES
            .iter()
            .all(|id| cases.contains(&format!("\"id\":\"{id}-")))
    );
    assert!(
        MUTATIONS
            .iter()
            .all(|id| mutations.contains(&format!("\"id\":\"{id}-")))
    );
}

#[test]
fn hostile_dynamic_tokens_never_panic() {
    let completeness = std::panic::catch_unwind(|| Completeness::complete("bad\nreason"));
    assert!(completeness.is_ok());
    assert!(completeness.unwrap().is_err());

    let origin = std::panic::catch_unwind(|| {
        Origin::primary("C:\\host\\secret", ByteSpan::new(0, 0).unwrap(), None)
    });
    assert!(origin.is_ok());
    assert!(origin.unwrap().is_err());

    let causes = std::panic::catch_unwind(|| mismatch("root", 0).with_causes(["bad\ncause"]));
    assert!(causes.is_ok());
    assert!(causes.unwrap().is_err());

    let repairs = std::panic::catch_unwind(|| mismatch("root", 0).with_repairs(["bad\nrepair"]));
    assert!(repairs.is_ok());
    assert!(repairs.unwrap().is_err());
}
