param([switch]$Emit)

$ErrorActionPreference = "Stop"
$fixturePath = Join-Path $PSScriptRoot "fixtures/patterns.json"
$expectedPath = Join-Path $PSScriptRoot "fixtures/patterns.expected.json"
$fixture = Get-Content -Raw -LiteralPath $fixturePath | ConvertFrom-Json -Depth 100

function Copy-Value([object]$Value) {
    $Value | ConvertTo-Json -Depth 100 | ConvertFrom-Json -Depth 100
}

function Compact([object]$Value) {
    $Value | ConvertTo-Json -Compress -Depth 100
}

function Limit-Diagnostic([string]$Resource, [long]$Limit, [long]$Attempted) {
    [pscustomobject][ordered]@{
        code = "T3007"
        detail = [pscustomobject][ordered]@{ resource = $Resource; limit = $Limit; attempted = $Attempted }
    }
}

function Evaluate-Case([object]$Case) {
    $diagnostics = [Collections.Generic.List[object]]::new()
    $covered = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    $steps = 0L
    $maximumCells = 0L
    $witnessNodes = 0L
    $wildcardCovered = $false
    $stopped = $false

    if ([long]$Case.depth -gt [long]$Case.limits.pattern_depth) {
        $diagnostics.Add((Limit-Diagnostic "pattern_depth" ([long]$Case.limits.pattern_depth) ([long]$Case.depth)))
        $stopped = $true
    }

    foreach ($arm in @($Case.arms)) {
        if ($stopped) { break }
        $attemptedStep = $steps + 1
        if ($attemptedStep -gt [long]$Case.limits.specialization_steps) {
            $diagnostics.Clear()
            $diagnostics.Add((Limit-Diagnostic "specialization_steps" ([long]$Case.limits.specialization_steps) $attemptedStep))
            $stopped = $true
            break
        }
        $steps = $attemptedStep
        $cells = 1L + [long]@($arm.values).Count + [long]$covered.Count
        $maximumCells = [Math]::Max($maximumCells, $cells)
        if ($cells -gt [long]$Case.limits.live_matrix_cells) {
            $diagnostics.Clear()
            $diagnostics.Add((Limit-Diagnostic "live_matrix_cells" ([long]$Case.limits.live_matrix_cells) $cells))
            $stopped = $true
            break
        }
        if (-not [bool]$arm.valid) {
            $diagnostics.Add([pscustomobject][ordered]@{ code = [string]$arm.error_code; detail = [string]$arm.label })
            $stopped = $true
            break
        }

        if ([bool]$arm.wildcard) {
            $useful = -not $wildcardCovered
            if ($null -ne $Case.domain) {
                $useful = @($Case.domain | Where-Object { -not $covered.Contains([string]$_) }).Count -ne 0
            }
        }
        else {
            $useful = @($arm.values | Where-Object { -not $covered.Contains([string]$_) }).Count -ne 0
        }
        if (-not $useful) {
            $diagnostics.Add([pscustomobject][ordered]@{ code = "T3021"; detail = [string]$arm.label })
        }
        elseif (-not [bool]$arm.guarded) {
            if ([bool]$arm.wildcard) {
                $wildcardCovered = $true
                if ($null -ne $Case.domain) { foreach ($value in @($Case.domain)) { $null = $covered.Add([string]$value) } }
            }
            else { foreach ($value in @($arm.values)) { $null = $covered.Add([string]$value) } }
        }
    }

    if (-not $stopped) {
        $witness = $null
        if ($null -eq $Case.domain) {
            if (-not $wildcardCovered) { $witness = [string]$Case.open_witness }
        }
        else {
            foreach ($value in @($Case.domain)) {
                if (-not $covered.Contains([string]$value)) { $witness = [string]$value; break }
            }
        }
        if ($null -ne $witness) {
            $property = $Case.witness_nodes.PSObject.Properties[$witness]
            $attemptedNodes = if ($null -eq $property) { 1L } else { [long]$property.Value }
            if ($attemptedNodes -gt [long]$Case.limits.witness_nodes) {
                $diagnostics.Clear()
                $diagnostics.Add((Limit-Diagnostic "witness_nodes" ([long]$Case.limits.witness_nodes) $attemptedNodes))
                $stopped = $true
            }
            else {
                $witnessNodes = $attemptedNodes
                $diagnostics.Add([pscustomobject][ordered]@{ code = "T3020"; detail = $witness })
            }
        }
    }

    [pscustomobject][ordered]@{
        id = [string]$Case.id
        build_accepted = $diagnostics.Count -eq 0
        diagnostics = @($diagnostics)
        metrics = [pscustomobject][ordered]@{
            specialization_steps = $steps
            maximum_live_matrix_cells = $maximumCells
            witness_nodes = $witnessNodes
        }
    }
}

