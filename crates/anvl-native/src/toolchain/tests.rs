use super::*;
use std::{
    fs,
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT: AtomicU64 = AtomicU64::new(0);

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let root =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/native-toolchain-tests");
        fs::create_dir_all(&root).unwrap();
        let path = root.join(format!(
            "{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path.canonicalize().unwrap())
    }
}

// Test scratch is deliberately retained for inspection; no broad cleanup.

#[test]
fn known_hash_accepts_original_bytes_and_rejects_changed_or_missing_bytes() {
    let scratch = Scratch::new();
    let path = scratch.0.join("pin");
    fs::write(&path, b"hello").unwrap();
    let bound = pin(
        &path,
        "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824",
    )
    .unwrap();
    fs::write(&path, b"jello").unwrap();
    assert_eq!(bound.check(), Err(ToolchainError::StaleInput));
    assert!(matches!(
        pin(&scratch.0.join("absent"), &"0".repeat(64)),
        Err(ToolchainError::MissingInput)
    ));
    assert!(matches!(
        pin(&path, "not-a-digest"),
        Err(ToolchainError::Manifest)
    ));
}

#[test]
fn workspaces_and_generated_outputs_cannot_escape_or_overwrite() {
    let scratch = Scratch::new();
    assert!(fresh_directory(&scratch.0).is_ok());
    assert_eq!(
        relative(&scratch.0, "../tool"),
        Err(ToolchainError::InvalidPath)
    );
    assert_eq!(
        relative(&scratch.0, "./tool"),
        Err(ToolchainError::InvalidPath)
    );
    assert_eq!(
        relative(&scratch.0, &path_text(&scratch.0).unwrap()),
        Err(ToolchainError::InvalidPath)
    );
    let output = scratch.0.join("module.o");
    write_new(&output, b"original").unwrap();
    assert_eq!(
        write_new(&output, b"replacement"),
        Err(ToolchainError::ExistingOutput)
    );
    assert_eq!(fs::read(&output).unwrap(), b"original");
    assert_eq!(
        fresh_directory(&scratch.0),
        Err(ToolchainError::ExistingOutput)
    );
}

#[test]
fn adjacent_runtime_file_is_rejected_before_loader_execution() {
    let scratch = Scratch::new();
    let library = scratch.0.join("lib");
    fs::create_dir(&library).unwrap();
    fs::create_dir(library.join("clang")).unwrap();
    assert_eq!(reject_runtime_shadows(&scratch.0), Ok(()));
    fs::write(library.join("libc.so.6"), b"shadow").unwrap();
    assert_eq!(
        reject_runtime_shadows(&scratch.0),
        Err(ToolchainError::RuntimeResolution)
    );
}

#[test]
fn reused_handle_checks_runtime_shadow_before_creating_or_compiling_input() {
    let scratch = Scratch::new();
    let fake_sdk = scratch.0.join("sdk");
    fs::create_dir(&fake_sdk).unwrap();
    fs::create_dir(fake_sdk.join("lib")).unwrap();
    // A handle double isolates ordering; it is not actual SDK evidence.
    let absent = scratch.0.join("absent-tool");
    let mut tools = Toolchain {
        llvm_root: fake_sdk.clone(),
        tools: [absent.clone(), absent.clone(), absent.clone()],
        loader: absent.clone(),
        limiter: absent.clone(),
        runner: absent,
        pins: vec![],
        libraries: BTreeMap::new(),
        sequence: 0,
    };
    fs::write(fake_sdk.join("lib/libc.so.6"), b"added after admission").unwrap();
    let work = scratch.0.join("work");
    fs::create_dir(&work).unwrap();
    assert_eq!(
        tools.compile(
            &work,
            "define i64 @f() { ret i64 42 }",
            OptimizationLevel::O0
        ),
        Err(ToolchainError::RuntimeResolution)
    );
    assert!(!work.join("input.ll").exists());
    assert_eq!(tools.sequence, 0);
}

#[test]
fn artifacts_are_regular_nonempty_and_bounded() {
    let scratch = Scratch::new();
    let empty = scratch.0.join("empty");
    fs::write(&empty, b"").unwrap();
    assert_eq!(
        regular_artifact(&empty),
        Err(ToolchainError::InvalidArtifact)
    );
    assert_eq!(
        regular_artifact(&scratch.0),
        Err(ToolchainError::InvalidArtifact)
    );
    let oversized = scratch.0.join("oversized");
    File::create(&oversized)
        .unwrap()
        .set_len(MAX_ARTIFACT_BYTES as u64 + 1)
        .unwrap();
    assert_eq!(
        regular_artifact(&oversized),
        Err(ToolchainError::InvalidArtifact)
    );
}

#[test]
#[cfg(unix)]
fn symlink_pins_and_output_parent_aliases_are_rejected() {
    use std::os::unix::fs::symlink;
    let scratch = Scratch::new();
    let path = scratch.0.join("pin");
    fs::write(&path, b"hello").unwrap();
    let alias = scratch.0.join("alias");
    symlink(&path, &alias).unwrap();
    assert!(matches!(
        pin(
            &alias,
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
        ),
        Err(ToolchainError::InvalidPath)
    ));
    let outside = Scratch::new();
    let parent = scratch.0.join("parent");
    symlink(&outside.0, &parent).unwrap();
    assert_eq!(directory(&parent), Err(ToolchainError::InvalidPath));
}

#[test]
#[cfg(unix)]
fn resolved_libraries_must_match_exact_sonames_paths_and_complete_set() {
    let scratch = Scratch::new();
    let library = scratch.0.join("libx");
    let loader = scratch.0.join("ld");
    fs::write(&library, b"lib").unwrap();
    fs::write(&loader, b"ld").unwrap();
    let expected = BTreeMap::from([
        ("libx.so.1".into(), library.clone()),
        ("ld-linux-x86-64.so.2".into(), loader.clone()),
    ]);
    let listed = format!(
        "linux-vdso.so.1 (0x123)\n libx.so.1 => {} (0x123)\n {} (0x456)\n",
        library.display(),
        loader.display()
    );
    assert_eq!(validate_resolution(listed.as_bytes(), &expected), Ok(()));
    // Actual pinned loader --list uses this arrow form for its interpreter.
    let self_arrow = listed.replace(
        &format!("{} (0x456)", loader.display()),
        &format!("{} => {} (0x456)", loader.display(), loader.display()),
    );
    assert_eq!(
        validate_resolution(self_arrow.as_bytes(), &expected),
        Ok(())
    );
    assert_eq!(
        validate_resolution(
            listed.replace("libx.so.1", "liby.so.1").as_bytes(),
            &expected
        ),
        Err(ToolchainError::RuntimeResolution)
    );
    assert_eq!(
        validate_resolution(
            format!("{} (0x123)\n", loader.display()).as_bytes(),
            &expected
        ),
        Err(ToolchainError::RuntimeResolution)
    );
    assert_eq!(
        validate_resolution(
            format!("{listed}libx.so.1 => {} (0x789)\n", library.display()).as_bytes(),
            &expected
        ),
        Err(ToolchainError::RuntimeResolution)
    );
    let foreign = scratch.0.join("foreign");
    fs::write(&foreign, b"other").unwrap();
    assert_eq!(
        validate_resolution(
            listed
                .replace(&path_text(&library).unwrap(), &path_text(&foreign).unwrap())
                .as_bytes(),
            &expected
        ),
        Err(ToolchainError::RuntimeResolution)
    );
}

#[test]
fn missing_repository_is_rejected_before_tool_execution() {
    let scratch = Scratch::new();
    let missing = scratch.0.join("absent");
    assert_eq!(
        Toolchain::admit(&missing, &missing, &"0".repeat(64), &scratch.0).unwrap_err(),
        ToolchainError::InvalidPath
    );
}

#[test]
#[ignore = "actual pinned Linux SDK; ANVL_NATIVE_RUNNER and ANVL_NATIVE_RUNNER_SHA256 from trusted local build"]
fn pinned_llvm_builds_and_inspects_objects_at_both_levels() {
    let scratch = Scratch::new();
    let repository = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let runner = PathBuf::from(std::env::var("ANVL_NATIVE_RUNNER").unwrap());
    let runner_sha = std::env::var("ANVL_NATIVE_RUNNER_SHA256").unwrap();
    let mut tools = Toolchain::admit(&repository, &runner, &runner_sha, &scratch.0).unwrap();
    for (name, level) in [("o0", OptimizationLevel::O0), ("o2", OptimizationLevel::O2)] {
        let work = scratch.0.join(name);
        fs::create_dir(&work).unwrap();
        let object = tools
            .compile(
                &work,
                "define i64 @independent_fixture() { ret i64 42 }\n",
                level,
            )
            .unwrap();
        let bytes = fs::read(object).unwrap();
        assert!(bytes.len() >= 64);
        assert_eq!(&bytes[..6], b"\x7fELF\x02\x01");
        assert_eq!(&bytes[16..20], &[1, 0, 62, 0]);
    }
    let bad = scratch.0.join("bad");
    fs::create_dir(&bad).unwrap();
    assert_eq!(
        tools
            .compile(&bad, "not LLVM IR\n", OptimizationLevel::O0)
            .unwrap_err(),
        ToolchainError::ToolFailure
    );
    let wrong_runner = scratch.0.join("wrong-runner");
    fs::create_dir(&wrong_runner).unwrap();
    assert_eq!(
        Toolchain::admit(&repository, &runner, &"0".repeat(64), &wrong_runner).unwrap_err(),
        ToolchainError::StaleInput
    );
    assert_eq!(fs::read_dir(&wrong_runner).unwrap().count(), 0);
    let wrong_repository = scratch.0.join("wrong-repository");
    fs::create_dir_all(wrong_repository.join("experiments/native-backend-001")).unwrap();
    fs::write(
        wrong_repository.join(RUNTIME_MANIFEST),
        b"{\"tool_directory\":\"/unapproved\"}",
    )
    .unwrap();
    let wrong_manifest = scratch.0.join("wrong-manifest");
    fs::create_dir(&wrong_manifest).unwrap();
    assert_eq!(
        Toolchain::admit(&wrong_repository, &runner, &runner_sha, &wrong_manifest).unwrap_err(),
        ToolchainError::StaleInput
    );
    assert_eq!(fs::read_dir(&wrong_manifest).unwrap().count(), 0);
}
