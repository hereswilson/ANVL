#nullable enable
using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using Microsoft.Win32.SafeHandles;

namespace Anvl.RestrictedHost;

public sealed class LaunchReport
{
    public required string AppContainerSid { get; init; }
    public required string[] Records { get; init; }
    public required bool WasAppContainer { get; init; }
    public required bool WasInCreationJob { get; init; }
    public required int ExitCode { get; init; }
    public required long PeakJobMemoryBytes { get; init; }
    public required long ElapsedMilliseconds { get; init; }
}

public sealed class SupervisorFailure : Exception
{
    public required string Class { get; init; }
    public required bool WasAppContainer { get; init; }
    public required bool WasInCreationJob { get; init; }
    public required int[] EffectPrefix { get; init; }
    public required long PeakJobMemoryBytes { get; init; }
    public required long ElapsedMilliseconds { get; init; }
}

public static class WindowsSealedLauncher
{
    const uint INHERIT = 1, STARTF_USESTDHANDLES = 0x100;
    const uint EXTENDED_STARTUPINFO_PRESENT = 0x00080000, CREATE_NO_WINDOW = 0x08000000, CREATE_UNICODE_ENVIRONMENT = 0x400;
    const uint ATTR_HANDLE_LIST = 131074, ATTR_SECURITY_CAPABILITIES = 131081, ATTR_JOB_LIST = 131085, ATTR_CHILD_POLICY = 131086;
    const uint JOB_ACTIVE_PROCESS = 0x8, JOB_PROCESS_MEMORY = 0x100, JOB_MEMORY = 0x200, JOB_KILL_ON_CLOSE = 0x2000;
    const uint CPU_ENABLE = 1, CPU_HARD_CAP = 4;
    const int JOB_EXTENDED_LIMITS = 9, JOB_CPU_RATE = 15;
    const int TOKEN_QUERY = 0x8, TOKEN_IS_APP_CONTAINER = 29;
    const int ALREADY_EXISTS = unchecked((int)0x800700B7);

    public static string EnsureProfile(string name)
    {
        IntPtr sid;
        int hr = CreateAppContainerProfile(name, name, "ANVL disposable no-capability worker", IntPtr.Zero, 0, out sid);
        if (hr == ALREADY_EXISTS) hr = DeriveAppContainerSidFromAppContainerName(name, out sid);
        CheckHr(hr, "AppContainer profile");
        try { return SidString(sid); } finally { LocalFree(sid); }
    }

    public static void RemoveProfile(string name)
    {
        int hr = DeleteAppContainerProfile(name);
        if (hr < 0 && hr != unchecked((int)0x80070002)) CheckHr(hr, "DeleteAppContainerProfile");
    }

    public static string ProfileFolder(string sid) => AppContainerFolder(sid);

