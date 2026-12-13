#![cfg(feature = "cli")]

use std::{fs, path::Path, process::Command};

fn cli(verb: &str, source: impl AsRef<Path>) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_anvl"));
    cmd.env_remove("ANVL_PROFILE_COMPILE")
        .arg(verb)
        .arg(source.as_ref());
    cmd
}

fn work_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("anvl llvm {name} {}", std::process::id()));
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
    }
    #[cfg(not(unix))]
    fs::create_dir(&dir).unwrap();
    dir
}

fn rejected(cmd: &mut Command, reason: &str) {
    let out = cmd.output().unwrap();
    assert_eq!(out.status.code(), Some(1), "{cmd:?} {out:?}");
    assert!(out.stdout.is_empty(), "{cmd:?} {out:?}");
    assert!(
        String::from_utf8_lossy(&out.stderr).contains(reason),
        "{cmd:?} {out:?}"
    );
}

#[test]
fn hosted_llvm_requires_native_execution_and_excludes_cross_exports() {
    let reason = "--llvm requires --native or --compare-native and cannot be combined with object or IR export";
    let source = "../../examples/quickstart.anvl";
    rejected(cli("run", source).arg("--llvm"), reason);

    let dir = work_dir("conflicts");
    let path = dir.join("out");
    for flags in [
        ["--llvm", "--emit-llvm", "thumbv7m-none-eabi"],
        ["--emit-object", "aarch64-unknown-linux-gnu", "--llvm"],
    ] {
        rejected(
            cli("build", source)
                .arg("--native")
                .args(flags)
                .arg("-o")
                .arg(&path),
            reason,
        );
        assert!(!path.exists());
    }
    fs::remove_dir(dir).unwrap();
}

#[cfg(not(anvl_llvm_sdk))]
#[test]
fn llvm_needs_the_pinned_sdk_even_when_comparing_with_the_interpreter() {
    for mode in ["--native", "--compare-native"] {
        rejected(
            cli("run", "../../examples/quickstart.anvl").args([mode, "--llvm"]),
            if cfg!(anvl_native_sdk) {
                "LLVM SDK unavailable"
            } else {
                "native SDK unavailable"
            },
        );
    }
}

#[cfg(all(
    anvl_llvm_sdk,
    any(target_os = "linux", target_os = "windows"),
    target_arch = "x86_64"
))]
mod hosted {
    use super::*;
    use std::env::consts::EXE_SUFFIX;

