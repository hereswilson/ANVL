$ErrorActionPreference = "Stop"

$experimentRoot = $PSScriptRoot
$repoRoot = Split-Path -Parent (Split-Path -Parent $experimentRoot)
$results = Get-Content -Raw -LiteralPath (Join-Path $experimentRoot "results.json") | ConvertFrom-Json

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

foreach ($name in @("manifest", "holdouts", "research_protocol", "audit", "research", "candidates", "cases", "model")) {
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

$actualModel = (& (Join-Path $experimentRoot "model.ps1") | Out-String).Trim() | ConvertFrom-Json
$actualJson = $actualModel | ConvertTo-Json -Compress -Depth 32
$expectedJson = $results.model | ConvertTo-Json -Compress -Depth 32
if ($actualJson -cne $expectedJson) {
    throw "The recorded pattern-usefulness model output is stale."
}
if ($actualModel.selected -cne $results.proposal.candidate) {
    throw "The proposal does not match the selected model candidate."
}
$amendment = Get-Content -Raw -LiteralPath (Join-Path $experimentRoot "scope-amendment.json") | ConvertFrom-Json
if ($amendment.owner -cne "hereswilson" -or
    @($amendment.additional_holdouts).Count -ne 7 -or
    $amendment.preserves_frozen_inputs.manifest -cne $results.input_hashes.manifest -or
    $amendment.preserves_frozen_inputs.holdouts -cne $results.input_hashes.holdouts) {
    throw "The owner-approved scope amendment does not preserve the frozen experiment inputs."
}
if ($results.status -cne "implemented_platform_reproduced_owner_approved" -or
    $results.owner_approval.owner -cne "hereswilson" -or
    @($results.authority_repairs_requiring_owner_approval).Count -ne 6 -or
    $results.research_summary.secondary_sources_used_as_authority -ne 0) {
    throw "The owner gate, authority-repair set, or source policy is invalid."
}

$graphText = Get-GitText $results.evidence_revision "spec/spec-graph.json"
$graph = $graphText | ConvertFrom-Json
$validation = $results.implementation_validation
if ($validation.authority.specification_graph_hash -cne "sha256:$(Get-TextSha256 $graphText)" -or
    $validation.authority.rule_set_hash -cne $graph.rule_set_hash -or
    $validation.authority.semantic_configuration_hash -cne $graph.semantic_configuration_hash -or
    $validation.authority.pattern_authority_hash -cne "sha256:$(Get-TextSha256 (Get-GitText $results.evidence_revision 'spec/pattern-analysis.json'))") {
    throw "The recorded pattern implementation authority is stale."
}

$artifactPaths = [ordered]@{
    type_library = "crates/anvl-type/src/lib.rs"
    pattern_engine = "crates/anvl-type/src/pattern.rs"
    rust_tests = "crates/anvl-type/tests/pattern_usefulness.rs"
    measurement_binary = "crates/anvl-type/src/bin/anvl-pattern-measure.rs"
    independent_model = "semantics/independent/pattern-model.ps1"
    independent_inputs = "semantics/independent/fixtures/patterns.json"
    independent_expected = "semantics/independent/fixtures/patterns.expected.json"
    decision = "spec/decisions/0022-bounded-typed-pattern-usefulness.md"
    conformance_index = "conformance/cases/index.json"
    implementation_claims = "conformance/implementations/stage0.json"
    prelude_authority = "spec/prelude.json"
    diagnostic_authority = "spec/diagnostics.json"
    resolver = "crates/anvl-resolve/src/lib.rs"
    parser = "crates/anvl-syntax/src/parser.rs"
}
foreach ($name in $artifactPaths.Keys) {
    $artifact = Get-GitText $results.evidence_revision $artifactPaths[$name]
    if ($validation.artifact_hashes.$name -cne "sha256:$(Get-TextSha256 $artifact)") {
        throw "The recorded historical pattern implementation artifact hash is stale: $name."
    }
    if ($name -ceq "conformance_index") { $index = $artifact | ConvertFrom-Json }
    if ($name -ceq "implementation_claims") { $implementation = $artifact | ConvertFrom-Json }
}

$recordedPatterns = @($index.cases.id -clike "type.pattern-*")
if (@($index.cases).Count -ne $validation.authority.conformance_cases -or
    @($implementation.claims).Count -ne $validation.authority.stage0_obligation_claims -or
    $recordedPatterns.Count -ne $validation.tdd.portable_type_cases_added) {
    throw "The recorded pattern conformance counts are stale."
}
$liveIndex = Get-Content -Raw -LiteralPath (Join-Path $repoRoot $artifactPaths.conformance_index) | ConvertFrom-Json
if (Compare-Object $recordedPatterns @($liveIndex.cases.id -clike "type.pattern-*") -CaseSensitive) {
    throw "The live pattern case IDs differ from the recorded suite."
}

& (Join-Path $repoRoot "semantics/independent/pattern-model.ps1")
if ($validation.tdd.green_rust_tests -ne 14 -or
    $validation.tdd.independent_cases -ne 12 -or
    $validation.tdd.independent_mutation_classes -ne 6 -or
    $validation.windows_release_measurement.distinct_diagnostic_signatures -ne 1 -or
    $validation.ubuntu_wsl_release_measurement.distinct_diagnostic_signatures -ne 1) {
    throw "The recorded pattern implementation or measurement outcome is invalid."
}

$bytes = [Text.Encoding]::UTF8.GetBytes($actualJson)
$hash = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)).ToLowerInvariant()
Write-Host "pattern-usefulness-001 verified: $($actualModel.source_count) primary/local sources, $($actualModel.holdout_count) frozen holdouts plus $(@($amendment.additional_holdouts).Count) owner-approved amendment cases, $($actualModel.candidate_results.Count) candidates, selected proposal $($actualModel.selected), model sha256:$hash."
