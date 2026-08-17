$ErrorActionPreference = "Stop"
$root = $PSScriptRoot

function Stable-Hash([object]$Value) {
    $json = $Value | ConvertTo-Json -Compress -Depth 30
    $sha = [Security.Cryptography.SHA256]::Create()
    try { "sha256:$([Convert]::ToHexString($sha.ComputeHash([Text.Encoding]::UTF8.GetBytes($json))).ToLowerInvariant())" }
    finally { $sha.Dispose() }
}

function File-Hash([string]$Path) {
    "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath $Path).Hash.ToLowerInvariant())"
}

function State-Key([hashtable]$State) {
    "x=$($State.x):$($State.x_generation);y=$($State.y):$($State.y_generation);events=$(@($State.events) -join ',')"
}

function Next-State([hashtable]$State, [string]$RootName, [string]$Operation) {
    $next = @{
        x = [bool]$State.x
        y = [bool]$State.y
        x_generation = [int]$State.x_generation
        y_generation = [int]$State.y_generation
        events = @($State.events)
    }
    $generationName = "${RootName}_generation"
    $initialized = [bool]$next[$RootName]
    $generation = [int]$next[$generationName]
    switch ($Operation) {
        "read" { if (-not $initialized) { return $null } }
        "take" {
            if (-not $initialized) { return $null }
            $next[$RootName] = $false
            $next.events += "move:${RootName}:$generation"
        }
        "assign" {
            if ($initialized) { $next.events += "drop:${RootName}:$generation" }
            $next[$generationName] = $generation + 1
            $next[$RootName] = $true
            $next.events += "store:${RootName}:$($generation + 1)"
        }
        "drop" {
            if (-not $initialized) { return $null }
            $next[$RootName] = $false
            $next.events += "drop:${RootName}:$generation"
        }
        default { throw "Unknown operation: $Operation" }
    }
    $next
}

function Terminal-Counts([hashtable]$State) {
    $counts = @{}
    foreach ($event in $State.events) {
        if ($event -notmatch '^(move|drop):([xy]):([0-9]+)$') { continue }
        $generation = "$($Matches[2]):$($Matches[3])"
        if (-not $counts.ContainsKey($generation)) { $counts[$generation] = 0 }
        $counts[$generation]++
    }
    $counts
}

function Invariants-Hold([hashtable]$State) {
    $counts = Terminal-Counts $State
    @($counts.Values | Where-Object { [int]$_ -gt 1 }).Count -eq 0
}

function Close-State([hashtable]$State) {
    $closed = @{
        x = [bool]$State.x
        y = [bool]$State.y
        x_generation = [int]$State.x_generation
        y_generation = [int]$State.y_generation
        events = @($State.events)
    }
    foreach ($name in @("y", "x")) {
        if ($closed[$name]) {
            $closed.events += "drop:${name}:$($closed["${name}_generation"] )"
            $closed[$name] = $false
        }
    }
    $closed
}

function Closure-Holds([hashtable]$State) {
    $closed = Close-State $State
    if (-not (Invariants-Hold $closed)) { return $false }
    $counts = Terminal-Counts $closed
    foreach ($name in @("x", "y")) {
        $last = [int]$closed["${name}_generation"]
        for ($generation = 0; $generation -le $last; $generation++) {
            if (-not $counts.ContainsKey("${name}:$generation") -or [int]$counts["${name}:$generation"] -ne 1) { return $false }
        }
    }
    $true
}

function Explore-Model {
    $operations = @("read", "take", "assign", "drop")
    $frontier = @(@{ x = $true; y = $true; x_generation = 0; y_generation = 0; events = @() })
    $visited = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    $transitions = 0
    $violations = 0
    $closureChecks = 0
    $closureViolations = 0
    for ($depth = 0; $depth -lt 6; $depth++) {
        $nextFrontier = @()
        foreach ($state in $frontier) {
            $null = $visited.Add((State-Key $state))
            $closureChecks++
            if (-not (Closure-Holds $state)) { $closureViolations++ }
            foreach ($rootName in @("x", "y")) {
                foreach ($operation in $operations) {
                    $transitions++
                    $next = Next-State $state $rootName $operation
                    if ($null -eq $next) { continue }
                    if (-not (Invariants-Hold $next)) { $violations++ }
                    $key = State-Key $next
                    if ($visited.Add($key)) { $nextFrontier += $next }
                }
            }
        }
        $frontier = $nextFrontier
    }
    [ordered]@{
        transitions_explored = $transitions
        reachable_state_count = $visited.Count
        safety_violations = $violations
        closure_checks = $closureChecks
        closure_violations = $closureViolations
    }
}