    // Diagnostic only: trusted, no-guest executable and AppContainer attribute.
    // This never substitutes for Run's three required creation-time attributes.
    public static int DiagnosticAppContainerSmoke(string profileName, string executable, bool creationJob, bool childPolicy)
    {
        IntPtr sid = IntPtr.Zero, list = IntPtr.Zero, securityMemory = IntPtr.Zero, environment = IntPtr.Zero, job = IntPtr.Zero, jobMemory = IntPtr.Zero, childMemory = IntPtr.Zero;
        PROCESS_INFORMATION process = default;
        try
        {
            CheckHr(DeriveAppContainerSidFromAppContainerName(profileName, out sid), "DeriveAppContainerSid");
            int count = 1 + (creationJob ? 1 : 0) + (childPolicy ? 1 : 0);
            UIntPtr size = UIntPtr.Zero; InitializeProcThreadAttributeList(IntPtr.Zero, count, 0, ref size);
            list = Marshal.AllocHGlobal(checked((int)size.ToUInt64()));
            Check(InitializeProcThreadAttributeList(list, count, 0, ref size), "InitializeProcThreadAttributeList(smoke)");
            SECURITY_CAPABILITIES security = new() { AppContainerSid = sid };
            securityMemory = Marshal.AllocHGlobal(Marshal.SizeOf<SECURITY_CAPABILITIES>()); Marshal.StructureToPtr(security, securityMemory, false);
            Attribute(list, ATTR_SECURITY_CAPABILITIES, securityMemory, (UIntPtr)(uint)Marshal.SizeOf<SECURITY_CAPABILITIES>());
            if (creationJob) { job = CreateJobObjectW(IntPtr.Zero, null); Check(job != IntPtr.Zero, "CreateJobObject(smoke)"); ConfigureJob(job); jobMemory = Marshal.AllocHGlobal(IntPtr.Size); Marshal.WriteIntPtr(jobMemory, job); Attribute(list, ATTR_JOB_LIST, jobMemory, (UIntPtr)(uint)IntPtr.Size); }
            if (childPolicy) { childMemory = Marshal.AllocHGlobal(sizeof(uint)); Marshal.WriteInt32(childMemory, 1); Attribute(list, ATTR_CHILD_POLICY, childMemory, (UIntPtr)sizeof(uint)); }
            string windows = Environment.GetFolderPath(Environment.SpecialFolder.Windows);
            string data = AppContainerFolder(SidString(sid)); string temp = Path.Combine(data, "Temp"); Directory.CreateDirectory(temp);
            environment = Marshal.StringToHGlobalUni($"LOCALAPPDATA={data}\0PATH={Path.Combine(windows, "System32")};{windows}\0SystemRoot={windows}\0TEMP={temp}\0TMP={temp}\0WINDIR={windows}\0");
            STARTUPINFOEXW startup = new(); startup.StartupInfo.cb = (uint)Marshal.SizeOf<STARTUPINFOEXW>(); startup.lpAttributeList = list;
            StringBuilder command = new($"\"{executable}\"");
            Check(CreateProcessW(executable, command, IntPtr.Zero, IntPtr.Zero, false, EXTENDED_STARTUPINFO_PRESENT | CREATE_NO_WINDOW | CREATE_UNICODE_ENVIRONMENT, environment, Path.GetDirectoryName(executable), ref startup, out process), "CreateProcessW(smoke)");
            Check(WaitForSingleObject(process.hProcess, 5000) == 0, "WaitForSingleObject(smoke)");
            Check(GetExitCodeProcess(process.hProcess, out uint code), "GetExitCodeProcess(smoke)"); return unchecked((int)code);
        }
        finally
        {
            Close(ref process.hThread); Close(ref process.hProcess);
            if (list != IntPtr.Zero) { DeleteProcThreadAttributeList(list); Marshal.FreeHGlobal(list); }
            Free(ref securityMemory); Free(ref environment); Free(ref jobMemory); Free(ref childMemory); Close(ref job); if (sid != IntPtr.Zero) LocalFree(sid);
        }
    }

