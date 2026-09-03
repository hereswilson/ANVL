param([Parameter(Mandatory = $true)][string]$WasmTools)
$ErrorActionPreference = "Stop"
$validator = Join-Path $PSScriptRoot "validate-restricted.ps1"

function Invoke-Policy([string]$InputPath) {
    & pwsh -NoProfile -File $validator -WasmTools $WasmTools -InputPath $InputPath 2>&1 | Out-String | Out-Null
    $LASTEXITCODE
}

$valid = Join-Path $PSScriptRoot "quickstart.wat"
if ((Invoke-Policy $valid) -ne 0) { throw "Strict no-capability Core proof was rejected." }

foreach ($name in @("invalid-ambient-import.wat", "invalid-unbounded-memory.wat", "invalid-simd.wat")) {
    if ((Invoke-Policy (Join-Path $PSScriptRoot $name)) -eq 0) {
        throw "Restricted policy accepted $name."
    }
}

Write-Host "Restricted Core policy tests passed (valid proof + 3 negative controls)."
exit 0
