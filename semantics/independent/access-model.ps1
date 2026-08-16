param([switch]$Emit)

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$fixturePath = Join-Path $PSScriptRoot "fixtures/access-flow.json"
$expectedPath = Join-Path $PSScriptRoot "fixtures/access-flow.expected.json"
$decisionPath = Join-Path $repoRoot "spec/decisions/0025-bounded-second-class-access.md"
$fixture = Get-Content -Raw -LiteralPath $fixturePath | ConvertFrom-Json -Depth 100
$decisionHash = "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath $decisionPath).Hash.ToLowerInvariant())"
if ([string]$fixture.decision_hash -cne $decisionHash) { throw "Independent access fixture uses stale Decision 0025 authority." }

function Compact([object]$Value) {
    $Value | ConvertTo-Json -Compress -Depth 100
}

function Copy-Value([object]$Value) {
    $Value | ConvertTo-Json -Depth 100 | ConvertFrom-Json -Depth 100
}

function New-Configuration {
    [pscustomobject]@{
        SharedSharedAllowed = $true
        ExclusiveConflicts = $true
        DistinctFieldsDisjoint = $true
        KnownIndicesDisjoint = $true
        UnknownIndicesOverlap = $true
        FullCallCopyRead = $true
        ReadMutationRejected = $true
        AffineEscapeRejected = $true
        ReleaseWorks = $true
    }
}

function New-State([object]$Case) {
    [pscustomobject]@{
        Active = [Collections.Generic.List[object]]::new()
        Diagnostics = [Collections.Generic.List[object]]::new()
        Operations = 0L
        Limit = [long]$Case.max_operations
        Exhausted = $false
    }
}

function Charge([object]$State) {
    if ($State.Exhausted) { return $false }
    if ($State.Operations -ge $State.Limit) {
        $State.Exhausted = $true
        $State.Active.Clear()
        $State.Diagnostics.Clear()
        $State.Diagnostics.Add([pscustomobject][ordered]@{ code = "T3007" })
        return $false
    }
    $State.Operations++
    return $true
}

function Places-Overlap([object]$Left, [object]$Right, [object]$Configuration) {
    if ([string]$Left.root -cne [string]$Right.root) { return $false }
    $leftSegments = @($Left.segments)
    $rightSegments = @($Right.segments)
    $common = [Math]::Min($leftSegments.Count, $rightSegments.Count)
    for ($index = 0; $index -lt $common; $index++) {
        $left = $leftSegments[$index]
        $right = $rightSegments[$index]
        if ([string]$left.kind -ceq "field" -and [string]$right.kind -ceq "field" -and
            [string]$left.value -cne [string]$right.value -and $Configuration.DistinctFieldsDisjoint) {
            return $false
        }
        if ([string]$left.kind -ceq "index" -and [string]$right.kind -ceq "index") {
            $leftKnown = $null -ne $left.value
            $rightKnown = $null -ne $right.value
            if ($leftKnown -and $rightKnown -and [long]$left.value -ne [long]$right.value -and $Configuration.KnownIndicesDisjoint) {
                return $false
            }
            if ((-not $leftKnown -or -not $rightKnown) -and -not $Configuration.UnknownIndicesOverlap) {
                return $false
            }
        }
    }
    return $true
}

function Begin-Access([object]$State, [object]$Operation, [object]$Configuration) {
    if ([bool]$Operation.copy -and [string]$Operation.mode -ceq "read" -and -not $Configuration.FullCallCopyRead) {
        return
    }
    foreach ($prior in $State.Active) {
        $exclusive = [string]$prior.mode -ceq "inout" -or [string]$Operation.mode -ceq "inout"
        if (-not $exclusive -and $Configuration.SharedSharedAllowed) { continue }
        if ($exclusive -and -not $Configuration.ExclusiveConflicts) { continue }
        if (Places-Overlap $prior.place $Operation.place $Configuration) {
            $State.Diagnostics.Add([pscustomobject][ordered]@{
                code = "O4004"
                prior_mode = [string]$prior.mode
                prior_place = [string]$prior.label
                later_mode = [string]$Operation.mode
                later_place = [string]$Operation.label
            })
            return
        }
    }
    $State.Active.Add([pscustomobject]@{
        mode = [string]$Operation.mode
        place = Copy-Value $Operation.place
        label = [string]$Operation.label
    })
}

