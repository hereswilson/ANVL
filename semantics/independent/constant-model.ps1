param([switch]$Emit)
$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$authorityPath = Join-Path $repoRoot "spec/const-eval.json"
$fixturePath = Join-Path $PSScriptRoot "fixtures/constants.json"
$expectedPath = Join-Path $PSScriptRoot "fixtures/constants.expected.json"
$fixture = Get-Content -Raw -LiteralPath $fixturePath | ConvertFrom-Json -Depth 100
$authorityHash = "sha256:$((Get-FileHash -Algorithm SHA256 -LiteralPath $authorityPath).Hash.ToLowerInvariant())"
if ($authorityHash -cne [string]$fixture.const_authority_hash) { throw "Independent constant fixture uses stale authority." }

function Has-Property([object]$Value, [string]$Name) {
    $null -ne $Value -and $Value.PSObject.Properties.Name -ccontains $Name
}

function New-State([object]$Case) {
    [pscustomobject]@{
        Target = [int]$Case.target_pointer_width
        Limits = $Case.limits
        Operations = 0L
        Edges = 0L
        ValueNodes = 0L
        MaxDepth = 0L
        Resource = $null
    }
}

function Consume([object]$State, [string]$Counter, [long]$Limit, [long]$Amount) {
    if ($null -ne $State.Resource) { return $false }
    $current = [long]$State.$Counter
    if ($current -gt $Limit -or $Amount -gt ($Limit - $current)) {
        $State.Resource = $Counter
        return $false
    }
    $State.$Counter = $current + $Amount
    return $true
}

function New-ModelValue([object]$State, [string]$Type, [string]$Kind, [object]$Data, [string]$Canonical) {
    if (-not (Consume $State "ValueNodes" ([long]$State.Limits.value_nodes) 1)) { return $null }
    [pscustomobject]@{ Type = $Type; Kind = $Kind; Data = $Data; Canonical = $Canonical }
}

function Integer-Width([string]$Type, [int]$Target) {
    if ($Type -ceq "usize") { return $Target }
    if ($Type -match '^[iu](8|16|32|64|128)$') { return [int]$Matches[1] }
    return 0
}

function Integer-Range([string]$Type, [int]$Target) {
    $width = Integer-Width $Type $Target
    if ($width -eq 0) { throw "Not an integer type: $Type" }
    $power = [Numerics.BigInteger]::Pow([Numerics.BigInteger]2, $width)
    if ($Type.StartsWith("i", [StringComparison]::Ordinal)) {
        $half = $power / 2
        return @((-$half), ($half - 1))
    }
    return @(([Numerics.BigInteger]::Zero), ($power - 1))
}

function Float-Canonical([string]$Type, [double]$Value) {
    if ([double]::IsNaN($Value)) {
        if ($Type -ceq "f32") { return "0x7fc00000" }
        return "0x7ff8000000000000"
    }
    if ($Type -ceq "f32") {
        $bits = [BitConverter]::SingleToUInt32Bits([single]$Value)
        return "0x$($bits.ToString('x8'))"
    }
    $bits = [BitConverter]::DoubleToUInt64Bits($Value)
    return "0x$($bits.ToString('x16'))"
}

function Result-Ok([object]$Value) {
    [pscustomobject]@{ Ok = $true; Value = $Value; Detail = $null }
}

function Result-Fail([string]$Detail) {
    [pscustomobject]@{ Ok = $false; Value = $null; Detail = $Detail }
}

