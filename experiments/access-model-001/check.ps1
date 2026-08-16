$ErrorActionPreference = "Stop"
$root = $PSScriptRoot

function Read-Json([string]$Name) {
    $path = Join-Path $root $Name
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) {
        throw "Missing required access-model artifact: $Name"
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
    "manifest.json" = "sha256:220e837dc35f876119f68f78de35436d9e5ed11420d8037cd45165506258e586"
    "audit.json" = "sha256:2adc05165180680b1dc2a0a44f057f025a9ab72875bfa6af2f8e659eec844b4e"
    "research-protocol.json" = "sha256:7e0a74d423be84a3475db313415ab05c63665de4132eb7308488c012c7dbe387"
    "candidates.json" = "sha256:d11389d33ce06fd1b27f3da6eb6cf64b9678152ee2fade51844a8efc2aadbfe1"
    "cases.json" = "sha256:6e461aac875caeb583317bb4bdfadb278268b70edbe3bcabfd9640591e8dc5a9"
    "holdouts.json" = "sha256:f89ad207950d86fbcfffcdc834c7f66d9f3feb463f5dae20028c63ff70be3130"
}
foreach ($entry in $frozenHashes.GetEnumerator()) {
    Assert ((File-Hash $entry.Key) -ceq $entry.Value) "Frozen input changed: $($entry.Key)"
}

$manifest = Read-Json "manifest.json"
$audit = Read-Json "audit.json"
$protocol = Read-Json "research-protocol.json"
$candidates = Read-Json "candidates.json"
$cases = Read-Json "cases.json"
$holdouts = Read-Json "holdouts.json"
$amendment = Read-Json "execution-amendment.json"
$supplemental = Read-Json "supplemental-cases.json"
$ownerAmendment = Read-Json "owner-review-amendment.json"
$productionMeasurements = Read-Json "production-measurements.json"

Assert ($manifest.experiment_id -ceq "access-model-001") "Wrong experiment identity."
Assert ($manifest.human_gate -ceq "required") "Repository-owner promotion must remain required."
Assert (@($manifest.hard_constraints).Count -ge 10) "Hard constraints are incomplete."
Assert (@($candidates.candidates).Count -ge 5) "At least five serious candidates are required."
Assert (@($cases.cases).Count -ge 40) "The common access corpus is incomplete."
Assert (@($cases.owner_variables).Count -ge 5) "Owner variables are incomplete."
Assert (@($holdouts.scenarios).Count -ge 18) "The adversarial holdout corpus is incomplete."
Assert (@($protocol.coverage_strata).Count -ge 9) "Research breadth is incomplete."
Assert ([int]$protocol.source_policy.minimum_sources -ge 30) "Research source minimum was weakened."
Assert ([int]$protocol.source_policy.minimum_sources_per_stratum -ge 3) "Per-stratum research minimum was weakened."
Assert ([int]$protocol.source_policy.minimum_contrary_findings -ge 10) "Contrary-evidence minimum was weakened."
Assert (@($audit.conflicts).Count -ge 4) "The authority conflict audit is incomplete."
Assert (@($audit.gaps).Count -ge 8) "The authority gap audit is incomplete."
Assert ($amendment.amendment_id -ceq "A01-index-designation") "Wrong execution amendment."
foreach ($entry in $frozenHashes.GetEnumerator()) {
    Assert ($amendment.frozen_inputs_preserved.$($entry.Key) -ceq $entry.Value) "Amendment does not preserve frozen input: $($entry.Key)"
}
Assert ($amendment.added_owner_variable.id -ceq "V06-index-typing-and-static-key") "The post-freeze index owner variable is missing."
Assert ($supplemental.amendment_id -ceq $amendment.amendment_id) "Supplemental cases do not cite the amendment."
Assert (@($supplemental.cases).Count -ge 9) "Supplemental index cases are incomplete."
Assert ($ownerAmendment.amendment_id -ceq "A02-copy-read-duration") "Wrong owner-review amendment."
Assert ($ownerAmendment.owner -ceq "hereswilson") "Owner-review amendment lacks repository-owner identity."
Assert ($ownerAmendment.owner_outcome -ceq "approved_revised_decision_0025") "Revised Decision 0025 is not recorded as approved."

$candidateIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($candidate in $candidates.candidates) {
    Assert ($candidateIds.Add([string]$candidate.id)) "Duplicate candidate id: $($candidate.id)"
}
foreach ($id in $manifest.candidates) {
    Assert ($candidateIds.Contains([string]$id)) "Manifest cites unknown candidate: $id"
}
$caseIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($case in $cases.cases) {
    Assert ($caseIds.Add([string]$case.id)) "Duplicate case id: $($case.id)"
}
$mutationIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($mutation in $protocol.mutations) { $null = $mutationIds.Add([string]$mutation) }
foreach ($holdout in $holdouts.scenarios) {
    Assert ($caseIds.Contains([string]$holdout.case)) "Holdout $($holdout.id) cites unknown case."
    Assert ($mutationIds.Contains([string]$holdout.detects)) "Holdout $($holdout.id) cites unknown mutation."
}
Assert (@($mutationIds).Count -eq @($holdouts.scenarios).Count) "Every seeded mutation must have one detecting holdout."

