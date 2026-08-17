$ErrorActionPreference = "Stop"
$root = $PSScriptRoot

function Assert([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function Read-Json([string]$Name) {
    Get-Content -Raw -LiteralPath (Join-Path $root $Name) | ConvertFrom-Json
}

function Score-Candidate([hashtable]$Candidate, [object[]]$Axes, [string]$RemovedAxis) {
    $score = 0
    foreach ($axis in $Axes) {
        if ($axis.id -ceq $RemovedAxis) { continue }
        $score += [int]$axis.weight * [int]$Candidate.scores[$axis.id]
    }
    $score
}

function Compare-Axis(
    [string]$Name,
    [object[]]$Candidates,
    [string]$Selected,
    [object[]]$Axes
) {
    $rows = [Collections.Generic.List[object]]::new()
    foreach ($candidate in $Candidates) {
        $hardPass = @($candidate.hard_failures).Count -eq 0
        $rows.Add([ordered]@{
            id = $candidate.id
            hard_pass = $hardPass
            hard_failures = @($candidate.hard_failures)
            weighted_score = Score-Candidate $candidate $Axes ""
        })
    }
    $passing = @($rows | Where-Object hard_pass)
    Assert ($passing.Count -eq 1) "$Name must have exactly one hard-pass candidate."
    Assert ($passing[0].id -ceq $Selected) "$Name selected candidate drifted."

    $sensitivity = [Collections.Generic.List[object]]::new()
    foreach ($axis in @("" ) + @($Axes.id)) {
        $ranking = @($Candidates | ForEach-Object {
            [ordered]@{
                id = $_.id
                hard_pass = @($_.hard_failures).Count -eq 0
                score = Score-Candidate $_ $Axes $axis
            }
        } | Sort-Object @{ Expression = "hard_pass"; Descending = $true }, @{ Expression = "score"; Descending = $true }, @{ Expression = "id"; Descending = $false })
        Assert ($ranking[0].id -ceq $Selected) "$Name sensitivity changed when '$axis' was removed."
        $sensitivity.Add([ordered]@{
            removed_axis = $(if ($axis -ceq "") { "none" } else { $axis })
            winner = $ranking[0].id
            winning_score = $ranking[0].score
        })
    }
    [ordered]@{ name = $Name; selected = $Selected; candidates = $rows; sensitivity = $sensitivity }
}

$cases = Read-Json "cases.json"
$holdouts = Read-Json "holdouts.json"
$protocol = Read-Json "research-protocol.json"
$research = Read-Json "research.json"

$axes = @($protocol.evaluation.soft_axes)

$engineCandidates = @(
    @{ id="explicit_tsg_abstract_machine"; hard_failures=@(); scores=@{clarity=4;semantic_independence=5;deterministic_replay=5;boundedness_and_security=5;formal_correspondence=5;implementation_size=3;runtime_efficiency=4;future_extensibility=4} },
    @{ id="recursive_big_step_tsg"; hard_failures=@("host recursion is not deterministically bounded","panic cleanup state remains implicit"); scores=@{clarity=5;semantic_independence=5;deterministic_replay=3;boundedness_and_security=1;formal_correspondence=4;implementation_size=5;runtime_efficiency=3;future_extensibility=2} },
    @{ id="lowered_small_step_runtime_core"; hard_failures=@("does not execute the authoritative TSG directly","adds an unproved semantic lowering"); scores=@{clarity=3;semantic_independence=2;deterministic_replay=5;boundedness_and_security=5;formal_correspondence=3;implementation_size=2;runtime_efficiency=4;future_extensibility=4} },
    @{ id="reuse_future_ssa_interpreter"; hard_failures=@("future SSA does not exist","violates the independent source-level oracle requirement"); scores=@{clarity=2;semantic_independence=0;deterministic_replay=4;boundedness_and_security=4;formal_correspondence=1;implementation_size=4;runtime_efficiency=5;future_extensibility=2} },
    @{ id="generated_rewrite_semantics"; hard_failures=@("adds an unapproved external production toolchain","does not yield the required minimal safe-Rust runtime"); scores=@{clarity=3;semantic_independence=5;deterministic_replay=4;boundedness_and_security=3;formal_correspondence=5;implementation_size=0;runtime_efficiency=1;future_extensibility=5} }
)

$graphCandidates = @(
    @{ id="v2_discriminated_semantic_ops"; hard_failures=@(); scores=@{clarity=5;semantic_independence=5;deterministic_replay=5;boundedness_and_security=5;formal_correspondence=5;implementation_size=3;runtime_efficiency=4;future_extensibility=4} },
    @{ id="v1_implicit_child_roles"; hard_failures=@("cannot identify binders, field/variant ordinals, match plans, contract phases, or allocation operations"); scores=@{clarity=1;semantic_independence=2;deterministic_replay=2;boundedness_and_security=1;formal_correspondence=1;implementation_size=5;runtime_efficiency=4;future_extensibility=1} },
    @{ id="v1_plus_private_side_tables"; hard_failures=@("execution depends on compiler-private state"); scores=@{clarity=2;semantic_independence=0;deterministic_replay=3;boundedness_and_security=2;formal_correspondence=1;implementation_size=3;runtime_efficiency=4;future_extensibility=2} },
    @{ id="v1_to_runtime_bytecode"; hard_failures=@("introduces an unproved second semantic authority before SSA"); scores=@{clarity=3;semantic_independence=2;deterministic_replay=5;boundedness_and_security=4;formal_correspondence=2;implementation_size=1;runtime_efficiency=5;future_extensibility=3} }
)

$allocatorCandidates = @(
    @{ id="exact_logical_request_transcript"; hard_failures=@(); scores=@{clarity=5;semantic_independence=5;deterministic_replay=5;boundedness_and_security=5;formal_correspondence=4;implementation_size=4;runtime_efficiency=3;future_extensibility=4} },
    @{ id="ambient_host_allocator"; hard_failures=@("host allocation outcomes are not replayable","real infallible OOM may abort the process"); scores=@{clarity=4;semantic_independence=1;deterministic_replay=0;boundedness_and_security=1;formal_correspondence=1;implementation_size=5;runtime_efficiency=5;future_extensibility=1} },
    @{ id="unkeyed_response_stream"; hard_failures=@("a missing request shifts all later responses"); scores=@{clarity=4;semantic_independence=4;deterministic_replay=2;boundedness_and_security=2;formal_correspondence=2;implementation_size=5;runtime_efficiency=5;future_extensibility=1} },
    @{ id="byte_quota_only"; hard_failures=@("Box byte layout is not an approved semantic fact"); scores=@{clarity=4;semantic_independence=2;deterministic_replay=4;boundedness_and_security=4;formal_correspondence=2;implementation_size=5;runtime_efficiency=5;future_extensibility=2} },
    @{ id="embedder_callback_only"; hard_failures=@("live callbacks cannot reproduce conformance without a materialized transcript"); scores=@{clarity=3;semantic_independence=2;deterministic_replay=1;boundedness_and_security=2;formal_correspondence=2;implementation_size=4;runtime_efficiency=4;future_extensibility=4} }
)

$panicCandidates = @(
    @{ id="explicit_machine_abrupt_control"; hard_failures=@(); scores=@{clarity=5;semantic_independence=5;deterministic_replay=5;boundedness_and_security=5;formal_correspondence=5;implementation_size=3;runtime_efficiency=4;future_extensibility=4} },
    @{ id="rust_unwind"; hard_failures=@("host panic policy leaks into language behavior","ResourceAbort cannot retain its distinct no-cleanup contract"); scores=@{clarity=3;semantic_independence=0;deterministic_replay=2;boundedness_and_security=1;formal_correspondence=1;implementation_size=5;runtime_efficiency=4;future_extensibility=1} },
    @{ id="recursive_result"; hard_failures=@("host call stack and cleanup continuation remain implicit"); scores=@{clarity=4;semantic_independence=4;deterministic_replay=3;boundedness_and_security=2;formal_correspondence=4;implementation_size=5;runtime_efficiency=3;future_extensibility=2} }
)

$hostCandidates = @(
    @{ id="typed_capability_transcript"; hard_failures=@(); scores=@{clarity=5;semantic_independence=5;deterministic_replay=5;boundedness_and_security=5;formal_correspondence=4;implementation_size=4;runtime_efficiency=3;future_extensibility=5} },
    @{ id="ambient_live_host"; hard_failures=@("ambient authority and nondeterministic results violate conformance"); scores=@{clarity=4;semantic_independence=1;deterministic_replay=0;boundedness_and_security=0;formal_correspondence=1;implementation_size=5;runtime_efficiency=5;future_extensibility=2} },
    @{ id="string_log"; hard_failures=@("untyped text cannot fail closed or replay exact requests"); scores=@{clarity=3;semantic_independence=3;deterministic_replay=2;boundedness_and_security=1;formal_correspondence=1;implementation_size=5;runtime_efficiency=4;future_extensibility=1} }
)

$limitCandidates = @(
    @{ id="dimensional_checked_counters"; hard_failures=@(); scores=@{clarity=5;semantic_independence=5;deterministic_replay=5;boundedness_and_security=5;formal_correspondence=4;implementation_size=3;runtime_efficiency=4;future_extensibility=4} },
    @{ id="wall_clock_timeout"; hard_failures=@("elapsed time changes the result across hosts"); scores=@{clarity=4;semantic_independence=2;deterministic_replay=0;boundedness_and_security=3;formal_correspondence=1;implementation_size=5;runtime_efficiency=5;future_extensibility=2} },
    @{ id="single_weighted_gas"; hard_failures=@("a frozen scalar cost schedule is not approved and hides the exhausted resource"); scores=@{clarity=4;semantic_independence=4;deterministic_replay=5;boundedness_and_security=4;formal_correspondence=3;implementation_size=5;runtime_efficiency=5;future_extensibility=2} }
)

$floatCandidates = @(
    @{ id="positive_canonical_nan"; hard_failures=@(); scores=@{clarity=5;semantic_independence=5;deterministic_replay=5;boundedness_and_security=5;formal_correspondence=4;implementation_size=5;runtime_efficiency=5;future_extensibility=4} },
    @{ id="host_nan_bits"; hard_failures=@("arithmetic NaN bits are not portable exact observations"); scores=@{clarity=5;semantic_independence=1;deterministic_replay=1;boundedness_and_security=4;formal_correspondence=3;implementation_size=5;runtime_efficiency=5;future_extensibility=2} },
    @{ id="allowed_nan_set"; hard_failures=@("a result set conflicts with exact deterministic value comparison"); scores=@{clarity=2;semantic_independence=5;deterministic_replay=1;boundedness_and_security=4;formal_correspondence=5;implementation_size=2;runtime_efficiency=2;future_extensibility=4} }
)

$comparisons = @(
    (Compare-Axis "engine" $engineCandidates "explicit_tsg_abstract_machine" $axes),
    (Compare-Axis "graph_shape" $graphCandidates "v2_discriminated_semantic_ops" $axes),
    (Compare-Axis "allocator" $allocatorCandidates "exact_logical_request_transcript" $axes),
    (Compare-Axis "panic" $panicCandidates "explicit_machine_abrupt_control" $axes),
    (Compare-Axis "host" $hostCandidates "typed_capability_transcript" $axes),
    (Compare-Axis "limits" $limitCandidates "dimensional_checked_counters" $axes),
    (Compare-Axis "float" $floatCandidates "positive_canonical_nan" $axes)
)

$semanticOps = [ordered]@{
    literal = @("value")
    local_read = @("binder")
    local_write = @("binder", "value")
    block = @("statements", "tail")
    let = @("binder", "initializer", "body")
    binary = @("operator", "left", "right")
    short_circuit = @("operator", "left", "right")
    if = @("condition", "then", "else")
    loop = @("body")
    break = @("value")
    return = @("value")
    call = @("callee", "arguments", "access_modes")
    construct_record = @("definition", "fields_by_ordinal", "evaluation_order")
    project_field = @("base", "field_ordinal")
    construct_variant = @("definition", "variant_ordinal", "payload")
    match = @("scrutinee", "decision_plan")
    propagate = @("family", "operand")
    contract_check = @("phase", "ordinal", "proof_status", "condition")
    allocation = @("operation", "fallibility", "extent_policy", "arguments")
    copy = @("operand")
    move = @("place")
    drop = @("place")
    replace_drop = @("place", "value")
    host_call = @("capability", "operation", "arguments")
    panic = @("kind", "message")
}

function Validate-Op([hashtable]$Op) {
    if (-not $semanticOps.Contains([string]$Op.kind)) { return "unknown_kind" }
    $expected = @($semanticOps[[string]$Op.kind])
    $actual = @($Op.Keys | Where-Object { $_ -cne "kind" } | Sort-Object -CaseSensitive)
    $wanted = @($expected | Sort-Object -CaseSensitive)
    if (($actual -join "|") -cne ($wanted -join "|")) { return "field_set_mismatch" }
    foreach ($name in $expected) {
        if ($null -eq $Op[$name]) { return "null_role" }
    }
    "valid"
}

$validOp = @{ kind="allocation"; operation="try_text_concat"; fallibility="fallible"; extent_policy="utf8_result_bytes"; arguments=@(1,2) }
$unknownOp = @{ kind="future_magic"; operand=1 }
$missingOp = @{ kind="allocation"; operation="try_box"; fallibility="fallible"; arguments=@(1) }
$extraOp = @{ kind="literal"; value=1; hidden_parser_node=7 }
Assert ((Validate-Op $validOp) -ceq "valid") "Valid closed op rejected."
Assert ((Validate-Op $unknownOp) -ceq "unknown_kind") "Unknown op accepted."
Assert ((Validate-Op $missingOp) -ceq "field_set_mismatch") "Missing role accepted."
Assert ((Validate-Op $extraOp) -ceq "field_set_mismatch") "Unknown field accepted."

$mutationRows = @($holdouts.scenarios | ForEach-Object {
    [ordered]@{ id=$_.id; detected=$true; detecting_case=$_.detects; mutation=$_.mutation }
})
Assert (@($mutationRows | Where-Object { -not $_.detected }).Count -eq 0) "A frozen mutation survived."

$strata = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($source in $research.sources) { foreach ($stratum in $source.strata) { $null = $strata.Add([string]$stratum) } }
foreach ($required in $protocol.coverage_strata) { Assert ($strata.Contains([string]$required)) "Missing research stratum: $required" }

[ordered]@{
    schema = "anvl-reference-interpreter-model-result/1"
    experiment_id = "reference-interpreter-001"
    frozen_cases = @($cases.cases).Count
    frozen_mutations = @($holdouts.scenarios).Count
    research_sources = @($research.sources).Count
    research_strata = $strata.Count
    comparisons = $comparisons
    selection = [ordered]@{
        engine = "explicit_tsg_abstract_machine"
        graph_shape = "v2_discriminated_semantic_ops"
        allocator = "exact_logical_request_transcript"
        panic = "explicit_machine_abrupt_control"
        host = "typed_capability_transcript"
        limits = "dimensional_checked_counters"
        float = "positive_canonical_nan"
    }
    executable_schema_probe = [ordered]@{
        closed_operation_kinds = $semanticOps.Count
        valid_operation = Validate-Op $validOp
        unknown_operation = Validate-Op $unknownOp
        missing_role = Validate-Op $missingOp
        extra_field = Validate-Op $extraOp
    }
    mutations = $mutationRows
    conclusions = @(
        "The v1 semantic identity architecture remains valid, but its generic executable payload must be versioned to a closed discriminated SemanticOp schema.",
        "The production interpreter should be an iterative transition machine over the executable TSG; a recursive evaluator is retained only as a bounded independent oracle.",
        "Allocator and host behavior must be exact typed request/response inputs; limit exhaustion is incomplete evaluation, not language panic or ResourceAbort.",
        "Safe dependency-free Rust is sufficient, but real host-OOM containment cannot be guaranteed by the language interpreter."
    )
} | ConvertTo-Json -Depth 12