    #[test]
    fn unsupported_scalars_never_fall_back_or_write_a_program() {
        let dir = work_dir("rejected");
        let app = dir.join(format!("app{EXE_SUFFIX}"));
        for source in [
            "../../examples/basics/17_float_mul.anvl",
            "../../examples/basics/main_args/twins/05_u128_bounds.anvl",
        ] {
            for mode in ["--native", "--compare-native"] {
                rejected(
                    cli("run", source).args([mode, "--llvm"]),
                    "LLVM scalar type",
                );
            }
            rejected(
                cli("build", source)
                    .args(["--native", "--llvm", "-o"])
                    .arg(&app),
                "LLVM scalar type",
            );
            assert!(!app.exists());
        }
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn both_native_optimization_levels_use_llvm_for_array_loops() {
        for opt in ["none", "speed"] {
            let out = cli("run", "../../examples/basics/programs/06_signed_stats.anvl")
                .env("ANVL_PROFILE_COMPILE", "1")
                .args(["--native", "--llvm", "--native-opt", opt])
                .output()
                .unwrap();
            assert!(out.status.success(), "{opt}: {out:?}");
            // Five negatives, a range of 34 and a sum of 24.
            assert_eq!(out.stdout, b"5034024\n");
            let report = String::from_utf8(out.stderr).unwrap();
            assert!(report.contains("compile stage: LLVM"), "{report}");
            assert!(!report.contains("compile stage: Cranelift"), "{report}");
            assert!(report.contains("compile stage: native child:"), "{report}");
        }
    }

    fn expect(cmd: &mut Command, diagnostic: &str, expected: Result<&str, &str>) {
        let out = cmd.output().unwrap();
        let (status, value, error) = match expected {
            Ok(value) => (0, format!("{value}\n"), String::new()),
            Err(reason) => (
                1,
                String::new(),
                format!("anvl: program panicked: {reason}\n"),
            ),
        };
        assert_eq!(out.status.code(), Some(status), "{cmd:?} {out:?}");
        assert_eq!(out.stdout, value.as_bytes(), "{cmd:?} {out:?}");
        let stderr = String::from_utf8(out.stderr).unwrap();
        let diagnostics = stderr
            .lines()
            .skip_while(|s| s.starts_with("generic copies: "))
            .collect::<Vec<_>>();
        assert_eq!(
            diagnostics,
            format!("{diagnostic}{error}").lines().collect::<Vec<_>>(),
            "{cmd:?} {stderr}"
        );
    }

    fn compare(source: impl AsRef<Path>, args: &[&str], expected: Result<&str, &str>) {
        expect(
            cli("run", source)
                .args(["--compare-native", "--llvm"])
                .args(args),
            "native: matched\n",
            expected,
        );
    }

    #[test]
    fn checked_division_and_remainder_survive_standalone_packaging() {
        let dir = work_dir("quotient");
        let source = dir.join("quotient.anvl");
        let app = dir.join(format!("signed arithmetic{EXE_SUFFIX}"));
        fs::write(
            &source,
            r#"module main;
fn quotient(a: i64, b: i64) -> i64 !{panic} { a / b }
fn rem(a: i64, b: i64) -> i64 !{panic} { a % b }
fn main(a: i64, b: i64, r: bool) -> i64 !{panic} {
    if r { rem(a, b) } else { quotient(a, b) }
}"#,
        )
        .unwrap();
        // Both operations must panic on MIN / -1, including the otherwise zero remainder.
        let min = "-9223372036854775808";
        compare(&source, &[min, "-1", "true"], Err("Overflow"));
        let built = cli("build", &source)
            .args(["--native", "--llvm", "-o"])
            .arg(&app)
            .output()
            .unwrap();
        assert!(built.status.success(), "{built:?}");
        fs::remove_file(source).unwrap();
        for (args, result) in [
            (["-17", "3", "false"], Ok("-5")),
            (["-17", "3", "true"], Ok("-2")),
            ([min, "1", "false"], Ok(min)),
            ([min, "-1", "false"], Err("Overflow")),
            ([min, "-1", "true"], Err("Overflow")),
            (["17", "0", "false"], Err("DivideByZero")),
            (["17", "0", "true"], Err("DivideByZero")),
        ] {
            expect(
                Command::new(&app)
                    .env_remove("ANVL_PROFILE_COMPILE")
                    .env("PATH", dir.join("no-toolchain"))
                    .args(args),
                "",
                result,
            );
        }
        fs::remove_file(app).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn disjoint_inout_copies_and_distinct_overflow_sites_match() {
        let dir = work_dir("inout");
        let source = dir.join("pairs.anvl");
        fs::write(
            &source,
            r#"module main;
struct Pair { left: u8, right: u8, }
fn add(inout x: Pair, inout y: Pair, n: u8) -> u8 !{panic} {
    x.left = x.left + n;
    y.right = y.right + x.left;
    y.right
}
fn main(n: u8) -> (Pair, Pair, u8) !{panic} {
    var first = Pair { left: 2_u8, right: 5_u8 };
    var second = first;
    let sum = add(inout first, inout second, n);
    (first, second, sum)
}"#,
        )
        .unwrap();
        compare(
            &source,
            &["248"],
            Ok("(Pair { left: 250, right: 5 }, Pair { left: 2, right: 255 }, 255)"),
        );
        // Identical payloads, but the complete observation must identify the second
        // addition at 249 and the first at 254, both inside the callee.
        compare(&source, &["249"], Err("Overflow"));
        compare(&source, &["254"], Err("Overflow"));
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn mixed_width_enum_in_array_and_register_pair_retains_only_its_active_payload() {
        let dir = work_dir("tagged");
        let source = dir.join("cells.anvl");
        fs::write(
            &source,
            r#"module main;
enum Slot { Empty, Small(u8), Wide(u64), }
struct Cell { item: Slot, }
fn relay(x: Cell) -> Cell { x }
fn main(i: usize) -> Cell !{panic} {
    let empty = Cell { item: Slot::Empty };
    var cells = [empty; 3];
    cells[0_usize] = Cell { item: Slot::Wide(18446744073709551615_u64) };
    cells[1_usize] = Cell { item: Slot::Small(253_u8) };
    relay(cells[i])
}"#,
        )
        .unwrap();
        for (i, result) in [
            ("0", Ok("Cell { item: Slot::Wide(18446744073709551615) }")),
            ("1", Ok("Cell { item: Slot::Small(253) }")),
            ("2", Ok("Cell { item: Slot::Empty }")),
            ("3", Err("Bounds")),
        ] {
            compare(&source, &[i], result);
        }
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn nested_payload_move_drops_the_unused_box_and_preserves_explicit_panic_text() {
        let dir = work_dir("payload");
        let source = dir.join("packet.anvl");
        fs::write(
            &source,
            r#"module main;
enum Packet { Numbers((Box<u8>, Box<u8>)), Empty, }
fn select(take p: Packet) -> u8 !{panic} {
    match take p {
        Packet::Numbers((_, kept)) => unbox(take kept),
        Packet::Empty => panic("empty 🦀"),
    }
}
fn main(n: u8) -> u8 !{panic, alloc} {
    if n == 0_u8 { select(Packet::Empty) }
    else { select(Packet::Numbers((box(3_u8), box(n)))) }
}"#,
        )
        .unwrap();
        compare(&source, &["47"], Ok("47"));
        compare(&source, &["0"], Err(r#"Explicit("empty 🦀")"#));
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    #[ignore = "run with --release for both LLVM modes and both interpreters on the larger programs"]
    fn real_programs_and_growable_collections_match() {
        let programs = Path::new("../../examples/basics/programs");
        for (file, value) in [
            ("01_gcd_lcm.anvl", "232792560"),
            ("02_prime_sieve.anvl", "1229"),
            ("03_insertion_sort.anvl", "8348416023"),
            ("04_collatz_longest.anvl", "6171"),
            ("05_matrix_multiply.anvl", "32272"),
            ("06_signed_stats.anvl", "5034024"),
            ("07_word_count.anvl", "905"),
            ("08_bank_state_machine.anvl", "5430002"),
            ("09_calculator.anvl", "1711"),
            ("10_binary_tree.anvl", "2600113"),
            ("11_generic_helpers.anvl", "42"),
        ] {
            compare(programs.join(file), &[], Ok(value));
        }
        compare(
            "../../examples/word_frequency.anvl",
            &["--std", "--", "--llvm é 水 é --llvm --llvm"],
            Ok("--llvm 3\né 2\n水 1"),
        );
    }
}
