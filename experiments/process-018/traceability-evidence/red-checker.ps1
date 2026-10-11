param([switch]$Write, [switch]$Verify, [switch]$RequireFresh, [switch]$Library,
    [string]$Root = (Split-Path -Parent $PSScriptRoot))
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'progress.ps1') -Library

function Get-TraceabilityReport([string]$Root) {
    return [ordered]@{ schema = 'anvl-traceability/1'; research = @(); routes = @(); code = @(); evidence = @() }
}

if ($Library) { return }
$report = Get-TraceabilityReport $Root
$json = ($report | ConvertTo-Json -Depth 30).Replace("`r`n", "`n") + "`n"
$path = Get-ProgressPath $Root 'experiments/process-018/traceability.json'
if ($Write -and $Verify) { throw 'Choose Write or Verify, not both.' }
if ($Write) { [IO.File]::WriteAllText($path, $json, [Text.UTF8Encoding]::new($false)) }
if ($Verify -and (-not (Test-Path -LiteralPath $path) -or [IO.File]::ReadAllText($path) -cne $json)) { throw 'stale traceability report: review owners, then run tools/design-check.ps1 -RecordReview' }
if ($RequireFresh -and @($report.evidence | Where-Object { $_.stale.Count }).Count) { throw 'trace evidence requires requalification' }
if ($Write -or $Verify) { Write-Output 'Traceability view verified; link coverage is not behavioral qualification.' }
else { $json }
