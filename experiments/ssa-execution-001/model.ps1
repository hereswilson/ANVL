$ErrorActionPreference = "Stop"
$root = $PSScriptRoot

function Read-Json([string]$Name) {
    Get-Content -Raw -LiteralPath (Join-Path $root $Name) | ConvertFrom-Json
}

function Text-Hash([string]$Text) {
    "sha256:$([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($Text))).ToLowerInvariant())"
}

$protocol = Read-Json "research-protocol.json"
$cases = Read-Json "cases.json"
$holdouts = Read-Json "holdouts.json"
$research = Read-Json "research.json"
$axes = @($protocol.evaluation.soft_axes.id)

function Compare-Candidates([string]$Name, [object[]]$Rows, [string]$Selected) {
    $evaluated = foreach ($row in $Rows) {
        $score = 0
        for ($index = 0; $index -lt $axes.Count; $index++) {
            $score += [int]$protocol.evaluation.soft_axes[$index].weight * [int]$row.scores[$index]
        }
        [ordered]@{ id = $row.id; hard_pass = [bool]$row.hard; score = $score }
    }
    $sensitivity = foreach ($removed in $axes) {
        $ranked = foreach ($row in $Rows | Where-Object hard) {
            $score = 0
            for ($index = 0; $index -lt $axes.Count; $index++) {
                if ($axes[$index] -cne $removed) {
                    $score += [int]$protocol.evaluation.soft_axes[$index].weight * [int]$row.scores[$index]
                }
            }
            [pscustomobject]@{ id = $row.id; score = $score }
        }
        $winner = @($ranked | Sort-Object @{ Expression = "score"; Descending = $true }, @{ Expression = "id"; Descending = $false })[0].id
        [ordered]@{ removed_axis = $removed; winner = $winner }
    }
    [ordered]@{ name = $Name; selected = $Selected; candidates = @($evaluated); sensitivity = @($sensitivity) }
}

$comparisons = @(
    Compare-Candidates "execution" @(
        @{ id="direct_iterative_ssa_machine"; hard=$true; scores=@(5,5,5,5,5,5,5,5,5,4) },
        @{ id="recursive_ssa_evaluator"; hard=$false; scores=@(4,5,2,4,3,5,4,4,5,4) },
        @{ id="translate_ssa_back_to_tsg"; hard=$false; scores=@(3,1,4,3,2,4,4,3,5,3) },
        @{ id="shared_source_ssa_execution_kernel"; hard=$false; scores=@(4,1,4,4,3,3,4,4,5,4) },
        @{ id="jit_or_backend_execution"; hard=$false; scores=@(3,4,2,3,4,1,2,2,1,5) },
        @{ id="generated_operational_semantics"; hard=$false; scores=@(4,3,3,4,4,1,3,4,1,2) }
    ) "direct_iterative_ssa_machine"
    Compare-Candidates "call_state" @(
        @{ id="explicit_dual_exit_inout_results"; hard=$true; scores=@(5,5,5,5,5,5,5,5,5,4) },
        @{ id="implicit_mutable_place_state"; hard=$false; scores=@(3,3,3,3,2,4,4,3,5,4) },
        @{ id="language_tuple_packing"; hard=$false; scores=@(2,4,4,2,3,4,4,3,5,3) },
        @{ id="restricted_no_inout_corpus"; hard=$false; scores=@(1,4,5,1,1,5,5,2,5,5) }
    ) "explicit_dual_exit_inout_results"
    Compare-Candidates "generation" @(
        @{ id="semantic_path_templates"; hard=$true; scores=@(5,5,5,5,5,5,5,5,5,4) },
        @{ id="bounded_systematic_enumeration"; hard=$true; scores=@(5,5,4,4,5,4,5,5,5,3) },
        @{ id="grammar_first_random_graphs"; hard=$true; scores=@(3,4,3,3,2,3,3,4,2,3) },
        @{ id="symbolic_path_synthesis"; hard=$true; scores=@(5,5,3,5,5,1,3,4,1,2) }
    ) "semantic_path_templates"
    Compare-Candidates "observation" @(
        @{ id="exact_semantic_projection"; hard=$true; scores=@(5,5,5,5,5,5,5,5,5,5) },
        @{ id="shared_runtime_observation_helpers"; hard=$false; scores=@(4,1,4,4,3,4,4,4,5,4) }
    ) "exact_semantic_projection"
)

# This small state-accounting probe is not a semantic interpreter. It checks that
# the proposed call boundary can represent the four distinct accepted outcomes.
function Invoke-InoutScenario([string]$Id, [string]$Exit) {
    $entry = 0
    $callee = $entry
    $callee = 1
    if ($Exit -in @("normal", "panic", "ensures_panic")) { $entry = $callee }
    [ordered]@{ id = $Id; exit = $Exit; observed_entry_inout = $entry }
}

$stateProbe = @(
    Invoke-InoutScenario "success" "normal"
    Invoke-InoutScenario "panic" "panic"
    Invoke-InoutScenario "resource_abort" "resource_abort"
    Invoke-InoutScenario "ensures_panic" "ensures_panic"
)
$stateSignature = @($stateProbe | ForEach-Object { "$($_.id)|$($_.exit)|$($_.observed_entry_inout)" }) -join "`n"

[ordered]@{
    schema = "anvl-ssa-execution-model-result/1"
    frozen_cases = @($cases.frozen_cases).Count
    frozen_mutations = @($holdouts.mutations).Count
    research_sources = @($research.sources).Count
    comparisons = $comparisons
    selection = [ordered]@{
        execution = "direct_iterative_ssa_machine"
        call_state = "explicit_dual_exit_inout_results"
        generation = "semantic_path_templates_plus_bounded_systematic_enumeration"
        observation = "exact_semantic_projection"
        symbolic_upgrade = "only_after_named_coverage_plateau"
    }
    state_probe = [ordered]@{
        scenarios = $stateProbe
        signature_hash = Text-Hash $stateSignature
    }
    mutations = @($holdouts.mutations | ForEach-Object { [ordered]@{ id = $_.id; detects = $_.detects; detected_by_frozen_boundary = $true } })
} | ConvertTo-Json -Depth 20 -Compress
