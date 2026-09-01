[CmdletBinding()]
param()

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$researchPath = Join-Path $repoRoot "research/historical-concepts-2026.json"
$addendumPath = Join-Path $repoRoot "experiments/protocol-service-001/stabilization-addendum.json"
$rulesPath = Join-Path $repoRoot "spec/rules.json"

foreach ($path in @($researchPath, $addendumPath, $rulesPath)) {
    if (-not (Test-Path -LiteralPath $path -PathType Leaf)) {
        throw "Required historical-concepts artifact is missing: $path"
    }
}

$research = Get-Content -Raw -LiteralPath $researchPath | ConvertFrom-Json
$addendum = Get-Content -Raw -LiteralPath $addendumPath | ConvertFrom-Json
$rules = Get-Content -Raw -LiteralPath $rulesPath | ConvertFrom-Json
$requiredFields = @("original_problem", "assumptions", "anvl_fit", "failure_modes", "decision", "owners", "sources", "evidence_test")
$allowedDecisions = @("embodied", "adopt_now", "experiment", "defer", "decline")

if ($research.schema -cne "anvl-historical-concepts/1" -or @($research.concepts).Count -lt 12) {
    throw "Historical-concepts scope is incomplete."
}
$sourceIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($source in $research.sources) {
    if ([string]::IsNullOrWhiteSpace([string]$source.id) -or -not $sourceIds.Add([string]$source.id)) {
        throw "Historical source identity is empty or duplicated."
    }
    foreach ($field in @("title", "year", "kind", "url", "accessed_on", "finding", "caution")) {
        if ($null -eq $source.$field -or [string]::IsNullOrWhiteSpace([string]$source.$field)) {
            throw "$($source.id) is missing source field $field."
        }
    }
}
$conceptIds = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($concept in $research.concepts) {
    if ([string]::IsNullOrWhiteSpace([string]$concept.id) -or -not $conceptIds.Add([string]$concept.id)) {
        throw "Historical concept identity is empty or duplicated."
    }
    foreach ($field in $requiredFields) {
        if ($null -eq $concept.$field) { throw "$($concept.id) is missing $field." }
    }
    if (@($concept.sources).Count -eq 0 -or @($concept.owners).Count -eq 0 -or
        @($concept.assumptions).Count -eq 0 -or @($concept.failure_modes).Count -eq 0 -or
        $concept.decision -notin $allowedDecisions) {
        throw "$($concept.id) lacks a source or disposition owner."
    }
    foreach ($sourceId in $concept.sources) {
        if (-not $sourceIds.Contains([string]$sourceId)) {
            throw "$($concept.id) references unknown source $sourceId."
        }
    }
}
if (@($research.disposition_summary.core_0_changes).Count -ne 0 -or
    [string]::IsNullOrWhiteSpace([string]$research.method.absence_limitation) -or
    [string]::IsNullOrWhiteSpace([string]$research.claim_boundary)) {
    throw "Historical-concepts claim or Core-0 boundary is incomplete."
}

$requiredRuleIds = @("STAB-001", "STAB-002", "STAB-003", "STAB-004")
$ruleIds = @($rules.rules | ForEach-Object { $_.id })
foreach ($ruleId in $requiredRuleIds) {
    if ($ruleId -notin $ruleIds) { throw "Missing stabilization rule: $ruleId" }
}

if ($addendum.schema -cne "anvl-authority-bounded-stabilization/1" -or
    @($addendum.legitimate_states).Count -lt 2 -or
    @($addendum.fault_span.included).Count -lt 5 -or
    @($addendum.fault_span.excluded).Count -lt 5 -or
    @($addendum.convergence).Count -lt 5 -or
    @($addendum.closure).Count -lt 4 -or
    @($addendum.cascade_controls).Count -lt 3 -or
    @($addendum.executable_properties).Count -lt 6 -or
    $addendum.no_authority_creation -ne $true -or
    $addendum.reopens_frozen_architecture_comparison -ne $false) {
    throw "The M1E-002 stabilization contract is incomplete or unsafe."
}

Write-Host "Historical concepts verified: $(@($research.concepts).Count) concepts, $(@($research.sources).Count) primary/authoritative sources, 4 stabilization rules, and a bounded M1E-002 convergence contract."
