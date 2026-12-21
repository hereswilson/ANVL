param(
    [Parameter(Mandatory)][string]$Worker,
    [Parameter(Mandatory)][string]$EvidenceDirectory,
    [string[]]$Only = @(),
    [string]$SupervisorPath = "$PSScriptRoot/windows-supervisor.cs"
)
$ErrorActionPreference = 'Stop'
if (-not $IsWindows) { throw 'Windows-only worker check' }
if (Test-Path -LiteralPath $EvidenceDirectory) { throw 'Refuse overwriting evidence' }
$evidence = [IO.Directory]::CreateDirectory([IO.Path]::GetFullPath($EvidenceDirectory)).FullName
$workerPath = (Resolve-Path -LiteralPath $Worker).Path
$supervisor = (Resolve-Path -LiteralPath $SupervisorPath).Path
$repo = (Resolve-Path -LiteralPath "$PSScriptRoot/../../..").Path
$bindings = [ordered]@{}
$files = @($workerPath, $PSCommandPath, $supervisor, "$PSScriptRoot/windows-worker-batch.json",
    "$PSScriptRoot/owner-approval-query-and-profiling.json", "$repo/Cargo.lock", "$repo/Cargo.toml", "$repo/rust-toolchain.toml")
$files += @(rg --files "$repo/crates" "$repo/spec" "$repo/examples/log-analysis" | Where-Object { $_ -match '\.(rs|toml|json|anvl|ebnf|sha256)$' })
$index = 0
foreach ($file in ($files | Sort-Object -Unique)) {
    $path = (Resolve-Path -LiteralPath $file).Path
    $archive = "$index-$([IO.Path]::GetFileName($path))"
    Copy-Item -LiteralPath $path -Destination (Join-Path $evidence $archive)
    $bindings[$path] = @{ sha256 = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant(); archive = $archive }
    $index++
}
$assembly = Join-Path $evidence 'supervisor.dll'
Add-Type -Path $supervisor -OutputAssembly $assembly
Add-Type -Path $assembly
$cases = [Collections.Generic.List[object]]::new()
$utf8 = [Text.UTF8Encoding]::new($false)
function Assert-True([bool]$Condition, [string]$Message) { if (-not $Condition) { throw $Message } }
function Assert-Text([byte[]]$Actual, [string]$Expected) {
    Assert-True ([Convert]::ToHexString($Actual) -ceq [Convert]::ToHexString($utf8.GetBytes($Expected))) 'literal byte oracle mismatch'
}
function Case([string]$Name, [scriptblock]$Body) {
    if ($Only.Count -and $Name -notin $Only) { return }
    try { $detail = & $Body; $cases.Add(@{name=$Name;passed=$true;detail=$detail}); "PASS $Name" }
    catch { $cases.Add(@{name=$Name;passed=$false;error=$_.ToString()}); "FAIL $Name`: $_" }
}
function Run-Worker([string]$Name, [byte[]]$Data = @(), [string]$Selected = '-',
                    [string[]]$Options = @(), [ulong]$Memory = 1073741824, [uint]$Deadline = 60000,
                    [string]$StreamMode = '') {
    $inputPath = Join-Path $evidence "$Name.input"
    [IO.File]::WriteAllBytes($inputPath, $Data)
    $stdinPath = $inputPath
    if ($Selected -eq 'file') {
        $Selected = $inputPath
        $stdinPath = Join-Path $evidence "$Name.decoy"
        [IO.File]::WriteAllBytes($stdinPath, [byte[]](255))
    }
    $receipt = Join-Path $evidence "$Name.worker.json"
    $outPath = Join-Path $evidence "$Name.stdout"
    $errPath = Join-Path $evidence "$Name.stderr"
    $inp = [IO.File]::OpenRead($stdinPath)
    $out = [IO.File]::Open($outPath, 'CreateNew', 'Write', 'Read')
    $err = [IO.File]::Open($errPath, 'CreateNew', 'Write', 'Read')
    $pipe = $null
    $eventHandle = $null
    try {
        $ih = $inp.SafeFileHandle.DangerousGetHandle()
        $oh = $out.SafeFileHandle.DangerousGetHandle()
        if ($StreamMode -eq 'wrong-stdout-access') { $oh = $ih }
        if ($StreamMode -eq 'wrong-stdin-access') { $ih = $oh }
        if ($StreamMode -eq 'event-stdout') {
            $eventHandle = [Threading.EventWaitHandle]::new($false, 'ManualReset')
            $oh = $eventHandle.SafeWaitHandle.DangerousGetHandle()
        }
        if ($StreamMode -eq 'broken-stdout') {
            $pipe = [IO.Pipes.AnonymousPipeServerStream]::new('In', 'None')
            $oh = [IntPtr]::new([long]::Parse($pipe.GetClientHandleAsString()))
            # Close only the read end, retaining the write handle for inheritance.
            $pipe.SafePipeHandle.Close()
        }
        if ($StreamMode -eq 'blocked-read') {
            $pipe = [IO.Pipes.AnonymousPipeServerStream]::new('Out', 'None')
            $ih = [IntPtr]::new([long]::Parse($pipe.GetClientHandleAsString()))
        }
        $report = [Anvl.LogCli.WindowsSupervisor]::Run($workerPath,
            (@('--receipt', $receipt) + $Options + @('--', $Selected)),
            $ih, $oh, $err.SafeFileHandle.DangerousGetHandle(), $Memory, $Deadline)
    } finally { if ($pipe) { $pipe.Dispose() }; if ($eventHandle) { $eventHandle.Dispose() }; $inp.Dispose(); $out.Dispose(); $err.Dispose() }
    $report | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath (Join-Path $evidence "$Name.supervisor.json")
    Assert-True ($report.Reaped -and $null -eq (Get-Process -Id $report.ProcessId -ErrorAction SilentlyContinue)) 'worker not reaped'
    $result = if (Test-Path -LiteralPath $receipt) { Get-Content -LiteralPath $receipt -Raw | ConvertFrom-Json } else { $null }
    return @{report=$report;worker=$result;stdout=[IO.File]::ReadAllBytes($outPath);stderr=[IO.File]::ReadAllBytes($errPath)}
}
function Complete($Run, [int]$Code) {
    Assert-True ($Run.report.ExitCode -eq $Code -and -not $Run.report.DeadlineExceeded) 'native exit/deadline mismatch'
    Assert-True ($Run.worker.state -eq 'complete' -and $Run.worker.validated_return -eq $Code -and $Run.worker.exit_code -eq $Code) 'not validated ANVL completion'
    Assert-True ($null -eq $Run.worker.adapter_failure -and $null -eq $Run.worker.boundary_failure) 'adapter/boundary failure'
    if ($Code -eq 0) { Assert-True ($Run.worker.stdout_flushed -eq $true) 'successful stdout flush missing' }
}
Case 'empty' {
    $r = Run-Worker 'empty'; Complete $r 0
    Assert-Text $r.stdout "{`"groups`":[]}`n"; Assert-Text $r.stderr ''; $r
}
Case 'selected-file' {
    $r = Run-Worker 'file' -Data ($utf8.GetBytes("{`"service`":`"api`",`"level`":`"info`",`"duration_ms`":1}`n" * 2)) -Selected file
    Complete $r 0
    Assert-Text $r.stdout "{`"groups`":[{`"service`":`"api`",`"count`":2,`"duration_sum_ms`":2,`"duration_max_ms`":1}]}`n"
    Assert-Text $r.stderr ''; $r
}
Case 'encoding-error' {
    $r = Run-Worker 'encoding' -Data ([byte[]](255,10)); Complete $r 2
    Assert-Text $r.stdout ''; Assert-Text $r.stderr "anvl-log: encoding line=1`n"; $r
}
Case 'invocation-open' {
    $bad = Run-Worker 'invocation' -Options @('--bogus')
    Assert-True ($bad.report.ExitCode -eq 3 -and $bad.worker.state -eq 'invocation') 'invocation contract'
    Assert-Text $bad.stderr "anvl-log: invocation line=0`n"
    $missing = Run-Worker 'open' -Selected (Join-Path $evidence 'missing')
    Assert-True ($missing.report.ExitCode -eq 4 -and $missing.worker.state -eq 'input_open_failed') 'open contract'
    Assert-Text $missing.stderr "anvl-log: io line=0`n"; @{invocation=$bad;open=$missing}
}
Case 'wrong-cap' {
    $r = Run-Worker 'wrong-cap' -Memory 536870912 -Selected (Join-Path $evidence 'missing')
    Assert-True ($r.report.ExitCode -eq 125 -and $null -eq $r.worker) 'wrong cap allowed receipt/open'
    Assert-Text $r.stdout ''; Assert-Text $r.stderr ''; $r
}
Case 'bare-forged-bypass' {
    foreach ($forged in @($false, $true)) {
        $receipt = Join-Path $evidence "bypass-$forged.worker.json"
        $start = [Diagnostics.ProcessStartInfo]::new($workerPath)
        $start.UseShellExecute = $false; $start.CreateNoWindow = $true
        $start.RedirectStandardOutput = $true; $start.RedirectStandardError = $true
        $start.Environment.Clear()
        $start.Environment['SystemRoot'] = [Environment]::GetFolderPath('Windows')
        if ($forged) { $start.Environment['ANVL_CONTAINED']='1'; $start.Environment['ANVL_MEMORY_LIMIT']='1073741824' }
        foreach ($arg in @('--receipt', $receipt, '--', (Join-Path $evidence 'missing'))) { $start.ArgumentList.Add($arg) }
        $child = [Diagnostics.Process]::new(); $child.StartInfo = $start
        try {
            Assert-True ($child.Start()) 'bypass process not started'
            Assert-True ($child.WaitForExit(3000)) 'bypass did not reject promptly'
            Assert-True ($child.ExitCode -eq 125) 'bypass allowed'
            Assert-True ($child.StandardOutput.ReadToEnd() -ceq '' -and $child.StandardError.ReadToEnd() -ceq '') 'bypass emitted output'
            Assert-True (-not (Test-Path -LiteralPath $receipt)) 'bypass opened receipt'
        } finally {
            if (-not $child.HasExited) { $child.Kill($true); Assert-True ($child.WaitForExit(5000)) 'bypass cleanup failed' }
            $child.Dispose()
        }
    }
    @{bare=$true;forged=$true}
}
if ('missing-stdio' -in $Only) {
    Case 'missing-stdio' {
        $r = Run-Worker 'missing-stdio'
        Assert-True ($r.report.ExitCode -eq 125 -and $null -eq $r.worker) 'missing stdio allowed receipt/open'
        Assert-Text $r.stdout ''; Assert-Text $r.stderr ''; $r
    }
}
foreach ($mode in @('wrong-stdout-access','wrong-stdin-access','event-stdout','broken-stdout')) {
    Case $mode {
        $r = Run-Worker $mode -StreamMode $mode; Complete $r 4
        Assert-True (-not $r.worker.stdout_flushed) 'bad stream minted flush'; $r
    }
}
Case 'blocked-read' {
    $r = Run-Worker 'blocked-read' -StreamMode blocked-read -Deadline 5000
    Assert-True ($r.report.DeadlineExceeded -and $r.report.ExitCode -eq 124 -and $null -eq $r.worker) 'blocked worker not terminated'
    Assert-Text $r.stdout ''; Assert-Text $r.stderr ''; $r
}
function Assert-BoundedReceipt($Run) {
    Set-StrictMode -Version 3.0
    $receipt = $Run.worker
    $limits = $receipt.work_limits
    Assert-True ($limits.cost_policy -ceq 'ElementChargeV2') 'wrong accounting policy'
    $expected = @{transitions=16000000;value_elements=768000000;value_bytes=1073741824}
    foreach ($key in $expected.Keys) {
        $limit = $limits.$key
        $used = $receipt.metrics.$key
        Assert-True ($limit -is [long] -and $limit -eq $expected[$key]) "wrong $key limit"
        Assert-True ($used -is [long] -and $used -gt 0 -and $used -le $limit) "invalid $key usage"
    }
    Assert-True ($receipt.output_byte_ceiling -is [long] -and $receipt.output_byte_ceiling -eq 8388608 -and
        $receipt.stdout_bytes -is [long] -and $receipt.stdout_bytes -eq $Run.stdout.Length -and
        $receipt.stderr_bytes -is [long] -and $receipt.stderr_bytes -eq $Run.stderr.Length -and
        ($receipt.stdout_bytes + $receipt.stderr_bytes) -le $receipt.output_byte_ceiling) 'output receipt mismatch'
    Assert-True ($null -eq $receipt.adapter_failure -and $null -eq $receipt.boundary_failure) 'wrong failure boundary'
}
$fixedRecord = '{"service":"api","level":"info","duration_ms":1}' + [char]10
$spacedRecord = '{"service":"api","level":"info","duration_ms":1 }' + [char]10
$beforeDigitRecord = '{"service":"api","level":"info","duration_ms": 1}' + [char]10
$reorderedRecord = '{"level":"info","service":"api","duration_ms": 1}' + [char]10
$escapedKeyRecord = '{"servic\u0065":"api","level":"info","duration_ms": 1}' + [char]10
$exhaustionRecord = '{"servic\u0065":"api\u0000","level":"info","duration_ms": 1}' + [char]10
$exhaustionRows = 256
Case 'original-budget' {
    $r = Run-Worker 'budget' -Data ($utf8.GetBytes($fixedRecord * 16))
    Complete $r 0
    Assert-BoundedReceipt $r
    Assert-Text $r.stdout ('{"groups":[{"service":"api","count":16,"duration_sum_ms":16,"duration_max_ms":1}]}' + [char]10)
    Assert-Text $r.stderr ''; $r
}
Case 'bounded-128' {
    $r = Run-Worker 'bounded-128' -Data ($utf8.GetBytes($fixedRecord * 128))
    Complete $r 0
    Assert-BoundedReceipt $r
    Assert-Text $r.stdout ('{"groups":[{"service":"api","count":128,"duration_sum_ms":128,"duration_max_ms":1}]}' + [char]10)
    Assert-Text $r.stderr ''; $r
}
Case 'bounded-192' {
    $r = Run-Worker 'bounded-192' -Data ($utf8.GetBytes($fixedRecord * 192))
    Complete $r 0
    Assert-BoundedReceipt $r
    Assert-Text $r.stdout ('{"groups":[{"service":"api","count":192,"duration_sum_ms":192,"duration_max_ms":1}]}' + [char]10)
    Assert-Text $r.stderr ''; $r
}
Case 'bounded-192-end-space' {
    $r = Run-Worker 'bounded-192-end-space' -Data ($utf8.GetBytes($spacedRecord * 192))
    Complete $r 0
    Assert-BoundedReceipt $r
    Assert-Text $r.stdout ('{"groups":[{"service":"api","count":192,"duration_sum_ms":192,"duration_max_ms":1}]}' + [char]10)
    Assert-Text $r.stderr ''; $r
}
Case 'bounded-192-before-digit' {
    $r = Run-Worker 'bounded-192-before-digit' -Data ($utf8.GetBytes($beforeDigitRecord * 192))
    Complete $r 0
    Assert-BoundedReceipt $r
    Assert-Text $r.stdout ('{"groups":[{"service":"api","count":192,"duration_sum_ms":192,"duration_max_ms":1}]}' + [char]10)
    Assert-Text $r.stderr ''; $r
}
Case 'bounded-192-reordered' {
    $r = Run-Worker 'bounded-192-reordered' -Data ($utf8.GetBytes($reorderedRecord * 192))
    Complete $r 0
    Assert-BoundedReceipt $r
    Assert-Text $r.stdout ('{"groups":[{"service":"api","count":192,"duration_sum_ms":192,"duration_max_ms":1}]}' + [char]10)
    Assert-Text $r.stderr ''; $r
}
foreach ($sample in @(
    @{name='bounded-192-extra'; row='{"service":"api","level":"info","duration_ms": 1,"x":0}' + [char]10}
    @{name='bounded-192-metadata'; row='{"service":"api","level":"info","duration_ms": 1,"region":27}' + [char]10}
    @{name='bounded-192-shard'; row='{"service":"api","level":"info","duration_ms": 1,"shard":27}' + [char]10}
    @{name='bounded-192-escaped-key'; row=$escapedKeyRecord}
    @{name='bounded-192-initial-escape'; row='{"\u0073ervice":"api","level":"info","duration_ms": 1}' + [char]10}
)) {
    Case $sample.name {
        $r = Run-Worker $sample.name -Data ($utf8.GetBytes($sample.row * 192))
        Complete $r 0
        Assert-BoundedReceipt $r
        Assert-Text $r.stdout ('{"groups":[{"service":"api","count":192,"duration_sum_ms":192,"duration_max_ms":1}]}' + [char]10)
        Assert-Text $r.stderr ''; $r
    }
}
Case 'bounded-256-escaped-key' {
    $r = Run-Worker 'bounded-256-escaped-key' -Data ($utf8.GetBytes($escapedKeyRecord * 256))
    Complete $r 0
    Assert-BoundedReceipt $r
    Assert-Text $r.stdout ('{"groups":[{"service":"api","count":256,"duration_sum_ms":256,"duration_max_ms":1}]}' + [char]10)
    Assert-Text $r.stderr ''; $r
}
Case 'work-exhausted' {
    Set-StrictMode -Version 3.0
    $r = Run-Worker 'work-exhausted' -Data ($utf8.GetBytes($exhaustionRecord * $exhaustionRows))
    Assert-BoundedReceipt $r
    Assert-True ($r.report.ExitCode -eq 125 -and -not $r.report.DeadlineExceeded -and
        $r.worker.exit_code -eq 125 -and $r.worker.state -ceq 'stopped' -and
        $r.worker.limit -ceq 'ValueElements' -and $null -eq $r.worker.invalid) 'missing work stop'
    Assert-True ($null -eq $r.worker.validated_return -and $r.worker.stdout_flushed -is [bool] -and
        -not $r.worker.stdout_flushed) 'unexpected return or flush'
    Assert-Text $r.stdout ''; Assert-Text $r.stderr ''; $r
}
foreach ($p in $bindings.GetEnumerator()) {
    Assert-True ($p.Value.sha256 -ceq (Get-FileHash -LiteralPath $p.Key -Algorithm SHA256).Hash.ToLowerInvariant()) "input changed: $($p.Key)"
}
if (-not $cases.Count -or @($Only | Where-Object { $_ -notin $cases.name }).Count) {
    $cases.Add(@{name='case-selection';passed=$false;error='No cases or an unknown requested case'})
}
@{inputs=$bindings;cases=$cases;scope='Private Windows real worker; not public CLI, stable profile or full LOG005';date_utc=[DateTime]::UtcNow.ToString('o')} |
    ConvertTo-Json -Depth 14 | Set-Content -LiteralPath (Join-Path $evidence 'results.json')
if (@($cases | Where-Object { -not $_.passed }).Count) { exit 1 }
