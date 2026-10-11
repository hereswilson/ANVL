$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$graphPath = Join-Path $repoRoot "spec/spec-graph.json"
$graph = Get-Content -Raw -LiteralPath $graphPath | ConvertFrom-Json
$graphHash = "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath $graphPath).Hash.ToLowerInvariant())"
$index = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "conformance/cases/index.json") | ConvertFrom-Json
$implementation = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "conformance/implementations/stage0.json") | ConvertFrom-Json
$readme = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "README.md")

$milestones = @(Get-ChildItem -File -LiteralPath (Join-Path $repoRoot "tasks") -Filter "M1A-*.json" |
    ForEach-Object {
        $task = Get-Content -Raw -LiteralPath $_.FullName | ConvertFrom-Json
        if ($task.id -match '^M1A-([0-9]{3})$' -and $task.status -ceq "complete") {
            [int]$Matches[1]
        }
    } | Sort-Object -Unique)
if ($milestones.Count -eq 0) { throw "No completed M1A milestone found." }
$currentNumber = $milestones[-1]
foreach ($number in 1..$currentNumber) {
    if ($number -notin $milestones) { throw "Completed M1A milestones are not contiguous at $number." }
}
$current = "M1A-$($currentNumber.ToString('000'))"
$reportedCurrent = $current
$next = "M1A-$(($currentNumber + 1).ToString('000'))"
if ($currentNumber -ge 5) {
    $m1bMilestones = @(Get-ChildItem -File -LiteralPath (Join-Path $repoRoot "tasks") -Filter "M1B-*.json" |
        ForEach-Object {
            $task = Get-Content -Raw -LiteralPath $_.FullName | ConvertFrom-Json
            if ($task.id -match '^M1B-([0-9]{3})$' -and $task.status -ceq "complete") {
                [int]$Matches[1]
            }
        } | Sort-Object -Unique)
    if ($m1bMilestones.Count -eq 0) {
        $next = "M1B-001"
    }
    else {
        foreach ($number in 1..$m1bMilestones[-1]) {
            if ($number -notin $m1bMilestones) { throw "Completed M1B milestones are not contiguous at $number." }
        }
        $reportedCurrent = "M1B-$($m1bMilestones[-1].ToString('000'))"
        $next = "M1B-$(($m1bMilestones[-1] + 1).ToString('000'))"
        if ($reportedCurrent -ceq "M1B-008") {
            $next = "M1C-001"
        }
        if ($reportedCurrent -ceq "M1B-005") {
            $architecturePath = Join-Path $repoRoot "tasks/M1B-005A.json"
            if (-not (Test-Path -LiteralPath $architecturePath -PathType Leaf)) {
                $next = "M1B-005A"
            }
            else {
                $architecture = Get-Content -Raw -LiteralPath $architecturePath | ConvertFrom-Json
                if ($architecture.status -ceq "complete") {
                    $reportedCurrent = "M1B-005A"
                }
                else {
                    $next = "M1B-005A"
                }
            }
        }
    }
}
if ($reportedCurrent -ceq "M1B-008") {
    $m1cMilestones = @(Get-ChildItem -File -LiteralPath (Join-Path $repoRoot "tasks") -Filter "M1C-*.json" |
        ForEach-Object {
            $task = Get-Content -Raw -LiteralPath $_.FullName | ConvertFrom-Json
            if ($task.id -match '^M1C-([0-9]{3})$' -and $task.status -ceq "complete") {
                [int]$Matches[1]
            }
        } | Sort-Object -Unique)
    if ($m1cMilestones.Count -ne 0) {
        foreach ($number in 1..$m1cMilestones[-1]) {
            if ($number -notin $m1cMilestones) { throw "Completed M1C milestones are not contiguous at $number." }
        }
        $reportedCurrent = "M1C-$($m1cMilestones[-1].ToString('000'))"
        $next = "M1C-$(($m1cMilestones[-1] + 1).ToString('000'))"
        if ($reportedCurrent -ceq "M1C-003") {
            $next = "M1D-001"
        }
    }
}
if ($reportedCurrent -ceq "M1C-003") {
    $m1dMilestones = @(Get-ChildItem -File -LiteralPath (Join-Path $repoRoot "tasks") -Filter "M1D-*.json" |
        ForEach-Object {
            $task = Get-Content -Raw -LiteralPath $_.FullName | ConvertFrom-Json
            if ($task.id -match '^M1D-([0-9]{3})$' -and $task.status -ceq "complete") {
                [int]$Matches[1]
            }
        } | Sort-Object -Unique)
    if ($m1dMilestones.Count -ne 0) {
        foreach ($number in 1..$m1dMilestones[-1]) {
            if ($number -notin $m1dMilestones) { throw "Completed M1D milestones are not contiguous at $number." }
        }
        $reportedCurrent = "M1D-$($m1dMilestones[-1].ToString('000'))"
        $next = "M1D-$(($m1dMilestones[-1] + 1).ToString('000'))"
        if ($reportedCurrent -ceq "M1D-002") {
            $next = "M1E-001"
        }
    }
}
if ($reportedCurrent -ceq "M1D-002") {
    $m1eMilestones = @(Get-ChildItem -File -LiteralPath (Join-Path $repoRoot "tasks") -Filter "M1E-*.json" |
        ForEach-Object {
            $task = Get-Content -Raw -LiteralPath $_.FullName | ConvertFrom-Json
            if ($task.id -match '^M1E-([0-9]{3})$' -and $task.status -ceq "complete") {
                [int]$Matches[1]
            }
        } | Sort-Object -Unique)
    if ($m1eMilestones.Count -ne 0) {
        foreach ($number in 1..$m1eMilestones[-1]) {
            if ($number -notin $m1eMilestones) { throw "Completed M1E milestones are not contiguous at $number." }
        }
        $reportedCurrent = "M1E-$($m1eMilestones[-1].ToString('000'))"
        $next = "M1E-$(($m1eMilestones[-1] + 1).ToString('000'))"
        if ($reportedCurrent -ceq "M1E-004") {
            $next = "M1F-001"
        }
    }
}
$claimCount = @($implementation.claims).Count
$caseCount = @($index.cases).Count
$statusFragment = "next guide task is $next"
$m1fComplete = $false
$m1f001Path = Join-Path $repoRoot "tasks/M1F-001.json"
$m1f002Path = Join-Path $repoRoot "tasks/M1F-002.json"
if ((Test-Path -LiteralPath $m1f001Path) -and (Test-Path -LiteralPath $m1f002Path)) {
    $m1f001 = Get-Content -Raw -LiteralPath $m1f001Path | ConvertFrom-Json
    $m1f002 = Get-Content -Raw -LiteralPath $m1f002Path | ConvertFrom-Json
    if ($m1f001.status -ceq "complete" -and $m1f002.status -ceq "complete") {
        $releaseReview = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "experiments/independent-semantics-001/external-review.json") | ConvertFrom-Json
        $releaseTask = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "tasks/RELEASE-001.json") | ConvertFrom-Json
        if ($releaseReview.status -cne "deferred_to_public_release" -or
            $releaseTask.status -cne "in_progress" -or
            @($releaseTask.completion_dependencies.external) -cnotcontains "independent_review") {
            throw "M1F external review was not transferred intact to the public-release gate."
        }
        $reportedCurrent = "M1F"
        $m1fComplete = $true
        $statusFragment = "M1F is complete; independent review gates public release through RELEASE-001"
    }
    else {
        throw "M1F must be complete before advancing to M2-GATE."
    }
}

