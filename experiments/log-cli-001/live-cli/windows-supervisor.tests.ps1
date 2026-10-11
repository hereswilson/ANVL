param(
    [Parameter(Mandatory)][string]$Python,
    [Parameter(Mandatory)][string]$EvidenceDirectory,
    [string]$SupervisorPath = "$PSScriptRoot/windows-supervisor.cs",
    [switch]$InjectedSetupFailure
)
$ErrorActionPreference = 'Stop'
if (-not $IsWindows) { throw 'Windows-only live supervisor check' }
if (Test-Path -LiteralPath $EvidenceDirectory) { throw 'Refuse overwriting evidence' }
$evidence = [IO.Directory]::CreateDirectory([IO.Path]::GetFullPath($EvidenceDirectory)).FullName
$supervisor = (Resolve-Path -LiteralPath $SupervisorPath).Path
$pythonPath = (Resolve-Path -LiteralPath $Python).Path
$probe = (Resolve-Path -LiteralPath "$PSScriptRoot/supervisor_probe.py").Path
$bindings = [ordered]@{}
foreach ($source in @($supervisor, $PSCommandPath, $probe)) {
    $bindings[$source] = (Get-FileHash -LiteralPath $source -Algorithm SHA256).Hash.ToLowerInvariant()
    Copy-Item -LiteralPath $source -Destination (Join-Path $evidence ([IO.Path]::GetFileName($source)))
}
$bindings[$pythonPath] = (Get-FileHash -LiteralPath $pythonPath -Algorithm SHA256).Hash.ToLowerInvariant()
$assembly = Join-Path $evidence 'supervisor.dll'
Add-Type -Path $supervisor -OutputAssembly $assembly
Add-Type -Path $assembly
$bindings[$assembly] = (Get-FileHash -LiteralPath $assembly -Algorithm SHA256).Hash.ToLowerInvariant()
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public static class SentinelHandle {
    [DllImport("kernel32.dll", SetLastError=true)]
    public static extern bool SetHandleInformation(IntPtr handle, uint mask, uint flags);
}
'@ -OutputAssembly (Join-Path $evidence 'sentinel.dll')
Add-Type -Path (Join-Path $evidence 'sentinel.dll')
$bindings[(Join-Path $evidence 'sentinel.dll')] = (Get-FileHash -LiteralPath (Join-Path $evidence 'sentinel.dll') -Algorithm SHA256).Hash.ToLowerInvariant()
$cases = [Collections.Generic.List[object]]::new()

function Assert-True([bool]$Condition, [string]$Message) {
    if (-not $Condition) { throw $Message }
}
function Assert-Bytes([byte[]]$Actual, [byte[]]$Expected) {
    Assert-True ([Convert]::ToHexString($Actual) -ceq [Convert]::ToHexString($Expected)) 'literal byte oracle mismatch'
}
function Run-Probe([string]$Name, [string[]]$Arguments, [ulong]$Memory = 268435456,
                   [uint]$Deadline = 5000, [string]$Blocking = '') {
    $inputPath = Join-Path $evidence "$Name.input"
    [IO.File]::WriteAllBytes($inputPath, [byte[]](0, 65, 255, 10))
    $inputFile = [IO.File]::OpenRead($inputPath)
    $outPath = Join-Path $evidence "$Name.stdout"
    $errPath = Join-Path $evidence "$Name.stderr"
    $outFile = [IO.File]::Open($outPath, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write, [IO.FileShare]::Read)
    $errFile = [IO.File]::Open($errPath, [IO.FileMode]::CreateNew, [IO.FileAccess]::Write, [IO.FileShare]::Read)
    $pipe = $null
    try {
        $inHandle = $inputFile.SafeFileHandle.DangerousGetHandle()
        $outHandle = $outFile.SafeFileHandle.DangerousGetHandle()
        if ($Blocking -eq 'read') {
            $pipe = [IO.Pipes.AnonymousPipeServerStream]::new([IO.Pipes.PipeDirection]::Out, [IO.HandleInheritability]::None)
            $inHandle = [IntPtr]::new([long]::Parse($pipe.GetClientHandleAsString()))
        } elseif ($Blocking -eq 'write') {
            $pipe = [IO.Pipes.AnonymousPipeServerStream]::new([IO.Pipes.PipeDirection]::In, [IO.HandleInheritability]::None)
            $outHandle = [IntPtr]::new([long]::Parse($pipe.GetClientHandleAsString()))
        }
        $report = [Anvl.LogCli.WindowsSupervisor]::Run($pythonPath, (@('-I', $probe) + $Arguments),
            $inHandle, $outHandle, $errFile.SafeFileHandle.DangerousGetHandle(), $Memory, $Deadline)
    } finally {
        if ($pipe) { $pipe.Dispose() }
        $inputFile.Dispose(); $outFile.Dispose(); $errFile.Dispose()
    }
    Assert-True $report.Reaped 'worker reaping not confirmed'
    Assert-True ($null -eq (Get-Process -Id $report.ProcessId -ErrorAction SilentlyContinue)) 'worker remains alive'
    return @{ Report = $report; Stdout = [IO.File]::ReadAllBytes($outPath); Stderr = [IO.File]::ReadAllBytes($errPath) }
}
function Case([string]$Name, [scriptblock]$Body) {
    $clock = [Diagnostics.Stopwatch]::StartNew()
    try {
        $detail = & $Body
        $cases.Add(@{ name = $Name; passed = $true; detail = $detail; elapsed_ms = $clock.ElapsedMilliseconds })
        Write-Output "PASS $Name"
    } catch {
        $cases.Add(@{ name = $Name; passed = $false; error = $_.ToString(); elapsed_ms = $clock.ElapsedMilliseconds })
        Write-Output "FAIL $Name`: $_"
    }
}

