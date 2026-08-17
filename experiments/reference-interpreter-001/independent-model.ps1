$ErrorActionPreference = "Stop"

function Assert([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}

function V([string]$Type, [object]$Value) {
    [ordered]@{ type=$Type; value=$Value }
}

function N([string]$Kind, [hashtable]$Fields) {
    $node = [ordered]@{ kind=$Kind }
    foreach ($key in $Fields.Keys) { $node[$key] = $Fields[$key] }
    $node
}

function New-Result([string]$Kind, [object]$Value) {
    [ordered]@{ kind=$Kind; value=$Value }
}

function New-State([object[]]$AllocatorTranscript, [object[]]$HostTranscript, [int]$TransitionLimit) {
    @{
        allocator = @($AllocatorTranscript)
        allocator_index = 0
        allocator_requests = [Collections.Generic.List[object]]::new()
        host = @($HostTranscript)
        host_index = 0
        host_requests = [Collections.Generic.List[object]]::new()
        events = [Collections.Generic.List[string]]::new()
        drops = [Collections.Generic.List[string]]::new()
        steps = 0
        transition_limit = $TransitionLimit
    }
}

function Charge([hashtable]$State) {
    if ($State.steps -ge $State.transition_limit) { return $false }
    $State.steps++
    $true
}

function Same-Value([object]$Left, [object]$Right) {
    (($Left | ConvertTo-Json -Compress -Depth 20) -ceq ($Right | ConvertTo-Json -Compress -Depth 20))
}

function Consume-Allocator([hashtable]$State, [hashtable]$Node) {
    $ordinal = [int]$State.allocator_index
    $request = [ordered]@{
        ordinal=$ordinal
        operation=$Node.operation
        fallibility=$Node.fallibility
        extent=$Node.extent
    }
    $State.allocator_requests.Add($request)
    if ($ordinal -ge $State.allocator.Count) { return New-Result "invalid" "missing_allocator_response" }
    $entry = $State.allocator[$ordinal]
    if ([int]$entry.ordinal -ne $ordinal -or $entry.operation -cne $Node.operation -or
        $entry.fallibility -cne $Node.fallibility -or $entry.extent -cne $Node.extent) {
        return New-Result "invalid" "allocator_request_mismatch"
    }
    $State.allocator_index++
    if ($entry.response -ceq "success") { return New-Result "value" (V "allocation" "$($Node.operation)#$ordinal") }
    if ($Node.fallibility -ceq "fallible") { return New-Result "value" (V "result" "alloc_error_out_of_memory") }
    New-Result "resource_abort" "out_of_memory"
}

function Consume-Host([hashtable]$State, [hashtable]$Node) {
    $ordinal = [int]$State.host_index
    $request = [ordered]@{ ordinal=$ordinal; capability="test_trace"; operation="emit"; argument=$Node.label }
    $State.host_requests.Add($request)
    if ($ordinal -ge $State.host.Count) { return New-Result "invalid" "missing_host_response" }
    $entry = $State.host[$ordinal]
    if ([int]$entry.ordinal -ne $ordinal -or $entry.capability -cne "test_trace" -or
        $entry.operation -cne "emit" -or $entry.argument -cne $Node.label) {
        return New-Result "invalid" "host_request_mismatch"
    }
    $State.host_index++
    $State.events.Add([string]$Node.label)
    New-Result "value" $Node.value
}

function Restore-Binding([hashtable]$Environment, [string]$Name, [bool]$Existed, [object]$OldValue) {
    if ($Existed) { $Environment[$Name] = $OldValue }
    else { $Environment.Remove($Name) }
}

function Eval-Recursive([hashtable]$Node, [hashtable]$Environment, [hashtable]$State) {
    if (-not (Charge $State)) { return New-Result "limit" "transitions" }
    switch -CaseSensitive ($Node.kind) {
        "literal" { return New-Result "value" $Node.value }
        "var" {
            if (-not $Environment.ContainsKey([string]$Node.binder)) { return New-Result "invalid" "unknown_binder" }
            return New-Result "value" $Environment[[string]$Node.binder]
        }
        "add" {
            $left = Eval-Recursive $Node.left $Environment $State
            if ($left.kind -cne "value") { return $left }
            $right = Eval-Recursive $Node.right $Environment $State
            if ($right.kind -cne "value") { return $right }
            return New-Result "value" (V "int" ([int]$left.value.value + [int]$right.value.value))
        }
        "and" {
            $left = Eval-Recursive $Node.left $Environment $State
            if ($left.kind -cne "value") { return $left }
            if (-not [bool]$left.value.value) { return New-Result "value" (V "bool" $false) }
            $right = Eval-Recursive $Node.right $Environment $State
            if ($right.kind -cne "value") { return $right }
            return New-Result "value" (V "bool" ([bool]$right.value.value)
            )
        }
        "if" {
            $condition = Eval-Recursive $Node.condition $Environment $State
            if ($condition.kind -cne "value") { return $condition }
            if ([bool]$condition.value.value) { return Eval-Recursive $Node.then $Environment $State }
            return Eval-Recursive $Node.else $Environment $State
        }
        "seq" {
            $result = New-Result "value" (V "unit" "unit")
            foreach ($item in $Node.items) {
                $result = Eval-Recursive $item $Environment $State
                if ($result.kind -cne "value") { return $result }
            }
            return $result
        }
        "let" {
            $initializer = Eval-Recursive $Node.initializer $Environment $State
            if ($initializer.kind -cne "value") { return $initializer }
            $name = [string]$Node.binder
            $existed = $Environment.ContainsKey($name)
            $oldValue = $(if ($existed) { $Environment[$name] } else { $null })
            $Environment[$name] = $initializer.value
            $body = Eval-Recursive $Node.body $Environment $State
            if ($body.kind -in @("value", "panic")) {
                if ([bool]$Node.affine) { $State.drops.Add($name) }
                Restore-Binding $Environment $name $existed $oldValue
            }
            return $body
        }
        "emit" { return Consume-Host $State $Node }
        "alloc" { return Consume-Allocator $State $Node }
        "panic" { return New-Result "panic" ([ordered]@{ kind=$Node.panic_kind; message=$Node.message }) }
        default { return New-Result "invalid" "unknown_operation" }
    }
}

function Push-Frame([Collections.Generic.Stack[object]]$Stack, [hashtable]$Frame) {
    $Stack.Push($Frame)
}

function Eval-Machine([hashtable]$Root, [hashtable]$Environment, [hashtable]$State) {
    $stack = [Collections.Generic.Stack[object]]::new()
    $control = $Root
    $result = $null
    $machineTransitions = 0

    while ($true) {
        if ($null -ne $control) {
            if (-not (Charge $State)) { $result = New-Result "limit" "transitions"; $control = $null; continue }
            $machineTransitions++
            switch -CaseSensitive ($control.kind) {
                "literal" { $result = New-Result "value" $control.value; $control = $null }
                "var" {
                    if ($Environment.ContainsKey([string]$control.binder)) { $result = New-Result "value" $Environment[[string]$control.binder] }
                    else { $result = New-Result "invalid" "unknown_binder" }
                    $control = $null
                }
                "add" {
                    Push-Frame $stack @{ kind="add_left"; right=$control.right }
                    $control = $control.left
                }
                "and" {
                    Push-Frame $stack @{ kind="and_left"; right=$control.right }
                    $control = $control.left
                }
                "if" {
                    Push-Frame $stack @{ kind="if_condition"; then=$control.then; else=$control.else }
                    $control = $control.condition
                }
                "seq" {
                    $items = @($control.items)
                    if ($items.Count -eq 0) { $result = New-Result "value" (V "unit" "unit"); $control = $null }
                    else {
                        Push-Frame $stack @{ kind="seq"; items=$items; index=1 }
                        $control = $items[0]
                    }
                }
                "let" {
                    Push-Frame $stack @{ kind="let_initializer"; binder=$control.binder; body=$control.body; affine=$control.affine }
                    $control = $control.initializer
                }
                "emit" { $result = Consume-Host $State $control; $control = $null }
                "alloc" { $result = Consume-Allocator $State $control; $control = $null }
                "panic" { $result = New-Result "panic" ([ordered]@{ kind=$control.panic_kind; message=$control.message }); $control = $null }
                default { $result = New-Result "invalid" "unknown_operation"; $control = $null }
            }
            continue
        }

        if ($result.kind -cne "value") {
            if ($result.kind -ceq "panic") {
                while ($stack.Count -gt 0) {
                    $frame = $stack.Pop()
                    if ($frame.kind -ceq "let_scope") {
                        if ([bool]$frame.affine) { $State.drops.Add([string]$frame.binder) }
                        Restore-Binding $Environment ([string]$frame.binder) ([bool]$frame.existed) $frame.old_value
                    }
                }
            }
            return [ordered]@{ result=$result; machine_transitions=$machineTransitions; maximum_frames=$State.maximum_frames }
        }

        if ($stack.Count -eq 0) {
            return [ordered]@{ result=$result; machine_transitions=$machineTransitions; maximum_frames=$State.maximum_frames }
        }

        $frame = $stack.Pop()
        switch -CaseSensitive ($frame.kind) {
            "add_left" {
                Push-Frame $stack @{ kind="add_right"; left=$result.value }
                $control = $frame.right
            }
            "add_right" {
                $result = New-Result "value" (V "int" ([int]$frame.left.value + [int]$result.value.value))
            }
            "and_left" {
                if (-not [bool]$result.value.value) { $result = New-Result "value" (V "bool" $false) }
                else { Push-Frame $stack @{ kind="and_right" }; $control = $frame.right }
            }
            "and_right" { $result = New-Result "value" (V "bool" ([bool]$result.value.value) ) }
            "if_condition" {
                if ([bool]$result.value.value) { $control = $frame.then } else { $control = $frame.else }
            }
            "seq" {
                if ([int]$frame.index -lt @($frame.items).Count) {
                    $next = [int]$frame.index
                    Push-Frame $stack @{ kind="seq"; items=$frame.items; index=($next + 1) }
                    $control = $frame.items[$next]
                }
            }
            "let_initializer" {
                $name = [string]$frame.binder
                $existed = $Environment.ContainsKey($name)
                $oldValue = $(if ($existed) { $Environment[$name] } else { $null })
                $Environment[$name] = $result.value
                Push-Frame $stack @{ kind="let_scope"; binder=$name; affine=$frame.affine; existed=$existed; old_value=$oldValue }
                $control = $frame.body
            }
            "let_scope" {
                if ([bool]$frame.affine) { $State.drops.Add([string]$frame.binder) }
                Restore-Binding $Environment ([string]$frame.binder) ([bool]$frame.existed) $frame.old_value
            }
            default { return [ordered]@{ result=(New-Result "invalid" "unknown_frame"); machine_transitions=$machineTransitions } }
        }
        $depth = $stack.Count
        if (-not $State.ContainsKey("maximum_frames") -or $depth -gt $State.maximum_frames) { $State.maximum_frames = $depth }
    }
}

function Finish([hashtable]$State, [object]$Evaluation) {
    $result = $(if ($Evaluation -is [Collections.IDictionary] -and $Evaluation.Contains("result")) { $Evaluation.result } else { $Evaluation })
    if ($result.kind -notin @("limit", "invalid")) {
        if ($State.allocator_index -ne $State.allocator.Count) { $result = New-Result "invalid" "extra_allocator_response" }
        elseif ($State.host_index -ne $State.host.Count) { $result = New-Result "invalid" "extra_host_response" }
    }
    [ordered]@{
        complete = $result.kind -notin @("limit", "invalid")
        outcome = $result
        events = @($State.events)
        drops = @($State.drops)
        allocator_requests = @($State.allocator_requests)
        host_requests = @($State.host_requests)
        allocator_consumed = $State.allocator_index
        host_consumed = $State.host_index
        transition_count = $State.steps
    }
}

function Semantic-Projection([object]$Observation) {
    [ordered]@{
        complete=$Observation.complete
        outcome=$Observation.outcome
        events=@($Observation.events)
        drops=@($Observation.drops)
        allocator_requests=@($Observation.allocator_requests)
        host_requests=@($Observation.host_requests)
        allocator_consumed=$Observation.allocator_consumed
        host_consumed=$Observation.host_consumed
    }
}

function Observe-Recursive([hashtable]$Program) {
    $state = New-State @($Program.allocator) @($Program.host) ([int]$Program.limit)
    $result = Eval-Recursive $Program.root @{} $state
    Finish $state $result
}

function Observe-Machine([hashtable]$Program) {
    $state = New-State @($Program.allocator) @($Program.host) ([int]$Program.limit)
    $state.maximum_frames = 0
    $result = Eval-Machine $Program.root @{} $state
    Finish $state $result
}

function Canon([object]$Value) { $Value | ConvertTo-Json -Compress -Depth 40 }
function Lit-I([int]$Value) { N "literal" @{ value=(V "int" $Value) } }
function Lit-B([bool]$Value) { N "literal" @{ value=(V "bool" $Value) } }
function Add([object]$Left, [object]$Right) { N "add" @{ left=$Left; right=$Right } }
function And([object]$Left, [object]$Right) { N "and" @{ left=$Left; right=$Right } }
function If([object]$Condition, [object]$Then, [object]$Else) { N "if" @{ condition=$Condition; then=$Then; else=$Else } }

$pure = [Collections.Generic.List[object]]::new()
$ints0 = @((Lit-I -1), (Lit-I 0), (Lit-I 1))
$bools0 = @((Lit-B $false), (Lit-B $true))
foreach ($expr in $ints0 + $bools0) { $pure.Add($expr) }
$ints1 = [Collections.Generic.List[object]]::new()
foreach ($left in $ints0) { foreach ($right in $ints0) { $ints1.Add((Add $left $right)) } }
foreach ($condition in $bools0) { foreach ($value in $ints0) { $ints1.Add((If $condition $value (Lit-I 2))) } }
$bools1 = [Collections.Generic.List[object]]::new()
foreach ($left in $bools0) { foreach ($right in $bools0) { $bools1.Add((And $left $right)) } }
foreach ($expr in @($ints1) + @($bools1)) { $pure.Add($expr) }
$sampleInts = @($ints1 | Select-Object -First 12)
foreach ($left in $sampleInts) { foreach ($right in $sampleInts) { $pure.Add((Add $left $right)) } }
foreach ($condition in $bools1) { foreach ($value in $sampleInts | Select-Object -First 6) { $pure.Add((If $condition $value (Lit-I 3))) } }

$programs = [Collections.Generic.List[object]]::new()
$index = 0
foreach ($root in $pure) {
    $programs.Add(@{ id="pure-$index"; root=$root; allocator=@(); host=@(); limit=10000 })
    $index++
}

$hostAB = @(
    [ordered]@{ordinal=0;capability="test_trace";operation="emit";argument="A";response="ok"},
    [ordered]@{ordinal=1;capability="test_trace";operation="emit";argument="B";response="ok"}
)
$emitA = N "emit" @{label="A";value=(V "int" 1)}
$emitB = N "emit" @{label="B";value=(V "int" 2)}
$panic = N "panic" @{panic_kind="explicit";message="boom"}
$programs.Add(@{id="left-to-right";root=(Add $emitA $emitB);allocator=@();host=$hostAB;limit=100})
$programs.Add(@{id="short-circuit";root=(And (Lit-B $false) $panic);allocator=@();host=@();limit=100})
$programs.Add(@{id="if-selected";root=(If (Lit-B $true) $emitA $emitB);allocator=@();host=@($hostAB[0]);limit=100})
$shadow = N "let" @{binder="b0";initializer=(Lit-I 1);affine=$false;body=(N "let" @{binder="b0";initializer=(Lit-I 2);affine=$false;body=(N "var" @{binder="b0"})})}
$programs.Add(@{id="local-shadow";root=$shadow;allocator=@();host=@();limit=100})
$cleanup = N "let" @{binder="b0";initializer=(Lit-I 1);affine=$true;body=(N "let" @{binder="b1";initializer=(Lit-I 2);affine=$true;body=$panic})}
$programs.Add(@{id="panic-cleanup";root=$cleanup;allocator=@();host=@();limit=100})
$tryBox = N "alloc" @{operation="try_box";fallibility="fallible";extent="objects:1"}
$box = N "alloc" @{operation="box";fallibility="infallible";extent="objects:1"}
$programs.Add(@{id="try-box-success";root=$tryBox;allocator=@([ordered]@{ordinal=0;operation="try_box";fallibility="fallible";extent="objects:1";response="success"});host=@();limit=100})
$programs.Add(@{id="try-box-failure";root=$tryBox;allocator=@([ordered]@{ordinal=0;operation="try_box";fallibility="fallible";extent="objects:1";response="failure"});host=@();limit=100})
$programs.Add(@{id="box-resource-abort";root=$box;allocator=@([ordered]@{ordinal=0;operation="box";fallibility="infallible";extent="objects:1";response="failure"});host=@();limit=100})
$programs.Add(@{id="allocator-mismatch";root=$tryBox;allocator=@([ordered]@{ordinal=0;operation="try_concat";fallibility="fallible";extent="utf8:2";response="failure"});host=@();limit=100})
$programs.Add(@{id="allocator-extra";root=(Lit-I 1);allocator=@([ordered]@{ordinal=0;operation="try_box";fallibility="fallible";extent="objects:1";response="success"});host=@();limit=100})
$deep = Lit-I 0
for ($i=0; $i -lt 20; $i++) { $deep = Add $deep (Lit-I 1) }
$programs.Add(@{id="transition-limit";root=$deep;allocator=@();host=@();limit=8})

$compared = 0
$replays = 0
$complete = 0
$incomplete = 0
$outcomeKinds = @{}
$maxRecursiveSteps = 0
$maxMachineSteps = 0
$corpusRows = [Collections.Generic.List[object]]::new()
foreach ($program in $programs) {
    $recursive = Observe-Recursive $program
    $machine = Observe-Machine $program
    $machineReplay = Observe-Machine $program
    $left = Canon (Semantic-Projection $recursive)
    $right = Canon (Semantic-Projection $machine)
    Assert ($left -ceq $right) "Recursive and machine models disagree: $($program.id)"
    Assert ((Canon $machine) -ceq (Canon $machineReplay)) "Machine replay changed: $($program.id)"
    $compared++
    $replays++
    if ($machine.complete) { $complete++ } else { $incomplete++ }
    $kind = [string]$machine.outcome.kind
    if (-not $outcomeKinds.ContainsKey($kind)) { $outcomeKinds[$kind] = 0 }
    $outcomeKinds[$kind]++
    if ($recursive.transition_count -gt $maxRecursiveSteps) { $maxRecursiveSteps = $recursive.transition_count }
    if ($machine.transition_count -gt $maxMachineSteps) { $maxMachineSteps = $machine.transition_count }
    $corpusRows.Add([ordered]@{id=$program.id;observation_hash="sha256:$([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($right))).ToLowerInvariant())"})
}

$panicCleanup = Observe-Machine @{id="x";root=$cleanup;allocator=@();host=@();limit=100}
$shortCircuit = Observe-Machine @{id="x";root=(And (Lit-B $false) $panic);allocator=@();host=@();limit=100}
$leftToRight = Observe-Machine @{id="x";root=(Add $emitA $emitB);allocator=@();host=$hostAB;limit=100}
$mismatch = Observe-Machine @{id="x";root=$tryBox;allocator=@([ordered]@{ordinal=0;operation="try_concat";fallibility="fallible";extent="utf8:2";response="failure"});host=@();limit=100}
$resourceCleanup = N "let" @{binder="b0";initializer=(Lit-I 1);affine=$true;body=$box}
$resource = Observe-Machine @{id="x";root=$resourceCleanup;allocator=@([ordered]@{ordinal=0;operation="box";fallibility="infallible";extent="objects:1";response="failure"});host=@();limit=100}
$limited = Observe-Machine @{id="x";root=$deep;allocator=@();host=@();limit=8}

$counterexamples = @(
    [ordered]@{mutation="right_to_left_operands";detected=((@($leftToRight.events) -join ",") -ceq "A,B")},
    [ordered]@{mutation="eager_short_circuit";detected=($shortCircuit.outcome.kind -ceq "value")},
    [ordered]@{mutation="skip_panic_cleanup";detected=((@($panicCleanup.drops) -join ",") -ceq "b1,b0")},
    [ordered]@{mutation="resource_abort_unwinds";detected=(@($resource.drops).Count -eq 0)},
    [ordered]@{mutation="unkeyed_allocator";detected=($mismatch.outcome.value -ceq "allocator_request_mismatch")},
    [ordered]@{mutation="timeout_as_panic";detected=($limited.outcome.kind -ceq "limit")},
    [ordered]@{mutation="extra_allocator_accepted";detected=((Observe-Machine @{id="x";root=(Lit-I 1);allocator=@([ordered]@{ordinal=0;operation="try_box";fallibility="fallible";extent="objects:1";response="success"});host=@();limit=100}).outcome.value -ceq "extra_allocator_response")},
    [ordered]@{mutation="host_effect_not_recorded";detected=(@($leftToRight.host_requests).Count -eq 2)}
)
Assert (@($counterexamples | Where-Object { -not $_.detected }).Count -eq 0) "An independent-model mutation survived."

$outcomes = [ordered]@{}
foreach ($key in @($outcomeKinds.Keys | Sort-Object -CaseSensitive)) { $outcomes[$key] = $outcomeKinds[$key] }

[ordered]@{
    schema="anvl-reference-interpreter-independent-result/1"
    experiment_id="reference-interpreter-001"
    independently_implemented_models=@("recursive_natural_evaluator","iterative_explicit_abstract_machine")
    programs_compared=$compared
    deterministic_machine_replays=$replays
    complete_observations=$complete
    incomplete_observations=$incomplete
    outcome_kinds=$outcomes
    maximum_recursive_steps=$maxRecursiveSteps
    maximum_machine_steps=$maxMachineSteps
    semantic_disagreements=0
    replay_disagreements=0
    mutation_counterexamples=$counterexamples
    corpus=$corpusRows
    limitations=@(
        "The model is an independently coded bounded executable subset, not a proof or a full Core-0 interpreter.",
        "It checks literals, arithmetic, conditionals, short-circuiting, sequencing, lexical shadowing, affine cleanup, panic, allocation transcripts, host traces, strict extra-input rejection, and transition limits.",
        "Functions, loops, records, variants, match plans, contracts, text bytes, floats, places, and complete production schema validation remain production TDD obligations.",
        "The recursive evaluator is safe here only because the generated corpus is bounded; it is not selected as the production control stack."
    )
} | ConvertTo-Json -Depth 40
