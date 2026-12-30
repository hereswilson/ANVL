//! Trusted two-stage build only. This digest detects stale or damaged inputs.
//! It does not authenticate a bundle supplied by an untrusted producer.
use sha2::{Digest, Sha256};
use std::{fs, path::Path};

// Keep reads bounded by the standalone image ceiling.
pub const MAX: usize = 256 * 1024 * 1024;

fn absorb(hash: &mut Sha256, bytes: &[u8]) {
    hash.update((bytes.len() as u64).to_le_bytes());
    hash.update(bytes);
}

fn add(root: &Path, path: &Path, hash: &mut Sha256) {
    let entry = root.join(path);
    let kind = entry
        .symlink_metadata()
        .expect("frontend build input")
        .file_type();
    if kind.is_dir() {
        let mut children = fs::read_dir(entry)
            .expect("frontend input directory")
            .map(|item| item.expect("frontend input").file_name())
            .collect::<Vec<_>>();
        children.sort();
        for name in children {
            if name != "bin" || !path.ends_with("src") {
                add(root, &path.join(name), hash);
            }
        }
    } else {
        assert!(kind.is_file(), "expected ordinary frontend build input");
        let name = path
            .to_str()
            .expect("UTF-8 compiler input path")
            .replace('\\', "/");
        if matches!(
            path.extension().and_then(|ext| ext.to_str()),
            Some("rs" | "anvl" | "json" | "c" | "h" | "toml" | "lock" | "txt")
        ) {
            absorb(hash, name.as_bytes());
            absorb(hash, &fs::read(entry).expect("read compiler input"));
        }
    }
}

pub fn inputs(watch: bool) -> [u8; 32] {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut hash = Sha256::new();
    absorb(&mut hash, b"ANVL fixed frontend build 1");
    absorb(&mut hash, std::env::consts::OS.as_bytes());
    absorb(&mut hash, std::env::consts::ARCH.as_bytes());
    let mut input = |path: &str| {
        if watch {
            println!("cargo:rerun-if-changed=../../{path}");
        }
        add(&root, Path::new(path), &mut hash);
    };
    // Conservative dependency closure of prepare_frontend. Exclude unrelated
    // CLI binaries, integration tests, benchmarks and build products.
    for name in [
        "alloc-config",
        "diagnostic",
        "elaborate",
        "native",
        "resolve",
        "runtime",
        "semantic",
        "spec",
        "ssa",
        "syntax",
        "type",
    ] {
        input(&format!("crates/anvl-{name}/Cargo.toml"));
        input(&format!("crates/anvl-{name}/src"));
    }
    for path in [
        "Cargo.lock",
        "Cargo.toml",
        "rust-toolchain.toml",
        ".cargo/config.toml",
        "crates/anvl-elaborate/build.rs",
        "crates/anvl-native/build.rs",
        "crates/anvl-native/frontend_build.rs",
        "crates/anvl-elaborate/examples/prepare_frontend.rs",
        "crates/anvl-elaborate/examples/support/bootstrap_program.rs",
        "crates/anvl-elaborate/examples/support/bootstrap_short.rs",
        "crates/anvl-elaborate/src/bin/anvl/frontend_sources.rs",
        "crates/anvl-elaborate/src/bin/anvl/self_hosted.anvl",
        "examples/bootstrap",
        "library/vec.anvl",
        "library/map.anvl",
        "library/string_builder.anvl",
        "examples/log-analysis/shared/shared.anvl",
        "examples/log-analysis/log-stream-0.1/types.anvl",
        "examples/log-analysis/log-stream-0.1/bindings.json",
        "spec/schemas",
        "spec/unicode/DerivedCoreProperties-17.0.0.txt",
        "spec/unicode/confusables-17.0.0.txt",
    ] {
        input(path);
    }
    hash.finalize().into()
}

pub fn hex(identity: [u8; 32]) -> String {
    use std::fmt::Write;
    let mut text = String::with_capacity(64);
    for byte in identity {
        write!(text, "{byte:02x}").unwrap();
    }
    text
}

pub fn stamp(identity: [u8; 32], raw: &[u8]) -> [u8; 32] {
    Sha256::new()
        .chain_update(identity)
        .chain_update(raw)
        .finalize()
        .into()
}
