param([switch]$Emit)

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$fixturePath = Join-Path $PSScriptRoot "fixtures/effect-contract-resource.json"
$expectedPath = Join-Path $PSScriptRoot "fixtures/effect-contract-resource.expected.json"
$decisionPath = Join-Path $repoRoot "spec/decisions/0026-bounded-closed-effects-contracts-resources.md"
$fixture = Get-Content -Raw -LiteralPath $fixturePath | ConvertFrom-Json -Depth 100
$decisionHash = "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath $decisionPath).Hash.ToLowerInvariant())"
if ([string]$fixture.decision_hash -cne $decisionHash) { throw "Independent effect fixture uses stale Decision 0026 authority." }

function Compact([object]$Value) { $Value | ConvertTo-Json -Compress -Depth 100 }
function Copy-Value([object]$Value) { $Value | ConvertTo-Json -Depth 100 | ConvertFrom-Json -Depth 100 }
function Ordered-Effects([object[]]$Effects) {
    @("alloc", "io", "panic") | Where-Object { $Effects -ccontains $_ }
}
function Union-Effects([object[]]$Left, [object[]]$Right) {
    Ordered-Effects @($Left + $Right)
}
function Difference-Effects([object[]]$Left, [object[]]$Right) {
    Ordered-Effects @($Left | Where-Object { $Right -cnotcontains $_ })
}
function Charge([object]$State, [long]$Maximum) {
    if ($State.exhausted) { return $false }
    if ($State.operations -ge $Maximum) {
        $State.exhausted = $true
        return $false
    }
    $State.operations++
    return $true
}

function New-Configuration {
    [pscustomobject]@{
        Transitive = $true
        ExplicitBoundary = $true
        ContractPanic = $true
        ContractPrecedence = $true
        ContractTotality = $true
        ContractScopeOrder = $true
        ResourceSeparation = $true
        Inclusion = $true
        FailClosed = $true
    }
}

function Evaluate-Case([object]$Case, [object]$Configuration) {
    $diagnostics = [Collections.Generic.List[object]]::new()
    $statuses = [Collections.Generic.List[object]]::new()
    $resources = [Collections.Generic.List[object]]::new()
    $summaries = @{}
    $state = [pscustomobject]@{ operations = 0L; exhausted = $false }

    foreach ($function in @($Case.functions)) {
        $summaries[[string]$function.name] = @(Ordered-Effects @($function.direct))
        if ([bool]$function.public -and [string]$function.clause -ceq "omitted") {
            $diagnostics.Add([pscustomobject][ordered]@{ function = [string]$function.name; code = "E5003"; reason = "missing_public_clause" })
        } elseif ([string]$function.clause -ceq "unknown") {
            $diagnostics.Add([pscustomobject][ordered]@{ function = [string]$function.name; code = "E5003"; reason = "unknown_effect" })
        } elseif ([string]$function.clause -ceq "duplicate") {
            $diagnostics.Add([pscustomobject][ordered]@{ function = [string]$function.name; code = "E5003"; reason = "duplicate_effect" })
        }
        $sawEnsures = $false
        foreach ($contract in @($function.contracts)) {
            if ([string]$contract.phase -ceq "ensures") { $sawEnsures = $true }
            if ($Configuration.ContractScopeOrder -and [string]$contract.phase -ceq "requires" -and $sawEnsures) {
                $diagnostics.Add([pscustomobject][ordered]@{ function = [string]$function.name; code = "C6002"; reason = "phase_order" })
                continue
            }
            if ($Configuration.ContractScopeOrder -and [string]$contract.phase -ceq "requires" -and [bool]$contract.result_reference) {
                $diagnostics.Add([pscustomobject][ordered]@{ function = [string]$function.name; code = "C6002"; reason = "result_scope" })
                continue
            }
            if ([bool]$contract.call) {
                $diagnostics.Add([pscustomobject][ordered]@{ function = [string]$function.name; code = "E5002"; reason = "call" })
                continue
            }
            if ($Configuration.ContractTotality -and [bool]$contract.partial -and -not [bool]$contract.proof_safe) {
                $diagnostics.Add([pscustomobject][ordered]@{ function = [string]$function.name; code = "E5002"; reason = "partial_operator" })
                continue
            }
            $status = if ([bool]$contract.proof_safe -and $contract.truth -eq $true) { "proved" } else { "checked" }
            $statuses.Add([pscustomobject][ordered]@{ function = [string]$function.name; phase = [string]$contract.phase; status = $status })
        }
        foreach ($resource in @($function.resources)) {
            $fallibility = if ($Configuration.ResourceSeparation) { [string]$resource.fallibility } else { "panic" }
            $resources.Add([pscustomobject][ordered]@{ function = [string]$function.name; origin = [string]$resource.origin; fallibility = $fallibility })
        }
    }

    $changed = $true
    while ($changed -and -not $state.exhausted) {
        $changed = $false
        foreach ($function in @($Case.functions | Sort-Object name)) {
            if (-not (Charge $state ([long]$Case.max_operations))) { break }
            $inferred = @(Ordered-Effects @($function.direct))
            foreach ($calleeName in @($function.calls)) {
                if (-not (Charge $state ([long]$Case.max_operations))) { break }
                $callee = @($Case.functions | Where-Object { [string]$_.name -ceq [string]$calleeName })[0]
                $calleeEffects = if ($Configuration.ExplicitBoundary -and [string]$callee.clause -cne "omitted") {
                    @($callee.declared)
                } elseif ($Configuration.Transitive) {
                    @($summaries[[string]$callee.name])
                } else {
                    @($callee.direct)
                }
                $inferred = @(Union-Effects $inferred $calleeEffects)
            }
            if ((Compact $summaries[[string]$function.name]) -cne (Compact $inferred)) {
                $summaries[[string]$function.name] = $inferred
                $changed = $true
            }
        }
    }

    if ($state.exhausted -and $Configuration.FailClosed) {
        $diagnostics.Clear()
        $diagnostics.Add([pscustomobject][ordered]@{ function = "type-check"; code = "T3007"; reason = "operations" })
        $summaryRows = @($Case.functions | Sort-Object name | ForEach-Object { [pscustomobject][ordered]@{ name = [string]$_.name; effects = $null } })
    } else {
        foreach ($function in @($Case.functions)) {
            $inferred = @($summaries[[string]$function.name])
            if (@($function.contracts).Count -gt 0 -and $Configuration.ContractPanic) {
                $inferred = @(Union-Effects $inferred @("panic"))
            }
            if ([string]$function.clause -cne "omitted") {
                $declared = @(Ordered-Effects @($function.declared))
                if (@($function.contracts).Count -gt 0 -and $Configuration.ContractPrecedence -and $declared -cnotcontains "panic") {
                    $diagnostics.Add([pscustomobject][ordered]@{ function = [string]$function.name; code = "C6001"; reason = "contract_panic" })
                } else {
                    $body = if (@($function.contracts).Count -gt 0 -and $Configuration.ContractPrecedence) { @(Difference-Effects $inferred @("panic")) } else { $inferred }
                    $excess = @(Difference-Effects $body $declared)
                    if ($excess.Count -gt 0) {
                        $diagnostics.Add([pscustomobject][ordered]@{ function = [string]$function.name; code = "E5001"; reason = "declared_upper_bound" })
                    }
                }
                $summaries[[string]$function.name] = $declared
            } else {
                $summaries[[string]$function.name] = $inferred
            }
        }
        if ($Configuration.Inclusion) {
            foreach ($inclusion in @($Case.inclusions)) {
                if (@(Difference-Effects @($summaries[[string]$inclusion.function]) @($inclusion.allowed)).Count -gt 0) {
                    $diagnostics.Add([pscustomobject][ordered]@{ function = [string]$inclusion.function; code = "E5001"; reason = "function_effect_inclusion" })
                }
            }
        }
        $summaryRows = @($Case.functions | Sort-Object name | ForEach-Object { [pscustomobject][ordered]@{ name = [string]$_.name; effects = @(Ordered-Effects @($summaries[[string]$_.name])) } })
    }
    $diagnosticRows = @($diagnostics | Sort-Object function, code, reason)
    [pscustomobject][ordered]@{
        id = [string]$Case.id
        build_accepted = -not $state.exhausted -and $diagnosticRows.Count -eq 0
        summaries = $summaryRows
        diagnostics = $diagnosticRows
        contracts = @($statuses)
        resources = @($resources)
    }
}

