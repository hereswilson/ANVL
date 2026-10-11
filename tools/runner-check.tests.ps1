$ErrorActionPreference = 'Stop'
$cargoPath = (Get-Command cargo -CommandType Application -ErrorAction Stop).Source
$original = Get-Item Env:ANVL_INHERITED_SENTINEL -ErrorAction SilentlyContinue
function cargo {
    if ($failCargo) { throw 'injected cargo failure' }
    & $cargoPath @args
    $global:LASTEXITCODE = $LASTEXITCODE
}
try {
    foreach ($prior in @($null, '', 'caller-owned')) {
        foreach ($fail in @($false, $true)) {
            # One real success; injected failure covers all three restore states
            # without repeating the existing five-command integration suite.
            if (-not $fail -and $prior -cne 'caller-owned') { continue }
            if ($null -eq $prior) { Remove-Item Env:ANVL_INHERITED_SENTINEL -ErrorAction SilentlyContinue }
            else { $env:ANVL_INHERITED_SENTINEL = $prior }
            $failCargo = $fail
            $caught = $false
            try { & "$PSScriptRoot/runner-check.ps1" } catch {
                if (-not $fail -or $_.Exception.Message -cne 'injected cargo failure') { throw }
                $caught = $true
            }
            if ($caught -ne $fail -or
                [Environment]::GetEnvironmentVariable('ANVL_INHERITED_SENTINEL', 'Process') -cne $prior) {
                throw "Runner check failed to restore caller environment (injected failure: $fail; expected '$prior'; actual '$([Environment]::GetEnvironmentVariable('ANVL_INHERITED_SENTINEL', 'Process'))'; caught $caught)."
            }
        }
    }
} finally {
    if ($null -eq $original) { Remove-Item Env:ANVL_INHERITED_SENTINEL -ErrorAction SilentlyContinue }
    else { $env:ANVL_INHERITED_SENTINEL = $original.Value }
}
Write-Host 'Runner-check caller environment preserved on success and failure.'

