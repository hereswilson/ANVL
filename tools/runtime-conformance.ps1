param(
    [switch]$SkipRust
)

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$fixturePath = Join-Path $repoRoot "conformance/cases/runtime/index.json"
$expected = Get-Content -Raw -LiteralPath $fixturePath | ConvertFrom-Json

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
    & cargo test -q -p anvl-runtime
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    $raw = (& cargo run -q -p anvl-runtime --bin anvl-runtime-conformance 2>&1 | Out-String)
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
}

Write-Host "Runtime conformance verified: $(@($expected.cases).Count) deterministic scenarios and $(@($expected.rust_tests).Count) focused tests."
