param([switch]$Emit)

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$fixturePath = Join-Path $PSScriptRoot "fixtures/affine-flow.json"
$expectedPath = Join-Path $PSScriptRoot "fixtures/affine-flow.expected.json"
$decisionPath = Join-Path $repoRoot "spec/decisions/0024-bounded-root-place-affine-flow.md"
$fixture = Get-Content -Raw -LiteralPath $fixturePath | ConvertFrom-Json -Depth 100
$decisionHash = "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath $decisionPath).Hash.ToLowerInvariant())"
if ([string]$fixture.decision_hash -cne $decisionHash) { throw "Independent affine fixture uses stale Decision 0024 authority." }

function Copy-Value([object]$Value) {
    $Value | ConvertTo-Json -Depth 100 | ConvertFrom-Json -Depth 100
}

function Compact([object]$Value) {
    $Value | ConvertTo-Json -Compress -Depth 100
}

function New-Configuration {
    [pscustomobject]@{
        CopyTakePreserves = $true
        MustJoin = $true
        MovedVarReinitializes = $true
        PartialTakeRejected = $true
        MarkerRequired = $true
        ReverseCleanup = $true
    }
}

function New-State([object]$Case) {
    $roots = [ordered]@{}
    $order = [Collections.Generic.List[string]]::new()
    foreach ($root in @($Case.roots)) {
        $name = [string]$root.name
        $roots[$name] = [pscustomobject]@{
            Mutable = [bool]$root.mutable
            Copy = [bool]$root.copy
            Initialized = [bool]$root.initialized
            Poisoned = $false
            Generation = 0L
        }
        $order.Add($name)
    }
    [pscustomobject]@{
        Roots = $roots
        Order = $order
        Reachable = $true
        Operations = 0L
        Limit = [long]$Case.max_operations
        Exhausted = $false
        Diagnostics = [Collections.Generic.List[object]]::new()
        Cleanup = [Collections.Generic.List[string]]::new()
        Terminals = [Collections.Generic.List[string]]::new()
    }
}

function Copy-State([object]$State) {
    $copy = [pscustomobject]@{
        Roots = [ordered]@{}
        Order = [Collections.Generic.List[string]]::new()
        Reachable = [bool]$State.Reachable
        Operations = [long]$State.Operations
        Limit = [long]$State.Limit
        Exhausted = [bool]$State.Exhausted
        Diagnostics = [Collections.Generic.List[object]]::new()
        Cleanup = [Collections.Generic.List[string]]::new()
        Terminals = [Collections.Generic.List[string]]::new()
    }
    foreach ($name in $State.Order) {
        $root = $State.Roots[$name]
        $copy.Order.Add($name)
        $copy.Roots[$name] = [pscustomobject]@{
            Mutable = [bool]$root.Mutable
            Copy = [bool]$root.Copy
            Initialized = [bool]$root.Initialized
            Poisoned = [bool]$root.Poisoned
            Generation = [long]$root.Generation
        }
    }
    foreach ($item in $State.Diagnostics) { $copy.Diagnostics.Add((Copy-Value $item)) }
    foreach ($item in $State.Cleanup) { $copy.Cleanup.Add($item) }
    foreach ($item in $State.Terminals) { $copy.Terminals.Add($item) }
    $copy
}

function Charge([object]$State) {
    if ($State.Exhausted) { return $false }
    if ($State.Operations -ge $State.Limit) {
        $State.Exhausted = $true
        $State.Diagnostics.Clear()
        $State.Diagnostics.Add([pscustomobject][ordered]@{ code = "T3007"; root = "<flow>" })
        return $false
    }
    $State.Operations++
    return $true
}

function Diagnose([object]$State, [string]$Code, [string]$Root) {
    $State.Diagnostics.Add([pscustomobject][ordered]@{ code = $Code; root = $Root })
}

