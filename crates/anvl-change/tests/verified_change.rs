use std::{fs, path::PathBuf, process::Command};

use anvl_change::{
    ApplicationReceipt, ApprovalGrant, ChangeClass, ChangeError, ChangeMode, ChangeTask, Proposal,
    ValidationReceipt, apply, approve, propose, replay, revoke, validate,
};

fn scratch(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!(
        "anvl-change-{name}-{}-{}",
        std::process::id(),
        std::thread::current().name().unwrap_or("test")
    ));
    if path.exists() {
        fs::remove_dir_all(&path).unwrap();
    }
    fs::create_dir(&path).unwrap();
    path
}

fn source(expression: &str, panic: bool) -> Vec<u8> {
    format!(
        "module task; fn main() -> u8 !{} {{ {expression} }}",
        if panic { "{panic}" } else { "{}" }
    )
    .into_bytes()
}

fn replace_private_field(record: &[u8], target: &str, replacement: &[u8]) -> Vec<u8> {
    let count = u16::from_be_bytes([record[9], record[10]]) as usize;
    let mut offset = 11;
    let mut fields = Vec::new();
    for _ in 0..count {
        let name_length = record[offset] as usize;
        offset += 1;
        let name = &record[offset..offset + name_length];
        offset += name_length;
        let value_length =
            u32::from_be_bytes(record[offset..offset + 4].try_into().unwrap()) as usize;
        offset += 4;
        let value = &record[offset..offset + value_length];
        offset += value_length;
        fields.push((
            name,
            if name == target.as_bytes() {
                replacement
            } else {
                value
            },
        ));
    }
    assert_eq!(offset, record.len());
    let mut result = record[..11].to_vec();
    for (name, value) in fields {
        result.push(name.len() as u8);
        result.extend_from_slice(name);
        result.extend_from_slice(&(value.len() as u32).to_be_bytes());
        result.extend_from_slice(value);
    }
    result
}

fn validate_case(
    id: &str,
    class: ChangeClass,
    expected: u8,
    base: &[u8],
    candidate: &[u8],
    mode: ChangeMode,
) -> (Proposal, ValidationReceipt) {
    let task = ChangeTask::new(id, class, expected).unwrap();
    let proposal = propose(
        &task,
        mode,
        1,
        base,
        candidate,
        "agent",
        ["workspace.write:task.anvl"],
    )
    .unwrap();
    let validation = validate(&task, 1, base, &proposal, 100_000).unwrap();
    assert!(validation.accepted(), "{id}: {}", validation.reason());
    assert_eq!(validation.observed_value(), Some(expected));
    (proposal, validation)
}

#[test]
fn immutable_stages_validate_apply_and_replay_a_typed_hole_completion() {
    let base = b"module task; fn main() -> u8 !{panic} { ?answer }";
    let candidate = b"module task; fn main() -> u8 !{panic} { 40_u8 + 2_u8 }";
    let task = ChangeTask::new("hole-001", ChangeClass::TypedHole, 42).unwrap();
    let proposal = propose(
        &task,
        ChangeMode::SemanticCapsule,
        1,
        base,
        candidate,
        "agent",
        ["workspace.write:task.anvl"],
    )
    .unwrap();
    let validation = validate(&task, 1, base, &proposal, 100_000).unwrap();
    assert!(validation.accepted());
    assert!(validation.semantic_nodes() > 0);
    assert!(validation.runtime_transitions() > 0);
    let requirements = validation.capability_requirements();
    assert_eq!(requirements.len(), 1);
    assert_eq!(requirements[0].capability(), "workspace.write:task.anvl");
    assert_eq!(requirements[0].parent(), None);
    assert_eq!(requirements[0].cause(), "create_only_output_generation");
    let approval = approve(
        &proposal,
        &validation,
        "owner",
        ["workspace.write:task.anvl"],
    )
    .unwrap();

    let root = scratch("vertical");
    let output = root.join("generation-1.anvl");
    let receipt = apply(base, &proposal, &validation, &approval, &output).unwrap();
    assert_eq!(fs::read(&output).unwrap(), candidate);
    assert_eq!(
        replay(&task, base, &proposal, &validation, &approval, &receipt).unwrap(),
        42
    );
    assert_eq!(base, b"module task; fn main() -> u8 !{panic} { ?answer }");
}

