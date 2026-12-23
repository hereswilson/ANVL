#nullable enable
using System;
using System.ComponentModel;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
using System.Collections.Generic;
using System.Text.Json;
using System.Security.Cryptography;
using Microsoft.Win32.SafeHandles;

namespace Anvl.PrivateStream;

// Private bootstrap supervisor. A process report is NOT an ANVL completion.
sealed class ProcessReport
{
    public uint ProcessId { get; init; }
    public uint ExitCode { get; init; }
    public bool DeadlineExceeded { get; init; }
    public bool Reaped { get; init; }
    public ulong PeakJobCommitBytes { get; init; }
    public ulong PeakProcessCommitBytes { get; init; }
    public long ElapsedMilliseconds { get; init; }
    public long TotalUserTime { get; init; }
    public long TotalKernelTime { get; init; }
}

public static class WindowsSupervisor
{
    const uint Limits = 0x8 | 0x100 | 0x200 | 0x2000; // active=1, process/job commit, kill-on-close
    const uint Timeout = 258, CleanupMs = 5000;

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

    const ulong StreamMemory = 1UL << 30, StreamOutput = 1UL << 23, StreamSteps = 16000000, StreamElements = 768000000;
    const int StreamDeadline = 60000;
    static void Require(bool ok, string why)
    {
        if (!ok) throw new InvalidDataException("native stream: " + why);
    }

    // Pipe frames use a single child ordinal. Responses echo that ordinal.
    static uint Word(byte[] b, int offset) => BitConverter.ToUInt32(b, offset);
    static ulong Wide(byte[] b, int offset) => BitConverter.ToUInt64(b, offset);
    static void Put(byte[] b, int offset, uint value) => BitConverter.TryWriteBytes(b.AsSpan(offset), value);
    static void Put64(byte[] b, int offset, ulong value) => BitConverter.TryWriteBytes(b.AsSpan(offset), value);
    static void Send(IntPtr pipe, uint kind, ulong ordinal, byte[] payload)
    {
        var frame = new byte[16 + payload.Length];
        Put(frame, 0, (uint)payload.Length);
        Put(frame, 4, 1 | (kind << 16));
        Put64(frame, 8, ordinal);
        payload.CopyTo(frame, 16);
        Check(WriteFile(pipe, frame, (uint)frame.Length, out uint n, IntPtr.Zero), "protocol write");
        Require(n == frame.Length, "short pipe write");
    }

    static byte[] Receive(IntPtr pipe, int size)
    {
        var result = new byte[size];
        for (int offset = 0; offset < size;)
        {
            var buffer = offset == 0 ? result : new byte[size - offset];
            Check(ReadFile(pipe, buffer, (uint)buffer.Length, out uint n, IntPtr.Zero), "protocol read");
            Require(n > 0 && n <= buffer.Length, "truncated frame");
            if (offset != 0) Buffer.BlockCopy(buffer, 0, result, offset, (int)n);
            offset += (int)n;
        }
        return result;
    }

    static byte[] Frame(IntPtr pipe, ulong ordinal, out uint kind)
    {
        byte[] header = Receive(pipe, 16);
        Require(BitConverter.ToUInt16(header, 4) == 1 && Wide(header, 8) == ordinal, "version or ordinal");
        kind = BitConverter.ToUInt16(header, 6);
        uint n = Word(header, 0);
        bool shape = ordinal == 0 ? kind == 1 && n == 52 :
            ordinal == 1 ? kind == 11 && n == 12 :
            (kind == 5 && (n == 20 || n == 4116)) || (kind == 7 && n == 76) || (kind == 13 && n == 52);
        Require(shape, "unexpected frame kind or size: " + kind + "/" + n);
        return Receive(pipe, (int)n);
    }

    static void Handshake(IntPtr read, IntPtr write, byte[] nonce, byte[] contract)
    {
        byte[] hello = Frame(read, 0, out _);
        Require(Word(hello, 0) == 1 && hello.AsSpan(4,32).SequenceEqual(contract)
            && hello.AsSpan(36,16).SequenceEqual(nonce), "HELLO identity");
        // W64, no wire arguments (LOG defaults bound at entry), no sufficient-resources override. MachineLimits::generous
        // with bounded stream overrides. Transition metering is in the verified image.
        var start = new byte[72];
        Put64(start, 16, 65536); Put64(start, 24, 65536); Put64(start, 32, 65536);
        Put64(start, 40, StreamMemory); Put64(start, 48, 65536); Put64(start, 56, StreamElements);
        Put(start, 64, 256);
        Send(write, 2, 0, start);
        byte[] ready = Frame(read, 1, out _);
        Require(Word(ready, 0) == 1 && Word(ready, 4) == 1 && Word(ready, 8) == 31, "boundary acknowledgement");
    }

    sealed class Exchange
    {
        readonly Profile profile;
        int nodes, instances, outputNodes, outputInstances;
        bool readData, eof, failedIo, diagnostic, diagnosticFlush;
        public ulong OutputBytes => stdout;
        public ulong ErrorBytes => stderr;
        ulong attempts, dispatched, responses, stdout, stderr;
        bool flushed;
        string? boundary;
        uint pendingStop;
        public int AdmissionNodes => nodes;
        public int AdmissionInstantiations => instances;
        public uint Code { get; private set; }
        public ulong? ElapsedNs { get; private set; }
        public Dictionary<string,object?> Evidence { get; } = new();

        public Exchange(Profile selected)
        {
            profile = selected;
            nodes = selected.Nodes;
            instances = selected.Instances;
        }

