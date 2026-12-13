$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$python = (Get-Command python -ErrorAction SilentlyContinue).Source
if ([string]::IsNullOrWhiteSpace($python)) { $python = (Get-Command python3).Source }
Push-Location $repoRoot
try {
    & $python experiments/source-elaboration-001/test_oracle.py
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    # This experiment owns the elaboration seam. The aggregate runs all targets
    # with the CLI enabled, including the expensive log and array suites.
    & cargo test --locked --offline -p anvl-elaborate --test source_elaboration
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    & $python experiments/source-elaboration-001/test_oracle.py --summary
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}
finally {
    Pop-Location
}
