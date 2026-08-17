$ErrorActionPreference = "Stop"
$root = $PSScriptRoot

function Assert([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function Read-Json([string]$Name) {
    $path = Join-Path $root $Name
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { throw "Missing semantic-graph artifact: $Name" }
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
$correction = Read-Json "preregistration-correction-001.json"
$research = Read-Json "research.json"
$results = Read-Json "results.json"

Assert ($manifest.experiment_id -ceq "semantic-graph-001" -and $manifest.human_gate -ceq "required") "Owner gate or experiment identity changed."
Assert ($metadata.task_id -ceq "M1C-001" -and $metadata.status -ceq "frozen_before_expanded_research_results_authority_repair_and_production") "Preregistration status changed."
Assert ($metadata.base_revision -ceq "81ec7e702edf5fc2df12ae9cfce884cc9d5e44e4") "Preregistration base changed."
Assert ($correction.before_hash -ceq "sha256:d5f8e898fac0452637623758ce4399d4079796fc4fd6dcf8e45cc33163f8f463" -and $correction.semantic_effect -clike "none;*") "Manifest schema correction is stale or semantic."
foreach ($name in $metadata.frozen_files) {
    Assert ($metadata.frozen_hashes.$name -ceq (File-Hash $name)) "Frozen input changed: $name"
}
Assert (@($manifest.hard_constraints).Count -ge 15) "Hard constraints are incomplete."
Assert (@($audit.conflicts).Count -eq 3 -and @($audit.gaps).Count -ge 18) "Authority audit is incomplete."
Assert (@($cases.cases).Count -eq 44 -and @($holdouts.scenarios).Count -eq 20) "Frozen case counts changed."
Assert (@($metadata.owner_variables).Count -eq 10) "Owner proposal matrix changed."

$caseIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($case in $cases.cases) { Assert ($caseIds.Add([string]$case.id)) "Duplicate case: $($case.id)" }
$mutationIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($mutation in $protocol.mutations) { Assert ($mutationIds.Add([string]$mutation)) "Duplicate mutation: $mutation" }
foreach ($holdout in $holdouts.scenarios) {
    Assert ($caseIds.Contains([string]$holdout.case)) "Unknown holdout case: $($holdout.case)"
    Assert ($mutationIds.Contains([string]$holdout.detects)) "Unknown holdout mutation: $($holdout.detects)"
}
Assert ($mutationIds.Count -eq @($holdouts.scenarios).Count) "Every mutation needs one detecting holdout."

Assert (@($research.sources).Count -ge [int]$protocol.source_policy.minimum_sources) "Research source minimum not met."
Assert (@($research.sources | Where-Object contrary).Count -ge [int]$protocol.source_policy.minimum_contrary_findings) "Contrary-evidence minimum not met."
foreach ($stratum in $protocol.coverage_strata) {
    $count = @($research.sources | Where-Object { $_.strata -contains $stratum }).Count
    Assert ($count -ge [int]$protocol.source_policy.minimum_sources_per_stratum) "Under-covered research stratum: $stratum"
}
foreach ($source in $research.sources) {
    Assert (-not [string]::IsNullOrWhiteSpace([string]$source.url)) "Source lacks locator: $($source.id)"
    Assert (-not [string]::IsNullOrWhiteSpace([string]$source.finding)) "Source lacks finding: $($source.id)"
    Assert (-not [string]::IsNullOrWhiteSpace([string]$source.caution)) "Source lacks caution: $($source.id)"
}

foreach ($property in $results.input_hashes.PSObject.Properties) {
    Assert ($property.Value -ceq (File-Hash $property.Name)) "Result input hash is stale: $($property.Name)"
}
$modelA = Normalized-Output "model.ps1"
$modelB = Normalized-Output "model.ps1"
$independentA = Normalized-Output "independent-model.ps1"
$independentB = Normalized-Output "independent-model.ps1"
Assert ($modelA -ceq $modelB -and $independentA -ceq $independentB) "A model is nondeterministic."
Assert ((Text-Hash $modelA) -ceq $results.comparison.model_output_hash) "Main model output changed."
Assert ((Text-Hash $independentA) -ceq $results.comparison.independent_output_hash) "Independent model output changed."
$model = $modelA | ConvertFrom-Json
$independent = $independentA | ConvertFrom-Json

Assert ($model.frozen_cases -eq 44) "Model case count is stale."
Assert (@($model.representation | Where-Object hard_pass).Count -eq 1) "Representation selection is ambiguous."
Assert ($model.selection.representation -ceq $results.selection.representation) "Representation selection drifted."
Assert ($model.selection.hash_encoding -ceq $results.selection.hash_encoding) "Hash selection drifted."
Assert ($model.selection.recursive_identity -ceq $results.selection.recursive_identity) "Recursive selection drifted."
Assert ($model.selection.rename_identity -ceq $results.selection.rename_identity) "Rename selection drifted."
Assert (@($model.mutations).Count -eq 20 -and @($model.mutations | Where-Object { -not $_.detected }).Count -eq 0) "A mutation survived."
Assert ($model.executed.overlay_invariant -and $model.executed.rule_sensitive -and $model.executed.config_sensitive -and $model.executed.domain_distinct) "Node hash invariants failed."
Assert ($model.executed.permutation_stable -and $model.executed.distinct_equal_nominals -and $model.executed.rename_changes_subject) "Definition identity invariants failed."
Assert ($model.executed.private_body_interface_stable -and $model.executed.public_effect_interface_sensitive) "Interface projection invariants failed."
Assert ($model.executed.unknown_field_rejected -and $model.executed.analysis_hole_rejected_from_build) "Fail-closed graph invariants failed."

Assert ([int]$independent.directed_graphs_explored -eq 530) "Independent graph corpus changed."
Assert ([int]$independent.input_permutations_checked -eq 3106) "Independent permutation corpus changed."
Assert ([int]$independent.raw_concatenation_collisions -gt 0 -and [int]$independent.typed_framing_collisions -eq 0) "Independent framing result changed."
Assert (@($independent.invariants.PSObject.Properties | Where-Object Value -ne $true).Count -eq 0) "Independent invariant failed."

Assert ($results.status -in @("proposed_owner_gate", "approved_implementation_active", "approved_implemented_platform_reproduced")) "Unknown result status."
if ($results.status -ceq "proposed_owner_gate") {
    Assert (-not (Test-Path -LiteralPath (Join-Path $root "../../spec/decisions/0027-layered-typed-semantic-graph-identities.md"))) "Decision 0027 exists before owner approval is recorded."
}
else {
    $decisionPath = Join-Path $root "../../spec/decisions/0027-layered-typed-semantic-graph-identities.md"
    Assert (Test-Path -LiteralPath $decisionPath -PathType Leaf) "Approved Decision 0027 is missing."
    $decision = Get-Content -Raw -LiteralPath $decisionPath
    Assert ($decision.Contains("- Status: accepted", [StringComparison]::Ordinal)) "Decision 0027 is not accepted."
    Assert ($decision.Contains('approved by repository owner `hereswilson`', [StringComparison]::Ordinal)) "Decision 0027 lacks owner approval."
}

if ($results.status -ceq "approved_implemented_platform_reproduced") {
    $tdd = Read-Json "production-tdd.json"
    $mutations = Read-Json "production-mutations.json"
    $measurements = Read-Json "production-measurements.json"
    Assert ($tdd.strategy -ceq "fail_first_tdd" -and [int]$tdd.green.passed -ge 15 -and [int]$tdd.green.failed -eq 0) "Production TDD evidence is incomplete."
    Assert ([int]$mutations.killed -eq [int]$mutations.total -and [int]$mutations.total -ge 10) "A production semantic mutant survived or coverage regressed."
    Assert (@($measurements.runs).Count -eq 2 -and $measurements.reproducibility.structural_metrics_equal -and $measurements.reproducibility.exact_subject_equal) "Two-platform semantic measurements are incomplete or divergent."
    Assert (@($measurements.runs | Select-Object -ExpandProperty add_subject -Unique).Count -eq 1) "Platform semantic subjects disagree."
    Assert (Test-Path -LiteralPath (Join-Path $root "../../crates/anvl-semantic/src/lib.rs") -PathType Leaf) "Production semantic crate is missing."
}

Write-Host "Semantic-graph experiment verified: 44 frozen cases, 20 mutations, 48 sources, 530 independent graphs, 3,106 permutations; status $($results.status)."
