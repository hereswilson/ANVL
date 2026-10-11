param([Parameter(Mandatory)][ValidateSet('windows', 'ubuntu_wsl')][string]$HostId)
$ErrorActionPreference = 'Stop'
$repo = (Resolve-Path (Join-Path $PSScriptRoot '../../..')).Path
Set-Location -LiteralPath $repo
$run = Join-Path $PSScriptRoot $HostId
if (Test-Path -LiteralPath $run) { throw 'Replay directory must be new; retain earlier runs.' }
$null = New-Item -ItemType Directory -Path $run
$inputs = @('Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml', 'spec/operators.json',
    'spec/decisions/0048-checked-count-fixed-width-shifts.md',
    'semantics/independent/operator-model.ps1',
    'semantics/independent/fixtures/operators.json', 'semantics/independent/fixtures/operators.expected.json',
    'semantics/independent/fixtures/operators.current-0048.json', 'semantics/independent/fixtures/operators.current-0048.expected.json',
    'crates/anvl-type/tests/operator_typing.rs', 'experiments/operator-typing-001/results.json',
    'experiments/process-016/operator-requalification-20260930/controls.ps1',
    'experiments/process-016/operator-requalification-20260930/replay.ps1',
    'experiments/process-016/operator-requalification-20260930/operator-model.pre-0048.ps1')
foreach ($crate in @('anvl-type', 'anvl-diagnostic', 'anvl-resolve', 'anvl-spec', 'anvl-syntax')) {
    $inputs += "crates/$crate/Cargo.toml"
    if (Test-Path -LiteralPath "crates/$crate/build.rs") { $inputs += "crates/$crate/build.rs" }
    $inputs += Get-ChildItem -LiteralPath "crates/$crate/src" -Recurse -File -Filter '*.rs' | ForEach-Object { [IO.Path]::GetRelativePath($repo, $_.FullName).Replace('\', '/') }
}
$inputs += Get-ChildItem -LiteralPath 'spec/schemas' -File -Filter '*.json' | ForEach-Object { [IO.Path]::GetRelativePath($repo, $_.FullName).Replace('\', '/') }
$inputs += @('spec/spec-graph.json', 'spec/diagnostics.json', 'spec/unicode/DerivedCoreProperties-17.0.0.txt', 'spec/unicode/confusables-17.0.0.txt')
$inputs += @(Get-ChildItem -LiteralPath '.cargo' -File -ErrorAction SilentlyContinue | ForEach-Object { [IO.Path]::GetRelativePath($repo, $_.FullName).Replace('\', '/') })
function Snapshot {
    $hashes = [ordered]@{}
    foreach ($path in $inputs | Sort-Object -Unique) { $hashes[$path] = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant() }
    return $hashes
}
$before = Snapshot
$before | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath (Join-Path $run 'inputs-before.json')
$commands = [Collections.Generic.List[object]]::new()
$pwsh = Join-Path $PSHOME $(if ($IsWindows) { 'pwsh.exe' } else { 'pwsh' })
function Run([string]$Name, [string]$Executable, [string[]]$Arguments) {
    $stdout = Join-Path $run "$Name.stdout.log"
    $stderr = Join-Path $run "$Name.stderr.log"
    & $Executable @Arguments 1> $stdout 2> $stderr
    $exitCode = $LASTEXITCODE
    $commands.Add([ordered]@{ name = $Name; executable = $Executable; argv = $Arguments; exit_code = $exitCode;
        stdout_sha256 = (Get-FileHash -LiteralPath $stdout -Algorithm SHA256).Hash.ToLowerInvariant();
        stderr_sha256 = (Get-FileHash -LiteralPath $stderr -Algorithm SHA256).Hash.ToLowerInvariant() })
    $commands | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath (Join-Path $run 'commands.json')
    Get-Content -LiteralPath $stdout
    Get-Content -LiteralPath $stderr
    if ($exitCode -ne 0) { throw "$Name failed with exit $exitCode" }
}
Run 'model' $pwsh @('-NoProfile', '-File', 'semantics/independent/operator-model.ps1')
Run 'emitted-model' $pwsh @('-NoProfile', '-File', 'semantics/independent/operator-model.ps1', '-Emit')
$emitted = (Get-Content -Raw -LiteralPath (Join-Path $run 'emitted-model.stdout.log') | ConvertFrom-Json) | ConvertTo-Json -Compress -Depth 40
$expected = (Get-Content -Raw -LiteralPath 'semantics/independent/fixtures/operators.current-0048.expected.json' | ConvertFrom-Json) | ConvertTo-Json -Compress -Depth 40
if ($emitted -cne $expected) { throw 'Emitted model differs from independently authored expected results.' }
Run 'controls' $pwsh @('-NoProfile', '-File', (Join-Path $PSScriptRoot 'controls.ps1'), '-RunRoot', (Join-Path $run 'controls'))
Run 'rust-operator-typing' (Get-Command cargo).Source @('test', '--offline', '--locked', '-p', 'anvl-type', '--test', 'operator_typing')
$after = Snapshot
$after | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath (Join-Path $run 'inputs-after.json')
if (($before | ConvertTo-Json -Compress) -cne ($after | ConvertTo-Json -Compress)) { throw 'Scoped operator inputs changed during replay.' }
[ordered]@{ host_id = $HostId; powershell_version = $PSVersionTable.PSVersion.ToString(); operating_system = $PSVersionTable.OS;
    input_count = $before.Count; inputs_unchanged = $true; expected_canonical_equality = $true;
    before_sha256 = (Get-FileHash -LiteralPath (Join-Path $run 'inputs-before.json')).Hash.ToLowerInvariant();
    after_sha256 = (Get-FileHash -LiteralPath (Join-Path $run 'inputs-after.json')).Hash.ToLowerInvariant();
    commands_sha256 = (Get-FileHash -LiteralPath (Join-Path $run 'commands.json')).Hash.ToLowerInvariant()
} | ConvertTo-Json | Set-Content -LiteralPath (Join-Path $run 'result.json')
Write-Output "Operator replay passed on $HostId; $($before.Count) scoped inputs unchanged."
