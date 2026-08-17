$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
$repo = Resolve-Path (Join-Path $root "../..")

function Assert([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function Read-Json([string]$Name) {
    $path = Join-Path $root $Name
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { throw "Missing Core SSA artifact: $Name" }
    Get-Content -Raw -LiteralPath $path | ConvertFrom-Json
}

function File-Hash([string]$Name) {
    "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $root $Name)).Hash.ToLowerInvariant())"
}

function Repo-Hash([string]$Name) {
    $path = Join-Path $repo $Name
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { throw "Missing production artifact: $Name" }
    "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath $path).Hash.ToLowerInvariant())"
}

function Text-Hash([string]$Text) {
    "sha256:$([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($Text))).ToLowerInvariant())"
}

function Normalized-Output([string]$Script) {
    ((& (Join-Path $root $Script) | Out-String).Replace("`r`n", "`n"))
}

$manifest = Read-Json "manifest.json"
$audit = Read-Json "audit.json"
$protocol = Read-Json "research-protocol.json"
$candidates = Read-Json "candidates.json"
$cases = Read-Json "cases.json"
$holdouts = Read-Json "holdouts.json"
$metadata = Read-Json "preregistration-metadata.json"
$research = Read-Json "research.json"
$results = Read-Json "results.json"
$owner = Read-Json "owner-review.json"
$task = Get-Content -Raw -LiteralPath (Join-Path $repo "tasks/M1D-001.json") | ConvertFrom-Json

Assert ($manifest.schema -ceq "anvl-experiment/0.4.1" -and $manifest.experiment_id -ceq "core-ssa-001" -and $manifest.human_gate -ceq "required") "Experiment identity or owner gate changed."
Assert ($metadata.task_id -ceq "M1D-001" -and $metadata.base_commit -ceq "8cc1efeac1b3f9cc7c0311d965ccc925db6675af") "Experiment task or base commit changed."
Assert ($metadata.status -ceq "protocol_frozen_after_exploratory_research_before_candidate_scoring_models_results_or_production") "Preregistration timing disclosure changed."
Assert ($metadata.exploratory_research_disclosure.Length -gt 180 -and $metadata.approval_required) "Preregistration disclosure or owner gate is incomplete."
Assert (@($metadata.owner_variables).Count -eq 10) "Owner decision surface changed."
Assert (@($manifest.hard_constraints).Count -eq 20) "Hard-constraint inventory changed."
Assert (@($audit.conflicts).Count -eq 3 -and @($audit.gaps).Count -eq 18) "Authority audit is incomplete."
Assert (@($cases.cases).Count -eq 64 -and @($holdouts.scenarios).Count -eq 30) "Frozen cases or holdouts changed."
Assert ($task.status -in @("in_progress", "pending_owner_review", "complete") -and $task.development.strategy -ceq "tdd") "M1D-001 task state or TDD contract changed."

foreach ($name in $metadata.frozen_files) {
    Assert ($metadata.frozen_hashes.$name -ceq (File-Hash $name)) "Frozen input changed: $name"
}

$caseIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($case in $cases.cases) {
    Assert ($caseIds.Add([string]$case.id)) "Duplicate case: $($case.id)"
    foreach ($field in @("stratum", "input", "expected")) {
        Assert (-not [string]::IsNullOrWhiteSpace([string]$case.$field)) "Case $($case.id) lacks $field."
    }
}
$holdoutIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($holdout in $holdouts.scenarios) {
    Assert ($holdoutIds.Add([string]$holdout.id)) "Duplicate holdout: $($holdout.id)"
    Assert ($caseIds.Contains([string]$holdout.detects)) "Holdout names an unknown detecting case: $($holdout.id)"
}

$representationIds = @($candidates.representations.id)
foreach ($id in @("traditional_phi_nodes", "typed_block_arguments", "continuation_expression_form", "regional_value_state_graph", "typed_non_ssa_cfg")) {
    Assert ($representationIds -ccontains $id) "Serious representation alternative disappeared: $id"
}

$external = @($research.sources | Where-Object class -ne "local_authority")
$mechanized = @($research.sources | Where-Object class -eq "research_or_mechanized")
$contrary = @($research.sources | Where-Object contrary)
Assert (@($research.sources).Count -ge [int]$protocol.source_policy.minimum_sources) "Research source minimum not met."
Assert ($external.Count -ge [int]$protocol.source_policy.minimum_external_primary_or_official) "External primary/official minimum not met."
Assert ($mechanized.Count -ge [int]$protocol.source_policy.minimum_research_or_mechanized) "Research/mechanized minimum not met."
Assert ($contrary.Count -ge [int]$protocol.source_policy.minimum_contrary_findings) "Contrary-evidence minimum not met."
Assert ($research.counts.total -eq @($research.sources).Count -and $research.counts.external_primary_or_official -eq $external.Count -and $research.counts.research_or_mechanized -eq $mechanized.Count -and $research.counts.contrary_findings -eq $contrary.Count) "Declared research counts are stale."
$sourceIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($source in $research.sources) {
    Assert ($sourceIds.Add([string]$source.id)) "Duplicate source: $($source.id)"
    foreach ($field in @("locator", "pin", "finding", "caution")) {
        Assert (-not [string]::IsNullOrWhiteSpace([string]$source.$field)) "Source $($source.id) lacks $field."
    }
    Assert (@($source.strata).Count -gt 0) "Source lacks strata: $($source.id)"
}
foreach ($stratum in $protocol.coverage_strata) {
    Assert (@($research.sources | Where-Object { $_.strata -contains $stratum }).Count -ge 2) "Under-covered research stratum: $stratum"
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
Assert ($model.frozen_cases -eq 64 -and $model.frozen_mutations -eq 30 -and $model.research_sources -eq 48) "Candidate model counts changed."
Assert (@($model.comparisons).Count -eq 7) "A component comparison is missing."
foreach ($comparison in $model.comparisons) {
    Assert (@($comparison.candidates | Where-Object hard_pass).Count -ge 1) "Comparison has no hard-pass candidate: $($comparison.name)"
    Assert (@($comparison.sensitivity | Where-Object winner -ne $comparison.selected).Count -eq 0) "Sensitivity changed selection: $($comparison.name)"
}
Assert ($model.selection.representation -ceq "typed_block_arguments") "Representation selection drifted."
Assert ($model.selection.construction -ceq "sealed_block_lazy_ssa") "Construction selection drifted."
Assert ($model.selection.verification -ceq "ordered_recompute") "Verifier selection drifted."
Assert ($model.selection.dominance -ceq "cooper_rpo") "Dominance selection drifted."
Assert ($model.selection.ownership -ceq "explicit_ops_path_state") "Ownership selection drifted."
Assert ($model.selection.panic -ceq "explicit_terminator_edges") "Panic selection drifted."
Assert ($model.selection.identity -ceq "ordinal_plus_semantic_subject") "Identity selection drifted."
Assert (@($model.mutations).Count -eq 30 -and @($model.mutations | Where-Object { -not $_.detected }).Count -eq 0) "An architecture mutation survived."
Assert ($model.dominance_probe.enumerated_graphs -eq 4096 -and $independent.enumerated_graphs -eq 4096) "Dominance corpus changed."
Assert ($model.dominance_probe.fully_reachable_graphs -eq 2432 -and $independent.fully_reachable_graphs -eq 2432) "Reachable dominance corpus changed."
Assert ($model.dominance_probe.relation_hash -ceq $independent.relation_hash -and $independent.relation_hash -ceq $results.comparison.dominance_relation_hash) "Independent dominance models disagree."

$proposal = Get-Content -Raw -LiteralPath (Join-Path $root "proposal.md")
foreach ($needle in @("anvl-core-ssa/0.1", "typed block arguments", "sealed-block", "ResourceAbort", "Cooper", "4,096", "unreachable", "critical edges", "no new dependency", "owner approval")) {
    Assert ($proposal.Contains($needle, [StringComparison]::OrdinalIgnoreCase)) "Owner proposal misses: $needle"
}
Assert ($owner.proposal_hash -ceq (File-Hash "proposal.md") -and $owner.review_packet_hash -ceq (File-Hash "review-packet.md")) "Owner packet hash is stale."

$decisionPath = Join-Path $repo "spec/decisions/0030-bounded-block-argument-core-ssa.md"
if ($results.status -ceq "proposed_owner_gate") {
    Assert ($owner.approval -ceq "pending" -and $null -eq $owner.reviewer -and $null -eq $owner.decision) "Owner review was inferred before approval."
    Assert (-not (Test-Path -LiteralPath $decisionPath)) "Decision 0030 exists before owner approval."
}
else {
    Assert ($results.status -in @("approved_implementation_active", "approved_implemented_platform_reproduced")) "Unknown experiment status."
    Assert ($owner.approval -ceq "approved" -and $owner.reviewer -ceq "hereswilson") "Owner approval is missing."
    Assert (Test-Path -LiteralPath $decisionPath -PathType Leaf) "Approved Decision 0030 is missing."
}

if ($results.status -ceq "approved_implemented_platform_reproduced") {
    $productionTdd = Read-Json "production-tdd.json"
    $productionMutations = Read-Json "production-mutations.json"
    $productionMeasurements = Read-Json "production-measurements.json"
    $productionArtifacts = [ordered]@{
        implementation_hash = "crates/anvl-ssa/src/lib.rs"
        test_hash = "crates/anvl-ssa/tests/core_ssa.rs"
        conformance_binary_hash = "crates/anvl-ssa/src/bin/anvl-ssa-conformance.rs"
        measurement_binary_hash = "crates/anvl-ssa/src/bin/anvl-ssa-measure.rs"
        conformance_tool_hash = "tools/ssa-conformance.ps1"
        conformance_fixture_hash = "conformance/cases/ssa/index.json"
        tdd_hash = "experiments/core-ssa-001/production-tdd.json"
        mutation_hash = "experiments/core-ssa-001/production-mutations.json"
        measurement_hash = "experiments/core-ssa-001/production-measurements.json"
    }
    foreach ($artifact in $productionArtifacts.GetEnumerator()) {
        Assert ($results.production.($artifact.Key) -ceq (Repo-Hash $artifact.Value)) "Production artifact hash is stale: $($artifact.Value)"
    }
    Assert ($task.status -ceq "complete") "A reproduced production result requires M1D-001 to be complete."
    Assert ((Test-Path -LiteralPath (Join-Path $repo "evidence/agent/M1D-001.json") -PathType Leaf)) "M1D-001 evidence is missing."
    Assert ($productionTdd.strategy -ceq "fail_first_tdd" -and $productionTdd.green.passed -eq $results.production.focused_tests -and $productionTdd.green.failed -eq 0) "Production TDD evidence is stale."
    Assert ($productionMutations.killed -eq $productionMutations.total -and $productionMutations.total -eq $results.production.reviewed_production_mutations) "Production mutation evidence is stale or has survivors."
    Assert ($productionMeasurements.reproducibility.canonical_conformance_artifact_equal -and $productionMeasurements.reproducibility.focused_tests_equal -and $productionMeasurements.reproducibility.structural_metrics_equal) "Production platform reproduction is incomplete."
    Assert ($results.production.windows_and_locked_offline_wsl_equal -and $results.production.third_party_dependencies_added -eq 0) "Production portability or dependency claim changed."
}

Write-Host "Core SSA experiment verified: 64 cases, 30 mutations, 48 sources, 4,096 exhaustive CFGs, zero dominance disagreements; status $($results.status)."
