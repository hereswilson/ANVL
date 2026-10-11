param(
    [switch]$SkipRust
)

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$fixturePath = Join-Path $repoRoot "conformance/cases/ssa/index.json"
$fixture = Get-Content -Raw -LiteralPath $fixturePath | ConvertFrom-Json

if ($fixture.schema -cne "anvl-ssa-conformance-cases/1" -or @($fixture.rust_tests).Count -lt 25) {
    throw "Core SSA conformance fixture is incomplete or has an unknown schema."
}

$testSource = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "crates/anvl-ssa/tests/core_ssa.rs")
foreach ($test in $fixture.rust_tests) {
    if ($testSource -notmatch "(?m)^\s*fn $([Regex]::Escape([string]$test))\(\)") {
        throw "Core SSA conformance references an unknown Rust test: $test"
    }
}

if (-not $SkipRust) {
    & cargo test -q -p anvl-ssa --test core_ssa
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    $raw = (& cargo run -q -p anvl-ssa --bin anvl-ssa-conformance 2>&1 | Out-String)
    if ($LASTEXITCODE -ne 0) {
        throw "Core SSA conformance binary failed:`n$raw"
    }
    $actual = $raw | ConvertFrom-Json
    if ($actual.schema -cne "anvl-ssa-conformance-results/1") {
        throw "Core SSA conformance result has an unknown schema."
    }
    $expectedJson = $fixture.canonical_result | ConvertTo-Json -Compress -Depth 20
    $actualJson = $actual | ConvertTo-Json -Compress -Depth 20
    if ($expectedJson -cne $actualJson) {
        throw "Core SSA conformance differs from the frozen fixture.`nExpected: $expectedJson`nActual:   $actualJson"
    }
}

Write-Host "Core SSA corpus metadata verified: $(@($fixture.rust_tests).Count) declared test entries; Rust tests/artifact execution skipped: $SkipRust."
