#![forbid(unsafe_code)]

// Propagates the pinned native SDK's availability to this crate's own targets.
// `anvl-native` declares `links = "anvl_native_sdk"`, so Cargo exports its
// build-script metadata as `DEP_ANVL_NATIVE_SDK_AVAILABLE`. The native CLI
// test needs that toolchain; without it the test is skipped rather than
// failed, and the interpreter path stays fully exercised.
fn main() {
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