        // Closed depth <= 4. The default Shared route charges type and value
        // for every array byte and charges the unused read suffix again.
        static bool Charge(ref int nodes, ref int instances, int count, int nominal)
        {
            // Nominal nodes come first: enum type + value, then the
            // nested IoFailure type + value on Failed. Retain the accepted
            // prefix exactly as successive AdmissionBudget::charge calls do.
            int accepted = Math.Min(count, 16000000 - nodes);
            if (nominal > 10000 - instances) accepted = Math.Min(accepted, 10000 - instances);
            nodes += accepted;
            instances += Math.Min(accepted, nominal);
            return accepted == count;
        }

        byte[] Stop(string phase, uint cause)
        {
            boundary = phase;
            pendingStop = cause;
            var response = new byte[12];
            Put(response, 4, cause);
            return response;
        }

        static uint Failure(int error) => error switch {
            995 => 0, // ERROR_OPERATION_ABORTED
            10035 => 1, // WSAEWOULDBLOCK
            _ => 2
        };

        byte[] Dispatch(byte[] args, IntPtr input, (FileStream Owner, IntPtr Handle) output,
            (FileStream Owner, IntPtr Handle) error)
        {
            ulong site = Wide(args, 0);
            uint op = Word(args, 8), a = Word(args, 12), used = Word(args, 16);
            // The fixed LOG write_all site handles both channels. All other
            // sites have exactly one allowed argument (maximum or channel).
            bool bound = profile.Sites.TryGetValue(site, out var grant) && grant.Op == op &&
                (grant.Argument != 0 ? grant.Argument == a : op == 2 && (a == 1 || a == 2));
            Require(bound && (op == 2 ? args.Length == 4116 && used >= 1 && used <= 4096 :
                args.Length == 20 && used == 0), "unauthorized site, operation or extent");
            Require(attempts < 65536 && pendingStop == 0, "host limit or request after stop");
            Require(attempts != 0 || op == 1, "first operation must read");
            Require(op != 1 || (!eof && !diagnostic), "late read");
            Require(op == 1 || !diagnostic || a == 2, "output after diagnostic");
            attempts++;
            if (!Charge(ref nodes, ref instances, op == 2 ? 8200 : 3, 0)) return Stop("Request", 4);
            dispatched++;
            uint variant = 0, count = 0;
            bool failed = false;
            byte[] response = new byte[12];
            int cost;
            if (op == 1)
            {
                byte[] bytes = new byte[4096];
                if (!ReadFile(input, bytes, a, out uint n, IntPtr.Zero))
                {
                    int e = Marshal.GetLastWin32Error();
                    if (e == 38) variant = 1; // ERROR_HANDLE_EOF
                    else { variant = 2; count = Failure(e); failed = true; }
                }
                else if (n == 0) variant = 1;
                else
                {
                    Require(n <= a, "read extent");
                    count = n;
                    response = new byte[4108];
                    Buffer.BlockCopy(bytes, 0, response, 12, (int)n);
                }
                cost = variant == 0 ? 12296 - (int)count : failed ? 4 : 2;
                readData |= variant == 0;
                eof |= variant == 1;
            }
            else
            {
                if (a == 2)
                {
                    Require(!diagnosticFlush && (op == 2 || diagnostic), "diagnostic order");
                    diagnostic = true;
                    diagnosticFlush = op == 3;
                }
                else Require((profile.Csv || eof) && !flushed, "stdout order");
                var stream = a == 1 ? output : error;
                if (op == 2)
                {
                    ulong remaining = StreamOutput - stdout - stderr;
                    if (remaining == 0) return Stop("Host", 5);
                    uint offered = (uint)Math.Min(remaining, (ulong)used);
                    byte[] bytes = new byte[offered];
                    Buffer.BlockCopy(args, 20, bytes, 0, (int)offered);
                    if (!WriteFile(stream.Handle, bytes, offered, out uint n, IntPtr.Zero))
                    {
                        count = Failure(Marshal.GetLastWin32Error()); failed = true;
                    }
                    else if (n == 0) { count = 2; failed = true; }
                    else
                    {
                        Require(n <= offered, "write extent");
                        if (a == 1) { stdout += n; flushed = false; } else stderr += n;
                        if (offered < used && n == remaining) return Stop("Host", 5);
                        count = n;
                    }
                    cost = 4;
                }
                else
                {
                    // Unbuffered file handles: a stream flush, no fsync.
                    try { stream.Owner.Flush(); }
                    catch (IOException e) { count = Failure(e.HResult & 65535); failed = true; }
                    if (a == 1) flushed = !failed;
                    cost = failed ? 4 : 2;
                }
                if (failed) variant = 1;
            }
            failedIo |= failed;
            if (!Charge(ref nodes, ref instances, cost, failed ? 4 : 2)) return Stop("Response", 4);
            Put(response, 0, op); Put(response, 4, variant); Put(response, 8, count);
            responses++;
            return response;
        }

        public void Run(IntPtr read, IntPtr write, byte[] nonce, byte[] contract,
            FileStream input, FileStream output, FileStream error)
        {
            // Fetch once before raw I/O. Reopening SafeFileHandle on a seekable
            // stream can reset the OS offset to FileStream's managed position.
            try
            {
                RunExchange(read, write, nonce, contract, input.SafeFileHandle.DangerousGetHandle(),
                    (output, output.SafeFileHandle.DangerousGetHandle()),
                    (error, error.SafeFileHandle.DangerousGetHandle()));
            }
            finally
            {
                GC.KeepAlive(input);
                GC.KeepAlive(output);
                GC.KeepAlive(error);
            }
        }

        void RunExchange(IntPtr read, IntPtr write, byte[] nonce, byte[] contract,
            IntPtr input, (FileStream Owner, IntPtr Handle) output, (FileStream Owner, IntPtr Handle) error)
        {
            Handshake(read, write, nonce, contract);
            for (ulong ordinal = 2; ; ordinal++)
            {
                byte[] body = Frame(read, ordinal, out uint kind);
                if (kind == 5)
                {
                    Send(write, 6, ordinal, Dispatch(body, input, output, error));
                    continue;
                }
                Finish(kind, body);
                // The child closes its observation pipe after flushing it.
                bool extra = ReadFile(read, new byte[1], 1, out uint n, IntPtr.Zero);
                int status = Marshal.GetLastWin32Error();
                Require(!extra && n == 0 && status == 109, "missing EOF or trailing observations");
                return;
            }
        }

