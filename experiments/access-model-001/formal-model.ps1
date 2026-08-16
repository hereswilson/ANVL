param(
    [string]$OutputPath = (Join-Path $PSScriptRoot "formal-results.json"),
    [int]$MaximumDepth = 4,
    [int]$MaximumNodes = 3
)

$ErrorActionPreference = "Stop"

function Hash-Text([string]$Text) {
    $bytes = [Text.Encoding]::UTF8.GetBytes($Text)
    "sha256:$([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes)).ToLowerInvariant())"
}

function File-Hash([string]$Path) {
    "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath $Path).Hash.ToLowerInvariant())"
}

function Parse-Place([string]$Text) {
    if ($Text -notmatch '^([a-z][a-z0-9]*)(.*)$') { throw "Invalid formal place: $Text" }
    $placeRoot = $Matches[1]
    $tail = $Matches[2]
    $segments = [Collections.Generic.List[string]]::new()
    while ($tail.Length -gt 0) {
        if ($tail -match '^\.([a-z][a-z0-9]*)(.*)$') {
            $segments.Add("f:$($Matches[1])")
            $tail = $Matches[2]
        }
        elseif ($tail -match '^\[([^\]]+)\](.*)$') {
            $index = $Matches[1]
            $segments.Add($(if ($index -match '^[0-9]+$') { "i:$index" } else { "i:*" }))
            $tail = $Matches[2]
        }
        else { throw "Invalid formal projection: $Text" }
    }
    [pscustomobject]@{ text=$Text; root=$placeRoot; segments=@($segments) }
}

function Test-Prefix($Prefix, $Place) {
    if ($Prefix.root -cne $Place.root -or $Prefix.segments.Count -gt $Place.segments.Count) { return $false }
    for ($i = 0; $i -lt $Prefix.segments.Count; $i++) {
        if ([string]$Prefix.segments[$i] -cne [string]$Place.segments[$i]) { return $false }
    }
    return $true
}

function Test-Overlap($Left, $Right) {
    if ($Left.root -cne $Right.root) { return $false }
    $count = [Math]::Min($Left.segments.Count, $Right.segments.Count)
    for ($i = 0; $i -lt $count; $i++) {
        $a = [string]$Left.segments[$i]
        $b = [string]$Right.segments[$i]
        if ($a -ceq $b) { continue }
        if ($a.StartsWith("f:", [StringComparison]::Ordinal) -and $b.StartsWith("f:", [StringComparison]::Ordinal)) { return $false }
        if ($a.StartsWith("i:", [StringComparison]::Ordinal) -and $b.StartsWith("i:", [StringComparison]::Ordinal)) {
            if ($a -ceq "i:*" -or $b -ceq "i:*") { return $true }
            return $false
        }
        return $true
    }
    return $true
}

function Copy-State($State) {
    $nodes = foreach ($node in $State.nodes) {
        [pscustomobject][ordered]@{
            id = [int]$node.id
            parent = $(if ($null -eq $node.parent) { $null } else { [int]$node.parent })
            mode = [string]$node.mode
            place = [string]$node.place
            status = [string]$node.status
        }
    }
    [pscustomobject][ordered]@{ next_id=[int]$State.next_id; nodes=@($nodes) }
}

function Canonical-State($State) {
    if (@($State.nodes).Count -eq 0) { return "empty" }
    (@($State.nodes | Sort-Object id | ForEach-Object {
        $parent = if ($null -eq $_.parent) { "-" } else { [string]$_.parent }
        "$($_.id),$parent,$($_.mode),$($_.place),$($_.status)"
    }) -join ";")
}

function Node-ById($State, [int]$Id) {
    @($State.nodes | Where-Object id -eq $Id)[0]
}

function Child-Nodes($State, [int]$Id) {
    @($State.nodes | Where-Object { $null -ne $_.parent -and [int]$_.parent -eq $Id })
}

function Active-Leaves($State) {
    @($State.nodes | Where-Object status -CEQ "active")
}

