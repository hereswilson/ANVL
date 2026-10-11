param(
    [Parameter(Mandatory)][ValidateSet('windows', 'ubuntu')][string]$Platform,
    [Parameter(Mandatory)][string]$RuntimeTest
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$evidence = Join-Path $PSScriptRoot 'metadata-evidence'
$linuxRoot = '/mnt/c/Users/Wilson/dev/repos/AILang'
# Binaries are built separately; build time is never a runtime measurement.
$runner = if ($Platform -eq 'windows') { Join-Path $root 'target/release/anvl-runner.exe' } else { "$linuxRoot/target/release/anvl-runner" }
$exampleRoot = if ($Platform -eq 'windows') { Join-Path $root 'target/release/examples' } else { "$linuxRoot/target/release/examples" }
$suffix = if ($Platform -eq 'windows') { '.exe' } else { '' }
$runRoot = if ($Platform -eq 'windows') { $root } else { $linuxRoot }
Set-Location -LiteralPath $root
New-Item -ItemType Directory -Force -Path $evidence | Out-Null

function Inputs {
    $files = @(& rg --files crates spec examples/log-analysis) + @('Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml', 'experiments/log-cli-001/run-metadata-measurements.ps1', 'experiments/log-cli-001/plan.md')
    if ($LASTEXITCODE -ne 0) { throw 'Input inventory failed' }
    $map = [ordered]@{}
    foreach ($file in ($files | Sort-Object -Unique)) { $map[$file.Replace('\','/')] = (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant() }
    foreach ($binary in @($runner, "$exampleRoot/measure_index_reads$suffix", "$exampleRoot/measure_alpha$suffix", $RuntimeTest)) {
        $local = if ($Platform -eq 'ubuntu') { $binary.Replace($linuxRoot, $root) } else { $binary }
        $map["binary:$binary"] = (Get-FileHash -LiteralPath $local -Algorithm SHA256).Hash.ToLowerInvariant()
    }
    return $map
}

$before = Inputs
$runs = [Collections.Generic.List[object]]::new()
function Measure-Command([string]$Name, [string[]]$Command) {
    $options = @('--cwd', $runRoot, '--timeout-ms', '60000', '--max-output-bytes', '1048576', '--') + $Command
    if ($Platform -eq 'windows') { $raw = & $runner @options } else { $raw = & wsl -d Ubuntu -- $runner @options }
    $runnerExit = $LASTEXITCODE
    $raw | Set-Content -LiteralPath (Join-Path $evidence "$Name-$Platform.envelope.json") -Encoding utf8
    $result = ($raw -join "`n") | ConvertFrom-Json
    $stdout = [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String($result.stdout.data))
    $stderr = [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String($result.stderr.data))
    $stdout | Set-Content -LiteralPath (Join-Path $evidence "$Name-$Platform.csv") -Encoding utf8
    $stderr | Set-Content -LiteralPath (Join-Path $evidence "$Name-$Platform.stderr.log") -Encoding utf8
    $runs.Add([ordered]@{ name = $Name; status = $result.status; child_exit = $result.exit_code; runner_exit = $runnerExit; command = $Command })
    Write-Output "$Platform $Name : $($result.status), exit $($result.exit_code)"
    if ($result.status -ne 'timed_out' -and ($result.status -ne 'exited' -or $result.exit_code -ne 0)) { throw "Measurement failed: $Name; retain logs" }
}

Measure-Command 'allocation' @("$exampleRoot/measure_index_reads$suffix", '--gate')
Measure-Command 'reads' @("$exampleRoot/measure_alpha$suffix", 'reads')
Measure-Command 'metadata' @($RuntimeTest, 'metadata_probe::metadata_traversal_probe', '--exact', '--ignored', '--nocapture', '--test-threads=1')
Measure-Command 'utf8' @("$exampleRoot/measure_alpha$suffix", 'utf8')
foreach ($width in @('32', '64')) {
    foreach ($engine in @('reference', 'ssa')) {
        Measure-Command "full-$width-$engine" @("$exampleRoot/measure_alpha$suffix", 'full', $width, $engine)
    }
}
$after = Inputs
if (($before | ConvertTo-Json -Compress) -cne ($after | ConvertTo-Json -Compress)) { throw 'Inputs changed during measurement; do not qualify this run' }
$binaries = [ordered]@{}
foreach ($binary in @($runner, "$exampleRoot/measure_index_reads$suffix", "$exampleRoot/measure_alpha$suffix", $RuntimeTest)) {
    $local = if ($Platform -eq 'ubuntu') { $binary.Replace($linuxRoot, $root) } else { $binary }
    $binaries[$binary] = (Get-FileHash -LiteralPath $local -Algorithm SHA256).Hash.ToLowerInvariant()
}
[ordered]@{ platform = $Platform; recorded_at = [DateTimeOffset]::Now.ToString('o'); timeout_ms = 60000; max_output_bytes = 1048576; unchanged_inputs = $true; inputs = $before; binaries = $binaries; runs = $runs } |
    ConvertTo-Json -Depth 20 | Set-Content -LiteralPath (Join-Path $evidence "receipt-$Platform.json") -Encoding utf8