function Eval-Expression([object]$Expr, [hashtable]$Values, [object]$State, [int]$Depth) {
    if ($Depth -gt [int]$State.Limits.expression_depth) {
        $State.Resource = "MaxDepth"
        return Result-Fail "resource_limit"
    }
    $State.MaxDepth = [Math]::Max([long]$State.MaxDepth, [long]$Depth)
    if (-not (Consume $State "Operations" ([long]$State.Limits.operation_steps) 1)) { return Result-Fail "resource_limit" }
    $op = [string]$Expr.op

    if ($op -ceq "ref") {
        if (-not $Values.ContainsKey([string]$Expr.name)) { return Result-Fail "unavailable_reference" }
        return Result-Ok $Values[[string]$Expr.name]
    }
    if ($op -ceq "literal") {
        $type = [string]$Expr.type
        if ($type -ceq "bool") {
            $value = [string]$Expr.value -ceq "true"
            return Result-Ok (New-ModelValue $State $type "bool" $value $value.ToString().ToLowerInvariant())
        }
        if ($type -ceq "f32" -or $type -ceq "f64") {
            $number = [double]::Parse([string]$Expr.value, [Globalization.CultureInfo]::InvariantCulture)
            if ($type -ceq "f32") { $number = [double][single]$number }
            return Result-Ok (New-ModelValue $State $type $type $number (Float-Canonical $type $number))
        }
        $number = [Numerics.BigInteger]::Parse([string]$Expr.value, [Globalization.CultureInfo]::InvariantCulture)
        $range = Integer-Range $type $State.Target
        if ($number -lt $range[0] -or $number -gt $range[1]) { return Result-Fail "integer_out_of_range" }
        $kind = if ($type.StartsWith("i", [StringComparison]::Ordinal)) { "signed" } else { "unsigned" }
        return Result-Ok (New-ModelValue $State $type $kind $number $number.ToString([Globalization.CultureInfo]::InvariantCulture))
    }
    if ($op -ceq "bound") {
        $type = [string]$Expr.type
        $range = Integer-Range $type $State.Target
        $number = if ([string]$Expr.which -ceq "MIN") { $range[0] } else { $range[1] }
        $kind = if ($type.StartsWith("i", [StringComparison]::Ordinal)) { "signed" } else { "unsigned" }
        return Result-Ok (New-ModelValue $State $type $kind $number $number.ToString([Globalization.CultureInfo]::InvariantCulture))
    }
    if ($op -ceq "unary") {
        $operand = Eval-Expression $Expr.operand $Values $State ($Depth + 1)
        if (-not $operand.Ok -or $null -ne $State.Resource) { return $operand }
        $operator = [string]$Expr.operator
        if ($operator -ceq "+") { return Result-Ok $operand.Value }
        if ($operator -ceq "!") {
            if ($operand.Value.Kind -ceq "bool") {
                $value = -not [bool]$operand.Value.Data
                return Result-Ok (New-ModelValue $State "bool" "bool" $value $value.ToString().ToLowerInvariant())
            }
            return Result-Fail "unsupported_unary"
        }
        if ($operator -ceq "-") {
            if ($operand.Value.Kind -ceq "f32" -or $operand.Value.Kind -ceq "f64") {
                if ($operand.Value.Kind -ceq "f32") {
                    $bits = [BitConverter]::SingleToInt32Bits([single]$operand.Value.Data) -bxor [int]::MinValue
                    $number = [double][BitConverter]::Int32BitsToSingle($bits)
                }
                else {
                    $bits = [BitConverter]::DoubleToInt64Bits([double]$operand.Value.Data) -bxor [long]::MinValue
                    $number = [BitConverter]::Int64BitsToDouble($bits)
                }
                return Result-Ok (New-ModelValue $State $operand.Value.Type $operand.Value.Kind $number (Float-Canonical $operand.Value.Type $number))
            }
            $number = -[Numerics.BigInteger]$operand.Value.Data
            $range = Integer-Range $operand.Value.Type $State.Target
            if ($number -lt $range[0] -or $number -gt $range[1]) { return Result-Fail "integer_out_of_range" }
            return Result-Ok (New-ModelValue $State $operand.Value.Type $operand.Value.Kind $number $number.ToString([Globalization.CultureInfo]::InvariantCulture))
        }
        return Result-Fail "unsupported_unary"
    }
    if ($op -ceq "binary") {
        $left = Eval-Expression $Expr.left $Values $State ($Depth + 1)
        if (-not $left.Ok -or $null -ne $State.Resource) { return $left }
        $operator = [string]$Expr.operator
        if ($operator -ceq "&&" -and -not [bool]$left.Value.Data) {
            return Result-Ok (New-ModelValue $State "bool" "bool" $false "false")
        }
        if ($operator -ceq "||" -and [bool]$left.Value.Data) {
            return Result-Ok (New-ModelValue $State "bool" "bool" $true "true")
        }
        $right = Eval-Expression $Expr.right $Values $State ($Depth + 1)
        if (-not $right.Ok -or $null -ne $State.Resource) { return $right }
        if ($operator -ceq "==" -or $operator -ceq "!=") {
            if ($left.Value.Kind -ceq "f32" -or $left.Value.Kind -ceq "f64") {
                if ([double]::IsNaN([double]$left.Value.Data) -or [double]::IsNaN([double]$right.Value.Data)) { $equal = $false }
                else { $equal = [double]$left.Value.Data -eq [double]$right.Value.Data }
            }
            else { $equal = $left.Value.Type -ceq $right.Value.Type -and $left.Value.Canonical -ceq $right.Value.Canonical }
            if ($operator -ceq "!=") { $equal = -not $equal }
            return Result-Ok (New-ModelValue $State "bool" "bool" $equal $equal.ToString().ToLowerInvariant())
        }
        if ($left.Value.Kind -ceq "bool") {
            $value = if ($operator -ceq "&&") { [bool]$left.Value.Data -and [bool]$right.Value.Data } else { [bool]$left.Value.Data -or [bool]$right.Value.Data }
            return Result-Ok (New-ModelValue $State "bool" "bool" $value $value.ToString().ToLowerInvariant())
        }
        if ($left.Value.Kind -ceq "f32" -or $left.Value.Kind -ceq "f64") {
            $a = [double]$left.Value.Data
            $b = [double]$right.Value.Data
            if ($operator -ceq "/" -and $b -eq 0.0) {
                if ($a -eq 0.0) { $number = [double]::NaN }
                elseif ($a -lt 0.0) { $number = [double]::NegativeInfinity }
                else { $number = [double]::PositiveInfinity }
            }
            elseif ($operator -ceq "+") { $number = $a + $b }
            elseif ($operator -ceq "-") { $number = $a - $b }
            elseif ($operator -ceq "*") { $number = $a * $b }
            elseif ($operator -ceq "/") { $number = $a / $b }
            else { return Result-Fail "unsupported_float_operator" }
            if ($left.Value.Kind -ceq "f32") { $number = [double][single]$number }
            return Result-Ok (New-ModelValue $State $left.Value.Type $left.Value.Kind $number (Float-Canonical $left.Value.Type $number))
        }
        $a = [Numerics.BigInteger]$left.Value.Data
        $b = [Numerics.BigInteger]$right.Value.Data
        if (($operator -ceq "/" -or $operator -ceq "%") -and $b.IsZero) { return Result-Fail "division_by_zero" }
        if ($operator -ceq "+") { $number = $a + $b }
        elseif ($operator -ceq "-") { $number = $a - $b }
        elseif ($operator -ceq "*") { $number = $a * $b }
        elseif ($operator -ceq "/") { $number = [Numerics.BigInteger]::Divide($a, $b) }
        elseif ($operator -ceq "%") { $number = [Numerics.BigInteger]::Remainder($a, $b) }
        elseif ($operator -ceq "<<" -or $operator -ceq ">>") {
            if ($b -lt 0 -or $b -ge (Integer-Width $left.Value.Type $State.Target)) { return Result-Fail "invalid_shift" }
            $shift = [int]$b
            $number = if ($operator -ceq "<<") { $a -shl $shift } else { $a -shr $shift }
        }
        else { return Result-Fail "unsupported_integer_operator" }
        $range = Integer-Range $left.Value.Type $State.Target
        if ($number -lt $range[0] -or $number -gt $range[1]) { return Result-Fail "integer_out_of_range" }
        return Result-Ok (New-ModelValue $State $left.Value.Type $left.Value.Kind $number $number.ToString([Globalization.CultureInfo]::InvariantCulture))
    }
    if ($op -ceq "tuple" -or $op -ceq "array" -or $op -ceq "variant") {
        $parts = [Collections.Generic.List[string]]::new()
        foreach ($item in @($Expr.items)) {
            $result = Eval-Expression $item $Values $State ($Depth + 1)
            if (-not $result.Ok -or $null -ne $State.Resource) { return $result }
            $parts.Add([string]$result.Value.Canonical)
        }
        if ($op -ceq "tuple") { $kind = "tuple"; $canonical = "(" + ($parts -join ",") + ")" }
        elseif ($op -ceq "array") { $kind = "array"; $canonical = "[" + ($parts -join ",") + "]" }
        else { $kind = "variant"; $canonical = [string]$Expr.name + "(" + ($parts -join ",") + ")" }
        return Result-Ok (New-ModelValue $State "aggregate" $kind $null $canonical)
    }
    if ($op -ceq "record") {
        $parts = @{}
        foreach ($field in @($Expr.fields)) {
            $result = Eval-Expression $field.expr $Values $State ($Depth + 1)
            if (-not $result.Ok -or $null -ne $State.Resource) { return $result }
            $parts[[string]$field.name] = [string]$result.Value.Canonical
        }
        $body = @($parts.Keys | Sort-Object -CaseSensitive | ForEach-Object { "$_`:$($parts[$_])" }) -join ","
        return Result-Ok (New-ModelValue $State "aggregate" "record" $null ([string]$Expr.name + "{" + $body + "}"))
    }
    return Result-Fail "forbidden_construct"
}

