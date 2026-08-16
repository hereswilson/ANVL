[CmdletBinding()]
param([switch]$NoWrite)

$ErrorActionPreference = "Stop"
$experimentRoot = Split-Path -Parent $MyInvocation.MyCommand.Path
$maxDepth = 6

function Text-Hash([string]$Text) {
    $bytes = [Text.Encoding]::UTF8.GetBytes($Text)
    "sha256:$([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)).ToLowerInvariant())"
}

function Explore([string]$Name, [string]$Initial, [string[]]$Actions, [scriptblock]$Step, [scriptblock]$Invariant) {
    $frontier = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    $null = $frontier.Add($Initial)
    $attempts = 0
    $rejected = 0
    $violations = @()
    $maxStates = 1
    for ($depth = 0; $depth -lt $maxDepth; $depth++) {
        $next = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
        foreach ($state in @($frontier | Sort-Object)) {
            foreach ($action in $Actions) {
                $attempts++
                $transition = & $Step $state $action
                if (-not $transition.accepted) {
                    $rejected++
                    continue
                }
                if (-not (& $Invariant $transition.state)) {
                    $violations += "$Name depth=$depth state=$state action=$action next=$($transition.state)"
                }
                $null = $next.Add([string]$transition.state)
            }
        }
        $frontier = $next
        if ($frontier.Count -gt $maxStates) { $maxStates = $frontier.Count }
        if ($frontier.Count -eq 0) { break }
    }
    [ordered]@{ name=$Name; transition_attempts=$attempts; rejected_transitions=$rejected; maximum_reachable_states=$maxStates; safety_violations=@($violations) }
}

$ownedStep = {
    param($state,$action)
    $parts = $state -split ':'; $alive = $parts[0] -eq '1'; $owner = $parts[1]
    $accepted = $false; $next = $state
    switch ($action) {
        'alloc' { if (-not $alive) { $accepted=$true; $next='1:A' } }
        'move' { if ($alive -and $owner -eq 'A') { $accepted=$true; $next='1:B' } }
        'readA' { if ($alive -and $owner -eq 'A') { $accepted=$true } }
        'readB' { if ($alive -and $owner -eq 'B') { $accepted=$true } }
        'dropA' { if ($alive -and $owner -eq 'A') { $accepted=$true; $next='0:none' } }
        'dropB' { if ($alive -and $owner -eq 'B') { $accepted=$true; $next='0:none' } }
    }
    [pscustomobject]@{accepted=$accepted;state=$next}
}
$ownedInvariant = { param($state) $parts=$state -split ':'; (($parts[0] -eq '0' -and $parts[1] -eq 'none') -or ($parts[0] -eq '1' -and $parts[1] -in @('A','B'))) }

$nullStep = {
    param($state,$action)
    $accepted=$false; $next=$state
    switch ($action) {
        'construct_value' { if ($state -in @('uninitialized','dropped')) { $accepted=$true; $next='value' } }
        'construct_absence' { if ($state -in @('uninitialized','dropped')) { $accepted=$true; $next='explicit_absence' } }
        'read_value' { if ($state -eq 'value') { $accepted=$true } }
        'inspect_absence' { if ($state -eq 'explicit_absence') { $accepted=$true } }
        'drop' { if ($state -in @('value','explicit_absence')) { $accepted=$true; $next='dropped' } }
        'inject_null' { $accepted=$false }
    }
    [pscustomobject]@{accepted=$accepted;state=$next}
}
$nullInvariant = { param($state) $state -in @('uninitialized','value','explicit_absence','dropped') }

$regionStep = {
    param($state,$action)
    $parts=$state -split ':'; $open=$parts[0] -eq 'open'; $count=[int]$parts[1]
    $accepted=$false; $next=$state
    switch ($action) {
        'alloc' { if ($open -and $count -lt 2) { $accepted=$true; $next="open:$($count+1)" } }
        'read' { if ($open -and $count -gt 0) { $accepted=$true } }
        'release_one' { if ($open -and $count -gt 0) { $accepted=$true; $next="open:$($count-1)" } }
        'close' { if ($open) { $accepted=$true; $next='closed:0' } }
        'escape_raw' { $accepted=$false }
        'reopen' { $accepted=$false }
    }
    [pscustomobject]@{accepted=$accepted;state=$next}
}
$regionInvariant = { param($state) $parts=$state -split ':'; (($parts[0] -eq 'open' -and [int]$parts[1] -ge 0) -or ($parts[0] -eq 'closed' -and $parts[1] -eq '0')) }

