param([string]$Mutant = "")

$ErrorActionPreference = "Stop"
$corpus = Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot "probe-cases.json") | ConvertFrom-Json
$knownMutants = @($corpus.probe_mutations.id)
if ($Mutant -and $Mutant -notin $knownMutants) { throw "Unknown mutant: $Mutant" }

function Raise([string]$kind, [string]$detail) {
    throw [InvalidOperationException]::new("ANVL|$kind|$detail")
}

function Value([string]$type, [object]$payload) {
    [ordered]@{ type = $type; value = $payload }
}

function Value-Text([object]$value) {
    if ($value.type -ceq "unit") { return "unit" }
    if ($value.type -ceq "bool") { return "bool:$(([string]$value.value).ToLowerInvariant())" }
    "$($value.type):$($value.value)"
}

function Step([hashtable]$state) {
    if ($state.transitions -ge [int]$state.case.transition_limit) {
        if ($state.mutant -ceq "Q06-limit-as-panic") { Raise "panic" "Explicit:transition-limit" }
        Raise "limit" "Transitions"
    }
    $state.transitions++
}

function Binary([object]$node, [object]$left, [object]$right, [hashtable]$state) {
    if ($left.type -cne $node.type -or $right.type -cne $node.type) { Raise "invalid" "TypeMismatch" }
    if ($node.operator -ceq "less") { return Value "bool" ([long]$left.value -lt [long]$right.value) }
    $result = switch ($node.operator) {
        "add" { [long]$left.value + [long]$right.value }
        "subtract" { [long]$left.value - [long]$right.value }
        "multiply" { [long]$left.value * [long]$right.value }
        default { Raise "invalid" "UnknownOperator" }
    }
    $signed = ([string]$node.type).StartsWith("i", [StringComparison]::Ordinal)
    $bits = [int]([string]$node.type).Substring(1)
    $minimum = if ($signed) { -[math]::Pow(2, $bits - 1) } else { 0 }
    $maximum = if ($signed) { [math]::Pow(2, $bits - 1) - 1 } else { [math]::Pow(2, $bits) - 1 }
    if ($result -lt $minimum -or $result -gt $maximum) {
        if ($state.mutant -cne "Q01-wrap-integers") { Raise "panic" "Overflow" }
        $modulus = [long][math]::Pow(2, $bits)
        $result = (($result % $modulus) + $modulus) % $modulus
        if ($signed -and $result -ge [math]::Pow(2, $bits - 1)) { $result -= $modulus }
    }
    Value ([string]$node.type) ([long]$result)
}