function Collect-References([object]$Expr, [Collections.Generic.HashSet[string]]$References) {
    if ($null -eq $Expr) { return }
    if ((Has-Property $Expr "op") -and [string]$Expr.op -ceq "ref") { $null = $References.Add([string]$Expr.name) }
    foreach ($property in $Expr.PSObject.Properties) {
        $value = $property.Value
        if ($null -eq $value -or $value -is [string] -or $value -is [ValueType]) { continue }
        if ($value -is [Collections.IEnumerable]) {
            foreach ($item in $value) { Collect-References $item $References }
        }
        else { Collect-References $value $References }
    }
}

function Contains-Forbidden([object]$Expr) {
    if ($null -eq $Expr) { return $false }
    if ((Has-Property $Expr "op") -and @("call", "text", "if", "match", "loop", "index", "field", "take", "propagate", "allocate", "io", "panic", "hole", "block") -ccontains [string]$Expr.op) { return $true }
    foreach ($property in $Expr.PSObject.Properties) {
        $value = $property.Value
        if ($null -eq $value -or $value -is [string] -or $value -is [ValueType]) { continue }
        if ($value -is [Collections.IEnumerable]) {
            foreach ($item in $value) { if (Contains-Forbidden $item) { return $true } }
        }
        elseif (Contains-Forbidden $value) { return $true }
    }
    return $false
}

