$ErrorActionPreference = "Stop"

$experimentRoot = $PSScriptRoot
$manifest = Get-Content -Raw -LiteralPath (Join-Path $experimentRoot "manifest.json") | ConvertFrom-Json
$holdouts = Get-Content -Raw -LiteralPath (Join-Path $experimentRoot "holdouts.json") | ConvertFrom-Json
$research = Get-Content -Raw -LiteralPath (Join-Path $experimentRoot "research.json") | ConvertFrom-Json
$candidates = Get-Content -Raw -LiteralPath (Join-Path $experimentRoot "candidates.json") | ConvertFrom-Json
$cases = Get-Content -Raw -LiteralPath (Join-Path $experimentRoot "cases.json") | ConvertFrom-Json

$manifestCandidates = @($manifest.candidates)
$candidateIds = @($candidates.candidates | ForEach-Object id)
if (($manifestCandidates | ConvertTo-Json -Compress) -cne ($candidateIds | ConvertTo-Json -Compress)) {
    throw "Candidate identities do not match the frozen manifest."
}

$holdoutIds = @($holdouts.scenarios | ForEach-Object id | Sort-Object -CaseSensitive)
$caseIds = @($cases.cases | ForEach-Object id | Sort-Object -CaseSensitive)
if (($holdoutIds | ConvertTo-Json -Compress) -cne ($caseIds | ConvertTo-Json -Compress)) {
    throw "Modeled cases do not match the frozen holdouts."
}
if ($holdoutIds.Count -ne (@($holdoutIds | Sort-Object -Unique -CaseSensitive)).Count) {
    throw "Duplicate holdout identity."
}
if ($research.coverage.secondary_sources_used_as_authority -ne 0) {
    throw "Secondary research was promoted as authority."
}

$candidateResults = @(
    foreach ($candidate in $candidates.candidates) {
        $capabilities = @($candidate.capabilities)
        $rows = @(
            foreach ($case in $cases.cases) {
                $missing = @($case.requires | Where-Object { $capabilities -cnotcontains $_ })
                [ordered]@{
                    scenario = [string]$case.id
                    pass = $missing.Count -eq 0
                    missing = $missing
                }
            }
        )
        $passed = @($rows | Where-Object pass).Count
        $modeledCost = 10 * [int]$candidate.new_semantic_surface +
            10 * [int]$candidate.new_runtime_layers +
            5 * [int]$candidate.migration_cost +
            @($candidate.private_state_kinds).Count +
            [int]$candidate.representative_operation_cost
        $context = [ordered]@{
            candidate = [string]$candidate.id
            passed = $passed
            total = $rows.Count
            hard_violations = @($candidate.hard_violations)
            growth = [string]$candidate.worst_case_growth
        } | ConvertTo-Json -Compress -Depth 8
        [ordered]@{
            candidate = [string]$candidate.id
            hard_constraints_pass = @($candidate.hard_violations).Count -eq 0
            hard_violations = @($candidate.hard_violations)
            holdouts_passed = $passed
            holdouts_total = $rows.Count
            capability_count = $capabilities.Count
            private_state_kinds = @($candidate.private_state_kinds).Count
            representative_operation_cost = [int]$candidate.representative_operation_cost
            worst_case_growth = [string]$candidate.worst_case_growth
            modeled_cost = $modeledCost
            agent_context_bytes = [Text.Encoding]::UTF8.GetByteCount($context)
            failed_scenarios = @($rows | Where-Object { -not $_.pass })
        }
    }
)

$survivors = @(
    $candidateResults |
        Where-Object { $_.hard_constraints_pass -and $_.holdouts_passed -eq $_.holdouts_total } |
        Sort-Object -Property @{Expression = "modeled_cost"; Ascending = $true}, @{Expression = "candidate"; Ascending = $true}
)
if ($survivors.Count -lt 1) {
    throw "No candidate satisfies the frozen hard constraints and holdouts."
}
if ($survivors.Count -gt 1 -and $survivors[0].modeled_cost -eq $survivors[1].modeled_cost) {
    throw "The candidate comparison has an unresolved best-cost tie."
}

[ordered]@{
    schema = "anvl-pattern-usefulness-model/1"
    holdout_count = $holdoutIds.Count
    source_count = [int]$research.coverage.source_count
    candidate_results = $candidateResults
    selected = [string]$survivors[0].candidate
} | ConvertTo-Json -Compress -Depth 32
