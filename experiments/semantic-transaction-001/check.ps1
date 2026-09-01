$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
$repo = Resolve-Path (Join-Path $root "../..")

function Assert([bool]$Condition, [string]$Message) { if (-not $Condition) { throw $Message } }
function Read-Json([string]$Name) {
    $path = Join-Path $root $Name
    Assert (Test-Path -LiteralPath $path -PathType Leaf) "Missing semantic-transaction artifact: $Name"
    Get-Content -Raw -LiteralPath $path | ConvertFrom-Json
}
function File-Hash([string]$Name) { "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $root $Name)).Hash.ToLowerInvariant())" }
function Text-Hash([string]$Text) { "sha256:$([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($Text))).ToLowerInvariant())" }
function Normalized-Output([string]$Script) { ((& (Join-Path $root $Script) | Out-String).Replace("`r`n", "`n")) }

$manifest = Read-Json "manifest.json"
$audit = Read-Json "audit.json"
$protocol = Read-Json "research-protocol.json"
$candidates = Read-Json "candidates.json"
$cases = Read-Json "cases.json"
$holdouts = Read-Json "holdouts.json"
$controlled = Read-Json "controlled-comparisons.json"
$preregistration = Read-Json "preregistration-metadata.json"
$research = Read-Json "research.json"
$owner = Read-Json "owner-review.json"
$results = Read-Json "results.json"

Assert ($manifest.experiment_id -ceq "semantic-transaction-001" -and $manifest.human_gate -ceq "required") "Manifest identity or gate changed."
Assert (@($manifest.hard_constraints).Count -eq 24 -and @($manifest.candidates).Count -eq 5) "Manifest design boundary changed."
Assert (@($cases.cases).Count -eq 66 -and @($holdouts.mutations).Count -eq 48) "Frozen case or mutation count changed."
Assert (@($controlled.comparisons).Count -eq 5 -and $controlled.status -ceq "preregistered_unscored") "Controlled comparison boundary changed."
Assert ($preregistration.phase -ceq "pre_scoring_pre_owner_decision_pre_production" -and -not $preregistration.production_behavior_changed_before_freeze) "Preregistration timing changed."
Assert (@($audit.gaps).Count -eq 10 -and @($audit.gaps | Where-Object severity -CEQ "critical").Count -eq 4) "Authority audit changed."

$sources = @($research.sources)
$external = @($sources | Where-Object { $_.id -like "E*" })
$papers = @($sources | Where-Object { $_.class -in @("research_paper", "research_and_specification") })
$contrary = @($sources | Where-Object contrary)
Assert ($sources.Count -ge [int]$protocol.source_policy.minimum_sources) "Research source minimum not met."
Assert ($external.Count -ge [int]$protocol.source_policy.minimum_external_primary_or_official) "External source minimum not met."
Assert ($papers.Count -ge [int]$protocol.source_policy.minimum_research) "Research-paper minimum not met."
Assert ($contrary.Count -ge [int]$protocol.source_policy.minimum_contrary_findings) "Contrary-finding minimum not met."
Assert ($research.counts.sources -eq $sources.Count -and $research.counts.external_primary_or_official -eq $external.Count -and $research.counts.research -eq $papers.Count -and $research.counts.contrary_findings -eq $contrary.Count) "Research counts are stale."
$sourceIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($source in $sources) {
    Assert ($sourceIds.Add([string]$source.id)) "Duplicate source: $($source.id)"
    foreach ($field in @("title", "locator", "pin", "accessed_on", "finding", "caution")) {
        Assert (-not [string]::IsNullOrWhiteSpace([string]$source.$field)) "Source $($source.id) lacks $field."
    }
}

$caseIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($case in $cases.cases) { Assert ($caseIds.Add([string]$case.id)) "Duplicate case: $($case.id)" }
foreach ($mutation in $holdouts.mutations) {
    Assert ($caseIds.Contains([string]$mutation.detector)) "Mutation $($mutation.id) has unknown detector $($mutation.detector)."
}

foreach ($property in $results.input_hashes.PSObject.Properties) {
    Assert ($property.Value -ceq (File-Hash $property.Name)) "Result input hash is stale: $($property.Name)"
}
$modelA = Normalized-Output "model.ps1"
$modelB = Normalized-Output "model.ps1"
$independentA = Normalized-Output "independent-model.ps1"
$independentB = Normalized-Output "independent-model.ps1"
Assert ($modelA -ceq $modelB -and $independentA -ceq $independentB) "Executable model is nondeterministic."
Assert ((Text-Hash $modelA) -ceq $results.comparison.model_output_hash) "Candidate model output changed."
Assert ((Text-Hash $independentA) -ceq $results.comparison.independent_output_hash) "Independent model output changed."
$model = $modelA | ConvertFrom-Json
$independent = $independentA | ConvertFrom-Json
Assert ($model.frozen_cases -eq 66 -and $model.frozen_mutations -eq 48 -and $model.hard_pass_designs -eq 3) "Candidate model counts changed."
Assert ($model.selected -ceq "content_addressed_staged_semantic_transaction" -and $model.selected_score -eq 243) "Selected design or score changed."
Assert ($model.single_axis_winner_changes -eq 0 -and $model.doubled_complexity_winner -ceq $model.selected -and $model.conservative_bonus_winner -ceq $model.selected) "Sensitivity result changed."
Assert ($model.mutation_links_nonempty) "A mutation lacks a detector."
Assert ($independent.authority_state_space -eq 4096 -and $independent.applicable_states -eq 1) "Independent state space changed."
Assert (($independent.unsafe_applicable_states + $independent.incomplete_applicable_states + $independent.self_approved_applicable_states + $independent.invalid_grant_applicable_states + $independent.unauthenticated_host_applicable_states) -eq 0) "Unsafe state became applicable."
Assert ($independent.capability_intersection_order_independent -and $independent.replay_is_verification_only -and $independent.failed_precommit_preserves_state -and $independent.second_apply_rejected) "Independent capability, replay, or atomicity invariant changed."

