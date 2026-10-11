//! Private current-kernel-cap check, not supervisor identity or watchdog proof.
#![cfg_attr(not(windows), forbid(unsafe_code))]
#![deny(unsafe_code)]

pub const MEMORY_BYTES: u64 = 1_073_741_824;

#[cfg(all(windows, target_pointer_width = "64"))]
#[allow(unsafe_code)] // Owner-approved private read-only native-query module only.
#[path = "log_cli_windows_job.rs"]
mod windows_job;

#[cfg(all(windows, target_pointer_width = "64"))]
pub fn admitted() -> bool {
    use std::os::windows::io::AsRawHandle;
    // Rust's detached standard streams can silently accept writes on NULL.
    // Non-null is only a preflight; actual I/O still must succeed and flush.
    windows_job::admitted()
        && [
            std::io::stdin().as_raw_handle(),
            std::io::stdout().as_raw_handle(),
            std::io::stderr().as_raw_handle(),
        ]
        .into_iter()
        .all(|handle| !handle.is_null() && handle as isize != -1)
}

#[cfg(not(any(target_os = "linux", all(windows, target_pointer_width = "64"))))]
pub fn admitted() -> bool {
    false
}

#[cfg(target_os = "linux")]
pub fn admitted() -> bool {
    use std::{fs::File, io::Read, path::Path};

    fn read(path: &Path) -> Option<String> {
        let mut text = String::new();
        File::open(path)
            .ok()?
            .take(4097)
            .read_to_string(&mut text)
            .ok()?;
        (text.len() <= 4096).then_some(text)
    }
    let Some(text) = read(Path::new("/proc/self/cgroup")) else {
        return false;
    };
    let Some(relative) = text.strip_prefix("0::/").and_then(|s| s.strip_suffix('\n')) else {
        return false;
    };
    // This diagnostic launcher qualifies the systemd user-service layout only.
    // Reject namespaces/subgroups/path normalization rather than infer ownership.
    let parts: Vec<_> = relative.split('/').collect();
    let ["user.slice", user, manager, "app.slice", unit] = parts.as_slice() else {
        return false;
    };
    let Some(uid) = user
        .strip_prefix("user-")
        .and_then(|s| s.strip_suffix(".slice"))
    else {
        return false;
    };
    let Some(id) = unit
        .strip_prefix("anvl-log-")
        .and_then(|s| s.strip_suffix(".service"))
    else {
        return false;
    };
    if uid.is_empty()
        || !uid.bytes().all(|b| b.is_ascii_digit())
        || *manager != format!("user@{uid}.service")
        || id.len() != 32
        || !id
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return false;
    }
    let group = Path::new("/sys/fs/cgroup").join(relative);
    [
        ("memory.max", format!("{MEMORY_BYTES}\n")),
        ("memory.swap.max", "0\n".into()),
        ("pids.max", "1\n".into()),
        ("memory.oom.group", "1\n".into()),
    ]
    .into_iter()
    .all(|(name, expected)| read(&group.join(name)).as_deref() == Some(&expected))
}