function Use-Root([object]$State, [string]$Name, [string]$Mode, [object]$Configuration) {
    $root = $State.Roots[$Name]
    if ($null -eq $root -or $root.Poisoned) { return }
    if (-not $root.Initialized) {
        $root.Poisoned = $true
        Diagnose $State "O4001" $Name
        return
    }
    if ($Mode -ceq "own" -and -not $root.Copy -and $Configuration.MarkerRequired) {
        Diagnose $State "O4002" $Name
        return
    }
    if ($Mode -ceq "take" -and (-not $root.Copy -or -not $Configuration.CopyTakePreserves)) {
        $root.Initialized = $false
        $State.Terminals.Add("move:$Name`:$($root.Generation)")
    }
}

function Join-State([object]$Target, [object[]]$Paths, [object]$Configuration) {
    $reachable = @($Paths | Where-Object { $_.Reachable })
    if ($reachable.Count -eq 0) { $Target.Reachable = $false; return }
    $Target.Reachable = $true
    foreach ($name in $Target.Order) {
        $root = $Target.Roots[$name]
        if ($Configuration.MustJoin) {
            $root.Initialized = @($reachable | Where-Object { -not $_.Roots[$name].Initialized }).Count -eq 0
        }
        else {
            $root.Initialized = @($reachable | Where-Object { $_.Roots[$name].Initialized }).Count -ne 0
        }
        $root.Poisoned = @($reachable | Where-Object { $_.Roots[$name].Poisoned }).Count -ne 0
        $root.Generation = [long](@($reachable | ForEach-Object { $_.Roots[$name].Generation } | Measure-Object -Maximum).Maximum)
    }
    foreach ($path in $Paths) {
        foreach ($diagnostic in $path.Diagnostics) {
            if ((Compact $Target.Diagnostics) -notlike "*$(Compact $diagnostic)*") { $Target.Diagnostics.Add((Copy-Value $diagnostic)) }
        }
    }
    $Target.Operations = [long](@($Paths | ForEach-Object { $_.Operations } | Measure-Object -Maximum).Maximum)
    $Target.Exhausted = @($Paths | Where-Object { $_.Exhausted }).Count -ne 0
}

function Execute-Operations([object]$State, [object[]]$Operations, [object]$Configuration) {
    foreach ($operation in $Operations) {
        if (-not $State.Reachable -or -not (Charge $State)) { break }
        $op = [string]$operation.op
        $name = [string]$operation.root
        if ($op -ceq "read" -or $op -ceq "own" -or $op -ceq "take") {
            Use-Root $State $name $op $Configuration
        }
        elseif ($op -ceq "partial_take") {
            if ($Configuration.PartialTakeRejected) { Diagnose $State "O4006" $name }
            else { Use-Root $State $name "take" $Configuration }
        }
        elseif ($op -ceq "assign") {
            $root = $State.Roots[$name]
            if ($null -eq $root -or -not $root.Mutable) { Diagnose $State "O4007" $name; continue }
            if (-not $root.Initialized -and -not $Configuration.MovedVarReinitializes) { Diagnose $State "O4001" $name; continue }
            if ($root.Initialized -and -not $root.Copy) {
                $State.Cleanup.Add("replace_drop:$name`:$($root.Generation)")
                $State.Terminals.Add("drop:$name`:$($root.Generation)")
            }
            $root.Generation++
            $root.Initialized = $true
            $root.Poisoned = $false
        }
        elseif ($op -ceq "branch") {
            $paths = foreach ($path in @($operation.paths)) {
                $branch = Copy-State $State
                Execute-Operations $branch @($path) $Configuration
                $branch
            }
            Join-State $State @($paths) $Configuration
        }
        elseif ($op -ceq "optional") {
            $skipped = Copy-State $State
            $evaluated = Copy-State $State
            Execute-Operations $evaluated @($operation.body) $Configuration
            Join-State $State @($skipped, $evaluated) $Configuration
        }
        elseif ($op -ceq "terminate") {
            $State.Reachable = $false
        }
        elseif ($op -ceq "close") {
            $names = @($State.Order)
            if ($Configuration.ReverseCleanup) { [array]::Reverse($names) }
            foreach ($rootName in $names) {
                $root = $State.Roots[$rootName]
                if ($root.Initialized -and -not $root.Copy) {
                    $State.Cleanup.Add("drop:$rootName`:$($root.Generation)")
                    $State.Terminals.Add("drop:$rootName`:$($root.Generation)")
                    $root.Initialized = $false
                }
            }
        }
        else { throw "Unknown affine operation: $op" }
    }
}

