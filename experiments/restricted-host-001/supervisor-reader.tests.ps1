param([switch]$Containment, [switch]$MemoryAccounting, [switch]$CommitAttempts, [switch]$Membership, [switch]$ReadyBinding)
$ErrorActionPreference = "Stop"
if (-not $IsWindows) { throw "These reader tests require Windows; use test_linux_host_check.py on Linux." }
Add-Type -Path (Join-Path $PSScriptRoot "WindowsSealedLauncher.cs")
$method = [Anvl.RestrictedHost.WindowsSealedLauncher].GetMethod("ReadLine", [Reflection.BindingFlags]"Static,NonPublic")

function Read-Fixture([string]$Text) {
    $stream = [IO.MemoryStream]::new([Text.Encoding]::UTF8.GetBytes($Text))
    $reader = [IO.StreamReader]::new($stream)
    try { $method.Invoke($null, @($reader, 1000, [IntPtr]::Zero, "fixture_deadline")) }
    finally { $reader.Dispose() }
}
function Assert([bool]$Condition, [string]$Message) { if (-not $Condition) { throw $Message } }
function Assert-Overflow([string]$Text) {
    $refused = $false
    try { $null = Read-Fixture $Text }
    catch {
        $fixtureError = $_.Exception
        while ($null -ne $fixtureError.InnerException) { $fixtureError = $fixtureError.InnerException }
        $refused = $fixtureError -is [IO.InvalidDataException] -and $fixtureError.Message -ceq "resource_exhausted: output"
    }
    Assert $refused "Oversized output was not classified as resource exhaustion."
}

Assert ((Read-Fixture ("x" * 65535 + "`n")).Length -eq 65535) "Exact output cap failed."
Assert-Overflow ("x" * 65536 + "`n")
Assert ((Read-Fixture ("é" * 32767 + "x`n")).Length -eq 32768) "Exact UTF-8 byte cap failed."
Assert-Overflow ("é" * 32768 + "`n")
Assert ((Read-Fixture "ok`r`n") -ceq "ok") "CRLF compatibility failed."
Assert ($null -eq (Read-Fixture "")) "Empty EOF changed."

$writer = [IO.Pipes.AnonymousPipeServerStream]::new([IO.Pipes.PipeDirection]::Out)
$pipe = [IO.Pipes.AnonymousPipeClientStream]::new([IO.Pipes.PipeDirection]::In, $writer.GetClientHandleAsString())
$reader = [IO.StreamReader]::new($pipe)
try {
    $writer.WriteByte(123)
    $writer.Flush()
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $timedOut = $false
    try { $null = $method.Invoke($null, @($reader, 100, [IntPtr]::Zero, "fixture_deadline")) }
    catch {
        $fixtureError = $_.Exception
        while ($null -ne $fixtureError.InnerException) { $fixtureError = $fixtureError.InnerException }
        $timedOut = $fixtureError -is [TimeoutException] -and $fixtureError.Message -ceq "fixture_deadline"
    }
    Assert ($timedOut -and $clock.ElapsedMilliseconds -lt 1000) "Partial output bypassed the line deadline."
}
finally { $writer.Dispose(); $reader.Dispose() }
Write-Host "Windows supervisor reader: 7 controls passed; no AppContainer/job/guest campaign."

function Invoke-PreflightFixture([string]$Code, [string]$Request = "{}") {
    $start = [Diagnostics.ProcessStartInfo]::new((Get-Command pwsh).Source)
    $Code = '[Console]::InputEncoding=[Text.UTF8Encoding]::new($false); [Console]::OutputEncoding=[Text.UTF8Encoding]::new($false); ' + $Code
    foreach ($argument in @("-NoProfile", "-NonInteractive", "-Command", $Code)) { $start.ArgumentList.Add($argument) }
    $start.UseShellExecute = $false
    $start.RedirectStandardInput = $true; $start.RedirectStandardOutput = $true; $start.RedirectStandardError = $true
    $start.StandardInputEncoding = [Text.UTF8Encoding]::new($false)
    $start.CreateNoWindow = $true
    $process = [Diagnostics.Process]::Start($start)
    $process.StandardInput.NewLine = "`n"
    $capture = [Anvl.RestrictedHost.WindowsSealedLauncher].GetMethod("ReadPreflight", [Reflection.BindingFlags]"Static,NonPublic")
    $arguments = @($process.StandardInput, $process.StandardOutput.BaseStream, $process.StandardError.BaseStream, $process.Handle, $Request, 5000, 0)
    try {
        $result = $capture.Invoke($null, $arguments)
        $script:fixtureExit = $arguments[6]
        $result
    }
    finally {
        if (-not $process.HasExited) { $process.Kill($true); $null = $process.WaitForExit(1000) }
        $process.Dispose()
    }
}
function Assert-PreflightFailure([string]$Code, [string]$Request, [type]$Kind, [string]$Message) {
    $refused = $false
    try { $null = Invoke-PreflightFixture $Code $Request }
    catch {
        $fixtureError = $_.Exception
        while ($null -ne $fixtureError.InnerException) { $fixtureError = $fixtureError.InnerException }
        $refused = $fixtureError -is $Kind -and $fixtureError.Message -ceq $Message
    }
    Assert $refused "Expected preflight refusal: $Message"
}

