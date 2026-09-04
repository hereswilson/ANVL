$ErrorActionPreference = 'Stop'
# An unrelated prior native failure must not poison a successful PowerShell-only check.
$global:LASTEXITCODE = 17
& (Join-Path $PSScriptRoot 'check.ps1') -RecordedEvidenceOnly
if ($LASTEXITCODE -ne 0) { throw 'Evidence check did not explicitly report success.' }
Write-Host 'Standalone evidence mode is independent of an inherited native exit code.'
exit 0
