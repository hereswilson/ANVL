$ErrorActionPreference = "Stop"
$experimentRoot = $PSScriptRoot
$required = @(
    "manifest.json",
    "research-protocol.json",
    "holdouts.json",
    "research.json",
    "cases.json",
    "model.ps1",
    "results.json"
)

foreach ($name in $required) {
    $path = Join-Path $experimentRoot $name
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) {
        throw "type-system-001 is incomplete: missing $name"
    }
}

function Get-FileSha256([string]$Path) {
    return (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
}

function ConvertTo-NormalJson([object]$Value) {
    return ConvertTo-Json -InputObject $Value -Compress -Depth 64
}

$manifestPath = Join-Path $experimentRoot "manifest.json"
$protocolPath = Join-Path $experimentRoot "research-protocol.json"
$holdoutsPath = Join-Path $experimentRoot "holdouts.json"
$researchPath = Join-Path $experimentRoot "research.json"
$casesPath = Join-Path $experimentRoot "cases.json"
$modelPath = Join-Path $experimentRoot "model.ps1"
$resultsPath = Join-Path $experimentRoot "results.json"

$manifest = Get-Content -Raw -LiteralPath $manifestPath | ConvertFrom-Json
$protocol = Get-Content -Raw -LiteralPath $protocolPath | ConvertFrom-Json
$holdouts = Get-Content -Raw -LiteralPath $holdoutsPath | ConvertFrom-Json
$research = Get-Content -Raw -LiteralPath $researchPath | ConvertFrom-Json
$cases = Get-Content -Raw -LiteralPath $casesPath | ConvertFrom-Json
$results = Get-Content -Raw -LiteralPath $resultsPath | ConvertFrom-Json

$expectedHashes = [ordered]@{
    manifest = "sha256:" + (Get-FileSha256 $manifestPath)
    research_protocol = "sha256:" + (Get-FileSha256 $protocolPath)
    holdouts = "sha256:" + (Get-FileSha256 $holdoutsPath)
    research = "sha256:" + (Get-FileSha256 $researchPath)
    cases = "sha256:" + (Get-FileSha256 $casesPath)
    model = "sha256:" + (Get-FileSha256 $modelPath)
}
foreach ($entry in $expectedHashes.GetEnumerator()) {
    if ($results.input_hashes.($entry.Key) -cne $entry.Value) {
        throw "The recorded $($entry.Key) hash is stale."
    }
}

if ($manifest.human_gate -cne "required") {
    throw "The experiment must remain owner gated."
}
if (@($manifest.candidates).Count -ne 3 -or @($manifest.candidates | Sort-Object -Unique).Count -ne 3) {
    throw "The experiment must retain exactly three distinct candidates."
}
if (@($manifest.hard_constraints).Count -ne 7) {
    throw "The frozen hard-constraint set changed unexpectedly."
}

$holdoutIds = @($holdouts.scenarios.id)
$caseIds = @($cases.cases.id)
if ($holdoutIds.Count -ne 20 -or (Compare-Object $holdoutIds $caseIds).Count -ne 0) {
    throw "The executable corpus must exactly cover all 20 frozen holdouts."
}
if (@($holdoutIds | Sort-Object -Unique).Count -ne $holdoutIds.Count) {
    throw "Frozen holdout identifiers must be unique."
}

$sourceIds = @($research.sources.id)
if ($sourceIds.Count -lt 24 -or @($sourceIds | Sort-Object -Unique).Count -ne $sourceIds.Count) {
    throw "The primary-source matrix is not broad enough or has duplicate identifiers."
}
foreach ($source in $research.sources) {
    if ([string]::IsNullOrWhiteSpace($source.title) -or [string]::IsNullOrWhiteSpace($source.url) -or [string]::IsNullOrWhiteSpace($source.pin)) {
        throw "Research source $($source.id) lacks a title, URL, or pin."
    }
    if (@($source.findings).Count -eq 0 -or @($source.cautions).Count -eq 0 -or @($source.strata).Count -eq 0) {
        throw "Research source $($source.id) lacks scoped findings, cautions, or strata."
    }
    if ($source.kind -match 'secondary|popularity|tutorial') {
        throw "Research source $($source.id) uses an excluded authority kind."
    }
}

$protocolStrata = @($protocol.coverage_strata)
$researchStrata = @($research.coverage.stratum)
if ($protocolStrata.Count -ne 10 -or (Compare-Object $protocolStrata $researchStrata).Count -ne 0) {
    throw "The research matrix does not exactly cover the frozen ten strata."
}
foreach ($coverage in $research.coverage) {
    if (@($coverage.source_ids).Count -lt 3) {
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

$firstText = (& $modelPath) -join [Environment]::NewLine
$secondText = (& $modelPath) -join [Environment]::NewLine
$first = $firstText | ConvertFrom-Json
$second = $secondText | ConvertFrom-Json
if ((ConvertTo-NormalJson $first) -cne (ConvertTo-NormalJson $second)) {
    throw "The candidate models are nondeterministic across identical runs."
}
if ((ConvertTo-NormalJson $first) -cne (ConvertTo-NormalJson $results)) {
    throw "The recorded candidate-model results are stale."
}

$rows = @($results.model.rows)
$expectedRowCount = @($manifest.candidates).Count * $holdoutIds.Count
if ($rows.Count -ne $expectedRowCount) {
    throw "Every candidate must report every frozen holdout."
}
foreach ($candidate in $manifest.candidates) {
    $candidateRows = @($rows | Where-Object { $_.candidate -ceq $candidate })
    if ($candidateRows.Count -ne $holdoutIds.Count -or (Compare-Object $holdoutIds @($candidateRows.scenario)).Count -ne 0) {
        throw "Candidate $candidate does not report the exact holdout set."
    }
}

$hardRows = @($results.model.hard_constraints)
$expectedHardRows = @($manifest.candidates).Count * @($manifest.hard_constraints).Count
if ($hardRows.Count -ne $expectedHardRows) {
    throw "Every candidate must report every hard constraint."
}
foreach ($candidate in $manifest.candidates) {
    $candidateHard = @($hardRows | Where-Object { $_.candidate -ceq $candidate })
    if ($candidateHard.Count -ne @($manifest.hard_constraints).Count) {
        throw "Candidate $candidate has incomplete hard-constraint reporting."
    }
}

$summaries = @($results.model.summaries)
if ($summaries.Count -ne @($manifest.candidates).Count) {
    throw "Every candidate must have one metric summary."
}
$syntax = $summaries | Where-Object candidate -CEQ "fully_syntax_directed"
$bounded = $summaries | Where-Object candidate -CEQ "bounded_bidirectional"
$constraints = $summaries | Where-Object candidate -CEQ "local_constraint_unification"
if ($syntax.authority_cases_passed -ge $syntax.authority_cases_total) {
    throw "The retained syntax-only candidate no longer exposes its frozen authority failures."
}
if ($bounded.authority_cases_passed -ne $bounded.authority_cases_total -or $constraints.authority_cases_passed -ne $constraints.authority_cases_total) {
    throw "Both surviving candidates must satisfy every frozen authority case."
}
if (@($hardRows | Where-Object { $_.candidate -ceq "bounded_bidirectional" -and -not $_.pass }).Count -ne 0 -or
    @($hardRows | Where-Object { $_.candidate -ceq "local_constraint_unification" -and -not $_.pass }).Count -ne 0) {
    throw "A declared surviving candidate fails a hard constraint."
}
if ($constraints.total_operations -le $bounded.total_operations -or @($constraints.private_state_kinds).Count -le @($bounded.private_state_kinds).Count) {
    throw "The recorded recommendation lacks its measured complexity distinction."
}
if ($results.interpretation.proposed -cne "bounded_bidirectional" -or -not $results.interpretation.no_semantic_promotion) {
    throw "The dossier recommendation or owner gate changed unexpectedly."
}

Write-Host "type-system-001 verified: $($research.sources.Count) primary/local sources across $($research.coverage.Count) strata; $($rows.Count) candidate-holdout rows; bounded and constraint models pass 20/20, syntax-only passes $($syntax.authority_cases_passed)/$($syntax.authority_cases_total); owner decision still required."