function Evaluate-All([object]$InputFixture) {
    [pscustomobject][ordered]@{
        schema = "anvl-independent-pattern-results/1"
        results = @($InputFixture.cases | ForEach-Object { Evaluate-Case $_ })
    }
}

$result = Evaluate-All $fixture
$first = Compact $result
if ($first -cne (Compact (Evaluate-All $fixture))) { throw "Independent pattern model is nondeterministic." }
if ($Emit) { Write-Output ($result | ConvertTo-Json -Depth 100); exit 0 }

$metamorphic = Copy-Value $fixture
$complete = @($metamorphic.cases | Where-Object { $_.id -ceq "closed-exhaustive" })[0]
[array]::Reverse($complete.arms)
$completeExpected = @($result.results | Where-Object { $_.id -ceq "closed-exhaustive" })[0]
if ((Compact (Evaluate-Case $complete)) -cne (Compact $completeExpected)) {
    throw "Disjoint-arm-order metamorphic check failed."
}

$fieldOrder = Copy-Value $fixture
$fieldCase = @($fieldOrder.cases | Where-Object { $_.id -ceq "unreachable-after-wildcard" })[0]
$wild = $fieldCase.arms[0]
$wild.values = @($wild.values | Sort-Object -Descending)
$fieldExpected = @($result.results | Where-Object { $_.id -ceq "unreachable-after-wildcard" })[0]
if ((Compact (Evaluate-Case $fieldCase)) -cne (Compact $fieldExpected)) {
    throw "Field-order metamorphic check failed."
}

foreach ($mutation in @("constructor", "guard", "order", "witness", "poison", "counter")) {
    $changed = Copy-Value $fixture
    switch ($mutation) {
        "constructor" { @($changed.cases | Where-Object { $_.id -ceq "nested-witness" })[0].arms[0].values = @("Maybe::Some(false)") }
        "guard" { @($changed.cases | Where-Object { $_.id -ceq "guard-does-not-cover" })[0].arms[0].guarded = $false }
        "order" { [array]::Reverse(@($changed.cases | Where-Object { $_.id -ceq "declaration-order-witness" })[0].domain) }
        "witness" { @($changed.cases | Where-Object { $_.id -ceq "nested-witness" })[0].witness_nodes."Maybe::Some(false)" = 1 }
        "poison" { @($changed.cases | Where-Object { $_.id -ceq "poison-suppresses-coverage" })[0].arms[0].valid = $true }
        "counter" { @($changed.cases | Where-Object { $_.id -ceq "specialization-limit" })[0].limits.specialization_steps = 2 }
    }
    if ($first -ceq (Compact (Evaluate-All $changed))) { throw "$mutation mutation was not detected." }
}

if (-not (Test-Path -LiteralPath $expectedPath -PathType Leaf)) { throw "Missing independent pattern results." }
$expected = Compact (Get-Content -Raw -LiteralPath $expectedPath | ConvertFrom-Json -Depth 100)
if ($first -cne $expected) { throw "Independent pattern model mismatch." }
Write-Host "Independent pattern model verified: $(@($fixture.cases).Count) cases, two metamorphics, and six mutation classes."