$research = Read-Json "research.json"
Assert (@($research.sources).Count -ge [int]$protocol.source_policy.minimum_sources) "Research source minimum not met."
Assert (@($research.contrary_evidence).Count -ge [int]$protocol.source_policy.minimum_contrary_findings) "Contrary evidence minimum not met."
$sourceIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
$strataCounts = @{}
foreach ($stratum in $protocol.coverage_strata) { $strataCounts[[string]$stratum] = 0 }
foreach ($source in $research.sources) {
    Assert ($sourceIds.Add([string]$source.id)) "Duplicate research source id: $($source.id)"
    Assert (-not [string]::IsNullOrWhiteSpace([string]$source.url)) "Source $($source.id) lacks a locator."
    Assert (-not [string]::IsNullOrWhiteSpace([string]$source.pin)) "Source $($source.id) lacks a pin."
    Assert (-not [string]::IsNullOrWhiteSpace([string]$source.finding)) "Source $($source.id) lacks a transferable finding."
    Assert (-not [string]::IsNullOrWhiteSpace([string]$source.caution)) "Source $($source.id) lacks a caution."
    foreach ($stratum in $source.strata) {
        Assert ($strataCounts.ContainsKey([string]$stratum)) "Source $($source.id) cites an unknown stratum."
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
$executionNotes = Read-Json "execution-notes.json"
$measurements = Read-Json "measurements.json"
Assert ($results.status -ceq "owner_decision_required") "Experiment results must stop at the owner gate."
foreach ($entry in $frozenHashes.GetEnumerator()) {
    Assert ($results.input_hashes.$($entry.Key) -ceq $entry.Value) "Result hash is stale: $($entry.Key)"
}
Assert ($results.input_hashes."research.json" -ceq (File-Hash "research.json")) "Research hash is stale."
Assert ($results.input_hashes."execution-amendment.json" -ceq (File-Hash "execution-amendment.json")) "Execution-amendment hash is stale."
Assert ($results.input_hashes."supplemental-cases.json" -ceq (File-Hash "supplemental-cases.json")) "Supplemental-case hash is stale."
Assert ($results.input_hashes."model.ps1" -ceq (File-Hash "model.ps1")) "Candidate model hash is stale."
Assert (@($results.candidates).Count -eq @($candidates.candidates).Count) "Not every candidate was evaluated."
Assert (@($results.hard_constraint_survivors).Count -ge 1) "No candidate survived hard constraints."
Assert (@($results.owner_variables).Count -eq (@($cases.owner_variables).Count + 1)) "Owner-variable matrix is incomplete."
Assert (@($results.owner_variables | Where-Object id -CEQ "V06-index-typing-and-static-key").Count -eq 1) "V06 is missing from results."
Assert ($results.execution.engine -ceq "normalized_place_access_transition_model/1") "Candidate outcomes are not backed by the executable access model."
Assert ([int]$results.execution.resolved_cases -eq 38 -and [int]$results.execution.owner_variable_cases -eq 10) "Resolved and owner-variable case partitions drifted."
Assert ([int]$results.execution.supplemental_owner_cases -eq @($supplemental.cases).Count) "Supplemental case count drifted."
foreach ($candidate in $results.candidates) {
    Assert (@($candidate.case_rows).Count -eq @($cases.cases).Count) "Candidate $($candidate.id) lacks case rows."
    Assert (@($candidate.supplemental_rows).Count -eq @($supplemental.cases).Count) "Candidate $($candidate.id) lacks supplemental rows."
    Assert (@($candidate.case_rows | Where-Object { -not $_.trace_hash -or [int]$_.operations -lt 1 }).Count -eq 0) "Candidate $($candidate.id) has a non-executable case row."
    Assert (@($candidate.supplemental_rows | Where-Object { -not $_.trace_hash -or [int]$_.operations -lt 1 }).Count -eq 0) "Candidate $($candidate.id) has a non-executable supplemental row."
    Assert (@($candidate.case_rows | Where-Object { $_.owner_variable -eq $false -and $null -eq $_.passed }).Count -eq 0) "Candidate $($candidate.id) lacks a resolved verdict."
}
$selected = @($results.candidates | Where-Object id -CEQ $results.selection.candidate)
Assert ($selected.Count -eq 1 -and $selected[0].hard_constraint_status -ceq "survive") "Selected candidate is not a unique hard-constraint survivor."
Assert ([int]$selected[0].resolved_cases_passed -eq [int]$selected[0].resolved_cases_total) "Selected candidate failed a resolved case."
Assert (@($selected[0].supplemental_rows | Where-Object { $_.observed -cne $_.expected }).Count -eq 0) "Selected candidate does not implement the recommended supplemental owner behavior."
Assert (@($results.candidates | Where-Object { $_.id -ceq "root_only_exclusivity" -and $_.hard_constraint_status -ceq "reject" }).Count -eq 1) "The root-only falsification control was not rejected."
Assert (@($results.metamorphics.PSObject.Properties | Where-Object { $_.Name -ne "forward_fingerprint" -and $_.Value -ne $true }).Count -eq 0) "An executable metamorphic failed."
Assert (@($mutations.rows).Count -eq @($protocol.mutations).Count) "Not every mutation was executed."
Assert (@($mutations.rows | Where-Object detected -ne $true).Count -eq 0) "A seeded mutation survived."
Assert (@($mutations.rows | Where-Object { -not $_.rule_change -or -not $_.baseline_trace_hash -or -not $_.mutated_trace_hash }).Count -eq 0) "A mutation lacks an executed rule change or trace pair."
Assert ([int]$results.mutations.detected -eq [int]$mutations.total) "Mutation summary is stale."
Assert ($results.mutations.artifact_hash -ceq (File-Hash "mutations.json")) "Mutation artifact hash is stale."
Assert ($formal.model_hash -ceq (File-Hash "formal-model.ps1")) "Independent explorer output is stale."
Assert ([int]$formal.states_reached -gt 0 -and [int]$formal.transitions_explored -gt 0) "Independent explorer did no work."
Assert ([int]$formal.rejected_unsafe_or_invalid_transitions -gt 0) "Independent explorer exercised no rejection boundary."
Assert ([int]$formal.safety_violations -eq 0) "Independent explorer found an active-access safety violation."
Assert ([int]$formal.closure_checks -gt 0 -and [int]$formal.closure_violations -eq 0) "Independent release/closure checking failed."
Assert ($formal.replay_hash_a -ceq $formal.replay_hash_b) "Independent explorer is order-dependent."
Assert (@($formal.invariants).Count -ge 5 -and @($formal.invariants | Where-Object holds -ne $true).Count -eq 0) "An independent invariant failed."
Assert (@($executionNotes.events).Count -ge 4) "Execution red/green history is incomplete."
Assert ($measurements.model_hash -ceq (File-Hash "model.ps1")) "Measurement model hash is stale."
Assert ($measurements.formal_model_hash -ceq (File-Hash "formal-model.ps1")) "Measurement formal-model hash is stale."
Assert ([int]$measurements.samples -ge 21 -and $measurements.all_output_hashes_equal -eq $true) "Windows deterministic measurement evidence is incomplete."
Assert ([int]$measurements.ubuntu_wsl_model.samples -ge 21 -and $measurements.ubuntu_wsl_model.all_output_hashes_equal -eq $true) "Ubuntu/WSL deterministic measurement evidence is incomplete."
Assert ($measurements.deterministic_output_hash -ceq $measurements.ubuntu_wsl_model.deterministic_output_hash) "Windows and Ubuntu/WSL candidate outputs differ."
Assert ([int]$measurements.formal.states -eq [int]$formal.states_reached -and [int]$measurements.formal.transitions -eq [int]$formal.transitions_explored) "Formal measurements are stale."
Assert ([int]$measurements.formal.safety_violations -eq 0) "Measured formal run reports a safety violation."
Assert ($null -eq $measurements.production) "Production measurements must remain absent before owner approval."
Assert ($productionMeasurements.experiment_id -ceq "access-model-001") "Wrong production-measurement experiment identity."
Assert ([int]$productionMeasurements.workload.samples_per_host -ge 21) "Production measurement sample count is too small."
Assert ([int]$productionMeasurements.workload.access_arguments -ge 500) "Production measurement workload is not representative."
Assert ([int]$productionMeasurements.windows.dependencies_added -eq 0 -and [int]$productionMeasurements.ubuntu_wsl.dependencies_added -eq 0) "Production access checking added a dependency."
Assert ($productionMeasurements.cross_host_determinism.checking_operations_equal -eq $true) "Production checking operations differ across hosts."
Assert ($productionMeasurements.cross_host_determinism.retained_state_proxy_bytes_equal -eq $true) "Production state proxy differs across hosts."
Assert ($productionMeasurements.cross_host_determinism.diagnostic_signatures_equal -eq $true) "Production diagnostic signatures differ across hosts."
Assert ([long]$productionMeasurements.windows.checking_operations -eq [long]$productionMeasurements.ubuntu_wsl.checking_operations) "Production operation evidence is internally inconsistent."
Assert ([long]$productionMeasurements.windows.retained_state_proxy_bytes -eq [long]$productionMeasurements.ubuntu_wsl.retained_state_proxy_bytes) "Production state evidence is internally inconsistent."

Write-Host "Access model verified: $(@($candidates.candidates).Count) candidates, $(@($cases.cases).Count) frozen cases, $(@($supplemental.cases).Count) supplemental cases, $(@($holdouts.scenarios).Count) holdouts, $(@($research.sources).Count) sources, $([int]$formal.transitions_explored) transitions, and $(@($mutations.rows).Count) detected mutations; historical owner-gate outputs preserved and revised Decision 0025 approved separately."
