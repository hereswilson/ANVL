# Run in a clean pwsh -NoProfile process. No network or workspace build.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$gate = Join-Path $root 'scripts/check.ps1'
$scan = Join-Path $PSScriptRoot 'supply-chain-check.ps1'
$lock = Join-Path $root 'Cargo.lock'
$packages = (Select-String -LiteralPath $lock -Pattern '^name = ' | Measure-Object).Count
$calls = [Collections.Generic.List[string]]::new()
function cargo { throw "unexpected cargo invocation: $args" }
function cargo-audit {
    $calls.Add($args -join ' ')
    $global:LASTEXITCODE = 0
    if ($args[1] -eq '--version') { return 'cargo-audit-audit 0.22.2' }
    if ($scenario -eq 'failed') { $global:LASTEXITCODE = 17; return }
    if ($scenario -eq 'empty') { return }
    $updated = [datetimeoffset]::UtcNow
    if ($scenario -eq 'stale') { $updated = $updated.AddDays(-100) }
    $issues = if ($scenario -eq 'finding') { 1 } else { 0 }
    $settings = @{ ignore = @(); target_arch = @(); target_os = @(); severity = $null }
    if ($scenario -eq 'ignored') { $settings.ignore = @('RUSTSEC-TEST') }
    if ($scenario -eq 'filtered') { $settings.target_os = @('linux') }
    if ($scenario -eq 'arch') { $settings.target_arch = @('x86_64') }
    if ($scenario -eq 'severity') { $settings.severity = 'high' }
    @{
        settings = $settings
        database = @{ 'last-commit' = 'a' * 40; 'last-updated' = $updated.ToString('o'); 'advisory-count' = 10 }
        lockfile = @{ 'dependency-count' = if ($scenario -eq 'short') { $packages - 1 } else { $packages } }
        vulnerabilities = @{ found = ($issues -gt 0); count = $issues; list = @() }
        warnings = @{}
    } | ConvertTo-Json -Compress
}

function ExpectFailure([scriptblock]$Action, $reason) {
    try { & $Action } catch {
        if ($_.Exception.Message -notlike "*$reason*") { throw }
        return
    }
    throw "expected failure: $reason"
}

function CheckConfig([string]$location, [string]$cargoDir) {
    # Simulate only the existence check; never create or read user config.
    function Test-Path([string]$LiteralPath) {
        $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($LiteralPath) -ceq $location
    }
    $priorDir = $env:CARGO_HOME
    try {
        $env:CARGO_HOME = $cargoDir
        $calls.Clear()
        ExpectFailure { & $scan -AuditOnly } 'audit.toml detected'
        if ($calls.Count) { throw 'checker ran despite implicit configuration' }
    } finally { $env:CARGO_HOME = $priorDir }
}

Push-Location $PSScriptRoot
try {
    $scenario = 'clean'
    & $scan -AuditOnly
    if (($calls -join '|') -cne "audit --version|audit --file $lock --json") {
        throw "unexpected audit arguments: $calls"
    }
    $scenario = 'empty'
    ExpectFailure { & $scan -AuditOnly } 'without a report'
    foreach ($scenario in 'stale', 'short') {
        ExpectFailure { & $scan -AuditOnly } 'stale or lockfile changed'
    }
    $scenario = 'finding'
    ExpectFailure { & $scan -AuditOnly } 'zero vulnerabilities'
    foreach ($scenario in 'ignored', 'filtered', 'arch', 'severity') {
        ExpectFailure { & $scan -AuditOnly } 'unfiltered'
    }
    CheckConfig (Join-Path $root '.cargo/audit.toml') ''
    CheckConfig (Join-Path $HOME '.cargo/audit.toml') ''
    CheckConfig (Join-Path $root 'audit-fixture/audit.toml') 'audit-fixture'
    $scenario = 'failed'
    foreach ($options in @(@{}, @{ReuseSlowTests=$true}, @{Level='Milestone'})) {
        $calls.Clear()
        ExpectFailure { & $gate @options } 'cargo-audit exited 17'
        if ($calls.Count -ne 2) { throw 'audit was skipped or repeated' }
    }
    $calls.Clear()
    $prior = $env:CI
    try {
        $env:CI = $null
        & $gate -Level Edit -Test bootstrap_lexer -Plan
        if ($LASTEXITCODE -ne 0 -or $calls.Count) { throw 'Edit plan ran cargo-audit or failed' }
    } finally { $env:CI = $prior }
} finally { Pop-Location }
Write-Host 'Audit controls passed: lock, config, filters, empty/stale/short/finding, failed Commit/reuse/Milestone, offline Edit plan.'
