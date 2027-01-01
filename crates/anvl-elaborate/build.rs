#![forbid(unsafe_code)]

// Propagates the pinned native SDK's availability to this crate's own targets.
// `anvl-native` declares `links = "anvl_native_sdk"`, so Cargo exports its
// build-script metadata as `DEP_ANVL_NATIVE_SDK_AVAILABLE`. The native CLI
// test needs that toolchain; without it the test is skipped rather than
// failed, and the interpreter path stays fully exercised.
fn main() {
    println!("cargo:rerun-if-env-changed=ANVL_PREPARE_FRONTEND");
    println!("cargo:rerun-if-env-changed=DEP_ANVL_NATIVE_SDK_FRONTEND_IDENTITY");
    let identity = if std::env::var("ANVL_PREPARE_FRONTEND").as_deref() == Ok("1") {
        let stamp = std::env::var("DEP_ANVL_NATIVE_SDK_FRONTEND_IDENTITY")
            .expect("missing native frontend build identity");
        assert!(stamp.len() == 64 && stamp.bytes().all(|b| b.is_ascii_hexdigit()));
        stamp
    } else {
        String::new()
    };
    println!("cargo:rustc-env=ANVL_FRONTEND_IDENTITY={identity}");
    println!("cargo:rustc-check-cfg=cfg(anvl_built_frontend)");
    println!("cargo:rerun-if-env-changed=DEP_ANVL_NATIVE_SDK_BUILT_FRONTEND");
    if std::env::var("DEP_ANVL_NATIVE_SDK_BUILT_FRONTEND").as_deref() == Ok("1") {
        println!("cargo:rustc-cfg=anvl_built_frontend");
    }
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
    // The parser accepts 256 levels, and as many nested calls need about 1 MiB of stack. That
    // is all Windows gives to a main thread. Take 8 MiB, as on Linux.
    if std::env::var("TARGET").as_deref() == Ok("x86_64-pc-windows-msvc") {
        println!("cargo:rustc-link-arg-bin=anvl=/STACK:8388608");
    } else if std::env::var("TARGET").as_deref() == Ok("x86_64-pc-windows-gnu") {
        println!("cargo:rustc-link-arg-bin=anvl=-Wl,--stack,8388608");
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
        // The bootstrap example and its tests run the pinned tools themselves, and find some of
        // them in the folder of the pinned Rust, as `anvl-native` does.
        let rustc = std::env::var_os("RUSTC").expect("Cargo rustc");
        let root = std::process::Command::new(rustc)
            .args(["--print", "sysroot"])
            .output()
            .expect("Rust sysroot");
        let root = String::from_utf8(root.stdout).expect("UTF-8 sysroot");
        println!("cargo:rustc-env=ANVL_NATIVE_RUST_SYSROOT={}", root.trim());
    }
}