$exactCode = '$null=[Console]::In.ReadLine(); [Console]::Error.Write("e"*32768); [Console]::Error.Flush(); [Console]::Out.Write("x"*32767+"`n")'
Assert ((Invoke-PreflightFixture $exactCode).Length -eq 32767 -and $script:fixtureExit -eq 0) "Exact shared preflight output cap failed."
$overCode = '$null=[Console]::In.ReadLine(); [Console]::Error.Write("e"*32768); [Console]::Error.Flush(); [Console]::Out.Write("x"*32768+"`n"); [Console]::Out.Flush(); Start-Sleep -Seconds 15'
$capClock = [Diagnostics.Stopwatch]::StartNew()
Assert-PreflightFailure $overCode "{}" ([IO.InvalidDataException]) "resource_exhausted: preflight output"
Assert ($capClock.ElapsedMilliseconds -lt 4000) "Output exhaustion waited for the preflight wall deadline."
$rejectCode = '$null=[Console]::In.ReadLine(); [Console]::Out.Write("é`n"); exit 2'
Assert ((Invoke-PreflightFixture $rejectCode) -ceq "é" -and $script:fixtureExit -eq 2) "Preflight UTF-8/exit projection changed."
$echoLength = '$line=[Console]::In.ReadLine(); [Console]::Out.Write($line.Length.ToString()+"`n")'
Assert ((Invoke-PreflightFixture $echoLength ("x" * 2097151)) -ceq "2097151") "Exact preflight input cap failed."
Assert-PreflightFailure $echoLength ("x" * 2097152) ([IO.InvalidDataException]) "resource_exhausted: preflight input"
Assert-PreflightFailure '[Console]::Out.Write("unterminated")' "{}" ([IO.InvalidDataException]) "Preflight record is not newline-terminated."
$clock = [Diagnostics.Stopwatch]::StartNew()
Assert-PreflightFailure 'Start-Sleep -Seconds 15' ("x" * 100000) ([TimeoutException]) "preflight_deadline"
Assert ($clock.ElapsedMilliseconds -lt 9000) "Preflight write/exit cleanup exceeded its bounded window."
Write-Host "Windows preflight capture: 7 controls passed; only local pwsh fixtures."

