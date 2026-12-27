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
fn minimal_release_must_not_ignore_the_selected_backend() {
    let dir = work_dir("minimal combination");
    let path = dir.join("out");
    rejected(
        cli("build", "../../examples/quickstart.anvl")
            .args(["--native", "--release", "--llvm", "--minimal", "-o"])
            .arg(&path),
        "--minimal requires the Cranelift backend",
    );
    assert!(!path.exists());
    fs::remove_dir(dir).unwrap();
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

#[test]
fn hosted_export_keeps_checks_and_reuses_a_single_array_without_an_execution_sdk() {
    let dir = work_dir("cross");
    let source = "../../examples/basics/programs/03_insertion_sort.anvl";
    for target in [
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        #[cfg(feature = "native-arm64")]
        "aarch64-unknown-linux-gnu",
    ] {
        let path = dir.join(format!("{target}.ll"));
        let export = || {
            let mut cmd = cli("build", source);
            cmd.args(["--native", "--emit-hosted-llvm", target, "-o"])
                .arg(&path);
            cmd
        };
        let output = export().output().unwrap();
        assert!(output.status.success(), "{output:?}");
        let ir = fs::read_to_string(&path).unwrap();
        assert!(ir.starts_with(&format!("target triple = \"{target}\"")));
        assert_eq!(ir.contains("x86_64_sysvcc"), target.starts_with("x86_64"));
        assert!(ir.contains("call void @anvl_panic("));
        assert!(ir.contains("call { i64, i1 } @llvm.uadd.with.overflow.i64("));
        // One 500-element u64 array, no full-array snapshots in the sort loop.
        assert_eq!(ir.matches("alloca i8, i64 4000,").count(), 1);
        assert!(
            !ir.lines()
                .any(|l| l.contains("memmove") && l.contains("i64 4000,"))
        );
        rejected(&mut export(), "cannot write LLVM IR");
        assert_eq!(fs::read_to_string(&path).unwrap(), ir);
        fs::remove_file(path).unwrap();
    }
    let out = dir.join("no.ll");
    rejected(
        cli("build", source)
            .args(["--native", "--emit-hosted-llvm", "thumbv7m-none-eabi", "-o"])
            .arg(&out),
        "unsupported hosted LLVM target",
    );
    rejected(
        cli("build", source)
            .args([
                "--native",
                "--emit-hosted-llvm",
                "aarch64-apple-darwin",
                "--native-opt",
                "none",
                "-o",
            ])
            .arg(&out),
        "--native-opt",
    );
    assert!(!out.exists());
    let mixed = cli("build", "tests/hosted_llvm/mixed.anvl")
        .args([
            "--native",
            "--emit-hosted-llvm",
            "aarch64-apple-darwin",
            "-o",
        ])
        .arg(&out)
        .output()
        .unwrap();
    assert!(mixed.status.success(), "{mixed:?}");
    let ir = fs::read_to_string(&out).unwrap();
    // Scale has a 128-bit first field and is passed by address.
    assert!(ir.contains("alloca i8, i64 32, align 16"));
    fs::remove_file(out).unwrap();
    fs::remove_dir(dir).unwrap();
}

const LENT: &str = "../../examples/basics/app_feedback/reports/lent_array.anvl";
const TABLE_READ: &str = r#"module main;
struct Row { value:u64, tag:u64, }
fn sum(a:[Row;64], b:[Row;64], i:usize)->u64 !{panic} {
    a[i].value + b[63_usize].tag
}
fn main(i:usize)->u64 !{panic} {
    let rows=[Row { value:5_u64, tag:13_u64 };64];
    sum(rows,rows,i)
}"#;

#[test]
fn lent_tables_use_one_buffer_across_repeated_calls_and_reads() {
    let dir = work_dir("lent-ir");
    let read = dir.join("read.anvl");
    fs::write(&read, TABLE_READ).unwrap();
    for (source, bytes) in [(Path::new(LENT), 2_097_152), (read.as_path(), 1024)] {
        let path = dir.join("table.ll");
        let out = cli("build", source)
            .args([
                "--native",
                "--emit-hosted-llvm",
                "x86_64-apple-darwin",
                "-o",
            ])
            .arg(&path)
            .output()
            .unwrap();
        assert!(out.status.success(), "{source:?} {out:?}");
        let ir = fs::read_to_string(&path).unwrap();
        assert!(ir.contains("call void @anvl_panic("));
        assert_eq!(
            ir.matches(&format!("alloca i8, i64 {bytes},")).count(),
            1,
            "{source:?}"
        );
        assert!(
            !ir.lines()
                .any(|l| l.contains("@llvm.memmove")
                    && l.contains(&format!(", i64 {bytes}, i1 false)"))),
            "{source:?}"
        );
        fs::remove_file(path).unwrap();
    }
    fs::remove_file(read).unwrap();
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
    fn lent_tables_keep_versions_bounds_and_repeated_arguments() {
        // Each group ends with a seven-node parent whose first child starts
        // at the previous group boundary. Zero groups underflows at -1.
        for (n, answer) in [
            ("1", Ok("0")),
            ("2", Ok("7")),
            ("3", Ok("14")),
            ("0", Err("Overflow")),
        ] {
            expect(cli("run", LENT).args(["--native", "--llvm", n]), "", answer);
        }
        let dir = work_dir("lent-versions");
        let source = dir.join("case.anvl");
        fs::write(&source, TABLE_READ).unwrap();
        compare(&source, &["1"], Ok("18"));
        compare(&source, &["64"], Err("Bounds"));
        fs::write(
            &source,
            r#"module main;
fn bump(inout a:[u64;64])->u64 !{panic} {
    a[0_usize]=a[0_usize]+1_u64;
    a[0_usize]
}
fn twice(inout a:[u64;64], take_first:bool)->u64 !{panic} {
    let old=a;
    let first=bump(inout a);
    let middle=a;
    let second=bump(inout a);
    let saved=if take_first { old } else { middle };
    saved[0_usize]+first+second
}
fn main(flag:bool)->(u64,u64) !{panic} {
    var a=[3_u64;64];
    let sum=twice(inout a,flag);
    (sum,a[0_usize])
}"#,
        )
        .unwrap();
        compare(&source, &["true"], Ok("(12, 5)"));
        compare(&source, &["false"], Ok("(13, 5)"));
        fs::write(
            &source,
            r#"module main;
struct Row { value:u64, tag:u64, }
fn edit(rows:[Row;64], other:[Row;64], i:usize)->u64 !{panic} {
    var changed=rows;
    changed[i]=Row { value:19_u64, tag:0_u64 };
    changed[i].value+other[i].value
}
fn main(i:usize)->(u64,u64) !{panic} {
    let rows=[Row { value:5_u64, tag:13_u64 };64];
    let result=edit(rows,rows,i);
    (result,rows[i].value)
}"#,
        )
        .unwrap();
        compare(&source, &["63"], Ok("(24, 5)"));
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn large_arrays_in_the_worker_keep_initializers_and_storage_limits() {
        let dir = work_dir("large-entry");
        let source = dir.join("large.anvl");
        let program = |count| {
            format!(
                "module main; fn main(i: usize) -> u8 !{{panic}} {{ var a = [7_u8; {count}]; a[i] = 42_u8; a[0_usize] + a[i] }}"
            )
        };
        fs::write(&source, program(50_000_000)).unwrap();
        expect(
            cli("run", &source).args(["--native", "--llvm", "49999999"]),
            "",
            Ok("49"),
        );
        fs::write(&source, program(64 * 1024 * 1024 + 1)).unwrap();
        rejected(
            cli("run", &source).args(["--native", "--llvm", "0"]),
            "native stack storage budget",
        );
        fs::write(&source, "module main; fn main(i: usize) -> u8 !{panic} { var a = [7_u8; 50000000]; a[i] = 42_u8; if i == 0_usize { a[i] } else { main(0_usize) + a[i] } }").unwrap();
        rejected(
            cli("run", &source).args(["--native", "--llvm", "1"]),
            "native stack storage budget",
        );
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn large_arrays_use_exclusive_access_only_for_committed_writes() {
        let dir = work_dir("large-inout");
        let source = dir.join("borrow.anvl");
        fs::write(
            &source,
            r#"module main;
fn update(inout a: [u64; 2000000], i: usize) -> unit !{panic} {
    a[i] = a[i] + 1_u64;
}
fn main(i: usize) -> u64 !{panic} {
    var a = [7_u64; 2000000];
    update(inout a, i);
    a[i] + a[0_usize]
}"#,
        )
        .unwrap();
        expect(
            cli("run", &source).args(["--native", "--llvm", "1999999"]),
            "",
            Ok("15"),
        );
        fs::write(
            &source,
            r#"module main;
fn local_only(inout a: [u64; 16]) -> u64 !{panic} {
    var local = a;
    local[0_usize] = 42_u64;
    local[0_usize]
}
fn main() -> (u64, u64) !{panic} {
    var a = [7_u64; 16];
    let result = local_only(inout a);
    (result, a[0_usize])
}"#,
        )
        .unwrap();
        compare(&source, &[], Ok("(42, 7)"));
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn unsupported_entry_does_not_fall_back_or_write_a_program() {
        let dir = work_dir("rejected");
        let app = dir.join(format!("app{EXE_SUFFIX}"));
        let source = dir.join("two_words.anvl");
        fs::write(
            &source,
            "module main; fn main(a: text, b: text) -> usize !{panic} { text::byte_len(a) + text::byte_len(b) }",
        )
        .unwrap();
        expect(cli("run", &source).args(["é", "cat"]), "", Ok("5"));
        for mode in ["--native", "--compare-native"] {
            rejected(
                cli("run", &source).args([mode, "--llvm", "é", "cat"]),
                "native text entry requires one text argument",
            );
        }
        rejected(
            cli("build", &source)
                .args(["--native", "--llvm", "-o"])
                .arg(&app),
            "native entry requires read-only scalars or text",
        );
        assert!(!app.exists());
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn scalar_results_and_conversion_boundaries_match() {
        let basics = Path::new("../../examples/basics");
        for (source, expected) in [
            ("17_float_mul.anvl", Ok("3.0")),
            (
                "main_args/twins/05_u128_bounds.anvl",
                Ok("340282366920938463463374607431768211455"),
            ),
            // Each bit in the conversion fixtures denotes an independently checked result.
            ("conversions/12_wide_128.anvl", Ok("8191")),
            ("conversions/24_int_to_float_rounding.anvl", Ok("4095")),
            ("conversions/25_float_width.anvl", Ok("1023")),
            ("conversions/18_float_nan_panics.anvl", Err("Overflow")),
            ("conversions/36_round_overflow_panics.anvl", Err("Overflow")),
        ] {
            compare(basics.join(source), &[], expected);
        }
    }

    #[test]
    fn float_pair_preserves_nan_signed_zero_and_rounding() {
        let dir = work_dir("floats");
        let source = dir.join("ratio.anvl");
        fs::write(
            &source,
            r#"module main;
fn ratio(a: f32, b: f64) -> (f32, f64) !{panic} { (a / a, b / (b - b)) }
fn main(n: i16) -> (f32, f64, f64, bool, i8) !{panic} {
    let z = 0.0_f64 * f64(n);
    match ratio(f32(n), f64(n)) {
        (x, y) => (x, y, z, x != x, i8::round_from(f64(n) / 2.0_f64)),
    }
}"#,
        )
        .unwrap();
        compare(&source, &["0"], Ok("(NaN, NaN, 0.0, true, 0)"));
        compare(&source, &["-5"], Ok("(1.0, -inf, -0.0, false, -3)"));
        // 127.5 rounds away from zero before the i8 range check.
        compare(&source, &["255"], Err("Overflow"));
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn indirect_mixed_arguments_and_direct_wide_return_preserve_both_limbs() {
        let dir = work_dir("mixed");
        let source = dir.join("combine.anvl");
        fs::write(
            &source,
            r#"module main;
fn combine(x: u128, m: f32, d: f64, s: i8) -> u128 !{panic} {
    x * u128::trunc_from(m) + u128::floor_from(d) + u128(-s)
}
fn apply(f: fn(u128, f32, f64, i8) -> u128 !{panic}, x: u128) -> u128 !{panic} {
    f(x, 3.5_f32, 2.5_f64, -3_i8)
}
fn main(x: u128) -> u128 !{panic} { apply(combine, x) }"#,
        )
        .unwrap();
        // 3 * (2^64 - 1) + 5 crosses the limb boundary on the last addition.
        compare(
            &source,
            &["18446744073709551615"],
            Ok("55340232221128654850"),
        );
        compare(
            &source,
            &["18446744073709551617"],
            Ok("55340232221128654856"),
        );
        compare(
            &source,
            &["340282366920938463463374607431768211455"],
            Err("Overflow"),
        );
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn signed_wide_division_checks_the_high_limb_before_dividing() {
        let dir = work_dir("wide");
        let source = dir.join("divide.anvl");
        fs::write(
            &source,
            r#"module main;
fn main(a: i128, b: i128, r: bool) -> i128 !{panic} {
    if r { a % b } else { a / b }
}"#,
        )
        .unwrap();
        let n = "-18446744073709551617";
        let min = "-170141183460469231731687303715884105728";
        compare(&source, &[n, "3", "false"], Ok("-6148914691236517205"));
        compare(&source, &[n, "3", "true"], Ok("-2"));
        compare(&source, &[min, "-1", "false"], Err("Overflow"));
        compare(&source, &[min, "-1", "true"], Err("Overflow"));
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn wide_array_update_preserves_both_limbs_and_the_old_value() {
        let dir = work_dir("wide-update");
        let source = dir.join("wide.anvl");
        fs::write(
            &source,
            r#"module main;
fn main(i: usize) -> (u128, u128, u128) !{panic} {
    var a = [7_u128; 3];
    let old = a;
    a[i] = 18446744073709551617_u128;
    (old[1_usize], a[1_usize], a[2_usize])
}"#,
        )
        .unwrap();
        compare(&source, &["1"], Ok("(7, 18446744073709551617, 7)"));
        compare(&source, &["3"], Err("Bounds"));
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn large_array_updates_preserve_live_copies_across_calls_and_loops() {
        let dir = work_dir("snapshots");
        let source = dir.join("arrays.anvl");
        fs::write(
            &source,
            r#"module main;
fn bump(inout a: [u32; 4096], i: usize) -> u32 !{panic} {
    let old = a;
    a[i] = a[4095_usize] + 1_u32;
    old[i]
}
fn advance(a: [u32; 4096], i: usize) -> [u32; 4096] !{panic} {
    var changed = a;
    changed[i] = a[i] + 10_u32;
    changed
}
fn main(i: usize) -> (u32, u32, u32, u32, u32, u32) !{panic} {
    var a = [2_u32; 4096];
    var b = a;
    let frozen = a;
    b[0_usize] = 99_u32;
    var trace = 0_u32;
    var step = 0_usize;
    while step < 3_usize {
        let before = a;
        let saved = bump(inout a, i);
        b[i] = b[i] + a[i];
        a = advance(a, i);
        assert(before[i] == saved);
        trace = trace * 100_u32 + saved;
        step = step + 1_usize;
    };
    (trace, frozen[i], a[i], b[i], a[0_usize], b[0_usize])
}"#,
        )
        .unwrap();
        // Before each bump the last cell holds 2, 13, 24. The second array
        // accumulates 2 + 3 + 14 + 25 and alone owns the change at index zero.
        compare(&source, &["4095"], Ok("(21324, 2, 35, 44, 2, 99)"));
        compare(&source, &["4096"], Err("Bounds"));
        fs::remove_file(source).unwrap();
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