$proposal = Get-Content -Raw -LiteralPath (Join-Path $root "proposal.md")
foreach ($needle in @("Decision 0034", "PAT-001", "sealed-hole", "externally issued", "compare-and-swap", "rollback", "verification-only replay", "protocol 0.4.0", "no new dependency")) {
    Assert ($proposal.Contains($needle, [StringComparison]::OrdinalIgnoreCase)) "Owner proposal misses $needle."
}
Assert ($owner.proposal_hash -ceq (File-Hash "proposal.md") -and $owner.review_packet_hash -ceq (File-Hash "review-packet.md")) "Owner packet hash is stale."

$taskPath = Join-Path $repo "tasks/M1E-003.json"
Assert (Test-Path -LiteralPath $taskPath -PathType Leaf) "M1E-003 task is missing."
$task = Get-Content -Raw -LiteralPath $taskPath | ConvertFrom-Json
Assert ($task.id -ceq "M1E-003") "M1E-003 task identity changed."
$decisionPath = Join-Path $repo "spec/decisions/0034-bounded-semantic-transactions.md"
if ($results.status -ceq "owner_decision_required") {
    Assert ($task.status -ceq "blocked_on_owner_decision" -and -not $task.development.behavior_change -and $task.development.strategy -ceq "validation_first") "Owner-gated task classification changed."
    Assert ($task.completion_dependencies.external -ccontains "owner_decision") "Owner dependency disappeared."
    Assert ($owner.approval -ceq "pending" -and $null -eq $owner.reviewer -and $null -eq $owner.decision -and $null -eq $owner.approved_on) "Owner approval was inferred."
    Assert (-not (Test-Path -LiteralPath $decisionPath)) "Decision 0034 exists before owner approval."
}
else {
    Assert ($results.status -in @("approved_implementation_active", "approved_implemented_platform_reproduced")) "Unknown result status."
    Assert ($owner.approval -ceq "approved" -and $owner.reviewer -ceq "hereswilson" -and $owner.decision -ceq "0034") "Owner approval is missing."
    Assert (Test-Path -LiteralPath $decisionPath -PathType Leaf) "Approved Decision 0034 is missing."
    Assert ($task.status -in @("in_progress", "complete") -and $task.development.behavior_change -and $task.development.strategy -ceq "tdd") "Approved task did not transition to TDD."
    Assert (-not ($task.completion_dependencies.external -ccontains "owner_decision")) "Satisfied owner dependency remains open."

    $productionTdd = Read-Json "production-tdd.json"
    $productionMutations = Read-Json "production-mutations.json"
    $productionMeasurements = Read-Json "production-measurements.json"
    Assert ($productionTdd.task -ceq "M1E-003" -and $productionTdd.strategy -ceq "fail_first_tdd_with_security_hardening") "Production TDD evidence is stale."
    Assert ($productionTdd.green.exit_code -eq 0 -and $productionTdd.green.passed -ge 19 -and $productionTdd.green.failed -eq 0) "Production TDD is not green."
    Assert ($productionMutations.killed -eq 48 -and $productionMutations.total -eq 48 -and @($productionMutations.mutants).Count -eq 48) "Production mutation count changed."
    $frozenMutationIds = @($holdouts.mutations.id | Sort-Object)
    $productionMutationIds = @($productionMutations.mutants.id | Sort-Object)
    Assert ((Compare-Object $frozenMutationIds $productionMutationIds).Count -eq 0) "Production mutations do not cover the frozen set exactly."
    Assert (@($productionMutations.mutants | Where-Object { -not $_.killed -or [string]::IsNullOrWhiteSpace([string]$_.killed_by) }).Count -eq 0) "A production mutation lacks an executable detector."
    Assert ($productionMeasurements.task -ceq "M1E-003" -and $productionMeasurements.transaction_workload.iterations -ge 50) "Production measurement boundary is stale."
    Assert ($productionMeasurements.transaction_workload.canonical_transaction_sha256 -ceq $productionMeasurements.ubuntu_wsl_release.canonical_transaction_sha256) "Release transaction transcript differs across Windows and Ubuntu/WSL."
    Assert ($productionMeasurements.structural_proxies.m1e_003_new_direct_third_party_dependencies -eq 0 -and $productionMeasurements.structural_proxies.unsafe_blocks_in_checked_service_closure -eq 0) "Dependency or unsafe-code boundary changed."

    if ($results.status -ceq "approved_implemented_platform_reproduced") {
        $platform = Read-Json "platform-conformance.json"
        Assert ($task.status -ceq "complete") "Platform-reproduced result requires a complete task."
        Assert ($platform.windows.aggregate_check_passed -and $platform.ubuntu_wsl.aggregate_check_passed) "A platform aggregate gate failed."
        Assert ($platform.windows.canonical_transaction_sha256 -ceq $platform.ubuntu_wsl.canonical_transaction_sha256) "Cross-platform transaction transcript differs."
        Assert ($platform.windows.focused_tests_passed -ge 19 -and $platform.ubuntu_wsl.focused_tests_passed -ge 19) "Cross-platform focused tests are stale."
    }
}

Write-Host "Semantic transaction experiment verified: 24 constraints, 66 cases, 48 mutations, 46 sources, five designs, five controlled comparisons, 4096 authority states, one valid apply state; status $($results.status)."
