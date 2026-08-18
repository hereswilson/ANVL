$ErrorActionPreference = "Stop"
$root = $PSScriptRoot

$protocol = Get-Content -Raw -LiteralPath (Join-Path $root "research-protocol.json") | ConvertFrom-Json
$cases = Get-Content -Raw -LiteralPath (Join-Path $root "cases.json") | ConvertFrom-Json
$holdouts = Get-Content -Raw -LiteralPath (Join-Path $root "holdouts.json") | ConvertFrom-Json
$research = Get-Content -Raw -LiteralPath (Join-Path $root "research.json") | ConvertFrom-Json

if ($cases.frozen_cases.Count -ne 48 -or $holdouts.mutations.Count -ne 30) {
    throw "Frozen case or mutation count changed."
}
if ($research.counts.sources -lt $protocol.source_policy.minimum_sources -or
    $research.counts.external_primary_or_official -lt $protocol.source_policy.minimum_external_primary_or_official -or
    $research.counts.research -lt $protocol.source_policy.minimum_research -or
    $research.counts.contrary_findings -lt $protocol.source_policy.minimum_contrary_findings) {
    throw "Research source policy is not satisfied."
}

$requirements = @(
    "native_authority", "byte_only_origin", "report_completeness", "bounded_causality",
    "exact_repair_claim", "redaction", "lossy_adapters", "bounded_determinism", "scope_boundary"
)

$candidates = @(
    [ordered]@{
        id = "lsp_only_diagnostic_and_code_action"
        hard = @($true, $true, $false, $false, $false, $false, $false, $true, $false)
        score = [ordered]@{ authority_and_staleness=1; completeness_honesty=2; repair_safety=1; causal_fidelity=2; security_and_redaction=2; adapter_utility=5; bounded_determinism=3; implementation_simplicity=4; human_agent_context_cost=4; dependency_and_supply_chain_cost=3 }
    },
    [ordered]@{
        id = "sarif_native_result_and_fix"
        hard = @($false, $true, $false, $true, $false, $true, $false, $true, $false)
        score = [ordered]@{ authority_and_staleness=2; completeness_honesty=2; repair_safety=2; causal_fidelity=4; security_and_redaction=4; adapter_utility=5; bounded_determinism=3; implementation_simplicity=1; human_agent_context_cost=1; dependency_and_supply_chain_cost=1 }
    },
    [ordered]@{
        id = "anvl_native_flat_record_with_adapters"
        hard = @($true, $true, $false, $true, $false, $true, $true, $true, $true)
        score = [ordered]@{ authority_and_staleness=4; completeness_honesty=2; repair_safety=3; causal_fidelity=3; security_and_redaction=3; adapter_utility=4; bounded_determinism=4; implementation_simplicity=5; human_agent_context_cost=4; dependency_and_supply_chain_cost=5 }
    },
    [ordered]@{
        id = "first_principles_claim_evidence_graph"
        hard = @($true, $true, $true, $true, $true, $true, $true, $true, $true)
        score = [ordered]@{ authority_and_staleness=5; completeness_honesty=5; repair_safety=5; causal_fidelity=5; security_and_redaction=4; adapter_utility=3; bounded_determinism=3; implementation_simplicity=1; human_agent_context_cost=1; dependency_and_supply_chain_cost=3 }
    },
    [ordered]@{
        id = "bounded_native_report_with_causal_arena_and_verified_repair_claims"
        hard = @($true, $true, $true, $true, $true, $true, $true, $true, $true)
        score = [ordered]@{ authority_and_staleness=5; completeness_honesty=5; repair_safety=5; causal_fidelity=4; security_and_redaction=5; adapter_utility=5; bounded_determinism=5; implementation_simplicity=4; human_agent_context_cost=4; dependency_and_supply_chain_cost=5 }
    }
)

$weights = [ordered]@{}
foreach ($axis in $protocol.evaluation.soft_axes) { $weights[$axis.id] = [int]$axis.weight }

function Score-Candidate([object]$candidate, [hashtable]$activeWeights) {
    $total = 0
    foreach ($axis in $activeWeights.Keys) { $total += [int]$candidate.score[$axis] * [int]$activeWeights[$axis] }
    $total
}

$rows = @()
foreach ($candidate in $candidates) {
    $failed = @()
    for ($index = 0; $index -lt $requirements.Count; $index++) {
        if (-not $candidate.hard[$index]) { $failed += $requirements[$index] }
    }
    $rows += [ordered]@{
        id = $candidate.id
        hard_pass = $failed.Count -eq 0
        failed = $failed
        weighted_score = Score-Candidate $candidate $weights
    }
}

$eligible = @($rows | Where-Object hard_pass)
$winner = @($eligible | Sort-Object @{Expression={ [int]$_.weighted_score };Descending=$true}, @{Expression={ [string]$_.id };Descending=$false})[0]
$sensitivityChanges = 0
foreach ($removed in $weights.Keys) {
    $reduced = [ordered]@{}
    foreach ($axis in $weights.Keys) { if ($axis -cne $removed) { $reduced[$axis] = $weights[$axis] } }
    $ranked = @()
    foreach ($candidate in $candidates) {
        if (@($rows | Where-Object id -CEQ $candidate.id)[0].hard_pass) {
            $ranked += [ordered]@{ id=$candidate.id; score=(Score-Candidate $candidate $reduced) }
        }
    }
    $alternate = @($ranked | Sort-Object @{Expression={ [int]$_.score };Descending=$true}, @{Expression={ [string]$_.id };Descending=$false})[0]
    if ($alternate.id -cne $winner.id) { $sensitivityChanges++ }
}

$result = [ordered]@{
    schema = "anvl-diagnostic-envelope-model-output/1"
    frozen_cases = $cases.frozen_cases.Count
    frozen_mutations = $holdouts.mutations.Count
    research_sources = $research.counts.sources
    external_primary_or_official = $research.counts.external_primary_or_official
    research_sources_count = $research.counts.research
    contrary_findings = $research.counts.contrary_findings
    hard_requirements = $requirements.Count
    candidates = $rows
    selected = $winner.id
    selected_score = $winner.weighted_score
    sensitivity_winner_changes = $sensitivityChanges
    mutation_links_nonempty = @($holdouts.mutations | Where-Object { [string]::IsNullOrWhiteSpace($_.detects) }).Count -eq 0
}

$result | ConvertTo-Json -Compress -Depth 12
