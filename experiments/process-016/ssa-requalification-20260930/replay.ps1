param([Parameter(Mandatory)][ValidateSet('windows', 'ubuntu')][string]$Platform)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent (Split-Path -Parent $PSScriptRoot))
Set-Location -LiteralPath $root
$linuxRoot = '/mnt/c/Users/Wilson/dev/repos/AILang'
$receiptPath = Join-Path $PSScriptRoot "receipt-$Platform.json"
$beforePath = Join-Path $PSScriptRoot "inputs-before-$Platform.json"
if ((Test-Path -LiteralPath $receiptPath) -or (Test-Path -LiteralPath $beforePath)) {
    throw 'Retain prior evidence; use a new evidence directory for another attempt.'
}

# Cargo metadata --no-deps established this local transitive closure, including
# SSA dev dependencies. Registry versions/checksums are bound by Cargo.lock.
$dependencyRoots = @('anvl-ssa', 'anvl-runtime', 'anvl-semantic', 'anvl-type',
    'anvl-diagnostic', 'anvl-spec', 'anvl-resolve', 'anvl-syntax') | ForEach-Object { "crates/$_" }
function Inputs {
    $paths = @(& rg --files @dependencyRoots spec)
    if ($LASTEXITCODE -ne 0) { throw 'Dependency inventory failed' }
    $paths += @('Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml',
        'conformance/cases/ssa/index.json', 'tools/ssa-conformance.ps1',
        'experiments/process-016/ssa-requalification-20260930/replay.ps1')
    if (Test-Path -LiteralPath '.cargo') { $paths += @(& rg --files --hidden .cargo) }
    $inputs = [ordered]@{}
    foreach ($path in ($paths | Sort-Object -Unique)) {
        $inputs[$path.Replace('\', '/')] = (Get-FileHash -Algorithm SHA256 -LiteralPath $path).Hash.ToLowerInvariant()
    }
    return $inputs
}
$before = Inputs
$before | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath $beforePath -Encoding utf8
$started = [DateTimeOffset]::Now.ToString('o')
$runs = [Collections.Generic.List[object]]::new()
function Cargo-Command([string]$Name, [string[]]$Arguments) {
    $stdout = Join-Path $PSScriptRoot "$Name-$Platform.stdout.log"
    $stderr = Join-Path $PSScriptRoot "$Name-$Platform.stderr.log"
    if ($Platform -eq 'windows') {
        & cargo @Arguments > $stdout 2> $stderr
    } else {
        # Every argument here is a fixed literal owned by this script, not input.
        & wsl -d Ubuntu -- bash -lc "cd '$linuxRoot' && CARGO_TARGET_DIR=target/m1e004-wsl cargo $($Arguments -join ' ')" > $stdout 2> $stderr
    }
    $exit = $LASTEXITCODE
    $runs.Add([ordered]@{ command = @('cargo') + $Arguments; exit_code = $exit;
        stdout = [IO.Path]::GetFileName($stdout); stderr = [IO.Path]::GetFileName($stderr);
        stdout_sha256 = (Get-FileHash -Algorithm SHA256 -LiteralPath $stdout).Hash.ToLowerInvariant();
        stderr_sha256 = (Get-FileHash -Algorithm SHA256 -LiteralPath $stderr).Hash.ToLowerInvariant() })
    Write-Host "$Platform $Name exit $exit"
    if ($exit -ne 0) { throw "Cargo command failed: $Name; retain logs" }
}
Cargo-Command 'toolchain' @('--version')
Cargo-Command 'focused' @('test', '--locked', '--offline', '-p', 'anvl-ssa', '--test', 'core_ssa', '--test', 'shift_semantics')
Cargo-Command 'canonical' @('run', '--locked', '--offline', '-q', '-p', 'anvl-ssa', '--bin', 'anvl-ssa-conformance')

# Use the existing conformance policy and exact property-order comparison.
$fixture = Get-Content -Raw -LiteralPath 'conformance/cases/ssa/index.json' | ConvertFrom-Json
$actual = Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot "canonical-$Platform.stdout.log") | ConvertFrom-Json
$expectedJson = $fixture.canonical_result | ConvertTo-Json -Compress -Depth 20
$actualJson = $actual | ConvertTo-Json -Compress -Depth 20
if ($expectedJson -cne $actualJson) { throw 'Canonical SSA result differs from the frozen fixture' }
$focused = Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot "focused-$Platform.stdout.log")
if ($focused -notmatch '34 passed; 0 failed; 0 ignored' -or $focused -notmatch '7 passed; 0 failed; 0 ignored') {
    throw 'Expected current Core SSA and approved-shift suite results are absent'
}
$after = Inputs
if (($before | ConvertTo-Json -Compress) -cne ($after | ConvertTo-Json -Compress)) {
    throw 'SSA dependency inputs changed during replay; do not qualify'
}
$binary = if ($Platform -eq 'windows') { 'target/debug/anvl-ssa-conformance.exe' } else { 'target/m1e004-wsl/debug/anvl-ssa-conformance' }
[ordered]@{
    scope = 'Current bounded SSA conformance and approved checked shifts; not full integration, historical campaign replay or whole-worktree immutability.'
    platform = $Platform; started_at = $started; finished_at = [DateTimeOffset]::Now.ToString('o');
    target_directory = if ($Platform -eq 'windows') { 'target' } else { 'target/m1e004-wsl' };
    input_inventory = [IO.Path]::GetFileName($beforePath);
    input_inventory_sha256 = (Get-FileHash -Algorithm SHA256 -LiteralPath $beforePath).Hash.ToLowerInvariant();
    unchanged_dependency_inputs = $true; inputs = $before; runs = $runs;
    focused_tests_passed = 41; canonical_matches_frozen_fixture = $true;
    binary = $binary; binary_sha256 = (Get-FileHash -Algorithm SHA256 -LiteralPath $binary).Hash.ToLowerInvariant()
} | ConvertTo-Json -Depth 12 | Set-Content -LiteralPath $receiptPath -Encoding utf8
Write-Host "$Platform current SSA qualification passed: 34 core tests, 7 shift tests, exact canonical fixture."
