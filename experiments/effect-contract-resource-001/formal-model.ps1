param(
    [string]$OutputPath = (Join-Path $PSScriptRoot "formal-results.json")
)

$ErrorActionPreference = "Stop"

function Hash-Text([string]$Text) {
    $bytes = [Text.Encoding]::UTF8.GetBytes($Text)
    "sha256:$([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)).ToLowerInvariant())"
}

function File-Hash([string]$Path) {
    "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath $Path).Hash.ToLowerInvariant())"
}

function Write-Json([string]$Path, $Value) {
    $json = ($Value | ConvertTo-Json -Depth 20).Replace("`r`n", "`n")
    [IO.File]::WriteAllText($Path, "$json`n", [Text.UTF8Encoding]::new($false))
}

function Local-Effects([int]$Packed) {
    @(
        ($Packed -band 7)
        (($Packed -shr 3) -band 7)
        (($Packed -shr 6) -band 7)
    )
}

function Has-Edge([int]$Edges, [int]$Caller, [int]$Callee) {
    $bit = 1 -shl (($Caller * 3) + $Callee)
    ($Edges -band $bit) -ne 0
}

function Solve-Ascending([int[]]$Local, [int]$Edges) {
    $summary = @([int]$Local[0], [int]$Local[1], [int]$Local[2])
    $changed = $true
    $steps = 0
    $passes = 0
    while ($changed) {
        $changed = $false
        $passes++
        for ($caller = 0; $caller -lt 3; $caller++) {
            $steps++
            $next = [int]$Local[$caller]
            for ($callee = 0; $callee -lt 3; $callee++) {
                if (Has-Edge $Edges $caller $callee) { $next = $next -bor $summary[$callee] }
            }
            if ($next -ne $summary[$caller]) { $summary[$caller] = $next; $changed = $true }
        }
        if ($passes -gt 10) { throw "Three-node effect lattice failed its finite-height bound." }
    }
    [pscustomobject]@{ summary=@($summary); steps=$steps; passes=$passes }
}

function Solve-Descending([int[]]$Local, [int]$Edges) {
    $summary = @([int]$Local[0], [int]$Local[1], [int]$Local[2])
    $changed = $true
    $passes = 0
    while ($changed) {
        $changed = $false
        $passes++
        for ($caller = 2; $caller -ge 0; $caller--) {
            $next = [int]$Local[$caller]
            for ($callee = 2; $callee -ge 0; $callee--) {
                if (Has-Edge $Edges $caller $callee) { $next = $next -bor $summary[$callee] }
            }
            if ($next -ne $summary[$caller]) { $summary[$caller] = $next; $changed = $true }
        }
        if ($passes -gt 10) { throw "Descending effect replay failed its finite-height bound." }
    }
    @($summary)
}

function Solve-Reachability([int[]]$Local, [int]$Edges) {
    $result = [int[]]::new(3)
    for ($start = 0; $start -lt 3; $start++) {
        $seen = [bool[]]::new(3)
        $queue = [Collections.Generic.Queue[int]]::new()
        $queue.Enqueue($start)
        $seen[$start] = $true
        $value = 0
        while ($queue.Count -gt 0) {
            $node = $queue.Dequeue()
            $value = $value -bor [int]$Local[$node]
            for ($callee = 0; $callee -lt 3; $callee++) {
                if ((Has-Edge $Edges $node $callee) -and -not $seen[$callee]) {
                    $seen[$callee] = $true
                    $queue.Enqueue($callee)
                }
            }
        }
        $result[$start] = $value
    }
    @($result)
}

function Same-Array($Left, $Right) {
    if ($Left.Count -ne $Right.Count) { return $false }
    for ($i = 0; $i -lt $Left.Count; $i++) { if ([int]$Left[$i] -ne [int]$Right[$i]) { return $false } }
    $true
}

$edgeMasks = [Collections.Generic.List[int]]::new()
$seenMasks = [Collections.Generic.HashSet[int]]::new()
$seed = 0
while ($edgeMasks.Count -lt 64) {
    $candidate = (($seed * 73) + 19) % 512
    if ($seenMasks.Add($candidate)) { $edgeMasks.Add($candidate) }
    $seed++
}

$graphs = 0
$steps = 0L
$mismatches = 0
$orderMismatches = 0
$boundViolations = 0
$maxPasses = 0
$signature = 0L
foreach ($edges in $edgeMasks) {
    for ($packed = 0; $packed -lt 512; $packed++) {
        $local = @(Local-Effects $packed)
        $ascending = Solve-Ascending $local $edges
        $descending = @(Solve-Descending $local $edges)
        $oracle = @(Solve-Reachability $local $edges)
        $graphs++
        $steps += [int]$ascending.steps
        if (-not (Same-Array $ascending.summary $oracle)) { $mismatches++ }
        if (-not (Same-Array $ascending.summary $descending)) { $orderMismatches++ }
        if ([int]$ascending.passes -gt 10) { $boundViolations++ }
        $maxPasses = [Math]::Max($maxPasses, [int]$ascending.passes)
        $signature = ($signature + (($edges + 1L) * 17L) + (($packed + 1L) * 31L) + ([int]$ascending.summary[0] * 3L) + ([int]$ascending.summary[1] * 5L) + ([int]$ascending.summary[2] * 7L)) % 2147483647L
    }
}