#[test]
fn twelve_frozen_tasks_pass_identically_in_text_and_semantic_modes() {
    let cases = [
        (
            "repair-001",
            ChangeClass::DiagnosticRepair,
            3,
            source("1_u8 +", true),
            source("1_u8 + 2_u8", true),
        ),
        (
            "repair-002",
            ChangeClass::DiagnosticRepair,
            7,
            source("true", false),
            source("7_u8", false),
        ),
        (
            "repair-003",
            ChangeClass::DiagnosticRepair,
            255,
            source("256_u8", false),
            source("255_u8", false),
        ),
        (
            "repair-004",
            ChangeClass::DiagnosticRepair,
            3,
            source("1_u8 && 2_u8", false),
            source("1_u8 + 2_u8", true),
        ),
        (
            "refactor-001",
            ChangeClass::SemanticsPreservingRefactor,
            3,
            source("1_u8 + 2_u8", true),
            source("3_u8", false),
        ),
        (
            "refactor-002",
            ChangeClass::SemanticsPreservingRefactor,
            10,
            source("0x0a_u8", false),
            source("10_u8", false),
        ),
        (
            "refactor-003",
            ChangeClass::SemanticsPreservingRefactor,
            7,
            source("((7_u8))", false),
            source("7_u8", false),
        ),
        (
            "refactor-004",
            ChangeClass::SemanticsPreservingRefactor,
            8,
            source("2_u8 * 4_u8", true),
            source("8_u8", false),
        ),
        (
            "hole-001",
            ChangeClass::TypedHole,
            42,
            source("?answer", true),
            source("40_u8 + 2_u8", true),
        ),
        (
            "hole-002",
            ChangeClass::TypedHole,
            9,
            source("?value", false),
            source("9_u8", false),
        ),
        (
            "hole-003",
            ChangeClass::TypedHole,
            16,
            source("?product", true),
            source("4_u8 * 4_u8", true),
        ),
        (
            "hole-004",
            ChangeClass::TypedHole,
            5,
            source("?result", false),
            source("5_u8", false),
        ),
    ];

    for (id, class, expected, base, candidate) in cases {
        let (_, text) = validate_case(
            id,
            class,
            expected,
            &base,
            &candidate,
            ChangeMode::TextPatch,
        );
        let (_, semantic) = validate_case(
            id,
            class,
            expected,
            &base,
            &candidate,
            ChangeMode::SemanticCapsule,
        );
        assert_eq!(text.observed_value(), semantic.observed_value());
        assert!(semantic.context_bytes() >= text.context_bytes());
        assert_eq!(text.context(), candidate.as_slice());
        assert!(semantic.context().starts_with(candidate.as_slice()));
        assert!(String::from_utf8_lossy(semantic.context()).contains("anvl-semantic-graph/1"));
    }
}

#[test]
fn private_records_round_trip_and_fail_closed_on_trailing_data() {
    let base = source("?answer", false);
    let candidate = source("42_u8", false);
    let task = ChangeTask::new("hole-record", ChangeClass::TypedHole, 42).unwrap();
    let proposal = propose(
        &task,
        ChangeMode::SemanticCapsule,
        9,
        &base,
        &candidate,
        "agent",
        ["workspace.write:task.anvl"],
    )
    .unwrap();
    let validation = validate(&task, 9, &base, &proposal, 100_000).unwrap();
    let approval = approve(
        &proposal,
        &validation,
        "owner",
        ["workspace.write:task.anvl"],
    )
    .unwrap();
    let output = scratch("records").join("generation.anvl");
    let application = apply(&base, &proposal, &validation, &approval, &output).unwrap();

    let proposal_bytes = proposal.encode_private();
    let validation_bytes = validation.encode_private();
    let approval_bytes = approval.encode_private();
    let application_bytes = application.encode_private();
    assert_eq!(Proposal::decode_private(&proposal_bytes).unwrap(), proposal);
    assert_eq!(
        ValidationReceipt::decode_private(&validation_bytes).unwrap(),
        validation
    );
    assert_eq!(
        ApprovalGrant::decode_private(&approval_bytes).unwrap(),
        approval
    );
    assert_eq!(
        ApplicationReceipt::decode_private(&application_bytes).unwrap(),
        application
    );

    for mut bytes in [
        proposal_bytes,
        validation_bytes,
        approval_bytes,
        application_bytes,
    ] {
        bytes.push(0);
        assert_eq!(
            Proposal::decode_private(&bytes),
            Err(ChangeError::InvalidRecord)
        );
    }

    let valid = proposal.encode_private();
    let mut bad_magic = valid.clone();
    bad_magic[0] ^= 1;
    let mut bad_stage = valid.clone();
    bad_stage[8] = 99;
    let mut bad_field_count = valid.clone();
    bad_field_count[10] ^= 1;
    let mut bad_field_name = valid.clone();
    bad_field_name[12] ^= 1;
    let truncated = valid[..valid.len() - 1].to_vec();
    for mutation in [
        bad_magic,
        bad_stage,
        bad_field_count,
        bad_field_name,
        truncated,
    ] {
        assert_eq!(
            Proposal::decode_private(&mutation),
            Err(ChangeError::InvalidRecord)
        );
    }

    let mut changed_context = validation.context().to_vec();
    changed_context[0] ^= 1;
    let changed_context =
        replace_private_field(&validation.encode_private(), "context", &changed_context);
    assert_eq!(
        ValidationReceipt::decode_private(&changed_context),
        Err(ChangeError::InvalidRecord)
    );
}

