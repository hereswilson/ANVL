$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)

function Assert([bool]$condition, [string]$message) {
    if (-not $condition) { throw $message }
}

$obligations = (Get-Content -Raw -LiteralPath (Join-Path $repoRoot "spec/rule-obligations.json") | ConvertFrom-Json).obligations
$byRule = @{}
foreach ($obligation in $obligations) { $byRule[[string]$obligation.rule_id] = $obligation }
Assert ($byRule["SER-002"].milestone -ceq "M4+") "SER-002 must wait for its first concrete compact-format consumer."
Assert ($byRule["AGT-002"].milestone -ceq "optional") "AGT-002 MAY behavior must not block a milestone."
$implementation = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "conformance/implementations/stage0.json") | ConvertFrom-Json
$claimed = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($claim in $implementation.claims) { Assert ($claimed.Add([string]$claim.obligation_id)) "Duplicate Stage-0 claim." }
$m1 = @($obligations | Where-Object { $_.milestone -in @("M1A", "M1B", "M1C", "M1D", "M1E") })
$unclaimed = @($m1 | Where-Object { -not $claimed.Contains([string]$_.id) })

$reconciliationPath = Join-Path $PSScriptRoot "reconciliation.json"
Assert (Test-Path -LiteralPath $reconciliationPath -PathType Leaf) "Missing M1 reconciliation record."
$reconciliation = Get-Content -Raw -LiteralPath $reconciliationPath | ConvertFrom-Json
Assert ($reconciliation.schema -ceq "anvl-m1-closure-reconciliation/0.2.0") "Unexpected reconciliation schema."
$graphPath = Join-Path $repoRoot "spec/spec-graph.json"
$graph = Get-Content -Raw -LiteralPath $graphPath | ConvertFrom-Json
$graphHash = "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath $graphPath).Hash.ToLowerInvariant())"
Assert ($reconciliation.authority.specification_graph_hash -ceq $graphHash) "Stale reconciliation specification graph."
Assert ($reconciliation.authority.rule_set_hash -ceq $graph.rule_set_hash) "Stale reconciliation rule set."

$allowed = @("implemented_missing_claim", "missing", "incorrectly_assigned", "owner_deferral_candidate")
$byId = @{}
foreach ($item in $reconciliation.unclaimed_dispositions) {
    Assert (-not $byId.ContainsKey([string]$item.obligation_id)) "Duplicate reconciliation disposition."
    Assert ($item.disposition -cin $allowed) "Unknown reconciliation disposition for $($item.obligation_id)."
    Assert (@($item.evidence).Count -gt 0) "Disposition $($item.obligation_id) has no evidence."
    foreach ($path in $item.evidence) {
        Assert (Test-Path -LiteralPath (Join-Path $repoRoot $path)) "Missing evidence path for $($item.obligation_id): $path"
    }
    $byId[[string]$item.obligation_id] = $item
}
Assert ($byId.Count -eq $reconciliation.summary.initial_unclaimed) "Reconciliation baseline count is stale."
foreach ($obligation in $unclaimed) {
    Assert ($byId.ContainsKey([string]$obligation.id)) "Unclassified M1 obligation: $($obligation.id)"
}
Assert ($reconciliation.summary.m1_obligations -eq $m1.Count) "Stale M1 obligation count."
Assert ($reconciliation.summary.claimed -eq ($m1.Count - $unclaimed.Count)) "Stale M1 claim count."
Assert ($reconciliation.summary.current_unclaimed -eq $unclaimed.Count) "Stale M1 unclaimed count."

$assessment = $reconciliation.post_closure_assessment
Assert ($null -ne $assessment) "Missing post-closure assessment."
Assert ($assessment.status -ceq "m1_complete_m2_gate_ready_release_not_ready") "The audit has a stale closure status."
Assert ($assessment.scope_verdict -ceq "pass") "The M1 scope verdict must pass only after every M1 obligation is claimed."
Assert ($assessment.open_m1_blockers -eq $unclaimed.Count) "The audit has a stale M1 blocker count."
Assert ($assessment.next_gate -ceq "M2-GATE") "The audit must expose M2-GATE after M1 closure."
Assert ($assessment.public_release_gate -ceq "RELEASE-001") "The audit must preserve independent review before public release."
Assert (@($assessment.deferred_not_blocking_m2).Count -ge 2) "The audit must retain explicit non-blocking deferrals."
Assert (@($assessment.not_yet_demonstrated).Count -ge 3) "The audit must bound its claims with unresolved evidence needs."

$revisionCheck = Join-Path $repoRoot "tools/immutable-revision-check.ps1"
Assert (Test-Path -LiteralPath $revisionCheck -PathType Leaf) "Missing immutable revision verifier."
Push-Location $repoRoot
try {
    $head = (& git rev-parse HEAD).Trim()
    Assert ($LASTEXITCODE -eq 0) "Could not resolve HEAD for immutable revision verification."
    & $revisionCheck -Revision $head *> $null
    $unknownRejected = $false
    try {
        & $revisionCheck -Revision ("f" * 40) *> $null
    }
    catch {
        $unknownRejected = $true
        $global:LASTEXITCODE = 0
    }
    Assert $unknownRejected "Immutable revision verification accepted an unknown commit."
}
finally {
    Pop-Location
}

$statusOutput = & (Join-Path $repoRoot "tools/status-check.ps1") *>&1 | Out-String
$statusSucceeded = $?
Assert $statusSucceeded "Repository status check failed."
$closureTask = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "tasks/M1-CLOSE-001.json") | ConvertFrom-Json
$closureEvidence = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "evidence/agent/M1-CLOSE-001.json") | ConvertFrom-Json
if ($closureTask.status -ceq "complete") {
    Assert ($closureEvidence.result_revision -cmatch '^[0-9a-f]{40}$') "Completed closure evidence is not immutable."
    & $revisionCheck -Revision ([string]$closureEvidence.result_revision) *> $null
    $m2GatePath = Join-Path $repoRoot "tasks/M2-GATE.json"
    $m2GateComplete = (Test-Path -LiteralPath $m2GatePath -PathType Leaf) -and
        (Get-Content -Raw -LiteralPath $m2GatePath | ConvertFrom-Json).status -ceq "complete"
    if ($m2GateComplete) {
        Assert (-not $statusOutput.Contains("pre-M2 M1 closure is in progress", [StringComparison]::Ordinal)) "Status check regressed completed M1 closure."
        Assert (-not $statusOutput.Contains("next M2-GATE", [StringComparison]::Ordinal)) "Status check still exposes the completed M2-GATE."
    }
    else {
        Assert ($statusOutput.Contains("pre-M2 M1 closure are complete", [StringComparison]::Ordinal)) "Status check does not report completed pre-M2 closure."
        Assert ($statusOutput.Contains("next M2-GATE", [StringComparison]::Ordinal)) "Status check did not expose M2-GATE after closure."
    }
}
else {
    Assert ($closureTask.status -ceq "in_progress") "M1 closure has an unsupported status."
    Assert ($closureEvidence.result_revision -ceq "working-tree") "In-progress closure evidence must be unbound."
    Assert ($statusOutput.Contains("pre-M2 M1 closure is in progress", [StringComparison]::Ordinal)) "Status check still bypasses pre-M2 closure."
    Assert (-not $statusOutput.Contains("next M2-GATE", [StringComparison]::Ordinal)) "Status check exposed M2-GATE before closure."
}

Write-Host "M1 reconciliation verified: $($m1.Count - $unclaimed.Count)/$($m1.Count) claimed; $($unclaimed.Count) classified closure gaps."