function Reachable([string]$From, [string]$To, [hashtable]$Dependencies) {
    $queue = [Collections.Generic.Queue[string]]::new()
    $seen = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    foreach ($name in @($Dependencies[$From])) { $queue.Enqueue($name) }
    while ($queue.Count -ne 0) {
        $name = $queue.Dequeue()
        if ($name -ceq $To) { return $true }
        if (-not $seen.Add($name) -or -not $Dependencies.ContainsKey($name)) { continue }
        foreach ($next in @($Dependencies[$name])) { $queue.Enqueue($next) }
    }
    return $false
}

function Find-CyclePath([string]$Start, [hashtable]$Dependencies, [Collections.Generic.HashSet[string]]$Allowed) {
    $queue = [Collections.Generic.Queue[object]]::new()
    foreach ($next in @($Dependencies[$Start] | Where-Object { $Allowed.Contains($_) } | Sort-Object -CaseSensitive)) {
        $queue.Enqueue(@($Start, $next))
    }
    while ($queue.Count -ne 0) {
        $path = @($queue.Dequeue())
        $last = [string]$path[-1]
        if ($last -ceq $Start) { return $path }
        foreach ($next in @($Dependencies[$last] | Where-Object { $Allowed.Contains($_) } | Sort-Object -CaseSensitive)) {
            if ($next -ceq $Start -or $path -cnotcontains $next) { $queue.Enqueue(@($path + $next)) }
        }
    }
    throw "Cycle component has no path."
}