#[test]
fn stale_budget_authority_stage_and_output_failures_do_not_apply() {
    let base = source("?answer", false);
    let candidate = source("42_u8", false);
    let task = ChangeTask::new("hole-adversarial", ChangeClass::TypedHole, 42).unwrap();
    let proposal = propose(
        &task,
        ChangeMode::TextPatch,
        1,
        &base,
        &candidate,
        "agent",
        ["workspace.write:task.anvl"],
    )
    .unwrap();

    let stale = validate(&task, 1, &source("?different", false), &proposal, 100_000).unwrap();
    assert!(!stale.accepted());
    assert_eq!(stale.reason(), "stale_or_substituted_source");

    let stale_version = validate(&task, 2, &base, &proposal, 100_000).unwrap();
    assert!(!stale_version.accepted());
    assert_eq!(stale_version.reason(), "stale_workspace_version");

    let limited = validate(&task, 1, &base, &proposal, 1).unwrap();
    assert!(!limited.complete());
    assert_eq!(
        approve(&proposal, &limited, "owner", ["workspace.write:task.anvl"]),
        Err(ChangeError::IncompleteValidation)
    );

    let validation = validate(&task, 1, &base, &proposal, 100_000).unwrap();
    assert_eq!(
        approve(
            &proposal,
            &validation,
            "agent",
            ["workspace.write:task.anvl"]
        ),
        Err(ChangeError::SelfApproval)
    );
    assert_eq!(
        approve(&proposal, &validation, "owner", []),
        Err(ChangeError::CapabilityDenied)
    );
    assert_eq!(
        approve(
            &proposal,
            &validation,
            "owner",
            ["workspace.write:task.anvl", "network.connect:any"]
        ),
        Err(ChangeError::CapabilityDenied)
    );

    let approval = approve(
        &proposal,
        &validation,
        "owner",
        ["workspace.write:task.anvl"],
    )
    .unwrap();
    let revoked = revoke(approval.clone());
    let root = scratch("adversarial");
    assert_eq!(
        apply(
            &base,
            &proposal,
            &validation,
            &revoked,
            &root.join("revoked.anvl")
        ),
        Err(ChangeError::StageMismatch)
    );

    let other_task = ChangeTask::new("hole-other", ChangeClass::TypedHole, 7).unwrap();
    let other_candidate = source("7_u8", false);
    let other_proposal = propose(
        &other_task,
        ChangeMode::TextPatch,
        1,
        &base,
        &other_candidate,
        "agent",
        ["workspace.write:task.anvl"],
    )
    .unwrap();
    let other_validation = validate(&other_task, 1, &base, &other_proposal, 100_000).unwrap();
    assert_eq!(
        apply(
            &base,
            &proposal,
            &other_validation,
            &approval,
            &root.join("substitution.anvl")
        ),
        Err(ChangeError::StageMismatch)
    );

    let output = root.join("existing.anvl");
    fs::write(&output, b"preexisting").unwrap();
    assert_eq!(
        apply(&base, &proposal, &validation, &approval, &output),
        Err(ChangeError::OutputExists)
    );
    assert_eq!(fs::read(output).unwrap(), b"preexisting");
}

