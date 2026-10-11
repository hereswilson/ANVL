param(
    [Parameter(Mandatory)][ValidateSet('windows', 'ubuntu')][string]$Platform,
    [Parameter(Mandatory)][string]$Binary,
    [Parameter(Mandatory)][string]$Label,
    [string]$Test = '',
    [switch]$Ignored
)
$ErrorActionPreference = 'Stop'
$repo = (Resolve-Path (Join-Path $PSScriptRoot '../../..')).Path
$linuxRepo = '/mnt/c/Users/Wilson/dev/repos/AILang'
$runRoot = if ($Platform -eq 'windows') { $repo } else { $linuxRepo }
$suffix = if ($Platform -eq 'windows') { '.exe' } else { '' }
$runner = "$runRoot/target/release/anvl-runner$suffix"
Set-Location -LiteralPath $repo
$files = @(& rg --files crates spec examples/log-analysis) + @('Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml')
if ($LASTEXITCODE -ne 0) { throw 'Input inventory failed' }
$files += 'experiments/log-cli-001/compilation-limits-evidence/plan.md', 'experiments/log-cli-001/compilation-limits-evidence/run.ps1'
$files += 'experiments/log-cli-001/decoder-evidence/plan.md', 'experiments/log-cli-001/decoder-evidence/kernel-costs-20260930.anvl'
$files += 'experiments/log-cli-001/decoder-evidence/record-candidate-type-stop.anvl'
$files += 'experiments/log-cli-001/decoder-evidence/json-green.anvl'
$before = [ordered]@{}
foreach ($file in ($files | Sort-Object -Unique)) {
    $before[$file.Replace('\', '/')] = (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant()
}
$binaryLocal = if ($Platform -eq 'windows') { $Binary } else { $Binary.Replace($linuxRepo, $repo) }
$before['binary'] = (Get-FileHash -LiteralPath $binaryLocal -Algorithm SHA256).Hash.ToLowerInvariant()
$before['runner'] = (Get-FileHash -LiteralPath ($runner.Replace($linuxRepo, $repo)) -Algorithm SHA256).Hash.ToLowerInvariant()
$before | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath "$PSScriptRoot/$Label-$Platform.inputs.json"
$arguments = @('--cwd', $runRoot, '--timeout-ms', '60000', '--max-output-bytes', '1048576', '--', $Binary)
if ($Test) { $arguments += @($Test, '--exact') }
if ($Ignored) { $arguments += '--ignored' }
$arguments += @('--nocapture', '--test-threads=1')
if ($Platform -eq 'windows') { $raw = & $runner @arguments } else { $raw = & wsl -d Ubuntu -- $runner @arguments }
$raw | Set-Content -LiteralPath "$PSScriptRoot/$Label-$Platform.envelope.json"
$result = ($raw -join "`n") | ConvertFrom-Json
foreach ($stream in @('stdout', 'stderr')) {
    [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String($result.$stream.data)) |
        Set-Content -LiteralPath "$PSScriptRoot/$Label-$Platform.$stream.log"
}
foreach ($file in $files) {
    if ($before[$file.Replace('\', '/')] -cne (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant()) { throw "Input changed during run: $file" }
}
Get-Content -LiteralPath "$PSScriptRoot/$Label-$Platform.stdout.log"
Get-Content -LiteralPath "$PSScriptRoot/$Label-$Platform.stderr.log"
if ($result.status -ne 'exited' -or $result.stdout.truncated -or $result.stderr.truncated) { throw "Incomplete run: $($result.status)" }
exit $result.exit_code
