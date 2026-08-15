$ErrorActionPreference = "Stop"
$experimentRoot = $PSScriptRoot
$required = @(
    "manifest.json",
    "research-protocol.json",
    "holdouts.json",
    "candidates.json",
    "research.json",
    "model.ps1",
    "results.json"
)

foreach ($name in $required) {
    $path = Join-Path $experimentRoot $name
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) {
        throw "obligation-identity-001 is incomplete: missing $name"
    }
}

function Get-FileSha256([string]$Path) {
    return "sha256:" + (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
}

function ConvertTo-NormalJson([object]$Value) {
    return ConvertTo-Json -InputObject $Value -Compress -Depth 64
}

$manifestPath = Join-Path $experimentRoot "manifest.json"
$protocolPath = Join-Path $experimentRoot "research-protocol.json"
$holdoutsPath = Join-Path $experimentRoot "holdouts.json"
$candidatesPath = Join-Path $experimentRoot "candidates.json"
$researchPath = Join-Path $experimentRoot "research.json"
$modelPath = Join-Path $experimentRoot "model.ps1"
$resultsPath = Join-Path $experimentRoot "results.json"

$manifest = Get-Content -Raw -LiteralPath $manifestPath | ConvertFrom-Json
$protocol = Get-Content -Raw -LiteralPath $protocolPath | ConvertFrom-Json
$holdouts = Get-Content -Raw -LiteralPath $holdoutsPath | ConvertFrom-Json
$candidates = Get-Content -Raw -LiteralPath $candidatesPath | ConvertFrom-Json
$research = Get-Content -Raw -LiteralPath $researchPath | ConvertFrom-Json
$results = Get-Content -Raw -LiteralPath $resultsPath | ConvertFrom-Json

$expectedHashes = [ordered]@{
    manifest = Get-FileSha256 $manifestPath
    research_protocol = Get-FileSha256 $protocolPath
    holdouts = Get-FileSha256 $holdoutsPath
    candidates = Get-FileSha256 $candidatesPath
    research = Get-FileSha256 $researchPath
    model = Get-FileSha256 $modelPath
}
foreach ($entry in $expectedHashes.GetEnumerator()) {
    if ($results.input_hashes.($entry.Key) -cne $entry.Value) {
        throw "The recorded $($entry.Key) hash is stale."
    }
}

if ($manifest.experiment_id -cne "obligation-identity-001" -or $manifest.human_gate -cne "required") {
    throw "The M1B-002A owner or semantic-promotion gate changed unexpectedly."
}
if (@($manifest.hard_constraints).Count -ne 10) {
    throw "The frozen hard-constraint set changed unexpectedly."
}
if (@($manifest.candidates).Count -ne 8 -or @($manifest.candidates | Sort-Object -Unique).Count -ne 8) {
    throw "The experiment must retain four candidates on each axis."
}
$candidateIds = @($candidates.obligation_candidates.id) + @($candidates.identity_candidates.id)
if ((Compare-Object @($manifest.candidates) $candidateIds).Count -ne 0) {
    throw "Candidate identities do not match the frozen manifest."
}

$scenarioIds = @($holdouts.scenarios.id)
if ($scenarioIds.Count -ne 42 -or @($scenarioIds | Sort-Object -Unique).Count -ne 42) {
    throw "The executable corpus must retain 42 unique frozen scenarios."
}
$obligationIds = @($holdouts.scenarios | Where-Object axis -CEQ "obligation" | ForEach-Object id)
$identityIds = @($holdouts.scenarios | Where-Object axis -CEQ "identity" | ForEach-Object id)
$pairIds = @($holdouts.scenarios | Where-Object axis -CEQ "pair" | ForEach-Object id)
if ($obligationIds.Count -ne 18 -or $identityIds.Count -ne 16 -or $pairIds.Count -ne 8) {
    throw "The frozen axis scenario counts changed unexpectedly."
}
foreach ($scenario in $holdouts.scenarios) {
    if ($scenario.severity -cne "hard" -or [string]::IsNullOrWhiteSpace($scenario.expected)) {
        throw "Scenario $($scenario.id) is not a complete hard holdout."
    }
    $requirementSets = if ($scenario.axis -ceq "pair") {
        ,@($scenario.requires_obligation)
        ,@($scenario.requires_identity)
    }
    else {
        ,@($scenario.requires)
    }
    if (@($requirementSets).Count -eq 0 -or @($requirementSets | Where-Object {
                @($_).Count -eq 0 -or @($_ | Sort-Object -Unique).Count -ne @($_).Count
            }).Count -ne 0) {
        throw "Scenario $($scenario.id) has missing or duplicate requirements."
    }
}
foreach ($candidate in @($candidates.obligation_candidates) + @($candidates.identity_candidates)) {
    if ([string]::IsNullOrWhiteSpace($candidate.summary) -or @($candidate.capabilities).Count -eq 0 -or
        @($candidate.capabilities | Sort-Object -Unique).Count -ne @($candidate.capabilities).Count -or
        [int]$candidate.cost.base_operations -lt 1 -or [int]$candidate.cost.per_requirement_operations -lt 1 -or
        [int]$candidate.cost.canonical_record_bytes -lt 1) {
        throw "Candidate $($candidate.id) has an invalid capability or cost model."
    }
}

$sourceIds = @($research.sources.id)
if ($sourceIds.Count -lt [int]$protocol.source_policy.minimum_sources -or @($sourceIds | Sort-Object -Unique).Count -ne $sourceIds.Count) {
    throw "The primary-source matrix is too small or has duplicate identifiers."
}
foreach ($source in $research.sources) {
    if ([string]::IsNullOrWhiteSpace($source.title) -or [string]::IsNullOrWhiteSpace($source.url) -or [string]::IsNullOrWhiteSpace($source.pin)) {
        throw "Research source $($source.id) lacks title, URL, or pin."
    }
    if (@($source.findings).Count -eq 0 -or @($source.cautions).Count -eq 0 -or @($source.strata).Count -eq 0) {
        throw "Research source $($source.id) lacks findings, cautions, or strata."
    }
    if ($source.kind -match "secondary|popularity|tutorial|marketing") {
        throw "Research source $($source.id) uses an excluded authority kind."
    }
}
$protocolStrata = @($protocol.coverage_strata)
$coverageStrata = @($research.coverage.stratum)
if ($protocolStrata.Count -ne 10 -or (Compare-Object $protocolStrata $coverageStrata).Count -ne 0) {
    throw "The research matrix does not exactly cover the ten frozen strata."
}
foreach ($coverage in $research.coverage) {
    if (@($coverage.source_ids).Count -lt [int]$protocol.source_policy.minimum_sources_per_stratum) {
        throw "Research stratum '$($coverage.stratum)' lacks depth."
    }
    foreach ($sourceId in $coverage.source_ids) {
        if ($sourceIds -cnotcontains $sourceId) {
            throw "Research stratum '$($coverage.stratum)' cites unknown source $sourceId."
        }
    }
}
if ([string]::IsNullOrWhiteSpace($research.synthesis.contrary_evidence_retained)) {
    throw "The research synthesis must retain contrary evidence."
}

$first = ((& $modelPath) -join [Environment]::NewLine) | ConvertFrom-Json
$second = ((& $modelPath) -join [Environment]::NewLine) | ConvertFrom-Json
if ((ConvertTo-NormalJson $first) -cne (ConvertTo-NormalJson $second)) {
    throw "The architecture model is nondeterministic across identical runs."
}
if ((ConvertTo-NormalJson $first) -cne (ConvertTo-NormalJson $results)) {
    throw "The recorded architecture-model result is stale."
}

if ($results.model.row_counts.obligation -ne 72 -or $results.model.row_counts.identity -ne 64 -or $results.model.row_counts.pair -ne 128) {
    throw "Every candidate and candidate pair must report every relevant frozen scenario."
}
foreach ($hash in @($results.model.row_hashes.obligation, $results.model.row_hashes.identity, $results.model.row_hashes.pair)) {
    if ($hash -cnotmatch '^sha256:[0-9a-f]{64}$') {
        throw "A candidate-row replay hash is malformed."
    }
}

$obligationSummary = @($results.model.obligation_summaries)
$identitySummary = @($results.model.identity_summaries)
$pairSummary = @($results.model.pair_summaries)
if ($obligationSummary.Count -ne 4 -or $identitySummary.Count -ne 4 -or $pairSummary.Count -ne 16) {
    throw "Candidate metric summaries are incomplete."
}
$featureLocal = $obligationSummary | Where-Object candidate -CEQ "feature_local_records"
$typedGraph = $obligationSummary | Where-Object candidate -CEQ "typed_evidence_graph"
$universal = $obligationSummary | Where-Object candidate -CEQ "universal_proof_calculus"
$addressed = $obligationSummary | Where-Object candidate -CEQ "addressed_obligation_envelopes"
if ($featureLocal.hard_cases_passed -ge 18 -or $typedGraph.hard_cases_passed -ge 18 -or $universal.hard_cases_passed -ge 18 -or $addressed.hard_cases_passed -ne 18) {
    throw "The obligation comparison no longer exposes its frozen distinctions."
}
$logical = $identitySummary | Where-Object candidate -CEQ "logical_names"
$content = $identitySummary | Where-Object candidate -CEQ "exact_content"
$fingerprints = $identitySummary | Where-Object candidate -CEQ "private_ids_public_fingerprints"
$dual = $identitySummary | Where-Object candidate -CEQ "exact_content_with_lineage"
if ($logical.hard_cases_passed -ge 16 -or $content.hard_cases_passed -ge 16 -or $fingerprints.hard_cases_passed -ge 16 -or $dual.hard_cases_passed -ne 16) {
    throw "The identity comparison no longer exposes its frozen distinctions."
}
if ($results.interpretation.proposed_obligation -cne "addressed_obligation_envelopes" -or
    $results.interpretation.proposed_identity -cne "exact_content_with_lineage" -or
    $results.interpretation.proposed_pair -cne "addressed_obligation_envelopes+exact_content_with_lineage" -or
    -not $results.interpretation.bounded_bidirectional_control_preserved -or
    -not $results.interpretation.no_semantic_promotion -or
    -not $results.interpretation.owner_decision_required) {
    throw "The recommendation, control, or owner gate changed unexpectedly."
}

Write-Host "obligation-identity-001 verified: $($research.sources.Count) primary/local sources across $($research.coverage.Count) strata; 42 frozen scenarios; 264 candidate rows; addressed envelopes plus exact content and lineage is the sole hard-constraint survivor; owner decision required."
