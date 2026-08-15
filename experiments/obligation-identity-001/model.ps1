$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest

$experimentRoot = $PSScriptRoot
$manifestPath = Join-Path $experimentRoot "manifest.json"
$protocolPath = Join-Path $experimentRoot "research-protocol.json"
$holdoutsPath = Join-Path $experimentRoot "holdouts.json"
$candidatesPath = Join-Path $experimentRoot "candidates.json"
$researchPath = Join-Path $experimentRoot "research.json"
$modelPath = $PSCommandPath

function Get-FileSha256([string]$Path) {
    return "sha256:" + (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
}

function Get-TextSha256([string]$Text) {
    $bytes = [Text.Encoding]::UTF8.GetBytes($Text)
    return "sha256:" + [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)).ToLowerInvariant()
}

function Test-Requirements([object[]]$Required, [object[]]$Capabilities) {
    return @($Required | Where-Object { $Capabilities -cnotcontains $_ })
}

function Invoke-Axis([string]$Axis, [object[]]$CandidateSet, [object[]]$Scenarios) {
    $rows = @()
    $summaries = @()
    foreach ($candidate in $CandidateSet) {
        $candidateRows = @()
        foreach ($scenario in $Scenarios) {
            $required = @($scenario.requires)
            $missing = @(Test-Requirements $required @($candidate.capabilities))
            $candidateRows += [ordered]@{
                axis = $Axis
                candidate = $candidate.id
                scenario = $scenario.id
                expected = $scenario.expected
                pass = $missing.Count -eq 0
                missing_capabilities = $missing
                modeled_operations = [int]$candidate.cost.base_operations + ($required.Count * [int]$candidate.cost.per_requirement_operations)
            }
        }
        $rows += $candidateRows
        $summaries += [ordered]@{
            axis = $Axis
            candidate = $candidate.id
            role = $candidate.role
            hard_cases_passed = @($candidateRows | Where-Object pass).Count
            hard_cases_total = $candidateRows.Count
            total_operations = ($candidateRows | ForEach-Object { [int]$_.modeled_operations } | Measure-Object -Sum).Sum
            private_state_kinds = @($candidate.cost.private_state_kinds)
            canonical_record_bytes = [int]$candidate.cost.canonical_record_bytes
            shared_record_required_on_hot_path = if ($Axis -ceq "obligation") { [bool]$candidate.cost.shared_record_required_on_hot_path } else { $false }
            trusted_validator_classes = if ($Axis -ceq "obligation") { [int]$candidate.cost.trusted_validator_classes } else { 0 }
        }
    }
    return [ordered]@{ rows = $rows; summaries = $summaries }
}

$manifest = Get-Content -Raw -LiteralPath $manifestPath | ConvertFrom-Json
$holdouts = Get-Content -Raw -LiteralPath $holdoutsPath | ConvertFrom-Json
$candidates = Get-Content -Raw -LiteralPath $candidatesPath | ConvertFrom-Json
$research = Get-Content -Raw -LiteralPath $researchPath | ConvertFrom-Json

$obligationScenarios = @($holdouts.scenarios | Where-Object axis -CEQ "obligation")
$identityScenarios = @($holdouts.scenarios | Where-Object axis -CEQ "identity")
$pairScenarios = @($holdouts.scenarios | Where-Object axis -CEQ "pair")
$obligation = Invoke-Axis "obligation" @($candidates.obligation_candidates) $obligationScenarios
$identity = Invoke-Axis "identity" @($candidates.identity_candidates) $identityScenarios