#[test]
fn underdeclared_and_unsupported_candidates_fail_closed() {
    let base = source("?answer", false);
    let task = ChangeTask::new("hole-reject", ChangeClass::TypedHole, 1).unwrap();
    let candidate = source("1_u8", false);
    let underdeclared = propose(
        &task,
        ChangeMode::TextPatch,
        1,
        &base,
        &candidate,
        "agent",
        [],
    )
    .unwrap();
    let validation = validate(&task, 1, &base, &underdeclared, 100_000).unwrap();
    assert_eq!(validation.reason(), "capability_declaration_mismatch");

    let unsupported = source("if true { 1_u8 } else { 0_u8 }", false);
    let proposal = propose(
        &task,
        ChangeMode::SemanticCapsule,
        1,
        &base,
        &unsupported,
        "agent",
        ["workspace.write:task.anvl"],
    )
    .unwrap();
    let validation = validate(&task, 1, &base, &proposal, 100_000).unwrap();
    assert_eq!(validation.reason(), "candidate_rejected");

    let effect_task = ChangeTask::new("hole-effect", ChangeClass::TypedHole, 3).unwrap();
    let effect_base = source("?answer", true);
    let effect_candidate = source("1_u8 + 2_u8", true);
    let effect_proposal = propose(
        &effect_task,
        ChangeMode::SemanticCapsule,
        1,
        &effect_base,
        &effect_candidate,
        "agent",
        ["workspace.write:task.anvl"],
    )
    .unwrap();
    let empty_name_set = 0_u64.to_be_bytes();
    let underdeclared_effects = replace_private_field(
        &effect_proposal.encode_private(),
        "declared_effects",
        &empty_name_set,
    );
    let underdeclared_effects = Proposal::decode_private(&underdeclared_effects).unwrap();
    let validation = validate(
        &effect_task,
        1,
        &effect_base,
        &underdeclared_effects,
        100_000,
    )
    .unwrap();
    assert_eq!(validation.reason(), "effect_declaration_mismatch");

    let wrong_subject = replace_private_field(
        &effect_proposal.encode_private(),
        "asserted_subject",
        b"wrong-subject",
    );
    let wrong_subject = Proposal::decode_private(&wrong_subject).unwrap();
    let validation = validate(&effect_task, 1, &effect_base, &wrong_subject, 100_000).unwrap();
    assert_eq!(validation.reason(), "semantic_subject_mismatch");

    let over_budget = validate(&effect_task, 1, &effect_base, &effect_proposal, 100_001).unwrap();
    assert_eq!(over_budget.reason(), "budget_exceeds_proposal");
}

#[test]
fn ordinary_cli_runs_the_complete_stage_sequence() {
    let root = scratch("cli");
    let base = root.join("base.anvl");
    let candidate = root.join("candidate.anvl");
    let proposal = root.join("proposal.cap");
    let validation = root.join("validation.cap");
    let approval = root.join("approval.cap");
    let output = root.join("generation.anvl");
    let application = root.join("application.cap");
    fs::write(&base, source("?answer", false)).unwrap();
    fs::write(&candidate, source("42_u8", false)).unwrap();

    let run = |arguments: &[&str]| {
        let output = Command::new(env!("CARGO_BIN_EXE_anvl-change"))
            .args(arguments)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        output.stdout
    };
    run(&[
        "change",
        "propose",
        "semantic",
        "hole",
        "42",
        "1",
        "hole-cli",
        base.to_str().unwrap(),
        candidate.to_str().unwrap(),
        "agent",
        proposal.to_str().unwrap(),
    ]);
    run(&[
        "change",
        "validate",
        "hole",
        "42",
        "hole-cli",
        "1",
        base.to_str().unwrap(),
        proposal.to_str().unwrap(),
        "100000",
        validation.to_str().unwrap(),
    ]);
    let review = run(&[
        "change",
        "review",
        proposal.to_str().unwrap(),
        validation.to_str().unwrap(),
    ]);
    let review = String::from_utf8(review).unwrap();
    assert!(review.contains("SOURCE\nmodule task;"));
    assert!(review.contains("EVIDENCE context=sha256:"));
    assert!(review.contains("semantic_nodes="));
    assert!(review.contains("required_capability=workspace.write:task.anvl"));
    assert!(!review.contains("anvl-semantic-graph/1"));
    run(&[
        "change",
        "approve",
        proposal.to_str().unwrap(),
        validation.to_str().unwrap(),
        "owner",
        approval.to_str().unwrap(),
    ]);
    run(&[
        "change",
        "apply",
        base.to_str().unwrap(),
        proposal.to_str().unwrap(),
        validation.to_str().unwrap(),
        approval.to_str().unwrap(),
        output.to_str().unwrap(),
        application.to_str().unwrap(),
    ]);
    let replayed = run(&[
        "change",
        "replay",
        "hole",
        "42",
        "hole-cli",
        base.to_str().unwrap(),
        proposal.to_str().unwrap(),
        validation.to_str().unwrap(),
        approval.to_str().unwrap(),
        application.to_str().unwrap(),
    ]);
    assert_eq!(String::from_utf8(replayed).unwrap().trim(), "42");
    assert_eq!(fs::read(output).unwrap(), fs::read(candidate).unwrap());
}
