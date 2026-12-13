$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'current-accounting.ps1')
$pinned = @('[profile.dev]', 'debug = 0', 'incremental = false')
if (!(Test-M1fPinnedProfile $pinned) -or
    (Test-M1fPinnedProfile ($pinned + 'overflow-checks = false')) -or
    (Test-M1fPinnedProfile ($pinned + '[build]' + 'rustflags = ["-Copt-level=3"]'))) {
    throw 'Only the two explicitly pinned dev settings can be omitted from replay inputs.'
}
$repo = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
# Exercise the reader's real path restriction, then keep synthetic outputs in target.
$fixture = 'test-fixture-' + [guid]::NewGuid().ToString('N')
$testRoot = Join-Path $repo "experiments/process-016/$fixture"
$scratch = Join-Path $repo 'target/m1f-accounting'
New-Item -ItemType Directory -Path $scratch -Force | Out-Null
New-Item -ItemType Directory -Path $testRoot | Out-Null
try {
$relative = [IO.Path]::GetRelativePath($repo, $testRoot).Replace('\', '/')
$canonical = (Get-Content -Raw (Join-Path $PSScriptRoot 'platform-conformance.json') | ConvertFrom-Json).canonical_summary
$platform = [ordered]@{ schema = 'anvl-m1f-platform-check/1'; windows = $canonical; ubuntu_wsl = $canonical; byte_identical = $true }
$currentLines = 0; $currentBytes = 0; $rustTests = 0
foreach ($path in @('semantics/independent/m1f_suite.py', 'semantics/independent/test_m1f_model.py',
    'crates/anvl-ssa/tests/m1f_adapter.rs', 'crates/anvl-ssa/tests/independent_semantics.rs')) {
    $file = Join-Path $repo $path
    $content = Get-Content -LiteralPath $file
    $prefix = if ($path.EndsWith('.py')) { '#' } else { '//' }
    $currentLines += @($content | Where-Object { $_.Trim() -ne '' -and -not $_.Trim().StartsWith($prefix) }).Count
    $currentBytes += (Get-Item -LiteralPath $file).Length
    if ($path.EndsWith('.rs')) { $rustTests += @($content | Where-Object { $_.Trim() -ceq '#[test]' }).Count }
}
$rustSummary = "test result: ok. $rustTests passed; 0 failed; 0 ignored;"
$pythonCommand = if ($IsWindows) { 'python' } else { 'python3' }
$pythonTests = & $pythonCommand -B -c "import sys, unittest; sys.path.insert(0, sys.argv[1]); loader = unittest.TestLoader(); suite = loader.loadTestsFromName('semantics.independent.test_m1f_model'); print(suite.countTestCases()); sys.exit(bool(loader.errors))" $repo
if ($LASTEXITCODE -ne 0) { throw 'Python fixture discovery failed.' }
@($rustSummary, $rustSummary,
    ($platform | ConvertTo-Json -Depth 12 -Compress)) | Set-Content -LiteralPath (Join-Path $testRoot 'stdout.log') -Encoding utf8
@("Ran $pythonTests tests", 'OK', "Ran $pythonTests tests", 'OK') | Set-Content -LiteralPath (Join-Path $testRoot 'stderr.log') -Encoding utf8
$valid = [ordered]@{
    schema = 'anvl-m1f-current-accounting/1'; status = 'replayed'; recorded_on = '2026-09-30';
    historical_lines = 1714; test_and_adapter_lines = $currentLines; source_bytes = $currentBytes; frozen_ceiling = 1800;
    inputs = Get-M1fAccountingInputs $repo;
    replay = [ordered]@{ command = @('pwsh', '-NoProfile', '-File', 'tools/independent-semantics.ps1'); exit_code = 0;
        stdout = "$relative/stdout.log"; stderr = "$relative/stderr.log";
        stdout_sha256 = (Get-FileHash -LiteralPath (Join-Path $testRoot 'stdout.log') -Algorithm SHA256).Hash.ToLowerInvariant();
        stderr_sha256 = (Get-FileHash -LiteralPath (Join-Path $testRoot 'stderr.log') -Algorithm SHA256).Hash.ToLowerInvariant() }
}
$valid.inputs | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath (Join-Path $testRoot 'inputs.json') -Encoding utf8
$valid.replay.unchanged_before_after_inputs = $true
$valid.replay.input_snapshot = "$relative/inputs.json"
$valid.replay.input_snapshot_sha256 = (Get-FileHash -LiteralPath (Join-Path $testRoot 'inputs.json') -Algorithm SHA256).Hash.ToLowerInvariant()
$command = [ordered]@{ command = $valid.replay.command; exit_code = 0; unchanged_inputs = $true;
    input_count = $valid.inputs.Count; inputs_sha256 = $valid.replay.input_snapshot_sha256;
    stdout_sha256 = $valid.replay.stdout_sha256; stderr_sha256 = $valid.replay.stderr_sha256 }
$command | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath (Join-Path $testRoot 'command.json') -Encoding utf8
$valid.replay.command_record = "$relative/command.json"
$valid.replay.command_record_sha256 = (Get-FileHash -LiteralPath (Join-Path $testRoot 'command.json') -Algorithm SHA256).Hash.ToLowerInvariant()
$valid = $valid | ConvertTo-Json -Depth 12 | ConvertFrom-Json
$null = Assert-M1fCurrentAccounting $repo $valid
$passed = 1
function Reject([string]$Name, [scriptblock]$Change, [string]$Reason) {
    $copy = $valid | ConvertTo-Json -Depth 12 | ConvertFrom-Json
    & $Change $copy
    try { $null = Assert-M1fCurrentAccounting $repo $copy }
    catch {
        if ($_.Exception.Message -cne "M1F current accounting: $Reason") { throw }
        Write-Host "PASS reject $Name"
        $script:passed++
        return
    }
    throw "CONTROL SURVIVED: $Name"
}
Reject 'stale input hash' { param($r) $r.inputs.'crates/anvl-ssa/tests/independent_semantics.rs' = '0' * 64 } 'input freshness'
Reject 'missing dependency' { param($r) $r.inputs.PSObject.Properties.Remove('crates/anvl-ssa/src/lib.rs') } 'input inventory'
Reject 'wrong exact total' { param($r) $r.test_and_adapter_lines-- } 'exact accounting'
Reject 'wrong total above historical ceiling' { param($r) $r.test_and_adapter_lines = $currentLines + 1 } 'exact accounting'
Reject 'negative total' { param($r) $r.test_and_adapter_lines = -1 } 'exact accounting'
Reject 'raised ceiling' { param($r) $r.frozen_ceiling = 1801 } 'historical boundary'
Reject 'rewritten historical count' { param($r) $r.historical_lines = 1724 } 'historical boundary'
Reject 'wrong byte count' { param($r) $r.source_bytes++ } 'exact accounting'
Reject 'pending replay' { param($r) $r.status = 'pending' } 'record state'
Reject 'failed replay' { param($r) $r.replay.exit_code = 1 } 'replay command'
Reject 'missing Ubuntu replay' { param($r) $r.replay.command += '-SkipWsl' } 'replay command'
Reject 'tampered log hash' { param($r) $r.replay.stdout_sha256 = '0' * 64 } 'replay log'
Reject 'escaped log path' { param($r) $r.replay.stdout = '../outside.log' } 'replay path'
Reject 'changed-during-run replay' { param($r) $r.replay.unchanged_before_after_inputs = $false } 'replay boundary'
Reject 'refreshed current hashes with old replay snapshot' {
    param($r)
    $old = $r.inputs | ConvertTo-Json -Depth 12 | ConvertFrom-Json
    $old.'crates/anvl-ssa/src/lib.rs' = '0' * 64
    $old | ConvertTo-Json -Depth 12 | Set-Content -LiteralPath (Join-Path $testRoot 'old-inputs.json') -Encoding utf8
    $r.replay.input_snapshot = "$relative/old-inputs.json"
    $r.replay.input_snapshot_sha256 = (Get-FileHash -LiteralPath (Join-Path $testRoot 'old-inputs.json') -Algorithm SHA256).Hash.ToLowerInvariant()
} 'input snapshot'
Reject 'old command after snapshot refresh' {
    param($r)
    $old = $command | ConvertTo-Json -Depth 8 | ConvertFrom-Json
    $old.inputs_sha256 = '0' * 64
    $old | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath (Join-Path $testRoot 'old-command.json') -Encoding utf8
    $r.replay.command_record = "$relative/old-command.json"
    $r.replay.command_record_sha256 = (Get-FileHash -LiteralPath (Join-Path $testRoot 'old-command.json') -Algorithm SHA256).Hash.ToLowerInvariant()
} 'command record'
Reject 'logs from a different command record' {
    param($r)
    $old = $command | ConvertTo-Json -Depth 8 | ConvertFrom-Json
    $old.stdout_sha256 = '0' * 64
    $old | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath (Join-Path $testRoot 'other-command.json') -Encoding utf8
    $r.replay.command_record = "$relative/other-command.json"
    $r.replay.command_record_sha256 = (Get-FileHash -LiteralPath (Join-Path $testRoot 'other-command.json') -Algorithm SHA256).Hash.ToLowerInvariant()
} 'command record'
# Rehashing corrupted results must not hide disagreement or missing tests.
foreach ($control in @('canonical disagreement', 'missing adapter test', 'missing Python test', 'old Python test count')) {
    Reject $control {
        param($r)
        $bad = $platform | ConvertTo-Json -Depth 12 | ConvertFrom-Json
        $firstRustSummary = $rustSummary
        if ($control -ceq 'canonical disagreement') { $bad.ubuntu_wsl.exact_frozen_matches = 327 }
        elseif ($control -ceq 'missing adapter test') { $firstRustSummary = "test result: ok. $($rustTests - 1) passed; 0 failed; 0 ignored;" }
        @($firstRustSummary, $rustSummary,
            ($bad | ConvertTo-Json -Depth 12 -Compress)) | Set-Content -LiteralPath (Join-Path $testRoot 'bad.log') -Encoding utf8
        $r.replay.stdout = "$relative/bad.log"
        $r.replay.stdout_sha256 = (Get-FileHash -LiteralPath (Join-Path $testRoot 'bad.log') -Algorithm SHA256).Hash.ToLowerInvariant()
        $badCommand = $command | ConvertTo-Json -Depth 8 | ConvertFrom-Json
        $badCommand.stdout_sha256 = $r.replay.stdout_sha256
        if ($control -in @('missing Python test', 'old Python test count')) {
            $wrongCount = if ($control -ceq 'missing Python test') { [int]$pythonTests - 1 } else { 14 }
            @("Ran $wrongCount tests", 'OK', "Ran $pythonTests tests", 'OK') | Set-Content -LiteralPath (Join-Path $testRoot 'bad-stderr.log') -Encoding utf8
            $r.replay.stderr = "$relative/bad-stderr.log"
            $r.replay.stderr_sha256 = (Get-FileHash -LiteralPath (Join-Path $testRoot 'bad-stderr.log') -Algorithm SHA256).Hash.ToLowerInvariant()
            $badCommand.stderr_sha256 = $r.replay.stderr_sha256
        }
        $badCommand | ConvertTo-Json -Depth 8 | Set-Content -LiteralPath (Join-Path $testRoot 'bad-command.json') -Encoding utf8
        $r.replay.command_record = "$relative/bad-command.json"
        $r.replay.command_record_sha256 = (Get-FileHash -LiteralPath (Join-Path $testRoot 'bad-command.json') -Algorithm SHA256).Hash.ToLowerInvariant()
    } 'canonical replay'
}
} finally {
    Move-Item -LiteralPath $testRoot -Destination (Join-Path $scratch $fixture)
}
Write-Host "M1F current accounting tests passed: $passed. Synthetic controls retained in target/m1f-accounting/$fixture."

# Load only the measurement reader, not the research/probe campaign.
$ast = [Management.Automation.Language.Parser]::ParseFile((Join-Path $PSScriptRoot 'check.ps1'), [ref]$null, [ref]$null)
$function = $ast.Find({ param($a) $a -is [Management.Automation.Language.FunctionDefinitionAst] -and $a.Name -ceq 'Assert-M1fCurrentMeasurements' }, $true)
if ($null -eq $function) { throw 'Current measurement reader is missing.' }
. ([scriptblock]::Create($function.Extent.Text))
$sources = [ordered]@{}
foreach ($path in @('semantics/independent/m1f_model.py', 'semantics/independent/m1f_certificate.py',
    'semantics/independent/m1f_suite.py', 'semantics/independent/test_m1f_model.py',
    'experiments/independent-semantics-001/measure-current.py',
    'experiments/independent-semantics-001/production-corpus.json', 'experiments/independent-semantics-001/adapter-smoke.json')) {
    $sources[$path] = (Get-FileHash -LiteralPath (Join-Path $repo $path) -Algorithm SHA256).Hash.ToLowerInvariant()
}
# Synthetic values test the reader only; they are not measured performance evidence.
$sample = @{ run=1; seconds=0.5; peak_working_set_mib=30; exit_code=0; tests=[int]$pythonTests;
    baseline_seconds_per_case=0.00006; check_seconds_per_case=0.000008 }
$measurement = @{ schema='anvl-m1f-current-measurements/1'; hosts=@() }
foreach ($hostName in @('windows', 'ubuntu_wsl')) {
    $measurement.hosts += @{ host=$hostName; measured_on='2026-10-10'; sources=$sources;
        samples=@(1..5|ForEach-Object { $copy=$sample.Clone(); $copy.run=$_; $copy }) }
}
$measurement = $measurement|ConvertTo-Json -Depth 12|ConvertFrom-Json
$budgets = (Get-Content -Raw (Join-Path $PSScriptRoot 'production-measurements.json')|ConvertFrom-Json).budgets
$certificateBudgets = (Get-Content -Raw (Join-Path $PSScriptRoot 'certificate-results.json')|ConvertFrom-Json).k04
$null = Assert-M1fCurrentMeasurements $repo $measurement $budgets $certificateBudgets
$checks = 1
foreach ($control in @('stale source', 'missing source', 'missing host', 'duplicate host', 'missing sample',
    'duplicate run', 'failed suite', 'missing test', 'negative time', 'zero memory', 'slow suite', 'large suite', 'slow checker')) {
    $bad = $measurement|ConvertTo-Json -Depth 12|ConvertFrom-Json
    switch ($control) {
        'stale source' { $bad.hosts[0].sources.'semantics/independent/m1f_model.py' = '0'*64 }
        'missing source' { $bad.hosts[0].sources.PSObject.Properties.Remove('semantics/independent/m1f_suite.py') }
        'missing host' { $bad.hosts = @($bad.hosts[0]) }
        'duplicate host' { $bad.hosts[1].host = 'windows' }
        'missing sample' { $bad.hosts[0].samples = @($bad.hosts[0].samples[0..3]) }
        'duplicate run' { $bad.hosts[0].samples[4].run = 1 }
        'failed suite' { $bad.hosts[0].samples[0].exit_code = 1 }
        'missing test' { $bad.hosts[0].samples[0].tests-- }
        'negative time' { $bad.hosts[0].samples[0].seconds = -1 }
        'zero memory' { $bad.hosts[0].samples[0].peak_working_set_mib = 0 }
        'slow suite' { $bad.hosts[0].samples[0].seconds = 11 }
        'large suite' { $bad.hosts[0].samples[0].peak_working_set_mib = 257 }
        'slow checker' { $bad.hosts[0].samples[0].check_seconds_per_case = 1 }
    }
    try { $null = Assert-M1fCurrentMeasurements $repo $bad $budgets $certificateBudgets }
    catch { $checks++; Write-Host "PASS reject measurement $control"; continue }
    throw "MEASUREMENT CONTROL SURVIVED: $control"
}
Write-Host "M1F current measurement reader controls passed: $checks (synthetic, not timing evidence)."
