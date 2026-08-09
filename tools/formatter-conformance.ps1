$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$index = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "conformance/cases/index.json") | ConvertFrom-Json
$schemaPath = Join-Path $repoRoot "spec/schemas/formatter-conformance-case.schema.json"
$executableName = if ($IsWindows) { "anvl-format-inspect.exe" } else { "anvl-format-inspect" }
$executablePath = Join-Path $repoRoot "target/debug/$executableName"

& cargo build --quiet --manifest-path (Join-Path $repoRoot "Cargo.toml") -p anvl-syntax --bin anvl-format-inspect
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$cases = @($index.cases | Where-Object { $_.id.StartsWith("formatter.", [StringComparison]::Ordinal) })
if ($cases.Count -eq 0) { throw "Formatter conformance corpus is empty." }
foreach ($entry in $cases) {
    $casePath = Join-Path $repoRoot $entry.path
    if (-not (Test-Json -LiteralPath $casePath -SchemaFile $schemaPath)) {
        throw "Formatter conformance schema validation failed: $($entry.path)"
    }
    $case = Get-Content -Raw -LiteralPath $casePath | ConvertFrom-Json
    if ($case.id -cne $entry.id) { throw "Formatter conformance identity mismatch: $($entry.id)" }
    $arguments = @(
        "--hex", [string]$case.input_hex,
        "--max-operations", [string]$case.limits.max_operations,
        "--max-output-bytes", [string]$case.limits.max_output_bytes
    )
    $first = (& $executablePath @arguments) -join "`n"
    if ($LASTEXITCODE -ne 0) { throw "Formatter conformance execution failed: $($entry.id)" }
    $second = (& $executablePath @arguments) -join "`n"
    if ($LASTEXITCODE -ne 0 -or $first -cne $second) {
        throw "Formatter conformance output is not deterministic: $($entry.id)"
    }
    $actual = $first | ConvertFrom-Json
    $expected = $case.expected
    if ($actual.outcome -cne $expected.outcome -or
        $actual.output_hex -cne $expected.output_hex -or
        $actual.idempotent -ne $expected.idempotent -or
        $actual.syntax_equivalent -ne $expected.syntax_equivalent) {
        throw "Formatter conformance mismatch: $($entry.id)"
    }
}

Write-Host "Formatter conformance verified: $($cases.Count) cases."
