$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
$repoRoot = Split-Path -Parent (Split-Path -Parent $root)

function Read-Json([string]$name) {
    Get-Content -Raw -LiteralPath (Join-Path $root $name) | ConvertFrom-Json
}

function Assert([bool]$condition, [string]$message) {
    if (-not $condition) { throw $message }
}

$required = @(
    "audit-and-protocol.json", "research.json", "assessment.json", "preregistration.json",
    "probe.py", "test_probe.py", "probe-results.json", "proposal.md", "owner-review.json"
)
foreach ($name in $required) {
    Assert (Test-Path -LiteralPath (Join-Path $root $name) -PathType Leaf) "M1F assurance artifact missing: $name"
}

$audit = Read-Json "audit-and-protocol.json"
$research = Read-Json "research.json"
$assessment = Read-Json "assessment.json"
$preregistration = Read-Json "preregistration.json"
$results = Read-Json "probe-results.json"
$owner = Read-Json "owner-review.json"
$task = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "tasks/M1F-002R.json") | ConvertFrom-Json
$evidence = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "evidence/agent/M1F-002R.json") | ConvertFrom-Json

Assert ($audit.schema -ceq "anvl-mechanized-assurance-audit-protocol/1") "M1F assurance audit schema mismatch."
Assert ($audit.external_review_boundary.status -ceq "pending" -and $audit.external_review_boundary.substitution_allowed -eq $false) "M1F external review boundary was weakened."
Assert (@($audit.gaps).Count -ge 8) "M1F assurance gap breadth regressed."
Assert (@($research.sources).Count -ge 30) "M1F assurance research source floor failed."
Assert (@($research.sources | Where-Object { $_.coverage -ceq "new_beyond_M1F_001R" }).Count -eq @($research.sources).Count) "M1F assurance research repeats an already-counted source."
Assert (@($research.sources | Where-Object { [string]::IsNullOrWhiteSpace($_.locator) -or [string]::IsNullOrWhiteSpace($_.finding) -or [string]::IsNullOrWhiteSpace($_.caution) }).Count -eq 0) "M1F assurance research detail is incomplete."
Assert (@($research.sources | Where-Object { $_.class -in @("primary_research", "official") }).Count -eq @($research.sources).Count) "M1F assurance research contains a non-primary/non-official source."
Assert (@($assessment.risks).Count -ge 8 -and @($assessment.candidates).Count -ge 10) "M1F assurance assessment breadth regressed."

$weights = $assessment.weights
foreach ($candidate in $assessment.candidates) {
    $total = 0
    foreach ($property in $weights.PSObject.Properties) {
        $score = [int]$candidate.scores.($property.Name)
        Assert ($score -ge 0 -and $score -le 5) "M1F assurance score out of range: $($candidate.id)/$($property.Name)"
        $total += [int]$property.Value * $score
    }
    Assert ($total -eq [int]$candidate.weighted_total) "M1F assurance weighted score drifted: $($candidate.id)"
}
Assert ($assessment.selection -ceq "C02") "M1F assurance candidate selection drifted."
Assert (@($preregistration.theorem_targets).Count -ge 5 -and @($preregistration.negative_controls).Count -ge 8) "M1F assurance preregistration is too narrow."
Assert ($preregistration.new_tool_installation.owner_approval_required -eq $true -and
    $preregistration.new_tool_installation.status -in @("not_installed", "approved_pending_install", "installed")) "M1F assurance tool gate state is invalid."
Assert ($results.states_checked -ge 64 -and @($results.violations).Count -eq 0 -and @($results.mutants_survived).Count -eq 0) "M1F assurance bounded probe failed."
Assert (@($results.mutants_killed).Count -eq @($preregistration.negative_controls).Count) "M1F assurance mutation accounting drifted."
Assert ($owner.status -in @("pending", "approved")) "M1F assurance owner-review state is invalid."
if ($owner.status -ceq "pending") {
    Assert ($null -eq $owner.reviewer -and $preregistration.new_tool_installation.status -ceq "not_installed") "M1F assurance proposal was advanced without owner review."
} else {
    Assert ($owner.reviewer -ceq "hereswilson" -and $owner.decision -ceq "approve" -and
        $preregistration.new_tool_installation.owner -ceq "hereswilson") "M1F assurance approval provenance is invalid."
}
Assert ($task.status -in @("in_progress", "complete") -and @($task.completion_dependencies.external).Count -eq 0) "M1F assurance task boundary is invalid."
Assert (@($evidence.external_validations).Count -eq 0) "M1F assurance research must not claim external validation."

& python -m unittest discover -s $root -p "test_probe.py"
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$actual = & python (Join-Path $root "probe.py") | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
Assert ($actual.schema -ceq $results.schema -and
    $actual.states_checked -eq $results.states_checked -and
    (@($actual.violations).Count -eq @($results.violations).Count) -and
    ((@($actual.mutants_killed) -join "|") -ceq (@($results.mutants_killed) -join "|")) -and
    (@($actual.mutants_survived).Count -eq @($results.mutants_survived).Count)) "M1F assurance probe result drifted."
foreach ($mutant in $results.mutants_killed) {
    Assert ([int]$actual.mutation_kill_counts.$mutant -eq [int]$results.mutation_kill_counts.$mutant) "M1F assurance mutation count drifted: $mutant"
}

Write-Host "M1F-002R assurance bridge verified: $(@($research.sources).Count) new sources, $(@($assessment.candidates).Count) candidates, $($results.states_checked) states, and $(@($results.mutants_killed).Count) killed negative controls."

& (Join-Path $root "check-mechanization.ps1")
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
