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
fn service_path(membership: &str) -> Option<&str> {
    let relative = membership.strip_prefix("0::/")?.strip_suffix('\n')?;
    let (user, _) = relative
        .strip_prefix("user.slice/user-")?
        .split_once(".slice/")?;
    let uid = user.parse::<u32>().ok()?;
    let (_, unit) = relative.rsplit_once('/')?;
    let id = unit.strip_prefix("anvl-log-")?.strip_suffix(".service")?;
    if id.len() != 32 || !id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')) {
        return None;
    }
    // Compare the raw membership before any path normalization. The private
    // slice and its service must carry the same invocation ID.
    let expected = format!(
        "user.slice/user-{uid}.slice/user@{uid}.service/app.slice/\
         app-anvl{id}.slice/anvl-log-{id}.service"
    );
    (relative == expected).then_some(relative)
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
    let Some(relative) = service_path(&text) else {
        return false;
    };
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

#[cfg(all(test, target_os = "linux"))]
#[test]
fn requires_matching_private_slice_and_service() {
    const ID: &str = "0123456789abcdef0123456789abcdef";
    const PATH: &str = concat!(
        "user.slice/user-1000.slice/user@1000.service/app.slice/",
        "app-anvl0123456789abcdef0123456789abcdef.slice/",
        "anvl-log-0123456789abcdef0123456789abcdef.service",
    );
    let line = format!("0::/{PATH}\n");
    assert_eq!(service_path(&line), Some(PATH));
    for invalid in [
        line.replace(&format!("app-anvl{ID}.slice/"), ""),
        line.replace("app-anvl0", "app-anvl1"),
        line.replace("anvl-log-0", "anvl-log-1"),
        line.replace(ID, &ID[1..]),
        line.replace(ID, &format!("{ID}0")),
        line.replace(ID, &ID.to_uppercase()),
        line.replace(ID, &ID.replace('f', "g")),
        line.replace("user@1000", "user@1001"),
        line.replace("1000", "01000"),
        line.replace("1000", "x"),
        line.replace("app.slice/", "app.slice//"),
        line.replace("app.slice/", "app.slice/../"),
        format!("0::/{PATH}/control\n"),
        format!("{line}{line}"),
        format!("0::/{PATH}"),
    ] {
        assert_eq!(service_path(&invalid), None, "{invalid:?}");
    }
}
