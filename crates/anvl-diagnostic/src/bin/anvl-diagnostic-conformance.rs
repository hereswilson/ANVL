use anvl_diagnostic::*;

fn authority() -> AuthorityContext {
    AuthorityContext::new(
        HashValue::parse(anvl_spec::SPECIFICATION_GRAPH_HASH).unwrap(),
        HashValue::parse(anvl_spec::RULE_SET_HASH).unwrap(),
        HashValue::of_bytes(include_bytes!("../../../../spec/diagnostics.json")),
        HashValue::of_bytes(include_bytes!("../../../../spec/spec-graph.json")),
        anvl_spec::EDITION,
    )
    .unwrap()
}

fn main() {
    let source = b"fn main() { value; }\n";
    let input = DocumentInput::new("test", 1, source).unwrap();
    let snapshot = input.snapshot();
    let complete = Completeness::complete("requested_scope_finished").unwrap();
    let mut builder = ReportBuilder::new(
        authority(),
        AnalysisScope::new(
            AnalysisMode::Build,
            SemanticView::Elaborated,
            [Phase::Type],
            ["main"],
        )
        .unwrap(),
        [input.clone()],
        complete.clone(),
        ReportLimits::uniform(64).unwrap(),
        ExportPolicy::Canonical,
    )
    .unwrap();
    let origin = builder
        .push_origin(
            Origin::primary(
                "test",
                ByteSpan::new(12, 17).unwrap(),
                Some(SemanticAnchor::Expression(HashValue::of_bytes(b"value"))),
            )
            .unwrap(),
        )
        .unwrap();
    builder
        .push_diagnostic(
            DiagnosticDraft::new(
                "mismatch",
                "T3001",
                Severity::Error,
                Phase::Type,
                "type_mismatch",
                ["TYP-003"],
                origin,
                Message::new("type_mismatch", []).unwrap(),
                complete.clone(),
            )
            .unwrap()
            .with_repairs(["insert_take"])
            .unwrap(),
        )
        .unwrap();
    let operation =
        Replacement::new(snapshot, ByteSpan::new(12, 12).unwrap(), b"", b"take ").unwrap();
    builder
        .push_repair(
            RepairDraft::new(
                "insert_take",
                AutomationClass::MachineSafe,
                SemanticImpact::Preserving,
                authority(),
                Some(origin),
                [operation],
                [ValidationKind::Parse, ValidationKind::Analyze],
                [
                    ValidationReceipt::success(
                        ValidationKind::Parse,
                        authority(),
                        [input.snapshot()],
                        complete.clone(),
                    )
                    .unwrap(),
                    ValidationReceipt::success(
                        ValidationKind::Analyze,
                        authority(),
                        [input.snapshot()],
                        complete,
                    )
                    .unwrap(),
                ],
                0,
            )
            .unwrap(),
        )
        .unwrap();
    let report = builder.publish().unwrap();
    let lsp = project_lsp(&report, [input], PositionEncoding::Utf16).unwrap();
    let sarif = project_sarif(&report, true).unwrap();
    println!(
        "{{\"schema\":\"anvl-diagnostic-conformance/1\",\"report_id\":\"{}\",\"diagnostic_id\":\"{}\",\"repair_id\":\"{}\",\"repair_state\":\"ready\",\"canonical_bytes\":{},\"lsp_bytes\":{},\"lsp_diagnostics\":{},\"lsp_losses\":{},\"sarif_bytes\":{},\"sarif_results\":{},\"sarif_fixes\":{}}}",
        report.id(),
        report.diagnostics()[0].id(),
        report.repairs()[0].id(),
        report.work_used().canonical_bytes,
        lsp.projected_bytes(),
        lsp.diagnostics().len(),
        lsp.losses().len(),
        sarif.projected_bytes(),
        sarif.results().len(),
        sarif.results()[0].fixes().len(),
    );
}