function Execute-Case([object]$Case, [object]$Configuration) {
    $state = New-State $Case
    foreach ($operation in @($Case.operations)) {
        if (-not (Charge $state)) { break }
        switch -CaseSensitive ([string]$operation.op) {
            "begin" { Begin-Access $state $operation $Configuration }
            "release" {
                if ($Configuration.ReleaseWorks) {
                    $count = [Math]::Min([int]$operation.count, $state.Active.Count)
                    if ($count -gt 0) { $state.Active.RemoveRange($state.Active.Count - $count, $count) }
                }
            }
            "bounds_fail" { }
            "mutate_read" {
                if ($Configuration.ReadMutationRejected) {
                    $state.Diagnostics.Add([pscustomobject][ordered]@{ code = "O4003" })
                }
            }
            "escape_affine" {
                if ($Configuration.AffineEscapeRejected) {
                    $state.Diagnostics.Add([pscustomobject][ordered]@{ code = "O4005" })
                }
            }
            default { throw "Unknown access operation: $($operation.op)" }
        }
    }
    [pscustomobject][ordered]@{
        id = [string]$Case.id
        build_accepted = $state.Diagnostics.Count -eq 0
        diagnostics = @($state.Diagnostics)
        active_count = [long]$state.Active.Count
        operations = [long]$state.Operations
    }
}

function Evaluate-All([object]$InputFixture, [object]$Configuration) {
    [pscustomobject][ordered]@{
        schema = "anvl-independent-access-results/1"
        decision_hash = [string]$InputFixture.decision_hash
        results = @($InputFixture.cases | ForEach-Object { Execute-Case $_ $Configuration })
    }
}

$configuration = New-Configuration
$result = Evaluate-All $fixture $configuration
$normalized = Compact $result
if ($normalized -cne (Compact (Evaluate-All $fixture $configuration))) { throw "Independent access model is nondeterministic." }
if ($Emit) { Write-Output ($result | ConvertTo-Json -Depth 100); exit 0 }

$reordered = Copy-Value $fixture
$disjoint = @($reordered.cases | Where-Object { $_.id -ceq "distinct-fields" })[0]
[array]::Reverse($disjoint.operations)
$baseline = @($result.results | Where-Object { $_.id -ceq "distinct-fields" })[0]
if ((Compact (Execute-Case $disjoint $configuration)) -cne (Compact $baseline)) {
    throw "Disjoint-access-order metamorphic check failed."
}

$renamed = Copy-Value $fixture
$same = @($renamed.cases | Where-Object { $_.id -ceq "copy-read-full-call" })[0]
foreach ($operation in $same.operations) {
    if ($null -ne $operation.place) { $operation.place.root = "renamed" }
}
$renamedResult = Execute-Case $same $configuration
$sameBaseline = @($result.results | Where-Object { $_.id -ceq "copy-read-full-call" })[0]
if ((Compact $renamedResult.diagnostics) -cne (Compact $sameBaseline.diagnostics) -or
    $renamedResult.build_accepted -ne $sameBaseline.build_accepted) {
    throw "Place-renaming metamorphic check failed."
}

foreach ($mutation in @("shared", "exclusive", "fields", "known", "unknown", "copy", "mutation", "escape", "release")) {
    $mutated = New-Configuration
    switch ($mutation) {
        "shared" { $mutated.SharedSharedAllowed = $false }
        "exclusive" { $mutated.ExclusiveConflicts = $false }
        "fields" { $mutated.DistinctFieldsDisjoint = $false }
        "known" { $mutated.KnownIndicesDisjoint = $false }
        "unknown" { $mutated.UnknownIndicesOverlap = $false }
        "copy" { $mutated.FullCallCopyRead = $false }
        "mutation" { $mutated.ReadMutationRejected = $false }
        "escape" { $mutated.AffineEscapeRejected = $false }
        "release" { $mutated.ReleaseWorks = $false }
    }
    if ($normalized -ceq (Compact (Evaluate-All $fixture $mutated))) { throw "$mutation mutation was not detected." }
}

if (-not (Test-Path -LiteralPath $expectedPath -PathType Leaf)) { throw "Missing independent access results." }
$expected = Compact (Get-Content -Raw -LiteralPath $expectedPath | ConvertFrom-Json -Depth 100)
if ($normalized -cne $expected) { throw "Independent access model mismatch." }
Write-Host "Independent access model verified: $(@($fixture.cases).Count) cases, two metamorphics, and nine mutation classes."