        void Finish(uint kind, byte[] body)
        {
            bool normal = kind == 7;
            int offset = normal ? 28 : 4;
            ulong t = Wide(body, offset), e = Wide(body, offset + 8), b = Wide(body, offset + 16);
            ulong cont = Wide(body, offset + 24), locals = Wide(body, offset + 32), frames = Wide(body, offset + 40);
            Require(t <= StreamSteps && e <= StreamElements && b <= StreamMemory && cont <= 65536 &&
                locals <= 65536 && frames <= 16384, "meter ceiling");
            Require(responses <= dispatched && dispatched <= attempts && attempts <= 65536 &&
                (boundary == null ? responses == attempts && pendingStop == 0 :
                 responses + 1 == attempts && dispatched == (boundary == "Request" ? responses : attempts) &&
                 (boundary == "Host" ? pendingStop == 5 && stdout + stderr == StreamOutput :
                  pendingStop == 4 && (nodes == 16000000 || instances == 10000))), "host counters");
            if (normal)
            {
                // Separate output budget: closed u8 type and value, depth 1,
                // two nodes, no instantiations. Empty inout, no heap operations.
                Require(Charge(ref outputNodes, ref outputInstances, 2, 0), "return admission");
                ulong low = Wide(body, 12);
                Require(pendingStop == 0 && Word(body, 8) == 8 && Wide(body, 20) == 0 &&
                    low is 0 or 2 or 4 or 5, "noncanonical return");
                Code = (uint)low;
                ElapsedNs = Wide(body, 0);
                Require(t > 0 && e > 0 && b > 0 && cont > 0 && locals > 0 && attempts > 0, "empty completion");
                if (Code == 0)
                {
                    Require(eof && flushed && !failedIo && !diagnostic && stderr == 0, "success without clean EOF and flush");
                    // Empty JSON has a separate opening and closing write.
                    // Even a header-only CSV requires a data read before EOF.
                    Require(profile.Csv ? readData : stdout == 14 || (readData && stdout >= 56), "missing input or report");
                    // Match the reference receipt lower bound (46 header + max escaped row).
                    ulong minimum = profile.Csv ? 3UL + (stdout + 4095) / 4096 :
                        stdout == 14 ? 4UL : 5UL + (stdout > 1648 ? (stdout - 1648 + 4095) / 4096 : 0);
                    Require(dispatched >= minimum, "too few successful calls");
                }
                else
                {
                    Require(diagnostic && ((stderr > 0 && diagnosticFlush) || failedIo), "missing diagnostic");
                    Require(Code != 4 || failedIo, "unexplained I/O exit");
                    Require(profile.Csv || Code == 4 || stdout == 0, "partial invalid LOG report");
                }
            }
            else
            {
                uint cause = Word(body, 0);
                Require(cause >= 1 && cause <= 5 && (cause >= 4 ? cause : 0) == pendingStop, "unconfirmed stop");
                Require(cause != 1 || t == StreamSteps, "premature transition stop");
                Code = 125;
                Evidence["limit"] = cause switch { 1 => "Transitions", 2 => "ValueElements", 3 => "ValueBytes", _ => null };
                Evidence["invalid"] = pendingStop == 0 ? null : "HostRequestMismatch";
            }
            if (profile.Csv) Evidence["application"] = "csv";
            Evidence["state"] = normal ? "complete" : "stopped";
            Evidence["source_bytes"] = profile.Csv ? 17866 : 70254;
            Evidence["exit_code"] = Code;
            Evidence["validated_return"] = normal ? Code : null;
            Evidence["stdout_bytes"] = stdout; Evidence["stderr_bytes"] = stderr;
            Evidence["stdout_flushed"] = flushed;
            Evidence["host_attempts"] = attempts; Evidence["host_responses"] = responses;
            Evidence["dispatched_calls"] = dispatched;
            Evidence["adapter_failure"] = pendingStop == 5 ? "OutputByteLimit" : null;
            Evidence["boundary_failure"] = boundary == null ? null : new { ordinal = attempts-1, phase = boundary };
            Evidence["diagnostic_memory_bytes"] = StreamMemory;
            Evidence["output_byte_ceiling"] = StreamOutput;
            Evidence["work_limits"] = new { cost_policy = "ElementChargeV2", transitions = StreamSteps,
                value_bytes = StreamMemory, value_elements = StreamElements };
            Evidence["metrics"] = new { transitions = t, value_elements = e, value_bytes = b,
                maximum_continuations = cont, maximum_locals = locals, maximum_call_frames = frames,
                heap_objects = 0 }; // Fixed stream graphs, allocator frames forbidden.
        }
    }

    // Pins must come from the trusted verifier, never a self-description
    // supplied by the child. The external builder is responsible for verifying
    // SDK/runtime imports, compiler target, SSA metering, and site provenance.
    sealed class Profile
    {
        public readonly bool Csv;
        public readonly byte[] Contract;
        public readonly int Nodes, Instances;
        public readonly Dictionary<ulong,(uint Op, uint Argument)> Sites = new();