if ($currentNumber -ge 5) {
    $obligationRegistry = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "spec/rule-obligations.json") | ConvertFrom-Json
    $claimed = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    foreach ($claim in $implementation.claims) { $null = $claimed.Add([string]$claim.obligation_id) }
    $m1Milestones = @("M1A", "M1B", "M1C", "M1D", "M1E")
    $missingM1 = @($obligationRegistry.obligations |
        Where-Object { $_.milestone -cin $m1Milestones -and -not $claimed.Contains([string]$_.id) } |
        ForEach-Object { $_.id })
    $missingM1A = @($obligationRegistry.obligations |
        Where-Object { $_.milestone -ceq "M1A" -and -not $claimed.Contains([string]$_.id) })
    if ($missingM1A.Count -ne 0) {
        throw "M1A is marked complete with unclaimed obligations: $($missingM1A.id -join ', ')"
    }
    if ($m1fComplete) {
        $closureTaskPath = Join-Path $repoRoot "tasks/M1-CLOSE-001.json"
        if ($missingM1.Count -ne 0) {
            if (-not (Test-Path -LiteralPath $closureTaskPath -PathType Leaf)) {
                throw "M1 has unclaimed obligations without a pre-M2 closure task."
            }
            $closureTask = Get-Content -Raw -LiteralPath $closureTaskPath | ConvertFrom-Json
            if ($closureTask.status -cne "in_progress") {
                throw "M1 closure must remain in_progress while milestone obligations are unclaimed."
            }
            $next = "M1-CLOSE-001"
            $statusFragment = "pre-M2 M1 closure is in progress; $($missingM1.Count) obligations remain unclaimed"
        }
        else {
            if (-not (Test-Path -LiteralPath $closureTaskPath -PathType Leaf)) {
                throw "M1 obligations are claimed without the required closure task."
            }
            $closureTask = Get-Content -Raw -LiteralPath $closureTaskPath | ConvertFrom-Json
            $closureEvidencePath = Join-Path $repoRoot "evidence/agent/M1-CLOSE-001.json"
            if ($closureTask.status -ceq "in_progress") {
                if (-not (Test-Path -LiteralPath $closureEvidencePath -PathType Leaf)) {
                    throw "M1 implementation is complete but its closure evidence is missing."
                }
                $closureEvidence = Get-Content -Raw -LiteralPath $closureEvidencePath | ConvertFrom-Json
                if ([string]$closureEvidence.result_revision -cne "working-tree") {
                    throw "In-progress M1 closure evidence must remain explicitly unbound."
                }
                $next = "M1-CLOSE-001"
                $statusFragment = "pre-M2 M1 closure is in progress; implementation is complete and immutable evidence binding remains"
            }
            elseif ($closureTask.status -cne "complete" -or -not (Test-Path -LiteralPath $closureEvidencePath -PathType Leaf)) {
                throw "M1 obligations are claimed but closure task and evidence are invalid."
            }
            else {
                $closureEvidence = Get-Content -Raw -LiteralPath $closureEvidencePath | ConvertFrom-Json
                if ([string]$closureEvidence.result_revision -cnotmatch '^[0-9a-f]{40}$') {
                    throw "M1 closure evidence is not bound to an immutable commit."
                }
                & (Join-Path $repoRoot "tools/immutable-revision-check.ps1") -Revision ([string]$closureEvidence.result_revision) *> $null
                $next = "M2-GATE"
                $statusFragment = "M1F and pre-M2 M1 closure are complete; independent review gates public release through RELEASE-001"
            }
        }
    }
}

