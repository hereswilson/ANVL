param([string]$Python = $env:ANVL_NATIVE_PROBE_PYTHON)
$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$manifest = Join-Path $PSScriptRoot 'host-bridge/Cargo.toml'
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
$producer = Join-Path $target ('debug/anvl-native-host-bridge' + $(if ($IsWindows) { '.exe' } else { '' }))
& $Python -B (Join-Path $PSScriptRoot 'test-host.py') $producer
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
& $Python -B (Join-Path $PSScriptRoot 'test-host-lower.py') $producer --emission
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
& $Python -B (Join-Path $PSScriptRoot 'test-host-record.py')
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
& $Python -B (Join-Path $PSScriptRoot 'test-host-session.py') $producer
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
& $Python -B (Join-Path $PSScriptRoot 'test-host-mutations.py') $producer
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
& $Python -B (Join-Path $PSScriptRoot 'test-host-native-record.py')
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
Write-Output 'Host source, protocol, native text/injection and recorded native evidence checks pass; heavy native campaigns are not rerun here.'
exit 0