        public Profile(bool csv, FileStream file, string manifestSha, byte[] image)
        {
            Csv = csv;
            Require(file.Length > 0 && file.Length <= 16384, "manifest size");
            byte[] data = new byte[(int)file.Length];
            file.ReadExactly(data);
            Require(SHA256.HashData(data).AsSpan().SequenceEqual(Digest(manifestSha)),
                "manifest digest");
            using var doc = JsonDocument.Parse(data, new JsonDocumentOptions { MaxDepth = 4 });
            var p = doc.RootElement;
            var fields = new HashSet<string>(StringComparer.Ordinal) {
                "schema", "target", "app", "source", "meter", "object", "ir",
                "image", "contract", "sites", "nodes", "instances"
            };
            foreach (var key in p.EnumerateObject())
                Require(fields.Remove(key.Name), "duplicate or unknown manifest field");
            Require(fields.Count == 0, "missing manifest field");
            string Text(string key) => p.GetProperty(key).GetString() ?? throw new InvalidDataException(key);
            byte[] Hash(string key)
            {
                string hex = Text(key);
                Require(hex == hex.ToLowerInvariant(), "noncanonical " + key);
                return Digest(hex);
            }
            Require(Text("schema") == "ANVL-private-stream-1" && Text("target") == "WindowsX64V2" &&
                Text("app") == (csv ? "csv" : "log"), "wrong stream application or target");
            Require(Hash("image").AsSpan().SequenceEqual(image), "wrong image pin");
            Contract = Hash("contract");
            Hash("object"); Hash("ir"); Hash("meter");
            // Exact assembled application sources and independently inventoried SSA sites.
            Require(Hash("source").AsSpan().SequenceEqual(Digest(csv ?
                "16e3d9d12f1ffc44224fb33829ac9d1054d8a1912a849cce771720627db3f591" :
                "c67455092808205f08eaa5bf00007c92af21d1310fe755e3ccd1929b9ee8a7bf")), "unexpected assembled source");
            // These are the builder's *post-argument* totals, never a fresh
            // runtime budget or a pre-admission estimate.
            Nodes = p.GetProperty("nodes").GetInt32();
            Instances = p.GetProperty("instances").GetInt32();
            Require(Nodes is > 0 and <= 16000000 && Instances is > 0 and <= 10000 && Instances <= Nodes,
                "setup admission out of bounds");

            void Grant(uint function, uint block, uint op, uint argument) =>
                Sites.Add(((ulong)function << 32) | block, (op, argument));
            if (csv)
            {
                Grant(0, 15, 1, 4096); Grant(0, 234, 3, 1);
                Grant(1, 9, 2, 2); Grant(3, 31, 3, 2); Grant(8, 4, 2, 1);
            }
            else
            {
                Grant(4, 45, 3, 2); Grant(6, 9, 2, 0); // shared write_all
                Grant(30, 4, 1, 4096); Grant(30, 175, 3, 1);
            }
            var seen = new HashSet<ulong>();
            foreach (var pair in p.GetProperty("sites").EnumerateArray())
            {
                Require(pair.GetArrayLength() == 2, "invalid site shape");
                ulong site = pair[0].GetUInt64();
                uint op = pair[1].GetUInt32();
                Require(seen.Add(site) && Sites.TryGetValue(site, out var grant) && grant.Op == op,
                    "duplicate, unknown or mismatched site");
            }
            Require(seen.Count == Sites.Count, "missing stream site");
        }
    }

    // Hold each directory against rename while its children are in use. Open
    // the component itself, so junctions and links cannot redirect validation.
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool GetFileInformationByHandleEx(SafeFileHandle file, int kind,
        out ulong attributesAndTag, uint size);

    static SafeFileHandle OpenLocal(string path, bool folder, bool create)
    {
        var access = new SECURITY_ATTRIBUTES { size = (uint)Marshal.SizeOf<SECURITY_ATTRIBUTES>() };
        const uint openReparsePoint = 0x00200000, backupSemantics = 0x02000000;
        var file = CreateFileW(path, folder ? 0x80u : create ? 0x40000080u : 0x80000000u,
            folder ? 3u : create ? 0u : 1u, ref access, create ? 1u : 3u,
            openReparsePoint | (folder ? backupSemantics : 0x80u), IntPtr.Zero);
        try
        {
            Check(!file.IsInvalid, "open local path");
            Require(GetFileType(file.DangerousGetHandle()) == 1, "disk handle required");
            Check(GetFileInformationByHandleEx(file, 9, out ulong info, 8), "file attributes");
            var flags = (FileAttributes)(uint)info;
            Require((flags & FileAttributes.ReparsePoint) == 0 &&
                ((flags & FileAttributes.Directory) != 0) == folder, "redirected path or wrong type");
            return file;
        }
        catch { file.Dispose(); throw; }
    }

    static FileStream LocalFile(string path, bool create)
    {
        var handle = OpenLocal(path, false, create);
        try { return new FileStream(handle, create ? FileAccess.Write : FileAccess.Read, 1); }
        catch { handle.Dispose(); throw; }
    }

    sealed class Paths : IDisposable
    {
        readonly List<SafeFileHandle> held = new();
        public void Hold(string folder) => held.Add(OpenLocal(folder, true, false));

        public string Lock(string path, bool directory)
        {
            Require(path.Length > 3 && char.IsAsciiLetter(path[0]) && path[1] == ':' &&
                Path.IsPathFullyQualified(path) && !path.AsSpan(2).Contains(':'), "absolute local path required");
            string full = Path.TrimEndingDirectorySeparator(Path.GetFullPath(path));
            Require(full == Path.TrimEndingDirectorySeparator(path.Replace('/', '\\')) &&
                new DriveInfo(full[..3]).DriveType == DriveType.Fixed, "canonical fixed path required");
            string current = full[..3];
            foreach (string part in full[3..].Split('\\'))
            {
                Require(part.Length > 0 && !part.EndsWith('.') && !part.EndsWith(' ') &&
                    !part.Contains('~') && part.IndexOfAny(Path.GetInvalidFileNameChars()) < 0, "path alias");
                Require(!System.Text.RegularExpressions.Regex.IsMatch(part,
                    @"(?i)^(?:CON|PRN|AUX|NUL|CONIN\$|CONOUT\$|(?:COM|LPT)[0-9\u00B9\u00B2\u00B3]) *(?:\.|$)",
                    System.Text.RegularExpressions.RegexOptions.CultureInvariant), "reserved device name");
                current = Path.Combine(current, part);
                if (directory || current != full) Hold(current);
            }
            return full;
        }

