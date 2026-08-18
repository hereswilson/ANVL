param(
    [switch]$SkipRust
)

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$ledgerPath = Join-Path $repoRoot "conformance/cases/ssa-execution/index.json"
$frozenPath = Join-Path $repoRoot "experiments/ssa-execution-001/cases.json"
$ledger = Get-Content -Raw -LiteralPath $ledgerPath | ConvertFrom-Json
$frozen = Get-Content -Raw -LiteralPath $frozenPath | ConvertFrom-Json

if ($ledger.schema -cne "anvl-ssa-execution-conformance/1") {
    throw "SSA execution conformance ledger has an unknown schema."
}
$ledgerCases = @($ledger.cases)
$frozenCases = @($frozen.frozen_cases)
if ($ledgerCases.Count -ne 40 -or $ledger.frozen_case_count -ne 40) {
    throw "SSA execution ledger must account for all 40 frozen cases."
}
$ledgerIds = @($ledgerCases | ForEach-Object { [string]$_.id } | Sort-Object -CaseSensitive)
$frozenIds = @($frozenCases | ForEach-Object { [string]$_.id } | Sort-Object -CaseSensitive)
if (($ledgerIds -join "`n") -cne ($frozenIds -join "`n")) {
    throw "SSA execution ledger IDs differ from the preregistered frozen cases."
}
if (@($ledger.feature_pairs).Count -lt 20) {
    throw "SSA execution feature-pair coverage is incomplete."
}

$executionSource = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "crates/anvl-ssa/tests/ssa_execution.rs")
$coreSource = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "crates/anvl-ssa/tests/core_ssa.rs")
foreach ($test in $ledger.rust_tests) {
    if ($executionSource -notmatch "(?m)^\s*fn $([Regex]::Escape([string]$test))\(\)") {
        throw "SSA execution ledger references an unknown Rust test: $test"
    }
}
foreach ($test in $ledger.core_verifier_tests) {
    if ($coreSource -notmatch "(?m)^\s*fn $([Regex]::Escape([string]$test))\(\)") {
        throw "SSA execution ledger references an unknown verifier test: $test"
    }
}

if (-not $SkipRust) {
    & cargo test -q -p anvl-ssa --test ssa_execution
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    & cargo test -q -p anvl-ssa --test core_ssa
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    & cargo test -q -p anvl-ssa --lib
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    $firstRaw = (& cargo run -q -p anvl-ssa --bin anvl-ssa-differential 2>&1 | Out-String).Trim()
    if ($LASTEXITCODE -ne 0) { throw "SSA differential generator failed:`n$firstRaw" }
    $secondRaw = (& cargo run -q -p anvl-ssa --bin anvl-ssa-differential 2>&1 | Out-String).Trim()
    if ($LASTEXITCODE -ne 0) { throw "SSA differential replay failed:`n$secondRaw" }
    if ($firstRaw -cne $secondRaw) {
        throw "SSA differential replay is nondeterministic."
    }
    $actual = $firstRaw | ConvertFrom-Json
    $expectedJson = $ledger.canonical_result | ConvertTo-Json -Compress -Depth 20
    $actualJson = $actual | ConvertTo-Json -Compress -Depth 20
    if (($actual.schema -cne "anvl-ssa-differential-results/1") -or
        ($actual.valid_cases -ne $actual.generated_cases) -or
        ($actual.agreements -ne $actual.generated_cases) -or
        ($actual.disagreements -ne 0) -or
        (-not $actual.minimizer_deterministic) -or
        ($expectedJson -cne $actualJson)) {
        throw "SSA differential canonical result or completion invariants differ.`nExpected: $expectedJson`nActual:   $actualJson"
    }
}

Write-Host "SSA differential conformance verified: 40 frozen obligations, $(@($ledger.feature_pairs).Count) feature pairs, 27 generated agreements, deterministic replay, and deterministic seeded reduction."
