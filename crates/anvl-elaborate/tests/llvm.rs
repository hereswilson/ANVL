#![cfg(feature = "cli")]

use std::{fs, path::Path, process::Command};

const THUMB: &str = "thumbv7m-none-eabi";
const RV64: &str = "riscv64-unknown-linux-gnu";

#[test]
fn telemetry_ir_has_one_export_and_no_runtime_imports() {
    let work = std::env::temp_dir().join(format!("anvl llvm telemetry {}", std::process::id()));
    fs::create_dir(&work).unwrap();
    let source = Path::new("../../examples/telemetry-validation/validator.anvl");
    for target in [THUMB, "riscv32-unknown-elf"] {
        let path = work.join(format!("{target}.ll"));
        let result = export(source, &path, target, &[]);
        assert!(result.status.success(), "{result:?}");
        let ir = fs::read_to_string(&path).unwrap();
        let exports = ir
            .lines()
            .filter(|s| s.starts_with("define ") && !s.starts_with("define internal "))
            .collect::<Vec<_>>();
        assert_eq!(exports.len(), 1);
        assert!(exports[0].contains("@anvl_entry("));
        for line in ir.lines().map(str::trim) {
            assert!(
                !line.starts_with("declare ")
                    && !line.starts_with('@')
                    && !line.contains("alloca "),
                "{line}"
            );
        }
        fs::remove_file(path).unwrap();
    }
    fs::remove_dir(work).unwrap();
}

#[test]
#[ignore = "requires Python 3, Clang, ld.lld, qemu-system-arm and qemu-system-riscv32"]
fn firmware_meets_image_and_stack_budgets_on_both_emulated_boards() {
    let status = Command::new(if cfg!(windows) { "python" } else { "python3" })
        .args([
            "-B",
            "tests/freestanding/boards.py",
            env!("CARGO_BIN_EXE_anvl"),
        ])
        .status()
        .unwrap();
    assert!(status.success());
}

fn export(source: &Path, ir: &Path, triple: &str, extra: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_anvl"))
        .arg("build")
        .arg(source)
        .args(["--native", "--emit-llvm", triple])
        .args(extra)
        .arg("-o")
        .arg(ir)
        .output()
        .unwrap()
}

#[test]
fn freestanding_rejects_unsupported_programs_and_conflicting_outputs_before_writing() {
    let work = std::env::temp_dir().join(format!("anvl llvm rejection {}", std::process::id()));
    fs::create_dir(&work).unwrap();
    let source = work.join("rejected.anvl");
    let ir = work.join("out.ll");
    for (body, reason) in [
        (
            "fn main(x:u8)->u8 !{panic} { x + 1_u8 }",
            "freestanding requires no effects",
        ),
        ("fn main(x:usize)->usize !{} { x }", "fixed 8/16/32-bit"),
        ("fn main(x:u64)->u64 !{} { x }", "fixed 8/16/32-bit"),
        (
            "fn recur(x:u8)->u8 !{} { recur(x) } fn main(x:u8)->u8 !{} { recur(x) }",
            "freestanding recursion",
        ),
    ] {
        fs::write(&source, format!("module main; {body}")).unwrap();
        let result = export(&source, &ir, THUMB, &[]);
        assert_eq!(result.status.code(), Some(1), "{result:?}");
        assert!(
            String::from_utf8_lossy(&result.stderr).contains(reason),
            "{result:?}"
        );
        assert!(!ir.exists());
    }
    fs::write(&source, "module main; fn main()->u8 !{} { 42_u8 }").unwrap();
    for (target, extra, reason) in [
        ("host", &[][..], "unsupported LLVM target"),
        (
            "aarch64-apple-darwin\"; fake",
            &[][..],
            "unsupported LLVM target",
        ),
        (
            THUMB,
            &["--emit-object", "aarch64-unknown-linux-gnu"][..],
            "usage",
        ),
        (THUMB, &["--emit-llvm", RV64][..], "usage"),
        (
            THUMB,
            &["--native-opt", "speed"][..],
            "--native-opt selects Cranelift",
        ),
    ] {
        let result = export(&source, &ir, target, extra);
        assert_eq!(result.status.code(), Some(1));
        assert!(
            String::from_utf8_lossy(&result.stderr).contains(reason),
            "{result:?}"
        );
        assert!(!ir.exists());
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(work).unwrap();
}

#[test]
fn freestanding_uses_the_selected_abi_and_preserves_existing_files() {
    let work = std::env::temp_dir().join(format!("anvl llvm output {}", std::process::id()));
    fs::create_dir(&work).unwrap();
    let source = work.join("flag.anvl");
    fs::write(
        &source,
        "module main; fn main(x:i16,y:i16)->bool !{} { x < y }",
    )
    .unwrap();
    for (target, declaration) in [
        (THUMB, "define i32 @anvl_entry(i32 %a0, i32 %a1) nounwind"),
        (
            RV64,
            "define signext i32 @anvl_entry(i32 signext %a0, i32 signext %a1) nounwind",
        ),
    ] {
        let ir = work.join(format!("{target}.ll"));
        let result = export(&source, &ir, target, &[]);
        assert!(result.status.success(), "{result:?}");
        let text = fs::read_to_string(&ir).unwrap();
        assert!(text.starts_with(&format!("target triple = \"{target}\"\n")));
        assert!(text.contains(declaration), "{text}");
        assert!(text.contains("icmp slt i16"), "{text}");
        let other = if target == RV64 { THUMB } else { RV64 };
        let duplicate = export(&source, &ir, other, &[]);
        assert_eq!(duplicate.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&duplicate.stderr).contains("cannot write LLVM IR"));
        assert_eq!(fs::read_to_string(&ir).unwrap(), text);
        fs::remove_file(ir).unwrap();
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(work).unwrap();
}