function Validate-State($State) {
    $errors = [Collections.Generic.List[string]]::new()
    $ids = [Collections.Generic.HashSet[int]]::new()
    foreach ($node in $State.nodes) {
        if (-not $ids.Add([int]$node.id)) { $errors.Add("duplicate_id") }
        if ($node.status -cnotin @("active", "suspended")) { $errors.Add("invalid_status") }
        if ($node.mode -cnotin @("shared", "exclusive")) { $errors.Add("invalid_mode") }
        if ($null -ne $node.parent) {
            $parents = @($State.nodes | Where-Object id -eq ([int]$node.parent))
            if ($parents.Count -ne 1) { $errors.Add("orphan_child"); continue }
            $parent = $parents[0]
            if ($parent.status -cne "suspended") { $errors.Add("parent_not_suspended") }
            $parentPlace = Parse-Place ([string]$parent.place)
            $childPlace = Parse-Place ([string]$node.place)
            if (-not (Test-Prefix $parentPlace $childPlace)) { $errors.Add("child_widened_parent") }
            if ($parent.mode -ceq "shared" -and $node.mode -ceq "exclusive") { $errors.Add("shared_parent_widened_mode") }
        }
        if ($node.status -ceq "suspended" -and @(Child-Nodes $State ([int]$node.id)).Count -lt 1) { $errors.Add("suspension_without_child") }
    }

    $leaves = Active-Leaves $State
    for ($i = 0; $i -lt $leaves.Count; $i++) {
        for ($j = $i + 1; $j -lt $leaves.Count; $j++) {
            $left = $leaves[$i]
            $right = $leaves[$j]
            $overlap = Test-Overlap (Parse-Place $left.place) (Parse-Place $right.place)
            if ($overlap -and -not ($left.mode -ceq "shared" -and $right.mode -ceq "shared")) {
                $errors.Add("conflicting_active_leaves")
            }
        }
    }
    @($errors | Sort-Object -Unique)
}

function Try-Reserve($State, [string]$Mode, [string]$Place) {
    foreach ($existing in $State.nodes) {
        $overlap = Test-Overlap (Parse-Place $existing.place) (Parse-Place $Place)
        if ($overlap -and -not ($existing.mode -ceq "shared" -and $Mode -ceq "shared")) { return $null }
    }
    $next = Copy-State $State
    $next.nodes += [pscustomobject][ordered]@{ id=$next.next_id; parent=$null; mode=$Mode; place=$Place; status="active" }
    $next.next_id = [int]$next.next_id + 1
    $next
}

function Try-Reborrow($State, [int]$ParentId, [string]$Mode, [string]$Place) {
    $parents = @($State.nodes | Where-Object id -eq $ParentId)
    if ($parents.Count -ne 1 -or $parents[0].status -cnotin @("active", "suspended")) { return $null }
    $parent = $parents[0]
    if ($parent.mode -ceq "shared" -and $Mode -ceq "exclusive") { return $null }
    if (-not (Test-Prefix (Parse-Place $parent.place) (Parse-Place $Place))) { return $null }

    foreach ($leaf in Active-Leaves $State) {
        if ([int]$leaf.id -eq $ParentId) { continue }
        $overlap = Test-Overlap (Parse-Place $leaf.place) (Parse-Place $Place)
        if ($overlap -and -not ($leaf.mode -ceq "shared" -and $Mode -ceq "shared")) { return $null }
    }
    $next = Copy-State $State
    (Node-ById $next $ParentId).status = "suspended"
    $next.nodes += [pscustomobject][ordered]@{ id=$next.next_id; parent=$ParentId; mode=$Mode; place=$Place; status="active" }
    $next.next_id = [int]$next.next_id + 1
    $next
}

function Try-Release($State, [int]$Id) {
    $nodes = @($State.nodes | Where-Object id -eq $Id)
    if ($nodes.Count -ne 1 -or $nodes[0].status -cne "active" -or @(Child-Nodes $State $Id).Count -ne 0) { return $null }
    $parentId = $nodes[0].parent
    $next = Copy-State $State
    $next.nodes = @($next.nodes | Where-Object id -ne $Id)
    if ($null -ne $parentId -and @(Child-Nodes $next ([int]$parentId)).Count -eq 0) {
        (Node-ById $next ([int]$parentId)).status = "active"
    }
    $next
}

function Close-State($State) {
    $next = Copy-State $State
    $steps = 0
    while (@($next.nodes).Count -gt 0) {
        $leaf = @($next.nodes | Where-Object status -CEQ "active" | Sort-Object id -Descending)[0]
        if ($null -eq $leaf) { return [pscustomobject]@{ closed=$false; steps=$steps } }
        $released = Try-Release $next ([int]$leaf.id)
        if ($null -eq $released) { return [pscustomobject]@{ closed=$false; steps=$steps } }
        $next = $released
        $steps++
    }
    [pscustomobject]@{ closed=$true; steps=$steps }
}