function Evaluate-Case([object]$Case) {
    $state = New-State $Case
    $declarations = @{}
    foreach ($declaration in @($Case.declarations)) { $declarations[[string]$declaration.name] = $declaration }
    $dependencies = @{}
    foreach ($name in @($declarations.Keys | Sort-Object -CaseSensitive)) {
        $refs = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
        Collect-References $declarations[$name].expr $refs
        $known = @($refs | Where-Object { $declarations.ContainsKey($_) } | Sort-Object -CaseSensitive)
        if (-not (Consume $state "Edges" ([long]$state.Limits.dependency_edges) $known.Count)) { break }
        $dependencies[$name] = $known
    }

    $diagnostics = [Collections.Generic.List[object]]::new()
    $failed = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    $cycles = [Collections.Generic.List[object]]::new()
    if ($null -eq $state.Resource) {
        $unassigned = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
        foreach ($name in $declarations.Keys) { $null = $unassigned.Add($name) }
        foreach ($name in @($declarations.Keys | Sort-Object -CaseSensitive)) {
            if (-not $unassigned.Contains($name)) { continue }
            $members = @($declarations.Keys | Where-Object { (Reachable $name $_ $dependencies) -and (Reachable $_ $name $dependencies) } | Sort-Object -CaseSensitive)
            $isCycle = $members.Count -gt 1 -or @($dependencies[$name]) -ccontains $name
            if (-not $isCycle) { $members = @($name) }
            foreach ($member in $members) { $null = $unassigned.Remove($member) }
            if (-not $isCycle) { continue }
            $allowed = [Collections.Generic.HashSet[string]]::new([string[]]$members, [StringComparer]::Ordinal)
            $path = @(Find-CyclePath $members[0] $dependencies $allowed)
            $truncated = $path.Count -gt [int]$state.Limits.causal_path_entries
            if ($truncated) {
                $state.Resource = "CausalPath"
                $path = @($path | Select-Object -First ([int]$state.Limits.causal_path_entries))
            }
            $cycles.Add([pscustomobject][ordered]@{ path = $path; truncated = $truncated })
            $diagnostics.Add([pscustomobject][ordered]@{ code = "K6102"; subject = $members[0]; detail = ($path -join " -> ") })
            foreach ($member in $members) { $null = $failed.Add($member) }
        }
        foreach ($name in @($declarations.Keys | Sort-Object -CaseSensitive)) {
            if ((Contains-Forbidden $declarations[$name].expr) -or [string]$declarations[$name].type -ceq "text") {
                $diagnostics.Add([pscustomobject][ordered]@{ code = "K6101"; subject = $name; detail = "forbidden_construct" })
                $null = $failed.Add($name)
            }
        }
    }

    $values = @{}
    $pending = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
    foreach ($name in $declarations.Keys) { if (-not $failed.Contains($name)) { $null = $pending.Add($name) } }
    while ($pending.Count -ne 0 -and $null -eq $state.Resource) {
        $progress = $false
        foreach ($name in @($pending | Sort-Object -CaseSensitive)) {
            $deps = @($dependencies[$name])
            if (@($deps | Where-Object { $failed.Contains($_) }).Count -ne 0) {
                $null = $failed.Add($name)
                $null = $pending.Remove($name)
                $progress = $true
                continue
            }
            if (@($deps | Where-Object { -not $values.ContainsKey($_) }).Count -ne 0) { continue }
            $result = Eval-Expression $declarations[$name].expr $values $state 1
            $null = $pending.Remove($name)
            $progress = $true
            if ($result.Ok -and $null -ne $result.Value -and $null -eq $state.Resource) { $values[$name] = $result.Value }
            elseif ($null -eq $state.Resource) {
                $diagnostics.Add([pscustomobject][ordered]@{ code = "K6103"; subject = $name; detail = [string]$result.Detail })
                $null = $failed.Add($name)
            }
        }
        if (-not $progress) { break }
    }
    if ($null -ne $state.Resource) {
        $kind = switch ([string]$state.Resource) {
            "Operations" { "operation_steps" }
            "Edges" { "dependency_edges" }
            "MaxDepth" { "expression_depth" }
            "ValueNodes" { "materialized_value_nodes" }
            "CausalPath" { "causal_path_entries" }
            default { throw "Unknown resource counter: $($state.Resource)" }
        }
        $diagnostics.Add([pscustomobject][ordered]@{ code = "K6104"; subject = "<engine>"; detail = $kind })
    }

    [pscustomobject][ordered]@{
        id = [string]$Case.id
        target_pointer_width = [int]$Case.target_pointer_width
        values = @($values.Keys | Sort-Object -CaseSensitive | ForEach-Object {
            $value = $values[$_]
            [pscustomobject][ordered]@{ name = $_; type = [string]$declarations[$_].type; kind = [string]$value.Kind; value = [string]$value.Canonical }
        })
        diagnostics = @($diagnostics | Sort-Object -Property @{ Expression = "code"; Ascending = $true }, @{ Expression = "subject"; Ascending = $true })
        cycles = @($cycles)
        metrics = [pscustomobject][ordered]@{ operation_steps = [long]$state.Operations; dependency_edges = [long]$state.Edges; expression_depth = [long]$state.MaxDepth; materialized_value_nodes = [long]$state.ValueNodes }
    }
}

