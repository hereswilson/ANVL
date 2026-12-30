$ErrorActionPreference = "Stop"

$experimentRoot = $PSScriptRoot
$repoRoot = Split-Path -Parent (Split-Path -Parent $experimentRoot)
$resultsPath = Join-Path $experimentRoot "results.json"
$modelPath = Join-Path $experimentRoot "model.ps1"
$results = Get-Content -Raw -LiteralPath $resultsPath | ConvertFrom-Json

function Get-FileSha256([string]$Path) {
    return (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
}

function Get-GitText([string]$Revision, [string]$Path) {
    if ($Revision -cnotmatch '^[0-9a-f]{40}$') { throw "Invalid historical evidence revision." }
    $lines = @(& git -C $repoRoot show "$Revision`:$Path" 2>$null)
    if ($LASTEXITCODE -ne 0) { throw "Historical evidence input is unavailable: $Revision`:$Path" }
    return ($lines -join "`n") + "`n"
}

function Get-TextSha256([string]$Text) {
    $bytes = [Text.Encoding]::UTF8.GetBytes($Text)
    return [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)).ToLowerInvariant()
}

foreach ($name in @("manifest", "holdouts", "research_protocol", "research", "candidates", "cases", "model")) {
    $fileName = switch ($name) {
        "research_protocol" { "research-protocol.json" }
        "model" { "model.ps1" }
        default { "$name.json" }
    }
    $actual = "sha256:$(Get-FileSha256 (Join-Path $experimentRoot $fileName))"
    if ($results.input_hashes.$name -cne $actual) {
        throw "The recorded $name hash is stale."
    }
}

$actualModel = (& $modelPath | Out-String).Trim() | ConvertFrom-Json
$actualJson = $actualModel | ConvertTo-Json -Compress -Depth 32
$expectedJson = $results.model | ConvertTo-Json -Compress -Depth 32
if ($actualJson -cne $expectedJson) {
    throw "The recorded constant-engine model output is stale."
}
if ($actualModel.selected -cne $results.proposal.candidate) {
    throw "The proposal does not match the sole model survivor."
}
if ($results.status -cne "implemented_platform_reproduced_owner_approved" -or
    $results.owner_outcome.reviewer -cne "hereswilson" -or
    $results.owner_outcome.approved_on -cne "2026-08-15") {
    throw "The recorded repository-owner outcome is missing or stale."
}

$graphText = Get-GitText $results.evidence_revision "spec/spec-graph.json"
$graph = $graphText | ConvertFrom-Json
$graphHash = "sha256:$(Get-TextSha256 $graphText)"
$validation = $results.implementation_validation
if ($validation.authority.specification_graph_hash -cne $graphHash -or
    $validation.authority.rule_set_hash -cne $graph.rule_set_hash -or
    $validation.authority.semantic_configuration_hash -cne $graph.semantic_configuration_hash -or
    $validation.authority.const_authority_hash -cne "sha256:$(Get-TextSha256 (Get-GitText $results.evidence_revision 'spec/const-eval.json'))") {
    throw "The recorded implementation authority is stale."
}

$artifactPaths = [ordered]@{
    library = "crates/anvl-type/src/lib.rs"
    engine = "crates/anvl-type/src/const_eval.rs"
    tests = "crates/anvl-type/tests/constant_evaluation.rs"
    measurement_binary = "crates/anvl-type/src/bin/anvl-const-measure.rs"
    independent_model = "semantics/independent/constant-model.ps1"
    independent_fixtures = "semantics/independent/fixtures/constants.json"
    independent_expected = "semantics/independent/fixtures/constants.expected.json"
    conformance_index = "conformance/cases/index.json"
    implementation_claims = "conformance/implementations/stage0.json"
    prelude_authority = "spec/prelude.json"
    diagnostic_authority = "spec/diagnostics.json"
}
foreach ($name in $artifactPaths.Keys) {
    $artifact = Get-GitText $results.evidence_revision $artifactPaths[$name]
    $actual = "sha256:$(Get-TextSha256 $artifact)"
    if ($validation.artifact_hashes.$name -cne $actual) {
        throw "The recorded historical implementation artifact hash is stale: $name."
    }
    if ($name -ceq "conformance_index") { $index = $artifact | ConvertFrom-Json }
}

$recordedTypes = @($index.cases.id -clike "type.*")
$constantCases = @($recordedTypes -clike "type.const-*")
if ($constantCases.Count -ne $validation.portable_conformance.new_constant_cases -or
    $recordedTypes.Count -ne $validation.portable_conformance.type_cases) {
    throw "The recorded constant conformance counts are stale."
}
$liveIndex = Get-Content -Raw -LiteralPath (Join-Path $repoRoot $artifactPaths.conformance_index) | ConvertFrom-Json
$liveTypes = @($liveIndex.cases.id -clike "type.*")
if (Compare-Object $constantCases @($liveTypes -clike "type.const-*") -CaseSensitive) {
    throw "The live constant case IDs differ from the recorded suite."
}
foreach ($id in $recordedTypes) {
    if ($id -cnotin $liveTypes) { throw "Missing recorded type case: $id." }
}

& (Join-Path $repoRoot "semantics/independent/constant-model.ps1")
if ($validation.independent_model.cases -ne 11 -or -not $validation.independent_model.mutation_detected) {
    throw "The recorded independent constant-model outcome is stale."
}
if ($validation.rust.constant_tests -ne 11 -or
    $validation.rust.failed -ne 0 -or
    $validation.rust.unsafe_code -ne 0 -or
    $validation.rust.new_dependencies -ne 0 -or
    $validation.measurements.distinct_diagnostic_signatures -ne 1 -or
    -not $validation.measurements.agent_context_complete -or
    $validation.measurements.windows_x86_64_phase_local_lookup.median_ns -ge $validation.measurements.windows_x86_64_baseline.median_ns) {
    throw "The recorded implementation or measurement outcome is invalid."
}

$bytes = [Text.Encoding]::UTF8.GetBytes($actualJson)
$hash = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)).ToLowerInvariant()
Write-Host "constant-engine-001 verified: $($actualModel.source_count) primary/local sources, $($actualModel.holdout_count) holdouts, $($actualModel.candidate_results.Count) candidates, $($constantCases.Count) portable constant cases, 11 independent cases, owner-approved $($actualModel.selected), model sha256:$hash."
