$ErrorActionPreference = "Stop"
$root = $PSScriptRoot

function Read-Json([string]$Name) {
    $path = Join-Path $root $Name
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) {
        throw "Missing required affine-flow artifact: $Name"
    }
    Get-Content -Raw -LiteralPath $path | ConvertFrom-Json
}

function Assert([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function File-Hash([string]$Name) {
    "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $root $Name)).Hash.ToLowerInvariant())"
}

$manifest = Read-Json "manifest.json"
$audit = Read-Json "audit.json"
$protocol = Read-Json "research-protocol.json"
$candidates = Read-Json "candidates.json"
$cases = Read-Json "cases.json"
$holdouts = Read-Json "holdouts.json"
$amendment = Read-Json "execution-amendment.json"

Assert ($manifest.experiment_id -ceq "affine-flow-001") "Wrong experiment identity."
Assert ($manifest.human_gate -ceq "required") "Repository-owner promotion must remain required."
Assert (@($manifest.hard_constraints).Count -ge 10) "Hard constraints are incomplete."
Assert (@($candidates.candidates).Count -ge 5) "At least five serious candidates are required."
Assert (@($cases.cases).Count -ge 32) "The common affine-flow corpus is incomplete."
Assert (@($holdouts.scenarios).Count -ge 16) "The adversarial holdout corpus is incomplete."
Assert (@($protocol.coverage_strata).Count -ge 8) "Research breadth is incomplete."
Assert ([int]$protocol.source_policy.minimum_sources -ge 24) "Research source minimum was weakened."
Assert ([int]$protocol.source_policy.minimum_sources_per_stratum -ge 3) "Per-stratum research minimum was weakened."
Assert ([int]$protocol.source_policy.minimum_contrary_findings -ge 8) "Contrary-evidence minimum was weakened."
Assert (@($audit.conflicts).Count -ge 1) "The EXP-002/LIFE-001 conflict is missing."
Assert (@($audit.gaps).Count -ge 5) "The authority gap audit is incomplete."
Assert ($amendment.reason -ceq "replace_declared_outcomes_with_executable_transitions") "The executable-evidence amendment is missing its reason."
Assert ($amendment.preserves_frozen_inputs.cases -ceq (File-Hash "cases.json")) "The executable amendment changed the frozen cases."
Assert ($amendment.preserves_frozen_inputs.holdouts -ceq (File-Hash "holdouts.json")) "The executable amendment changed the frozen holdouts."
Assert ($amendment.preserves_frozen_inputs.protocol -ceq (File-Hash "research-protocol.json")) "The executable amendment changed the frozen protocol."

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
Assert (@($mutationIds).Count -eq @($holdouts.scenarios).Count) "Every seeded mutation must have one frozen detecting holdout."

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

$null = & (Join-Path $root "model.ps1") | Out-String
$null = & (Join-Path $root "formal-model.ps1") | Out-String
$results = Read-Json "results.json"
$formal = Read-Json "formal-results.json"
$mutations = Read-Json "mutations.json"
$measurements = Read-Json "measurements.json"
Assert ($results.status -ceq "owner_decision_required") "Experiment results must stop at the owner gate."
Assert ($results.input_hashes."manifest.json" -ceq (File-Hash "manifest.json")) "Manifest hash is stale."
Assert ($results.input_hashes."audit.json" -ceq (File-Hash "audit.json")) "Audit hash is stale."
Assert ($results.input_hashes."research-protocol.json" -ceq (File-Hash "research-protocol.json")) "Research protocol hash is stale."
Assert ($results.input_hashes."candidates.json" -ceq (File-Hash "candidates.json")) "Candidate hash is stale."
Assert ($results.input_hashes."cases.json" -ceq (File-Hash "cases.json")) "Case hash is stale."
Assert ($results.input_hashes."holdouts.json" -ceq (File-Hash "holdouts.json")) "Holdout hash is stale."
Assert ($results.input_hashes."execution-amendment.json" -ceq (File-Hash "execution-amendment.json")) "Executable amendment hash is stale."
Assert ($results.input_hashes."model.ps1" -ceq (File-Hash "model.ps1")) "Executable transition model hash is stale."
Assert ($results.input_hashes."formal-model.ps1" -ceq (File-Hash "formal-model.ps1")) "Formal model hash is stale."
Assert (@($results.candidates).Count -eq @($candidates.candidates).Count) "Not every candidate was evaluated."
Assert (@($results.hard_constraint_survivors).Count -ge 1) "No candidate survived hard constraints."
Assert ($results.execution.engine -ceq "root_transition_model/1") "Candidate outcomes are not backed by the executable transition model."
Assert (@($results.candidates.case_rows | Where-Object { -not $_.trace_hash -or [int]$_.operations -lt 1 }).Count -eq 0) "A candidate case lacks an executable trace."
$selected = @($results.candidates | Where-Object id -ceq $results.selection.candidate)
Assert ($selected.Count -eq 1 -and [int]$selected[0].cases_passed -eq @($cases.cases).Count) "The selected candidate does not pass every executable case."
Assert (@($selected[0].case_rows | Where-Object { $_.passed -ne $true -or $_.observed -cne $_.expected }).Count -eq 0) "The selected candidate contains a declared rather than observed pass."
Assert (@($results.candidates | Where-Object { $_.id -ceq "syntax_local_last_use_checking" -and $_.hard_constraint_status -ceq "reject" }).Count -eq 1) "The invalid last-use control was not rejected."
Assert ($results.metamorphics.input_order_stable -eq $true -and $results.metamorphics.irrelevant_copy_stable -eq $true) "An executable metamorphic failed."
Assert (@($formal.invariants).Count -ge 4) "Independent invariants are incomplete."
Assert ([int]$formal.safety_violations -eq 0) "Independent explorer found a safety violation."
Assert ($formal.replay_hash_a -ceq $formal.replay_hash_b) "Independent explorer is nondeterministic."
Assert ($formal.model_hash -ceq (File-Hash "formal-model.ps1")) "Formal model output is stale."
Assert ([int]$formal.closure_checks -gt 0 -and [int]$formal.closure_violations -eq 0) "Independent exact-once closure checking is incomplete or failed."
Assert (@($formal.join_checks | Where-Object computed -ne $true).Count -eq 0) "Join rows were declared instead of executed."
Assert (@($formal.copy_checks | Where-Object computed -ne $true).Count -eq 0) "Copy rows were declared instead of executed."
Assert ($formal.replacement_check.computed -eq $true -and $formal.replacement_check.drop_before_store -eq $true) "Replacement drop ordering was not executed or failed."
Assert (@($mutations.rows).Count -eq @($protocol.mutations).Count) "Not every mutation was executed."
Assert (@($mutations.rows | Where-Object detected -ne $true).Count -eq 0) "A seeded mutation survived."
Assert (@($mutations.rows | Where-Object { -not $_.rule_change -or -not $_.baseline_trace_hash -or -not $_.mutated_trace_hash }).Count -eq 0) "A mutation lacks an executed rule change or trace pair."
Assert ([int]$measurements.samples -ge 21) "Measurement sample count is too small."
Assert ($measurements.model_hash -ceq (File-Hash "model.ps1")) "Measurements are stale for the executable transition model."
Assert ($measurements.replay_hash_a -ceq $measurements.replay_hash_b) "Measurements are nondeterministic."
Assert ([int]$measurements.production.samples -ge 21) "Production measurement sample count is too small."
Assert ($measurements.production.all_output_hashes_equal -eq $true) "Production measurement output is nondeterministic."
Assert ([long]$measurements.production.peak_working_set_bytes.maximum -gt 0) "Production memory measurement is missing."
Assert ([int]$measurements.ubuntu_wsl_production.samples -ge 21) "Ubuntu/WSL production measurement sample count is too small."
Assert ($measurements.ubuntu_wsl_production.all_output_hashes_equal -eq $true) "Ubuntu/WSL production measurement output is nondeterministic."
Assert ([long]$measurements.ubuntu_wsl_production.peak_rss_kib.maximum -gt 0) "Ubuntu/WSL production memory measurement is missing."
Assert ($measurements.ubuntu_wsl_production.deterministic_output_hash -ceq $measurements.production.deterministic_output_hash) "Windows and Ubuntu/WSL production output differ."

Write-Host "Affine flow verified: $(@($candidates.candidates).Count) candidates, $(@($cases.cases).Count) cases, $(@($holdouts.scenarios).Count) holdouts, $(@($research.sources).Count) sources, $([int]$formal.transitions_explored) transitions, and $(@($mutations.rows).Count) detected mutations."
