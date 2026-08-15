param([switch]$Emit)
$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$fixturePath = Join-Path $PSScriptRoot "fixtures/checked-types.json"
$expectedPath = Join-Path $PSScriptRoot "fixtures/checked-types.expected.json"
$fixture = Get-Content -Raw -LiteralPath $fixturePath | ConvertFrom-Json -Depth 40

function Copy-Value([object]$Value) {
    $copy = $Value | ConvertTo-Json -Compress -Depth 40 | ConvertFrom-Json -Depth 40
    Write-Output -NoEnumerate $copy
}

function New-TypeArray([object[]]$Items) {
    Write-Output -NoEnumerate $Items
}

function Normalize-Type([object]$Type, [int]$Depth, [int]$Maximum) {
    if ($Depth -gt $Maximum) { throw "type-depth" }
    $tag = [string]$Type[0]
    switch ($tag) {
        "primitive" { return (New-TypeArray @("primitive", [string]$Type[1])) }
        "parameter" { return (New-TypeArray @("parameter", [string][uint32]$Type[1])) }
        "nominal" {
            $arguments = [Collections.Generic.List[object]]::new()
            foreach ($argument in $Type[2]) { $arguments.Add((Normalize-Type $argument ($Depth + 1) $Maximum)) }
            return (New-TypeArray @("nominal", [string]$Type[1], $arguments.ToArray()))
        }
        "tuple" {
            $elements = [Collections.Generic.List[object]]::new()
            foreach ($element in $Type[1]) { $elements.Add((Normalize-Type $element ($Depth + 1) $Maximum)) }
            return (New-TypeArray @("tuple", $elements.ToArray()))
        }
        "array" { return (New-TypeArray @("array", (Normalize-Type $Type[1] ($Depth + 1) $Maximum), [string][uint64]$Type[2])) }
        "function" {
            $parameters = [Collections.Generic.List[object]]::new()
            foreach ($parameter in $Type[1]) { $parameters.Add((New-TypeArray @([string]$parameter[0], (Normalize-Type $parameter[1] ($Depth + 1) $Maximum)))) }
            $effects = @($Type[3] | ForEach-Object { [string]$_ } | Sort-Object -Unique -CaseSensitive)
            return (New-TypeArray @("function", $parameters.ToArray(), (Normalize-Type $Type[2] ($Depth + 1) $Maximum), $effects))
        }
        default { throw "invalid-type:$tag" }
    }
}

function Canonical-Text([object]$Type, [int]$Maximum) {
    (Normalize-Type $Type 1 $Maximum) | ConvertTo-Json -Compress -Depth 40
}

function Type-Hash([string]$Canonical) {
    $prefix = [Text.Encoding]::UTF8.GetBytes("anvl:type:1")
    $body = [Text.Encoding]::UTF8.GetBytes($Canonical)
    $input = [byte[]]::new($prefix.Length + 1 + $body.Length)
    [Array]::Copy($prefix, 0, $input, 0, $prefix.Length)
    [Array]::Copy($body, 0, $input, $prefix.Length + 1, $body.Length)
    "sha256:" + [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($input)).ToLowerInvariant()
}

function Type-Equal([object]$Left, [object]$Right) {
    (Canonical-Text $Left 64) -ceq (Canonical-Text $Right 64)
}

function Gather-Evidence([object]$Template, [object]$Actual, [object[]]$Solutions, [ref]$Evidence, [int]$Maximum) {
    if ([string]$Template[0] -ceq "parameter") {
        $Evidence.Value++
        if ($Evidence.Value -gt $Maximum) { return "T3007" }
        $ordinal = [int]$Template[1]
        if ($null -eq $Solutions[$ordinal]) { $Solutions[$ordinal] = Copy-Value $Actual; return $null }
        if (-not (Type-Equal $Solutions[$ordinal] $Actual)) { return "T3001" }
        return $null
    }
    if (-not (Type-Equal $Template $Actual)) { return "T3001" }
    return $null
}

function Instantiate([object]$Template, [object[]]$Solutions) {
    if ([string]$Template[0] -ceq "parameter") { return Copy-Value $Solutions[[int]$Template[1]] }
    return Copy-Value $Template
}

