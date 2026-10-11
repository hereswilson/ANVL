param([string]$Python = $env:ANVL_NATIVE_PROBE_PYTHON, [switch]$LocalArtifacts)
$ErrorActionPreference = 'Stop'
if ([string]::IsNullOrWhiteSpace($Python)) { $Python = if ($IsWindows) { 'python' } else { 'python3' } }
$null = Get-Command $Python -ErrorAction Stop
& $Python -B (Join-Path $PSScriptRoot 'test-native-tools.py')
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
& $Python -B (Join-Path $PSScriptRoot '../log-cli-001/native-memory-part30-receipt-check.py')
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
& $Python -B (Join-Path $PSScriptRoot 'closeout/test_check.py')
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
[string[]]$closeoutArguments = if ($LocalArtifacts) { '--local-artifacts' } else { @() }
& $Python -B (Join-Path $PSScriptRoot 'closeout/check.py') @closeoutArguments
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
Write-Output 'M3 closeout package, evidence, comparison and owner boundary verified; no new native execution; existing owner approval is verified, never inferred.'
exit 0
