param([switch]$Emit)
$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$registryPath = Join-Path $repoRoot "spec/operators.json"
$fixturePath = Join-Path $PSScriptRoot "fixtures/operators.current-0048.json"
$expectedPath = Join-Path $PSScriptRoot "fixtures/operators.current-0048.expected.json"
$registry = Get-Content -Raw -LiteralPath $registryPath | ConvertFrom-Json -Depth 40
$fixture = Get-Content -Raw -LiteralPath $fixturePath | ConvertFrom-Json -Depth 40
$primitiveFamilyCache = @{}

$registryHash = "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath $registryPath).Hash.ToLowerInvariant())"
if ($registryHash -cne [string]$fixture.operator_registry_hash) { throw "Independent operator fixture uses stale authority." }

function Has-Property([object]$Value, [string]$Name) {
    $null -ne $Value -and $Value.PSObject.Properties.Name -ccontains $Name
}

function Type-Key([object]$Type) {
    $Type | ConvertTo-Json -Compress -Depth 40
}

function Type-Equal([object]$Left, [object]$Right) {
    if ($Left -is [string] -and $Right -is [string]) { return [string]$Left -ceq [string]$Right }
    (Type-Key $Left) -ceq (Type-Key $Right)
}

function Primitive-In-Family([string]$Primitive, [string]$Family) {
    $key = "$Primitive|$Family"
    if ($primitiveFamilyCache.ContainsKey($key)) { return [bool]$primitiveFamilyCache[$key] }
    $binding = $registry.type_families.PSObject.Properties[$Family].Value
    if (@($binding.primitive_members) -ccontains $Primitive) { $primitiveFamilyCache[$key] = $true; return $true }
    foreach ($nested in @($binding.union_of | Where-Object { $null -ne $_ })) {
        if (Primitive-In-Family $Primitive ([string]$nested)) { $primitiveFamilyCache[$key] = $true; return $true }
    }
    $primitiveFamilyCache[$key] = $false
    return $false
}

function Is-Numeric([object]$Type) {
    $Type -is [string] -and (Primitive-In-Family ([string]$Type) "numeric")
}

function Substitute-Type([object]$Type, [object[]]$Arguments) {
    if (Has-Property $Type "parameter") { return $Arguments[[int]$Type.parameter] }
    if (Has-Property $Type "tuple") {
        return [pscustomobject][ordered]@{ tuple = @($Type.tuple | ForEach-Object { Substitute-Type $_ $Arguments }) }
    }
    if (Has-Property $Type "array") {
        return [pscustomobject][ordered]@{ array = Substitute-Type $Type.array $Arguments }
    }
    if (Has-Property $Type "nominal") {
        return [pscustomobject][ordered]@{ nominal = [string]$Type.nominal; arguments = @($Type.arguments | ForEach-Object { Substitute-Type $_ $Arguments }) }
    }
    return $Type
}

function Type-In-Family([object]$Type, [string]$Family, [Collections.Generic.HashSet[string]]$Visiting) {
    if ($Type -is [string]) { return Primitive-In-Family ([string]$Type) $Family }
    if ($Family -cne "equality_comparable") { return $false }
    if (Has-Property $Type "function") { return $false }
    if (Has-Property $Type "tuple") {
        foreach ($element in $Type.tuple) {
            if (-not (Type-In-Family $element $Family $Visiting)) { return $false }
        }
        return $true
    }
    if (Has-Property $Type "array") { return Type-In-Family $Type.array $Family $Visiting }
    if (Has-Property $Type "nominal") {
        $definition = @($fixture.definitions | Where-Object { $_.name -ceq [string]$Type.nominal })
        if ($definition.Count -ne 1 -or [bool]$definition[0].excluded -or [int]$definition[0].arity -ne @($Type.arguments).Count) { return $false }
        $key = Type-Key $Type
        if (-not $Visiting.Add($key)) { return $false }
        foreach ($field in $definition[0].fields) {
            if (-not (Type-In-Family (Substitute-Type $field @($Type.arguments)) $Family $Visiting)) { $null = $Visiting.Remove($key); return $false }
        }
        $null = $Visiting.Remove($key)
        return $true
    }
    return $false
}

function Constraint-Accepts([object]$Constraint, [object]$Actual, [object[]]$Operands) {
    if (Has-Property $Constraint "exact") { return $Actual -is [string] -and [string]$Actual -ceq [string]$Constraint.exact }
    if (Has-Property $Constraint "family") { return Type-In-Family $Actual ([string]$Constraint.family) ([Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)) }
    if (Has-Property $Constraint "same_type_as") { return Type-Equal $Actual $Operands[[int]$Constraint.same_type_as] }
    throw "Unknown operator constraint."
}

function Constraint-Accepts-Primitive([object]$Constraint, [object]$Actual) {
    if ($Actual -isnot [string]) { return $false }
    if (Has-Property $Constraint "exact") { return [string]$Actual -ceq [string]$Constraint.exact }
    if (Has-Property $Constraint "family") { return Primitive-In-Family ([string]$Actual) ([string]$Constraint.family) }
    return $false
}

