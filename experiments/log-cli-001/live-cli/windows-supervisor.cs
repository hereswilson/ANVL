#nullable enable
using System;
using System.ComponentModel;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

namespace Anvl.LogCli;

// Private bootstrap supervisor. A process report is NOT an ANVL completion.
public sealed class ProcessReport
{
    public uint ProcessId { get; init; }
    public uint ExitCode { get; init; }
    public bool DeadlineExceeded { get; init; }
    public bool Reaped { get; init; }
    public ulong PeakJobCommitBytes { get; init; }
    public ulong PeakProcessCommitBytes { get; init; }
    public long ElapsedMilliseconds { get; init; }
}

public static class WindowsSupervisor
{
    const uint Limits = 0x8 | 0x100 | 0x200 | 0x2000; // active=1, process/job commit, kill-on-close
    const uint Timeout = 258, CleanupMs = 5000;

    public static ProcessReport Run(string executable, string[] arguments,
        IntPtr input, IntPtr output, IntPtr error, ulong memoryBytes, uint deadlineMs,
        string? workingDirectory = null)
    {
        if (!OperatingSystem.IsWindows() || IntPtr.Size != 8)
            throw new PlatformNotSupportedException("LOG supervisor requires 64-bit Windows");
        if (!Path.IsPathFullyQualified(executable) || executable.Contains('\0') ||
            memoryBytes == 0 || deadlineMs == 0 || deadlineMs == uint.MaxValue ||
            input.ToInt64() <= 0 || output.ToInt64() <= 0 || error.ToInt64() <= 0)
            throw new ArgumentException("Invalid worker, handles or explicit limits");
        if (workingDirectory != null && (!Path.IsPathFullyQualified(workingDirectory) || workingDirectory.Contains('\0')))
            throw new ArgumentException("Invalid explicit working directory");
        var command = new StringBuilder(Quote(executable));
        foreach (string argument in arguments) command.Append(' ').Append(Quote(argument));
        if (command.Length >= 32767) throw new ArgumentException("Worker command line too long");

        IntPtr job = IntPtr.Zero, attributes = IntPtr.Zero, handleList = IntPtr.Zero,
            jobList = IntPtr.Zero, environment = IntPtr.Zero;
        var handles = new IntPtr[3];
        PROCESS_INFORMATION process = default;
        bool attributesInitialized = false, reaped = false;
        var clock = new Stopwatch();
        try
        {
            job = CreateJobObjectW(IntPtr.Zero, null);
            Check(job != IntPtr.Zero, "CreateJobObject");
            var limits = new EXTENDED_LIMITS();
            limits.Basic.LimitFlags = Limits;
            limits.Basic.ActiveProcessLimit = 1;
            limits.ProcessMemoryLimit = limits.JobMemoryLimit = (UIntPtr)memoryBytes;
            SetJob(job, limits);
            var installed = Query<EXTENDED_LIMITS>(job, 9);
            if (installed.Basic.LimitFlags != Limits || installed.Basic.ActiveProcessLimit != 1 ||
                installed.ProcessMemoryLimit.ToUInt64() != memoryBytes || installed.JobMemoryLimit.ToUInt64() != memoryBytes)
                throw new InvalidOperationException("Required job limits not installed");

            // Duplicate only the selected streams. Never alter caller ownership or
            // inherit a job handle; kill-on-close must survive a launcher crash.
            IntPtr self = GetCurrentProcess();
            IntPtr[] originals = { input, output, error };
            for (int index = 0; index < handles.Length; index++)
                Check(DuplicateHandle(self, originals[index], self, out handles[index], 0, true, 2), "DuplicateHandle(stdio)");
            UIntPtr bytes = UIntPtr.Zero;
            InitializeProcThreadAttributeList(IntPtr.Zero, 2, 0, ref bytes);
            if (bytes == UIntPtr.Zero) throw new Win32Exception(Marshal.GetLastWin32Error(), "Attribute size");
            attributes = Marshal.AllocHGlobal(checked((int)bytes.ToUInt64()));
            Check(InitializeProcThreadAttributeList(attributes, 2, 0, ref bytes), "InitializeProcThreadAttributeList");
            attributesInitialized = true;
            handleList = Marshal.AllocHGlobal(IntPtr.Size * 3);
            for (int index = 0; index < handles.Length; index++)
                Marshal.WriteIntPtr(handleList, index * IntPtr.Size, handles[index]);
            jobList = Marshal.AllocHGlobal(IntPtr.Size);
            Marshal.WriteIntPtr(jobList, job);
            Attribute(attributes, 131074, handleList, IntPtr.Size * 3);
            Attribute(attributes, 131085, jobList, IntPtr.Size);
            var startup = new STARTUPINFOEX();
            startup.Info.cb = (uint)Marshal.SizeOf<STARTUPINFOEX>();
            startup.Info.dwFlags = 0x100;
            startup.Info.hStdInput = handles[0];
            startup.Info.hStdOutput = handles[1];
            startup.Info.hStdError = handles[2];
            startup.Attributes = attributes;
            // No inherited environment secrets or loader overrides. This is resource
            // containment, not AppContainer/filesystem/network sandbox isolation.
            string windows = Environment.GetFolderPath(Environment.SpecialFolder.Windows);
            environment = Marshal.StringToHGlobalUni($"SystemRoot={windows}\0");
            clock.Start();
            Check(CreateProcessW(executable, command, IntPtr.Zero, IntPtr.Zero, true,
                0x00080000 | 0x08000000 | 0x400 | 0x4, // extended, hidden, Unicode, suspended
                environment, workingDirectory ?? Path.GetDirectoryName(executable), ref startup, out process), "CreateProcessW");
            Check(IsProcessInJob(process.hProcess, job, out bool inJob), "IsProcessInJob");
            if (!inJob) throw new InvalidOperationException("Worker absent from creation-time job");
            for (int index = 0; index < handles.Length; index++) Close(ref handles[index]);
            bool timedOut = clock.ElapsedMilliseconds >= deadlineMs;
            if (!timedOut)
            {
                Check(ResumeThread(process.hThread) == 1, "ResumeThread");
                uint remaining = checked((uint)Math.Max(0, (long)deadlineMs - clock.ElapsedMilliseconds));
                uint wait = WaitForSingleObject(process.hProcess, remaining);
                if (wait != 0 && wait != Timeout) Check(false, "WaitForSingleObject");
                timedOut = wait == Timeout;
            }
            if (timedOut) Check(TerminateJobObject(job, 124), "TerminateJobObject(deadline)");
            ConfirmReaped(process.hProcess, job);
            reaped = true;
            Check(GetExitCodeProcess(process.hProcess, out uint exitCode), "GetExitCodeProcess");
            // Capture before closing the job. These counters are not RSS or a proof
            // that a zero-exit worker validated/fully flushed its ANVL result.
            var accounting = Query<EXTENDED_LIMITS>(job, 9);
            return new ProcessReport {
                ProcessId = process.dwProcessId, ExitCode = exitCode, DeadlineExceeded = timedOut,
                Reaped = true, PeakJobCommitBytes = accounting.PeakJobMemoryUsed.ToUInt64(),
                PeakProcessCommitBytes = accounting.PeakProcessMemoryUsed.ToUInt64(),
                ElapsedMilliseconds = clock.ElapsedMilliseconds
            };
        }
        catch (Exception failure)
        {
            if (process.hProcess != IntPtr.Zero) failure.Data["worker_pid"] = process.dwProcessId;
            throw;
        }
        finally
        {
            try
            {
                // Includes suspended-child membership/verification/resume failures.
                // Report no success if termination or reaping cannot be confirmed.
                if (process.hProcess != IntPtr.Zero && !reaped)
                {
                    bool jobTerminated = TerminateJobObject(job, 125);
                    int terminationError = Marshal.GetLastWin32Error();
                    // The process can exit between the check and TerminateProcess.
                    // A failed membership check may also mean this job never owned it.
                    if (WaitForSingleObject(process.hProcess, 0) != 0 &&
                        !TerminateProcess(process.hProcess, 125) &&
                        WaitForSingleObject(process.hProcess, CleanupMs) != 0)
                        throw new InvalidOperationException("Worker termination unconfirmed");
                    ConfirmReaped(process.hProcess, job);
                    if (!jobTerminated) throw new Win32Exception(terminationError, "TerminateJobObject(cleanup)");
                }
            }
            finally
            {
                Close(ref process.hThread); Close(ref process.hProcess);
                foreach (IntPtr handle in handles) if (handle != IntPtr.Zero) CloseHandle(handle);
                if (attributesInitialized) DeleteProcThreadAttributeList(attributes);
                Free(ref attributes); Free(ref handleList); Free(ref jobList); Free(ref environment);
                Close(ref job);
            }
        }
    }