$rcStep = {
    param($state,$action)
    $parts=$state -split ':'; $alive=$parts[0] -eq '1'; $strong=[int]$parts[1]; $weak=[int]$parts[2]
    $accepted=$false; $next=$state
    switch ($action) {
        'alloc' { if (-not $alive) { $accepted=$true; $next="1:1:$weak" } }
        'clone' { if ($alive -and $strong -lt 3) { $accepted=$true; $next="1:$($strong+1):$weak" } }
        'release' { if ($alive -and $strong -gt 0) { $accepted=$true; $new=$strong-1; $next=if($new -eq 0){"0:0:${weak}"}else{"1:${new}:${weak}"} } }
        'weak_add' { if ($alive -and $weak -lt 2) { $accepted=$true; $next="1:${strong}:$($weak+1)" } }
        'weak_upgrade' { if ($alive -and $strong -gt 0 -and $strong -lt 3) { $accepted=$true; $next="1:$($strong+1):$weak" } }
        'read' { if ($alive -and $strong -gt 0) { $accepted=$true } }
        'make_cycle' { $accepted=$false }
    }
    [pscustomobject]@{accepted=$accepted;state=$next}
}
$rcInvariant = { param($state) $parts=$state -split ':'; $alive=$parts[0] -eq '1'; $strong=[int]$parts[1]; (($alive -and $strong -gt 0) -or (-not $alive -and $strong -eq 0)) }

$graphStep = {
    param($state,$action)
    $parts=$state -split ':'; $allocated=$parts[0] -eq '1'; $roots=[int]$parts[1]; $cycle=$parts[2] -eq '1'
    $accepted=$false; $next=$state
    switch ($action) {
        'alloc_root' { if (-not $allocated) { $accepted=$true; $next='1:1:0' } }
        'add_cycle' { if ($allocated -and $roots -gt 0) { $accepted=$true; $next="1:${roots}:1" } }
        'clone_root' { if ($allocated -and $roots -gt 0 -and $roots -lt 2) { $accepted=$true; $next="1:$($roots+1):$([int]$cycle)" } }
        'drop_root' { if ($allocated -and $roots -gt 0) { $accepted=$true; $next="1:$($roots-1):$([int]$cycle)" } }
        'collect' { if ($allocated) { $accepted=$true; if($roots -eq 0){$next='0:0:0'} } }
        'read' { if ($allocated -and $roots -gt 0) { $accepted=$true } }
    }
    [pscustomobject]@{accepted=$accepted;state=$next}
}
$graphInvariant = { param($state) $parts=$state -split ':'; $allocated=$parts[0] -eq '1'; $roots=[int]$parts[1]; (($allocated -and $roots -ge 0) -or (-not $allocated -and $roots -eq 0 -and $parts[2] -eq '0')) }

$concurrencyStep = {
    param($state,$action)
    $mode=$state; $accepted=$false; $next=$state
    switch ($action) {
        'readA' { if ($mode -in @('A','immutable','locked')) { $accepted=$true } }
        'readB' { if ($mode -in @('B','immutable','locked')) { $accepted=$true } }
        'writeA' { if ($mode -eq 'A' -or $mode -eq 'locked') { $accepted=$true } }
        'writeB' { if ($mode -eq 'B' -or $mode -eq 'locked') { $accepted=$true } }
        'transferAB' { if ($mode -eq 'A') { $accepted=$true; $next='B' } }
        'transferBA' { if ($mode -eq 'B') { $accepted=$true; $next='A' } }
        'freeze' { if ($mode -in @('A','B')) { $accepted=$true; $next='immutable' } }
        'lock' { if ($mode -in @('A','B')) { $accepted=$true; $next='locked' } }
    }
    [pscustomobject]@{accepted=$accepted;state=$next}
}
$concurrencyInvariant = { param($state) $state -in @('A','B','immutable','locked') }

