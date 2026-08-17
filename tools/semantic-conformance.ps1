param(
    [switch]$SkipRust
)

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$index = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "conformance/cases/index.json") | ConvertFrom-Json
$schema = Join-Path $repoRoot "spec/schemas/semantic-conformance-case.schema.json"
$testSource = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "crates/anvl-semantic/tests/semantic_graph.rs")
$cases = @($index.cases | Where-Object { $_.id -like "semantic.*" })

if ($cases.Count -lt 5) {
    throw "Semantic conformance requires the five M1C-001 scenario classes."
}

$tests = [Collections.Generic.HashSet[string]]::new([StringComparer]::Ordinal)
foreach ($entry in $cases) {
    $path = Join-Path $repoRoot $entry.path
    if (-not (Test-Json -LiteralPath $path -SchemaFile $schema)) {
        throw "Semantic conformance schema failure: $($entry.path)"
    }
    $case = Get-Content -Raw -LiteralPath $path | ConvertFrom-Json
    if ($case.id -cne $entry.id) {
        throw "Semantic conformance identity mismatch: $($entry.path)"
    }
    foreach ($test in $case.rust_tests) {
        if ($testSource -notmatch "(?m)^fn $([Regex]::Escape([string]$test))\(\)") {
            throw "Semantic conformance references an unknown Rust test: $test"
        }
        $null = $tests.Add([string]$test)
    }
}

if (-not $SkipRust) {
    & cargo test --manifest-path (Join-Path $repoRoot "Cargo.toml") -p anvl-semantic --test semantic_graph
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

Write-Host "Semantic conformance verified: $($cases.Count) scenario classes, $($tests.Count) executable tests."
