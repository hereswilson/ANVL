#![forbid(unsafe_code)]

// Propagates the pinned native SDK's availability to this crate's own targets.
// `anvl-native` declares `links = "anvl_native_sdk"`, so Cargo exports its
// build-script metadata as `DEP_ANVL_NATIVE_SDK_AVAILABLE`. The native CLI
// test needs that toolchain; without it the test is skipped rather than
// failed, and the interpreter path stays fully exercised.
fn main() {
    println!("cargo:rustc-check-cfg=cfg(anvl_release_launcher)");
    println!("cargo:rerun-if-env-changed=ANVL_RELEASE_LAUNCHER");
    if matches!(
        std::env::var("TARGET").as_deref(),
        Ok("x86_64-unknown-linux-gnu" | "x86_64-pc-windows-msvc")
    ) && let Some(path) = std::env::var_os("ANVL_RELEASE_LAUNCHER")
    {
        let path = std::path::Path::new(&path);
        assert!(
            path.is_absolute() && path.is_file() && !path.to_string_lossy().contains(['\n', '\r']),
            "ANVL_RELEASE_LAUNCHER must name an absolute path to the launcher binary"
        );
        println!("cargo:rerun-if-changed={}", path.display());
        println!("cargo:rustc-cfg=anvl_release_launcher");
    }
    println!("cargo:rustc-check-cfg=cfg(anvl_llvm_sdk)");
    println!("cargo:rerun-if-env-changed=DEP_ANVL_NATIVE_SDK_LLVM_AVAILABLE");
    if std::env::var("DEP_ANVL_NATIVE_SDK_LLVM_AVAILABLE").as_deref() == Ok("1") {
        println!("cargo:rustc-cfg=anvl_llvm_sdk");
    }
    println!("cargo:rustc-check-cfg=cfg(anvl_native_sdk)");
    println!("cargo:rerun-if-env-changed=DEP_ANVL_NATIVE_SDK_AVAILABLE");
    if std::env::var("DEP_ANVL_NATIVE_SDK_AVAILABLE").as_deref() == Ok("1") {
        println!("cargo:rustc-cfg=anvl_native_sdk");
    }
}