function Evaluate-All([object]$InputFixture) {
    [pscustomobject][ordered]@{
        schema = "anvl-independent-constant-results/1"
        const_authority_hash = $authorityHash
        results = @($InputFixture.cases | ForEach-Object { Evaluate-Case $_ })
    }
}

function Compact([object]$Value) {
    $Value | ConvertTo-Json -Compress -Depth 100
}

$firstResult = Evaluate-All $fixture
$first = Compact $firstResult
$second = Compact (Evaluate-All $fixture)
if ($first -cne $second) { throw "Independent constant model is nondeterministic." }
if ($Emit) { Write-Output ($firstResult | ConvertTo-Json -Depth 100); exit 0 }

$reordered = $fixture | ConvertTo-Json -Depth 100 | ConvertFrom-Json -Depth 100
foreach ($case in $reordered.cases) { $case.declarations = @($case.declarations | Sort-Object -Property name -Descending) }
if ($first -cne (Compact (Evaluate-All $reordered))) { throw "Declaration-order metamorphic check failed." }

$mutated = $fixture | ConvertTo-Json -Depth 100 | ConvertFrom-Json -Depth 100
$total = @($mutated.cases | Where-Object { $_.id -ceq "values-and-dependencies" })[0].declarations | Where-Object { $_.name -ceq "total" }
$total.expr.operator = "-"
if ($first -ceq (Compact (Evaluate-All $mutated))) { throw "Operator mutation was not detected." }

$numeric32 = @($firstResult.results | Where-Object { $_.id -ceq "numeric-32" })[0]
$numeric64 = @($firstResult.results | Where-Object { $_.id -ceq "numeric-64" })[0]
$max32 = @($numeric32.values | Where-Object { $_.name -ceq "maximum" })[0].value
$max64 = @($numeric64.values | Where-Object { $_.name -ceq "maximum" })[0].value
if ($max32 -ceq $max64) { throw "Target-width metamorphic check failed." }
$guarded = @(@($firstResult.results | Where-Object { $_.id -ceq "values-and-dependencies" })[0].values | Where-Object { $_.name -ceq "guarded" })
if ($guarded.Count -ne 1 -or $guarded[0].value -cne "false") { throw "Short-circuit metamorphic check failed." }

if (-not (Test-Path -LiteralPath $expectedPath -PathType Leaf)) { throw "Missing independent constant results." }
$expected = Compact (Get-Content -Raw -LiteralPath $expectedPath | ConvertFrom-Json -Depth 100)
if ($first -cne $expected) { throw "Independent constant model mismatch." }
Write-Host "Independent constant model verified: $(@($fixture.cases).Count) cases, declaration-order/target-width/short-circuit metamorphics, and operator mutation detection."
