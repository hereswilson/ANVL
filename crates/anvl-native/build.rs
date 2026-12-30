#![forbid(unsafe_code)]

// Build helper for the optional native adapter. The pinned native SDK exists
// only for the admitted host targets. A host without the pinned SDK must
// still build the default interpreter. Retain the reason for native callers.
//
// `cargo:available` lets a dependent crate learn whether the pinned SDK is
// usable on this host, so SDK-dependent tests can be skipped rather than
// failed when the toolchain they need is absent.
#[allow(dead_code)]
#[path = "src/dev_sdk.rs"]
mod dev_sdk;
mod frontend_build;

use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rustc-check-cfg=cfg(anvl_built_frontend)");
    println!("cargo:rerun-if-env-changed=ANVL_BUILD_FRONTEND");
    let frontend = std::env::var_os("ANVL_BUILD_FRONTEND").map(PathBuf::from);
    println!("cargo:rerun-if-env-changed=ANVL_PREPARE_FRONTEND");
    let prepare = std::env::var_os("ANVL_PREPARE_FRONTEND");
    assert!(
        prepare.is_none() || frontend.is_none(),
        "ANVL_PREPARE_FRONTEND and ANVL_BUILD_FRONTEND are mutually exclusive"
    );
    if let Some(value) = &prepare {
        assert!(value == "1", "ANVL_PREPARE_FRONTEND must be 1");
    }
    if prepare.is_some() || frontend.is_some() {
        let target = std::env::var("TARGET").expect("Cargo target");
        assert!(
            std::env::var_os("CARGO_FEATURE_NATIVE_DEV").is_some()
                && matches!(
                    target.as_str(),
                    "x86_64-unknown-linux-gnu" | "x86_64-pc-windows-msvc"
                )
                && std::env::var("HOST").as_deref() == Ok(target.as_str()),
            "frontend builds require native-dev on the matching x86-64 host"
        );
    }

    println!("cargo:rustc-check-cfg=cfg(anvl_native_sdk)");
    if std::env::var_os("CARGO_FEATURE_NATIVE_DEV").is_none() {
        return;
    }
    let target = std::env::var("TARGET").expect("Cargo target");
    let rustc = std::env::var_os("RUSTC").expect("Cargo rustc");
    let result = Command::new(rustc)
        .args(["--print", "sysroot"])
        .output()
        .expect("Rust sysroot");
    assert!(
        result.status.success(),
        "cannot resolve the pinned Rust sysroot"
    );
    let sysroot = String::from_utf8(result.stdout).expect("UTF-8 sysroot");
    let sysroot = sysroot.trim().to_owned();
    let output = PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo output"));
    println!("cargo:rustc-env=ANVL_NATIVE_RUST_SYSROOT={sysroot}");

    let sdk = dev_sdk::Sdk::admit(&target, Path::new(&sysroot)).and_then(|sdk| {
        for path in [&sdk.compiler.path, &sdk.linker.path]
            .into_iter()
            .chain(sdk.pins.keys())
        {
            println!("cargo:rerun-if-changed={path}");
        }
        sdk.check_compiler()?;
        sdk.check_link_inputs()?;
        Ok(sdk)
    });

    match sdk {
        Ok(sdk) => {
            println!("cargo:available=1");
            // LLVM is optional even when the ordinary native SDK is present.
            if let Some(llvm) = &sdk.llvm {
                for path in std::iter::once(&llvm.driver.path).chain(llvm.libraries.keys()) {
                    println!("cargo:rerun-if-changed={path}");
                }
                if sdk.llvm_compiler().is_ok() {
                    println!("cargo:llvm_available=1");
                }
            } else if sdk.target == "x86_64-pc-windows-msvc" {
                println!("cargo:llvm_available=1");
            }
            println!("cargo:rustc-cfg=anvl_native_sdk");
            build_runtime(&sdk, &output, &target);
            if prepare.is_some() {
                let identity = frontend_build::hex(frontend_build::inputs(true));
                println!("cargo:frontend_identity={identity}");
            }
            if let Some(path) = frontend {
                embed_frontend(&path, &output);
            }
        }
        Err(reason) => {
            let message = format!("native SDK unavailable for {target}: {reason}");
            assert!(frontend.is_none() && prepare.is_none(), "{message}");
            println!("cargo:warning={message}");
            println!("cargo:rustc-env=ANVL_NATIVE_SDK_ERROR={message}");
            println!("cargo:available=0");
        }
    }
    rerun();
}

