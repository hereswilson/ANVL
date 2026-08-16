$ErrorActionPreference = "Stop"
$root = $PSScriptRoot

function Read-Json([string]$Name) {
    $path = Join-Path $root $Name
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) {
        throw "Missing required effect-contract-resource artifact: $Name"
    }
    Get-Content -Raw -LiteralPath $path | ConvertFrom-Json
}

function Assert([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function File-Hash([string]$Name) {
    "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $root $Name)).Hash.ToLowerInvariant())"
}

$frozenHashes = [ordered]@{
    "manifest.json" = "sha256:7f39f9bc400833461c2241c721c679854328ae29e8e28d432354180bdc05481b"
    "audit.json" = "sha256:58dc3d16f1e510af18f3e550f6ccae033fde0ff8cfc94e6693b219512b7cc8df"
    "research-protocol.json" = "sha256:eb7fe8459f569f81113ca0fa673f1219e644fc20cad39762e0417afdfcc7e8ab"
    "candidates.json" = "sha256:1febe2f48c5a512a8e170700a9c27f749bd407a9f4b643381f4a5c1a1113dbea"
    "cases.json" = "sha256:cd35149367b9789e312ae216e0f85a0aa91a591b29376f5298e42de6f1daa291"
    "holdouts.json" = "sha256:e1a9e02a6c93cd7d86ceade874a11f42b5c77809c5dcf91516f3758d30004a53"
}
foreach ($entry in $frozenHashes.GetEnumerator()) {
    Assert ((File-Hash $entry.Key) -ceq $entry.Value) "Frozen input changed: $($entry.Key)"
}

$manifest = Read-Json "manifest.json"
$metadata = Read-Json "preregistration-metadata.json"
$correction = Read-Json "preregistration-correction-001.json"
$audit = Read-Json "audit.json"
$protocol = Read-Json "research-protocol.json"
$candidates = Read-Json "candidates.json"
$cases = Read-Json "cases.json"
$holdouts = Read-Json "holdouts.json"
$research = Read-Json "research.json"
$executionNotes = Read-Json "execution-notes.json"
$productionMeasurements = Read-Json "production-measurements.json"
$productionTdd = Read-Json "production-tdd.json"

Assert ($manifest.experiment_id -ceq "effect-contract-resource-001") "Wrong experiment identity."
Assert ($manifest.human_gate -ceq "required") "Repository-owner promotion must remain required."
Assert ($metadata.task_id -ceq "M1B-008" -and $metadata.status -ceq "frozen_before_research_and_results") "Preregistration metadata drifted."
Assert ($correction.original_manifest_hash -ceq "sha256:c1b30bc7eee1ec91b6261abdc463b30af0898cc1c8990c3d83a2b9198d594aae") "Original preregistration hash was not preserved."
Assert (@($manifest.hard_constraints).Count -ge 12) "Hard constraints are incomplete."
Assert (@($manifest.candidates).Count -eq 17) "Manifest candidate coverage drifted."
Assert (@($cases.cases).Count -eq 52) "Frozen common case count drifted."
Assert (@($holdouts.scenarios).Count -eq 16) "Frozen holdout count drifted."
Assert (@($metadata.owner_variables).Count -eq 9) "Owner-variable count drifted."
Assert (@($audit.conflicts).Count -ge 4 -and @($audit.gaps).Count -ge 12) "Authority audit is incomplete."

$candidateIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($axis in @($candidates.effect_candidates, $candidates.contract_candidates, $candidates.resource_candidates)) {
    foreach ($candidate in $axis) { Assert ($candidateIds.Add([string]$candidate.id)) "Duplicate candidate id: $($candidate.id)" }
}
foreach ($id in $manifest.candidates) { Assert ($candidateIds.Contains([string]$id)) "Manifest cites unknown candidate: $id" }

$caseIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($case in $cases.cases) { Assert ($caseIds.Add([string]$case.id)) "Duplicate case id: $($case.id)" }
$mutationIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($mutation in $protocol.mutations) { $null = $mutationIds.Add([string]$mutation) }
foreach ($holdout in $holdouts.scenarios) {
    Assert ($caseIds.Contains([string]$holdout.case)) "Holdout $($holdout.id) cites unknown case."
    Assert ($mutationIds.Contains([string]$holdout.detects)) "Holdout $($holdout.id) cites unknown mutation."
}
Assert ($mutationIds.Count -eq @($holdouts.scenarios).Count) "Every mutation must have one detecting holdout."

Assert (@($research.sources).Count -ge [int]$protocol.source_policy.minimum_sources) "Research source minimum not met."
Assert (@($research.sources | Where-Object contrary).Count -ge [int]$protocol.source_policy.minimum_contrary_findings) "Contrary-evidence minimum not met."
$strataCounts = @{}
foreach ($stratum in $protocol.coverage_strata) { $strataCounts[[string]$stratum] = 0 }
foreach ($source in $research.sources) {
    Assert (-not [string]::IsNullOrWhiteSpace([string]$source.url)) "Source $($source.id) lacks a locator."
    Assert (-not [string]::IsNullOrWhiteSpace([string]$source.finding)) "Source $($source.id) lacks a finding."
    Assert (-not [string]::IsNullOrWhiteSpace([string]$source.caution)) "Source $($source.id) lacks a caution."
    foreach ($stratum in $source.strata) {
        Assert ($strataCounts.ContainsKey([string]$stratum)) "Source $($source.id) cites unknown stratum."
        $strataCounts[[string]$stratum]++
    }
}
foreach ($stratum in $strataCounts.Keys) {
    Assert ($strataCounts[$stratum] -ge [int]$protocol.source_policy.minimum_sources_per_stratum) "Research stratum $stratum is under-covered."
}

$modelOutput = & (Join-Path $root "model.ps1") | Out-String
$formalOutput = & (Join-Path $root "formal-model.ps1") | Out-String
$results = Read-Json "results.json"
$formal = Read-Json "formal-results.json"
$mutations = Read-Json "mutations.json"

Assert ($results.status -ceq "approved_implementation_active") "Approved implementation status is stale."
Assert (("sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $root "../../spec/decisions/0026-bounded-closed-effects-contracts-resources.md")).Hash.ToLowerInvariant())") -ceq "sha256:46d172384848b9e41fe126877d9d1c8247b9dfa50467052e0208ba858617d2f6") "Accepted Decision 0026 changed without review."
foreach ($entry in $frozenHashes.GetEnumerator()) {
    Assert ($results.input_hashes.$($entry.Key) -ceq $entry.Value) "Result frozen hash is stale: $($entry.Key)"
}
foreach ($name in @("preregistration-correction-001.json", "preregistration-metadata.json", "research.json", "model.ps1")) {
    Assert ($results.input_hashes.$name -ceq (File-Hash $name)) "Result hash is stale: $name"
}
Assert (@($results.component_coverage).Count -eq $candidateIds.Count) "Not every frozen component candidate was evaluated."
Assert (@($results.configurations).Count -eq 15) "One-axis-at-a-time configuration count drifted."
foreach ($configuration in $results.configurations) {
    Assert (@($configuration.case_rows).Count -eq @($cases.cases).Count) "Configuration $($configuration.id) lacks common cases."
    Assert (@($configuration.case_rows | Where-Object { -not $_.trace_hash -or [int]$_.operations -lt 1 }).Count -eq 0) "Configuration $($configuration.id) has a non-executable row."
}
Assert (@($results.hard_constraint_survivors).Count -ge 3) "No meaningful candidate set survived hard constraints."
Assert (@($results.owner_variables).Count -eq @($metadata.owner_variables).Count) "Owner proposal matrix is incomplete."
Assert ($results.selection.effect_analysis -ceq "first_principles_observation_lattice") "First-principles effect selection drifted."
Assert ($results.selection.execution_algorithm -ceq "finite_summary_worklist") "Selected execution algorithm drifted."
Assert ($results.selection.contract_strategy -ceq "bounded_static_discharge_plus_runtime") "Selected contract strategy drifted."
Assert ($results.selection.resource_strategy -ceq "alloc_effect_plus_explicit_fallibility") "Selected resource strategy drifted."
Assert (@($results.metamorphics.PSObject.Properties | Where-Object Value -ne $true).Count -eq 0) "A metamorphic relation failed."

Assert (@($mutations.rows).Count -eq @($protocol.mutations).Count) "Not every mutation was executed."
Assert (@($mutations.rows | Where-Object detected -ne $true).Count -eq 0) "A seeded mutation survived."
Assert (@($mutations.rows | Where-Object { -not $_.baseline_trace_hash -or -not $_.mutated_trace_hash -or $_.baseline_trace_hash -ceq $_.mutated_trace_hash }).Count -eq 0) "A mutation lacks distinct executed traces."
Assert ($results.mutations.artifact_hash -ceq (File-Hash "mutations.json")) "Mutation summary is stale."

Assert ($formal.model_hash -ceq (File-Hash "formal-model.ps1")) "Independent model output is stale."
Assert ([int]$formal.graphs_explored -gt 1000 -and [int]$formal.fixed_point_steps -gt 1000) "Independent fixed-point explorer did too little work."
Assert ([int]$formal.fixed_point_mismatches -eq 0) "Independent least-fixed-point oracle disagreed."
Assert ([int]$formal.contract_states -gt 100 -and [int]$formal.contract_violations -eq 0) "Independent contract-state checking failed."
Assert ([int]$formal.resource_states -gt 10 -and [int]$formal.resource_violations -eq 0) "Independent resource-state checking failed."
Assert ($formal.replay_hash_a -ceq $formal.replay_hash_b) "Independent explorer is order-dependent."
Assert (@($formal.invariants).Count -ge 6 -and @($formal.invariants | Where-Object holds -ne $true).Count -eq 0) "An independent invariant failed."

Assert (@($executionNotes.events | Where-Object id -CEQ "X08-owner-approval").Count -eq 1) "Owner approval is absent from execution history."
Assert ([int]$productionTdd.red.exit_code -ne 0 -and [int]$productionTdd.final_green.exit_code -eq 0) "Production red-green history is incomplete."
Assert ([int]$productionTdd.audit_expansion.tests -ge 16 -and [int]$productionTdd.final_green.tests -eq [int]$productionTdd.audit_expansion.tests) "Production audit expansion is stale."

Assert ($productionMeasurements.experiment_id -ceq "effect-contract-resource-001") "Wrong production-measurement experiment identity."
Assert ([int]$productionMeasurements.workload.samples_per_host -ge 21) "Production measurement sample count is too small."
Assert ([int]$productionMeasurements.workload.functions -ge 128 -and [int]$productionMeasurements.workload.contracts -ge 128) "Production workload is not representative."
Assert ([int]$productionMeasurements.windows.dependencies_added -eq 0 -and [int]$productionMeasurements.ubuntu_wsl.dependencies_added -eq 0) "Production effect analysis added a dependency."
Assert ($productionMeasurements.cross_host_determinism.checking_operations_equal -eq $true) "Production checking operations differ across hosts."
Assert ($productionMeasurements.cross_host_determinism.effect_metrics_equal -eq $true) "Production effect metrics differ across hosts."
Assert ($productionMeasurements.cross_host_determinism.retained_state_proxy_bytes_equal -eq $true) "Production retained-state proxies differ across hosts."
Assert ($productionMeasurements.cross_host_determinism.diagnostic_signatures_equal -eq $true) "Production diagnostic signatures differ across hosts."
foreach ($field in @("checking_operations", "effect_functions", "call_edges", "effect_insertions", "worklist_visits", "contracts_proved", "contracts_checked", "infallible_allocations", "fallible_allocations", "retained_state_proxy_bytes", "distinct_diagnostic_signatures")) {
    Assert ([long]$productionMeasurements.windows.$field -eq [long]$productionMeasurements.ubuntu_wsl.$field) "Production field differs across hosts: $field"
}

Write-Host "Effect/contract/resource experiment verified: $($candidateIds.Count) components in $(@($results.configurations).Count) configurations, $(@($cases.cases).Count) frozen cases, $(@($holdouts.scenarios).Count) mutations, $(@($research.sources).Count) sources, and $([int]$formal.graphs_explored) independent graphs; Decision 0026 accepted and production measurements reproduced on two hosts."
