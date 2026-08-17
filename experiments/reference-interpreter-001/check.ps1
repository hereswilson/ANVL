$ErrorActionPreference = "Stop"
$root = $PSScriptRoot

function Assert([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function Read-Json([string]$Name) {
    $path = Join-Path $root $Name
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { throw "Missing reference-interpreter artifact: $Name" }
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
$amendment = Read-Json "preregistration-amendment-001.json"
$research = Read-Json "research.json"
$results = Read-Json "results.json"
$independentSummary = Read-Json "independent-results.json"
$mutations = Read-Json "mutations.json"

Assert ($manifest.schema -ceq "anvl-experiment/0.4.1" -and $manifest.experiment_id -ceq "reference-interpreter-001" -and $manifest.human_gate -ceq "required") "Experiment identity or owner gate changed."
Assert ($metadata.task_id -ceq "M1C-002" -and $metadata.base_commit -ceq "4c71ff3e54c6fb048a096b2c2eb47e98b5b20069") "Experiment task or base changed."
Assert ($metadata.status -ceq "protocol_frozen_after_exploratory_research_before_executable_model_and_results") "Research timing disclosure changed."
Assert ($amendment.before_hash -ceq "sha256:586ad90cfe6127545aa60117d4997a22b32f23c35fab04fe5c3f686ce2f31e28" -and $amendment.after_hash -ceq (File-Hash "manifest.json")) "Manifest schema amendment is stale."
Assert ($amendment.semantic_effect -clike "none;*") "Manifest amendment claims a semantic change."
Assert (@($manifest.hard_constraints).Count -eq 20) "Hard-constraint inventory changed."
Assert (@($audit.conflicts).Count -eq 5 -and @($audit.gaps).Count -eq 20) "Authority audit is incomplete."
Assert (@($cases.cases).Count -eq 63 -and @($holdouts.scenarios).Count -eq 22) "Frozen cases or mutations changed."
Assert (@($metadata.owner_variables).Count -eq 9 -and $metadata.approval_required) "Owner decision surface changed."
Assert ($metadata.exploratory_research_disclosure.Length -gt 80) "Preregistration disclosure is incomplete."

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

$sourceMinimum = [int]$protocol.source_policy.minimum_sources
$externalMinimum = [int]$protocol.source_policy.minimum_external_primary_or_official
$mechanizedMinimum = [int]$protocol.source_policy.minimum_research_or_mechanized
$contraryMinimum = [int]$protocol.source_policy.minimum_contrary_findings
$external = @($research.sources | Where-Object { $_.class -in @("external_official", "external_primary", "research_or_mechanized") })
$mechanized = @($research.sources | Where-Object class -eq "research_or_mechanized")
$contrary = @($research.sources | Where-Object contrary)
Assert (@($research.sources).Count -ge $sourceMinimum) "Research source minimum not met."
Assert ($external.Count -ge $externalMinimum) "External primary/official source minimum not met."
Assert ($mechanized.Count -ge $mechanizedMinimum) "Research/mechanized source minimum not met."
Assert ($contrary.Count -ge $contraryMinimum) "Contrary-evidence minimum not met."

$sourceIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($source in $research.sources) {
    Assert ($sourceIds.Add([string]$source.id)) "Duplicate source: $($source.id)"
    Assert (-not [string]::IsNullOrWhiteSpace([string]$source.locator)) "Source lacks locator: $($source.id)"
    Assert (-not [string]::IsNullOrWhiteSpace([string]$source.pin)) "Source lacks access date/version pin: $($source.id)"
    Assert (-not [string]::IsNullOrWhiteSpace([string]$source.finding)) "Source lacks finding: $($source.id)"
    Assert (-not [string]::IsNullOrWhiteSpace([string]$source.caution)) "Source lacks caution: $($source.id)"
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
Assert ($model.frozen_cases -eq 63 -and $model.frozen_mutations -eq 22 -and $model.research_sources -eq 52) "Candidate model counts changed."
Assert (@($model.comparisons).Count -eq 7) "A component comparison is missing."
foreach ($comparison in $model.comparisons) {
    Assert (@($comparison.candidates | Where-Object hard_pass).Count -eq 1) "Comparison does not have one hard pass: $($comparison.name)"
    Assert (@($comparison.sensitivity | Where-Object winner -ne $comparison.selected).Count -eq 0) "Sensitivity changed the selected candidate: $($comparison.name)"
}
Assert ($model.selection.engine -ceq "explicit_tsg_abstract_machine") "Engine selection drifted."
Assert ($model.selection.graph_shape -ceq "v2_discriminated_semantic_ops") "Graph selection drifted."
Assert ($model.selection.allocator -ceq "exact_logical_request_transcript") "Allocator selection drifted."
Assert ($model.selection.panic -ceq "explicit_machine_abrupt_control") "Panic selection drifted."
Assert ($model.selection.host -ceq "typed_capability_transcript") "Host selection drifted."
Assert ($model.selection.limits -ceq "dimensional_checked_counters") "Limit selection drifted."
Assert ($model.selection.float -ceq "positive_canonical_nan") "Float selection drifted."
Assert ($model.executable_schema_probe.closed_operation_kinds -eq 25) "Executable schema probe changed."
Assert ($model.executable_schema_probe.valid_operation -ceq "valid" -and $model.executable_schema_probe.unknown_operation -ceq "unknown_kind") "Closed operation validation failed."
Assert ($model.executable_schema_probe.missing_role -ceq "field_set_mismatch" -and $model.executable_schema_probe.extra_field -ceq "field_set_mismatch") "Fail-closed role validation failed."
Assert (@($model.mutations).Count -eq 22 -and @($model.mutations | Where-Object { -not $_.detected }).Count -eq 0) "A frozen architecture mutant survived."

Assert ($independent.programs_compared -eq 203 -and $independent.deterministic_machine_replays -eq 203) "Independent corpus changed."
Assert ($independent.semantic_disagreements -eq 0 -and $independent.replay_disagreements -eq 0) "Independent interpreters disagree."
Assert (@($independent.mutation_counterexamples).Count -eq 8 -and @($independent.mutation_counterexamples | Where-Object { -not $_.detected }).Count -eq 0) "An independent transition mutant survived."
Assert ($independentSummary.model_output_hash -ceq $results.comparison.independent_output_hash) "Independent summary is stale."
Assert ($independentSummary.programs_compared -eq $independent.programs_compared) "Independent program count is stale."
Assert ($mutations.frozen_mutations -eq 22 -and $mutations.model_detected -eq 22 -and $mutations.survivors -eq 0) "Mutation summary is stale."

$proposalPath = Join-Path $root "proposal.md"
Assert (Test-Path -LiteralPath $proposalPath -PathType Leaf) "Owner proposal is missing."
$proposal = Get-Content -Raw -LiteralPath $proposalPath
foreach ($needle in @("Decision 0028", "anvl-tsg-exec/0.2", "explicit reference machine", "AllocError", "PanicInfo", "positive canonical quiet NaN", "total host-OOM")) {
    Assert ($proposal.Contains($needle, [StringComparison]::OrdinalIgnoreCase)) "Owner proposal misses: $needle"
}

Assert ($results.status -in @("proposed_owner_gate", "approved_implementation_active", "approved_implemented_platform_reproduced")) "Unknown results status."
$decisionPath = Join-Path $root "../../spec/decisions/0028-executable-semantic-ops-reference-machine.md"
if ($results.status -ceq "proposed_owner_gate") {
    Assert (-not (Test-Path -LiteralPath $decisionPath)) "Decision 0028 exists before owner approval is recorded."
}
else {
    Assert (Test-Path -LiteralPath $decisionPath -PathType Leaf) "Approved Decision 0028 is missing."
    $decision = Get-Content -Raw -LiteralPath $decisionPath
    Assert ($decision.Contains("- Status: accepted", [StringComparison]::Ordinal)) "Decision 0028 is not accepted."
    Assert ($decision.Contains('approved by repository owner `hereswilson`', [StringComparison]::Ordinal)) "Decision 0028 lacks owner approval."
}

Write-Host "Reference-interpreter experiment verified: 63 cases, 22 mutations, 52 sources, 203 independent programs/replays; status $($results.status)."
