$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
Push-Location $root
try {
    # Global allocation counters require an isolated optimized test process.
    & cargo test --release --locked --offline -p anvl-elaborate --test reference_inout_return --test reference_call_snapshots -- --ignored --nocapture --test-threads=1
    if ($LASTEXITCODE -ne 0) { throw 'Inout/shared-metadata allocation gate failed.' }
    $python = if ($IsWindows) { 'python' } else { 'python3' }
    & $python -B experiments/log-cli-001/test_index_budget.py
    if ($LASTEXITCODE -ne 0) { throw 'Allocation checker tests failed.' }
    & $python -B experiments/log-cli-001/test_read_budget.py
    if ($LASTEXITCODE -ne 0) { throw 'Read allocation checker tests failed.' }
    & $python -B experiments/log-cli-001/test_metadata_reuse.py
    if ($LASTEXITCODE -ne 0) { throw 'Metadata reuse checker tests failed.' }
    & cargo build --release --locked -p anvl-elaborate --example measure_index_writes --example measure_index_reads
    if ($LASTEXITCODE -ne 0) { throw 'Allocation benchmark build failed.' }
    $metadata = & cargo metadata --no-deps --format-version 1 --locked
    if ($LASTEXITCODE -ne 0) { throw 'Cargo metadata failed.' }
    $target = ($metadata | ConvertFrom-Json).target_directory
    $binary = Join-Path $target "release/examples/measure_index_writes$(if ($IsWindows) { '.exe' })"
    $candidate = Join-Path $target 'index-live.csv'
    & $binary | Set-Content -LiteralPath $candidate -Encoding utf8
    if ($LASTEXITCODE -ne 0) { throw 'Allocation benchmark failed.' }
    $platform = if ($IsWindows) { 'windows' } elseif ($IsLinux) { 'ubuntu' } else { throw 'No qualified allocation baseline for this OS.' }
    & $python -B experiments/log-cli-001/check_index_budget.py "experiments/log-cli-001/index-compact-$platform.csv" $candidate --regression
    if ($LASTEXITCODE -ne 0) { throw 'Live allocation budget failed; investigate before changing baselines.' }
    $readBinary = Join-Path $target "release/examples/measure_index_reads$(if ($IsWindows) { '.exe' })"
    $readCandidate = Join-Path $target 'index-read-live.csv'
    & $readBinary --gate | Set-Content -LiteralPath $readCandidate -Encoding utf8
    if ($LASTEXITCODE -ne 0) { throw 'Read allocation benchmark failed.' }
    & $python -B experiments/log-cli-001/check_read_budget.py "experiments/log-cli-001/read-optimization-evidence/baseline-$platform.log" $readCandidate |
        Set-Content -LiteralPath (Join-Path $target 'index-read-comparison.json') -Encoding utf8
    if ($LASTEXITCODE -ne 0) { throw 'Read allocation or accounting regression; investigate before changing baselines.' }
    & $python -B experiments/log-cli-001/check_metadata_reuse.py "experiments/log-cli-001/metadata-evidence/allocation-$platform.csv" $readCandidate |
        Set-Content -LiteralPath (Join-Path $target 'metadata-reuse-comparison.json') -Encoding utf8
    if ($LASTEXITCODE -ne 0) { throw 'Metadata reuse allocation/peak/accounting regression; investigate before changing baselines.' }
    Write-Output 'Read allocation gate passed: complete matrix, <=10% growth, large-read ceiling and unchanged logical accounting.'
} finally { Pop-Location }
