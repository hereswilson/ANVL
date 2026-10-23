#![deny(unsafe_code)]

// Both mimalloc v2 and v3 use 15; libmimalloc-sys does not expose this constant.
const PURGE_DELAY: libmimalloc_sys::mi_option_t = 15;

/// Called once by the one-shot CLI before it starts any worker threads.
/// A future resident checker retains the allocator's default purging policy.
#[allow(unsafe_code)]
pub fn configure_one_shot_cli() {
    // SAFETY: startup is single-threaded; this is a valid pinned runtime option.
    unsafe { libmimalloc_sys::mi_option_set(PURGE_DELAY, -1) };
}

#[cfg(test)]
mod tests {
    #[test]
    #[allow(unsafe_code)]
    fn startup_disables_purging() {
        super::configure_one_shot_cli();
        // SAFETY: this test process has no other users of mimalloc's options.
        assert_eq!(
            unsafe { libmimalloc_sys::mi_option_get(super::PURGE_DELAY) },
            -1
        );
    }
}
