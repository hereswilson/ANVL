param(
    [Parameter(Mandatory)][string]$Python,
    [Parameter(Mandatory)][string]$EvidenceDirectory,
    [string[]]$Only = @(),
    [string]$BridgePath = '',
    [switch]$ReleaseStreams
)
$ErrorActionPreference = 'Stop'
if (-not $IsWindows) { throw 'Windows-only launcher check' }
if (Test-Path -LiteralPath $EvidenceDirectory) { throw 'Refuse overwriting evidence' }
$evidence = [IO.Directory]::CreateDirectory([IO.Path]::GetFullPath($EvidenceDirectory)).FullName
$pythonPath = (Resolve-Path -LiteralPath $Python).Path
$repo = (Resolve-Path -LiteralPath "$PSScriptRoot/../../..").Path
$workerPath = (Resolve-Path -LiteralPath "$repo/target/release/examples/anvl-log-worker.exe").Path
$probe = "$PSScriptRoot/windows-launcher-probe.py"
$files = @($PSCommandPath, $probe, $pythonPath, $workerPath, "$PSScriptRoot/windows-launcher-batch.json",
    "$PSScriptRoot/windows_supervisor.py", "$PSScriptRoot/windows-supervisor.cs", "$PSScriptRoot/windows-launcher.ps1",
    "$PSScriptRoot/anvl_log.py", "$PSScriptRoot/linux_supervisor.py", "$PSScriptRoot/windows-command-io-batch.json")