function Join-Initialized([bool]$LeftInitialized, [bool]$RightInitialized, [bool]$LeftReachable, [bool]$RightReachable) {
    if (-not $LeftReachable) { return $RightReachable -and $RightInitialized }
    if (-not $RightReachable) { return $LeftInitialized }
    $LeftInitialized -and $RightInitialized
}

function Copy-Transition([string]$Operation, [bool]$Initialized) {
    if (-not $Initialized) { return $false }
    switch ($Operation) {
        "read" { $true }
        "take" { $true }
        default { throw "Unknown Copy operation: $Operation" }
    }
}

$joinInputs = @(
    [ordered]@{ left = "initialized"; right = "initialized"; reachable = "both"; left_reachable = $true; right_reachable = $true },
    [ordered]@{ left = "initialized"; right = "uninitialized"; reachable = "both"; left_reachable = $true; right_reachable = $true },
    [ordered]@{ left = "uninitialized"; right = "uninitialized"; reachable = "both"; left_reachable = $true; right_reachable = $true },
    [ordered]@{ left = "initialized"; right = "uninitialized"; reachable = "left_only"; left_reachable = $true; right_reachable = $false },
    [ordered]@{ left = "uninitialized"; right = "initialized"; reachable = "right_only"; left_reachable = $false; right_reachable = $true }
)
$joinChecks = @($joinInputs | ForEach-Object {
    $joined = Join-Initialized ($_.left -ceq "initialized") ($_.right -ceq "initialized") $_.left_reachable $_.right_reachable
    [ordered]@{ left = $_.left; right = $_.right; reachable = $_.reachable; result = if ($joined) { "initialized" } else { "uninitialized" }; computed = $true }
})
$copyChecks = @(@("read", "take") | ForEach-Object {
    $after = Copy-Transition $_ $true
    [ordered]@{ operation = $_; before = "initialized"; after = if ($after) { "initialized" } else { "uninitialized" }; computed = $true }
})
$replacement = Next-State @{ x = $true; y = $false; x_generation = 0; y_generation = 0; events = @() } x assign
$replacementCheck = [ordered]@{
    events = @($replacement.events)
    drop_before_store = @($replacement.events).Count -eq 2 -and $replacement.events[0] -ceq "drop:x:0" -and $replacement.events[1] -ceq "store:x:1"
    computed = $true
}

$explorationA = Explore-Model
$explorationB = Explore-Model
$normalizedA = [ordered]@{ exploration = $explorationA; joins = $joinChecks; copy = $copyChecks; replacement = $replacementCheck }
$normalizedB = [ordered]@{ exploration = $explorationB; joins = $joinChecks; copy = $copyChecks; replacement = $replacementCheck }
$results = [ordered]@{
    schema = "anvl-affine-formal-results/1"
    experiment_id = "affine-flow-001"
    model_hash = File-Hash $PSCommandPath
    model_scope = [ordered]@{
        bounded = $true
        roots = 2
        depth = 6
        operations = @("read", "take", "assign", "drop", "scope close")
        exclusions = @("access aliases", "heap identity", "partial moves", "FFI", "concurrency", "runtime panics", "user destructors")
    }
    invariants = @(
        "A successful read, take, or drop starts from an initialized affine root.",
        "Each affine generation has at most one terminal move or drop event.",
        "Closing a state gives every generated affine value exactly one terminal move or drop event.",
        "Assignment drops an initialized old generation before storing one new initialized generation.",
        "A must-join is initialized only when every reachable predecessor is initialized."
    )
    transitions_explored = $explorationA.transitions_explored
    reachable_state_count = $explorationA.reachable_state_count
    safety_violations = $explorationA.safety_violations
    closure_checks = $explorationA.closure_checks
    closure_violations = $explorationA.closure_violations
    join_checks = $joinChecks
    copy_checks = $copyChecks
    replacement_check = $replacementCheck
    replay_hash_a = Stable-Hash $normalizedA
    replay_hash_b = Stable-Hash $normalizedB
    limitations = @(
        "Finite exhaustive state exploration is not a proof of the production checker or unbounded source programs.",
        "Copy roots are checked through executed observation transitions because their take operation never enters affine terminal state.",
        "Control constructs are represented by an executed must-join function rather than a source parser or CFG."
    )
}
$resultsJson = ($results | ConvertTo-Json -Depth 30).Replace("`r`n", "`n")
[IO.File]::WriteAllText((Join-Path $root "formal-results.json"), "$resultsJson`n", [Text.UTF8Encoding]::new($false))
$results | ConvertTo-Json -Depth 30
