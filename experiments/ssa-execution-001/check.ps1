$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
$repo = Resolve-Path (Join-Path $root "../..")

function Assert([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function Read-Json([string]$Name) {
    $path = Join-Path $root $Name
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { throw "Missing SSA execution artifact: $Name" }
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
$candidates = Read-Json "candidates.json"
$cases = Read-Json "cases.json"
$holdouts = Read-Json "holdouts.json"
$metadata = Read-Json "preregistration-metadata.json"
$research = Read-Json "research.json"
$results = Read-Json "results.json"
$owner = Read-Json "owner-review.json"

Assert ($manifest.schema -ceq "anvl-experiment/0.4.1" -and $manifest.experiment_id -ceq "ssa-execution-001" -and $manifest.human_gate -ceq "required") "Experiment identity or owner gate changed."
Assert ($metadata.task_id -ceq "M1D-002" -and $metadata.base_commit -ceq "4554165d1b8cfded11276a42cf6bb19113a8ba1b") "Experiment task or base commit changed."
Assert ($metadata.status -ceq "protocol_frozen_after_authority_audit_and_exploratory_research_before_candidate_scoring_models_results_owner_decision_or_production") "Preregistration timing disclosure changed."
Assert ($metadata.exploratory_research_disclosure.Length -gt 240 -and $metadata.approval_required) "Preregistration disclosure or owner gate is incomplete."
Assert (@($manifest.hard_constraints).Count -eq 15) "Hard-constraint inventory changed."
Assert (@($audit.conflicts).Count -eq 5 -and @($audit.gaps).Count -eq 16) "Authority audit is incomplete."
Assert (@($cases.frozen_cases).Count -eq 40 -and @($holdouts.mutations).Count -eq 24) "Frozen cases or holdouts changed."

foreach ($name in $metadata.frozen_files) {
    Assert ($metadata.frozen_hashes.$name -ceq (File-Hash $name)) "Frozen input changed: $name"
}

$caseIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($case in $cases.frozen_cases) {
    Assert ($caseIds.Add([string]$case.id)) "Duplicate case: $($case.id)"
    Assert (-not [string]::IsNullOrWhiteSpace([string]$case.kind)) "Case lacks kind: $($case.id)"
    Assert (@($case.features).Count -gt 0) "Case lacks features: $($case.id)"
    Assert (-not [string]::IsNullOrWhiteSpace([string]$case.expectation)) "Case lacks expectation: $($case.id)"
}
$mutationIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($mutation in $holdouts.mutations) {
    Assert ($mutationIds.Add([string]$mutation.id)) "Duplicate mutation: $($mutation.id)"
    Assert (-not [string]::IsNullOrWhiteSpace([string]$mutation.mutation)) "Mutation lacks change: $($mutation.id)"
    Assert (-not [string]::IsNullOrWhiteSpace([string]$mutation.detects)) "Mutation lacks detector: $($mutation.id)"
}

foreach ($group in @("execution", "call_state", "generation", "observation")) {
    Assert (@($candidates.$group).Count -ge 2) "Serious candidate group is incomplete: $group"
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
Assert ($model.frozen_cases -eq 40 -and $model.frozen_mutations -eq 24 -and $model.research_sources -eq 30) "Candidate model counts changed."
Assert (@($model.comparisons).Count -eq 4) "A component comparison is missing."
foreach ($comparison in $model.comparisons) {
    Assert (@($comparison.candidates | Where-Object hard_pass).Count -ge 1) "Comparison has no hard-pass candidate: $($comparison.name)"
    Assert (@($comparison.sensitivity | Where-Object winner -ne $comparison.selected).Count -eq 0) "Sensitivity changed selection: $($comparison.name)"
}
Assert ($model.selection.execution -ceq "direct_iterative_ssa_machine") "Execution selection drifted."
Assert ($model.selection.call_state -ceq "explicit_dual_exit_inout_results") "Call-state selection drifted."
Assert ($model.selection.generation -ceq "semantic_path_templates_plus_bounded_systematic_enumeration") "Generator selection drifted."
Assert ($model.selection.observation -ceq "exact_semantic_projection") "Observation selection drifted."
Assert (@($model.mutations).Count -eq 24 -and @($model.mutations | Where-Object { -not $_.detected_by_frozen_boundary }).Count -eq 0) "A frozen mutation lacks a detector."
Assert ($model.state_probe.signature_hash -ceq $independent.signature_hash -and $independent.signature_hash -ceq $results.comparison.terminal_state_signature_hash) "Independent terminal-state models disagree."

$proposal = Get-Content -Raw -LiteralPath (Join-Path $root "proposal.md")
foreach ($needle in @("anvl-core-ssa/0.2", "inout", "requires", "ensures", "ResourceAbort", "direct iterative", "semantic-path", "no third-party dependency", "owner approval")) {
    Assert ($proposal.Contains($needle, [StringComparison]::OrdinalIgnoreCase)) "Owner proposal misses: $needle"
}
Assert ($owner.proposal_hash -ceq (File-Hash "proposal.md") -and $owner.review_packet_hash -ceq (File-Hash "review-packet.md")) "Owner packet hash is stale."

$decisionPath = Join-Path $repo "spec/decisions/0031-explicit-executable-core-ssa.md"
if ($results.status -ceq "proposed_owner_gate") {
    Assert ($owner.approval -ceq "pending" -and $null -eq $owner.reviewer -and $null -eq $owner.decision) "Owner review was inferred before approval."
    Assert (-not (Test-Path -LiteralPath $decisionPath)) "Decision 0031 exists before owner approval."
}
else {
    Assert ($results.status -in @("approved_implementation_active", "approved_implemented_platform_reproduced")) "Unknown experiment status."
    Assert ($owner.approval -ceq "approved" -and $owner.reviewer -ceq "hereswilson") "Owner approval is missing."
    Assert (Test-Path -LiteralPath $decisionPath -PathType Leaf) "Approved Decision 0031 is missing."
}

if ($results.status -ceq "approved_implemented_platform_reproduced") {
    $productionTdd = Read-Json "production-tdd.json"
    $productionMutations = Read-Json "production-mutations.json"
    $productionMeasurements = Read-Json "production-measurements.json"
    $platform = Read-Json "platform-conformance.json"
    $conformance = Get-Content -Raw -LiteralPath (Join-Path $repo "conformance/cases/ssa-execution/index.json") | ConvertFrom-Json

    Assert ($productionTdd.strategy -ceq "fail_first_tdd" -and $productionTdd.green.passed -eq 21 -and $productionTdd.green.failed -eq 0) "Production TDD evidence is incomplete."
    Assert ($productionMutations.killed -eq 24 -and $productionMutations.total -eq 24 -and @($productionMutations.mutants).Count -eq 24) "Production mutation evidence is incomplete."
    Assert ($productionMeasurements.workload.generated_differential_cases_per_run -eq 27 -and $productionMeasurements.structural_proxies.third_party_dependencies_added -eq 0 -and $productionMeasurements.structural_proxies.unsafe_blocks_added -eq 0) "Production measurement boundary changed."
    Assert ($platform.windows.execution_tests_passed -eq 21 -and $platform.ubuntu_wsl.execution_tests_passed -eq 21 -and $platform.windows.core_verifier_tests_passed -eq 33 -and $platform.ubuntu_wsl.core_verifier_tests_passed -eq 33) "Platform test counts are stale."
    Assert ($platform.windows.canonical_result_matches -eq $true -and $platform.ubuntu_wsl.canonical_result_matches -eq $true -and $platform.canonical_result_sha256 -ceq $results.production.canonical_result_sha256) "Platform canonical evidence is inconsistent."
    Assert ($results.production.generated_cases -eq 27 -and $results.production.generated_agreements -eq 27 -and $results.production.generated_disagreements -eq 0 -and $results.production.frozen_cases_accounted -eq 40 -and $results.production.frozen_mutations_killed -eq 24) "Production differential summary is stale."
    Assert ($conformance.status -ceq "complete" -and $conformance.frozen_case_count -eq 40 -and @($conformance.rust_tests).Count -eq 21) "Production conformance ledger is incomplete."
    foreach ($path in @("crates/anvl-ssa/src/interpreter.rs", "crates/anvl-ssa/src/bin/anvl-ssa-differential.rs", "crates/anvl-ssa/tests/ssa_execution.rs", "tools/ssa-differential.ps1")) {
        Assert (Test-Path -LiteralPath (Join-Path $repo $path) -PathType Leaf) "Missing production artifact: $path"
    }
}

Write-Host "SSA execution experiment verified: 40 cases, 24 mutations, 30 sources, four stable comparisons, zero terminal-state disagreements; status $($results.status)."