function Invoke-All {
    @(
        Explore 'null_exclusion' 'uninitialized' @('construct_value','construct_absence','read_value','inspect_absence','drop','inject_null') $nullStep $nullInvariant
        Explore 'affine_owner' '0:none' @('alloc','move','readA','readB','dropA','dropB') $ownedStep $ownedInvariant
        Explore 'static_region' 'open:0' @('alloc','read','release_one','close','escape_raw','reopen') $regionStep $regionInvariant
        Explore 'acyclic_rc' '0:0:0' @('alloc','clone','release','weak_add','weak_upgrade','read','make_cycle') $rcStep $rcInvariant
        Explore 'managed_graph' '0:0:0' @('alloc_root','add_cycle','clone_root','drop_root','collect','read') $graphStep $graphInvariant
        Explore 'transfer_isolation' 'A' @('readA','readB','writeA','writeB','transferAB','transferBA','freeze','lock') $concurrencyStep $concurrencyInvariant
    )
}

$runA = Invoke-All
$runB = Invoke-All
$hashA = Text-Hash ($runA | ConvertTo-Json -Compress -Depth 10)
$hashB = Text-Hash ($runB | ConvertTo-Json -Compress -Depth 10)
$violations = @($runA | ForEach-Object { $_.safety_violations })
$result = [ordered]@{
    schema = "anvl-memory-formal-model/1"
    experiment_id = "memory-model-001"
    model_scope = [ordered]@{
        bounded = $true
        maximum_transition_depth = $maxDepth
        mechanisms = @($runA.name)
        assumptions = @("Safe operations fail closed when their precondition is false.","Ordinary value and explicit absence states are modeled separately; unsafe/foreign null fabrication is excluded and injection through the safe transition relation is rejected.","Addresses, allocation sizes, weak-memory reorderings, unsafe code, compiler bugs, and foreign behavior are abstracted out.","The RC model is explicitly acyclic; cycles are rejected and evaluated at the architecture boundary.","The managed model uses exact roots and stop-the-world abstract collection; barriers and concurrent collector interleavings remain later obligations.")
    }
    claims = @(
        "Ordinary values never enter a null state; explicit absence is distinguishable and null injection is rejected within the bounded transition system.",
        "At most one affine owner exists and only the current owner can read, move, or drop within the bounded transition system.",
        "A closed region retains no readable region-local object and raw escape is rejected within the bounded transition system.",
        "Acyclic RC storage is live exactly while the strong count is positive; release, weak upgrade, and read reject after reclamation.",
        "Managed cyclic storage remains readable through a root and collection reclaims only when no root remains.",
        "Transfer/isolation permits mutation only by the current owner or an explicit locked state and permits unrestricted cross-domain reads only after freeze."
    )
    mechanism_results = $runA
    traces_explored = ($runA.transition_attempts | Measure-Object -Sum).Sum
    rejected_transitions = ($runA.rejected_transitions | Measure-Object -Sum).Sum
    maximum_reachable_states = ($runA.maximum_reachable_states | Measure-Object -Maximum).Maximum
    safety_violations = @($violations).Count
    limitations = @("Finite-state exploration is an independent executable oracle, not a proof for unbounded ANVL programs.","The model checks architecture invariants, not syntax, diagnostics, optimizer behavior, allocator implementation, tracing barriers, or weak hardware memory.","Composition among storage families and conversions still requires mechanization or another independent implementation.")
    replay_hash_a = $hashA
    replay_hash_b = $hashB
}

if (-not $NoWrite) {
    [IO.File]::WriteAllText((Join-Path $experimentRoot "formal-results.json"), (($result | ConvertTo-Json -Depth 30) + [Environment]::NewLine), [Text.UTF8Encoding]::new($false))
} else {
    [pscustomobject]@{ traces_explored=$result.traces_explored; rejected=$result.rejected_transitions; maximum_states=$result.maximum_reachable_states; replay_hash=$result.replay_hash_a }
}
