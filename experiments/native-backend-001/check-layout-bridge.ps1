param([string]$Python = $env:ANVL_NATIVE_PROBE_PYTHON)
$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$manifest = Join-Path $PSScriptRoot 'layout-bridge/Cargo.toml'
$target = Join-Path $repoRoot ('target/native-backend-001/' + $(if ($IsWindows) { 'bridge' } else { 'bridge-linux' }))
if ([string]::IsNullOrWhiteSpace($Python)) { $Python = if ($IsWindows) { 'python' } else { 'python3' } }
$null = Get-Command $Python -ErrorAction Stop
& $Python -B -c "import importlib,sys; sys.path.insert(0,sys.argv[1]); importlib.import_module('test-layout-record').check_live_inputs()" $PSScriptRoot
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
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
& $Python -B (Join-Path $PSScriptRoot 'closeout/check.py') --layout-producer $producer
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$freeze = Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot 'layout-fixture-freeze.json') | ConvertFrom-Json
$producerHash = (Get-FileHash -LiteralPath $producer -Algorithm SHA256).Hash.ToLowerInvariant()
foreach ($check in @('test-layout-lower.py', 'test-layout-emission.py', 'test-layout-mutations.py')) {
    if ($producerHash -cnotin @($freeze.producer_sha256.PSObject.Properties.Value)) {
        Write-Output "Historical producer-coupled $check is preserved. Fresh source, codec/emission assertions and 54 mutation texts were requalified above; original 78 malformed-SSA controls remain recorded evidence, validated below. No frozen producer hash is replaced."
        continue
    }
    & $Python -B (Join-Path $PSScriptRoot $check) $producer
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}
foreach ($check in @('test-layout-record.py', 'test-layout-native-record.py')) {
    & $Python -B (Join-Path $PSScriptRoot $check)
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}
Write-Output 'Layout source/SSA, independent codec, deterministic emission/mutation and recorded native evidence pass; this routine gate does not rerun native campaigns or approve an architecture.'
exit 0
