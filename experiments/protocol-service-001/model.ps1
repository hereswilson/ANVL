$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
$manifest = Get-Content -Raw -LiteralPath (Join-Path $root "manifest.json") | ConvertFrom-Json
$protocol = Get-Content -Raw -LiteralPath (Join-Path $root "research-protocol.json") | ConvertFrom-Json
$cases = Get-Content -Raw -LiteralPath (Join-Path $root "cases.json") | ConvertFrom-Json
$holdouts = Get-Content -Raw -LiteralPath (Join-Path $root "holdouts.json") | ConvertFrom-Json
$research = Get-Content -Raw -LiteralPath (Join-Path $root "research.json") | ConvertFrom-Json

$requirements = @($manifest.hard_constraints)
if ($requirements.Count -ne 22) { throw "Expected 22 frozen hard constraints." }

function Bits([int[]]$failed) {
    $bits = [Collections.Generic.List[bool]]::new()
    for ($index = 0; $index -lt $requirements.Count; $index++) {
        $bits.Add(-not ($failed -contains ($index + 1)))
    }
    $bits.ToArray()
}

$candidates = @(
    [ordered]@{
        id="lsp_custom_methods_as_canonical_protocol"
        hard=(Bits @(1,3,6,10,11,12,13,14,15,16,18))
        score=[ordered]@{ editor_interoperability=5; agent_interoperability=2; authority_and_snapshot_clarity=2; incomplete_program_safety=2; transaction_integrity=1; capability_lineage=1; bounded_determinism=4; security_and_privacy=2; implementation_simplicity=5; dependency_and_supply_chain_cost=5; wire_and_state_efficiency=4; migration_and_future_adapters=2 }
    },
    [ordered]@{
        id="mcp_2026_07_28_tools_as_canonical_protocol"
        hard=(Bits @(2,6,10,11,12,13,14,15,16))
        score=[ordered]@{ editor_interoperability=2; agent_interoperability=5; authority_and_snapshot_clarity=3; incomplete_program_safety=3; transaction_integrity=2; capability_lineage=3; bounded_determinism=4; security_and_privacy=3; implementation_simplicity=3; dependency_and_supply_chain_cost=3; wire_and_state_efficiency=4; migration_and_future_adapters=4 }
    },
    [ordered]@{
        id="grpc_protobuf_service_with_editor_bridge"
        hard=(Bits @())
        score=[ordered]@{ editor_interoperability=3; agent_interoperability=3; authority_and_snapshot_clarity=4; incomplete_program_safety=4; transaction_integrity=4; capability_lineage=4; bounded_determinism=5; security_and_privacy=4; implementation_simplicity=1; dependency_and_supply_chain_cost=1; wire_and_state_efficiency=5; migration_and_future_adapters=4 }
    },
    [ordered]@{
        id="stateful_anvl_jsonrpc_with_lsp_and_mcp_adapters"
        hard=(Bits @())
        score=[ordered]@{ editor_interoperability=5; agent_interoperability=3; authority_and_snapshot_clarity=4; incomplete_program_safety=4; transaction_integrity=5; capability_lineage=4; bounded_determinism=4; security_and_privacy=4; implementation_simplicity=4; dependency_and_supply_chain_cost=4; wire_and_state_efficiency=5; migration_and_future_adapters=3 }
    },
    [ordered]@{
        id="self_describing_snapshot_kernel_with_stateful_lsp_and_stateless_mcp_facades"
        hard=(Bits @())
        score=[ordered]@{ editor_interoperability=5; agent_interoperability=5; authority_and_snapshot_clarity=5; incomplete_program_safety=5; transaction_integrity=5; capability_lineage=5; bounded_determinism=5; security_and_privacy=5; implementation_simplicity=3; dependency_and_supply_chain_cost=4; wire_and_state_efficiency=4; migration_and_future_adapters=5 }
    }
)

$weights = [ordered]@{}
foreach ($axis in $protocol.evaluation.soft_axes) { $weights[$axis.id] = [int]$axis.weight }

function Score-Candidate([object]$candidate, [Collections.IDictionary]$activeWeights) {
    $total = 0
    foreach ($axis in $activeWeights.Keys) {
        $total += [int]$candidate.score[$axis] * [int]$activeWeights[$axis]
    }
    $total
}

function Rank([Collections.IDictionary]$activeWeights) {
    $ranked = @()
    foreach ($candidate in $candidates) {
        $failed = @()
        for ($index = 0; $index -lt $requirements.Count; $index++) {
            if (-not $candidate.hard[$index]) { $failed += ($index + 1) }
        }
        $ranked += [ordered]@{
            id=$candidate.id
            hard_pass=($failed.Count -eq 0)
            failed_constraint_numbers=$failed
            weighted_score=(Score-Candidate $candidate $activeWeights)
        }
    }
    @($ranked | Sort-Object @{Expression={ if ($_.hard_pass) { 1 } else { 0 } };Descending=$true}, @{Expression={ [int]$_.weighted_score };Descending=$true}, @{Expression={ [string]$_.id };Descending=$false})
}

$rows = Rank $weights
$winner = @($rows | Where-Object hard_pass)[0]
$singleAxisWinnerChanges = 0
foreach ($removed in $weights.Keys) {
    $reduced = [ordered]@{}
    foreach ($axis in $weights.Keys) { if ($axis -cne $removed) { $reduced[$axis] = $weights[$axis] } }
    $alternate = @((Rank $reduced) | Where-Object hard_pass)[0]
    if ($alternate.id -cne $winner.id) { $singleAxisWinnerChanges++ }
}

$wirePenalty = [ordered]@{}
foreach ($axis in $weights.Keys) { $wirePenalty[$axis] = $weights[$axis] }
$wirePenalty.wire_and_state_efficiency = [int]$wirePenalty.wire_and_state_efficiency * 2
$wirePenaltyWinner = @((Rank $wirePenalty) | Where-Object hard_pass)[0]

$result = [ordered]@{
    schema="anvl-protocol-service-model-output/1"
    frozen_cases=$cases.frozen_cases.Count
    frozen_mutations=$holdouts.mutations.Count
    research_sources=$research.counts.sources
    external_primary_or_official=$research.counts.external_primary_or_official
    research_sources_count=$research.counts.research
    contrary_findings=$research.counts.contrary_findings
    hard_constraints=$requirements.Count
    candidates=$rows
    selected=$winner.id
    selected_score=$winner.weighted_score
    single_axis_winner_changes=$singleAxisWinnerChanges
    doubled_wire_penalty_winner=$wirePenaltyWinner.id
    mutation_links_nonempty=@($holdouts.mutations | Where-Object { [string]::IsNullOrWhiteSpace([string]$_.detects) }).Count -eq 0
}

$result | ConvertTo-Json -Compress -Depth 12
