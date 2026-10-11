param(
    [Parameter(Mandatory)][ValidateSet('windows', 'ubuntu')][string]$Platform,
    [Parameter(Mandatory)][string]$Binary,
    [Parameter(Mandatory)][ValidatePattern('^[a-z0-9][a-z0-9-]{0,63}$')][string]$Label,
    [string]$Test = '',
    [switch]$Ignored,
    [string]$TemporaryDirectory = '',
    [string[]]$AdditionalInputs = @()
)
$ErrorActionPreference = 'Stop'
$repo = (Resolve-Path (Join-Path $PSScriptRoot '../../..')).Path
. "$repo/tools/runner-record.ps1"
foreach ($ending in @('inputs.json', 'envelope.json', 'stdout.log', 'stderr.log')) {
    if (Get-Item -LiteralPath "$PSScriptRoot/$Label-$Platform.$ending" -Force -ErrorAction SilentlyContinue) {
        throw 'Measurement output already exists; select a fresh Label.'
    }
}
$linuxRepo = '/mnt/c/Users/Wilson/dev/repos/AILang'
$runRoot = if ($Platform -eq 'windows') { $repo } else { $linuxRepo }
$suffix = if ($Platform -eq 'windows') { '.exe' } else { '' }
$runner = "$runRoot/target/release/anvl-runner$suffix"
Set-Location -LiteralPath $repo
$files = @(& rg --files crates spec examples/log-analysis) + @('Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml')
if ($LASTEXITCODE -ne 0) { throw 'Input inventory failed' }
$files += 'experiments/log-cli-001/compilation-limits-evidence/plan.md', 'experiments/log-cli-001/compilation-limits-evidence/run.ps1'
$files += 'tools/runner-record.ps1', 'spec/schemas/command-result.schema.json'
$files += 'experiments/log-cli-001/decoder-evidence/plan.md', 'experiments/log-cli-001/decoder-evidence/kernel-costs-20260930.anvl'
$files += 'experiments/log-cli-001/decoder-evidence/record-candidate-type-stop.anvl'
$files += 'experiments/log-cli-001/decoder-evidence/json-green.anvl'
$files += 'experiments/log-cli-001/decoder-evidence/group-linear.anvl', 'experiments/log-cli-001/decoder-evidence/index-helper.anvl'
$files += $AdditionalInputs
$before = [ordered]@{}
foreach ($file in ($files | Sort-Object -Unique)) {
    $before[$file.Replace('\', '/')] = (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant()
}
$binaryLocal = if ($Platform -eq 'windows') { $Binary } else { $Binary.Replace($linuxRepo, $repo) }
$before['binary'] = (Get-FileHash -LiteralPath $binaryLocal -Algorithm SHA256).Hash.ToLowerInvariant()
$before['runner'] = (Get-FileHash -LiteralPath ($runner.Replace($linuxRepo, $repo)) -Algorithm SHA256).Hash.ToLowerInvariant()
$environment = @{}
if ($TemporaryDirectory) {
    if ($Platform -ne 'windows') { throw 'Explicit scratch override is Windows-only; Ubuntu uses its ordinary temporary directory.' }
    $scratch = (Resolve-Path -LiteralPath $TemporaryDirectory).Path
    # The runner intentionally clears inherited environment. Rust otherwise
    # falls back to the Windows system directory, which is not test scratch.
    $environment = @{ TMP = $scratch; TEMP = $scratch }
}
$command = @($Binary)
if ($Test) { $command += @($Test, '--exact') }
if ($Ignored) { $command += '--ignored' }
$command += @('--nocapture', '--test-threads=1')
$arguments = @('--cwd', $runRoot, '--timeout-ms', '60000', '--max-output-bytes', '1048576')
foreach ($key in $environment.Keys) { $arguments += @('--env', "$key=$($environment[$key])") }
$arguments += @('--') + $command
Write-NewRunnerRecord "$PSScriptRoot/$Label-$Platform.inputs.json" ($before | ConvertTo-Json -Depth 5)
if ($Platform -eq 'windows') { $raw = & $runner @arguments } else { $raw = & wsl -d Ubuntu -- $runner @arguments }
$runnerExit = $LASTEXITCODE
$json = $raw -join "`n"
Write-NewRunnerRecord "$PSScriptRoot/$Label-$Platform.envelope.json" $json
$result = Assert-RunnerRecord $json $command $runRoot $environment $runnerExit
foreach ($stream in @('stdout', 'stderr')) {
    Write-NewRunnerRecord "$PSScriptRoot/$Label-$Platform.$stream.log" ([Text.Encoding]::UTF8.GetString([Convert]::FromBase64String($result.$stream.data)))
}
if ($before.binary -cne (Get-FileHash -LiteralPath $binaryLocal -Algorithm SHA256).Hash.ToLowerInvariant() -or
    $before.runner -cne (Get-FileHash -LiteralPath ($runner.Replace($linuxRepo, $repo)) -Algorithm SHA256).Hash.ToLowerInvariant()) {
    throw 'Binary or runner changed during run; do not qualify it.'
}
foreach ($file in $files) {
    if ($before[$file.Replace('\', '/')] -cne (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant()) { throw "Input changed during run: $file" }
}
Get-Content -LiteralPath "$PSScriptRoot/$Label-$Platform.stdout.log"
Get-Content -LiteralPath "$PSScriptRoot/$Label-$Platform.stderr.log"
if ($result.status -ne 'exited' -or $result.stdout.truncated -or $result.stderr.truncated) { throw "Incomplete run: $($result.status)" }
exit $result.exit_code
