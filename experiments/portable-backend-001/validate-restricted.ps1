param(
    [Parameter(Mandatory = $true)][string]$WasmTools,
    [Parameter(Mandatory = $true)][string]$InputPath
)
$ErrorActionPreference = "Stop"

try {
    if (-not (Test-Path -LiteralPath $WasmTools -PathType Leaf)) { throw "Missing pinned wasm-tools executable." }
    if (-not (Test-Path -LiteralPath $InputPath -PathType Leaf)) { throw "Missing input module." }

    $validationOutput = & $WasmTools validate --features wasm1 $InputPath 2>&1 | Out-String
    if ($LASTEXITCODE -ne 0) { throw "Core 1.0 validation failed: $($validationOutput.Trim())" }

    $wat = & $WasmTools print $InputPath 2>&1 | Out-String
    if ($LASTEXITCODE -ne 0) { throw "Could not inspect module." }
    foreach ($forbidden in @("import", "memory", "table", "global", "start")) {
        if ($wat -match "\(\s*$forbidden\b") { throw "Restricted proof forbids $forbidden declarations." }
    }
    $exports = [regex]::Matches($wat, '\(export\s+"([^"]+)"\s+\(([^\s\)]+)')
    if ($exports.Count -ne 1 -or $exports[0].Groups[1].Value -cne "run" -or $exports[0].Groups[2].Value -cne "func") {
        throw "Restricted proof requires exactly one function export named run."
    }

    Write-Output "restricted-profile=accepted"
    exit 0
} catch {
    [Console]::Error.WriteLine($_.Exception.Message)
    exit 2
}
