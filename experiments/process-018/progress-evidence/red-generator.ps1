param([switch]$Write, [switch]$Verify, [switch]$Library,
    [string]$Root = (Split-Path -Parent $PSScriptRoot))
$ErrorActionPreference = 'Stop'

function Get-ProgressDashboard([string]$Root) {
    return "# ANVL progress`n`nNot implemented.`n"
}

function Write-ProgressDashboard([string]$Root) {
    [IO.File]::WriteAllText((Join-Path $Root 'PROGRESS.md'), (Get-ProgressDashboard $Root), [Text.UTF8Encoding]::new($false))
}

function Assert-ProgressDashboard([string]$Root) {
    if (-not (Test-Path (Join-Path $Root 'PROGRESS.md')) -or
        [IO.File]::ReadAllText((Join-Path $Root 'PROGRESS.md')) -cne (Get-ProgressDashboard $Root)) {
        throw 'stale progress dashboard: review owning records, then run tools/design-check.ps1 -RecordReview'
    }
}

if ($Library) { return }
if ($Write -and $Verify) { throw 'Choose Write or Verify, not both.' }
if ($Write) { Write-ProgressDashboard $Root }
if ($Write -or $Verify) { Assert-ProgressDashboard $Root; Write-Output 'Progress dashboard verified.' }
else { Get-ProgressDashboard $Root }
