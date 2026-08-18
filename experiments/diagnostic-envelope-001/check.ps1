$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
$repo = Resolve-Path (Join-Path $root "../..")

function Assert([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function Read-Json([string]$Name) {
    $path = Join-Path $root $Name
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { throw "Missing diagnostic-envelope artifact: $Name" }
    Get-Content -Raw -LiteralPath $path | ConvertFrom-Json
}

function File-Hash([string]$Name) {
    "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $root $Name)).Hash.ToLowerInvariant())"
}

function Text-Hash([string]$Text) {
    "sha256:$([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($Text))).ToLowerInvariant())"
}

function Normalized-Output([string]$Script) {
    ((& (Join-Path $root $Script) | Out-String).Replace("`r`n", "`n"))
}

$manifest = Read-Json "manifest.json"
$audit = Read-Json "audit.json"
$candidates = Read-Json "candidates.json"
$protocol = Read-Json "research-protocol.json"
$cases = Read-Json "cases.json"
$holdouts = Read-Json "holdouts.json"
$metadata = Read-Json "preregistration-metadata.json"
$research = Read-Json "research.json"
$results = Read-Json "results.json"
$owner = Read-Json "owner-review.json"

Assert ($manifest.schema -ceq "anvl-experiment/0.4.1" -and $manifest.experiment_id -ceq "diagnostic-envelope-001" -and $manifest.human_gate -ceq "required") "Experiment identity or owner gate changed."
Assert ($metadata.task_id -ceq "M1E-001" -and $metadata.base_commit -ceq "7a43cddfe9d2f29cc2271653da07a2f81284cfb6") "Experiment task or base commit changed."
Assert ($metadata.status -ceq "protocol_frozen_after_authority_audit_and_exploratory_research_before_candidate_scoring_models_results_owner_decision_or_production") "Preregistration timing disclosure changed."
Assert ($metadata.exploratory_research_disclosure.Length -gt 260 -and $metadata.approval_required) "Preregistration disclosure or owner gate is incomplete."
Assert (@($manifest.hard_constraints).Count -eq 15) "Hard-constraint inventory changed."
Assert (@($audit.conflicts).Count -eq 5 -and @($audit.gaps).Count -eq 14 -and @($audit.producer_inventory).Count -eq 6) "Authority and producer audit is incomplete."
Assert (@($candidates.candidates).Count -eq 5) "Serious design candidate disappeared."
Assert (@($cases.frozen_cases).Count -eq 48 -and @($holdouts.mutations).Count -eq 30) "Frozen cases or mutations changed."

foreach ($name in $metadata.frozen_files) {
    Assert ($metadata.frozen_hashes.$name -ceq (File-Hash $name)) "Frozen input changed: $name"
}

$candidateIds = @($candidates.candidates.id)
foreach ($id in @("lsp_only_diagnostic_and_code_action", "sarif_native_result_and_fix", "anvl_native_flat_record_with_adapters", "first_principles_claim_evidence_graph", "bounded_native_report_with_causal_arena_and_verified_repair_claims")) {
    Assert ($candidateIds -ccontains $id) "Required candidate disappeared: $id"
}

$caseIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($case in $cases.frozen_cases) {
    Assert ($caseIds.Add([string]$case.id)) "Duplicate frozen case: $($case.id)"
    Assert (-not [string]::IsNullOrWhiteSpace([string]$case.kind)) "Case lacks kind: $($case.id)"
    Assert (-not [string]::IsNullOrWhiteSpace([string]$case.expectation)) "Case lacks expectation: $($case.id)"
}
$mutationIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($mutation in $holdouts.mutations) {
    Assert ($mutationIds.Add([string]$mutation.id)) "Duplicate mutation: $($mutation.id)"
    Assert (-not [string]::IsNullOrWhiteSpace([string]$mutation.mutation)) "Mutation lacks change: $($mutation.id)"
    Assert (-not [string]::IsNullOrWhiteSpace([string]$mutation.detects)) "Mutation lacks detector: $($mutation.id)"
}

$externalOfficial = @($research.sources | Where-Object { $_.kind -clike "official_*" })
$researchSources = @($research.sources | Where-Object kind -CEQ "research")
$contrary = @($research.sources | Where-Object contrary)
Assert (@($research.sources).Count -ge [int]$protocol.source_policy.minimum_sources) "Research source minimum not met."
Assert ($externalOfficial.Count -ge [int]$protocol.source_policy.minimum_external_primary_or_official) "External primary/official minimum not met."
Assert ($researchSources.Count -ge [int]$protocol.source_policy.minimum_research) "Research minimum not met."
Assert ($contrary.Count -ge [int]$protocol.source_policy.minimum_contrary_findings) "Contrary-evidence minimum not met."
Assert ($research.counts.sources -eq @($research.sources).Count -and $research.counts.external_primary_or_official -eq $externalOfficial.Count -and $research.counts.research -eq $researchSources.Count -and $research.counts.contrary_findings -eq $contrary.Count) "Declared research counts are stale."
$sourceIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($source in $research.sources) {
    Assert ($sourceIds.Add([string]$source.id)) "Duplicate research source: $($source.id)"
    foreach ($field in @("title", "locator", "pin", "accessed_on", "finding", "caution")) {
        Assert (-not [string]::IsNullOrWhiteSpace([string]$source.$field)) "Source $($source.id) lacks $field."
    }
}

foreach ($property in $results.input_hashes.PSObject.Properties) {
    Assert ($property.Value -ceq (File-Hash $property.Name)) "Result input hash is stale: $($property.Name)"
}

$modelOutputA = Normalized-Output "model.ps1"
$modelOutputB = Normalized-Output "model.ps1"
$independentOutputA = Normalized-Output "independent-model.ps1"
$independentOutputB = Normalized-Output "independent-model.ps1"
Assert ($modelOutputA -ceq $modelOutputB) "Candidate model is nondeterministic."
Assert ($independentOutputA -ceq $independentOutputB) "Independent model is nondeterministic."
Assert ((Text-Hash $modelOutputA) -ceq $results.comparison.model_output_hash) "Candidate model output changed."
Assert ((Text-Hash $independentOutputA) -ceq $results.comparison.independent_output_hash) "Independent model output changed."
$model = $modelOutputA | ConvertFrom-Json
$independent = $independentOutputA | ConvertFrom-Json
Assert ($model.frozen_cases -eq 48 -and $model.frozen_mutations -eq 30 -and $model.research_sources -eq 39) "Candidate model counts changed."
Assert (@($model.candidates).Count -eq 5 -and @($model.candidates | Where-Object hard_pass).Count -eq 2) "Hard-pass candidate set changed."
Assert (@($model.candidates | Where-Object id -CEQ "first_principles_claim_evidence_graph")[0].hard_pass) "First-principles design was not seriously evaluated."
Assert ($model.selected -ceq "bounded_native_report_with_causal_arena_and_verified_repair_claims" -and $model.selected_score -eq 185 -and $model.sensitivity_winner_changes -eq 0) "Selected design or sensitivity changed."
Assert ($model.mutation_links_nonempty) "A frozen mutation lacks a detector."
Assert ($independent.applicability_states -eq 144 -and $independent.applicable_states -eq 1) "Independent applicability state space changed."
Assert ($independent.unsafe_applicable -eq 0 -and $independent.incomplete_applicable -eq 0 -and $independent.stale_applicable -eq 0) "Unsafe, incomplete, or stale state became applicable."
Assert ($independent.deterministic_ordering_agrees -and -not $independent.authority_import_allowed -and -not $independent.redacted_view_replay_complete) "Independent ordering, authority, or redaction boundary changed."
Assert (@($independent.adapter_loss.lsp).Count -ge 5 -and @($independent.adapter_loss.sarif).Count -ge 5) "Adapter loss is underreported."

$proposal = Get-Content -Raw -LiteralPath (Join-Path $root "proposal.md")
foreach ($needle in @("anvl-diagnostic-report/1", "complete", "approximate", "budget_limited", "machine_safe + ready", "redaction", "LSP 3.18", "SARIF 2.1.0", "no new third-party", "owner approval")) {
    Assert ($proposal.Contains($needle, [StringComparison]::OrdinalIgnoreCase)) "Owner proposal misses: $needle"
}
Assert ($owner.proposal_hash -ceq (File-Hash "proposal.md") -and $owner.review_packet_hash -ceq (File-Hash "review-packet.md")) "Owner packet hash is stale."

$decisionPath = Join-Path $repo "spec/decisions/0032-bounded-diagnostic-reports-and-verified-repair-claims.md"
if ($results.status -ceq "owner_decision_required") {
    Assert ($owner.approval -ceq "pending" -and $null -eq $owner.reviewer -and $null -eq $owner.decision -and $null -eq $owner.approved_on) "Owner review was inferred before approval."
    Assert (-not (Test-Path -LiteralPath $decisionPath)) "Decision 0032 exists before owner approval."
}
else {
    Assert ($results.status -in @("approved_implementation_active", "approved_implemented_platform_reproduced")) "Unknown experiment status."
    Assert ($owner.approval -ceq "approved" -and $owner.reviewer -ceq "hereswilson") "Owner approval is missing."
    Assert (Test-Path -LiteralPath $decisionPath -PathType Leaf) "Approved Decision 0032 is missing."

    if ($results.status -ceq "approved_implemented_platform_reproduced") {
        $tdd = Read-Json "production-tdd.json"
        $productionMutations = Read-Json "production-mutations.json"
        $measurements = Read-Json "production-measurements.json"
        $platform = Read-Json "platform-conformance.json"

        Assert ($tdd.task -ceq "M1E-001" -and $tdd.strategy -ceq "fail_first_tdd") "Production TDD identity changed."
        Assert ($tdd.governing_command -ceq $tdd.green.command -and $tdd.red.exit_code -eq 101 -and $tdd.green.exit_code -eq 0) "Production TDD does not preserve the governing red/green boundary."
        Assert ($tdd.red.normalized_output_sha256 -match '^sha256:[0-9a-f]{64}$' -and $tdd.green.normalized_output_sha256 -match '^sha256:[0-9a-f]{64}$') "Production TDD hashes are malformed."
        Assert ($tdd.green.passed -eq 11 -and $tdd.green.failed -eq 0) "Focused production test count changed."

        Assert ($productionMutations.task -ceq "M1E-001" -and $productionMutations.killed -eq 30 -and $productionMutations.total -eq 30 -and @($productionMutations.mutants).Count -eq 30) "Production mutation totals changed."
        $productionMutationIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
        foreach ($mutation in $productionMutations.mutants) {
            Assert ($productionMutationIds.Add([string]$mutation.id)) "Duplicate production mutant: $($mutation.id)"
            Assert ($mutation.killed -eq $true -and -not [string]::IsNullOrWhiteSpace([string]$mutation.killed_by)) "Production mutant lacks a detector: $($mutation.id)"
        }
        foreach ($mutation in $holdouts.mutations) {
            Assert ($productionMutationIds.Contains([string]$mutation.id)) "Frozen mutant lacks production evidence: $($mutation.id)"
        }

        Assert ($measurements.task -ceq "M1E-001" -and $measurements.iterations -ge 10) "Production measurement identity or sample count changed."
        Assert ($measurements.workload.minimum_elapsed_ms -gt 0 -and $measurements.workload.median_elapsed_ms -ge $measurements.workload.minimum_elapsed_ms -and $measurements.workload.maximum_elapsed_ms -ge $measurements.workload.median_elapsed_ms) "Production timing is malformed."
        Assert ($measurements.response_bytes.canonical_report -gt 0 -and $measurements.response_bytes.lsp_projection -gt 0 -and $measurements.response_bytes.sarif_projection -gt 0) "Production response-size evidence is missing."
        Assert ($measurements.structural_proxies.third_party_dependencies_added -eq 0 -and $measurements.structural_proxies.unsafe_blocks_added -eq 0) "Production dependency or unsafe boundary changed."

        Assert ($platform.task -ceq "M1E-001" -and $platform.canonical_result_sha256 -match '^sha256:[0-9a-f]{64}$') "Platform evidence identity or hash changed."
        Assert ($platform.windows.canonical_result_matches -and $platform.ubuntu_wsl.canonical_result_matches -and $platform.windows.aggregate_check_passed -and $platform.ubuntu_wsl.aggregate_check_passed) "Canonical diagnostic artifact or aggregate gate did not reproduce on both platforms."
        Assert ($platform.ubuntu_wsl.network -ceq "locked_offline" -and $platform.windows.focused_tests_passed -eq 11 -and $platform.ubuntu_wsl.focused_tests_passed -eq 11) "Platform or offline diagnostic evidence changed."

        foreach ($relative in @(
            "crates/anvl-diagnostic/src/lib.rs",
            "crates/anvl-diagnostic/tests/diagnostic_report.rs",
            "conformance/cases/diagnostic-report/index.json",
            "spec/schemas/diagnostic-report.schema.json",
            "spec/schemas/repair-claim.schema.json",
            "tools/diagnostic-conformance.ps1",
            "tasks/M1E-001.json",
            "evidence/agent/M1E-001.json"
        )) {
            Assert (Test-Path -LiteralPath (Join-Path $repo $relative) -PathType Leaf) "Missing production artifact: $relative"
        }
        $task = Get-Content -Raw -LiteralPath (Join-Path $repo "tasks/M1E-001.json") | ConvertFrom-Json
        $evidence = Get-Content -Raw -LiteralPath (Join-Path $repo "evidence/agent/M1E-001.json") | ConvertFrom-Json
        Assert ($task.id -ceq "M1E-001" -and $task.status -ceq "complete") "M1E-001 task is not complete."
        Assert ($evidence.task_id -ceq "M1E-001" -and $evidence.results.schema_valid -eq $true -and $evidence.results.tests_failed -eq 0) "M1E-001 evidence is incomplete."
    }
}

Write-Host "Diagnostic envelope experiment verified: 48 cases, 30 mutations, 39 sources, five designs, 144 applicability states, zero unsafe/incomplete/stale applications; status $($results.status)."