        public void Dispose()
        {
            foreach (var handle in held) handle.Dispose();
        }
    }

    static void CreateOutput(string directory)
    {
        using var owner = System.Security.Principal.WindowsIdentity.GetCurrent();
        string sddl = "D:P(A;OICI;FA;;;" + owner.User!.Value + ")";
        Check(ConvertStringSecurityDescriptorToSecurityDescriptorW(sddl, 1, out IntPtr sd, IntPtr.Zero), "output ACL");
        var access = new SECURITY_ATTRIBUTES { size = (uint)Marshal.SizeOf<SECURITY_ATTRIBUTES>(), descriptor = sd };
        try { Check(CreateDirectoryW(directory, ref access), "create fresh output directory"); }
        finally { LocalFree(sd); }
    }

    static byte[] Digest(string hex)
    {
        Require(hex.Length == 64, "SHA256 pin required");
        byte[] result = Convert.FromHexString(hex);
        Require(Array.Exists(result, x => x != 0), "empty identity");
        return result;
    }

    // No changes to existing ACLs. A protected DACL on each newly created
    // object grants only the caller and this fresh AppContainer SID access.
    static SECURITY_ATTRIBUTES PrivateAccess(IntPtr sid)
    {
        Check(ConvertSidToStringSidW(sid, out IntPtr ptr), "profile SID");
        try
        {
            using var owner = System.Security.Principal.WindowsIdentity.GetCurrent();
            string sddl = "D:P(A;;FA;;;" + owner.User!.Value + ")(A;;GRGX;;;" + Marshal.PtrToStringUni(ptr) + ")";
            Check(ConvertStringSecurityDescriptorToSecurityDescriptorW(sddl, 1, out IntPtr sd, IntPtr.Zero), "private ACL");
            return new SECURITY_ATTRIBUTES { size = (uint)Marshal.SizeOf<SECURITY_ATTRIBUTES>(), descriptor = sd };
        }
        finally { LocalFree(ptr); }
    }

    static void CleanupProfile(string name)
    {
        for (int i = 0; i < 20; i++)
        {
            int hr = DeleteAppContainerProfile(name);
            if (hr >= 0 || hr == unchecked((int)0x80070002)) return;
            Thread.Sleep(10);
        }
        throw new InvalidOperationException("AppContainer profile cleanup unconfirmed: " + name);
    }

    // Caller supplies independent pins from a trusted build, never a worker-selected path or digest.
    public static string RunStream(string app, string buildDirectory, string imageSha,
        string manifestSha, string input, string outputDirectory)
    {
        var deadline = Stopwatch.StartNew();
        if (!OperatingSystem.IsWindows() || RuntimeInformation.ProcessArchitecture != Architecture.X64 ||
            RuntimeInformation.OSArchitecture != Architecture.X64 || !BitConverter.IsLittleEndian)
            throw new PlatformNotSupportedException("Native Windows x64 required");
        Require(app is "csv" or "log", "unknown stream application");
        using var paths = new Paths();
        string build = paths.Lock(buildDirectory, true);
        string directory = paths.Lock(outputDirectory, false);
        string temp = paths.Lock(Path.GetTempPath(), true);
        using var manifest = LocalFile(Path.Combine(build, app + ".json"), false);
        using var original = LocalFile(Path.Combine(build, app + ".exe"), false);
        var expected = Digest(imageSha);
        var pins = new Profile(app == "csv", manifest, manifestSha, expected);
        Require(original.Length > 0 && (ulong)original.Length <= StreamMemory, "image length");
        Require(SHA256.HashData(original).AsSpan().SequenceEqual(expected), "original image digest");
        original.Position = 0;
        using var source = LocalFile(paths.Lock(input, false), false);
        // Even a full-size read on every allowed host request cannot exceed this.
        Require(source.Length <= 65536L * 4096, "input exceeds maximum transport extent");

        CreateOutput(directory);
        paths.Hold(directory);
        using (var entries = Directory.EnumerateFileSystemEntries(directory).GetEnumerator())
            Require(!entries.MoveNext(), "nonempty output directory");
        var exchange = new Exchange(pins);
        using var output = LocalFile(Path.Combine(directory, "stdout.bin"), true);
        using var error = LocalFile(Path.Combine(directory, "stderr.bin"), true);
        byte[] nonce = RandomNumberGenerator.GetBytes(16);
        Require(Array.Exists(nonce, x => x != 0), "empty nonce");
        string profile = "ANVL-stream-" + Convert.ToHexString(nonce).ToLowerInvariant();
        string folder = Path.Combine(temp, "anvl-stream-" + Guid.NewGuid().ToString("N"));
        string image = Path.Combine(folder, "worker.exe");
        bool madeDirectory = false, madeImage = false;
        SafeFileHandle? staging = null;
        int hr = CreateAppContainerProfile(profile, "ANVL native child", "Temporary private stream isolation",
            IntPtr.Zero, 0, out IntPtr sid);
        if (hr < 0) Marshal.ThrowExceptionForHR(hr);
        ProcessReport report;
        try
        {
            Require(sid != IntPtr.Zero, "profile SID unavailable");
            var access = PrivateAccess(sid);
            try
            {
                Check(CreateDirectoryW(folder, ref access), "private run directory");
                madeDirectory = true;
                staging = OpenLocal(folder, true, false);
                using var handle = CreateFileW(image, 0x40000000, 0, ref access, 1, 0x80, IntPtr.Zero);
                Check(!handle.IsInvalid, "private image");
                madeImage = true;
                using var copy = new FileStream(handle, FileAccess.Write);
                original.CopyTo(copy);
            }
            finally { LocalFree(access.descriptor); }
            using var locked = LocalFile(image, false);
            Require(SHA256.HashData(locked).AsSpan().SequenceEqual(expected), "image digest");
            CheckHeadless(locked);
            report = LaunchStream(image, folder, sid, nonce, pins.Contract, deadline, exchange, source, output, error);
        }
        finally
        {
            try
            {
                try { if (madeImage) File.Delete(image); }
                finally
                {
                    staging?.Dispose();
                    if (madeDirectory) Directory.Delete(folder, false);
                }
            }
            finally
            {
                if (sid != IntPtr.Zero) FreeSid(sid);
                CleanupProfile(profile);
            }
        }
        Require(deadline.ElapsedMilliseconds < StreamDeadline, "outer deadline");
        Require(report.ProcessId != 0 && report.Reaped && !report.DeadlineExceeded &&
            report.PeakProcessCommitBytes > 0 && report.PeakProcessCommitBytes <= report.PeakJobCommitBytes &&
            report.PeakJobCommitBytes <= StreamMemory, "missing job evidence");
        ulong accepted = checked((ulong)output.Length), diagnostic = checked((ulong)error.Length);
        Require(accepted <= StreamOutput && diagnostic <= StreamOutput - accepted, "output limit exceeded");
        Require(accepted == exchange.OutputBytes && diagnostic == exchange.ErrorBytes,
            "accepted byte count mismatch");
        exchange.Evidence["elapsed_ms"] = deadline.ElapsedMilliseconds;
        byte[] receipt = JsonSerializer.SerializeToUtf8Bytes(exchange.Evidence);
        Require(receipt.Length > 0 && receipt.Length <= 16384, "receipt size");
        using (var record = LocalFile(Path.Combine(directory, "worker.json"), true))
        {
            record.Write(receipt);
            record.Flush();
        }
        string json = JsonSerializer.Serialize(new {
            ExitCode = exchange.Code, ProcessExitCode = report.ExitCode, report.ProcessId, report.Reaped,
            report.DeadlineExceeded, report.PeakJobCommitBytes, report.PeakProcessCommitBytes,
            report.ElapsedMilliseconds, report.TotalUserTime, report.TotalKernelTime,
            exchange.AdmissionNodes, exchange.AdmissionInstantiations, ChildNanoseconds = exchange.ElapsedNs
        });
        Require(Left(deadline) > 0, "outer deadline");
        return json;
    }

