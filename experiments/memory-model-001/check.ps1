[CmdletBinding()]
param()

$ErrorActionPreference = "Stop"
$experimentRoot = Split-Path -Parent $MyInvocation.MyCommand.Path

function Read-Json([string]$Name) {
    $path = Join-Path $experimentRoot $Name
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) {
        throw "Missing memory-model artifact: $Name"
    }
    Get-Content -Raw -LiteralPath $path | ConvertFrom-Json
}

function Assert([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function Id-Set([object[]]$Rows) {
    $set = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    foreach ($row in $Rows) {
        Assert ($null -ne $row.id -and $set.Add([string]$row.id)) "Missing or duplicate identity."
    }
    $set
}

$manifest = Read-Json "manifest.json"
$protocol = Read-Json "research-protocol.json"
$candidateInput = Read-Json "candidates.json"
$workloadInput = Read-Json "workloads.json"
$holdoutInput = Read-Json "holdouts.json"

Assert ($manifest.experiment_id -ceq "memory-model-001") "Wrong experiment identity."
Assert (@($manifest.candidates).Count -eq 7) "The seven frozen candidate families changed."
Assert (@($manifest.hard_constraints).Count -ge 10) "Hard constraints were weakened."
Assert (@($protocol.coverage_strata).Count -ge 12) "Research breadth was weakened."
Assert ([int]$protocol.source_policy.minimum_sources -ge 36) "Research source minimum was weakened."
Assert ([int]$protocol.source_policy.minimum_sources_per_stratum -ge 3) "Per-stratum research minimum was weakened."
Assert (@($protocol.mutations).Count -ge 16) "Mutation coverage was weakened."
Assert (@($workloadInput.workloads).Count -ge 18) "Representative workload coverage was weakened."
Assert (@($holdoutInput.scenarios).Count -ge 40) "Adversarial holdout coverage was weakened."

$candidateIds = Id-Set @($candidateInput.candidates)
$workloadIds = Id-Set @($workloadInput.workloads)
$holdoutIds = Id-Set @($holdoutInput.scenarios)
Assert ((Compare-Object @($manifest.candidates) @($candidateInput.candidates.id)).Count -eq 0) "Manifest and candidate identities differ."

$research = Read-Json "research.json"
$sourceIds = Id-Set @($research.sources)
Assert (@($research.sources).Count -ge [int]$protocol.source_policy.minimum_sources) "Research source minimum was not met."
$allowedKinds = @("paper", "specification", "official_documentation", "first_party_design", "local_authority")
foreach ($source in $research.sources) {
    Assert ($source.kind -in $allowedKinds) "Non-primary source kind: $($source.id)"
    Assert (-not [string]::IsNullOrWhiteSpace([string]$source.title)) "Source $($source.id) has no title."
    Assert (-not [string]::IsNullOrWhiteSpace([string]$source.url)) "Source $($source.id) has no stable locator."
    Assert (-not [string]::IsNullOrWhiteSpace([string]$source.pin)) "Source $($source.id) has no version/date pin."
    Assert (-not [string]::IsNullOrWhiteSpace([string]$source.accessed_on)) "Source $($source.id) has no access date."
    Assert (@($source.strata).Count -gt 0) "Source $($source.id) covers no stratum."
    Assert (@($source.findings).Count -gt 0) "Source $($source.id) has no transferable finding."
    Assert (@($source.cautions).Count -gt 0) "Source $($source.id) has no applicability caution."
}
foreach ($stratum in $protocol.coverage_strata) {
    $covering = @($research.sources | Where-Object { $_.strata -contains $stratum })
    Assert ($covering.Count -ge [int]$protocol.source_policy.minimum_sources_per_stratum) "Research stratum $stratum has only $($covering.Count) sources."
}
Assert (@($research.contrary_evidence).Count -ge 7) "Serious contrary evidence is incomplete."

$results = Read-Json "results.json"
$formal = Read-Json "formal-results.json"
$mutations = Read-Json "mutations.json"
$measurements = Read-Json "measurements.json"

Assert ($results.experiment_id -ceq "memory-model-001") "Wrong results identity."
Assert ($results.status -ceq "complete_owner_approved") "Results must record completed owner approval."
Assert ($results.owner_outcome.owner -ceq "hereswilson") "Results must identify the approving repository owner."
Assert ($results.owner_outcome.approved_on -ceq "2026-08-15") "Results must record the approval date."
Assert (@($results.owner_outcome.not_promoted).Count -ge 3) "Owner approval must preserve explicit non-promotions."
Assert ((Compare-Object @($candidateInput.candidates.id) @($results.candidates.id)).Count -eq 0) "Not every candidate was evaluated exactly once."
Assert ((Compare-Object @($workloadInput.workloads.id) @($results.workload_ids)).Count -eq 0) "Not every workload was evaluated."
Assert ((Compare-Object @($holdoutInput.scenarios.id) @($results.holdout_ids)).Count -eq 0) "Not every holdout was evaluated."
Assert (@($results.hard_constraint_failures).Count -eq 0) "A promoted frontier candidate violates a hard constraint."
Assert (-not [string]::IsNullOrWhiteSpace([string]$results.rating_method)) "The ordinal rating method is unexplained."
foreach ($candidate in $results.candidates) {
    Assert (@($candidate.evidence_ids).Count -ge 3) "Candidate $($candidate.id) lacks research provenance."
    foreach ($sourceId in $candidate.evidence_ids) {
        Assert ($sourceIds.Contains([string]$sourceId)) "Candidate $($candidate.id) cites unknown research source $sourceId."
    }
    Assert ($candidate.rating_status -ceq "research_synthesis_and_frozen_workload_judgment_not_production_measurement") "Candidate $($candidate.id) overstates its rating basis."
    Assert ([int]$candidate.cost_proxies.annotation_bytes_per_representative_boundary -gt 0) "Candidate $($candidate.id) lacks an annotation-byte proxy."
    Assert ([int]$candidate.cost_proxies.explanation_bytes_per_representative_boundary -gt 0) "Candidate $($candidate.id) lacks an explanation-byte proxy."
}
Assert (@($results.profile_frontiers.PSObject.Properties).Count -eq 4) "All four profile frontiers are required."
Assert (@($results.limitations).Count -ge 5) "Result limitations are incomplete."
Assert (@($results.formal_obligations).Count -ge 8) "Formal obligation plan is incomplete."
Assert (@($results.reopen_triggers).Count -ge 6) "Reopen triggers are incomplete."

Assert ($formal.model_scope.bounded -eq $true) "Independent model must declare its bounded scope."
Assert (@($formal.claims).Count -ge 4) "Independent safety claims are incomplete."
Assert ([int]$formal.traces_explored -gt 0) "Independent model explored no traces."
Assert ([int]$formal.safety_violations -eq 0) "Independent model found a safety violation."
Assert ($formal.replay_hash_a -ceq $formal.replay_hash_b) "Independent replay was nondeterministic."

Assert (@($mutations.rows).Count -eq @($protocol.mutations).Count) "Not every frozen mutation was executed."
Assert (@($mutations.rows | Where-Object detected -ne $true).Count -eq 0) "A seeded mutation survived."
Assert (@($mutations.rows | Where-Object baseline_passed -ne $true).Count -eq 0) "A mutation baseline did not pass."
Assert (@($mutations.rows | Where-Object guard_removed -ne $true).Count -eq 0) "A mutation did not remove its seeded guard."
Assert (@($mutations.rows | Where-Object mutated_passed -ne $false).Count -eq 0) "A mutated holdout still passed."
foreach ($mutation in $mutations.rows) {
    Assert ($holdoutIds.Contains([string]$mutation.detected_by)) "Mutation $($mutation.id) cites an unknown detecting holdout."
}
Assert ($mutations.replay_hash_a -ceq $mutations.replay_hash_b) "Mutation replay was nondeterministic."

Assert ([int]$measurements.samples -ge 21) "Measurement sample count is too small."
Assert (@($measurements.operation_proxies.PSObject.Properties).Count -ge 8) "Cost-proxy coverage is incomplete."
Assert ([int]$measurements.bounded_state.maximum_reachable_states -eq [int]$formal.maximum_reachable_states) "Maximum modeled state is missing or stale."
Assert ([int]$measurements.burden_proxies.annotation_utf8_bytes.total -gt 0) "Annotation-byte measurement is missing."
Assert ([int]$measurements.burden_proxies.explanation_utf8_bytes.total -gt 0) "Explanation-byte measurement is missing."
Assert ([int]$measurements.complexity_proxies.compiler_state_kinds.total -gt 0) "Candidate complexity measurement is missing."
Assert ([int]$measurements.complexity_proxies.model_script_lines -gt 0) "Model complexity measurement is missing."
Assert ([int]$measurements.deterministic_probe_replay.samples -eq [int]$measurements.samples -and [int]$measurements.deterministic_probe_replay.unique_hashes -eq 1) "Measurement probe replay was nondeterministic."
Assert ([int]$measurements.agent_context_proxy.frozen_utf8_bytes -eq [int]$measurements.frozen_agent_context_bytes) "Agent context proxy is stale."
Assert ($measurements.claim_scope -ceq "model_and_script_only_not_production_performance") "Measurement scope is overstated."

$frozenNames = @("manifest.json", "audit.json", "research-protocol.json", "candidates.json", "workloads.json", "holdouts.json")
foreach ($name in $frozenNames) {
    $actual = "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $experimentRoot $name)).Hash.ToLowerInvariant())"
    Assert ($results.input_hashes.$($name) -ceq $actual) "Stale frozen input hash: $name"
}
Assert ($results.replay_hash_a -ceq $results.replay_hash_b) "Candidate replay was nondeterministic."
Assert ($results.metamorphic_replay.transformation -ceq "reverse_candidate_and_workload_input_order") "The frozen input-order metamorphic is missing."
Assert ($results.metamorphic_replay.passed -eq $true -and $results.metamorphic_replay.baseline_normalized_hash -ceq $results.metamorphic_replay.transformed_normalized_hash) "Candidate or workload input order changed the normalized result."

Write-Host "Memory architecture verified: $($candidateIds.Count) candidates, $($workloadIds.Count) workloads, $($holdoutIds.Count) holdouts, $($sourceIds.Count) primary/local sources, $($formal.traces_explored) bounded traces, and $($mutations.rows.Count) detected mutations."