. "$PSScriptRoot/runner-record.ps1"
# Verify binding also against a real runner, not only the literal fault corpus.
$repo = Split-Path -Parent $PSScriptRoot
$pwshPath = (Get-Command pwsh -ErrorAction Stop).Source
$command = @($pwshPath, '-NoProfile', '-Command', '[Console]::Out.Write("ok")')
$options = @('--cwd', $repo, '--timeout-ms', '60000', '--max-output-bytes', '1048576', '--') + $command
$raw = @(& $cargoPath run --quiet --offline --package anvl-runner -- @options)
$real = Assert-RunnerRecord ($raw -join "`n") $command $repo @{} $LASTEXITCODE
if ($real.stdout.data -cne 'b2s=' -or $real.stdout.captured_byte_count -ne 2 -or $real.stderr.captured_byte_count -ne 0) {
    throw 'Real runner record changed expected bytes.'
}
function Must-Reject([scriptblock]$Action, [string]$ExpectedMessage = '') {
    $rejected = $false
    try { & $Action | Out-Null } catch {
        if ($ExpectedMessage -and -not $_.Exception.Message.Contains($ExpectedMessage)) { throw }
        $rejected = $true
    }
    if (-not $rejected) { throw 'Expected record rejection.' }
}
$temporary = Join-Path ([IO.Path]::GetTempPath()) ('anvl-record-test-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $temporary | Out-Null
$temporary = (Resolve-Path -LiteralPath $temporary).Path
try {
    $record = Join-Path $temporary 'record.json'
    Write-NewRunnerRecord $record 'sentinel'
    Must-Reject { Write-NewRunnerRecord $record 'clobber' }
    if ([IO.File]::ReadAllText($record) -cne 'sentinel') { throw 'Existing record overwritten.' }
    foreach ($target in @($record, (Join-Path $temporary 'missing'))) {
        $link = Join-Path $temporary ('link-' + [guid]::NewGuid().ToString('N'))
        New-Item -ItemType SymbolicLink -Path $link -Value $target | Out-Null
        Must-Reject { Write-NewRunnerRecord $link 'clobber' }
        if ((Get-Item -LiteralPath $link -Force).LinkTarget -cne $target -or
            [IO.File]::ReadAllText($record) -cne 'sentinel' -or [IO.File]::Exists((Join-Path $temporary 'missing'))) {
            throw 'Record publication followed or replaced a symbolic link.'
        }
    }
    if (@(Get-ChildItem -LiteralPath $temporary -Filter '.runner-*' -Force).Count) { throw 'Staged publication leaked.' }

    # Literal independent envelope, then one-field faults. No real measurements.
    $command = @('/test/tool', '--gate')
    $literal = '{"schema":"anvl-command-result/0.4.1","runner_version":"0.0.0","argv":["/test/tool","--gate"],"cwd":"/test","environment":{},"timeout_ms":60000,"max_output_bytes":1048576,"status":"exited","exit_code":0,"error":null,"stdout":{"encoding":"base64","data":"b2s=","captured_byte_count":2,"truncated":false},"stderr":{"encoding":"base64","data":"","captured_byte_count":0,"truncated":false}}'
    $null = Assert-RunnerRecord $literal $command '/test' @{} 0
    foreach ($fault in @(
        { param($r) $r.runner_version = 'other' }, { param($r) $r.schema = 'other' },
        { param($r) $r.argv[1] = '--wrong' }, { param($r) $r.cwd = '/other' },
        { param($r) $r.environment['LEAK'] = 'bad' }, { param($r) $r.timeout_ms = 1 },
        { param($r) $r.max_output_bytes = 1 }, { param($r) $r.stdout.captured_byte_count = 1 },
        { param($r) $r.stdout.data = 'b2t=' }, { param($r) $r.stdout.truncated = $true },
        { param($r) $r.stderr.truncated = $true }, { param($r) $r.exit_code = 7 },
        { param($r) $r.error = 'capture incomplete' }, { param($r) $r.status = 'timed_out' }
    )) {
        $value = $literal | ConvertFrom-Json -AsHashtable
        & $fault $value
        Must-Reject { Assert-RunnerRecord ($value | ConvertTo-Json -Depth 10 -Compress) $command '/test' @{} 0 }
    }
    $timeout = $literal | ConvertFrom-Json -AsHashtable
    $timeout.status = 'timed_out'; $timeout.exit_code = $null
    $null = Assert-RunnerRecord ($timeout | ConvertTo-Json -Depth 10) $command '/test' @{} 124
    $timeout.error = 'capture incomplete'
    Must-Reject { Assert-RunnerRecord ($timeout | ConvertTo-Json -Depth 10) $command '/test' @{} 124 }

    # Invoke the actual current wrappers from an isolated miniature directory.
    $root = Split-Path -Parent $PSScriptRoot
    $base = Join-Path $temporary 'experiments/log-cli-001'
    $compilation = Join-Path $base 'compilation-limits-evidence'
    New-Item -ItemType Directory -Path $compilation, (Join-Path $temporary 'tools') | Out-Null
    [IO.File]::Copy("$PSScriptRoot/runner-record.ps1", "$temporary/tools/runner-record.ps1")
    [IO.File]::Copy("$root/experiments/log-cli-001/compilation-limits-evidence/run.ps1", "$compilation/run.ps1")
    [IO.File]::Copy("$root/experiments/log-cli-001/run-metadata-measurements.ps1", "$base/run-metadata-measurements.ps1")
    Must-Reject { & "$compilation/run.ps1" -Platform windows -Binary '/unused' -Label '../escape' } 'Label'
    Must-Reject { & "$base/run-metadata-measurements.ps1" -Platform windows -RuntimeTest '/unused' -EvidenceName '../escape' } 'EvidenceName'
    foreach ($ending in @('inputs.json', 'envelope.json', 'stdout.log', 'stderr.log')) {
        $path = "$compilation/fresh-windows.$ending"
        [IO.File]::WriteAllText($path, 'sentinel')
        Must-Reject { & "$compilation/run.ps1" -Platform windows -Binary '/unused' -Label fresh } 'Measurement output already exists'
        if ([IO.File]::ReadAllText($path) -cne 'sentinel') { throw 'Wrapper overwrote a record.' }
        Remove-Item -LiteralPath $path
    }
    $series = Join-Path $base 'fresh'
    New-Item -ItemType Directory -Path $series | Out-Null
    foreach ($name in @('allocation', 'reads', 'metadata', 'utf8', 'full-32-reference', 'full-32-ssa', 'full-64-reference', 'full-64-ssa')) {
        foreach ($ending in @('envelope.json', 'csv', 'stderr.log')) {
            $path = "$series/$name-windows.$ending"
            [IO.File]::WriteAllText($path, 'sentinel')
            Must-Reject { & "$base/run-metadata-measurements.ps1" -Platform windows -RuntimeTest '/unused' -EvidenceName fresh } 'Measurement output already exists'
            if ([IO.File]::ReadAllText($path) -cne 'sentinel') { throw 'Series wrapper overwrote a record.' }
            Remove-Item -LiteralPath $path
        }
    }
    [IO.File]::WriteAllText("$series/receipt-windows.json", 'sentinel')
    Must-Reject { & "$base/run-metadata-measurements.ps1" -Platform windows -RuntimeTest '/unused' -EvidenceName fresh } 'Measurement receipt already exists'
    if ([IO.File]::ReadAllText("$series/receipt-windows.json") -cne 'sentinel') { throw 'Receipt overwritten.' }
} finally {
    Set-Location -LiteralPath (Split-Path -Parent $PSScriptRoot)
    # Only this freshly created, explicitly named test directory is removed.
    if (-not $temporary.StartsWith([IO.Path]::GetTempPath(), [StringComparison]::OrdinalIgnoreCase) -or
        (Split-Path -Leaf $temporary) -notlike 'anvl-record-test-*') { throw 'Unsafe temporary cleanup target.' }
    Remove-Item -LiteralPath $temporary -Recurse -Force
}
Write-Host 'Runner record publication, binding faults and all wrapper output paths verified.'
exit 0
