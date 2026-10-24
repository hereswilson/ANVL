#![forbid(unsafe_code)]

#[allow(dead_code)] // Build uses the compiler half; the library uses the linker half.
#[path = "src/dev_sdk.rs"]
mod dev_sdk;

fn main() {
    if std::env::var_os("CARGO_FEATURE_NATIVE_DEV").is_none() {
        return;
    }
    let target = std::env::var("TARGET").expect("Cargo target");
    let rustc = std::env::var_os("RUSTC").expect("Cargo rustc");
    let result = std::process::Command::new(rustc)
        .args(["--print", "sysroot"])
        .output()
        .expect("Rust sysroot");
    assert!(
        result.status.success(),
        "cannot resolve the pinned Rust sysroot"
    );
    let sysroot = String::from_utf8(result.stdout).expect("UTF-8 sysroot");
    let sysroot = sysroot.trim();
    let sdk = dev_sdk::Sdk::admit(&target, std::path::Path::new(sysroot))
        .expect("pinned native SDK admission");
    let output = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo output"));
    sdk.compile_runtime(
        std::path::Path::new("src/shared/native_runtime.c"),
        &output.join("anvl-native-runtime.obj"),
    )
    .expect("pinned native runtime build");
    if target == "x86_64-pc-windows-msvc" {
        sdk.compile_runtime(
            std::path::Path::new("src/shared/native_launcher_windows.c"),
            &output.join("anvl-native-launcher.obj"),
        )
        .expect("pinned native launcher build");
        sdk.check_link_inputs().expect("native launcher SDK pins");
        let result = std::process::Command::new(sdk.linker.path())
            .args(&sdk.link_before)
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
    println!("cargo:rustc-env=ANVL_NATIVE_RUST_SYSROOT={sysroot}");
    println!("cargo:rerun-if-changed=src/shared/native_runtime.c");
    println!("cargo:rerun-if-changed=src/shared/native_numeric.h");
    println!("cargo:rerun-if-changed=src/shared/native_aggregate_runtime.h");
    println!("cargo:rerun-if-changed=src/shared/native_owned_runtime.h");
    println!("cargo:rerun-if-changed=src/shared/native-sdk.json");
    println!("cargo:rerun-if-changed=src/shared/native_launcher_windows.c");
    println!("cargo:rerun-if-changed=src/shared/native_sandbox_linux.h");
    println!("cargo:rerun-if-env-changed=LOCALAPPDATA");
}