if ($InjectedSetupFailure) {
    Case 'suspended_verification_failure_reaps_without_effects' {
        $failure = $null
        try { Run-Probe 'suspended' @('stdio') } catch { $failure = $_.Exception.InnerException }
        Assert-True ($null -ne $failure -and $failure.Message -eq 'Worker absent from creation-time job') 'expected isolated membership failure'
        $workerId = $failure.Data['worker_pid']
        Assert-True ($null -ne $workerId -and $workerId -gt 0) 'no created worker recorded'
        Assert-True ($null -eq (Get-Process -Id $workerId -ErrorAction SilentlyContinue)) 'suspended worker was not reaped'
        Assert-Bytes ([IO.File]::ReadAllBytes((Join-Path $evidence 'suspended.stdout'))) ([byte[]]@())
        Assert-Bytes ([IO.File]::ReadAllBytes((Join-Path $evidence 'suspended.stderr'))) ([byte[]]@())
        @{ process_id = $workerId; expected_failure = $failure.Message }
    }
} else {
Case 'distinct_binary_stdio' {
    $run = Run-Probe 'stdio' @('stdio')
    Assert-True ($run.Report.ExitCode -eq 0 -and -not $run.Report.DeadlineExceeded) 'normal worker failed'
    Assert-Bytes $run.Stdout ([byte[]](79,85,84,0,255,58,0,65,255,10))
    Assert-Bytes $run.Stderr ([byte[]](69,82,82,0,254))
    $run.Report
}
Case 'argument_roundtrip' {
    $expected = @('', 'has space', 'a"b', 'tail\', 'space tail\', 'two\"quotes', 'é😀')
    $run = Run-Probe 'arguments' (@('arguments') + $expected)
    Assert-True ($run.Report.ExitCode -eq 0 -and -not $run.Report.DeadlineExceeded) 'argv worker failed or timed out'
    $actual = @([Text.Encoding]::UTF8.GetString($run.Stdout) | ConvertFrom-Json -NoEnumerate)
    Assert-True (($actual | ConvertTo-Json -Compress) -ceq ($expected | ConvertTo-Json -Compress)) 'argv oracle mismatch'
    $run.Report
}
Case 'unrelated_inheritable_handle_is_excluded' {
    $sentinel = [Threading.EventWaitHandle]::new($false, [Threading.EventResetMode]::ManualReset)
    try {
        $handle = $sentinel.SafeWaitHandle.DangerousGetHandle()
        Assert-True ([SentinelHandle]::SetHandleInformation($handle, 1, 1)) 'could not create inheritable sentinel'
        $run = Run-Probe 'sentinel' @('handle', $handle.ToInt64().ToString())
        Assert-True ($run.Report.ExitCode -eq 0 -and -not $run.Report.DeadlineExceeded) 'sentinel worker failed'
        $observed = [Text.Encoding]::UTF8.GetString($run.Stdout) | ConvertFrom-Json
        Assert-True $observed.attempted 'sentinel was not probed'
        Assert-True (-not $sentinel.WaitOne(0)) 'unrelated inheritable event leaked into child'
        @{ report = $run.Report; child = $observed }
    } finally {
        $sentinel.Dispose()
    }
}
Case 'memory_rejects_but_control_allows' {
    $low = Run-Probe 'memory-low' @('allocate', '134217728') -Memory 67108864
    $high = Run-Probe 'memory-high' @('allocate', '134217728') -Memory 268435456
    Assert-True ($low.Report.ExitCode -eq 0 -and $high.Report.ExitCode -eq 0) 'allocation probe failed before observation'
    $denied = [Text.Encoding]::UTF8.GetString($low.Stdout) | ConvertFrom-Json
    $allowed = [Text.Encoding]::UTF8.GetString($high.Stdout) | ConvertFrom-Json
    Assert-True (-not $denied.allocated -and $allowed.allocated) '128MiB allocation must fail at64MiB and succeed at256MiB'
    @{ low = $low.Report; high = $high.Report; allocation_error = $denied.error }
}
foreach ($mode in @('read', 'write')) {
    Case "blocked_$mode" {
        $run = Run-Probe "blocked-$mode" @($mode) -Deadline 1000 -Blocking $mode
        Assert-True ($run.Report.DeadlineExceeded -and $run.Report.ExitCode -eq 124) 'blocked I/O must time out'
        Assert-Bytes $run.Stderr ([Text.Encoding]::ASCII.GetBytes("before-$mode"))
        Assert-True ($run.Report.ElapsedMilliseconds -lt 7000) 'deadline plus reap bound exceeded'
        $run.Report
    }
}
Case 'invalid_handle_fails_before_worker' {
    $failed = $false
    try { [Anvl.LogCli.WindowsSupervisor]::Run($pythonPath, @('-I', $probe, 'stdio'), [IntPtr]::Zero, [IntPtr]::Zero, [IntPtr]::Zero, 67108864, 1000) }
    catch { $failed = $_.Exception.InnerException -is [ArgumentException] }
    Assert-True $failed 'invalid handles must reject during invocation validation'
}
Case 'pseudo_handle_fails_before_worker' {
    foreach ($value in @(-1, -2, -4, -5, -6)) {
        $failed = $false
        try { [Anvl.LogCli.WindowsSupervisor]::Run($pythonPath, @('-I', $probe, 'stdio'), [IntPtr]::new($value), [IntPtr]::new($value), [IntPtr]::new($value), 67108864, 1000) }
        catch { $failed = $_.Exception.InnerException -is [ArgumentException] }
        Assert-True $failed "pseudo-handle $value must reject before duplication or process creation"
    }
}
Case 'invalid_explicit_directory_fails_before_worker' {
    foreach ($directory in @('relative', "C:\invalid$([char]0)directory")) {
        $failed = $false
        try { [Anvl.LogCli.WindowsSupervisor]::Run($pythonPath, @('-I', $probe, 'stdio'), [IntPtr]::new(4), [IntPtr]::new(8), [IntPtr]::new(12), 67108864, 1000, $directory) }
        catch { $failed = $_.Exception.InnerException -is [ArgumentException] }
        Assert-True $failed 'invalid explicit directory must reject before handle duplication or process creation'
    }
}
}
foreach ($source in @($supervisor, $PSCommandPath, $probe, $pythonPath)) {
    Assert-True ($bindings[$source] -ceq (Get-FileHash -LiteralPath $source -Algorithm SHA256).Hash.ToLowerInvariant()) "Input changed during run: $source"
}
$receipt = @{ schema = 'anvl-log-windows-supervisor-tests/1'; date_utc = [DateTime]::UtcNow.ToString('o'); inputs = $bindings; cases = $cases; scope = 'Synthetic process containment, not ANVL execution or stable profile qualification' }
$receipt | ConvertTo-Json -Depth 12 | Set-Content -LiteralPath (Join-Path $evidence 'results.json')
if (@($cases | Where-Object { -not $_.passed }).Count) { exit 1 }
