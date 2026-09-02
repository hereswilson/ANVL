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
$m1f001Path = Join-Path $repoRoot "tasks/M1F-001.json"
$m1f002Path = Join-Path $repoRoot "tasks/M1F-002.json"
$m1f003Path = Join-Path $repoRoot "tasks/M1F-003.json"
if ((Test-Path -LiteralPath $m1f001Path) -and (Test-Path -LiteralPath $m1f002Path)) {
    $m1f001 = Get-Content -Raw -LiteralPath $m1f001Path | ConvertFrom-Json
    $m1f002 = Get-Content -Raw -LiteralPath $m1f002Path | ConvertFrom-Json
    if ($m1f001.status -ceq "in_progress" -and $m1f002.status -ceq "complete") {
        $reportedCurrent = "M1F-002"
        if (Test-Path -LiteralPath $m1f003Path) {
            $m1f003 = Get-Content -Raw -LiteralPath $m1f003Path | ConvertFrom-Json
            if ($m1f003.status -ceq "complete") { $reportedCurrent = "M1F-003" }
        }
        $next = "M1F-001 independent review"
        $statusFragment = "M1F-001 remains ``in_progress``"
    }
}

if ($currentNumber -ge 5) {
    $obligationRegistry = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "spec/rule-obligations.json") | ConvertFrom-Json
    $claimed = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    foreach ($claim in $implementation.claims) { $null = $claimed.Add([string]$claim.obligation_id) }
    $missingM1A = @($obligationRegistry.obligations |
        Where-Object { $_.milestone -ceq "M1A" -and -not $claimed.Contains([string]$_.id) } |
        ForEach-Object { $_.id })
    if ($missingM1A.Count -ne 0) {
        throw "M1A is marked complete with unclaimed obligations: $($missingM1A -join ', ')"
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

Write-Host "Repository status verified: $reportedCurrent complete, $claimCount/$($graph.obligation_count) claims, $caseCount cases, next $next."