    public static LaunchReport Run(string profileName, string workerPath, string request, long revokeAfterEffect)
    {
        if (!File.Exists(workerPath)) throw new FileNotFoundException("Worker is absent", workerPath);
        IntPtr sid;
        CheckHr(DeriveAppContainerSidFromAppContainerName(profileName, out sid), "DeriveAppContainerSid");
        IntPtr job = IntPtr.Zero, attributes = IntPtr.Zero, handlesMemory = IntPtr.Zero, jobMemory = IntPtr.Zero,
            securityMemory = IntPtr.Zero, environmentMemory = IntPtr.Zero, childInput = IntPtr.Zero, parentInput = IntPtr.Zero,
            parentOutput = IntPtr.Zero, childOutput = IntPtr.Zero;
        PROCESS_INFORMATION process = default;
        bool inJob = false, appContainer = false;
        Stopwatch? stopwatch = null;
        var effectPrefix = new List<int>();
        try
        {
            job = CreateJobObjectW(IntPtr.Zero, null);
            Check(job != IntPtr.Zero, "CreateJobObject");
            ConfigureJob(job);
            SECURITY_ATTRIBUTES inheritable = new() { nLength = Marshal.SizeOf<SECURITY_ATTRIBUTES>(), bInheritHandle = true };
            Check(CreatePipe(out childInput, out parentInput, ref inheritable, 0), "CreatePipe(stdin)");
            Check(CreatePipe(out parentOutput, out childOutput, ref inheritable, 0), "CreatePipe(stdout)");
            Check(SetHandleInformation(parentInput, INHERIT, 0), "SetHandleInformation(stdin)");
            Check(SetHandleInformation(parentOutput, INHERIT, 0), "SetHandleInformation(stdout)");

            UIntPtr size = UIntPtr.Zero;
            InitializeProcThreadAttributeList(IntPtr.Zero, 3, 0, ref size);
            attributes = Marshal.AllocHGlobal(checked((int)size.ToUInt64()));
            Check(InitializeProcThreadAttributeList(attributes, 3, 0, ref size), "InitializeProcThreadAttributeList");
            handlesMemory = Marshal.AllocHGlobal(IntPtr.Size * 2);
            Marshal.WriteIntPtr(handlesMemory, 0, childInput); Marshal.WriteIntPtr(handlesMemory, IntPtr.Size, childOutput);
            jobMemory = Marshal.AllocHGlobal(IntPtr.Size); Marshal.WriteIntPtr(jobMemory, job);
            SECURITY_CAPABILITIES security = new() { AppContainerSid = sid, Capabilities = IntPtr.Zero, CapabilityCount = 0, Reserved = 0 };
            securityMemory = Marshal.AllocHGlobal(Marshal.SizeOf<SECURITY_CAPABILITIES>()); Marshal.StructureToPtr(security, securityMemory, false);
            Attribute(attributes, ATTR_HANDLE_LIST, handlesMemory, (UIntPtr)(uint)(IntPtr.Size * 2));
            Attribute(attributes, ATTR_JOB_LIST, jobMemory, (UIntPtr)(uint)IntPtr.Size);
            Attribute(attributes, ATTR_SECURITY_CAPABILITIES, securityMemory, (UIntPtr)(uint)Marshal.SizeOf<SECURITY_CAPABILITIES>());

            STARTUPINFOEXW startup = new();
            startup.StartupInfo.cb = (uint)Marshal.SizeOf<STARTUPINFOEXW>();
            startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
            startup.StartupInfo.hStdInput = childInput; startup.StartupInfo.hStdOutput = childOutput; startup.StartupInfo.hStdError = childOutput;
            startup.lpAttributeList = attributes;
            StringBuilder command = new($"\"{workerPath}\" --sealed-worker");
            string windows = Environment.GetFolderPath(Environment.SpecialFolder.Windows);
            string containerData = AppContainerFolder(SidString(sid));
            string containerTemp = Path.Combine(containerData, "Temp");
            Directory.CreateDirectory(containerTemp);
            environmentMemory = Marshal.StringToHGlobalUni(
                $"LOCALAPPDATA={containerData}\0PATH={Path.Combine(windows, "System32")};{windows}\0" +
                $"SystemRoot={windows}\0TEMP={containerTemp}\0TMP={containerTemp}\0WINDIR={windows}\0");
            stopwatch = Stopwatch.StartNew();
            Check(CreateProcessW(workerPath, command, IntPtr.Zero, IntPtr.Zero, true,
                EXTENDED_STARTUPINFO_PRESENT | CREATE_NO_WINDOW | CREATE_UNICODE_ENVIRONMENT,
                environmentMemory, Path.GetDirectoryName(workerPath), ref startup, out process), "CreateProcessW");
            Close(ref childInput); Close(ref childOutput);

            Check(IsProcessInJob(process.hProcess, job, out inJob), "IsProcessInJob");
            appContainer = IsAppContainer(process.hProcess);
            using FileStream inputStream = new(new SafeFileHandle(parentInput, false), FileAccess.Write);
            using StreamWriter writer = new(inputStream, new UTF8Encoding(false)) { AutoFlush = true };
            using FileStream outputStream = new(new SafeFileHandle(parentOutput, false), FileAccess.Read);
            using StreamReader reader = new(outputStream, new UTF8Encoding(false), false, 4096, true);
            bool probeRequest;
            string? probeMode;
            using (var requestDocument = System.Text.Json.JsonDocument.Parse(request))
            {
                probeRequest = requestDocument.RootElement.GetProperty("schema").GetString() == "anvl-sandbox-probe/1";
                probeMode = probeRequest ? requestDocument.RootElement.GetProperty("mode").GetString() : null;
            }
            writer.WriteLine(request);
            var records = new List<string>();
            string? line = ReadLine(reader, 5000, job, "setup_deadline");
            if (line == null) { WaitForSingleObject(process.hProcess, 1000); GetExitCodeProcess(process.hProcess, out uint earlyExit); throw new InvalidDataException($"Worker closed before ready: 0x{earlyExit:x8}"); }
            using (var readyDocument = System.Text.Json.JsonDocument.Parse(line))
            {
                var ready = readyDocument.RootElement;
                CheckRecordShape(ready);
                if (ready.GetProperty("kind").GetString() != "ready" || ready.GetProperty("sequence").GetInt64() != 0 ||
                    ready.GetProperty("value").ValueKind != System.Text.Json.JsonValueKind.Null || ready.GetProperty("class").ValueKind != System.Text.Json.JsonValueKind.Null ||
                    ready.GetProperty("execution").ValueKind != System.Text.Json.JsonValueKind.Null)
                    throw new InvalidDataException("protocol_violation: ready record");
            }
            records.Add(line);
            using var firstDocument = System.Text.Json.JsonDocument.Parse(line);
            int workerPid = firstDocument.RootElement.GetProperty("pid").GetInt32();
            string workerInvocation = firstDocument.RootElement.GetProperty("invocation_id").GetString() ?? "";
            if (workerPid <= 0 || workerInvocation.Length == 0) throw new InvalidDataException("protocol_violation: ready identity");
            if (probeRequest)
                writer.WriteLine($"{{\"schema\":\"anvl-host-control/0.1\",\"invocation_id\":{System.Text.Json.JsonSerializer.Serialize(workerInvocation)},\"kind\":\"continue\",\"sequence\":0}}");
            long outputBytes = Encoding.UTF8.GetByteCount(line) + 1;
            long effects = 0;
            while (true)
            {
                int remaining = (int)Math.Max(1, 1000 - stopwatch.ElapsedMilliseconds);
                try { line = ReadLine(reader, remaining, job, "deadline_exceeded"); }
                catch (TimeoutException)
                {
                    var deadlineAccounting = QueryJob(job);
                    throw new SupervisorFailure { Class = "deadline_exceeded", WasAppContainer = appContainer,
                        WasInCreationJob = inJob, EffectPrefix = effectPrefix.ToArray(),
                        PeakJobMemoryBytes = checked((long)deadlineAccounting.PeakJobMemoryUsed.ToUInt64()),
                        ElapsedMilliseconds = stopwatch.ElapsedMilliseconds };
                }
                if (line == null)
                {
                    WaitForSingleObject(process.hProcess, 1000);
                    var exitAccounting = QueryJob(job);
                    long peak = checked((long)exitAccounting.PeakJobMemoryUsed.ToUInt64());
                    throw new SupervisorFailure { Class = probeMode == "memory" && peak >= 128L * 1024 * 1024 ? "resource_exhausted" : "worker_crash",
                        WasAppContainer = appContainer, WasInCreationJob = inJob, EffectPrefix = effectPrefix.ToArray(),
                        PeakJobMemoryBytes = peak, ElapsedMilliseconds = stopwatch.ElapsedMilliseconds };
                }
                outputBytes += Encoding.UTF8.GetByteCount(line) + 1;
                if (outputBytes > 65536)
                {
                    TerminateJobObject(job, 124);
                    var outputAccounting = QueryJob(job);
                    throw new SupervisorFailure { Class = "resource_exhausted", WasAppContainer = appContainer,
                        WasInCreationJob = inJob, EffectPrefix = effectPrefix.ToArray(),
                        PeakJobMemoryBytes = checked((long)outputAccounting.PeakJobMemoryUsed.ToUInt64()),
                        ElapsedMilliseconds = stopwatch.ElapsedMilliseconds };
                }
                records.Add(line);
                using var document = System.Text.Json.JsonDocument.Parse(line);
                var root = document.RootElement;
                CheckRecordShape(root);
                if (root.GetProperty("pid").GetInt32() != workerPid || root.GetProperty("invocation_id").GetString() != workerInvocation)
                    throw new InvalidDataException("protocol_violation: worker identity changed");
                string kind = root.GetProperty("kind").GetString() ?? "";
                if (kind == "final")
                {
                    if (root.GetProperty("sequence").GetInt64() != effects + 1 || root.GetProperty("value").ValueKind != System.Text.Json.JsonValueKind.Null)
                        throw new InvalidDataException("protocol_violation: final sequence");
                    break;
                }
                if (kind != "effect") { TerminateJobObject(job, 125); throw new InvalidDataException("protocol_violation: unknown record"); }
                long sequence = root.GetProperty("sequence").GetInt64();
                effects++;
                if (sequence != effects || root.GetProperty("value").GetInt32() is < 0 or > 255 ||
                    root.GetProperty("class").ValueKind != System.Text.Json.JsonValueKind.Null || root.GetProperty("execution").ValueKind != System.Text.Json.JsonValueKind.Null)
                    throw new InvalidDataException("protocol_violation: effect record");
                effectPrefix.Add(root.GetProperty("value").GetInt32());
                string invocation = root.GetProperty("invocation_id").GetString() ?? "";
                if (revokeAfterEffect != -2)
                {
                    string control = revokeAfterEffect == -3 ? "cancel" : sequence == revokeAfterEffect ? "revoke" : "continue";
                    writer.WriteLine($"{{\"schema\":\"anvl-host-control/0.1\",\"invocation_id\":{System.Text.Json.JsonSerializer.Serialize(invocation)},\"kind\":\"{control}\",\"sequence\":{sequence}}}");
                }
            }
            Check(WaitForSingleObject(process.hProcess, 1000) == 0, "WaitForSingleObject");
            Check(GetExitCodeProcess(process.hProcess, out uint exitCode), "GetExitCodeProcess");
            string trailing = reader.ReadToEnd();
            if (trailing.Length != 0) throw new InvalidDataException("protocol_violation: output after final");
            var accounting = QueryJob(job);
            return new LaunchReport { AppContainerSid = SidString(sid), Records = records.ToArray(), WasAppContainer = appContainer,
                WasInCreationJob = inJob, ExitCode = unchecked((int)exitCode), PeakJobMemoryBytes = checked((long)accounting.PeakJobMemoryUsed.ToUInt64()), ElapsedMilliseconds = stopwatch.ElapsedMilliseconds };
        }
        catch (TimeoutException)
        {
            if (job != IntPtr.Zero) TerminateJobObject(job, 124);
            var accounting = job == IntPtr.Zero ? default : QueryJob(job);
            throw new SupervisorFailure { Class = "deadline_exceeded", WasAppContainer = appContainer,
                WasInCreationJob = inJob, EffectPrefix = effectPrefix.ToArray(),
                PeakJobMemoryBytes = checked((long)accounting.PeakJobMemoryUsed.ToUInt64()),
                ElapsedMilliseconds = stopwatch?.ElapsedMilliseconds ?? 0 };
        }
        catch (Exception error) when (error is InvalidDataException || error is System.Text.Json.JsonException || error is FormatException)
        {
            if (job != IntPtr.Zero) TerminateJobObject(job, 125);
            var accounting = job == IntPtr.Zero ? default : QueryJob(job);
            throw new SupervisorFailure { Class = "protocol_violation", WasAppContainer = appContainer,
                WasInCreationJob = inJob, EffectPrefix = effectPrefix.ToArray(),
                PeakJobMemoryBytes = checked((long)accounting.PeakJobMemoryUsed.ToUInt64()),
                ElapsedMilliseconds = stopwatch?.ElapsedMilliseconds ?? 0 };
        }
        finally
        {
            Close(ref process.hThread); Close(ref process.hProcess); Close(ref childInput); Close(ref parentInput); Close(ref parentOutput); Close(ref childOutput);
            if (attributes != IntPtr.Zero) { DeleteProcThreadAttributeList(attributes); Marshal.FreeHGlobal(attributes); }
            Free(ref handlesMemory); Free(ref jobMemory); Free(ref securityMemory); Free(ref environmentMemory); Close(ref job);
            if (sid != IntPtr.Zero) LocalFree(sid);
        }
    }