function Evaluate-Case([object]$Case) {
    $result = [ordered]@{ id = [string]$Case.id; outcome = "ok"; type = $null; diagnostic = $null; canonical = $null; hash = $null }
    switch ([string]$Case.operation) {
        "canonical" {
            $canonical = Canonical-Text $Case.type ([int]$Case.max_depth)
            $result.canonical = $canonical
            $result.hash = Type-Hash $canonical
        }
        "generic" {
            $solutions = [object[]]::new([int]$Case.arity)
            $evidence = 0
            $diagnostic = $null
            for ($index = 0; $index -lt @($Case.parameters).Count -and $null -eq $diagnostic; $index++) {
                $diagnostic = Gather-Evidence $Case.parameters[$index] $Case.arguments[$index] $solutions ([ref]$evidence) ([int]$Case.max_evidence)
            }
            if ($null -eq $diagnostic -and $null -ne $Case.expected_result) {
                $diagnostic = Gather-Evidence $Case.result $Case.expected_result $solutions ([ref]$evidence) ([int]$Case.max_evidence)
            }
            if ($null -eq $diagnostic -and @($solutions | Where-Object { $null -eq $_ }).Count -gt 0) { $diagnostic = "T3004" }
            if ($null -eq $diagnostic) { $result.type = Instantiate $Case.result $solutions } else { $result.outcome = "error"; $result.diagnostic = $diagnostic }
        }
        "join" {
            if ([string]$Case.left[0] -ceq "primitive" -and [string]$Case.left[1] -ceq "never") { $result.type = Copy-Value $Case.right }
            elseif ([string]$Case.right[0] -ceq "primitive" -and [string]$Case.right[1] -ceq "never") { $result.type = Copy-Value $Case.left }
            elseif (Type-Equal $Case.left $Case.right) { $result.type = Copy-Value $Case.left }
            else { $result.outcome = "error"; $result.diagnostic = "T3001" }
        }
        "storage" {
            $cycle = $false
            foreach ($definition in $Case.definitions) {
                foreach ($field in $definition.fields) {
                    if (-not [bool]$field.boxed -and [string]$field.target -ceq [string]$definition.name) { $cycle = $true }
                }
            }
            if ($cycle) { $result.outcome = "error"; $result.diagnostic = "T3006" } else { $result.type = @("storage", "finite") }
        }
        "diagnostic" {
            if (Type-Equal $Case.expected $Case.actual) { $result.type = Copy-Value $Case.expected }
            else {
                $numeric = @("i8","i16","i32","i64","i128","u8","u16","u32","u64","u128","usize","f32","f64")
                $result.outcome = "error"
                $result.diagnostic = if ($numeric -ccontains [string]$Case.expected[1] -and $numeric -ccontains [string]$Case.actual[1]) { "T3003" } else { "T3001" }
            }
        }
        "depth-limit" {
            try { $null = Canonical-Text $Case.type ([int]$Case.max_depth); $result.type = Copy-Value $Case.type }
            catch { $result.outcome = "error"; $result.diagnostic = "T3007" }
        }
        default { throw "unknown operation: $($Case.operation)" }
    }
    [pscustomobject]$result
}

function Evaluate-All {
    $generatedRoundtrips = 0
    for ($seed = 0; $seed -lt 128; $seed++) {
        $generated = $null
        switch ($seed % 4) {
            0 { $generated = New-TypeArray @("primitive", "u8") }
            1 { $generated = New-TypeArray @("tuple", (New-TypeArray @((New-TypeArray @("primitive", "u8")), (New-TypeArray @("primitive", "bool"))))) }
            2 { $generated = New-TypeArray @("array", (New-TypeArray @("primitive", "char")), [string]$seed) }
            3 {
                $parameterList = [object[]]::new(1)
                $parameterList[0] = New-TypeArray @("read", (New-TypeArray @("primitive", "u16")))
                $effectList = [object[]]::new(1)
                $effectList[0] = "io"
                $generated = New-TypeArray @("function", $parameterList, (New-TypeArray @("primitive", "unit")), $effectList)
            }
        }
        try { $canonical = Canonical-Text $generated 64 }
        catch { throw "Generated seed $seed failed: $($generated | ConvertTo-Json -Compress -Depth 20): $_" }
        $decoded = $canonical | ConvertFrom-Json -Depth 40
        if ((Canonical-Text $decoded 64) -cne $canonical) { throw "Generated canonical round-trip failed at seed $seed." }
        $generatedRoundtrips++
    }
    [ordered]@{
        schema = "anvl-independent-type-results/0.4.1"
        generated_roundtrips = $generatedRoundtrips
        results = @($fixture.cases | ForEach-Object { Evaluate-Case $_ })
    }
}

$first = Evaluate-All | ConvertTo-Json -Depth 40
$second = Evaluate-All | ConvertTo-Json -Depth 40
if ($first -cne $second) { throw "Independent type model is nondeterministic." }
if ($Emit) { Write-Output $first; exit 0 }
if (-not (Test-Path -LiteralPath $expectedPath -PathType Leaf)) { throw "Missing independent expected results." }
$expected = (Get-Content -Raw -LiteralPath $expectedPath | ConvertFrom-Json -Depth 40) | ConvertTo-Json -Depth 40
if ($first -cne $expected) { throw "Independent type model mismatch." }
Write-Host "Independent type model verified: $(@($fixture.cases).Count) cases."