    [DllImport("kernel32.dll", SetLastError=true)]
    static extern bool GetProcessMitigationPolicy(IntPtr process, int policy, out uint value, UIntPtr bytes);

    static void VerifyContainer(IntPtr process, IntPtr sid)
    {
        Check(OpenProcessToken(process, 8, out IntPtr token), "open suspended token");
        IntPtr data = IntPtr.Zero;
        try
        {
            data = Marshal.AllocHGlobal(4096);
            Check(GetTokenInformation(token, 29, data, 4096, out uint size), "TokenIsAppContainer");
            Require(size == 4 && Marshal.ReadInt32(data) == 1, "not in AppContainer");
            Check(GetTokenInformation(token, 30, data, 4096, out size), "TokenCapabilities");
            Require(size >= 4 && Marshal.ReadInt32(data) == 0, "unexpected capability");
            Check(GetTokenInformation(token, 31, data, 4096, out size), "TokenAppContainerSid");
            Require(size >= 8 && Marshal.ReadIntPtr(data) != IntPtr.Zero &&
                EqualSid(Marshal.ReadIntPtr(data), sid), "wrong profile SID");
        }
        finally { Free(ref data); Close(ref token); }
    }

    static void NativeLimits(IntPtr job)
    {
        var limits = new EXTENDED_LIMITS();
        limits.Basic.LimitFlags = Limits | 2; // retain launcher process CPU time
        limits.Basic.PerProcessUserTimeLimit = 1200000000;
        limits.Basic.ActiveProcessLimit = 1;
        limits.ProcessMemoryLimit = (UIntPtr)(StreamMemory / 2);
        limits.JobMemoryLimit = (UIntPtr)StreamMemory;
        SetJob(job, limits);
        IntPtr flags = Marshal.AllocHGlobal(4);
        try
        {
            Marshal.WriteInt32(flags, 255);
            Check(SetInformationJobObject(job, 4, flags, 4), "job UI limits");
        }
        finally { Free(ref flags); }
        var actual = Query<EXTENDED_LIMITS>(job, 9);
        Require(actual.Basic.LimitFlags == limits.Basic.LimitFlags && actual.Basic.ActiveProcessLimit == 1 &&
            actual.Basic.PerProcessUserTimeLimit == limits.Basic.PerProcessUserTimeLimit &&
            actual.ProcessMemoryLimit == limits.ProcessMemoryLimit && actual.JobMemoryLimit == limits.JobMemoryLimit &&
            Query<uint>(job, 4) == 255, "job limits");
    }

    static int Left(Stopwatch clock) => (int)Math.Max(0L, StreamDeadline - clock.ElapsedMilliseconds);

