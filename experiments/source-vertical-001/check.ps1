$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$python = (Get-Command python -ErrorAction SilentlyContinue).Source
if ([string]::IsNullOrWhiteSpace($python)) { $python = (Get-Command python3).Source }
Push-Location $repoRoot
try {
    & $python experiments/source-vertical-001/test_vertical.py
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    & cargo test --locked --offline -p anvl-change source_vertical_assurance -- --nocapture
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    & $python experiments/source-vertical-001/test_vertical.py --summary
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}
finally {
    Pop-Location
}
