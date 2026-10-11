//! Private Windows64 Job query. No handle ownership, mutation or watchdog claim.
use std::{
    ffi::c_void,
    mem::{offset_of, size_of},
};

#[repr(C)]
#[derive(Default)]
struct BasicLimits {
    process_time: i64,
    job_time: i64,
    flags: u32,
    minimum_working_set: usize,
    maximum_working_set: usize,
    active_processes: u32,
    affinity: usize,
    priority: u32,
    scheduling: u32,
}

#[repr(C)]
#[derive(Default)]
struct ExtendedLimits {
    basic: BasicLimits,
    io: [u64; 6],
    process_memory: usize,
    job_memory: usize,
    peak_process_memory: usize,
    peak_job_memory: usize,
}

// Windows64 winnt.h layout; fail at compile time rather than query a wrong ABI.
const _: () = {
    assert!(size_of::<BasicLimits>() == 64);
    assert!(offset_of!(BasicLimits, flags) == 16);
    assert!(offset_of!(BasicLimits, active_processes) == 40);
    assert!(size_of::<ExtendedLimits>() == 144);
    assert!(offset_of!(ExtendedLimits, process_memory) == 112);
    assert!(offset_of!(ExtendedLimits, job_memory) == 120);
};

#[link(name = "kernel32")]
unsafe extern "system" {
    fn QueryInformationJobObject(
        job: *mut c_void,
        kind: i32,
        info: *mut ExtendedLimits,
        length: u32,
        returned: *mut u32,
    ) -> i32;
}

fn required_limits(success: i32, returned: u32, limits: &ExtendedLimits) -> bool {
    success != 0
        && returned as usize == size_of::<ExtendedLimits>()
        // Active-process, process/job commit and kill-on-close, NO breakaway.
        && limits.basic.flags == 0x2308
        && limits.basic.active_processes == 1
        && limits.process_memory as u64 == super::MEMORY_BYTES
        && limits.job_memory as u64 == super::MEMORY_BYTES
}

pub(super) fn admitted() -> bool {
    let mut limits = ExtendedLimits::default();
    let mut returned = 0;
    // SAFETY: NULL selects this process's immediate Job, not an owned handle.
    // Class9 requires the checked repr(C)144-byte structure; both writable
    // outputs are initialized, aligned and live for this synchronous call.
    // The API neither retains pointers nor transfers ownership. Failed/short
    // queries are rejected without inspecting uninitialized memory.
    let success = unsafe {
        QueryInformationJobObject(
            std::ptr::null_mut(),
            9,
            &mut limits,
            size_of::<ExtendedLimits>() as u32,
            &mut returned,
        )
    };
    required_limits(success, returned, &limits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reject_failed_short_or_weakened_kernel_limits() {
        let mut limits = ExtendedLimits {
            basic: BasicLimits {
                flags: 0x2308,
                active_processes: 1,
                ..Default::default()
            },
            process_memory: 1_073_741_824,
            job_memory: 1_073_741_824,
            ..Default::default()
        };
        assert!(required_limits(1, 144, &limits));
        assert!(!required_limits(0, 144, &limits));
        for length in [0, 143, 145] {
            assert!(!required_limits(1, length, &limits));
        }
        for flags in [0, 0x2300, 0x2208, 0x2108, 0x308, 0x2b08, 0x3308] {
            limits.basic.flags = flags;
            assert!(!required_limits(1, 144, &limits), "flags {flags:x}");
        }
        limits.basic.flags = 0x2308;
        for count in [0, 2] {
            limits.basic.active_processes = count;
            assert!(!required_limits(1, 144, &limits));
        }
        limits.basic.active_processes = 1;
        limits.process_memory -= 1;
        assert!(!required_limits(1, 144, &limits));
        limits.process_memory += 1;
        limits.job_memory += 1;
        assert!(!required_limits(1, 144, &limits));
        limits.job_memory -= 1;
        assert!(required_limits(1, 144, &limits));
    }
}
