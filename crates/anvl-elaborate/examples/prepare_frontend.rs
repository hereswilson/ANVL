//! Generate the fixed compiler for a second, explicitly opted-in CLI build.
#![forbid(unsafe_code)]

#[cfg(all(
    feature = "cli",
    target_arch = "x86_64",
    any(windows, target_os = "linux")
))]
#[path = "support/bootstrap_program.rs"]
mod driver;

#[cfg(all(
    feature = "cli",
    target_arch = "x86_64",
    any(windows, target_os = "linux")
))]
#[path = "../../anvl-native/frontend_build.rs"]
mod frontend_build;

#[cfg(all(
    feature = "cli",
    target_arch = "x86_64",
    any(windows, target_os = "linux")
))]
include!("../src/bin/anvl/frontend_sources.rs");

#[cfg(all(
    feature = "cli",
    target_arch = "x86_64",
    any(windows, target_os = "linux")
))]
fn main() -> Result<(), String> {
    use std::{fs::File, io::Write, path::PathBuf};

    let mut args = std::env::args_os().skip(1);
    let output = PathBuf::from(args.next().unwrap_or_default());
    if args.next().is_some() || !output.is_absolute() || output.exists() {
        return Err("prepare_frontend needs one new absolute output path".into());
    }
    let sources = [&[("main", FRONTEND)][..], OWN, LIBRARY].concat();
    let identity = frontend_build::inputs(false);
    check_generator(option_env!("ANVL_FRONTEND_IDENTITY"), identity)?;
    let bundle = driver::Native::prepare_frontend(&sources)?;
    if bundle.is_empty()
        || bundle.len() > frontend_build::MAX
        || identity != frontend_build::inputs(false)
    {
        return Err("invalid frontend bundle or compiler inputs changed during build".into());
    }
    let stamp = frontend_build::stamp(identity, &bundle);
    let mut file = File::create_new(output).map_err(|error| error.to_string())?;
    file.write_all(&stamp)
        .and_then(|()| file.write_all(&bundle))
        .map_err(|error| error.to_string())
}

#[cfg(all(
    feature = "cli",
    target_arch = "x86_64",
    any(windows, target_os = "linux")
))]
fn check_generator(built: Option<&str>, identity: [u8; 32]) -> Result<(), String> {
    let Some(built) = built.filter(|s| !s.is_empty()) else {
        return Err("build prepare_frontend with ANVL_PREPARE_FRONTEND=1".into());
    };
    if frontend_build::hex(identity) != built {
        return Err("stale prepare_frontend, rebuild with ANVL_PREPARE_FRONTEND=1".into());
    }
    Ok(())
}

#[cfg(all(
    test,
    feature = "cli",
    target_arch = "x86_64",
    any(windows, target_os = "linux")
))]
#[test]
fn stale_generator_cannot_stamp_new_inputs() {
    let built = "ab".repeat(32);
    let mut current = [0xab; 32];
    assert_eq!(check_generator(Some(&built), current), Ok(()));
    current[31] ^= 1;
    assert_eq!(
        check_generator(Some(&built), current).unwrap_err(),
        "stale prepare_frontend, rebuild with ANVL_PREPARE_FRONTEND=1"
    );
    assert_eq!(
        check_generator(Some(""), current).unwrap_err(),
        "build prepare_frontend with ANVL_PREPARE_FRONTEND=1"
    );
}

#[cfg(not(all(
    feature = "cli",
    target_arch = "x86_64",
    any(windows, target_os = "linux")
)))]
fn main() -> Result<(), String> {
    Err("prepare_frontend requires cli on a supported x86-64 native host".into())
}
