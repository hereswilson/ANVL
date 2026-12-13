#![cfg(feature = "cli")]

use std::{fs, path::Path, process::Command};

const ARM: &str = "aarch64-unknown-linux-gnu";

fn emit(source: &Path, object: &Path, target: &str, mode: &str) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_anvl"))
        .arg("build")
        .arg(source)
        .args([
            "--native",
            "--emit-object",
            target,
            "--native-opt",
            mode,
            "-o",
        ])
        .arg(object)
        .output()
        .unwrap()
}

#[test]
fn object_emission_is_explicit_and_never_falls_back_to_the_host() {
    let work = std::env::temp_dir().join(format!("anvl arm object {}", std::process::id()));
    fs::create_dir(&work).unwrap();
    let source = work.join("literal.anvl");
    fs::write(
        &source,
        "module main; fn main() -> usize !{} { text::byte_len(\"héllo\") }",
    )
    .unwrap();
    let object = work.join("literal.o");
    let unsupported = emit(&source, &object, "aarch64-pc-windows-msvc", "speed");
    assert_eq!(unsupported.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&unsupported.stderr).contains("unsupported object target"));
    assert!(!object.exists());
    let result = emit(&source, &object, ARM, "speed");
    if cfg!(feature = "native-arm64") {
        assert!(result.status.success(), "{result:?}");
        let bytes = fs::read(&object).unwrap();
        // ELF64, little endian, ET_REL, EM_AARCH64.
        assert_eq!(&bytes[..6], b"\x7fELF\x02\x01");
        assert_eq!(&bytes[16..20], &[1, 0, 183, 0]);
        let duplicate = emit(&source, &object, ARM, "none");
        assert_eq!(duplicate.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&duplicate.stderr).contains("cannot write native object"));
        assert_eq!(fs::read(&object).unwrap(), bytes);
        fs::remove_file(object).unwrap();
    } else {
        assert_eq!(result.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&result.stderr).contains("--features native-arm64"));
        assert!(!object.exists());
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(work).unwrap();
}

#[cfg(feature = "native-arm64")]
#[test]
#[ignore = "requires an AArch64 Linux cross compiler with static libc and qemu-aarch64"]
fn checked_u8_arithmetic_matches_every_pair_under_qemu() {
    let work = std::env::temp_dir().join(format!("anvl arm add {}", std::process::id()));
    fs::create_dir(&work).unwrap();
    let source = work.join("pair.anvl");
    let cc = std::env::var_os("AARCH64_CC").unwrap_or_else(|| "aarch64-linux-gnu-gcc".into());
    let qemu = std::env::var_os("QEMU_AARCH64").unwrap_or_else(|| "qemu-aarch64".into());
    for (body, define, expected) in [
        ("x + y", "-DADD", "32896 sums, 32640 overflows\n"),
        // The asymmetric case detects argument swaps. Reading the panic text
        // exercises the page and low-offset relocations for the UTF-8 literal.
        (
            r#"if x < y { panic("héllo") } else { x - y }"#,
            "-DDELTA",
            "32896 differences, 32640 explicit panics\n",
        ),
    ] {
        fs::write(
            &source,
            format!("module main; fn main(x:u8, y:u8) -> u8 !{{panic}} {{ {body} }}"),
        )
        .unwrap();
        for mode in ["none", "speed"] {
            let object = work.join(format!("{mode}.o"));
            let program = work.join(mode);
            let build = emit(&source, &object, ARM, mode);
            assert!(build.status.success(), "{mode}: {build:?}");
            let link = Command::new(&cc)
                .args([
                    "-std=c11",
                    "-O2",
                    "-static",
                    define,
                    "tests/arm64/checked_pair.c",
                ])
                .arg(&object)
                .arg("-o")
                .arg(&program)
                .output()
                .unwrap();
            assert!(link.status.success(), "{link:?}");
            let run = Command::new(&qemu)
                .args(["-cpu", "cortex-a53"])
                .arg(&program)
                .output()
                .unwrap();
            assert!(run.status.success(), "{mode}: {run:?}");
            assert_eq!(run.stdout, expected.as_bytes());
            fs::remove_file(program).unwrap();
            fs::remove_file(object).unwrap();
        }
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(work).unwrap();
}