if ($BridgePath) { $BridgePath = (Resolve-Path -LiteralPath $BridgePath).Path; $files += $BridgePath }
$bindings = [ordered]@{}
$index = 0
foreach ($path in ($files | Sort-Object -Unique)) {
    $archive = "$index-$([IO.Path]::GetFileName($path))"
    Copy-Item -LiteralPath $path -Destination (Join-Path $evidence $archive)
    $bindings[$path] = @{sha256=(Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant();archive=$archive}
    $index++
}
$cases = [Collections.Generic.List[object]]::new()
function Assert-True([bool]$Condition, [string]$Message) { if (-not $Condition) { throw $Message } }
$modes=@('missing-backend', 'report-failure', 'kill-helper', 'cancel', 'close-failure',
    'release-stdin', 'release-stdout', 'release-stderr', 'deadline-stdin', 'deadline-stdout', 'deadline-stderr')
foreach ($mode in $modes) {
    if ($Only.Count -and $mode -notin $Only) { continue }
    $directory = [IO.Directory]::CreateDirectory((Join-Path $evidence $mode)).FullName
    $child = [Diagnostics.Process]::new()
    $helper = $null; $worker = $null; $childStarted = $false; $detail = @{mode=$mode}
    $ioMode=$mode.StartsWith('release-') -or $mode.StartsWith('deadline-')
    $released=$mode.StartsWith('release-')
    $channel=if($ioMode){$mode.Split('-')[-1]}else{''}
    $outRead=$null; $errRead=$null
    try {
        $start = [Diagnostics.ProcessStartInfo]::new($pythonPath)
        $start.UseShellExecute=$false; $start.CreateNoWindow=$true
        $start.RedirectStandardInput=$true; $start.RedirectStandardOutput=$true; $start.RedirectStandardError=$true
        foreach ($argument in @('-B', $probe, $mode, $directory)) { $start.ArgumentList.Add($argument) }
        if ($BridgePath) { $start.ArgumentList.Add($BridgePath) }
        $child.StartInfo=$start
        $childStarted = $child.Start()
        Assert-True $childStarted 'launcher did not start'
        if($ioMode -and $channel -ne 'stdin') {
            if($channel -eq 'stderr') { $child.StandardInput.BaseStream.Write([byte[]]@(255,10)); $child.StandardInput.BaseStream.Flush() }
            $child.StandardInput.Close()
        }
        if ($mode -in @('missing-backend','report-failure')) { $child.StandardInput.Close() }
        else {
            $observe = [Diagnostics.Stopwatch]::StartNew()
            $stable = 0; $previousCpu = -1L
            while ($observe.ElapsedMilliseconds -lt 15000 -and $stable -lt 3) {
                Assert-True (-not $child.HasExited) 'launcher exited before worker witness'
                if (-not $helper -and (Test-Path -LiteralPath "$directory/helper.json")) {
                    $helperPid = (Get-Content -Raw -LiteralPath "$directory/helper.json" | ConvertFrom-Json).pid
                    $helper = [Diagnostics.Process]::GetProcessById($helperPid)
                }
                if ($helper -and -not $worker) {
                    $native = @(Get-CimInstance Win32_Process -Filter "ParentProcessId=$($helper.Id)" |
                        Where-Object { $_.ExecutablePath -ieq $workerPath })
                    if ($native.Count -eq 1) {
                        $worker = [Diagnostics.Process]::GetProcessById($native[0].ProcessId)
                        $detail.worker_pid=$worker.Id; $detail.helper_pid=$helper.Id
                    }
                }
                if ($worker) {
                    $worker.Refresh()
                    Assert-True (-not $worker.HasExited) 'worker exited before pending-input witness'
                    $cpu=$worker.TotalProcessorTime.Ticks
                    $waiting=@($worker.Threads | Where-Object { $_.ThreadState -eq 'Wait' }).Count -gt 0
                    if ($waiting -and $cpu -eq $previousCpu) { $stable++ } else { $stable=0 }
                    $previousCpu=$cpu
                }
                Start-Sleep -Milliseconds 100
            }
            Assert-True ($stable -eq 3) 'no stable waiting-worker witness'
            $detail.pending_input_witness=if($ioMode){'Selected pipe obstruction, exact worker identity, waiting thread and unchanged CPU across three samples; paired release disambiguates I/O from compilation. Not a kernel syscall witness.'}else{'Open empty stdin pipe, worker present, waiting thread and unchanged CPU across three samples; not a kernel ReadFile syscall witness.'}
            if($ioMode) {
                if($released -or $ReleaseStreams) {
                    if($channel -eq 'stdin'){$child.StandardInput.Close()}
                    elseif($channel -eq 'stdout'){$outRead=$child.StandardOutput.ReadToEndAsync()}
                    else{$errRead=$child.StandardError.ReadToEndAsync()}
                    $detail.obstruction_released=$true
                }
            } elseif ($mode -eq 'kill-helper') { $helper.Kill() }
            else { [IO.File]::WriteAllText("$directory/release", 'go') }
        }
        $expectedCode=if($released){if($channel -eq 'stderr'){2}else{0}}else{125}
        Assert-True ($child.WaitForExit($(if($ioMode -and -not $released){75000}else{10000}))) 'launcher did not finish within fixture deadline'
        $detail.launcher_exit=$child.ExitCode
        if ($helper) { Assert-True ($helper.WaitForExit(5000)) 'helper reaping unconfirmed' }
        if ($worker) { Assert-True ($worker.WaitForExit(5000)) 'worker reaping unconfirmed' }
        if(-not $outRead){$outRead=$child.StandardOutput.ReadToEndAsync()}
        if(-not $errRead){$errRead=$child.StandardError.ReadToEndAsync()}
        Assert-True ($outRead.Wait(3000) -and $errRead.Wait(3000)) 'application pipe EOF unconfirmed'
        # Preserve captured text before assertions so a failed oracle does not
        # discard the actual observation. These fixtures require literal ASCII.
        [IO.File]::WriteAllText("$directory/stdout.txt",$outRead.Result,[Text.UTF8Encoding]::new($false))
        [IO.File]::WriteAllText("$directory/stderr.txt",$errRead.Result,[Text.UTF8Encoding]::new($false))
        $fixture=Get-Content -Raw -LiteralPath "$directory/fixture.json" | ConvertFrom-Json
        if(-not $ioMode -or $channel -ne 'stdin'){
            Assert-True ($fixture.full_observed -and ($fixture.stderr_prefilled + $fixture.stdout_prefilled) -gt 0) 'selected output fullness unproven'
        }
        if($ioMode){
            $native=Get-Content -Raw -LiteralPath "$directory/native.json" | ConvertFrom-Json
            $detail.native=$native
            Assert-True ($native.Reaped -and $native.ProcessId -eq $worker.Id -and $native.PeakJobCommitBytes -gt 0) 'native receipt/process identity mismatch'
            if($released){
                $receipt=Get-Content -Raw -LiteralPath "$directory/worker.json" | ConvertFrom-Json
                Assert-True (-not $native.DeadlineExceeded -and $native.ExitCode -eq $expectedCode) 'released native completion mismatch'
                Assert-True ($receipt.state -ceq 'complete' -and $receipt.validated_return -eq $expectedCode -and $receipt.exit_code -eq $expectedCode) 'released ANVL return missing'
                Assert-True ($null -eq $receipt.boundary_failure -and $null -eq $receipt.adapter_failure) 'released ANVL boundary failed'
                if($expectedCode -eq 0){Assert-True ($receipt.stdout_flushed -eq $true) 'released success lacked flush'}
            }else{
                Assert-True ($native.DeadlineExceeded -and $native.ExitCode -eq 124 -and $native.ElapsedMilliseconds -ge 60000) 'real command deadline not observed'
                $receiptPath="$directory/worker.json"
                # Worker reserves its create-new receipt before execution and
                # writes only after return. An empty placeholder is not success.
                $receiptBytes=if(Test-Path -LiteralPath $receiptPath){(Get-Item -LiteralPath $receiptPath).Length}else{0}
                $detail.worker_receipt_bytes=$receiptBytes
                Assert-True ($receiptBytes -eq 0) 'terminated worker wrote completion data'
            }
        }
        Assert-True ($child.ExitCode -eq $expectedCode) 'launcher outcome mismatch'
        $expectedOut=('x' * $fixture.stdout_prefilled) + $(if ($mode -eq 'report-failure' -or ($released -and $channel -ne 'stderr')) { "{`"groups`":[]}`n" } else { '' })
        $expectedErr=('x' * $fixture.stderr_prefilled) + $(if($released -and $channel -eq 'stderr'){"anvl-log: encoding line=1`n"}else{''})
        Assert-True ($errRead.Result -ceq $expectedErr) 'unexpected application stderr output'
        Assert-True ($outRead.Result -ceq $expectedOut) 'unexpected application stdout'
        if ($mode -eq 'report-failure') {
            $native=Get-Content -Raw -LiteralPath "$directory/completed-native.json" | ConvertFrom-Json
            Assert-True ($native.ExitCode -eq 0 -and $native.Reaped -and -not $native.DeadlineExceeded) 'native success before injected receipt rejection unproven'
            $detail.native=$native
        }
        $detail.stdout_bytes=$outRead.Result.Length; $detail.stderr_bytes=$errRead.Result.Length
        $detail.stderr_prefilled=$fixture.stderr_prefilled; $detail.stdout_prefilled=$fixture.stdout_prefilled
        $cases.Add(@{name=$mode;passed=$true;detail=$detail}); "PASS $mode"
    } catch {
        $cases.Add(@{name=$mode;passed=$false;error=$_.ToString();detail=$detail}); "FAIL $mode`: $_"
    } finally {
        # Only exact process objects created/observed by this fixture are killed.
        foreach ($process in @($helper,$worker,$child)) {
            if ($process) {
                if ($process -eq $child -and -not $childStarted) { $process.Dispose(); continue }
                if (-not $process.HasExited) { $process.Kill(); Assert-True ($process.WaitForExit(5000)) 'fixture cleanup unconfirmed' }
                $process.Dispose()
            }
        }
    }
}
foreach ($entry in $bindings.GetEnumerator()) {
    Assert-True ($entry.Value.sha256 -ceq (Get-FileHash -LiteralPath $entry.Key -Algorithm SHA256).Hash.ToLowerInvariant()) "input changed: $($entry.Key)"
}
Assert-True ($cases.Count -gt 0 -and @($Only | Where-Object { $_ -notin $cases.name }).Count -eq 0) 'unknown/empty case selection'
@{inputs=$bindings;cases=$cases;release_streams_control=$ReleaseStreams.IsPresent;scope='Windows private launcher lifecycle/selected I/O; no kernel syscall, console, capacity or full LOG005 claim'} |
    ConvertTo-Json -Depth 12 | Set-Content -LiteralPath (Join-Path $evidence 'results.json')
if (@($cases | Where-Object { -not $_.passed }).Count) { exit 1 }