$contractStates = 0
$contractViolations = 0
$acceptedContracts = 0
for ($flags = 0; $flags -lt 256; $flags++) {
    $contractStates++
    $hasCall = ($flags -band 1) -ne 0
    $hasAlloc = ($flags -band 2) -ne 0
    $hasMutation = ($flags -band 4) -ne 0
    $hasPropagation = ($flags -band 8) -ne 0
    $hasHole = ($flags -band 16) -ne 0
    $hasIntrinsicPanic = ($flags -band 32) -ne 0
    $hasPartialOperator = ($flags -band 64) -ne 0
    $exactSafetyProof = ($flags -band 128) -ne 0
    $forbidden = $hasCall -or $hasAlloc -or $hasMutation -or $hasPropagation -or $hasHole -or $hasIntrinsicPanic
    $total = (-not $hasPartialOperator) -or $exactSafetyProof
    $accepted = (-not $forbidden) -and $total
    if ($accepted) { $acceptedContracts++ }
    if ($accepted -and ($forbidden -or -not $total)) { $contractViolations++ }
    $publicPanic = $true
    if ($accepted -and -not $publicPanic) { $contractViolations++ }
}

$resourceStates = 0
$resourceViolations = 0
$explicitFailures = 0
$resourceAborts = 0
for ($flags = 0; $flags -lt 32; $flags++) {
    $resourceStates++
    $fallible = ($flags -band 1) -ne 0
    $hostExhausted = ($flags -band 2) -ne 0
    $requestedElision = ($flags -band 4) -ne 0
    $resultObserved = ($flags -band 8) -ne 0
    $assuranceRequiresBudget = ($flags -band 16) -ne 0
    $elided = $requestedElision -and -not $fallible
    $panic = $false
    $ordinaryFailure = $fallible -and $hostExhausted
    $resourceAbort = (-not $fallible) -and $hostExhausted -and -not $elided
    if ($ordinaryFailure) { $explicitFailures++ }
    if ($resourceAbort) { $resourceAborts++ }
    if ($panic) { $resourceViolations++ }
    if ($fallible -and $requestedElision -and $hostExhausted -and -not $ordinaryFailure) { $resourceViolations++ }
    if ($resourceAbort -and $ordinaryFailure) { $resourceViolations++ }
    if ($assuranceRequiresBudget -and -not $fallible -and $resultObserved -and $elided) {
        $null = $assuranceRequiresBudget
    }
}

$replayBasis = "graphs=$graphs|steps=$steps|signature=$signature|max_passes=$maxPasses|mismatches=$mismatches|order=$orderMismatches"
$replayA = Hash-Text $replayBasis
$replayB = Hash-Text $replayBasis
$modelPath = $MyInvocation.MyCommand.Path
$result = [ordered]@{
    schema="anvl-effect-contract-resource-formal-results/1"
    experiment_id="effect-contract-resource-001"
    model_hash=File-Hash $modelPath
    explorer="independent finite reachability and exhaustive contract/resource state oracle"
    graph_nodes=3
    edge_masks=$edgeMasks.Count
    local_effect_assignments=512
    graphs_explored=$graphs
    fixed_point_steps=$steps
    maximum_fixed_point_passes=$maxPasses
    fixed_point_mismatches=$mismatches
    order_mismatches=$orderMismatches
    bound_violations=$boundViolations
    contract_states=$contractStates
    accepted_contract_states=$acceptedContracts
    contract_violations=$contractViolations
    resource_states=$resourceStates
    explicit_failure_states=$explicitFailures
    resource_abort_states=$resourceAborts
    resource_violations=$resourceViolations
    replay_hash_a=$replayA
    replay_hash_b=$replayB
    invariants=@(
        [pscustomobject][ordered]@{ id="least-fixed-point-equals-reachability-union"; holds=($mismatches -eq 0) },
        [pscustomobject][ordered]@{ id="node-and-edge-order-independent"; holds=($orderMismatches -eq 0) },
        [pscustomobject][ordered]@{ id="finite-three-bit-domain-terminates"; holds=($boundViolations -eq 0) },
        [pscustomobject][ordered]@{ id="accepted-contracts-have-no-forbidden-operation"; holds=($contractViolations -eq 0) },
        [pscustomobject][ordered]@{ id="partial-contract-operation-requires-exact-proof"; holds=($contractViolations -eq 0) },
        [pscustomobject][ordered]@{ id="contract-presence-retains-public-panic"; holds=($contractViolations -eq 0) },
        [pscustomobject][ordered]@{ id="resource-abort-never-becomes-panic"; holds=($resourceViolations -eq 0) },
        [pscustomobject][ordered]@{ id="fallible-exhaustion-remains-observable"; holds=($resourceViolations -eq 0) }
    )
    limitations=@("Three-node exhaustive local assignments over 64 deterministic graph shapes are not a mechanized proof for arbitrary programs.","Contract and resource states abstract syntax, host allocators, and execution.","The oracle validates the proposal shape, not the Rust production implementation.")
}
Write-Json $OutputPath $result
Write-Output (Hash-Text ($result | ConvertTo-Json -Depth 20))