$m2GatePath = Join-Path $repoRoot "tasks/M2-GATE.json"
if ($next -ceq "M2-GATE" -and (Test-Path -LiteralPath $m2GatePath -PathType Leaf)) {
    $m2Gate = Get-Content -Raw -LiteralPath $m2GatePath | ConvertFrom-Json
    if ($m2Gate.status -ceq "complete") {
        $reportedCurrent = "M2-GATE"
        $next = "M2"
        $statusFragment = "M2-GATE is complete; Decision 0040 is accepted; independent review gates public release through RELEASE-001"
    }
}

$m2ContractPath = Join-Path $repoRoot "tasks/M2-001.json"
if ($reportedCurrent -ceq "M2-GATE" -and (Test-Path -LiteralPath $m2ContractPath -PathType Leaf)) {
    $m2Contract = Get-Content -Raw -LiteralPath $m2ContractPath | ConvertFrom-Json
    if ($m2Contract.status -ceq "complete") {
        $reportedCurrent = "M2-001"
        $next = "M2-002"
    }
    elseif ($m2Contract.status -ceq "in_progress") { $next = "M2-001" }
    else { throw 'Unexpected M2-001 task status.' }
}

$m2EmitterPath = Join-Path $repoRoot "tasks/M2-002.json"
if ($reportedCurrent -ceq "M2-001" -and (Test-Path -LiteralPath $m2EmitterPath -PathType Leaf)) {
    $m2Emitter = Get-Content -Raw -LiteralPath $m2EmitterPath | ConvertFrom-Json
    if ($m2Emitter.status -ceq "complete") {
        $reportedCurrent = "M2-002"
        $next = "M2-003"
    }
    elseif ($m2Emitter.status -cne "in_progress") { throw 'Unexpected M2-002 task status.' }
}
$m2ValidationPath = Join-Path $repoRoot "tasks/M2-003.json"
if ($reportedCurrent -ceq "M2-002" -and (Test-Path -LiteralPath $m2ValidationPath -PathType Leaf)) {
    $m2Validation = Get-Content -Raw -LiteralPath $m2ValidationPath | ConvertFrom-Json
    if ($m2Validation.status -ceq "complete") {
        $reportedCurrent = "M2-003"
        $next = "M2-004"
    }
    elseif ($m2Validation.status -cne "in_progress") { throw 'Unexpected M2-003 task status.' }
}
$m2ComponentPath = Join-Path $repoRoot "tasks/M2-004.json"
if ($reportedCurrent -ceq "M2-003" -and (Test-Path -LiteralPath $m2ComponentPath -PathType Leaf)) {
    $m2Component = Get-Content -Raw -LiteralPath $m2ComponentPath | ConvertFrom-Json
    if ($m2Component.status -ceq "complete") {
        $reportedCurrent = "M2-004"
        $next = "M2-005"
    }
    elseif ($m2Component.status -cne "in_progress") { throw 'Unexpected M2-004 task status.' }
}
$m2HostPath = Join-Path $repoRoot "tasks/M2-005.json"
if ($reportedCurrent -ceq "M2-004" -and (Test-Path -LiteralPath $m2HostPath -PathType Leaf)) {
    $m2Host = Get-Content -Raw -LiteralPath $m2HostPath | ConvertFrom-Json
    if ($m2Host.status -ceq "complete") {
        $reportedCurrent = "M2-005"
        $next = "M2-006"
    }
    elseif ($m2Host.status -cne "in_progress") { throw 'Unexpected M2-005 task status.' }
}
$m2PortabilityPath = Join-Path $repoRoot "tasks/M2-006.json"
if ($reportedCurrent -ceq "M2-005" -and (Test-Path -LiteralPath $m2PortabilityPath -PathType Leaf)) {
    $m2Portability = Get-Content -Raw -LiteralPath $m2PortabilityPath | ConvertFrom-Json
    if ($m2Portability.status -ceq "complete") {
        $reportedCurrent = "M2-006"
        $next = "M3-GATE"
        $statusFragment = "M2 is complete at its bounded engineering evidence level; independent review gates public release through RELEASE-001"
    }
    elseif ($m2Portability.status -cne "in_progress") { throw 'Unexpected M2-006 task status.' }
}
if ($reportedCurrent -in @('M2-001', 'M2-002', 'M2-003', 'M2-004', 'M2-005', 'M2-006') -and
    -not $readme.Contains("$reportedCurrent is complete; next is $next", [StringComparison]::Ordinal)) {
    throw 'README does not report the completed M2 slice and its next slice.'
}