function Evaluate-Case([object]$Case, [object]$Configuration) {
    $state = New-State $Case
    Execute-Operations $state @($Case.operations) $Configuration
    $rootStates = foreach ($name in $state.Order) {
        $root = $state.Roots[$name]
        [pscustomobject][ordered]@{ name = $name; initialized = [bool]$root.Initialized; generation = [long]$root.Generation }
    }
    [pscustomobject][ordered]@{
        id = [string]$Case.id
        build_accepted = $state.Diagnostics.Count -eq 0
        reachable = [bool]$state.Reachable
        diagnostics = @($state.Diagnostics | Sort-Object code, root)
        roots = @($rootStates)
        cleanup = @($state.Cleanup)
        terminals = @($state.Terminals)
        operations = [long]$state.Operations
    }
}

function Evaluate-All([object]$InputFixture, [object]$Configuration) {
    [pscustomobject][ordered]@{
        schema = "anvl-independent-affine-results/1"
        decision_hash = [string]$InputFixture.decision_hash
        results = @($InputFixture.cases | ForEach-Object { Evaluate-Case $_ $Configuration })
    }
}

$configuration = New-Configuration
$result = Evaluate-All $fixture $configuration
$normalized = Compact $result
if ($normalized -cne (Compact (Evaluate-All $fixture $configuration))) { throw "Independent affine model is nondeterministic." }
if ($Emit) { Write-Output ($result | ConvertTo-Json -Depth 100); exit 0 }

$reversed = Copy-Value $fixture
$joinCase = @($reversed.cases | Where-Object { $_.id -ceq "must-join" })[0]
[array]::Reverse($joinCase.operations[0].paths)
if ((Compact (Evaluate-Case $joinCase $configuration)) -cne (Compact (@($result.results | Where-Object { $_.id -ceq "must-join" })[0]))) {
    throw "Branch-order metamorphic check failed."
}

$copyNoise = Copy-Value $fixture
$target = @($copyNoise.cases | Where-Object { $_.id -ceq "must-join" })[0]
$target.roots += [pscustomobject]@{ name = "irrelevant"; mutable = $false; copy = $true; initialized = $true }
$noisy = Evaluate-Case $target $configuration
$baseline = @($result.results | Where-Object { $_.id -ceq "must-join" })[0]
if ((Compact $noisy.diagnostics) -cne (Compact $baseline.diagnostics) -or $noisy.build_accepted -ne $baseline.build_accepted) {
    throw "Irrelevant-Copy-root metamorphic check failed."
}

foreach ($mutation in @("copy_take", "join", "reinitialize", "partial", "marker", "cleanup")) {
    $mutated = New-Configuration
    switch ($mutation) {
        "copy_take" { $mutated.CopyTakePreserves = $false }
        "join" { $mutated.MustJoin = $false }
        "reinitialize" { $mutated.MovedVarReinitializes = $false }
        "partial" { $mutated.PartialTakeRejected = $false }
        "marker" { $mutated.MarkerRequired = $false }
        "cleanup" { $mutated.ReverseCleanup = $false }
    }
    if ($normalized -ceq (Compact (Evaluate-All $fixture $mutated))) { throw "$mutation mutation was not detected." }
}

if (-not (Test-Path -LiteralPath $expectedPath -PathType Leaf)) { throw "Missing independent affine results." }
$expected = Compact (Get-Content -Raw -LiteralPath $expectedPath | ConvertFrom-Json -Depth 100)
if ($normalized -cne $expected) { throw "Independent affine model mismatch." }
Write-Host "Independent affine model verified: $(@($fixture.cases).Count) cases, two metamorphics, and six mutation classes."