    static void CheckRecordShape(System.Text.Json.JsonElement root)
    {
        var expected = new HashSet<string>(StringComparer.Ordinal) { "schema", "invocation_id", "kind", "sequence", "pid", "value", "class", "execution" };
        foreach (var property in root.EnumerateObject())
            if (!expected.Remove(property.Name)) throw new InvalidDataException("protocol_violation: record shape");
        if (expected.Count != 0 || root.GetProperty("schema").GetString() != "anvl-host-worker/0.1")
            throw new InvalidDataException("protocol_violation: record shape");
    }

    static string? ReadLine(StreamReader reader, int timeoutMs, IntPtr job, string failure)
    {
        var task = reader.ReadLineAsync();
        if (!task.Wait(timeoutMs)) { TerminateJobObject(job, 124); throw new TimeoutException(failure); }
        return task.Result;
    }
    static bool IsAppContainer(IntPtr process)
    {
        Check(OpenProcessToken(process, TOKEN_QUERY, out IntPtr token), "OpenProcessToken");
        try { int value = 0; Check(GetTokenInformation(token, TOKEN_IS_APP_CONTAINER, ref value, sizeof(int), out _), "GetTokenInformation"); return value != 0; }
        finally { CloseHandle(token); }
    }
    static void ConfigureJob(IntPtr job)
    {
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION limits = new();
        limits.BasicLimitInformation.LimitFlags = JOB_ACTIVE_PROCESS | JOB_PROCESS_MEMORY | JOB_MEMORY | JOB_KILL_ON_CLOSE;
        limits.BasicLimitInformation.ActiveProcessLimit = 1;
        limits.ProcessMemoryLimit = (UIntPtr)(256UL * 1024 * 1024); limits.JobMemoryLimit = limits.ProcessMemoryLimit;
        SetJob(job, JOB_EXTENDED_LIMITS, limits);
        JOBOBJECT_CPU_RATE_CONTROL_INFORMATION cpu = new() { ControlFlags = CPU_ENABLE | CPU_HARD_CAP, CpuRate = (uint)Math.Max(100, 10000 / Environment.ProcessorCount) };
        SetJob(job, JOB_CPU_RATE, cpu);
    }
    static void SetJob<T>(IntPtr job, int kind, T value) where T : struct
    {
        IntPtr memory = Marshal.AllocHGlobal(Marshal.SizeOf<T>());
        try { Marshal.StructureToPtr(value, memory, false); Check(SetInformationJobObject(job, kind, memory, (uint)Marshal.SizeOf<T>()), "SetInformationJobObject"); }
        finally { Marshal.FreeHGlobal(memory); }
    }
    static JOBOBJECT_EXTENDED_LIMIT_INFORMATION QueryJob(IntPtr job)
    {
        int size = Marshal.SizeOf<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>(); IntPtr memory = Marshal.AllocHGlobal(size);
        try { Check(QueryInformationJobObject(job, JOB_EXTENDED_LIMITS, memory, (uint)size, IntPtr.Zero), "QueryInformationJobObject"); return Marshal.PtrToStructure<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>(memory); }
        finally { Marshal.FreeHGlobal(memory); }
    }
    static void Attribute(IntPtr list, uint kind, IntPtr value, UIntPtr bytes) => Check(UpdateProcThreadAttribute(list, 0, (UIntPtr)kind, value, bytes, IntPtr.Zero, IntPtr.Zero), $"UpdateProcThreadAttribute({kind})");
    static string SidString(IntPtr sid) { Check(ConvertSidToStringSidW(sid, out IntPtr text), "ConvertSidToStringSid"); try { return Marshal.PtrToStringUni(text)!; } finally { LocalFree(text); } }
    static string AppContainerFolder(string sid) { CheckHr(GetAppContainerFolderPath(sid, out IntPtr path), "GetAppContainerFolderPath"); try { return Marshal.PtrToStringUni(path)!; } finally { Marshal.FreeCoTaskMem(path); } }
    static void Check(bool condition, string operation) { if (!condition) throw new Win32Exception(Marshal.GetLastWin32Error(), operation); }
    static void CheckHr(int hr, string operation) { if (hr < 0) throw new COMException(operation, hr); }
    static void Close(ref IntPtr value) { if (value != IntPtr.Zero) { CloseHandle(value); value = IntPtr.Zero; } }
    static void Free(ref IntPtr value) { if (value != IntPtr.Zero) { Marshal.FreeHGlobal(value); value = IntPtr.Zero; } }

