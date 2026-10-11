param(
    [switch]$SkipRust
)

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
function Assert-RepeatSuiteMetadata($Fixture) {
    $pairs = @('anvl-type/array_repeat', 'anvl-runtime/array_repeat_admission',
        'anvl-elaborate/array_repeat', 'anvl-wasm/cli_admission')
    if ($Fixture.schema -cne 'anvl-copy-array-repeat-conformance/1' -or $Fixture.decision -cne '0049') {
        throw 'Array-repeat suite metadata has an unreviewed schema or decision.'
    }
    if ((@($Fixture.suites | ForEach-Object { "$($_.crate)/$($_.target)" } | Sort-Object) -join '|') -cne
        (@($pairs | Sort-Object) -join '|')) {
        throw 'Array-repeat suite metadata changed the required targets.'
    }
    $count = 0
    foreach ($suite in $Fixture.suites) {
        $names = @($suite.rust_tests)
        if ($names.Count -eq 0 -or @($names | Sort-Object -Unique).Count -ne $names.Count) {
            throw 'Array-repeat suite metadata has missing or duplicate tests.'
        }
        $source = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "crates/$($suite.crate)/tests/$($suite.target).rs")
        foreach ($name in $names) {
            if ($name -cnotmatch '^[a-z][a-z0-9_]*$' -or
                $source -notmatch "(?m)^#\[test\]\r?\nfn $([regex]::Escape($name))\(\)") {
                throw "Array-repeat suite metadata references an unknown Rust test: $name"
            }
        }
        $count += $names.Count
    }
    return $count
}
$fixturePath = Join-Path $repoRoot "conformance/cases/runtime/index.json"
$expected = Get-Content -Raw -LiteralPath $fixturePath | ConvertFrom-Json
$repeat = Get-Content -Raw -LiteralPath (Join-Path $repoRoot 'conformance/cases/runtime/array-repeat.json') | ConvertFrom-Json
$repeatTests = Assert-RepeatSuiteMetadata $repeat
# These reader fault controls are not execution qualification.
foreach ($control in @('schema', 'target', 'test')) {
    $bad = $repeat | ConvertTo-Json -Depth 12 | ConvertFrom-Json
    $reason = switch ($control) {
        'schema' { $bad.schema = 'unknown'; 'Array-repeat suite metadata has an unreviewed schema or decision.' }
        'target' { $bad.suites = @($bad.suites[0..2]); 'Array-repeat suite metadata changed the required targets.' }
        'test' { $bad.suites[0].rust_tests[0] = 'deliberately_missing_test'; 'Array-repeat suite metadata references an unknown Rust test: deliberately_missing_test' }
    }
    $rejected = $false
    try { $null = Assert-RepeatSuiteMetadata $bad }
    catch { if ($_.Exception.Message -cne $reason) { throw }; $rejected = $true }
    if (-not $rejected) { throw "Array-repeat reader fault control survived: $control" }
}

if ($expected.schema -cne "anvl-runtime-conformance-cases/1" -or @($expected.cases).Count -lt 8) {
    throw "Runtime conformance fixture is incomplete or has an unknown schema."
}

$testSources = @(
    (Get-Content -Raw -LiteralPath (Join-Path $repoRoot "crates/anvl-runtime/src/lib.rs"))
    (Get-Content -Raw -LiteralPath (Join-Path $repoRoot "crates/anvl-runtime/tests/reference_interpreter.rs"))
    (Get-Content -Raw -LiteralPath (Join-Path $repoRoot "crates/anvl-runtime/tests/core0_machine.rs"))
    (Get-Content -Raw -LiteralPath (Join-Path $repoRoot "crates/anvl-runtime/tests/limits_and_metamorphics.rs"))
) -join "`n"
foreach ($test in $expected.rust_tests) {
    if ($testSources -notmatch "(?m)^\s*fn $([Regex]::Escape([string]$test))\(\)") {
        throw "Runtime conformance references an unknown Rust test: $test"
    }
}

$ids = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($case in $expected.cases) {
    if (-not $ids.Add([string]$case.id)) {
        throw "Duplicate runtime conformance case: $($case.id)"
    }
}

if (-not $SkipRust) {
    & cargo test --locked --offline -q -p anvl-runtime
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    $raw = (& cargo run --locked --offline -q -p anvl-runtime --bin anvl-runtime-conformance 2>&1 | Out-String)
    if ($LASTEXITCODE -ne 0) {
        throw "Runtime conformance binary failed:`n$raw"
    }
    $actual = $raw | ConvertFrom-Json
    if ($actual.schema -cne "anvl-runtime-conformance-results/1") {
        throw "Runtime conformance result has an unknown schema."
    }
    $expectedJson = @($expected.cases) | ConvertTo-Json -Compress -Depth 20
    $actualJson = @($actual.cases) | ConvertTo-Json -Compress -Depth 20
    if ($expectedJson -cne $actualJson) {
        throw "Runtime conformance result differs from the frozen fixture.`nExpected: $expectedJson`nActual:   $actualJson"
    }
    foreach ($suite in $repeat.suites) {
        & cargo test --manifest-path (Join-Path $repoRoot 'Cargo.toml') --locked --offline -q -p $suite.crate --test $suite.target
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    }
}

if ($SkipRust) {
    Write-Host "Runtime conformance metadata verified: $(@($expected.cases).Count) scenarios, $repeatTests repeat-suite references and three reader fault controls; Rust execution skipped."
} else {
    Write-Host "Runtime conformance executed: $(@($expected.cases).Count) deterministic scenarios, $(@($expected.rust_tests).Count) focused references and $repeatTests repeat-suite tests; three metadata reader fault controls."
}
