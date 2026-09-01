if (-not $IsWindows) { throw "The Codex scored host requires Windows Job Object enforcement." }
if ("AnvlBenchmark.ProcessJob" -as [type]) { return }

Add-Type -TypeDefinition @'
using System;
using System.ComponentModel;
using System.Diagnostics;
using System.Runtime.InteropServices;

namespace AnvlBenchmark
{
    public sealed class JobSnapshot
    {
        public double CpuSeconds { get; set; }
        public long WorkingSetBytes { get; set; }
        public uint ActiveProcesses { get; set; }
        public uint TotalProcesses { get; set; }
    }

    public sealed class ProcessJob : IDisposable
    {
        const uint JOB_OBJECT_LIMIT_ACTIVE_PROCESS = 0x00000008;
        const uint JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE = 0x00002000;
        const int JobObjectBasicAccountingInformation = 1;
        const int JobObjectBasicProcessIdList = 3;
        const int JobObjectExtendedLimitInformation = 9;
        readonly int maxProcesses;
        IntPtr handle;

        ProcessJob(IntPtr handle, int maxProcesses)
        {
            this.handle = handle;
            this.maxProcesses = maxProcesses;
        }

        public static ProcessJob Create(int maxProcesses)
        {
            if (maxProcesses < 1) throw new ArgumentOutOfRangeException(nameof(maxProcesses));
            IntPtr handle = CreateJobObject(IntPtr.Zero, null);
            if (handle == IntPtr.Zero) ThrowLastError("CreateJobObject");
            var limits = new JOBOBJECT_EXTENDED_LIMIT_INFORMATION();
            limits.BasicLimitInformation.LimitFlags =
                JOB_OBJECT_LIMIT_ACTIVE_PROCESS | JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            limits.BasicLimitInformation.ActiveProcessLimit = (uint)maxProcesses;
            int size = Marshal.SizeOf<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>();
            IntPtr memory = Marshal.AllocHGlobal(size);
            try
            {
                Marshal.StructureToPtr(limits, memory, false);
                if (!SetInformationJobObject(handle, JobObjectExtendedLimitInformation, memory, (uint)size))
                {
                    CloseHandle(handle);
                    ThrowLastError("SetInformationJobObject");
                }
            }
            finally { Marshal.FreeHGlobal(memory); }
            return new ProcessJob(handle, maxProcesses);
        }

        public void Assign(Process process)
        {
            if (!AssignProcessToJobObject(handle, process.Handle))
                ThrowLastError("AssignProcessToJobObject");
        }

        public JobSnapshot Snapshot()
        {
            var accounting = Query<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>(
                JobObjectBasicAccountingInformation);
            int bytes = 8 + (IntPtr.Size * maxProcesses);
            IntPtr memory = Marshal.AllocHGlobal(bytes);
            long workingSet = 0;
            try
            {
                for (int offset = 0; offset < bytes; offset += 4) Marshal.WriteInt32(memory, offset, 0);
                if (!QueryInformationJobObject(handle, JobObjectBasicProcessIdList,
                    memory, (uint)bytes, IntPtr.Zero)) ThrowLastError("QueryInformationJobObject(processes)");
                int count = Marshal.ReadInt32(memory, 4);
                for (int index = 0; index < count; index++)
                {
                    long pid = Marshal.ReadIntPtr(memory, 8 + (index * IntPtr.Size)).ToInt64();
                    try
                    {
                        using (Process process = Process.GetProcessById((int)pid))
                        {
                            workingSet = checked(workingSet + process.WorkingSet64);
                        }
                    }
                    catch (ArgumentException) { }
                    catch (InvalidOperationException) { }
                }
            }
            finally { Marshal.FreeHGlobal(memory); }
            return new JobSnapshot
            {
                CpuSeconds = (accounting.TotalUserTime + accounting.TotalKernelTime) / 10000000.0,
                WorkingSetBytes = workingSet,
                ActiveProcesses = accounting.ActiveProcesses,
                TotalProcesses = accounting.TotalProcesses
            };
        }

        public void Terminate(uint exitCode)
        {
            if (!TerminateJobObject(handle, exitCode)) ThrowLastError("TerminateJobObject");
        }

        public void Dispose()
        {
            if (handle == IntPtr.Zero) return;
            CloseHandle(handle);
            handle = IntPtr.Zero;
        }

        T Query<T>(int informationClass) where T : struct
        {
            int size = Marshal.SizeOf<T>();
            IntPtr memory = Marshal.AllocHGlobal(size);
            try
            {
                if (!QueryInformationJobObject(handle, informationClass, memory,
                    (uint)size, IntPtr.Zero)) ThrowLastError("QueryInformationJobObject(accounting)");
                return Marshal.PtrToStructure<T>(memory);
            }
            finally { Marshal.FreeHGlobal(memory); }
        }

        static void ThrowLastError(string operation)
        {
            throw new Win32Exception(Marshal.GetLastWin32Error(), operation);
        }

        [StructLayout(LayoutKind.Sequential)]
        struct JOBOBJECT_BASIC_ACCOUNTING_INFORMATION
        {
            public long TotalUserTime;
            public long TotalKernelTime;
            public long ThisPeriodTotalUserTime;
            public long ThisPeriodTotalKernelTime;
            public uint TotalPageFaultCount;
            public uint TotalProcesses;
            public uint ActiveProcesses;
            public uint TotalTerminatedProcesses;
        }

        [StructLayout(LayoutKind.Sequential)]
        struct JOBOBJECT_BASIC_LIMIT_INFORMATION
        {
            public long PerProcessUserTimeLimit;
            public long PerJobUserTimeLimit;
            public uint LimitFlags;
            public UIntPtr MinimumWorkingSetSize;
            public UIntPtr MaximumWorkingSetSize;
            public uint ActiveProcessLimit;
            public UIntPtr Affinity;
            public uint PriorityClass;
            public uint SchedulingClass;
        }

        [StructLayout(LayoutKind.Sequential)]
        struct IO_COUNTERS
        {
            public ulong ReadOperationCount;
            public ulong WriteOperationCount;
            public ulong OtherOperationCount;
            public ulong ReadTransferCount;
            public ulong WriteTransferCount;
            public ulong OtherTransferCount;
        }

        [StructLayout(LayoutKind.Sequential)]
        struct JOBOBJECT_EXTENDED_LIMIT_INFORMATION
        {
            public JOBOBJECT_BASIC_LIMIT_INFORMATION BasicLimitInformation;
            public IO_COUNTERS IoInfo;
            public UIntPtr ProcessMemoryLimit;
            public UIntPtr JobMemoryLimit;
            public UIntPtr PeakProcessMemoryUsed;
            public UIntPtr PeakJobMemoryUsed;
        }

        [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
        static extern IntPtr CreateJobObject(IntPtr attributes, string name);
        [DllImport("kernel32.dll", SetLastError = true)]
        static extern bool SetInformationJobObject(IntPtr job, int informationClass,
            IntPtr information, uint informationLength);
        [DllImport("kernel32.dll", SetLastError = true)]
        static extern bool AssignProcessToJobObject(IntPtr job, IntPtr process);
        [DllImport("kernel32.dll", SetLastError = true)]
        static extern bool QueryInformationJobObject(IntPtr job, int informationClass,
            IntPtr information, uint informationLength, IntPtr returnLength);
        [DllImport("kernel32.dll", SetLastError = true)]
        static extern bool TerminateJobObject(IntPtr job, uint exitCode);
        [DllImport("kernel32.dll", SetLastError = true)]
        static extern bool CloseHandle(IntPtr handle);
    }
}
'@
