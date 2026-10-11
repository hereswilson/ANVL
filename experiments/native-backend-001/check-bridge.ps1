param([string]$Python = $env:ANVL_NATIVE_PROBE_PYTHON)
$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$manifest = Join-Path $PSScriptRoot 'bridge/Cargo.toml'
$target = Join-Path $repoRoot ('target/native-backend-001/' + $(if ($IsWindows) { 'bridge' } else { 'bridge-linux' }))
if ([string]::IsNullOrWhiteSpace($Python)) { $Python = if ($IsWindows) { 'python' } else { 'python3' } }
$null = Get-Command $Python -ErrorAction Stop
foreach ($arguments in @(
    @('fmt', '--manifest-path', $manifest, '--check'),
    @('test', '--offline', '--locked', '--manifest-path', $manifest, '--target-dir', $target),
    @('clippy', '--offline', '--locked', '--manifest-path', $manifest, '--target-dir', $target, '--all-targets', '--', '-D', 'warnings'),
    @('build', '--offline', '--locked', '--manifest-path', $manifest, '--target-dir', $target)
)) {
    & cargo @arguments
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}
$producer = Join-Path $target ('debug/anvl-native-probe-bridge' + $(if ($IsWindows) { '.exe' } else { '' }))
& $Python -B (Join-Path $PSScriptRoot 'test-bridge.py') $producer
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
& $Python -B (Join-Path $PSScriptRoot 'test-lowering.py') $producer
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$p03Producer = Join-Path $target ('debug/p03' + $(if ($IsWindows) { '.exe' } else { '' }))
& $Python -B (Join-Path $PSScriptRoot 'test-p03-current.py') $p03Producer
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
& $Python -B (Join-Path $PSScriptRoot 'test-calls.py') $p03Producer --emission
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
& $Python -B (Join-Path $PSScriptRoot 'test-calls-codec.py') $p03Producer
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
foreach ($check in @('test-exhaustive.py', 'test-scalar-record.py', 'test-calls-record.py', 'test-p04.py', 'test-batch.py')) {
    & $Python -B (Join-Path $PSScriptRoot $check)
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}
& (Join-Path $PSScriptRoot 'check-host-bridge.ps1') -Python $Python
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
& (Join-Path $PSScriptRoot 'check-layout-bridge.ps1') -Python $Python
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
Write-Output 'M3 bridges, closed lowering, codecs, evidence bindings and P04-P08 focused controller checks verified; broad native execution is a separate campaign and architecture approval is never inferred from these checks.'
exit 0