function Explore([bool]$Reverse) {
    $places = @("x", "x.a", "x.b", "x.a.q", "x[0]", "x[1]", "x[i]", "y", "y.a")
    $modes = @("shared", "exclusive")
    if ($Reverse) { [Array]::Reverse($places); [Array]::Reverse($modes) }
    $initial = [pscustomobject][ordered]@{ next_id=0; nodes=@() }
    $queue = [Collections.Generic.Queue[object]]::new()
    $queue.Enqueue([pscustomobject]@{ state=$initial; depth=0 })
    $visitedDepth = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    $states = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    $transitions = 0L
    $rejected = 0L
    $violations = [Collections.Generic.List[string]]::new()
    $closureChecks = 0L
    $closureViolations = 0L

    while ($queue.Count -gt 0) {
        $item = $queue.Dequeue()
        $state = $item.state
        $depth = [int]$item.depth
        $canonical = Canonical-State $state
        if (-not $visitedDepth.Add("${depth}|$canonical")) { continue }
        $null = $states.Add($canonical)
        foreach ($error in Validate-State $state) { $violations.Add("$canonical|$error") }
        $closed = Close-State $state
        $closureChecks++
        if (-not $closed.closed -or [int]$closed.steps -ne @($state.nodes).Count) { $closureViolations++ }
        if ($depth -ge $MaximumDepth) { continue }

        if (@($state.nodes).Count -lt $MaximumNodes) {
            foreach ($mode in $modes) {
                foreach ($place in $places) {
                    $transitions++
                    $next = Try-Reserve $state $mode $place
                    if ($null -eq $next) { $rejected++ } else { $queue.Enqueue([pscustomobject]@{ state=$next; depth=$depth + 1 }) }
                }
            }
            foreach ($parent in Active-Leaves $state) {
                foreach ($mode in $modes) {
                    foreach ($place in $places) {
                        $transitions++
                        $next = Try-Reborrow $state ([int]$parent.id) $mode $place
                        if ($null -eq $next) { $rejected++ } else { $queue.Enqueue([pscustomobject]@{ state=$next; depth=$depth + 1 }) }
                    }
                }
            }
        }
        foreach ($leaf in Active-Leaves $state) {
            $transitions++
            $next = Try-Release $state ([int]$leaf.id)
            if ($null -eq $next) { $rejected++ } else { $queue.Enqueue([pscustomobject]@{ state=$next; depth=$depth + 1 }) }
        }
    }

    $orderedStates = @($states | Sort-Object)
    [pscustomobject][ordered]@{
        states = $orderedStates.Count
        transitions = $transitions
        rejected_transitions = $rejected
        safety_violations = @($violations | Sort-Object -Unique)
        closure_checks = $closureChecks
        closure_violations = $closureViolations
        replay_hash = Hash-Text ($orderedStates -join "`n")
    }
}

$forward = Explore $false
$reverse = Explore $true
$invariants = @(
    [ordered]@{ id="I01-no-conflicting-active-independent-access"; holds=(@($forward.safety_violations).Count -eq 0) },
    [ordered]@{ id="I02-derived-access-never-widens-parent-place-or-mode"; holds=(@($forward.safety_violations).Count -eq 0) },
    [ordered]@{ id="I03-suspension-has-derived-children-and-restores-after-the-last-release"; holds=(@($forward.safety_violations).Count -eq 0) },
    [ordered]@{ id="I04-every-reachable-state-closes-to-empty-exactly-once"; holds=([int]$forward.closure_violations -eq 0) },
    [ordered]@{ id="I05-exploration-order-does-not-change-reachable-state-set"; holds=($forward.replay_hash -ceq $reverse.replay_hash) }
)
$result = [ordered]@{
    schema = "anvl-access-formal-results/1"
    experiment_id = "access-model-001"
    maximum_depth = $MaximumDepth
    maximum_nodes = $MaximumNodes
    places = 9
    modes = 2
    states_reached = $forward.states
    transitions_explored = $forward.transitions
    rejected_unsafe_or_invalid_transitions = $forward.rejected_transitions
    safety_violations = @($forward.safety_violations).Count
    violation_examples = @($forward.safety_violations | Select-Object -First 20)
    closure_checks = $forward.closure_checks
    closure_violations = $forward.closure_violations
    replay_hash_a = $forward.replay_hash
    replay_hash_b = $reverse.replay_hash
    model_hash = File-Hash $PSCommandPath
    invariants = $invariants
    validity_limit = "Finite access trees over two roots and nine representative places to the declared depth/node bounds; not a proof of production code, unbounded nesting, heap aliasing, first-class references, unsafe code, FFI, or concurrency."
}
$result | ConvertTo-Json -Depth 12 | Set-Content -LiteralPath $OutputPath -Encoding utf8NoBOM

Write-Output "Independent access explorer: $($forward.states) states, $($forward.transitions) transitions, $($forward.rejected_transitions) rejected unsafe/invalid transitions, $($forward.closure_checks) exact closures, and $(@($forward.safety_violations).Count) safety violations."