function Evaluate([object]$node, [hashtable]$state) {
    Step $state
    switch ([string]$node.kind) {
        "literal" { return Value ([string]$node.type) $node.value }
        "local_read" {
            $binder = [string]$node.binder
            if (-not $state.environment.ContainsKey($binder)) { Raise "invalid" "UnknownLocal" }
            return $state.environment[$binder]
        }
        "let" {
            $initializer = Evaluate $node.initializer $state
            $binder = [string]$node.binder
            $hadPrevious = $state.environment.ContainsKey($binder)
            $previous = $state.environment[$binder]
            $state.environment[$binder] = $initializer
            try { return Evaluate $node.body $state }
            finally {
                if ($hadPrevious) { $state.environment[$binder] = $previous }
                else { $state.environment.Remove($binder) }
            }
        }
        "binary" {
            if ($state.mutant -ceq "Q02-right-to-left") {
                $right = Evaluate $node.right $state
                $left = Evaluate $node.left $state
            }
            else {
                $left = Evaluate $node.left $state
                $right = Evaluate $node.right $state
            }
            return Binary $node $left $right $state
        }
        "short_circuit" {
            $left = Evaluate $node.left $state
            if ($left.type -cne "bool") { Raise "invalid" "TypeMismatch" }
            if ($state.mutant -ceq "Q03-eager-short-circuit") {
                $right = Evaluate $node.right $state
                if ($node.operator -ceq "and") { return Value "bool" ([bool]$right.value) }
                return Value "bool" ([bool]$left.value -or [bool]$right.value)
            }
            if ($node.operator -ceq "and" -and -not [bool]$left.value) { return Value "bool" $false }
            if ($node.operator -ceq "or" -and [bool]$left.value) { return Value "bool" $true }
            $right = Evaluate $node.right $state
            return Value "bool" ([bool]$right.value)
        }
        "if" {
            $condition = Evaluate $node.condition $state
            if ($condition.type -cne "bool") { Raise "invalid" "TypeMismatch" }
            if ([bool]$condition.value) { return Evaluate $node.then $state }
            return Evaluate $node.else $state
        }
        "block" {
            foreach ($statement in @($node.statements)) { $null = Evaluate $statement $state }
            if ($null -eq $node.tail) { return Value "unit" $null }
            return Evaluate $node.tail $state
        }
        "host_call" {
            if ($state.host_cursor -ge @($state.case.host).Count) { Raise "invalid" "MissingHostResponse" }
            $entry = $state.case.host[$state.host_cursor]
            if ([int]$entry.ordinal -ne $state.host_cursor -or $entry.capability -cne $node.capability -or $entry.operation -cne $node.operation) {
                Raise "invalid" "HostRequestMismatch"
            }
            $state.host_cursor++
            $response = Value ([string]$entry.response.type) $entry.response.value
            $null = $state.host_events.Add((Value-Text $response))
            return $response
        }
        "allocation" {
            $null = Evaluate $node.argument $state
            if ($state.allocator_cursor -ge @($state.case.allocator).Count) { Raise "invalid" "MissingAllocationResponse" }
            $entry = $state.case.allocator[$state.allocator_cursor]
            if ([int]$entry.ordinal -ne $state.allocator_cursor -or $entry.operation -cne $node.operation -or [int]$entry.extent -ne 1) {
                Raise "invalid" "AllocationRequestMismatch"
            }
            $state.allocator_cursor++
            $state.allocation_events++
            if ($entry.response -ceq "success") { return Value "allocation" ($state.allocator_cursor - 1) }
            if ($node.operation -ceq "try_box" -and $state.mutant -cne "Q05-fallible-oom-aborts") { return Value "alloc_error" "OutOfMemory" }
            Raise "resource_abort" "OutOfMemory"
        }
        "panic" { Raise "panic" ([string]$node.payload) }
        default { Raise "invalid" "UnknownOperation" }
    }
}

function Observe([object]$case, [string]$mutant) {
    $state = @{
        case = $case; mutant = $mutant; transitions = 0; host_cursor = 0
        host_events = [Collections.Generic.List[string]]::new()
        allocator_cursor = 0; allocation_events = 0; environment = @{}
    }
    try {
        $value = Evaluate $case.program $state
        if ($state.host_cursor -ne @($case.host).Count -and $mutant -cne "Q04-accept-extra-host") { Raise "invalid" "ExtraHostResponse" }
        if ($state.allocator_cursor -ne @($case.allocator).Count) { Raise "invalid" "ExtraAllocationResponse" }
        $status = "completed"
        $outcome = "return:$(Value-Text $value)"
    }
    catch {
        if (-not $_.Exception.Message.StartsWith("ANVL|", [StringComparison]::Ordinal)) { throw }
        $parts = $_.Exception.Message.Split('|', 3)
        $kind = $parts[1]
        $detail = $parts[2]
        $status = if ($kind -ceq "limit") { "incomplete" } elseif ($kind -ceq "invalid") { "invalid" } else { "completed" }
        $outcome = "${kind}:${detail}"
    }
    [ordered]@{
        id = [string]$case.id
        status = $status
        outcome = $outcome
        host_events = @($state.host_events)
        allocation_events = [int]$state.allocation_events
    }
}

$rows = [Collections.Generic.List[object]]::new()
foreach ($case in $corpus.cases) { $rows.Add((Observe $case $Mutant)) }
[ordered]@{
    schema = "anvl-independent-semantics-probe-result/1"
    implementation = "powershell"
    mutant = if ($Mutant) { $Mutant } else { $null }
    cases = @($rows)
} | ConvertTo-Json -Depth 30 -Compress