function Failure-Applies([string]$Mode, [object[]]$Operands) {
    $definition = $registry.failure_modes.PSObject.Properties[$Mode].Value
    if ($null -eq $definition) { return $false }
    if (Has-Property $definition "family") {
        $index = if (Has-Property $definition "operand") { [int]$definition.operand } else { 0 }
        if (-not (Type-In-Family $Operands[$index] ([string]$definition.family) ([Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)))) { return $false }
    }
    if ((Has-Property $definition "left_family") -and -not (Type-In-Family $Operands[0] ([string]$definition.left_family) ([Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)))) { return $false }
    return $true
}

function Evaluate-Operator([string]$Id, [string]$Symbol, [object[]]$Operands) {
    $bindings = @($registry.operators | Where-Object { @($_.operands).Count -eq $Operands.Count -and @($_.symbols) -ccontains $Symbol })
    $result = [ordered]@{ id = $Id; outcome = "error"; result = $null; diagnostic = "T3040"; evaluation = $null; failures = @(); const_eligible = $null }
    if ($bindings.Count -ne 1) { return [pscustomobject]$result }
    $binding = $bindings[0]
    $mismatches = 0
    $conversionOnly = $true
    for ($index = 0; $index -lt $Operands.Count; $index++) {
        $constraint = $binding.operands[$index]
        $actual = $Operands[$index]
        if (Constraint-Accepts $constraint $actual $Operands) { continue }
        $mismatches++
        $conversion = $false
        if (Has-Property $constraint "exact") {
            $conversion = (Is-Numeric $actual) -and (Is-Numeric ([string]$constraint.exact))
        }
        elseif (Has-Property $constraint "same_type_as") {
            $other = [int]$constraint.same_type_as
            $conversion = (Is-Numeric $actual) -and (Is-Numeric $Operands[$other]) -and (Constraint-Accepts-Primitive $binding.operands[$other] $actual)
        }
        $conversionOnly = $conversionOnly -and $conversion
    }
    if ($mismatches -ne 0) {
        if ($conversionOnly) { $result.diagnostic = "T3003" }
        return [pscustomobject]$result
    }
    $result.outcome = "ok"
    $result.diagnostic = $null
    $result.result = if (Has-Property $binding.result "exact") { [string]$binding.result.exact } else { $Operands[[int]$binding.result.same_type_as] }
    $result.evaluation = [string]$binding.evaluation
    $result.failures = @($binding.failures | Where-Object { Failure-Applies ([string]$_) $Operands } | ForEach-Object { [string]$_ })
    $result.const_eligible = [bool]$binding.const_eligible
    [pscustomobject]$result
}

function Evaluate-All {
    $combinations = 0
    $accepted = 0
    foreach ($binding in $registry.operators) {
        $symbolCount = @($binding.symbols).Count
        $arity = @($binding.operands).Count
        $combinations += $symbolCount * [int][Math]::Pow(@($fixture.primitives).Count, $arity)
        $rows = 1
        foreach ($constraint in $binding.operands) {
            if (Has-Property $constraint "exact") {
                $rows *= [int](@($fixture.primitives) -ccontains [string]$constraint.exact)
            }
            elseif (Has-Property $constraint "family") {
                $rows *= @($fixture.primitives | Where-Object { Primitive-In-Family ([string]$_) ([string]$constraint.family) }).Count
            }
            elseif (-not (Has-Property $constraint "same_type_as")) {
                throw "Unknown primitive operator constraint."
            }
        }
        $accepted += $symbolCount * $rows
    }
    [ordered]@{
        schema = "anvl-independent-operator-results/1"
        operator_registry_hash = $registryHash
        primitive_matrix = [ordered]@{ combinations = $combinations; accepted = $accepted; rejected = $combinations - $accepted }
        results = @($fixture.cases | ForEach-Object { Evaluate-Operator ([string]$_.id) ([string]$_.symbol) @($_.operands) })
    }
}

$firstResult = Evaluate-All
$first = $firstResult | ConvertTo-Json -Depth 40
$second = Evaluate-All | ConvertTo-Json -Depth 40
if ($first -cne $second) { throw "Independent operator model is nondeterministic." }
if ($Emit) { Write-Output $first; exit 0 }
if (-not (Test-Path -LiteralPath $expectedPath -PathType Leaf)) { throw "Missing independent operator results." }
$expected = (Get-Content -Raw -LiteralPath $expectedPath | ConvertFrom-Json -Depth 40) | ConvertTo-Json -Depth 40
if ($first -cne $expected) { throw "Independent operator model mismatch." }
Write-Host "Independent operator model verified: $(@($fixture.cases).Count) fixed cases and $($firstResult.primitive_matrix.combinations) primitive combinations."