    [StructLayout(LayoutKind.Sequential)] struct SECURITY_ATTRIBUTES { public int nLength; public IntPtr lpSecurityDescriptor; [MarshalAs(UnmanagedType.Bool)] public bool bInheritHandle; }
    [StructLayout(LayoutKind.Sequential)] struct SECURITY_CAPABILITIES { public IntPtr AppContainerSid, Capabilities; public uint CapabilityCount, Reserved; }
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)] struct STARTUPINFOW { public uint cb; public IntPtr lpReserved, lpDesktop, lpTitle; public uint dwX,dwY,dwXSize,dwYSize,dwXCountChars,dwYCountChars,dwFillAttribute,dwFlags; public ushort wShowWindow,cbReserved2; public IntPtr lpReserved2,hStdInput,hStdOutput,hStdError; }
    [StructLayout(LayoutKind.Sequential)] struct STARTUPINFOEXW { public STARTUPINFOW StartupInfo; public IntPtr lpAttributeList; }
    [StructLayout(LayoutKind.Sequential)] struct PROCESS_INFORMATION { public IntPtr hProcess,hThread; public uint dwProcessId,dwThreadId; }
    [StructLayout(LayoutKind.Sequential)] struct JOBOBJECT_BASIC_LIMIT_INFORMATION { public long PerProcessUserTimeLimit,PerJobUserTimeLimit; public uint LimitFlags; public UIntPtr MinimumWorkingSetSize,MaximumWorkingSetSize; public uint ActiveProcessLimit; public UIntPtr Affinity; public uint PriorityClass,SchedulingClass; }
    [StructLayout(LayoutKind.Sequential)] struct IO_COUNTERS { public ulong ReadOperationCount,WriteOperationCount,OtherOperationCount,ReadTransferCount,WriteTransferCount,OtherTransferCount; }
    [StructLayout(LayoutKind.Sequential)] struct JOBOBJECT_EXTENDED_LIMIT_INFORMATION { public JOBOBJECT_BASIC_LIMIT_INFORMATION BasicLimitInformation; public IO_COUNTERS IoInfo; public UIntPtr ProcessMemoryLimit,JobMemoryLimit,PeakProcessMemoryUsed,PeakJobMemoryUsed; }
    [StructLayout(LayoutKind.Sequential)] struct JOBOBJECT_CPU_RATE_CONTROL_INFORMATION { public uint ControlFlags,CpuRate; }

    [DllImport("userenv.dll", CharSet=CharSet.Unicode)] static extern int CreateAppContainerProfile(string name,string display,string description,IntPtr capabilities,uint count,out IntPtr sid);
    [DllImport("userenv.dll", CharSet=CharSet.Unicode)] static extern int DeriveAppContainerSidFromAppContainerName(string name,out IntPtr sid);
    [DllImport("userenv.dll", CharSet=CharSet.Unicode)] static extern int DeleteAppContainerProfile(string name);
    [DllImport("userenv.dll", CharSet=CharSet.Unicode)] static extern int GetAppContainerFolderPath(string sid,out IntPtr path);
    [DllImport("advapi32.dll", SetLastError=true)] static extern bool ConvertSidToStringSidW(IntPtr sid,out IntPtr text);
    [DllImport("advapi32.dll", SetLastError=true)] static extern bool OpenProcessToken(IntPtr process,int access,out IntPtr token);
    [DllImport("advapi32.dll", SetLastError=true)] static extern bool GetTokenInformation(IntPtr token,int kind,ref int value,int length,out int returned);
    [DllImport("kernel32.dll")] static extern IntPtr LocalFree(IntPtr memory);
    [DllImport("kernel32.dll", SetLastError=true)] static extern IntPtr CreateJobObjectW(IntPtr attributes,string? name);
    [DllImport("kernel32.dll", SetLastError=true)] static extern bool SetInformationJobObject(IntPtr job,int kind,IntPtr information,uint length);
    [DllImport("kernel32.dll", SetLastError=true)] static extern bool QueryInformationJobObject(IntPtr job,int kind,IntPtr information,uint length,IntPtr returned);
    [DllImport("kernel32.dll", SetLastError=true)] static extern bool TerminateJobObject(IntPtr job,uint exitCode);
    [DllImport("kernel32.dll", SetLastError=true)] static extern bool IsProcessInJob(IntPtr process,IntPtr job,out bool result);
    [DllImport("kernel32.dll", SetLastError=true)] static extern bool CreatePipe(out IntPtr read,out IntPtr write,ref SECURITY_ATTRIBUTES attributes,uint size);
    [DllImport("kernel32.dll", SetLastError=true)] static extern bool SetHandleInformation(IntPtr handle,uint mask,uint flags);
    [DllImport("kernel32.dll", SetLastError=true)] static extern bool InitializeProcThreadAttributeList(IntPtr list,int count,uint flags,ref UIntPtr size);
    [DllImport("kernel32.dll")] static extern void DeleteProcThreadAttributeList(IntPtr list);
    [DllImport("kernel32.dll", SetLastError=true)] static extern bool UpdateProcThreadAttribute(IntPtr list,uint flags,UIntPtr attribute,IntPtr value,UIntPtr size,IntPtr previous,IntPtr returned);
    [DllImport("kernel32.dll", CharSet=CharSet.Unicode,SetLastError=true)] static extern bool CreateProcessW(string application,StringBuilder command,IntPtr processAttributes,IntPtr threadAttributes,bool inherit,uint flags,IntPtr environment,string? directory,ref STARTUPINFOEXW startup,out PROCESS_INFORMATION process);
    [DllImport("kernel32.dll", SetLastError=true)] static extern uint WaitForSingleObject(IntPtr handle,uint milliseconds);
    [DllImport("kernel32.dll", SetLastError=true)] static extern bool GetExitCodeProcess(IntPtr process,out uint exitCode);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr handle);
}