function Get-NativeGateNext([string]$State) {
    switch -CaseSensitive ($State) {
        'in_progress' { return 'M3-GATE' }
        'complete' { return 'M3-001' }
        default { throw 'Unexpected M3-GATE task status.' }
    }
}

# Completion-state controls keep the native handoff from silently remaining at M2.
foreach ($case in @(@{ state = 'in_progress'; next = 'M3-GATE' }, @{ state = 'complete'; next = 'M3-001' })) {
    if ((Get-NativeGateNext $case.state) -cne $case.next) { throw 'Native gate status self-check failed.' }
}
foreach ($invalid in @('', 'approved', 'Complete')) {
    $rejected = $false
    try { $null = Get-NativeGateNext $invalid } catch { $rejected = $true }
    if (-not $rejected) { throw 'Invalid native task state was accepted.' }
}

$nativeGatePath = Join-Path $repoRoot 'tasks/M3-GATE.json'
if ($reportedCurrent -ceq 'M2-006' -and (Test-Path -LiteralPath $nativeGatePath -PathType Leaf)) {
    $nativeGate = Get-Content -Raw -LiteralPath $nativeGatePath | ConvertFrom-Json
    $next = Get-NativeGateNext $nativeGate.status
    if ($nativeGate.status -ceq 'complete') {
        $reportedCurrent = 'M3-GATE'
        $statusFragment = 'M3-GATE is complete; next is M3-001'
    }
}

$expectedFragments = @(
    "| Specification graph | ``$graphHash`` |",
    "| Rule set | ``$($graph.rule_set_hash)`` |",
    "| Semantic configuration | ``$($graph.semantic_configuration_hash)`` |",
    "report records $($graph.rule_count)/$($graph.obligation_count) rules",
    "Stage-0 currently claims $claimCount/$($graph.obligation_count)",
    "runners cover $caseCount",
    $statusFragment
)
foreach ($fragment in $expectedFragments) {
    if (-not $readme.Contains($fragment, [StringComparison]::Ordinal)) {
        throw "README status is stale; missing: $fragment"
    }
}
if ($claimCount -gt 0 -and @($graph.known_limits | Where-Object { $_ -match 'claims remain empty' }).Count -ne 0) {
    throw "Specification graph contains stale Stage-0 claim status."
}

Write-Host "Repository status verified: $reportedCurrent complete; $statusFragment; $claimCount/$($graph.obligation_count) claims; $caseCount cases; next $next."
