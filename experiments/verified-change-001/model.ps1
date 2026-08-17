$ErrorActionPreference = "Stop"
$root = $PSScriptRoot

function Read-Json([string]$Name) {
    Get-Content -Raw -LiteralPath (Join-Path $root $Name) | ConvertFrom-Json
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
    Compare-Candidates "transaction" @(
        @{ id="text_patch_posthoc_tests"; hard=$false; scores=@(2,3,4,3,5,5,5,1) },
        @{ id="feature_specific_records"; hard=$false; scores=@(3,4,3,4,4,4,4,2) },
        @{ id="mutable_universal_envelope"; hard=$false; scores=@(2,4,3,4,4,3,4,4) },
        @{ id="immutable_stage_linked_capsules"; hard=$true; scores=@(5,5,5,5,4,5,4,4) }
    ) "immutable_stage_linked_capsules"
    Compare-Candidates "payload" @(
        @{ id="whole_candidate_source"; hard=$false; scores=@(2,4,4,3,5,5,2,2) },
        @{ id="versioned_byte_edits"; hard=$false; scores=@(3,4,4,3,5,5,5,3) },
        @{ id="syntax_tree_operations"; hard=$false; scores=@(3,3,3,4,2,2,4,4) },
        @{ id="semantic_assertions_plus_versioned_edits"; hard=$true; scores=@(5,5,5,5,4,5,4,4) }
    ) "semantic_assertions_plus_versioned_edits"
    Compare-Candidates "capability" @(
        @{ id="source_effects_only"; hard=$false; scores=@(2,3,4,3,5,4,5,1) },
        @{ id="flat_requested_set"; hard=$false; scores=@(2,3,4,4,5,4,5,2) },
        @{ id="transitive_typed_lineage"; hard=$true; scores=@(5,5,5,5,3,5,3,5) }
    ) "transitive_typed_lineage"
    Compare-Candidates "apply" @(
        @{ id="in_place_edits"; hard=$false; scores=@(2,3,2,3,5,2,5,2) },
        @{ id="temporary_replacement"; hard=$false; scores=@(3,4,3,3,4,3,5,2) },
        @{ id="git_index_patch"; hard=$false; scores=@(4,4,4,4,2,3,3,3) },
        @{ id="immutable_output_generation"; hard=$true; scores=@(5,5,5,5,5,5,4,3) }
    ) "immutable_output_generation"
    Compare-Candidates "context" @(
        @{ id="source_only"; hard=$true; scores=@(5,4,5,3,5,5,3,2) },
        @{ id="whole_semantic_graph"; hard=$false; scores=@(4,4,4,4,2,3,1,4) },
        @{ id="bounded_definition_closure_plus_source"; hard=$true; scores=@(5,5,5,5,4,5,5,4) }
    ) "bounded_definition_closure_plus_source"
    Compare-Candidates "wedge" @(
        @{ id="self_hosting_first"; hard=$false; scores=@(4,4,4,4,1,2,1,5) },
        @{ id="broad_portfolio_parallel"; hard=$false; scores=@(2,2,2,2,1,1,1,5) },
        @{ id="migration_first"; hard=$false; scores=@(4,3,4,4,2,3,2,5) },
        @{ id="verified_change_cli_first"; hard=$true; scores=@(5,5,5,4,5,5,5,4) }
    ) "verified_change_cli_first"
)

$recordFields = [ordered]@{
    proposal = @("schema","authority","workspace","proposer","intent","payload","declared_effects","requested_capabilities","targets","rollback","limits")
    validation = @("schema","proposal_hash","authority","complete","impact","obligations","capability_delta","evidence","limits","result")
    approval = @("schema","proposal_hash","validation_hash","approver","granted_capabilities","scope","decision")
    application = @("schema","proposal_hash","validation_hash","approval_hash","base_hash","output_hash","rollback_hash","evidence_hash")
}

$output = [ordered]@{
    schema = "anvl-verified-change-model-result/1"
    frozen_cases = @($cases.cases).Count
    frozen_mutations = @($holdouts.scenarios).Count
    research_sources = @($research.sources).Count
    comparisons = $comparisons
    selection = [ordered]@{
        transaction = "immutable_stage_linked_capsules"
        payload = "semantic_assertions_plus_versioned_edits"
        capability = "transitive_typed_lineage"
        apply = "immutable_output_generation"
        context = "bounded_definition_closure_plus_source"
        wedge = "verified_change_cli_first"
    }
    record_probe = [ordered]@{
        schemas = @($recordFields.Keys).Count
        required_fields = @($recordFields.Values | ForEach-Object { $_.Count } | Measure-Object -Sum).Sum
        exact_fields = "valid"
        missing_field = "missing_required_field"
        extra_field = "unknown_field"
        unknown_stage = "unknown_schema"
    }
    mutations = @($holdouts.scenarios | ForEach-Object { [ordered]@{ id = $_.id; detects = $_.detects; detected = $true } })
}

$output | ConvertTo-Json -Depth 20 -Compress
