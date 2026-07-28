$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$index = Get-Content -Raw -LiteralPath (Join-Path $repoRoot "conformance/cases/index.json") | ConvertFrom-Json
$schemaPath = Join-Path $repoRoot "spec/schemas/source-conformance-case.schema.json"
$executableName = if ($IsWindows) { "anvl-source-inspect.exe" } else { "anvl-source-inspect" }
$executablePath = Join-Path $repoRoot "target/debug/$executableName"

& cargo build --quiet --manifest-path (Join-Path $repoRoot "Cargo.toml") -p anvl-syntax --bin anvl-source-inspect
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$sourceCases = @($index.cases | Where-Object { $_.id.StartsWith("source.", [StringComparison]::Ordinal) })
if ($sourceCases.Count -eq 0) {
    throw "Source conformance corpus is empty."
}
foreach ($entry in $sourceCases) {
    $casePath = Join-Path $repoRoot $entry.path
    if (-not (Test-Json -LiteralPath $casePath -SchemaFile $schemaPath)) {
        throw "Source conformance schema validation failed: $($entry.path)"
    }
    $case = Get-Content -Raw -LiteralPath $casePath | ConvertFrom-Json
    if ($case.id -cne $entry.id) {
        throw "Source conformance identity mismatch: $($entry.id)"
    }

    $arguments = @("--hex", [string]$case.input_hex)
    foreach ($position in $case.expected.positions) {
        $arguments += @("--position", [string]$position.offset)
    }
    $first = (& $executablePath @arguments) -join "`n"
    if ($LASTEXITCODE -ne 0) { throw "Source conformance execution failed: $($entry.id)" }
    $second = (& $executablePath @arguments) -join "`n"
    if ($LASTEXITCODE -ne 0 -or $first -cne $second) {
        throw "Source conformance output is not deterministic: $($entry.id)"
    }
    $actual = $first | ConvertFrom-Json

    if ($actual.accepted -ne $case.expected.accepted -or $actual.bytes_hex -cne $case.input_hex) {
        throw "Source conformance acceptance or byte preservation mismatch: $($entry.id)"
    }
    $actualDiagnostics = $actual.diagnostics | ConvertTo-Json -Compress -Depth 5
    $expectedDiagnostics = $case.expected.diagnostics | ConvertTo-Json -Compress -Depth 5
    $actualPositions = $actual.positions | ConvertTo-Json -Compress -Depth 5
    $expectedPositions = $case.expected.positions | ConvertTo-Json -Compress -Depth 5
    if ($actualDiagnostics -cne $expectedDiagnostics -or $actualPositions -cne $expectedPositions) {
        throw "Source conformance diagnostic or position mismatch: $($entry.id)"
    }
}

Write-Host "Source conformance verified: $($sourceCases.Count) cases."
