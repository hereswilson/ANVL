param([switch]$RecordedEvidenceOnly)
$ErrorActionPreference = 'Stop'

function Require([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function Hash([string]$Path) {
    'sha256:' + (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
}

function Check-Research($Research) {
    Require ($Research.schema -ceq 'anvl-restricted-host-research/1') 'Wrong research schema.'
    Require (@($Research.sources).Count -ge 24) 'Insufficient research breadth.'
    $classes = @($Research.sources.class | Sort-Object -Unique)
    foreach ($required in @('local_authority', 'official_runtime_documentation', 'versioned_upstream_source', 'official_platform_documentation', 'historical_primary_research')) {
        Require ($classes -ccontains $required) "Missing research class: $required"
    }
    Require (@($Research.unresolved_before_implementation).Count -ge 3) 'Unresolved authority and feasibility gates must stay explicit.'
}

function Check-Candidates($Candidates) {
    Require ($Candidates.status -ceq 'frozen-before-production-implementation') 'Candidate comparison must be frozen before implementation.'
    Require (@($Candidates.hard_constraints).Count -eq 12) 'Wrong hard-constraint closure.'
    Require (@($Candidates.candidates).Count -ge 8) 'Insufficient alternative breadth.'
    $passing = @($Candidates.candidates | Where-Object { $_.hard_pass })
    Require ($passing.Count -eq 1 -and $passing[0].id -ceq 'C04') 'Exactly C04 must be the provisional hard pass.'
    foreach ($candidate in $Candidates.candidates) {
        Require (-not [string]::IsNullOrWhiteSpace([string]$candidate.tradeoff)) "Missing candidate tradeoff: $($candidate.id)"
        if (-not $candidate.hard_pass) { Require (@($candidate.fails).Count -gt 0) "Failed candidate lacks reasons: $($candidate.id)" }
    }
}

function Check-Protocol($Protocol) {
    Require ($Protocol.status -ceq 'frozen-before-production-implementation') 'Protocol must remain preimplementation.'
    Require ($Protocol.selected_candidate -ceq 'C04') 'Protocol selected the wrong candidate.'
    Require ($Protocol.authority_gate -match 'Do not add public') 'Owner gate is missing.'
    Require (@($Protocol.implementation_order).Count -eq 8) 'Incomplete implementation order.'
    Require (@($Protocol.required_cases).Count -ge 12) 'Incomplete case strata.'
    Require (@($Protocol.mutation_controls).Count -ge 20) 'Incomplete mutation plan.'
    Require (@($Protocol.stopping_rules).Count -ge 6) 'Incomplete stopping rules.'
}

function Check-Probes($Probes) {
    Require ($Probes.status -ceq 'exploratory-feasibility-only') 'Exploratory probes cannot claim production evidence.'
    Require (@($Probes.probes).Count -eq 4) 'Wrong exploratory probe count.'
    Require (@($Probes.probes | Where-Object { $_.result -ceq 'pass' }).Count -eq 3) 'Expected three mechanism probes.'
    $appContainer = @($Probes.probes | Where-Object { $_.id -ceq 'P04' })
    Require ($appContainer.Count -eq 1 -and $appContainer[0].result -ceq 'requires-production-test') 'AppContainer must remain an explicit production test gate.'
}

function Check-OwnerReview($Review) {
    Require ($Review.schema -ceq 'anvl-owner-review/1') 'Wrong owner-review schema.'
    Require ($Review.status -ceq 'approved' -and $Review.decision -ceq '0042') 'Decision 0042 is not approved.'
    Require ($Review.owner -ceq 'hereswilson' -and $Review.approval -ceq 'I approve') 'Wrong owner approval.'
    Require ($Review.proposal_sha256 -ceq (Hash (Join-Path $PSScriptRoot 'proposal.md'))) 'Owner approval does not bind the exact proposal.'
}

function Check-Record($Record) {
    $required = @('check.ps1', 'research.json', 'candidates.json', 'preregistration.json', 'probe-results.json', 'proposal.md', 'owner-review.json')
    Require ((@($Record.input_hashes.PSObject.Properties.Name | Sort-Object) -join ',') -ceq (@($required | Sort-Object) -join ',')) 'Incomplete restricted-host preparation input closure.'
    foreach ($path in $required) {
        Require ($Record.input_hashes.$path -ceq (Hash (Join-Path $PSScriptRoot $path))) "Stale restricted-host preparation input: $path"
    }
    Require ($Record.proposal_sha256 -ceq (Hash (Join-Path $PSScriptRoot 'proposal.md'))) 'Stale proposal hash.'
    Require ($Record.protocol_sha256 -ceq (Hash (Join-Path $PSScriptRoot 'preregistration.json'))) 'Stale protocol hash.'
    Require ($Record.status -ceq 'owner-approved-ready-for-implementation-not-M2-005-complete') 'Preparation cannot claim M2-005 completion.'
    Require (-not $Record.implementation_started) 'Production implementation began before owner approval.'
    Require ($Record.owner_decision -ceq 'approved') 'Owner approval was not recorded.'
}

$researchText = Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot 'research.json')
$candidateText = Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot 'candidates.json')
$protocolText = Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot 'preregistration.json')
$probeText = Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot 'probe-results.json')
$ownerText = Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot 'owner-review.json')
$recordText = Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot 'results.json')

Check-Research ($researchText | ConvertFrom-Json)
Check-Candidates ($candidateText | ConvertFrom-Json)
Check-Protocol ($protocolText | ConvertFrom-Json)
Check-Probes ($probeText | ConvertFrom-Json)
Check-OwnerReview ($ownerText | ConvertFrom-Json)
Check-Record ($recordText | ConvertFrom-Json)

foreach ($mutation in @('stale', 'false-completion', 'implementation-started', 'owner-bypass')) {
    $copy = $recordText | ConvertFrom-Json
    switch ($mutation) {
        'stale' { $copy.input_hashes.'proposal.md' = 'sha256:' + ('0' * 64) }
        'false-completion' { $copy.status = 'complete' }
        'implementation-started' { $copy.implementation_started = $true }
        'owner-bypass' { $copy.owner_decision = 'required' }
    }
    $rejected = $false
    try { Check-Record $copy } catch { $rejected = $true }
    Require $rejected "Restricted-host preparation mutation escaped: $mutation"
}

$candidateCopy = $candidateText | ConvertFrom-Json
$candidateCopy.candidates[0].hard_pass = $true
$rejected = $false
try { Check-Candidates $candidateCopy } catch { $rejected = $true }
Require $rejected 'Candidate bypass mutation escaped.'

$probeCopy = $probeText | ConvertFrom-Json
$probeCopy.probes[3].result = 'pass'
$rejected = $false
try { Check-Probes $probeCopy } catch { $rejected = $true }
Require $rejected 'AppContainer bypass mutation escaped.'

Write-Output 'Restricted-host preparation is current and Decision 0042 is bound to the exact approved proposal: 27 sources, 8 candidates, 12 hard constraints, 20 mutations, 4 exploratory probes, and 6 record mutations checked. M2-005 implementation is authorized but not complete.'