function Evaluate-All([object]$InputFixture, [object]$Configuration) {
    [pscustomobject][ordered]@{
        schema = "anvl-independent-effect-contract-resource-results/1"
        decision_hash = [string]$InputFixture.decision_hash
        results = @($InputFixture.cases | ForEach-Object { Evaluate-Case $_ $Configuration })
    }
}

$configuration = New-Configuration
$result = Evaluate-All $fixture $configuration
$normalized = Compact $result
if ($normalized -cne (Compact (Evaluate-All $fixture $configuration))) { throw "Independent effect model is nondeterministic." }
if ($Emit) { Write-Output ($result | ConvertTo-Json -Depth 100); exit 0 }

$permuted = Copy-Value $fixture
[array]::Reverse($permuted.cases[0].functions)
if ((Compact (Evaluate-Case $permuted.cases[0] $configuration)) -cne (Compact $result.results[0])) {
    throw "Function-order metamorphic check failed."
}

foreach ($mutation in @("transitive", "explicit", "panic", "precedence", "totality", "scope", "resource", "inclusion", "limit")) {
    $mutated = New-Configuration
    switch ($mutation) {
        "transitive" { $mutated.Transitive = $false }
        "explicit" { $mutated.ExplicitBoundary = $false }
        "panic" { $mutated.ContractPanic = $false }
        "precedence" { $mutated.ContractPrecedence = $false }
        "totality" { $mutated.ContractTotality = $false }
        "scope" { $mutated.ContractScopeOrder = $false }
        "resource" { $mutated.ResourceSeparation = $false }
        "inclusion" { $mutated.Inclusion = $false }
        "limit" { $mutated.FailClosed = $false }
    }
    if ($normalized -ceq (Compact (Evaluate-All $fixture $mutated))) { throw "$mutation mutation was not detected." }
}

if (-not (Test-Path -LiteralPath $expectedPath -PathType Leaf)) { throw "Missing independent effect results." }
$expected = Compact (Get-Content -Raw -LiteralPath $expectedPath | ConvertFrom-Json -Depth 100)
if ($normalized -cne $expected) { throw "Independent effect model mismatch." }
Write-Host "Independent effect/contract/resource model verified: $(@($fixture.cases).Count) cases, one metamorphic, and nine mutation classes."