    static ProcessReport LaunchStream(string image, string folder, IntPtr sid, byte[] nonce, byte[] contract,
        Stopwatch deadline, Exchange exchange, FileStream input, FileStream output, FileStream error)
    {
        IntPtr job = IntPtr.Zero, attributes = IntPtr.Zero, list = IntPtr.Zero, jobList = IntPtr.Zero,
            childPolicy = IntPtr.Zero,
            env = IntPtr.Zero, caps = IntPtr.Zero, read = IntPtr.Zero, write = IntPtr.Zero,
            childRead = IntPtr.Zero, childWrite = IntPtr.Zero;
        bool initialized = false, reaped = false;
        PROCESS_INFORMATION process = default;
        try
        {
            job = CreateJobObjectW(IntPtr.Zero, null);
            Check(job != IntPtr.Zero, "native Job");
            NativeLimits(job);
            Check(CreatePipe(out childRead, out write, IntPtr.Zero, 65536), "response pipe");
            Check(CreatePipe(out read, out childWrite, IntPtr.Zero, 65536), "observation pipe");
            Check(SetHandleInformation(childRead, 1, 1) && SetHandleInformation(childWrite, 1, 1), "child handles");
            UIntPtr bytes = UIntPtr.Zero;
            InitializeProcThreadAttributeList(IntPtr.Zero, 4, 0, ref bytes);
            Require(bytes != UIntPtr.Zero, "attribute size");
            attributes = Marshal.AllocHGlobal(checked((int)bytes.ToUInt64()));
            Check(InitializeProcThreadAttributeList(attributes, 4, 0, ref bytes), "native attributes");
            initialized = true;
            list = Marshal.AllocHGlobal(16);
            Marshal.WriteIntPtr(list, childRead);
            Marshal.WriteIntPtr(list, 8, childWrite);
            Attribute(attributes, 0x20002, list, 16);
            jobList = Marshal.AllocHGlobal(8);
            Marshal.WriteIntPtr(jobList, job);
            Attribute(attributes, 0x2000D, jobList, 8);
            // SECURITY_CAPABILITIES on W64: SID, null capabilities, zero count and reserved.
            caps = Marshal.AllocHGlobal(24);
            Marshal.WriteIntPtr(caps, sid);
            Marshal.WriteInt64(caps, 8, 0); Marshal.WriteInt64(caps, 16, 0);
            Attribute(attributes, 0x20009, caps, 24);
            childPolicy = Marshal.AllocHGlobal(4);
            Marshal.WriteInt32(childPolicy, 1);
            Attribute(attributes, 0x2000e, childPolicy, 4);
            var startup = new STARTUPINFOEX { Attributes = attributes };
            startup.Info.cb = (uint)Marshal.SizeOf<STARTUPINFOEX>();
            startup.Info.dwFlags = 0x100; // explicit null stdin/out/err, only protocol pipes inherited
            string local = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
            Require(Path.IsPathFullyQualified(local), "AppContainer profile root unavailable");
            env = Marshal.StringToHGlobalUni("LOCALAPPDATA=" + local + "\0SystemRoot=" + Environment.GetFolderPath(Environment.SpecialFolder.Windows) + "\0");
            var command = new StringBuilder(Quote(image) + FormattableString.Invariant(
                $" --pipes {childRead.ToInt64()} {childWrite.ToInt64()} {Convert.ToHexString(nonce).ToLowerInvariant()}"));
            Require(command.Length < 32767 && Left(deadline) > 0, "prelaunch checks");
            var clock = Stopwatch.StartNew();
            Check(CreateProcessW(image, command, IntPtr.Zero, IntPtr.Zero, true, 0x00080000 | 0x08000000 | 0x400 | 4,
                env, folder, ref startup, out process), "isolated native worker");
            Close(ref childRead); Close(ref childWrite);
            Check(IsProcessInJob(process.hProcess, job, out bool inJob), "native job membership");
            Require(inJob, "missing Job");
            VerifyContainer(process.hProcess, sid);
            Check(GetProcessMitigationPolicy(process.hProcess, 13, out uint restriction, (UIntPtr)4), "child process policy");
            Require(restriction == 1, "child process creation not strictly prohibited");
            var pre = Query<BASIC_ACCOUNTING>(job, 1);
            Require(pre.ActiveProcesses==1 && pre.TotalProcesses==1 && Query<uint>(job,4)==255, "suspended Job accounting");
            Require(Left(deadline) > 0, "pre-resume timeout");
            Check(ResumeThread(process.hThread) == 1, "resume isolated child");

            // Bound even a child blocked mid-frame. The mediator owns no child
            // process handle and is joined before any success can be reported.
            Exception? failure = null;
            IntPtr ioThread = IntPtr.Zero;
            var relay = new Thread(() => {
                try
                {
                    IntPtr self = GetCurrentProcess();
                    Check(DuplicateHandle(self, GetCurrentThread(), self, out IntPtr actual, 1, false, 0), "I/O cancellation handle");
                    Interlocked.Exchange(ref ioThread, actual);
                    exchange.Run(read, write, nonce, contract, input, output, error);
                }
                catch (Exception ex) { failure = ex; }
            }) { IsBackground = true };
            try
            {
                relay.Start();
                if (!relay.Join(Left(deadline)))
                {
                    bool killed = TerminateJobObject(job, 124);
                    var cleanup = Stopwatch.StartNew();
                    while (relay.IsAlive && cleanup.ElapsedMilliseconds < CleanupMs)
                    {
                        IntPtr thread = Interlocked.CompareExchange(ref ioThread, IntPtr.Zero, IntPtr.Zero);
                        if (thread != IntPtr.Zero) CancelSynchronousIo(thread);
                        relay.Join(10);
                    }
                    Require(killed && !relay.IsAlive, "deadline termination or I/O cancellation unconfirmed");
                    throw new TimeoutException("Native protocol deadline");
                }
                if (failure != null) throw new InvalidDataException("Native protocol failed", failure);
            }
            finally { Close(ref ioThread); }
            uint wait = WaitForSingleObject(process.hProcess, (uint)Left(deadline));
            if (wait == Timeout) throw new TimeoutException("Native process deadline");
            Check(wait == 0, "wait native worker");
            ConfirmReaped(process.hProcess, job);
            reaped = true;
            Check(GetExitCodeProcess(process.hProcess, out uint exitCode), "native exit");
            Require(exitCode == (exchange.Code == 125 ? 125U : 0U), "terminal/exit mismatch");
            var memory = Query<EXTENDED_LIMITS>(job, 9);
            var cpu = Query<BASIC_ACCOUNTING>(job, 1);
            Require(cpu.TotalProcesses == 1 && memory.PeakProcessMemoryUsed.ToUInt64() <= StreamMemory / 2 &&
                memory.PeakJobMemoryUsed.ToUInt64() <= StreamMemory, "native accounting");
            return new ProcessReport {
                ProcessId = process.dwProcessId, ExitCode = exitCode, DeadlineExceeded = false, Reaped = true,
                TotalUserTime = cpu.TotalUserTime, TotalKernelTime = cpu.TotalKernelTime,
                PeakProcessCommitBytes = memory.PeakProcessMemoryUsed.ToUInt64(),
                PeakJobCommitBytes = memory.PeakJobMemoryUsed.ToUInt64(),
                ElapsedMilliseconds = clock.ElapsedMilliseconds
            };
        }
        catch (Exception ex)
        {
            if (process.hProcess != IntPtr.Zero) ex.Data["worker_pid"] = process.dwProcessId;
            throw;
        }
        finally
        {
            try
            {
                if (process.hProcess != IntPtr.Zero && !reaped)
                {
                    bool killed = TerminateJobObject(job, 125);
                    if (WaitForSingleObject(process.hProcess, 0) != 0 &&
                        !TerminateProcess(process.hProcess, 125) && WaitForSingleObject(process.hProcess, CleanupMs) != 0)
                        throw new InvalidOperationException("Native termination unconfirmed");
                    ConfirmReaped(process.hProcess, job);
                    Require(killed, "Job cleanup failed");
                }
            }
            finally
            {
                Close(ref process.hThread); Close(ref process.hProcess);
                Close(ref childRead); Close(ref childWrite); Close(ref read); Close(ref write);
                if (initialized) DeleteProcThreadAttributeList(attributes);
                Free(ref childPolicy);
                Free(ref list); Free(ref jobList); Free(ref caps); Free(ref attributes); Free(ref env);
                Close(ref job);
            }
        }
    }