if ($Containment -or $MemoryAccounting -or $CommitAttempts -or $Membership -or $ReadyBinding) {
    $repo = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
    $profile = 'ANVL.Admission.Test.' + [Guid]::NewGuid().ToString('N')
    $sid = [Anvl.RestrictedHost.WindowsSealedLauncher]::EnsureProfile($profile)
    $staging = Join-Path ([Anvl.RestrictedHost.WindowsSealedLauncher]::ProfileFolder($sid)) ('admission-' + [Guid]::NewGuid().ToString('N'))
    $null = New-Item -ItemType Directory -Path $staging
    $worker = Join-Path $staging 'anvl-host.exe'
    $probe = Join-Path $staging 'anvl-host-probe.exe'
    $static = Join-Path $repo 'target/windows-static/x86_64-pc-windows-msvc/release'
    function Invoke-SealedAdmission([string]$Path, [string]$Request) {
        $report = [Anvl.RestrictedHost.WindowsSealedLauncher]::Preflight($profile, $Path, $Request)
        Assert ($report.WasAppContainer -and $report.WasInCreationJob) 'Admission missed creation-time containment.'
        Assert ($report.Records.Count -eq 1) 'Admission emitted execution records.'
        $report
    }
    function Probe-Request([string]$Mode) {
        [ordered]@{schema='anvl-sandbox-probe/1';invocation_id='admission-probe';deny_path=(Join-Path $repo 'Cargo.toml');environment='windows-controlled';mode=$Mode} | ConvertTo-Json -Compress
    }
    try {
        Copy-Item -LiteralPath (Join-Path $static 'anvl-host.exe') -Destination $worker
        Copy-Item -LiteralPath (Join-Path $static 'anvl-host-probe.exe') -Destination $probe
        if ($ReadyBinding) {
            $accepted = @()
            foreach ($mode in @('wrong-invocation','wrong-pid')) {
                $refused = $false
                try {
                    $report = [Anvl.RestrictedHost.WindowsSealedLauncher]::Run($profile, $probe, (Probe-Request $mode), -1)
                    $ready = $report.Records[0] | ConvertFrom-Json
                    Write-Host "Accepted malformed ready: $mode; invocation=$($ready.invocation_id); pid=$($ready.pid); contained=$($report.WasAppContainer -and $report.WasInCreationJob)."
                }
                catch {
                    $fault = $_.Exception
                    while ($null -ne $fault.InnerException) { $fault = $fault.InnerException }
                    $refused = $fault -is [Anvl.RestrictedHost.SupervisorFailure] -and $fault.Class -ceq 'protocol_violation' -and $fault.WasAppContainer -and $fault.WasInCreationJob -and $fault.EffectPrefix.Count -eq 0
                }
                if (-not $refused) { $accepted += $mode }
            }
            Assert ($accepted.Count -eq 0) "Native ready identities were not refused: $($accepted -join ',')."
            $valid = [Anvl.RestrictedHost.WindowsSealedLauncher]::Run($profile, $probe, (Probe-Request escape), -1)
            Assert ($valid.WasAppContainer -and $valid.WasInCreationJob -and $valid.ExitCode -eq 0 -and ($valid.Records[-1] | ConvertFrom-Json).class -ceq 'success') 'Valid ready binding/escape control failed.'
            $requestGenerator = Join-Path $repo 'target/debug/examples/request.exe'
            foreach ($engine in @('wasmtime','wasmi')) {
                $request = (& $requestGenerator $engine windows-ready-binding echo)
                Assert ($LASTEXITCODE -eq 0) "Request fixture failed: $engine"
                $valid = [Anvl.RestrictedHost.WindowsSealedLauncher]::Run($profile, $worker, $request, -1)
                $ready = $valid.Records[0] | ConvertFrom-Json
                $final = $valid.Records[-1] | ConvertFrom-Json
                $effects = @($valid.Records | ForEach-Object { $_ | ConvertFrom-Json } | Where-Object kind -CEQ 'effect' | ForEach-Object value)
                Assert ($valid.WasAppContainer -and $valid.WasInCreationJob -and $valid.ExitCode -eq 0 -and $ready.invocation_id -ceq 'windows-ready-binding' -and $final.class -ceq 'success' -and $final.execution.encoded -eq 42 -and ($final.execution.inout -join ',') -ceq '42' -and ($final.execution.trace -join ',') -ceq '42' -and ($effects -join ',') -ceq '42') "Valid worker ready binding/observation failed: $engine"
            }
            Write-Host 'Windows ready binding: 2 corrupted-identity refusals and 3 valid native controls (probe/Wasmtime/Wasmi) passed; original cleanup verifies Job emptiness.'
        }
        if ($MemoryAccounting -or $CommitAttempts -or $Membership) {
            # A read-only in-memory clone adds independent PSAPI commit telemetry, not a weaker policy.
            $source = Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot 'WindowsSealedLauncher.cs')
            $diagnostics = @'
    public static string? MemoryAccounting { get; private set; }
    [StructLayout(LayoutKind.Sequential)] struct PROCESS_MEMORY_COUNTERS_EX {
        public uint cb, PageFaultCount;
        public UIntPtr PeakWorkingSetSize, WorkingSetSize, QuotaPeakPagedPoolUsage, QuotaPagedPoolUsage,
            QuotaPeakNonPagedPoolUsage, QuotaNonPagedPoolUsage, PagefileUsage, PeakPagefileUsage, PrivateUsage;
    }
    [DllImport("psapi.dll", SetLastError=true)] static extern bool GetProcessMemoryInfo(IntPtr process,
        ref PROCESS_MEMORY_COUNTERS_EX counters, uint size);
    static void CaptureMemoryAccounting(IntPtr process, JOBOBJECT_EXTENDED_LIMIT_INFORMATION job) {
        PROCESS_MEMORY_COUNTERS_EX counters = new(); counters.cb = (uint)Marshal.SizeOf<PROCESS_MEMORY_COUNTERS_EX>();
        Check(GetProcessMemoryInfo(process, ref counters, counters.cb), "GetProcessMemoryInfo");
        MemoryAccounting = System.Text.Json.JsonSerializer.Serialize(new {
            process_peak_commit = counters.PeakPagefileUsage.ToUInt64(),
            process_memory_limit = job.ProcessMemoryLimit.ToUInt64(), job_memory_limit = job.JobMemoryLimit.ToUInt64(),
            flags = job.BasicLimitInformation.LimitFlags, active_process_limit = job.BasicLimitInformation.ActiveProcessLimit
        });
    }
'@
            $measured = $source.Replace('namespace Anvl.RestrictedHost;', 'namespace Anvl.AdmissionMemory;')
            $anchor = '    const uint INHERIT = 1, STARTF_USESTDHANDLES = 0x100;'
            Assert ($measured.Contains($anchor)) 'Memory instrumentation anchor changed.'
            $measured = $measured.Replace($anchor, $diagnostics + "`n" + $anchor)
            $anchor = 'var admissionAccounting = QueryJob(job);'
            Assert ($measured.Contains($anchor)) 'Admission accounting anchor changed.'
            $measured = $measured.Replace($anchor, $anchor + ' CaptureMemoryAccounting(process.hProcess, admissionAccounting);')
            Add-Type -TypeDefinition $measured
            if ($CommitAttempts -or $Membership) {
                $attemptDiagnostics = @'
    public static string? CommitAttemptEvidence { get; private set; }
    public static string? MembershipEvidence { get; private set; }
    static IntPtr CommitTarget, CommitJob;
    static readonly TaskCompletionSource<bool> CommitFrame = new(TaskCreationOptions.RunContinuationsAsynchronously);
    [StructLayout(LayoutKind.Sequential)] struct MEMORY_BASIC_INFORMATION {
        public IntPtr BaseAddress, AllocationBase; public uint AllocationProtect; public ushort PartitionId;
        public UIntPtr RegionSize; public uint State, Protect, Type;
    }
    [DllImport("kernel32.dll", SetLastError=true)] static extern IntPtr VirtualAllocEx(IntPtr process,
        IntPtr address, UIntPtr bytes, uint allocationType, uint protection);
    [DllImport("kernel32.dll", SetLastError=true)] static extern bool VirtualFreeEx(IntPtr process,
        IntPtr address, UIntPtr bytes, uint freeType);
    [DllImport("kernel32.dll", SetLastError=true)] static extern UIntPtr VirtualQueryEx(IntPtr process,
        IntPtr address, out MEMORY_BASIC_INFORMATION information, UIntPtr bytes);
    [DllImport("kernel32.dll", SetLastError=true)] static extern uint GetProcessId(IntPtr process);
    [DllImport("kernel32.dll", SetLastError=true)] static extern IntPtr OpenProcess(uint access, bool inherit, uint pid);
    [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)] static extern bool QueryFullProcessImageNameW(
        IntPtr process, uint flags, StringBuilder path, ref uint size);
    static void ObserveMembership() {
        uint worker = GetProcessId(CommitTarget); Check(worker != 0, "GetProcessId(owned worker)");
        var job = QueryJob(CommitJob); var members = new List<object>();
        int size = 8 + 16 * IntPtr.Size; IntPtr memory = Marshal.AllocHGlobal(size);
        try {
            Check(QueryInformationJobObject(CommitJob, 3, memory, (uint)size, IntPtr.Zero), "QueryJob(PID census)");
            uint assigned = unchecked((uint)Marshal.ReadInt32(memory, 0));
            uint returned = unchecked((uint)Marshal.ReadInt32(memory, 4));
            if (returned > 16 || returned != assigned) throw new InvalidDataException("Incomplete bounded Job PID census.");
            for (int index = 0; index < returned; index++) {
                uint pid = checked((uint)Marshal.ReadIntPtr(memory, 8 + index * IntPtr.Size).ToInt64());
                IntPtr process = pid == worker ? CommitTarget : OpenProcess(0x101000, false, pid);
                int error = process == IntPtr.Zero ? Marshal.GetLastWin32Error() : 0;
                if (process == IntPtr.Zero) {
                    members.Add(new { pid, query_error = error }); continue;
                }
                try {
                    Check(IsProcessInJob(process, CommitJob, out bool inJob), "IsProcessInJob(census member)");
                    if (!inJob) throw new InvalidDataException("Job census member identity changed.");
                    uint wait = WaitForSingleObject(process, 0);
                    if (wait != 0 && wait != 258) throw new InvalidDataException("Job member exit state unavailable.");
                    Check(GetExitCodeProcess(process, out uint exit), "GetExitCodeProcess(census member)");
                    var path = new StringBuilder(2048); uint length = 2048;
                    int imageError = QueryFullProcessImageNameW(process, 0, path, ref length) ? 0 : Marshal.GetLastWin32Error();
                    members.Add(new { pid, in_job = inJob, wait_result = wait, exit_code = exit,
                        image = imageError == 0 ? path.ToString() : null, image_error = imageError, query_error = 0 });
                } finally { if (pid != worker) CloseHandle(process); }
            }
            MembershipEvidence = System.Text.Json.JsonSerializer.Serialize(new {
                schema = "anvl-job-membership-probe/1", worker_pid = worker, assigned, query_complete = true, members,
                flags = job.BasicLimitInformation.LimitFlags, active_process_limit = job.BasicLimitInformation.ActiveProcessLimit,
                process_memory_limit = job.ProcessMemoryLimit.ToUInt64(), job_memory_limit = job.JobMemoryLimit.ToUInt64()
            });
        } finally { Marshal.FreeHGlobal(memory); }
    }
    static object CommitSnapshot(string stage) {
        var job = QueryJob(CommitJob);
        PROCESS_MEMORY_COUNTERS_EX counters = new(); counters.cb = (uint)Marshal.SizeOf<PROCESS_MEMORY_COUNTERS_EX>();
        Check(GetProcessMemoryInfo(CommitTarget, ref counters, counters.cb), "GetProcessMemoryInfo(attempt)");
        int size = Marshal.SizeOf<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>(); IntPtr memory = Marshal.AllocHGlobal(size);
        try {
            Check(QueryInformationJobObject(CommitJob, 1, memory, (uint)size, IntPtr.Zero), "QueryJob(active members)");
            var members = Marshal.PtrToStructure<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>(memory);
            return new { stage, private_commit = counters.PrivateUsage.ToUInt64(),
                process_peak_commit = counters.PeakPagefileUsage.ToUInt64(),
                job_process_peak = job.PeakProcessMemoryUsed.ToUInt64(), job_peak = job.PeakJobMemoryUsed.ToUInt64(),
                active_processes = members.ActiveProcesses, flags = job.BasicLimitInformation.LimitFlags,
                active_process_limit = job.BasicLimitInformation.ActiveProcessLimit,
                process_memory_limit = job.ProcessMemoryLimit.ToUInt64(), job_memory_limit = job.JobMemoryLimit.ToUInt64() };
        } finally { Marshal.FreeHGlobal(memory); }
    }
    static void ObserveCommitAttempts() {
        Check(WaitForSingleObject(CommitTarget, 0) == 258, "Worker must remain live at EOF fence");
        if (IntPtr.Size != 8 || Marshal.SizeOf<MEMORY_BASIC_INFORMATION>() != 48)
            throw new InvalidDataException("Commit probe requires the current x64 layout.");
        var snapshots = new List<object> { CommitSnapshot("ready") };
        var blocks = new List<IntPtr>(); bool denied = false, oversizedAccepted = false;
        int deniedError = 0, oversizedError = 0, verified = 0;
        ulong oversizedBytes = 268435456UL + (ulong)Environment.SystemPageSize;
        try {
            for (int attempt = 0; attempt < 300; attempt++) {
                object before = CommitSnapshot("before-denial");
                IntPtr block = VirtualAllocEx(CommitTarget, IntPtr.Zero, (UIntPtr)1048576, 0x3000, 4);
                if (block == IntPtr.Zero) {
                    deniedError = Marshal.GetLastWin32Error(); denied = true;
                    snapshots.Add(before); snapshots.Add(CommitSnapshot("after-denial")); break;
                }
                blocks.Add(block);
                Check(VirtualQueryEx(CommitTarget, block, out var region,
                    (UIntPtr)(uint)Marshal.SizeOf<MEMORY_BASIC_INFORMATION>()).ToUInt64() == 48, "VirtualQueryEx(committed region)");
                if (region.BaseAddress != block || region.AllocationBase != block || region.State != 0x1000 ||
                    region.Type != 0x20000 || region.RegionSize.ToUInt64() != 1048576 || region.Protect != 4)
                    throw new InvalidDataException("Positive control is not a one-MiB committed private region.");
                verified++;
                if (blocks.Count == 1) snapshots.Add(CommitSnapshot("positive"));
            }
            IntPtr oversized = VirtualAllocEx(CommitTarget, IntPtr.Zero, (UIntPtr)oversizedBytes, 0x3000, 4);
            oversizedError = oversized == IntPtr.Zero ? Marshal.GetLastWin32Error() : 0;
            oversizedAccepted = oversized != IntPtr.Zero;
            if (oversizedAccepted) blocks.Add(oversized);
            snapshots.Add(CommitSnapshot("after-oversized"));
        } finally {
            foreach (IntPtr block in blocks)
                Check(VirtualFreeEx(CommitTarget, block, UIntPtr.Zero, 0x8000), "VirtualFreeEx(owned probe region)");
        }
        snapshots.Add(CommitSnapshot("released"));
        CommitAttemptEvidence = System.Text.Json.JsonSerializer.Serialize(new {
            schema = "anvl-commit-attempt-probe/1", successful_blocks = verified, verified_committed_regions = verified,
            payload_bytes = (ulong)verified * 1048576UL, allocation_denied = denied, denial_error = deniedError,
            oversized_bytes = oversizedBytes, oversized_accepted = oversizedAccepted, oversized_error = oversizedError,
            snapshots
        });
    }
'@
                $attemptSource = $measured.Replace('namespace Anvl.AdmissionMemory;', 'namespace Anvl.AdmissionAttempt;')
                $changes = @(
                    @('    const uint INHERIT = 1, STARTF_USESTDHANDLES = 0x100;', ($attemptDiagnostics + "`n    const uint INHERIT = 1, STARTF_USESTDHANDLES = 0x100;")),
                    @('(preflight ? "--preflight" : "--sealed-worker")', '(preflight ? "--preflight-measured" : "--sealed-worker")'),
                    @('record = ReadPreflight(writer', 'CommitTarget = process.hProcess; CommitJob = job; record = ReadPreflight(writer'),
                    @('var stdout = CapturePreflight(outputStream, remaining, cancellation);', 'var stdout = CapturePreflight(outputStream, remaining, cancellation, true);'),
                    @('CancellationTokenSource cancellation)', 'CancellationTokenSource cancellation, bool notifyFrame = false)'),
                    @('captured.Write(buffer, 0, count);', 'captured.Write(buffer, 0, count); if (notifyFrame && Array.IndexOf(buffer, (byte)10, 0, count) >= 0) CommitFrame.TrySetResult(true);'),
                    @('writer.Close();', $(if ($Membership) { 'await CommitFrame.Task.WaitAsync(cancellation.Token); ObserveMembership(); writer.Close();' } else { 'await CommitFrame.Task.WaitAsync(cancellation.Token); ObserveCommitAttempts(); writer.Close();' }))
                )
                foreach ($change in $changes) {
                    Assert ($attemptSource.Contains($change[0])) 'Commit observer anchor changed.'
                    $attemptSource = $attemptSource.Replace($change[0], $change[1])
                }
                if ($Membership) { Assert ($attemptSource.Contains('static void ObserveMembership()')) 'Job PID/exit-state observer is missing.' }
                Add-Type -TypeDefinition $attemptSource
                $report = [Anvl.AdmissionAttempt.WindowsSealedLauncher]::Preflight($profile, $probe, (Probe-Request escape))
                Assert ($report.WasAppContainer -and $report.WasInCreationJob -and $report.ExitCode -eq 0 -and $report.Records.Count -eq 1) 'Commit observer lost the contained EOF fence.'
                $terminal = $report.Records[0] | ConvertFrom-Json
                Assert ($terminal.schema -ceq 'anvl-host-preflight/0.1' -and $terminal.invocation_id -ceq 'admission-probe' -and $terminal.class -ceq 'accepted') 'Trusted probe terminal changed.'
                if ($Membership) {
                    $evidence = [Anvl.AdmissionAttempt.WindowsSealedLauncher]::MembershipEvidence | ConvertFrom-Json
                    Write-Host ('Windows Job membership evidence: ' + ($evidence | ConvertTo-Json -Depth 5 -Compress))
                    Assert ($evidence.schema -ceq 'anvl-job-membership-probe/1' -and $evidence.assigned -eq $evidence.members.Count -and $evidence.query_complete -eq $true) 'Job census was incomplete.'
                    foreach ($member in $evidence.members) { Assert ($member.query_error -eq 0 -and $member.in_job -eq $true) 'Job member identity/state could not be verified.' }
                    $running = @($evidence.members | Where-Object wait_result -EQ 258)
                    Assert ($running.Count -eq 1 -and $running[0].pid -eq $evidence.worker_pid) 'Job contains another executing process.'
                    Assert ($evidence.flags -eq 8968 -and $evidence.active_process_limit -eq 1 -and $evidence.process_memory_limit -eq 268435456 -and $evidence.job_memory_limit -eq 268435456) 'Membership observer lost fixed-policy readback.'
                }
                else {
                $evidence = [Anvl.AdmissionAttempt.WindowsSealedLauncher]::CommitAttemptEvidence | ConvertFrom-Json
                Write-Host ('Windows staged commit evidence: ' + ($evidence | ConvertTo-Json -Depth 5 -Compress))
                Assert ($evidence.schema -ceq 'anvl-commit-attempt-probe/1' -and $evidence.snapshots.Count -eq 6) 'Commit observer omitted before/after evidence.'
                Assert ($evidence.allocation_denied -eq $true -and $evidence.denial_error -gt 0 -and $evidence.successful_blocks -ge 128 -and $evidence.successful_blocks -lt 256) 'Direct commit pressure was not denied below the limit.'
                Assert ($evidence.verified_committed_regions -eq $evidence.successful_blocks -and $evidence.payload_bytes -eq $evidence.successful_blocks * 1048576) 'Committed-region positive controls disagree.'
                Assert ($evidence.oversized_bytes -gt 268435456 -and $evidence.oversized_accepted -eq $false -and $evidence.oversized_error -gt 0) 'Oversized direct commit unexpectedly succeeded.'
                # shortcut: ActiveProcesses includes rejected associations; add PID/exit-state census before reusing this stopped experiment.
                foreach ($snapshot in $evidence.snapshots) {
                    Assert ($snapshot.active_processes -eq 1 -and $snapshot.flags -eq 8968 -and $snapshot.active_process_limit -eq 1 -and $snapshot.process_memory_limit -eq 268435456 -and $snapshot.job_memory_limit -eq 268435456) 'Commit observer lost fixed-policy readback.'
                    Assert ($snapshot.private_commit -le 268435456 -and $snapshot.process_peak_commit -le 268435456) 'Native private commit exceeded the limit.'
                }
                $ready, $positive, $before, $after, $oversized, $released = $evidence.snapshots
                Assert ($ready.stage -ceq 'ready' -and $positive.stage -ceq 'positive' -and $before.stage -ceq 'before-denial' -and $after.stage -ceq 'after-denial' -and $oversized.stage -ceq 'after-oversized' -and $released.stage -ceq 'released') 'Commit observation order changed.'
                Assert ($positive.private_commit -ge $ready.private_commit + 1048576 -and $before.private_commit -ge $ready.private_commit + $evidence.payload_bytes -and $released.private_commit -eq $ready.private_commit) 'Positive commit/release measurements disagree.'
                Write-Host "Failed one-MiB attempt: Job peak delta=$($after.job_peak - $before.job_peak); native private commit delta=$($after.private_commit - $before.private_commit); native process peak delta=$($after.process_peak_commit - $before.process_peak_commit)."
                Write-Host "Failed oversized attempt: Job peak delta=$($oversized.job_peak - $after.job_peak); native private commit delta=$($oversized.private_commit - $after.private_commit); native process peak delta=$($oversized.process_peak_commit - $after.process_peak_commit). Original Job-peak assertion remains unchanged."
                }
            }
            if ($MemoryAccounting) {
            $report = [Anvl.AdmissionMemory.WindowsSealedLauncher]::Preflight($profile, $probe, (Probe-Request memory-accounting))
            Assert ($report.WasAppContainer -and $report.WasInCreationJob) 'Memory check missed creation-time containment.'
            $lines = $report.Records[0] -split "`n"
            Assert ($lines.Count -eq 2) 'Memory fixture omitted independent allocation counts.'
            $allocation = $lines[0] | ConvertFrom-Json
            $terminal = $lines[1] | ConvertFrom-Json
            $accounting = [Anvl.AdmissionMemory.WindowsSealedLauncher]::MemoryAccounting | ConvertFrom-Json
            Assert ($allocation.schema -ceq 'anvl-memory-probe/1' -and $allocation.invocation_id -ceq 'admission-probe') 'Memory fixture identity changed.'
            Assert ($allocation.allocation_denied -eq $true -and $allocation.successful_blocks -ge 128 -and $allocation.successful_blocks -lt 256) 'Allocation denial was not observed below the cap.'
            Assert ($allocation.attempted_blocks -eq $allocation.successful_blocks + 1 -and $allocation.payload_bytes -eq $allocation.successful_blocks * 1048576 -and $allocation.capacity_bytes -eq $allocation.payload_bytes) 'Allocation counts disagree.'
            Assert ($report.ExitCode -eq 2 -and $terminal.schema -ceq 'anvl-host-preflight/0.1' -and $terminal.invocation_id -ceq 'admission-probe' -and $terminal.class -ceq 'resource_exhausted') 'Memory pressure terminal changed.'
            Assert ($accounting.flags -eq 8968 -and $accounting.active_process_limit -eq 1 -and $accounting.process_memory_limit -eq 268435456 -and $accounting.job_memory_limit -eq 268435456) 'Configured Job limits changed.'
            Assert ($accounting.process_peak_commit -ge $allocation.payload_bytes -and $accounting.process_peak_commit -le 268435456) 'Independent process peak commit is inconsistent with allocation pressure.'
            Write-Host "Windows independent memory check: blocks=$($allocation.successful_blocks); denied=$($allocation.allocation_denied); payload=$($allocation.payload_bytes); process peak commit=$($accounting.process_peak_commit); Job peak=$($report.PeakJobMemoryBytes). Original Job-peak qualification assertion remains separate."
            }
        }
        if (-not $Containment) { return }
        $requestGenerator = Join-Path $repo 'target/debug/examples/request.exe'
        foreach ($scenario in @('echo','max')) {
            $request = (& $requestGenerator wasmi windows-admission $scenario)
            Assert ($LASTEXITCODE -eq 0) 'Request fixture failed.'
            if ($scenario -ceq 'max') { Assert ([Convert]::FromBase64String(($request | ConvertFrom-Json).module_base64).Length -eq 1048576) 'Maximum module fixture changed.' }
            $report = Invoke-SealedAdmission $worker $request
            Assert ($report.ExitCode -eq 0 -and ($report.Records[0] | ConvertFrom-Json).class -ceq 'accepted') 'Valid admission failed.'
            Assert ($report.PeakJobMemoryBytes -gt 0 -and $report.PeakJobMemoryBytes -lt 134217728 -and $report.ElapsedMilliseconds -lt 5000) 'Admission baseline lacks required memory/time headroom.'
            Write-Host "Windows $scenario admission: $($report.ElapsedMilliseconds)ms; peak committed $($report.PeakJobMemoryBytes) bytes."
        }
        $original = (& $requestGenerator wasmi windows-admission echo)
        foreach ($expected in @('protocol_violation','capability_denied','capability_revoked')) {
            $value = $original | ConvertFrom-Json
            switch ($expected) {
                protocol_violation { $value.module_base64 = 'AA==' }
                capability_denied { $value.grant.action = 'wrong' }
                capability_revoked { $value.revocations = @(@{lineage=$value.grant.lineage;through_generation=1}) }
            }
            $report = Invoke-SealedAdmission $worker ($value | ConvertTo-Json -Compress -Depth 8)
            $record = $report.Records[0] | ConvertFrom-Json
            Assert ($report.ExitCode -eq 2 -and $record.class -ceq $expected -and $record.invocation_id -ceq 'windows-admission') "Wrong admission projection: $expected"
        }
        $report = Invoke-SealedAdmission $probe (Probe-Request escape)
        Assert ($report.ExitCode -eq 0 -and ($report.Records[0] | ConvertFrom-Json).class -ceq 'accepted') 'Admission escape/child/environment control failed.'
        $report = Invoke-SealedAdmission $probe (Probe-Request memory)
        Write-Host "Windows protected memory diagnostic: exit $($report.ExitCode); peak committed $($report.PeakJobMemoryBytes) bytes."
        Assert ($report.ExitCode -eq 2 -and $report.PeakJobMemoryBytes -ge 134217728 -and $report.PeakJobMemoryBytes -le 268435456) 'Job memory ceiling did not bound allocation pressure.'
        Write-Host "Windows protected memory fault: peak committed $($report.PeakJobMemoryBytes) bytes."
        foreach ($mode in @('output','cpu','setup','crash','truncated')) {
            $failed = $false
            $clock = [Diagnostics.Stopwatch]::StartNew()
            try { $null = Invoke-SealedAdmission $probe (Probe-Request $mode) }
            catch { $failed = $true }
            Assert ($failed -and $clock.ElapsedMilliseconds -lt 8000) "Admission fault did not fail boundedly: $mode"
        }
        # Each missing creation attribute must be rejected before request bytes are written.
        $source = Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot 'WindowsSealedLauncher.cs')
        foreach ($attribute in @('JOB_LIST','SECURITY_CAPABILITIES')) {
            $ns = "Anvl.AdmissionMutation.$attribute"
            $mutated = $source.Replace('namespace Anvl.RestrictedHost;', "namespace $ns;")
            $pattern = '(?m)^\s*Attribute\(attributes, ATTR_' + $attribute + ',.*;\r?$'
            $mutated = [regex]::Replace($mutated, $pattern, '')
            Add-Type -TypeDefinition $mutated
            $type = "$ns.WindowsSealedLauncher" -as [type]
            $failed = $false
            try { $null = $type.GetMethod('Preflight').Invoke($null, @($profile,$worker,$original)) }
            catch { $failed = $true }
            Assert $failed "Missing $attribute had a fallback."
        }
        Write-Host 'Windows contained admission: 14 native/configuration controls passed; every launch verifies Job emptiness during cleanup.'
    }
    finally {
        $resolved = [IO.Path]::GetFullPath($staging)
        $containerFolder = [IO.Path]::GetFullPath([Anvl.RestrictedHost.WindowsSealedLauncher]::ProfileFolder($sid))
        if (-not $resolved.StartsWith($containerFolder + [IO.Path]::DirectorySeparatorChar, [StringComparison]::OrdinalIgnoreCase)) { throw 'Invalid staging cleanup target.' }
        # A terminated worker's staged image can remain temporarily locked; never ignore cleanup failure.
        $cleanupClock = [Diagnostics.Stopwatch]::StartNew()
        while ($true) {
            try { Remove-Item -LiteralPath $resolved -Recurse -Force -ErrorAction Stop; break }
            catch {
                if (($_.Exception -isnot [IO.IOException] -and $_.Exception -isnot [UnauthorizedAccessException]) -or $cleanupClock.ElapsedMilliseconds -ge 5000) { throw }
                Start-Sleep -Milliseconds 100
            }
        }
        Assert (-not (Test-Path -LiteralPath $resolved)) 'Staging cleanup left files.'
        Write-Host "Windows staging cleanup: $($cleanupClock.ElapsedMilliseconds)ms; completed."
        [Anvl.RestrictedHost.WindowsSealedLauncher]::RemoveProfile($profile)
    }
}
