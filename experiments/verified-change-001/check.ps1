param([switch]$PassThru)

$ErrorActionPreference = "Stop"
$root = $PSScriptRoot

function Assert([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function Read-Json([string]$Name) {
    $path = Join-Path $root $Name
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { throw "Missing verified-change artifact: $Name" }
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
$protocol = Read-Json "research-protocol.json"
$cases = Read-Json "cases.json"
$holdouts = Read-Json "holdouts.json"
$metadata = Read-Json "preregistration-metadata.json"
$research = Read-Json "research.json"
$results = Read-Json "results.json"
$independentSummary = Read-Json "independent-results.json"
$mutations = Read-Json "mutations.json"
$productionTasks = Read-Json "tasks/index.json"
$productionTdd = Read-Json "production-tdd.json"
$productionMutations = Read-Json "production-mutations.json"
$productionMeasurements = Read-Json "production-measurements.json"
$productionPortability = Read-Json "production-portability.json"
$ownerReview = Read-Json "owner-review.json"

Assert ($manifest.schema -ceq "anvl-experiment/0.4.1" -and $manifest.experiment_id -ceq "verified-change-001" -and $manifest.human_gate -ceq "required") "Experiment identity or owner gate changed."
Assert ($metadata.task_id -ceq "M1C-003" -and $metadata.base_commit -ceq "cb6b99f39a64368e2e567076c3dda1709355de59") "Experiment task or base changed."
Assert ($metadata.status -ceq "protocol_and_holdouts_frozen_before_scoring_models_results_or_production") "Research timing disclosure changed."
Assert ($metadata.exploratory_research_disclosure.Length -gt 120) "Preregistration disclosure is incomplete."
Assert (@($metadata.owner_variables).Count -eq 8 -and $metadata.approval_required) "Owner decision surface changed."
Assert (@($manifest.hard_constraints).Count -eq 18) "Hard-constraint inventory changed."
Assert (@($audit.conflicts).Count -eq 5 -and @($audit.gaps).Count -eq 20) "Authority audit is incomplete."
Assert (@($cases.cases).Count -eq 48 -and @($holdouts.scenarios).Count -eq 20) "Frozen cases or mutations changed."

foreach ($name in $metadata.frozen_files) {
    Assert ($metadata.frozen_hashes.$name -ceq (File-Hash $name)) "Frozen input changed: $name"
}

$caseIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($case in $cases.cases) {
    Assert ($caseIds.Add([string]$case.id)) "Duplicate case: $($case.id)"
    Assert (-not [string]::IsNullOrWhiteSpace([string]$case.stratum)) "Case lacks stratum: $($case.id)"
    Assert (-not [string]::IsNullOrWhiteSpace([string]$case.expected)) "Case lacks expected result: $($case.id)"
}
$holdoutIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($holdout in $holdouts.scenarios) {
    Assert ($holdoutIds.Add([string]$holdout.id)) "Duplicate holdout: $($holdout.id)"
    Assert ($caseIds.Contains([string]$holdout.detects)) "Holdout names an unknown detecting case: $($holdout.id)"
}

$external = @($research.sources | Where-Object { $_.class -in @("external_official", "external_primary", "research_or_mechanized") })
$mechanized = @($research.sources | Where-Object class -eq "research_or_mechanized")
$contrary = @($research.sources | Where-Object contrary)
Assert (@($research.sources).Count -ge [int]$protocol.source_policy.minimum_sources) "Research source minimum not met."
Assert ($external.Count -ge [int]$protocol.source_policy.minimum_external_primary_or_official) "External primary/official source minimum not met."
Assert ($mechanized.Count -ge [int]$protocol.source_policy.minimum_research_or_mechanized) "Research/mechanized source minimum not met."
Assert ($contrary.Count -ge [int]$protocol.source_policy.minimum_contrary_findings) "Contrary-evidence minimum not met."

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
Assert ($model.frozen_cases -eq 48 -and $model.frozen_mutations -eq 20 -and $model.research_sources -eq 42) "Candidate model counts changed."
Assert (@($model.comparisons).Count -eq 6) "A component comparison is missing."
foreach ($comparison in $model.comparisons) {
    Assert (@($comparison.candidates | Where-Object hard_pass).Count -ge 1) "Comparison has no hard-pass candidate: $($comparison.name)"
    Assert (@($comparison.sensitivity | Where-Object winner -ne $comparison.selected).Count -eq 0) "Sensitivity changed selected candidate: $($comparison.name)"
}
Assert ($model.selection.transaction -ceq "immutable_stage_linked_capsules") "Transaction selection drifted."
Assert ($model.selection.payload -ceq "semantic_assertions_plus_versioned_edits") "Payload selection drifted."
Assert ($model.selection.capability -ceq "transitive_typed_lineage") "Capability selection drifted."
Assert ($model.selection.apply -ceq "immutable_output_generation") "Apply selection drifted."
Assert ($model.selection.context -ceq "bounded_definition_closure_plus_source") "Context selection drifted."
Assert ($model.selection.wedge -ceq "verified_change_cli_first") "Wedge selection drifted."
Assert ($model.record_probe.schemas -eq 4 -and $model.record_probe.required_fields -eq 36) "Record probe changed."
Assert ($model.record_probe.extra_field -ceq "unknown_field" -and $model.record_probe.unknown_stage -ceq "unknown_schema") "Record closure failed."
Assert (@($model.mutations).Count -eq 20 -and @($model.mutations | Where-Object { -not $_.detected }).Count -eq 0) "An architecture mutant survived."

Assert ($independent.state_scenarios -eq 2048 -and $independent.accepted_state_scenarios -eq 2) "Independent state corpus changed."
Assert ($independent.state_disagreements -eq 0 -and $independent.capability_disagreements -eq 0) "Independent model disagrees."
Assert ($independent.capability_replays -eq 256) "Capability replay corpus changed."
Assert (@($independent.mutation_counterexamples).Count -eq 10 -and @($independent.mutation_counterexamples | Where-Object { -not $_.detected }).Count -eq 0) "An independent mutation survived."
Assert ($independentSummary.model_output_hash -ceq $results.comparison.independent_output_hash) "Independent summary is stale."
Assert ($mutations.frozen_mutations -eq 20 -and $mutations.survivors -eq 0) "Mutation summary is stale."

Assert ($productionTasks.schema -ceq "anvl-verified-change-tasks/1" -and @($productionTasks.tasks).Count -eq 12) "Production task corpus is incomplete."
Assert (@($productionTasks.tasks | Where-Object class -CEQ "repair").Count -eq 4 -and @($productionTasks.tasks | Where-Object class -CEQ "refactor").Count -eq 4 -and @($productionTasks.tasks | Where-Object class -CEQ "hole").Count -eq 4) "Production task classes are not balanced."
$productionTaskIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($task in $productionTasks.tasks) {
    Assert ($productionTaskIds.Add([string]$task.id)) "Duplicate production task: $($task.id)"
    Assert (-not [string]::IsNullOrWhiteSpace([string]$task.base) -and -not [string]::IsNullOrWhiteSpace([string]$task.candidate)) "Production task lacks source: $($task.id)"
}
Assert ($productionTdd.schema -ceq "anvl-verified-change-production-tdd/1" -and @($productionTdd.cycles).Count -ge 4) "Production TDD record is incomplete."
Assert (@($productionTdd.cycles | Where-Object { $_.red.exit_code -ne 101 -or $_.green.exit_code -ne 0 -or $_.green.output_hash -notmatch '^sha256:[0-9a-f]{64}$' }).Count -eq 0) "Production TDD red/green evidence is incomplete."
Assert ($productionMutations.summary.reviewed -eq 20 -and $productionMutations.summary.detected -eq 20 -and $productionMutations.summary.survivors -eq 0) "A production mutation survived."
$productionTests = Get-Content -Raw -LiteralPath (Join-Path $root "../../crates/anvl-change/tests/verified_change.rs")
foreach ($mutation in $productionMutations.mutations) {
    Assert ($mutation.detected -and $productionTests.Contains("fn $($mutation.detector)()", [StringComparison]::Ordinal)) "Production mutation lacks an executable detector: $($mutation.id)"
}
Assert ($productionMeasurements.task_corpus_hash -ceq (File-Hash "tasks/index.json")) "Production measurements use a stale task corpus."
Assert ($productionMeasurements.method.tasks -eq 12 -and $productionMeasurements.method.modes -eq 2 -and $productionMeasurements.method.workflow_observations -eq 72) "Production measurement coverage changed."
Assert (@($productionMeasurements.modes).Count -eq 2 -and @($productionMeasurements.modes | Where-Object { $_.failed_workflows -ne 0 -or $_.successful_workflows -ne 36 }).Count -eq 0) "A measured production workflow failed."
Assert ($productionPortability.status -ceq "reproduced" -and $productionPortability.windows.artifact_hash -ceq $productionPortability.linux.artifact_hash -and $productionPortability.windows.accepted_workflows -eq 24 -and $productionPortability.linux.accepted_workflows -eq 24) "Cross-host production artifacts did not reproduce."
Assert ($ownerReview.schema -ceq "anvl-verified-change-owner-review/1" -and $ownerReview.task -ceq "M1C-003" -and $ownerReview.reviewer -ceq "hereswilson" -and $ownerReview.approval -ceq "approved") "Bounded owner review is incomplete."
Assert ($ownerReview.decision -ceq "compact_summary_default_exact_raw_evidence_retained") "Owner review disposition changed."
$productionIndependentOutput = (& (Join-Path $root "../../semantics/independent/verified-change.ps1") | Out-String)
$productionIndependent = $productionIndependentOutput | ConvertFrom-Json
Assert ($productionIndependent.lifecycle_scenarios -eq 2048 -and $productionIndependent.accepted_scenarios -eq 2 -and $productionIndependent.capability_replays -eq 256) "Independent production lifecycle replay changed."
Assert (@($productionIndependent.mutation_counterexamples | Where-Object { -not $_.detected }).Count -eq 0) "An independent production mutation survived."
Assert (Test-Path -LiteralPath (Join-Path $root "review-packet.md") -PathType Leaf) "Owner review packet is missing."
foreach ($property in $results.production_evidence.PSObject.Properties | Where-Object Name -ne "status") {
    $paths = @{
        task_corpus = "tasks/index.json"
        tdd = "production-tdd.json"
        mutations = "production-mutations.json"
        measurements = "production-measurements.json"
        portability = "production-portability.json"
        independent_model = "../../semantics/independent/verified-change.ps1"
        conformance_tool = "../../tools/change-conformance.ps1"
        review_packet = "review-packet.md"
        owner_review = "owner-review.json"
    }
    Assert ($property.Value -ceq (File-Hash $paths[$property.Name])) "Production evidence hash is stale: $($property.Name)"
}

$proposal = Get-Content -Raw -LiteralPath (Join-Path $root "proposal.md")
foreach ($needle in @("Decision 0029", "Proposal", "ValidationReceipt", "ApprovalGrant", "ApplicationReceipt", "immutable", "M1E", "source-to-executable", "no output")) {
    Assert ($proposal.Contains($needle, [StringComparison]::OrdinalIgnoreCase)) "Owner proposal misses: $needle"
}

Assert ($results.status -in @("proposed_owner_gate", "approved_implementation_active", "approved_implemented_platform_reproduced")) "Unknown results status."
$decisionPath = Join-Path $root "../../spec/decisions/0029-immutable-verified-change-capsules.md"
if ($results.status -ceq "proposed_owner_gate") {
    Assert (-not (Test-Path -LiteralPath $decisionPath)) "Decision 0029 exists before owner approval is recorded."
}
else {
    Assert (Test-Path -LiteralPath $decisionPath -PathType Leaf) "Approved Decision 0029 is missing."
    $decision = Get-Content -Raw -LiteralPath $decisionPath
    Assert ($decision.Contains("- Status: accepted", [StringComparison]::Ordinal)) "Decision 0029 is not accepted."
    Assert ($decision.Contains('approved by repository owner `hereswilson`', [StringComparison]::Ordinal)) "Decision 0029 lacks owner approval."
}

Write-Host "Verified-change experiment verified: 48 cases, 20 frozen mutations, 42 sources, 2,048 stage scenarios, 256 capability replays; status $($results.status)."
if ($PassThru) { Write-Output $productionIndependentOutput.TrimEnd("`r", "`n") }