    static void ConfirmReaped(IntPtr process, IntPtr job)
    {
        var cleanup = Stopwatch.StartNew();
        if (WaitForSingleObject(process, CleanupMs) != 0)
            throw new InvalidOperationException("Worker reaping unconfirmed");
        while (Query<BASIC_ACCOUNTING>(job, 1).ActiveProcesses != 0)
        {
            if (cleanup.ElapsedMilliseconds >= CleanupMs)
                throw new InvalidOperationException("Job still contains active processes");
            Thread.Sleep(5);
        }
    }

    static string Quote(string argument)
    {
        if (argument.Contains('\0')) throw new ArgumentException("NUL in worker argument");
        var result = new StringBuilder("\"");
        int slashes = 0;
        foreach (char character in argument)
        {
            if (character == '\\') { slashes++; continue; }
            result.Append('\\', character == '"' ? checked(slashes * 2 + 1) : slashes);
            result.Append(character); slashes = 0;
        }
        return result.Append('\\', checked(slashes * 2)).Append('"').ToString();
    }

    static void SetJob(IntPtr job, EXTENDED_LIMITS limits)
    {
        int size = Marshal.SizeOf<EXTENDED_LIMITS>();
        IntPtr memory = Marshal.AllocHGlobal(size);
        try { Marshal.StructureToPtr(limits, memory, false); Check(SetInformationJobObject(job, 9, memory, (uint)size), "SetInformationJobObject"); }
        finally { Marshal.FreeHGlobal(memory); }
    }
    static T Query<T>(IntPtr job, int kind) where T : struct
    {
        int size = Marshal.SizeOf<T>(); IntPtr memory = Marshal.AllocHGlobal(size);
        try { Check(QueryInformationJobObject(job, kind, memory, (uint)size, IntPtr.Zero), "QueryInformationJobObject"); return Marshal.PtrToStructure<T>(memory); }
        finally { Marshal.FreeHGlobal(memory); }
    }
    static void Attribute(IntPtr attributes, uint kind, IntPtr value, int bytes) =>
        Check(UpdateProcThreadAttribute(attributes, 0, (UIntPtr)kind, value, (UIntPtr)(uint)bytes, IntPtr.Zero, IntPtr.Zero), "UpdateProcThreadAttribute");
    static void Check(bool condition, string operation) { if (!condition) throw new Win32Exception(Marshal.GetLastWin32Error(), operation); }
    static void Close(ref IntPtr value) { if (value != IntPtr.Zero) { CloseHandle(value); value = IntPtr.Zero; } }
    static void Free(ref IntPtr value) { if (value != IntPtr.Zero) { Marshal.FreeHGlobal(value); value = IntPtr.Zero; } }

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)] struct STARTUPINFO { public uint cb; public IntPtr lpReserved, lpDesktop, lpTitle; public uint dwX,dwY,dwXSize,dwYSize,dwXCountChars,dwYCountChars,dwFillAttribute,dwFlags; public ushort wShowWindow,cbReserved2; public IntPtr lpReserved2,hStdInput,hStdOutput,hStdError; }
    [StructLayout(LayoutKind.Sequential)] struct STARTUPINFOEX { public STARTUPINFO Info; public IntPtr Attributes; }
    [StructLayout(LayoutKind.Sequential)] struct PROCESS_INFORMATION { public IntPtr hProcess,hThread; public uint dwProcessId,dwThreadId; }
    [StructLayout(LayoutKind.Sequential)] struct BASIC_LIMITS { public long PerProcessUserTimeLimit,PerJobUserTimeLimit; public uint LimitFlags; public UIntPtr MinimumWorkingSetSize,MaximumWorkingSetSize; public uint ActiveProcessLimit; public UIntPtr Affinity; public uint PriorityClass,SchedulingClass; }
    [StructLayout(LayoutKind.Sequential)] struct IO_COUNTERS { public ulong ReadOperationCount,WriteOperationCount,OtherOperationCount,ReadTransferCount,WriteTransferCount,OtherTransferCount; }
    [StructLayout(LayoutKind.Sequential)] struct EXTENDED_LIMITS { public BASIC_LIMITS Basic; public IO_COUNTERS IoInfo; public UIntPtr ProcessMemoryLimit,JobMemoryLimit,PeakProcessMemoryUsed,PeakJobMemoryUsed; }
    [StructLayout(LayoutKind.Sequential)] struct BASIC_ACCOUNTING { public long TotalUserTime,TotalKernelTime,ThisPeriodTotalUserTime,ThisPeriodTotalKernelTime; public uint TotalPageFaultCount,TotalProcesses,ActiveProcesses,TotalTerminatedProcesses; }

    [DllImport("kernel32.dll")] static extern IntPtr GetCurrentProcess();
    [DllImport("kernel32.dll", SetLastError=true)] static extern bool DuplicateHandle(IntPtr source, IntPtr handle, IntPtr target, out IntPtr duplicate, uint access, bool inherit, uint options);
    [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)] static extern IntPtr CreateJobObjectW(IntPtr attributes, string? name);
    [DllImport("kernel32.dll", SetLastError=true)] static extern bool SetInformationJobObject(IntPtr job, int kind, IntPtr info, uint length);
    [DllImport("kernel32.dll", SetLastError=true)] static extern bool QueryInformationJobObject(IntPtr job, int kind, IntPtr info, uint length, IntPtr returned);
    [DllImport("kernel32.dll", SetLastError=true)] static extern bool TerminateJobObject(IntPtr job, uint code);
    [DllImport("kernel32.dll", SetLastError=true)] static extern bool TerminateProcess(IntPtr process, uint code);
    [DllImport("kernel32.dll", SetLastError=true)] static extern bool IsProcessInJob(IntPtr process, IntPtr job, out bool result);
    [DllImport("kernel32.dll", SetLastError=true)] static extern bool InitializeProcThreadAttributeList(IntPtr list, int count, uint flags, ref UIntPtr size);
    [DllImport("kernel32.dll")] static extern void DeleteProcThreadAttributeList(IntPtr list);
    [DllImport("kernel32.dll", SetLastError=true)] static extern bool UpdateProcThreadAttribute(IntPtr list, uint flags, UIntPtr attribute, IntPtr value, UIntPtr size, IntPtr previous, IntPtr returned);
    [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true)] static extern bool CreateProcessW(string application, StringBuilder command, IntPtr processAttributes, IntPtr threadAttributes, bool inherit, uint flags, IntPtr environment, string? directory, ref STARTUPINFOEX startup, out PROCESS_INFORMATION process);
    [DllImport("kernel32.dll", SetLastError=true)] static extern uint ResumeThread(IntPtr thread);
    [DllImport("kernel32.dll", SetLastError=true)] static extern uint WaitForSingleObject(IntPtr handle, uint milliseconds);
    [DllImport("kernel32.dll", SetLastError=true)] static extern bool GetExitCodeProcess(IntPtr process, out uint code);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr handle);
}
