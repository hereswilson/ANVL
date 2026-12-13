# Dated successor validation; historical campaigns are never rewritten here.
function Test-M1fPinnedProfile([string[]]$Lines) {
    # Only these literal settings are already forced by the replay on both hosts.
    # Keep any other Cargo configuration in the input inventory.
    $content = @($Lines | ForEach-Object { $_.Trim() } | Where-Object { $_ -and !$_.StartsWith('#') })
    return $content.Count -eq 3 -and $content[0] -ceq '[profile.dev]' -and
        $content[1] -cmatch '^debug\s*=\s*0$' -and $content[2] -cmatch '^incremental\s*=\s*false$'
}

function Get-M1fAccountingInputs([string]$RepoRoot) {
    $roots = @('anvl-ssa', 'anvl-runtime', 'anvl-semantic', 'anvl-type',
        'anvl-diagnostic', 'anvl-spec', 'anvl-resolve', 'anvl-syntax') |
        ForEach-Object { "crates/$_" }
    Push-Location -LiteralPath $RepoRoot
    try {
        $paths = @(Get-ChildItem -LiteralPath (@($roots) + @('spec', 'semantics/independent', 'experiments/independent-semantics-001')) -Recurse -File |
            ForEach-Object { [IO.Path]::GetRelativePath($RepoRoot, $_.FullName).Replace('\', '/') })
        $paths += @('Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml', 'tools/independent-semantics.ps1')
        if (Test-Path -LiteralPath '.cargo') {
            $paths += @(Get-ChildItem -LiteralPath '.cargo' -Recurse -File -Force |
                ForEach-Object { [IO.Path]::GetRelativePath($RepoRoot, $_.FullName).Replace('\', '/') })
        }
        $inputs = [ordered]@{}
        foreach ($path in ($paths | Sort-Object -Unique)) {
            $path = $path.Replace('\', '/')
            if ($path -eq 'experiments/independent-semantics-001/current-accounting.json') { continue }
            # Replay redirects Python's bytecode lookup to a fresh, unwritten cache.
            if ($path -cmatch '/__pycache__/[^/]+\.pyc$') { continue }
            if ($path -ceq '.cargo/config.toml' -and (Test-M1fPinnedProfile (Get-Content -LiteralPath $path))) { continue }
            $inputs[$path] = (Get-FileHash -Algorithm SHA256 -LiteralPath $path).Hash.ToLowerInvariant()
        }
        return $inputs
    } finally { Pop-Location }
}

function Assert-M1fCurrentAccounting([string]$RepoRoot, $Record) {
    if ($Record.schema -cne 'anvl-m1f-current-accounting/1' -or $Record.status -cne 'replayed' -or
        $Record.recorded_on -notmatch '^\d{4}-\d{2}-\d{2}$') {
        throw 'M1F current accounting: record state'
    }
    $dossier = Join-Path $RepoRoot 'experiments/independent-semantics-001'
    $tdd = Get-Content -Raw (Join-Path $dossier 'production-tdd.json') | ConvertFrom-Json
    $measurements = Get-Content -Raw (Join-Path $dossier 'production-measurements.json') | ConvertFrom-Json
    $protocol = Get-Content -Raw (Join-Path $dossier 'research-protocol.json') | ConvertFrom-Json
    if ($Record.historical_lines -ne $tdd.test_and_adapter_nonblank_noncomment_lines -or
        $Record.historical_lines -ne $measurements.implementation.test_and_adapter.nonblank_noncomment_lines -or
        $Record.frozen_ceiling -ne 1800 -or $Record.frozen_ceiling -ne $tdd.frozen_test_and_adapter_line_budget -or
        $Record.frozen_ceiling -ne $measurements.budgets.test_and_adapter_nonblank_noncomment_lines -or
        $Record.frozen_ceiling -ne $protocol.budgets.production_test_and_adapter_nonblank_noncomment_lines) {
        throw 'M1F current accounting: historical boundary'
    }
    # The owner removed the current test-size cap; the frozen ceiling is historical only.
    # ponytail: these Rust fixtures have unconditional #[test] declarations; use Cargo discovery if that changes.
    $lines = 0; $bytes = 0; $rustTests = 0
    foreach ($path in @('semantics/independent/m1f_suite.py', 'semantics/independent/test_m1f_model.py',
        'crates/anvl-ssa/tests/m1f_adapter.rs', 'crates/anvl-ssa/tests/independent_semantics.rs')) {
        $file = Join-Path $RepoRoot $path
        $prefix = if ($path.EndsWith('.py')) { '#' } else { '//' }
        $content = Get-Content -LiteralPath $file
        $lines += @($content | Where-Object { $_.Trim() -ne '' -and -not $_.Trim().StartsWith($prefix) }).Count
        $bytes += (Get-Item -LiteralPath $file).Length
        if ($path.EndsWith('.rs')) { $rustTests += @($content | Where-Object { $_.Trim() -ceq '#[test]' }).Count }
    }
    if ($Record.test_and_adapter_lines -ne $lines -or $Record.source_bytes -ne $bytes) {
        throw 'M1F current accounting: exact accounting'
    }
    $inputs = Get-M1fAccountingInputs $RepoRoot
    if ((@($Record.inputs.PSObject.Properties.Name | Sort-Object) -join '|') -cne
        (@($inputs.Keys | Sort-Object) -join '|')) { throw 'M1F current accounting: input inventory' }
    foreach ($path in $inputs.Keys) {
        if ($Record.inputs.$path -cne $inputs[$path]) { throw 'M1F current accounting: input freshness' }
    }
    if ($Record.replay.exit_code -ne 0 -or ($Record.replay.command -join '|') -cne
        'pwsh|-NoProfile|-File|tools/independent-semantics.ps1') { throw 'M1F current accounting: replay command' }
    if ($Record.replay.unchanged_before_after_inputs -ne $true) { throw 'M1F current accounting: replay boundary' }
    $logs = @{}
    foreach ($stream in @('stdout', 'stderr', 'input_snapshot', 'command_record')) {
        $path = [string]$Record.replay.$stream
        if ([IO.Path]::IsPathRooted($path) -or $path.Contains('\') -or $path.Contains(':') -or
            $path -notlike 'experiments/process-016/*' -or ($path -split '/') -contains '..') {
            throw 'M1F current accounting: replay path'
        }
        $file = Join-Path $RepoRoot $path
        if (-not (Test-Path -LiteralPath $file -PathType Leaf) -or
            (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant() -cne $Record.replay.($stream + '_sha256')) {
            throw 'M1F current accounting: replay log'
        }
        $logs[$stream] = Get-Content -Raw -LiteralPath $file
    }
    $snapshot = $logs.input_snapshot | ConvertFrom-Json
    if ((@($snapshot.PSObject.Properties.Name | Sort-Object) -join '|') -cne
        (@($inputs.Keys | Sort-Object) -join '|')) { throw 'M1F current accounting: input snapshot' }
    foreach ($path in $inputs.Keys) {
        if ($snapshot.$path -cne $inputs[$path]) { throw 'M1F current accounting: input snapshot' }
    }
    $command = $logs.command_record | ConvertFrom-Json
    if ($command.exit_code -ne 0 -or $command.unchanged_inputs -ne $true -or
        $command.input_count -ne $inputs.Count -or $command.inputs_sha256 -cne $Record.replay.input_snapshot_sha256 -or
        $command.stdout_sha256 -cne $Record.replay.stdout_sha256 -or $command.stderr_sha256 -cne $Record.replay.stderr_sha256 -or
        ($command.command -join '|') -cne ($Record.replay.command -join '|')) {
        throw 'M1F current accounting: command record'
    }
    $summaries = @($logs.stdout -split '\r?\n' | Where-Object { $_.StartsWith('{"schema":"anvl-m1f-platform-check/1",') })
    $pythonCommand = if ($IsWindows) { 'python' } else { 'python3' }
    $pythonTests = & $pythonCommand -B -c "import sys, unittest; sys.path.insert(0, sys.argv[1]); loader = unittest.TestLoader(); suite = loader.loadTestsFromName('semantics.independent.test_m1f_model'); print(suite.countTestCases()); sys.exit(bool(loader.errors))" $RepoRoot
    if ($LASTEXITCODE -ne 0 -or @($pythonTests).Count -ne 1 -or $pythonTests -cnotmatch '^[1-9][0-9]*$') {
        throw 'M1F current accounting: test discovery'
    }
    if ($summaries.Count -ne 1 -or $rustTests -lt 3 -or
        [regex]::Matches($logs.stdout, "test result: ok\. $rustTests passed; 0 failed; 0 ignored;").Count -ne 2 -or
        [regex]::Matches($logs.stderr, "(?m)^Ran $pythonTests tests(?: in [0-9.]+s)?\r?$" ).Count -ne 2) {
        throw 'M1F current accounting: canonical replay'
    }
    $actual = $summaries[0] | ConvertFrom-Json
    $expected = (Get-Content -Raw (Join-Path $dossier 'platform-conformance.json') | ConvertFrom-Json).canonical_summary
    if ($actual.byte_identical -ne $true -or
        ($actual.windows | ConvertTo-Json -Depth 8 -Compress) -cne ($actual.ubuntu_wsl | ConvertTo-Json -Depth 8 -Compress)) {
        throw 'M1F current accounting: canonical replay'
    }
    # The frozen summary has one nested object. Compare fields, not JSON key order.
    foreach ($pair in @(@($actual.windows, $expected), @($actual.windows.generated, $expected.generated))) {
        if ((@($pair[0].PSObject.Properties.Name | Sort-Object) -join '|') -cne
            (@($pair[1].PSObject.Properties.Name | Sort-Object) -join '|')) { throw 'M1F current accounting: canonical replay' }
        foreach ($property in $pair[1].PSObject.Properties) {
            if ($property.Name -ne 'generated' -and $pair[0].($property.Name) -cne $property.Value) {
                throw 'M1F current accounting: canonical replay'
            }
        }
    }
    return $Record
}
