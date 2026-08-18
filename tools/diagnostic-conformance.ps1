[CmdletBinding()]
param([switch]$SkipRust)

$ErrorActionPreference = "Stop"
$repoRoot = Split-Path -Parent $PSScriptRoot
$casePath = Join-Path $repoRoot "conformance/cases/diagnostic-report/index.json"
$case = Get-Content -Raw -LiteralPath $casePath | ConvertFrom-Json

if ($case.schema -cne "anvl-diagnostic-conformance-cases/1" -or
    [int]$case.frozen_case_count -ne 48 -or [int]$case.frozen_mutation_count -ne 30 -or
    $case.authority_import_allowed -ne $false -or $case.workspace_application_allowed -ne $false) {
    throw "Diagnostic conformance boundary is stale."
}
if (@($case.cases).Count -ne 6) { throw "Diagnostic conformance groups are incomplete." }

if (-not $SkipRust) {
    & cargo test -p anvl-diagnostic --test diagnostic_report
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

$first = (& cargo run --quiet -p anvl-diagnostic --bin anvl-diagnostic-conformance | Out-String).Trim()
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$second = (& cargo run --quiet -p anvl-diagnostic --bin anvl-diagnostic-conformance | Out-String).Trim()
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
if ($first -cne $second) { throw "Diagnostic conformance output is nondeterministic." }

$result = $first | ConvertFrom-Json
if ($result.schema -cne "anvl-diagnostic-conformance/1" -or
    $result.report_id -notmatch '^sha256:[0-9a-f]{64}$' -or
    $result.diagnostic_id -notmatch '^sha256:[0-9a-f]{64}$' -or
    $result.repair_id -notmatch '^sha256:[0-9a-f]{64}$' -or
    $result.repair_state -cne "ready" -or [int]$result.canonical_bytes -le 0 -or
    [int]$result.lsp_bytes -le 0 -or [int]$result.sarif_bytes -le 0 -or
    [int]$result.lsp_diagnostics -ne 1 -or [int]$result.lsp_losses -lt 5 -or
    [int]$result.sarif_results -ne 1 -or [int]$result.sarif_fixes -ne 1) {
    throw "Diagnostic conformance output is incomplete."
}

Write-Output $first
