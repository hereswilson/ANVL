[CmdletBinding()]
param()

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$portfolioPath = Join-Path $repoRoot "research/recovered-ideas-portfolio-2026.json"
$guidePath = Join-Path $repoRoot "anvl_unified_development_guide_v0_4.md"
$rulesPath = Join-Path $repoRoot "spec/rules.json"

foreach ($path in @($portfolioPath, $guidePath, $rulesPath)) {
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) {
        throw "Required recovered-ideas artifact is missing: $path"
    }
}

$portfolio = Get-Content -Raw -LiteralPath $portfolioPath | ConvertFrom-Json
$guide = Get-Content -Raw -LiteralPath $guidePath
$rules = Get-Content -Raw -LiteralPath $rulesPath | ConvertFrom-Json

if ($portfolio.schema -cne "anvl-recovered-ideas-portfolio/1") {
    throw "Recovered-ideas portfolio schema is invalid."
}
if (@($portfolio.disciplines).Count -lt 9 -or @($portfolio.sources).Count -lt 40 -or
    @($portfolio.ideas).Count -lt 40 -or @($portfolio.synthesized_experiments).Count -lt 10) {
    throw "Recovered-ideas breadth is incomplete."
}

$disciplineIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($discipline in $portfolio.disciplines) {
    if ([string]::IsNullOrWhiteSpace([string]$discipline.id) -or
        [string]::IsNullOrWhiteSpace([string]$discipline.scope) -or
        -not $disciplineIds.Add([string]$discipline.id)) {
        throw "Recovered-ideas discipline is empty or duplicated."
    }
}

$sourceIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($source in $portfolio.sources) {
    if ([string]::IsNullOrWhiteSpace([string]$source.id) -or -not $sourceIds.Add([string]$source.id)) {
        throw "Recovered-ideas source identity is empty or duplicated."
    }
    foreach ($field in @("title", "authors", "year", "kind", "url", "accessed_on", "enduring_result", "original_limit")) {
        if ($null -eq $source.$field -or [string]::IsNullOrWhiteSpace([string]$source.$field)) {
            throw "$($source.id) is missing source field $field."
        }
    }
}

$allowedDispositions = @("embodied", "adopt_process", "experiment_near", "experiment_later", "defer", "decline_as_core")
$ideaIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($idea in $portfolio.ideas) {
    if ([string]::IsNullOrWhiteSpace([string]$idea.id) -or -not $ideaIds.Add([string]$idea.id)) {
        throw "Recovered-idea identity is empty or duplicated."
    }
    foreach ($field in @("discipline", "lineage", "why_limited_then", "conditions_changed", "enduring_kernel", "anvl_fit", "conflicts", "disposition", "owners", "falsifiable_trial", "source_ids")) {
        if ($null -eq $idea.$field) { throw "$($idea.id) is missing $field." }
    }
    if (-not $disciplineIds.Contains([string]$idea.discipline) -or
        $idea.disposition -notin $allowedDispositions -or
        @($idea.conditions_changed).Count -eq 0 -or @($idea.conflicts).Count -eq 0 -or
        @($idea.owners).Count -eq 0 -or @($idea.source_ids).Count -eq 0 -or
        [string]::IsNullOrWhiteSpace([string]$idea.falsifiable_trial)) {
        throw "$($idea.id) lacks a bounded disposition, owner, changed condition, conflict, source, or trial."
    }
    foreach ($sourceId in $idea.source_ids) {
        if (-not $sourceIds.Contains([string]$sourceId)) {
            throw "$($idea.id) references unknown source $sourceId."
        }
    }
}

$experimentIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($experiment in $portfolio.synthesized_experiments) {
    if ([string]::IsNullOrWhiteSpace([string]$experiment.id) -or -not $experimentIds.Add([string]$experiment.id)) {
        throw "Recovered-ideas experiment identity is empty or duplicated."
    }
    foreach ($field in @("ingredients", "owners", "earliest_gate", "hypothesis", "conservative_baseline", "success", "kill", "evidence")) {
        if ($null -eq $experiment.$field) { throw "$($experiment.id) is missing $field." }
    }
    if (@($experiment.ingredients).Count -lt 2 -or @($experiment.owners).Count -eq 0 -or
        [string]::IsNullOrWhiteSpace([string]$experiment.kill) -or
        [string]::IsNullOrWhiteSpace([string]$experiment.conservative_baseline)) {
        throw "$($experiment.id) is not a controlled, killable synthesis."
    }
    foreach ($ideaId in $experiment.ingredients) {
        if (-not $ideaIds.Contains([string]$ideaId)) {
            throw "$($experiment.id) references unknown idea $ideaId."
        }
    }
}

if (@($portfolio.disposition_summary.core_0_changes).Count -ne 0 -or
    [string]::IsNullOrWhiteSpace([string]$portfolio.method.underappreciated_definition) -or
    [string]::IsNullOrWhiteSpace([string]$portfolio.method.search_limit) -or
    [string]::IsNullOrWhiteSpace([string]$portfolio.claim_boundary)) {
    throw "Recovered-ideas method, claim boundary, or Core-0 boundary is incomplete."
}

$ruleIds = @($rules.rules | ForEach-Object { $_.id })
if ("RESEARCH-003" -notin $ruleIds) {
    throw "Missing historical-recovery research rule RESEARCH-003."
}
foreach ($marker in @("### 60.5 Recovered possibilities portfolio", "RESEARCH-003", "M1E-003", "M1F", "M6", "M7")) {
    if ($guide -cnotmatch [regex]::Escape($marker)) {
        throw "Guide is missing recovered-ideas marker: $marker"
    }
}

Write-Host "Recovered ideas verified: $(@($portfolio.ideas).Count) ideas across $(@($portfolio.disciplines).Count) disciplines, $(@($portfolio.sources).Count) primary/authoritative sources, and $(@($portfolio.synthesized_experiments).Count) controlled syntheses."
