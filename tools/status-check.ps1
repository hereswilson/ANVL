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
$next = "M1A-$(($currentNumber + 1).ToString('000'))"
$claimCount = @($implementation.claims).Count
$caseCount = @($index.cases).Count

$expectedFragments = @(
    "| Specification graph | ``$graphHash`` |",
    "| Rule set | ``$($graph.rule_set_hash)`` |",
    "| Semantic configuration | ``$($graph.semantic_configuration_hash)`` |",
    "report records $($graph.rule_count)/$($graph.obligation_count) rules",
    "$current currently claims $claimCount/$($graph.obligation_count)",
    "runners cover $caseCount",
    "next guide task is $next"
)
foreach ($fragment in $expectedFragments) {
    if (-not $readme.Contains($fragment, [StringComparison]::Ordinal)) {
        throw "README status is stale; missing: $fragment"
    }
}
if ($claimCount -gt 0 -and @($graph.known_limits | Where-Object { $_ -match 'claims remain empty' }).Count -ne 0) {
    throw "Specification graph contains stale Stage-0 claim status."
}

Write-Host "Repository status verified: $current complete, $claimCount/$($graph.obligation_count) claims, $caseCount cases, next $next."