    static void CheckHeadless(FileStream image)
    {
        image.Position = 0;
        Span<byte> dos = stackalloc byte[64];
        image.ReadExactly(dos);
        int offset = BitConverter.ToInt32(dos[60..]);
        Require(BitConverter.ToUInt16(dos) == 0x5a4d && offset >= 64 && offset <= image.Length - 94, "DOS header");
        image.Position = offset;
        Span<byte> pe = stackalloc byte[94];
        image.ReadExactly(pe);
        Require(BitConverter.ToUInt32(pe) == 0x4550 && BitConverter.ToUInt16(pe[4..]) == 0x8664 &&
            BitConverter.ToUInt16(pe[20..]) >= 70 && (BitConverter.ToUInt16(pe[22..]) & 0x2002) == 2 &&
            BitConverter.ToUInt16(pe[24..]) == 0x20b && BitConverter.ToUInt16(pe[92..]) == 2,
            "Expected AMD64 PE32+ Windows GUI executable");
    }

    [StructLayout(LayoutKind.Sequential)]
    struct SECURITY_ATTRIBUTES { public uint size; public IntPtr descriptor; public int inherit; }
    [DllImport("userenv.dll", CharSet=CharSet.Unicode, ExactSpelling=true)] static extern int CreateAppContainerProfile(string name, string display, string description, IntPtr caps, uint count, out IntPtr sid);
    [DllImport("userenv.dll", CharSet=CharSet.Unicode, ExactSpelling=true)] static extern int DeleteAppContainerProfile(string name);
    [DllImport("advapi32.dll", SetLastError=true)] static extern bool ConvertSidToStringSidW(IntPtr sid, out IntPtr text);
    [DllImport("advapi32.dll", CharSet=CharSet.Unicode, SetLastError=true, ExactSpelling=true)] static extern bool ConvertStringSecurityDescriptorToSecurityDescriptorW(string sddl, uint revision, out IntPtr sd, IntPtr length);
    [DllImport("advapi32.dll", SetLastError=true)] static extern bool OpenProcessToken(IntPtr process, uint access, out IntPtr token);
    [DllImport("advapi32.dll", SetLastError=true)] static extern bool GetTokenInformation(IntPtr token, int kind, IntPtr info, uint length, out uint size);
    [DllImport("advapi32.dll")] static extern bool EqualSid(IntPtr first, IntPtr second);
    [DllImport("advapi32.dll")] static extern IntPtr FreeSid(IntPtr sid);
    [DllImport("kernel32.dll")] static extern IntPtr LocalFree(IntPtr data);
    [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true, ExactSpelling=true)] static extern bool CreateDirectoryW(string path, ref SECURITY_ATTRIBUTES attributes);
    [DllImport("kernel32.dll", CharSet=CharSet.Unicode, SetLastError=true, ExactSpelling=true)] static extern SafeFileHandle CreateFileW(string path, uint access, uint share, ref SECURITY_ATTRIBUTES attributes, uint creation, uint flags, IntPtr template);
    [DllImport("kernel32.dll")] static extern uint GetFileType(IntPtr file);
    [DllImport("kernel32.dll", SetLastError=true)] static extern bool CreatePipe(out IntPtr read, out IntPtr write, IntPtr attributes, uint size);
    [DllImport("kernel32.dll", SetLastError=true)] static extern bool SetHandleInformation(IntPtr handle, uint mask, uint flags);
    [DllImport("kernel32.dll", SetLastError=true)] static extern bool ReadFile(IntPtr file, [Out] byte[] buf, uint size, out uint n, IntPtr overlapped);
    [DllImport("kernel32.dll", SetLastError=true)] static extern bool WriteFile(IntPtr file, byte[] buf, uint size, out uint n, IntPtr overlapped);
    [DllImport("kernel32.dll")] static extern IntPtr GetCurrentThread();
    [DllImport("kernel32.dll", SetLastError=true)] static extern bool CancelSynchronousIo(IntPtr thread);
}