$pairRows = @()
$pairSummaries = @()
foreach ($obligationCandidate in $candidates.obligation_candidates) {
    foreach ($identityCandidate in $candidates.identity_candidates) {
        $candidateRows = @()
        foreach ($scenario in $pairScenarios) {
            $missingObligation = @(Test-Requirements @($scenario.requires_obligation) @($obligationCandidate.capabilities))
            $missingIdentity = @(Test-Requirements @($scenario.requires_identity) @($identityCandidate.capabilities))
            $candidateRows += [ordered]@{
                obligation_candidate = $obligationCandidate.id
                identity_candidate = $identityCandidate.id
                scenario = $scenario.id
                expected = $scenario.expected
                pass = ($missingObligation.Count + $missingIdentity.Count) -eq 0
                missing_obligation_capabilities = $missingObligation
                missing_identity_capabilities = $missingIdentity
                modeled_operations = [int]$obligationCandidate.cost.base_operations + [int]$identityCandidate.cost.base_operations +
                    ((@($scenario.requires_obligation).Count * [int]$obligationCandidate.cost.per_requirement_operations) +
                    (@($scenario.requires_identity).Count * [int]$identityCandidate.cost.per_requirement_operations))
            }
        }
        $pairRows += $candidateRows
        $pairSummaries += [ordered]@{
            obligation_candidate = $obligationCandidate.id
            identity_candidate = $identityCandidate.id
            hard_cases_passed = @($candidateRows | Where-Object pass).Count
            hard_cases_total = $candidateRows.Count
            total_operations = ($candidateRows | ForEach-Object { [int]$_.modeled_operations } | Measure-Object -Sum).Sum
            canonical_record_bytes = [int]$obligationCandidate.cost.canonical_record_bytes + [int]$identityCandidate.cost.canonical_record_bytes
        }
    }
}

$obligationSurvivors = @($obligation.summaries | Where-Object { $_.hard_cases_passed -eq $_.hard_cases_total })
$identitySurvivors = @($identity.summaries | Where-Object { $_.hard_cases_passed -eq $_.hard_cases_total })
$pairSurvivors = @($pairSummaries | Where-Object { $_.hard_cases_passed -eq $_.hard_cases_total })

$result = [ordered]@{
    schema = "anvl-experiment-result/0.4.1"
    experiment_id = "obligation-identity-001"
    input_hashes = [ordered]@{
        manifest = Get-FileSha256 $manifestPath
        research_protocol = Get-FileSha256 $protocolPath
        holdouts = Get-FileSha256 $holdoutsPath
        candidates = Get-FileSha256 $candidatesPath
        research = Get-FileSha256 $researchPath
        model = Get-FileSha256 $modelPath
    }
    corpus = [ordered]@{
        obligation_scenarios = $obligationScenarios.Count
        identity_scenarios = $identityScenarios.Count
        pair_scenarios = $pairScenarios.Count
        research_sources = @($research.sources).Count
        research_strata = @($research.coverage).Count
    }
    model = [ordered]@{
        row_counts = [ordered]@{
            obligation = @($obligation.rows).Count
            identity = @($identity.rows).Count
            pair = $pairRows.Count
        }
        row_hashes = [ordered]@{
            obligation = Get-TextSha256 (ConvertTo-Json -InputObject @($obligation.rows) -Compress -Depth 64)
            identity = Get-TextSha256 (ConvertTo-Json -InputObject @($identity.rows) -Compress -Depth 64)
            pair = Get-TextSha256 (ConvertTo-Json -InputObject $pairRows -Compress -Depth 64)
        }
        obligation_summaries = @($obligation.summaries)
        identity_summaries = @($identity.summaries)
        pair_summaries = $pairSummaries
    }
    interpretation = [ordered]@{
        obligation_survivors = @($obligationSurvivors.candidate)
        identity_survivors = @($identitySurvivors.candidate)
        pair_survivors = @($pairSurvivors | ForEach-Object { "$($_.obligation_candidate)+$($_.identity_candidate)" })
        proposed_obligation = if ($obligationSurvivors.Count -eq 1) { $obligationSurvivors[0].candidate } else { "no_unique_survivor" }
        proposed_identity = if ($identitySurvivors.Count -eq 1) { $identitySurvivors[0].candidate } else { "no_unique_survivor" }
        proposed_pair = if ($pairSurvivors.Count -eq 1) { "$($pairSurvivors[0].obligation_candidate)+$($pairSurvivors[0].identity_candidate)" } else { "no_unique_survivor" }
        bounded_bidirectional_control_preserved = $true
        no_semantic_promotion = $true
        owner_decision_required = $true
    }
    validity = [ordered]@{
        kind = "transparent architecture capability and cost proxy"
        formal_soundness_claimed = $false
        production_performance_claimed = $false
        human_or_agent_usability_claimed = $false
        novelty_priority_claimed = $false
    }
}

ConvertTo-Json -InputObject $result -Depth 64
