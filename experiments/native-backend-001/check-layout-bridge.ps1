param([string]$Python = $env:ANVL_NATIVE_PROBE_PYTHON)
$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$manifest = Join-Path $PSScriptRoot 'layout-bridge/Cargo.toml'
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
$producer = Join-Path $target ('debug/anvl-native-layout-bridge' + $(if ($IsWindows) { '.exe' } else { '' }))
foreach ($check in @('test-layout.py', 'test-layout-lower.py')) {
    & $Python -B (Join-Path $PSScriptRoot $check) $producer
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}
& $Python -B (Join-Path $PSScriptRoot 'test-layout-record.py')
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
Write-Output 'Layout graph/SSA/independent corpus, closed admission, layout arithmetic and recorded evidence pass; native layout emission/execution remain pending.'
exit 0