fn build_runtime(sdk: &dev_sdk::Sdk, output: &Path, target: &str) {
    sdk.compile_runtime(
        Path::new("src/shared/native_runtime.c"),
        &output.join("anvl-native-runtime.obj"),
    )
    .expect("pinned native runtime build");
    if target == "x86_64-unknown-linux-gnu" {
        let mut flags = vec![
            "-DANVL_MINIMAL_WORKER",
            "-ffunction-sections",
            "-fdata-sections",
            "-fstack-protector-strong",
            "-mstack-protector-guard=global",
        ];
        sdk.compile_with_flags(
            Path::new("src/shared/native_runtime.c"),
            &output.join("anvl-native-minimal.obj"),
            &flags,
        )
        .expect("pinned minimal runtime build");
        flags.extend(["-ffreestanding", "-fno-tree-loop-distribute-patterns"]);
        sdk.compile_with_flags(
            Path::new("src/shared/native_start_linux.c"),
            &output.join("anvl-native-start.obj"),
            &flags,
        )
        .expect("pinned Linux worker entry");
    }
    if target == "x86_64-pc-windows-msvc" {
        sdk.compile_runtime(
            Path::new("src/shared/native_launcher_windows.c"),
            &output.join("anvl-native-launcher.obj"),
        )
        .expect("pinned native launcher build");
        sdk.check_link_inputs().expect("native launcher SDK pins");
        let result = Command::new(sdk.linker.path())
            .args(sdk.link_args(false))
            .arg("/entry:wmainCRTStartup")
            .arg(format!(
                "/out:{}",
                output.join("anvl-native-launcher.exe").display()
            ))
            .arg(output.join("anvl-native-launcher.obj"))
            .args(&sdk.link_after)
            .output()
            .expect("native launcher link");
        assert!(
            result.status.success(),
            "native launcher link failed: {}",
            String::from_utf8_lossy(&result.stderr)
        );
    }
}

fn rerun() {
    println!("cargo:rerun-if-changed=src/shared/native_runtime.c");
    println!("cargo:rerun-if-changed=src/shared/native_start_linux.c");
    println!("cargo:rerun-if-changed=src/shared/native_numeric.h");
    println!("cargo:rerun-if-changed=src/shared/native_aggregate_runtime.h");
    println!("cargo:rerun-if-changed=src/shared/native_owned_runtime.h");
    println!("cargo:rerun-if-changed=src/shared/native-sdk.json");
    println!("cargo:rerun-if-changed=src/shared/native_launcher_windows.c");
    println!("cargo:rerun-if-changed=src/shared/native_sandbox_linux.h");
    println!("cargo:rerun-if-env-changed=LOCALAPPDATA");
}

fn embed_frontend(input: &Path, output: &Path) {
    use std::fs::File;
    use std::io::{Read, Write};

    let path = input.to_str().expect("UTF-8 ANVL_BUILD_FRONTEND");
    assert!(
        input.is_absolute()
            && !path.contains(['\n', '\r'])
            && input.symlink_metadata().is_ok_and(|m| m.is_file()),
        "ANVL_BUILD_FRONTEND must be an absolute path to a prepared frontend file"
    );
    println!("cargo:rerun-if-changed={path}");
    let mut file = File::open(input).expect("open prepared frontend");
    let mut expected = [0; 32];
    file.read_exact(&mut expected)
        .expect("short prepared frontend header");
    let mut bundle = Vec::new();
    file.take(frontend_build::MAX as u64 + 1)
        .read_to_end(&mut bundle)
        .expect("read prepared frontend");
    assert!(
        !bundle.is_empty() && bundle.len() <= frontend_build::MAX,
        "invalid prepared frontend size"
    );
    assert!(
        frontend_build::stamp(frontend_build::inputs(true), &bundle) == expected,
        "stale or damaged frontend, rerun prepare_frontend"
    );

    // Embed the bytes just checked, never the potentially mutable input path.
    let id = u128::from_le_bytes(expected[..16].try_into().unwrap());
    let frozen = output.join(format!("frontend-{id:032x}.bin"));
    match File::create_new(&frozen) {
        Ok(mut file) => file.write_all(&bundle).expect("freeze prepared frontend"),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            assert!(
                frozen
                    .symlink_metadata()
                    .is_ok_and(|m| m.is_file() && m.len() == bundle.len() as u64)
                    && std::fs::read(&frozen).expect("read frozen frontend") == bundle,
                "frozen frontend mismatch"
            );
        }
        Err(error) => panic!("freeze prepared frontend: {error}"),
    }
    let frozen = frozen.to_str().expect("UTF-8 frontend output");
    assert!(output.is_absolute() && !frozen.contains(['\n', '\r']));
    println!("cargo:rerun-if-changed={frozen}");
    println!("cargo:rustc-env=ANVL_BUILT_FRONTEND={frozen}");
    println!("cargo:rustc-cfg=anvl_built_frontend");
    println!("cargo:built_frontend=1");
}
