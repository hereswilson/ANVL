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

#[test]
fn tagged_rows_reuse_only_dead_versions_within_the_stack_budget() {
    let dir = work_dir("tagged-frames");
    let source = dir.join("rows.anvl");
    let output = dir.join("rows.ll");
    // A u32 discriminant, padding and a u64 payload make each row 16 bytes.
    // One 9 MiB buffer fits. Two live versions or a single 17 MiB one do not.
    for (count, snapshot, fits) in [
        (589824, false, true),
        (589824, true, false),
        (1114112, false, false),
    ] {
        let save = if snapshot { "let saved = rows;" } else { "" };
        let last = if snapshot {
            "saved[0_usize]"
        } else {
            "rows[i]"
        };
        fs::write(
            &source,
            format!(
                r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item: Mark, }}
fn main(i: usize) -> Row !{{panic}} {{
    var rows = [Row {{ item: Mark::Empty }}; {count}];
    {save}
    var j = 0_usize;
    while j < i {{
        rows[j] = Row {{ item: Mark::Wide(4294967303_u64) }};
        j = j + 1_usize;
    }};
    if i == 1_usize {{ {last} }} else {{ rows[0_usize] }}
}}"#
            ),
        )
        .unwrap();
        let mut command = cli("build", &source);
        command
            .args([
                "--native",
                "--emit-hosted-llvm",
                "x86_64-apple-darwin",
                "-o",
            ])
            .arg(&output);
        if fits {
            let out = command.output().unwrap();
            assert!(out.status.success(), "{out:?}");
            let ir = fs::read_to_string(&output).unwrap();
            assert_eq!(ir.matches("alloca i8, i64 9437184,").count(), 1);
            assert!(ir.contains("call void @copy"));
            assert!(ir.contains("switch i32"));
            assert!(ir.contains("call void @anvl_panic("));
            fs::remove_file(&output).unwrap();
        } else {
            rejected(&mut command, "native stack storage budget");
            assert!(!output.exists());
        }
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn cutoff_locals(count: usize, repeats: usize, save: bool) -> String {
    let (old, prior) = if save {
        ("let old=a;", "old[i]")
    } else {
        ("let prior=a[i];", "prior")
    };
    let big = "rows[i]=seed;\n".repeat(repeats);
    let small = "a[i]=5_u64;\n".repeat(repeats);
    format!(
        r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
fn change(inout n:u64,inout a:[u64;16384],i:usize) !{{panic}} {{
    n=n+1_u64;
    a[i]=17_u64;
}}
fn process(inout n:u64,inout side:u64,i:usize)->(u64,u64) !{{panic}} {{
    let seed=Row {{item:Mark::Wide(7_u64)}};
    let fixed=[seed;{count}];
    var rows=[seed;32768];
    {big}
    var a=[5_u64;16384];
    {small}
    {old}
    change(inout n,inout a,i);
    side=match rows[i].item {{Mark::Empty=>0_u64,Mark::Wide(v)=>v,}};
    let extra=match fixed[i].item {{Mark::Empty=>0_u64,Mark::Wide(v)=>v,}};
    side=side+extra;
    ({prior},a[i])
}}
fn main(i:usize)->((u64,u64),u64,u64) !{{panic}} {{
    var n=0_u64;
    var side=0_u64;
    let result=process(inout n,inout side,i);
    (result,n,side)
}}"#
    )
}

#[test]
fn cutoff_local_reuses_complete_versions_only_when_dead() {
    let dir = work_dir("cutoff-local");
    let source = dir.join("calls.anvl");
    let output = dir.join("calls.ll");
    // 68 tagged updates and 68 plain updates force the ranked retry.
    // The second reload cannot trigger the single-address forwarding rule.
    for save in [false, true] {
        fs::write(&source, cutoff_locals(589824, 68, save)).unwrap();
        let out = cli("build", &source)
            .args([
                "--native",
                "--emit-hosted-llvm",
                "x86_64-apple-darwin",
                "-o",
            ])
            .arg(&output)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let ir = fs::read_to_string(&output).unwrap();
        let body = ir
            .split("define internal ")
            .find(|b| b.contains("alloca i8, i64 9437184,"))
            .unwrap();
        let versions = body
            .lines()
            .filter(|line| line.contains("%r") && line.contains(" = alloca i8, i64 131072,"))
            .count();
        assert_eq!(versions, 1 + usize::from(save));
        fs::remove_file(&output).unwrap();
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
fn tagged_row_overflow_preserves_plain_array_reuse() {
    let dir = work_dir("tagged-fallback");
    let source = dir.join("overflow.anvl");
    let output = dir.join("overflow.ll");
    // An ArraySet temporary and its Copy name one value. 65 updates
    // exceed 128 names, whereas 129 exceed 128 distinct values too.
    for count in [65, 129] {
        let updates = "rows[i] = Row { item: Mark::Wide(7_u64) };\n".repeat(count);
        fs::write(
            &source,
            format!(
                r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item: Mark, }}
fn main(i: usize) -> (u8, Row) !{{panic}} {{
    var bytes = [3_u8; 9437184];
    bytes[i] = 42_u8;
    var rows = [Row {{ item: Mark::Empty }}; 4];
    {updates}
    (bytes[0_usize], rows[i])
}}"#
            ),
        )
        .unwrap();
        let out = cli("build", &source)
            .args([
                "--native",
                "--emit-hosted-llvm",
                "x86_64-apple-darwin",
                "-o",
            ])
            .arg(&output)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let ir = fs::read_to_string(&output).unwrap();
        assert_eq!(ir.matches("alloca i8, i64 9437184,").count(), 1);
        let buffers = ir.matches("alloca i8, i64 64,").count();
        if count == 65 {
            assert_eq!(buffers, 1);
        } else {
            assert!(
                buffers > 128,
                "expected complete tagged fallback, got {buffers}"
            );
        }
        fs::remove_file(&output).unwrap();
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn enum_table_source(count: usize, save: bool) -> String {
    let (snapshot, observe) = if save {
        ("let old=a;", "old")
    } else {
        ("", "a")
    };
    format!(
        r#"module main;
enum Mark {{ Empty, Small(u8), Wide(u64), }}
type Table=[Mark;{count}];
fn value(x:Mark)->u64 !{{panic}} {{
    match x {{ Mark::Empty=>0_u64, Mark::Small(n)=>u64(n), Mark::Wide(n)=>n, }}
}}
fn put(i:usize,inout a:Table,clear:bool) !{{panic}} {{
    a[i]=if clear {{ Mark::Empty }} else {{ Mark::Small(19_u8) }};
}}
fn twice(i:usize,inout a:Table)->u64 !{{panic}} {{
    put(i,inout a,false);
    let mid=value(a[i]);
    put(i,inout a,true);
    mid
}}
fn main(i:usize)->(u64,u64,u64) !{{panic}} {{
    var a=[Mark::Wide(4294967303_u64);{count}];
    {snapshot}
    let mid=twice(i,inout a);
    (mid,value(a[i]),value({observe}[i]))
}}"#
    )
}

#[test]
fn enum_table_reuses_dead_versions_but_keeps_the_call_snapshot() {
    let dir = work_dir("enum-slots");
    let source = dir.join("slots.anvl");
    let output = dir.join("slots.ll");
    // Each table is 6 MiB. The caller needs a register and a separate
    // inout local. A live pre-call value requires a third buffer.
    for save in [false, true] {
        fs::write(&source, enum_table_source(393216, save)).unwrap();
        let mut cmd = cli("build", &source);
        cmd.args([
            "--native",
            "--emit-hosted-llvm",
            "x86_64-apple-darwin",
            "-o",
        ])
        .arg(&output);
        if save {
            rejected(&mut cmd, "native stack storage budget");
            assert!(!output.exists());
        } else {
            let out = cmd.output().unwrap();
            assert!(out.status.success(), "{out:?}");
            let ir = fs::read_to_string(&output).unwrap();
            // Two in main, one private entry copy in each of twice and put.
            assert_eq!(ir.matches("alloca i8, i64 6291456,").count(), 4);
            assert!(ir.contains("call void @copy"));
            fs::remove_file(&output).unwrap();
        }
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
fn tagged_reload_reuses_only_dead_parameter_versions() {
    let dir = work_dir("tagged-reload");
    let source = dir.join("reload.anvl");
    let output = dir.join("reload.ll");
    // Each parameter keeps a private entry copy. One 6 MiB table and
    // 5 MiB scratch fit. A live saved version brings the frame to 17 MiB.
    for (save, observe) in [("", "a"), ("let old=a;", "old")] {
        fs::write(
            &source,
            format!(
                r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
type Rows=[Row;393216];
fn flip(i:usize,inout a:Rows,inout b:[Row;4]) !{{panic}} {{
    let first=a[i];
    a[i]=b[i];
    b[i]=first;
}}
fn twice(i:usize,inout a:Rows,inout b:[Row;4])->u64 !{{panic}} {{
    let scratch=[3_u8;5242880];
    {save}
    flip(i,inout a,inout b);
    let mid=match a[i].item {{ Mark::Empty=>0_u64, Mark::Wide(n)=>n, }};
    flip(i,inout a,inout b);
    let last=match {observe}[i].item {{ Mark::Empty=>0_u64, Mark::Wide(n)=>n, }};
    mid+last+u64(scratch[i])
}}
fn main(i:usize)->u64 !{{panic}} {{
    var a=[Row {{item:Mark::Wide(7_u64)}};393216];
    var b=[Row {{item:Mark::Empty}};4];
    twice(i,inout a,inout b)
}}"#
            ),
        )
        .unwrap();
        let mut cmd = cli("build", &source);
        cmd.args([
            "--native",
            "--emit-hosted-llvm",
            "x86_64-apple-darwin",
            "-o",
        ])
        .arg(&output);
        if save.is_empty() {
            let out = cmd.output().unwrap();
            assert!(out.status.success(), "{out:?}");
            let ir = fs::read_to_string(&output).unwrap();
            let twice = ir
                .split("define internal ")
                .filter_map(|s| s.split_once("\n}").map(|(body, _)| body))
                .find(|body| body.contains("alloca i8, i64 5242880,"))
                .expect("twice frame");
            for bytes in [6291456, 64] {
                assert_eq!(
                    twice.matches(&format!("alloca i8, i64 {bytes},")).count(),
                    1
                );
            }
            // Each incoming pointer still supplies exactly one private entry copy.
            for ordinal in [0, 1] {
                assert_eq!(
                    twice
                        .lines()
                        .filter(|line| line.contains("call void @copy")
                            && line.contains(&format!(", ptr %inout{ordinal},")))
                        .count(),
                    1
                );
            }
            fs::remove_file(&output).unwrap();
        } else {
            rejected(&mut cmd, "native stack storage budget");
            assert!(!output.exists());
        }
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn guarded_table_read(n: usize, repeated: bool, returns_text: bool) -> String {
    let (param, arg, extra) = if repeated {
        (",other:Rows", ",rows", "+value(other[i].item)")
    } else {
        ("", "", "")
    };
    let (result, finish, first, last, check) = if returns_text {
        (
            "->text",
            r#"text::concat(line,"!")"#,
            "let a=",
            "let b=",
            r#"if a!="a!" || b!="bc!" || log.body!="abc" { panic("wrong text"); };"#,
        )
    } else {
        ("", "", "", "", "")
    };
    format!(
        r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
struct Log {{ total:u64, body:text, }}
type Rows=[Row;{n}];
fn value(m:Mark)->u64 {{ match m {{Mark::Empty=>0_u64,Mark::Wide(v)=>v,}} }}
fn note(inout log:Log,line:text,rows:Rows{param},i:usize){result} !{{alloc,panic}} {{
    let digit=value(rows[i].item){extra};
    match take log {{
        Log {{total,body}} => {{
            log=Log {{total:total*100_u64+digit,body:text::concat(body,line)}};
        }},
    }};
    {finish}
}}
fn main(i:usize)->(u64,usize) !{{alloc,panic}} {{
    var rows=[Row {{item:Mark::Wide(7_u64)}};{n}];
    var log=Log {{total:0_u64,body:""}};
    {first}note(inout log,"a",rows{arg},i);
    rows[0_usize]=Row {{item:Mark::Empty}};
    {last}note(inout log,"bc",rows{arg},i);
    {check}
    (log.total,text::byte_len(log.body))
}}"#
    )
}

#[test]
fn guarded_table_read_retains_separate_mutable_storage_and_repeated_snapshots() {
    let dir = work_dir("guarded-table");
    let source = dir.join("read.anvl");
    let output = dir.join("read.ll");
    let build = |count, repeated, returns_text| {
        fs::write(&source, guarded_table_read(count, repeated, returns_text)).unwrap();
        let mut cmd = cli("build", &source);
        cmd.args([
            "--native",
            "--emit-hosted-llvm",
            "x86_64-apple-darwin",
            "-o",
        ])
        .arg(&output);
        cmd
    };
    // One 9 MiB buffer fits, an additional caller snapshot cannot.
    for returns_text in [false, true] {
        let out = build(589824, false, returns_text).output().unwrap();
        assert!(out.status.success(), "{out:?}");
        let ir = fs::read_to_string(&output).unwrap();
        let locals = |bytes| {
            let pattern = format!(" = alloca i8, i64 {bytes},");
            ir.lines()
                .filter(|l| l.contains("%local") && l.contains(&pattern))
                .count()
        };
        assert_eq!(locals(9437184), 0);
        assert_eq!(locals(32), 2); // Both Log locals still hold their own u64 and text.
        if returns_text {
            // Two input descriptors and two independent hidden results.
            assert_eq!(locals(24), 4);
        }
        fs::remove_file(&output).unwrap();
        // Two repeated 6 MiB captures and the owner cannot fit together.
        rejected(
            &mut build(393216, true, returns_text),
            "native stack storage budget",
        );
        assert!(!output.exists());
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn nested_tables(saved: bool) -> String {
    let (save, observe) = if saved {
        ("let before=a;", "before")
    } else {
        ("", "a")
    };
    format!(
        r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
type A=[Row;1024];
type B=[Row;1025];
fn value(m:Mark)->u64 {{ match m {{Mark::Empty=>0_u64,Mark::Wide(v)=>v,}} }}
fn peek(rows:A,i:usize)->u64 !{{panic}} {{ value(rows[i].item) }}
fn edit(inout b:B,inout a:A,inout count:u64,i:usize) !{{panic}} {{
    b[i]=Row {{item:Mark::Wide(value(b[i].item)+1_u64)}};
    a[i]=Row {{item:Mark::Wide(value(a[i].item)+value(b[i].item))}};
    count=count+1_u64;
}}
fn visit(i:usize,inout count:u64,inout a:A,inout b:B)->u64 !{{panic}} {{
    {save}
    for round in 0..2_usize {{
        edit(inout b,inout a,inout count,i);
    }};
    peek({observe},i)*100_u64+value(b[i].item)
}}
fn main(i:usize)->(u64,u64,u64,u64) !{{panic}} {{
    var a=[Row {{item:Mark::Wide(7_u64)}};1024];
    var b=[Row {{item:Mark::Wide(2_u64)}};1025];
    var count=0_u64;
    let seen=visit(i,inout count,inout a,inout b);
    (seen,count,value(a[i].item),value(b[i].item))
}}"#
    )
}

#[test]
fn nested_tables_forward_only_dead_versions_in_their_own_positions() {
    let dir = work_dir("nested-tables");
    let source = dir.join("tables.anvl");
    let output = dir.join("tables.ll");
    for saved in [false, true] {
        fs::write(&source, nested_tables(saved)).unwrap();
        let out = cli("build", &source)
            .args([
                "--native",
                "--emit-hosted-llvm",
                "x86_64-apple-darwin",
                "-o",
            ])
            .arg(&output)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let ir = fs::read_to_string(&output).unwrap();
        // Only visit has a scalar first, then count, A and B by address.
        let visit = ir
            .split("define internal ")
            .filter_map(|s| s.split_once("\n}").map(|(body, _)| body))
            .find(|body| {
                body.lines().next().is_some_and(|s| {
                    s.contains("(i64 ") && s.contains(", ptr %inout0, ptr %inout1, ptr %inout2)")
                })
            })
            .expect("visit");
        if saved {
            assert!(visit.contains("alloca i8, i64 16384,"));
            assert!(
                visit
                    .lines()
                    .any(|l| l.contains("call void @copy") && l.contains(", ptr %inout1,"))
            );
        } else {
            for (ordinal, bytes) in [(1, 16384), (2, 16400)] {
                assert!(!visit.contains(&format!("alloca i8, i64 {bytes},")));
                assert!(visit.contains(&format!("getelementptr i8, ptr %inout{ordinal}, i64 0")));
                assert!(!visit.lines().any(|l| l.contains("call void @copy")
                    && l.contains(&format!(", ptr %inout{ordinal},"))));
            }
        }
        fs::remove_file(&output).unwrap();
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn nested_tables_update(same: bool) -> String {
    let n = if same { 1024 } else { 1025 };
    format!(
        r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
type A=[Row;1024];
type B=[Row;{n}];
fn value(m:Mark)->u64 {{ match m {{Mark::Empty=>0_u64,Mark::Wide(v)=>v,}} }}
fn edit(inout b:B,inout a:A,i:usize,d:u64) !{{panic}} {{
    b[i]=Row {{item:Mark::Wide(value(b[i].item)+1_u64)}};
    let step=12_u64/d;
    a[i]=Row {{item:Mark::Wide(value(a[i].item)+step)}};
}}
fn visit(i:usize,d:u64,inout a:A,inout b:B)->u64 !{{panic}} {{
    for round in 0..2_usize {{
        edit(inout b,inout a,i,d);
        a[i].item=Mark::Wide(value(a[i].item)+value(b[i].item));
    }};
    value(a[i].item)*100_u64+value(b[i].item)
}}
fn main(i:usize,d:u64)->(u64,u64,u64) !{{panic}} {{
    var a=[Row {{item:Mark::Wide(7_u64)}};1024];
    var b=[Row {{item:Mark::Wide(2_u64)}};{n}];
    let seen=visit(i,d,inout a,inout b);
    (seen,value(a[i].item),value(b[i].item))
}}"#
    )
}

#[test]
fn nested_tables_update_requires_a_unique_destination_for_each_ordinal() {
    let dir = work_dir("nested-tables-update");
    let source = dir.join("tables.anvl");
    let output = dir.join("tables.ll");
    for same in [false, true] {
        fs::write(&source, nested_tables_update(same)).unwrap();
        let out = cli("build", &source)
            .args([
                "--native",
                "--emit-hosted-llvm",
                "x86_64-apple-darwin",
                "-o",
            ])
            .arg(&output)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let ir = fs::read_to_string(&output).unwrap();
        let visit = ir
            .split("define internal ")
            .filter_map(|s| s.split_once("\n}").map(|(body, _)| body))
            .find(|body| {
                body.lines().next().is_some_and(|s| {
                    s.contains("(i64 ") && s.contains(", ptr %inout0, ptr %inout1)")
                })
            })
            .expect("visit");
        // Equal representations at different ordinals must retain both private copies.
        for ordinal in [0, 1] {
            let copied = visit.lines().any(|l| {
                l.contains("call void @copy") && l.contains(&format!(", ptr %inout{ordinal},"))
            });
            assert_eq!(copied, same, "ordinal {ordinal}");
        }
        if !same {
            for bytes in [16384, 16400] {
                assert!(!visit.contains(&format!("alloca i8, i64 {bytes},")));
            }
        }
        fs::remove_file(&output).unwrap();
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn nested_tables_plain(saved: bool) -> String {
    let (save, read) = if saved {
        ("let before=rows;", "before")
    } else {
        ("", "rows")
    };
    format!(
        r#"module main;
struct Row {{ digit:u32, seen:bool, }}
type Rows=[Row;1024];
enum Note {{ Empty, Digit(u32), }}
fn edit(inout rows:Rows,i:usize,inout count:u32) !{{panic}} {{
    rows[i]=Row {{digit:rows[i].digit+12_u32,seen:true}};
    count=count+1_u32;
}}
fn visit(i:usize,inout count:u32,inout rows:Rows)->u32 !{{panic}} {{
    var notes=[Note::Empty;4];
    {save}
    edit(inout rows,i,inout count);
    notes[i]=Note::Digit({read}[i].digit);
    match notes[0_usize] {{Note::Empty=>0_u32,Note::Digit(n)=>n,}}
}}
fn main(i:usize)->(u32,u32,bool,u32) !{{panic}} {{
    var rows=[Row {{digit:7_u32,seen:false}};1024];
    var count=0_u32;
    let seen=visit(i,inout count,inout rows);
    (seen,rows[i].digit,rows[i].seen,count)
}}"#
    )
}

#[test]
fn nested_tables_plain_preserves_live_versions_beside_enum_scratch() {
    let dir = work_dir("nested-plain");
    let source = dir.join("rows.anvl");
    let output = dir.join("rows.ll");
    for saved in [false, true] {
        fs::write(&source, nested_tables_plain(saved)).unwrap();
        let out = cli("build", &source)
            .args([
                "--native",
                "--emit-hosted-llvm",
                "x86_64-apple-darwin",
                "-o",
            ])
            .arg(&output)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let ir = fs::read_to_string(&output).unwrap();
        let visit = ir
            .split("define internal ")
            .filter_map(|s| s.split_once("\n}").map(|(body, _)| body))
            .find(|body| {
                body.lines().next().is_some_and(|s| {
                    s.contains("(i64 ") && s.contains(", ptr %inout0, ptr %inout1)")
                })
            })
            .expect("visit");
        // Each padded row occupies eight bytes. A saved version cannot borrow the destination.
        assert_eq!(visit.contains("alloca i8, i64 8192,"), saved);
        assert_eq!(
            visit.contains("getelementptr i8, ptr %inout1, i64 0"),
            !saved
        );
        fs::remove_file(&output).unwrap();
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn chain_loans(recursive: bool) -> String {
    let again = if recursive {
        "if again { edit(inout b,inout a,inout marks,i,false); };"
    } else {
        ""
    };
    format!(
        r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
struct Note {{ count:u64, }}
type A=[Row;1024];
type B=[Row;1025];
type Notes=[Note;16];
fn value(m:Mark)->u64 {{ match m {{Mark::Empty=>0_u64,Mark::Wide(n)=>n,}} }}
fn pair(x:Notes,y:Notes,i:usize)->u64 !{{panic}} {{x[i].count+y[i].count}}
fn edit(inout b:B,inout a:A,inout marks:Notes,i:usize,again:bool) !{{panic}} {{
    {again}
    b[i]=Row {{item:Mark::Wide(value(b[i].item)+1_u64)}};
    a[i]=Row {{item:Mark::Wide(value(a[i].item)+value(b[i].item))}};
    marks[i]=Note {{count:marks[i].count+5_u64}};
}}
fn visit(i:usize,inout a:A,inout marks:Notes,inout b:B)->u64 !{{panic}} {{
    edit(inout b,inout a,inout marks,i,true);
    pair(marks,marks,i)
}}
fn main(i:usize)->(u64,u64,u64,u64) !{{panic}} {{
    var a=[Row {{item:Mark::Wide(7_u64)}};1024];
    var b=[Row {{item:Mark::Wide(2_u64)}};1025];
    var marks=[Note {{count:1_u64}};16];
    let seen=visit(i,inout a,inout marks,inout b);
    (seen,value(a[i].item),value(b[i].item),marks[i].count)
}}"#
    )
}

#[test]
fn chain_loans_keep_repeated_plain_arguments_private_and_preserve_acyclic_plans() {
    let dir = work_dir("chain-loans");
    let source = dir.join("chain.anvl");
    let output = dir.join("chain.ll");
    for recursive in [true, false] {
        fs::write(&source, chain_loans(recursive)).unwrap();
        let out = cli("build", &source)
            .args([
                "--native",
                "--emit-hosted-llvm",
                "x86_64-apple-darwin",
                "-o",
            ])
            .arg(&output)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let ir = fs::read_to_string(&output).unwrap();
        let visit = ir
            .split("define internal ")
            .filter_map(|s| s.split_once("\n}").map(|(body, _)| body))
            .find(|body| {
                body.lines().next().is_some_and(|s| {
                    s.contains("(i64 ") && s.contains(", ptr %inout0, ptr %inout1, ptr %inout2)")
                })
            })
            .expect("visit");
        // One private Notes buffer supplies both read arguments. It cannot
        // also be lent to our caller. A and B are independent of that plan.
        assert_eq!(visit.matches("alloca i8, i64 128,").count(), 1);
        assert!(!visit.contains("getelementptr i8, ptr %inout1, i64 0"));
        for (ordinal, bytes) in [(0, 16384), (2, 16400)] {
            assert_eq!(
                visit.contains(&format!("alloca i8, i64 {bytes},")),
                !recursive
            );
            assert_eq!(
                visit.contains(&format!("getelementptr i8, ptr %inout{ordinal}, i64 0")),
                recursive
            );
        }
        fs::remove_file(&output).unwrap();
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn whole_loans(recursive: bool) -> String {
    let branch = if recursive {
        "if again { index(i,false) } else { i }"
    } else {
        "i"
    };
    format!(
        r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
struct Note {{ n:u64, }}
struct Pair {{ x:u64, y:u64, }}
type Rows=[Row;8];
type Notes=[Note;16];
type Bits=[u64;9];
fn index(i:usize,again:bool)->usize !{{panic}} {{ {branch} }}
fn count(a:Notes,b:Notes,i:usize)->u64 !{{panic}} {{a[i].n+b[i].n}}
fn peek(rows:Rows,i:usize)->u64 !{{panic}} {{
    match rows[i].item {{Mark::Empty=>0_u64,Mark::Wide(v)=>v,}}
}}
fn pick(rows:Rows,notes:Notes,bits:Bits,i:usize)->Option<Pair> !{{panic}} {{
    let x=peek(rows,i);
    let y=count(notes,notes,i)+bits[i];
    if x==0_u64 {{Option::None}} else {{Option::Some(Pair {{x:x,y:y}})}}
}}
fn main(at:usize)->(u64,u64) !{{panic}} {{
    let i=index(at,true);
    var rows=[Row {{item:Mark::Wide(7_u64)}};8];
    let notes=[Note {{n:5_u64}};16];
    let bits=[3_u64;9];
    let before=pick(rows,notes,bits,i);
    rows[i]=Row {{item:Mark::Empty}};
    let after=pick(rows,notes,bits,i);
    let a=match before {{Option::Some(p)=>p.x+p.y,Option::None=>0_u64,}};
    let b=match after {{Option::Some(p)=>p.x+p.y,Option::None=>0_u64,}};
    (a,b)
}}"#
    )
}

#[test]
fn whole_loans_lend_only_unrelated_rows_when_a_sibling_recurses() {
    let dir = work_dir("whole-loans");
    let source = dir.join("whole.anvl");
    let output = dir.join("whole.ll");
    for recursive in [true, false] {
        fs::write(&source, whole_loans(recursive)).unwrap();
        let out = cli("build", &source)
            .args([
                "--native",
                "--emit-hosted-llvm",
                "x86_64-apple-darwin",
                "-o",
            ])
            .arg(&output)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let ir = fs::read_to_string(&output).unwrap();
        let sig = ir
            .lines()
            .find(|s| {
                s.starts_with("define internal ")
                    && s.contains("(ptr %return,")
                    && s.matches("ptr %").count() == 4
            })
            .expect("pick");
        // Keep Notes, whose private slot feeds two forwarded reads, and Bits.
        assert_eq!(sig.contains("ptr %r0,"), recursive, "{sig}");
        assert!(
            !sig.contains("ptr %r1,") && !sig.contains("ptr %r2,"),
            "{sig}"
        );
        fs::remove_file(&output).unwrap();
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn seed_mixed_source(recursive: bool, indirect: bool) -> String {
    let again = if recursive {
        "if n != 0 { return depth(n-1_usize); };"
    } else {
        ""
    };
    let sum = if indirect {
        "let f=examine; let total=f(rows,words,blocks,i,d);"
    } else {
        "let total=examine(rows,words,blocks,i,d);"
    };
    format!(
        r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
struct Word {{ x:u64, used:bool, }}
struct Block {{ word:Word, }}
type Rows=[Row;8];
type Words=[Word;10];
type Blocks=[Block;12];
type Marks=[Mark;9];
fn depth(n:usize)->usize !{{panic}} {{ {again} 0_usize }}
fn examine(rows:Rows,words:Words,blocks:Blocks,i:usize,d:u64)->u64 !{{panic}} {{
    let x=match rows[i].item {{ Mark::Empty=>0_u64, Mark::Wide(v)=>v, }};
    x+words[i].x+blocks[i].word.x+12_u64/d
}}
fn stop(blocks:Blocks,i:usize)->u64 !{{panic}} {{ blocks[i].word.x }}
fn twice(a:Blocks,b:Blocks,i:usize)->u64 !{{panic}} {{ a[i].word.x+b[i].word.x }}
fn choose(rows:Rows,marks:Marks,i:usize)->Mark !{{panic}} {{
    match rows[i].item {{ Mark::Empty=>marks[i], Mark::Wide(v)=>Mark::Wide(v), }}
}}
fn main(i:usize,d:u64)->(u64,u64,u64,u64) !{{panic}} {{
    var rows=[Row {{item:Mark::Wide(7_u64)}};8];
    rows[depth(1_usize)].item=Mark::Empty;
    let words=[Word {{x:5_u64,used:false}};10];
    let blocks=[Block {{word:Word {{x:11_u64,used:true}}}};12];
    let marks=[Mark::Wide(29_u64);9];
    {sum}
    let old=choose(rows,marks,i);
    rows[i].item=Mark::Empty;
    let selected=match old {{ Mark::Empty=>0_u64, Mark::Wide(v)=>v, }};
    (total,stop(blocks,i),twice(blocks,blocks,i),selected)
}}"#
    )
}

#[test]
fn seed_mixed_only_lends_distinct_record_tables_to_direct_leaves() {
    let dir = work_dir("seed-mixed-ir");
    let source = dir.join("mixed.anvl");
    let output = dir.join("mixed.ll");
    for (recursive, indirect) in [(true, false), (true, true), (false, false)] {
        fs::write(&source, seed_mixed_source(recursive, indirect)).unwrap();
        let out = cli("build", &source)
            .args([
                "--native",
                "--emit-hosted-llvm",
                "x86_64-apple-darwin",
                "-o",
            ])
            .arg(&output)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let ir = fs::read_to_string(&output).unwrap();
        let mut seen = [0; 4];
        for (sig, body) in ir
            .split("define internal ")
            .filter_map(|f| f.split_once('\n'))
        {
            if !sig.contains(" @f") || sig.contains("%return") {
                continue;
            }
            let body = body.split_once("\n}").unwrap().0;
            let (index, loans) = match sig.matches("ptr %").count() {
                3 => (0, if recursive && !indirect { 3 } else { 0 }),
                1 => (1, usize::from(recursive)),
                2 if sig.contains("{ i64, i64 }") => {
                    // Even beside a borrowed record array, the enum array is a snapshot.
                    assert!(body.contains("alloca i8, i64 144,"));
                    assert!(!sig.contains("ptr %r1,"), "{sig}");
                    (2, usize::from(recursive))
                }
                2 => (3, 0), // repeated Blocks
                _ => continue,
            };
            seen[index] += 1;
            assert_eq!(sig.matches("ptr %r").count(), loans, "{sig}");
        }
        assert_eq!(seen, [1; 4]);
        fs::remove_file(&output).unwrap();
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn seed_text_source(recursive: bool, saved: bool) -> String {
    let again = if recursive {
        "if n != 0 { return depth(n-1_usize); };"
    } else {
        ""
    };
    let (save, read) = if saved {
        ("let old=rows;", "old")
    } else {
        ("", "rows")
    };
    format!(
        r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
type Rows=[Row;1024];
fn depth(n:usize)->usize !{{panic}} {{ {again} 0_usize }}
fn value(m:Mark)->u64 {{ match m {{Mark::Empty=>0_u64,Mark::Wide(v)=>v,}} }}
fn fill(src:text,i:usize,d:u64,inout rows:Rows)->u64 !{{panic}} {{
    {save}
    for k in 0..2_usize {{
        let before=value(rows[i].item);
        rows[i].item=Mark::Wide(before+u64(text::byte_len(src))+u64(k)+6_u64/d);
    }};
    value({read}[i].item)+u64(text::byte_len(src))
}}
fn main(i:usize,d:u64)->(u64,u64) !{{panic}} {{
    var rows=[Row {{item:Mark::Wide(7_u64)}};1024];
    rows[depth(1_usize)].item=Mark::Empty;
    let seen=fill("abc",i,d,inout rows);
    (seen,value(rows[i].item))
}}"#
    )
}

#[test]
fn seed_text_keeps_the_descriptor_across_the_row_commit() {
    let dir = work_dir("seed-text-ir");
    let source = dir.join("rows.anvl");
    let output = dir.join("rows.ll");
    for (recursive, saved) in [(true, false), (true, true), (false, false)] {
        fs::write(&source, seed_text_source(recursive, saved)).unwrap();
        let out = cli("build", &source)
            .args([
                "--native",
                "--emit-hosted-llvm",
                "x86_64-apple-darwin",
                "-o",
            ])
            .arg(&output)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let ir = fs::read_to_string(&output).unwrap();
        let fill = ir
            .split("define internal ")
            .filter_map(|s| s.split_once("\n}").map(|(body, _)| body))
            .find(|body| {
                body.lines()
                    .next()
                    .is_some_and(|s| s.contains("ptr %inout0)"))
            })
            .expect("fill");
        // A checked row update still carries the live text through its success edge.
        assert!(fill.lines().collect::<Vec<_>>().windows(2).any(|pair| {
            pair[0].contains("call void @copy")
                && pair[0].ends_with(", i64 0)")
                && pair[1].contains("@llvm.memmove.")
                && pair[1].ends_with(", i64 24, i1 false)")
        }));
        let lent = recursive && !saved;
        assert_eq!(fill.contains("getelementptr i8, ptr %inout0, i64 0"), lent);
        assert_eq!(fill.contains("alloca i8, i64 16384,"), !lent);
        assert_eq!(
            fill.lines()
                .any(|l| l.contains("call void @copy") && l.ends_with(", i64 16)")),
            !lent
        );
        fs::remove_file(&output).unwrap();
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn seed_needs_source(recursive: bool, saved: bool) -> String {
    let branch = if recursive {
        "if n!=0 { return depth(n-1_usize); };"
    } else {
        ""
    };
    let (save_bits, read_bits, save_rows, read_rows) = if saved {
        ("let before=bits;", "before", "let before=rows;", "before")
    } else {
        ("", "bits", "", "rows")
    };
    format!(
        r#"module main;
type Bits=[u128;8];
struct Word {{ a:u32, b:u32, c:u32, d:u32, flag:bool, }}
type Words=[Word;8];
struct Cursor {{ index:usize, }}
enum Which {{ Here, Other, }}
fn depth(n:usize)->usize !{{panic}} {{ {branch} 0_usize }}
fn peek(bits:Bits,which:Which,i:usize)->u128 !{{panic}} {{
    match which {{ Which::Here=>bits[i],Which::Other=>0_u128, }}
}}
fn fill(i:usize,d:u64,inout bits:Bits)->u128 !{{panic}} {{
    {save_bits}
    for j in 0..2_usize {{ bits[i]=bits[i]+1_u128; }};
    let x=peek({read_bits},Which::Here,i);
    x+u128(6_u64/d)
}}
fn put(inout p:Cursor,inout rows:Words,word:Word)->u32 !{{panic}} {{
    {save_rows}
    rows[p.index]=word;
    let seen={read_rows}[p.index].a;
    p.index=p.index+1_usize;
    seen
}}
fn main(i:usize,d:u64)->(u128,u128,u32,u32,usize) !{{panic}} {{
    var bits=[18446744073709551617_u128;8];
    var rows=[Word {{a:7,b:1,c:2,d:3,flag:false}};8];
    var p=Cursor {{index:i+depth(1_usize)}};
    let seen=fill(i,d,inout bits);
    let old=put(inout p,inout rows,Word {{a:31,b:4,c:5,d:6,flag:true}});
    (seen,bits[i],old,rows[i].a,p.index)
}}"#
    )
}

#[test]
fn seed_needs_direct_commits_keep_private_snapshots() {
    let dir = work_dir("seed-needs-ir");
    let source = dir.join("tables.anvl");
    let output = dir.join("tables.ll");
    for (recursive, saved) in [(true, false), (true, true), (false, false)] {
        fs::write(&source, seed_needs_source(recursive, saved)).unwrap();
        let out = cli("build", &source)
            .args([
                "--native",
                "--emit-hosted-llvm",
                "x86_64-apple-darwin",
                "-o",
            ])
            .arg(&output)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let ir = fs::read_to_string(&output).unwrap();
        for (ordinal, bytes) in [(0, 128), (1, 160)] {
            let body = ir
                .split("define internal ")
                .filter_map(|s| s.split_once("\n}").map(|(b, _)| b))
                .find(|b| {
                    b.lines().next().is_some_and(|line| {
                        line.contains("ptr %inout0")
                            && line.contains("ptr %inout1") == (ordinal == 1)
                    })
                })
                .expect("table writer");
            let lent = recursive && !saved;
            assert_eq!(
                body.contains(&format!("getelementptr i8, ptr %inout{ordinal}, i64 0")),
                lent,
                "ordinal {ordinal}"
            );
            let large = format!("alloca i8, i64 {bytes},");
            assert_eq!(
                body.lines()
                    .any(|s| s.trim_start().starts_with("%r") && s.contains(&large)),
                !lent
            );
            if ordinal == 0 {
                // The read-only call still captures a separate snapshot.
                assert!(
                    body.lines()
                        .any(|s| s.contains("%local") && s.contains(&large))
                );
            }
        }
        fs::remove_file(&output).unwrap();
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn seed_reader(recursive: bool, indirect: bool) -> String {
    let again = if recursive {
        "if again { return pick(i,false); };"
    } else {
        ""
    };
    let call = if indirect {
        "let f=advance; f(rows,inout cur,d);"
    } else {
        "advance(rows,inout cur,d);"
    };
    format!(
        r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
struct Cursor {{ pos:usize, item:Mark, code:u64, }}
type Rows=[Row;8];
type Bits=[u64;9];
fn pick(i:usize,again:bool)->usize {{ {again} i }}
fn advance(rows:Rows,inout cur:Cursor,d:u64) !{{panic}} {{
    cur.pos=cur.pos+1_usize;
    cur.item=rows[cur.pos].item;
    cur.code=12_u64/d;
}}
fn lengths(left:text,right:text)->u64 !{{panic}} {{ u64(text::byte_len(left))+u64(text::byte_len(right)) }}
fn lookup(left:text,rows:Rows,bits:Bits,right:text,i:usize)->u64 !{{panic}} {{
    let v=match rows[i].item {{ Mark::Empty=>0_u64, Mark::Wide(x)=>x, }};
    lengths(left,right)+v+bits[i]
}}
fn relay(left:text,rows:Rows,bits:Bits,right:text,i:usize)->u64 !{{panic}} {{
    lookup(left,rows,bits,right,i)
}}
fn main(i:usize,d:u64)->(usize,u64,u64,u64,u64) !{{panic}} {{
    var cur=Cursor {{pos:pick(i,true),item:Mark::Empty,code:0_u64}};
    var rows=[Row {{item:Mark::Wide(7_u64)}};8];
    rows[7_usize]=Row {{item:Mark::Empty}};
    let bits=[3_u64;9];
    {call}
    let before=relay("ab",rows,bits,"z",cur.pos);
    rows[cur.pos]=Row {{item:Mark::Wide(11_u64)}};
    let after=relay("ab",rows,bits,"z",cur.pos);
    let saved=match cur.item {{ Mark::Empty=>0_u64, Mark::Wide(x)=>x, }};
    (cur.pos,saved,cur.code,before,after)
}}"#
    )
}

#[test]
fn seed_reads_only_lend_tagged_rows_to_known_readers() {
    let dir = work_dir("seed-reads-ir");
    let source = dir.join("reader.anvl");
    let output = dir.join("reader.ll");
    for (recursive, indirect) in [(true, false), (true, true), (false, false)] {
        fs::write(&source, seed_reader(recursive, indirect)).unwrap();
        let out = cli("build", &source)
            .args([
                "--native",
                "--emit-hosted-llvm",
                "x86_64-apple-darwin",
                "-o",
            ])
            .arg(&output)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let ir = fs::read_to_string(&output).unwrap();
        let mut seen = [0; 2];
        for f in ir.split("define internal ") {
            let Some((sig, body)) = f.split_once('\n') else {
                continue;
            };
            let cursor = sig.contains("ptr %inout0");
            if !sig.contains(" @f") || (!cursor && sig.matches("ptr %").count() != 4) {
                continue;
            }
            seen[usize::from(cursor)] += 1;
            let body = body.split_once("\n}").unwrap().0;
            let lent = recursive && !(cursor && indirect);
            assert_eq!(body.contains("alloca i8, i64 128,"), !lent, "{sig}");
            let input = if cursor { "ptr %r0," } else { "ptr %r1," };
            assert_eq!(sig.contains(input), lent, "{sig}");
            if !cursor {
                // Both text descriptors and the untagged scalar array remain snapshots.
                assert!(
                    !sig.contains("ptr %r0,")
                        && !sig.contains("ptr %r2,")
                        && !sig.contains("ptr %r3,"),
                    "{sig}"
                );
                assert!(body.contains("alloca i8, i64 72,"));
            }
        }
        assert_eq!(seen, [2, 1]);
        fs::remove_file(&output).unwrap();
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn seed_rows(recursive: bool, scratch: bool, saved: bool) -> String {
    let again = if recursive {
        "if n != 0 { return depth(n-1_usize); };"
    } else {
        ""
    };
    let local = if scratch {
        "var notes=[Note {digit:3_u64};4]; notes[0_usize].digit=notes[0_usize].digit+1_u64; let inc=notes[0_usize].digit;"
    } else {
        "let inc=4_u64;"
    };
    let (save, read) = if saved {
        ("let old=rows;", "old")
    } else {
        ("", "rows")
    };
    format!(
        r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
struct Note {{ digit:u64, }}
type Rows=[Row;1024];
fn depth(n:usize)->usize !{{panic}} {{ {again} 0_usize }}
fn value(m:Mark)->u64 {{ match m {{Mark::Empty=>0_u64,Mark::Wide(v)=>v,}} }}
fn fill(i:usize,d:u64,inout rows:Rows)->u64 !{{panic}} {{
    {local}
    {save}
    for k in 0..2_usize {{
        rows[i].item=Mark::Wide(value(rows[i].item)+inc);
        rows[i].item=Mark::Wide(value(rows[i].item)+6_u64/d);
    }};
    value({read}[i].item)
}}
fn main(i:usize,d:u64)->(u64,u64) !{{panic}} {{
    var rows=[Row {{item:Mark::Wide(7_u64)}};1024];
    rows[depth(1_usize)].item=Mark::Empty;
    let seen=fill(i,d,inout rows);
    (seen,value(rows[i].item))
}}"#
    )
}

#[test]
fn seed_updates_only_forward_single_root_commits() {
    let dir = work_dir("seed-updates-ir");
    let source = dir.join("rows.anvl");
    let output = dir.join("rows.ll");
    for (recursive, scratch, saved) in [
        (true, false, false),
        (true, true, false),
        (true, true, true),
        (false, false, false),
    ] {
        fs::write(&source, seed_rows(recursive, scratch, saved)).unwrap();
        let out = cli("build", &source)
            .args([
                "--native",
                "--emit-hosted-llvm",
                "x86_64-apple-darwin",
                "-o",
            ])
            .arg(&output)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let ir = fs::read_to_string(&output).unwrap();
        let fill = ir
            .split("define internal ")
            .filter_map(|s| s.split_once("\n}").map(|(body, _)| body))
            .find(|body| {
                body.lines()
                    .next()
                    .is_some_and(|s| s.contains("ptr %inout0)"))
            })
            .expect("fill");
        let lent = recursive && !saved;
        assert_eq!(fill.contains("getelementptr i8, ptr %inout0, i64 0"), lent);
        assert_eq!(fill.contains("alloca i8, i64 16384,"), !lent);
        assert_eq!(fill.contains("alloca i8, i64 32,"), scratch);
        // The two checked writes still copy a single row, never the whole table.
        assert_eq!(
            fill.lines()
                .any(|l| l.contains("call void @copy") && l.ends_with(", i64 16)")),
            !lent
        );
        fs::remove_file(&output).unwrap();
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn scalar_scratch(saved: bool, recursive: bool) -> String {
    let (save, read) = if saved {
        ("let before=a;", "before")
    } else {
        ("", "a")
    };
    let recurse = if recursive {
        "if again { edit(inout b,inout a,i,d,false); };"
    } else {
        ""
    };
    format!(
        r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
type A=[Row;1024];
type B=[Row;1025];
fn value(m:Mark)->u64 {{ match m {{Mark::Empty=>0_u64,Mark::Wide(v)=>v,}} }}
fn edit(inout b:B,inout a:A,i:usize,d:u64,again:bool) !{{panic}} {{
    {recurse}
    b[i]=Row {{item:Mark::Wide(value(b[i].item)+2_u64)}};
    let step=1_u64/d;
    a[i]=Row {{item:Mark::Wide(value(a[i].item)+step)}};
}}
fn visit(i:usize,d:u64,inout a:A,inout b:B)->u64 !{{panic}} {{
    var scratch=[0_u64;4];
    {save}
    edit(inout b,inout a,i,d,true);
    scratch[i]=value(a[i].item);
    edit(inout b,inout a,i,d,false);
    scratch[i]*100_u64+value({read}[i].item)
}}
fn main(i:usize,d:u64)->(u64,u64,u64) !{{panic}} {{
    var a=[Row {{item:Mark::Wide(7_u64)}};1024];
    var b=[Row {{item:Mark::Wide(2_u64)}};1025];
    let seen=visit(i,d,inout a,inout b);
    (seen,value(a[i].item),value(b[i].item))
}}"#
    )
}

#[test]
fn scalar_scratch_retains_private_storage_and_live_versions() {
    let dir = work_dir("scalar-scratch");
    let source = dir.join("scratch.anvl");
    let output = dir.join("scratch.ll");
    for (saved, recursive) in [(false, true), (true, true), (false, false)] {
        fs::write(&source, scalar_scratch(saved, recursive)).unwrap();
        let out = cli("build", &source)
            .args([
                "--native",
                "--emit-hosted-llvm",
                "x86_64-apple-darwin",
                "-o",
            ])
            .arg(&output)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let ir = fs::read_to_string(&output).unwrap();
        let visit = ir
            .split("define internal ")
            .filter_map(|s| s.split_once("\n}").map(|(body, _)| body))
            .find(|body| {
                body.lines().next().is_some_and(|s| {
                    s.contains("(i64 ") && s.contains(", ptr %inout0, ptr %inout1)")
                })
            })
            .expect("visit");
        assert!(visit.contains("alloca i8, i64 32,"));
        for (ordinal, bytes, lent) in [(0, 16384, recursive && !saved), (1, 16400, recursive)] {
            assert_eq!(visit.contains(&format!("alloca i8, i64 {bytes},")), !lent);
            assert_eq!(
                visit.contains(&format!("getelementptr i8, ptr %inout{ordinal}, i64 0")),
                lent
            );
        }
        fs::remove_file(&output).unwrap();
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn write_each_program(n: usize, save: bool) -> String {
    let (save, observe) = if save {
        ("let old=a;", "old")
    } else {
        ("", "a")
    };
    format!(
        r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
struct Block {{ count:u64, }}
type Rows=[Row;{n}];
type Blocks=[Block;{n}];
type Flags=[Mark;{n}];
type Counts=[u64;{n}];
fn value(m:Mark)->u64 {{ match m {{Mark::Empty=>0_u64,Mark::Wide(v)=>v,}} }}
fn edit(inout a:Rows,inout b:Blocks,inout flags:Flags,inout counts:Counts,i:usize,d:u64,again:bool) !{{panic}} {{
    if again {{ edit(inout a,inout b,inout flags,inout counts,i,d,false); }};
    b[i]=Block {{count:b[i].count+1_u64}};
    let step=6_u64/d;
    let v=value(a[i].item);
    a[i]=Row {{item:flags[i]}};
    flags[i]=Mark::Wide(v+step);
    counts[i]=counts[i]+b[i].count;
}}
fn main(i:usize,d:u64)->(u64,u64,u64,u64,u64) !{{panic}} {{
    var a=[Row {{item:Mark::Wide(7_u64)}};{n}];
    var b=[Block {{count:2_u64}};{n}];
    var flags=[Mark::Empty;{n}];
    var counts=[10_u64;{n}];
    {save}
    edit(inout a,inout b,inout flags,inout counts,i,d,true);
    edit(inout a,inout b,inout flags,inout counts,i,d,false);
    (value({observe}[i].item),value(a[i].item),value(flags[i]),b[i].count,counts[i])
}}"#
    )
}

#[test]
fn write_each_locals_keep_shared_charges_and_live_versions() {
    let dir = work_dir("write-each-slots");
    let source = dir.join("tables.anvl");
    let output = dir.join("tables.ll");
    let build = |n, save| {
        fs::write(&source, write_each_program(n, save)).unwrap();
        let mut cmd = cli("build", &source);
        cmd.args([
            "--native",
            "--emit-hosted-llvm",
            "x86_64-apple-darwin",
            "-o",
        ])
        .arg(&output);
        cmd
    };
    // Owners cost 48 bytes per element. Rows and Blocks share their
    // respective scratch across calls (24), Flags and Counts do not (2*24).
    // At 131072 elements this costs 15 MiB, or 18 if charged twice.
    for (n, save) in [(131072, false), (1024, true)] {
        let out = build(n, save).output().unwrap();
        assert!(out.status.success(), "{out:?}");
        let ir = fs::read_to_string(&output).unwrap();
        let locals = |size| {
            ir.lines()
                .filter(|line| {
                    line.contains("%local") && line.contains(&format!("alloca i8, i64 {size},"))
                })
                .count()
        };
        assert_eq!(locals(n * 16), usize::from(save));
        assert_eq!(locals(n * 8), 0);
        fs::remove_file(&output).unwrap();
    }
    // The physical owners fit, but their original charges still exceed 16 MiB.
    rejected(&mut build(163840, false), "native stack storage budget");
    assert!(!output.exists());
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn table_companions(n: usize, repeated: bool) -> String {
    let second = if repeated { "a" } else { "b" };
    format!(
        r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
type Rows=[Row;{n}];
struct Head {{ x:u32, y:u32, }}
struct Info {{ x:u64, y:u64, z:u64, }}
enum Flag {{ No, Yes, }}
struct Pick {{ index:u32, flag:Flag, }}
fn value(m:Mark)->u64 {{ match m {{Mark::Empty=>0_u64,Mark::Wide(v)=>v,}} }}
fn score(a:Rows,b:Rows,inout count:u64,head:Head,info:Info,i:usize)->u64 !{{panic}} {{
    count=count+1_u64;
    value(a[i].item)*10_u64+value(b[i].item)+u64(head.x)+u64(head.y)+info.z
}}
fn choose(a:Rows,b:Rows,inout count:u64,i:usize)->Pick !{{panic}} {{
    count=count+2_u64;
    let flag=if value(a[i].item) < value(b[i].item) {{Flag::Yes}} else {{Flag::No}};
    Pick {{index:u32(i),flag}}
}}
fn describe(a:Rows,b:Rows,p:Pick)->text !{{alloc,panic}} {{
    let i=usize(p.index);
    let suffix=match p.flag {{Flag::No=>"?",Flag::Yes=>"!",}};
    if value(a[i].item)==0_u64 && value(b[i].item)==11_u64 {{
        text::concat("gone",suffix)
    }} else {{text::concat("live",suffix)}}
}}
fn update(a:Rows,inout head:Head,i:usize)->Info !{{panic}} {{
    head.x=head.x+1_u32;
    Info {{x:value(a[i].item),y:u64(head.x),z:u64(head.y)}}
}}
fn mark(a:Rows,inout flags:[Mark;4],i:usize) !{{panic}} {{
    flags[i]=a[i].item;
}}
fn visit(inout count:u64,i:usize)->(u64,bool,u64,u32,u64) !{{alloc,panic}} {{
    var a=[Row {{item:Mark::Wide(7_u64)}};{n}];
    let b=[Row {{item:Mark::Wide(11_u64)}};{n}];
    var head=Head {{x:2_u32,y:3_u32}};
    let seen=score(a,b,inout count,head,Info {{x:1_u64,y:4_u64,z:5_u64}},i);
    let saved=choose(a,b,inout count,i);
    let old=update(a,inout head,i);
    a[0_usize]=Row {{item:Mark::Empty}};
    let label=describe(a,{second},saved);
    var flags=[Mark::Wide(31_u64);4];
    mark(a,inout flags,i);
    (seen,label=="gone!",old.x+old.y+old.z,head.x,value(flags[i]))
}}
fn main(i:usize)->((u64,bool,u64,u32,u64),u64) !{{alloc,panic}} {{
    var count=0_u64;
    let result=visit(inout count,i);
    (result,count)
}}"#
    )
}

#[test]
fn table_companions_keep_private_guards_and_refuse_a_repeated_root() {
    let dir = work_dir("table-companions");
    let source = dir.join("call.anvl");
    let output = dir.join("call.ll");
    let build = |repeated| {
        fs::write(&source, table_companions(393216, repeated)).unwrap();
        let mut cmd = cli("build", &source);
        cmd.args([
            "--native",
            "--emit-hosted-llvm",
            "x86_64-apple-darwin",
            "-o",
        ])
        .arg(&output);
        cmd
    };
    // Both 6 MiB tables are live across the calls. A third copy cannot fit.
    let out = build(false).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let ir = fs::read_to_string(&output).unwrap();
    let locals = |body: &str, bytes| {
        let pattern = format!(" = alloca i8, i64 {bytes},");
        body.lines()
            .filter(|l| l.contains("%local") && l.contains(&pattern))
            .count()
    };
    assert_eq!(locals(&ir, 6291456), 0);
    assert_eq!(locals(&ir, 64), 1);
    assert_eq!(locals(&ir, 8), 2); // main captures count, visit captures Head.
    let mut visits = ir
        .split("define internal ")
        .filter_map(|s| s.split_once("\n}").map(|(body, _)| body))
        .filter(|body| {
            body.lines()
                .next()
                .is_some_and(|sig| sig.contains("(ptr %return, ptr %inout0,"))
        });
    let visit = visits
        .next()
        .expect("visit with a hidden result and inout count");
    assert!(visits.next().is_none());
    assert_eq!(visit.matches(" = alloca i8, i64 6291456,").count(), 2);
    assert_eq!(locals(visit, 64), 1); // The mutable enum array still has its own local.
    assert_eq!(locals(visit, 8), 1); // The updated Head is also private.
    fs::remove_file(&output).unwrap();
    rejected(&mut build(true), "native stack storage budget");
    assert!(!output.exists());
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn path_inputs(same: bool) -> String {
    let n = if same { 8 } else { 9 };
    format!(
        r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
struct Pair {{ x:u64, y:u64, }}
type Rows=[Row;8];
type Bits=[u64;{n}];
fn peek(rows:Rows,i:usize)->u64 !{{panic}} {{
    match rows[i].item {{ Mark::Empty=>0_u64, Mark::Wide(v)=>v, }}
}}
fn build_set(rows:Rows,bits:Bits,i:usize)->[u64;8] !{{panic}} {{
    var places=[0_u64;8];
    places[i]=peek(rows,i)+bits[i];
    places
}}
fn advance(rows:Rows,inout bits:Bits,i:usize)->[u64;8] !{{panic}} {{
    let v=peek(rows,i);
    let saved=build_set(rows,bits,i);
    bits[i]=v+1_u64;
    saved
}}
fn small(rows:Rows,i:usize)->Option<u64> !{{panic}} {{
    let v=peek(rows,i);
    if v==0_u64 {{Option::None}} else {{Option::Some(v)}}
}}
fn wide(rows:Rows,i:usize)->Option<Pair> !{{panic}} {{
    let v=peek(rows,i);
    if v==0_u64 {{Option::None}} else {{Option::Some(Pair {{x:v,y:v+1_u64}})}}
}}
fn main(i:usize)->(u64,u64,u64,u64,u64) !{{panic}} {{
    var rows=[Row {{item:Mark::Wide(7_u64)}};8];
    rows[7_usize]=Row {{item:Mark::Empty}};
    var bits=[3_u64;{n}];
    let old=advance(rows,inout bits,i);
    let first=wide(rows,i);
    let one=small(rows,i);
    rows[i]=Row {{item:Mark::Empty}};
    let last=wide(rows,i);
    let a=match first {{ Option::Some(p)=>p.x+p.y, Option::None=>0_u64, }};
    let b=match one {{ Option::Some(v)=>v, Option::None=>0_u64, }};
    let c=match last {{ Option::Some(p)=>p.x, Option::None=>0_u64, }};
    (old[i],bits[i],a,b,c)
}}"#
    )
}

#[test]
fn path_loans_lend_only_rows_with_distinct_results() {
    let dir = work_dir("path-loans-ir");
    let source = dir.join("path.anvl");
    let output = dir.join("path.ll");
    for same in [false, true] {
        fs::write(&source, path_inputs(same)).unwrap();
        let out = cli("build", &source)
            .args([
                "--native",
                "--emit-hosted-llvm",
                "x86_64-apple-darwin",
                "-o",
            ])
            .arg(&output)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let ir = fs::read_to_string(&output).unwrap();
        let mut found = [0; 4];
        for sig in ir
            .lines()
            .filter(|s| s.starts_with("define internal ") && s.contains(" @f"))
        {
            // build_set and advance have a hidden result plus two addresses.
            // wide has one input pointer, small returns its two lanes directly.
            let kind = match sig.matches("ptr %").count() {
                3 if sig.contains("%inout0") => 0,
                3 => 1,
                2 if sig.contains("(ptr %return,") => 2,
                1 if sig.contains("{ i64, i64 }") => 3,
                _ => continue,
            };
            found[kind] += 1;
            assert_eq!(sig.contains("ptr %r0,"), kind >= 2 || !same, "{sig}");
            assert!(!sig.contains("ptr %r1,"), "{sig}");
        }
        assert_eq!(found, [1; 4]);
        fs::remove_file(&output).unwrap();
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn mixed_loans(same: bool) -> String {
    let n = if same { 8 } else { 10 };
    format!(
        r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
struct Word {{ value:u64, }}
type Rows=[Row;8];
type Words=[Word;9];
type Dest=[Row;{n}];
struct Found {{ places:[u64;8], }}
fn value(m:Mark)->u64 {{ match m {{ Mark::Empty=>0_u64, Mark::Wide(v)=>v, }} }}
fn peek(a:Rows,w:Words,i:usize)->u64 !{{panic}} {{ value(a[i].item)+w[i].value }}
fn scratch(a:Rows,w:Words,i:usize)->Found !{{panic}} {{
    let x=peek(a,w,i);
    var slots=[0_u64;8];
    slots[i]=x+2_u64;
    Found {{places:slots}}
}}
fn pair(a:Rows,b:Rows,i:usize)->u64 !{{panic}} {{ value(a[i].item)*10_u64+value(b[i].item) }}
fn edit(inout dst:Dest,inout count:u64,i:usize) !{{panic}} {{
    dst[i]=Row {{item:Mark::Empty}};
    count=count+1_u64;
}}
fn relay(a:Rows,w:Words,inout dst:Dest,inout count:u64,i:usize)->u64 !{{panic}} {{
    let first=scratch(a,w,i);
    edit(inout dst,inout count,i);
    first.places[i]*100_u64+pair(a,a,i)
}}
fn main(i:usize)->(u64,u64,u64,u64) !{{panic}} {{
    var a=[Row {{item:Mark::Wide(7_u64)}};8];
    a[7_usize]=Row {{item:Mark::Empty}};
    let w=[Word {{value:3_u64}};9];
    var dst=[Row {{item:Mark::Wide(13_u64)}};{n}];
    let saved=dst;
    var count=0_u64;
    let y=relay(a,w,inout dst,inout count,i);
    (y,value(saved[i].item),value(dst[i].item),count)
}}"#
    )
}

#[test]
fn mixed_loans_keep_private_captures_beside_forwarded_tables() {
    let dir = work_dir("mixed-loans-ir");
    let source = dir.join("reads.anvl");
    let output = dir.join("reads.ll");
    for same in [false, true] {
        fs::write(&source, mixed_loans(same)).unwrap();
        let out = cli("build", &source)
            .args([
                "--native",
                "--emit-hosted-llvm",
                "x86_64-apple-darwin",
                "-o",
            ])
            .arg(&output)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let ir = fs::read_to_string(&output).unwrap();
        let mut found = [false; 2];
        for f in ir.split("define internal ") {
            let Some((sig, body)) = f.split_once('\n') else {
                continue;
            };
            let relay = sig.contains("ptr %inout1") && !sig.contains("(ptr %inout0");
            if !sig.contains(" @f") || !(relay || sig.contains("(ptr %return,")) {
                continue;
            }
            // main also has an indirect return but takes only i, no pointer input.
            if !relay && !sig.contains(", ptr %") {
                continue;
            }
            found[usize::from(relay)] = true;
            let loan = !relay || !same;
            assert_eq!(sig.contains("ptr %r0,"), loan, "{sig}");
            assert_eq!(sig.contains("ptr %r1,"), loan, "{sig}");
            if relay && !same {
                let body = body.split_once("\n}").unwrap().0;
                // pair(a,a) retains both snapshots even though a is borrowed.
                assert_eq!(
                    body.lines()
                        .filter(|l| l.contains("%local") && l.contains(" = alloca i8, i64 128,"))
                        .count(),
                    2
                );
                assert!(body.contains("getelementptr i8, ptr %inout0, i64 0"));
                assert!(!body.contains("alloca i8, i64 160,"));
            }
        }
        assert_eq!(found, [true, true]);
        fs::remove_file(&output).unwrap();
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn recursive_reads(same: bool) -> String {
    let n = if same { 8 } else { 9 };
    format!(
        r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
type Rows=[Row;8];
type Dest=[Row;{n}];
enum Bonus {{ None, Add(u32), }}
struct Info {{ bias:u64, first:u64, last:u64, }}
struct Report {{ seen:u64, total:u64, before:u64, }}
fn read_at(a:Rows,inout count:u64,bonus:Bonus,i:usize,d:usize)->u64 !{{panic}} {{
    count=count+1_u64;
    if d!=0_usize {{ return read_at(a,inout count,bonus,i,d-1_usize); }};
    let x=match a[i].item {{Mark::Empty=>0_u64,Mark::Wide(v)=>v,}};
    match bonus {{Bonus::None=>x,Bonus::Add(k)=>x+u64(k),}}
}}
fn visit(a:Rows,inout dst:Dest,inout count:u64,info:Info,i:usize,d:usize)->Report !{{panic}} {{
    count=count+1_u64;
    if d!=0_usize {{ return visit(a,inout dst,inout count,info,i,d-1_usize); }};
    let before=match dst[0_usize].item {{Mark::Empty=>0_u64,Mark::Wide(v)=>v,}};
    dst[0_usize]=Row {{item:Mark::Empty}};
    let x=match a[i].item {{Mark::Empty=>0_u64,Mark::Wide(v)=>v,}};
    Report {{seen:x,total:info.first+info.last+info.bias,before:before}}
}}
fn main(i:usize)->(u64,u64,u64,u64,u64,u64,u64) !{{panic}} {{
    var a=[Row {{item:Mark::Wide(7_u64)}};8];
    a[7_usize]=Row {{item:Mark::Empty}};
    var dst=[Row {{item:Mark::Wide(13_u64)}};{n}];
    let saved=dst;
    var count=0_u64;
    let x=read_at(a,inout count,Bonus::Add(4_u32),i,2_usize);
    let info=Info {{bias:1_u64,first:3_u64,last:5_u64}};
    let r=visit(a,inout dst,inout count,info,i,1_usize);
    let old=match saved[0_usize].item {{Mark::Empty=>0_u64,Mark::Wide(v)=>v,}};
    let now=match dst[0_usize].item {{Mark::Empty=>0_u64,Mark::Wide(v)=>v,}};
    (x,r.seen,r.total,r.before,old,now,count)
}}"#
    )
}

#[test]
fn recursive_reads_borrow_only_distinct_table_inputs() {
    let dir = work_dir("recursive-reads-ir");
    let source = dir.join("reads.anvl");
    let output = dir.join("reads.ll");
    for same in [false, true] {
        fs::write(&source, recursive_reads(same)).unwrap();
        let out = cli("build", &source)
            .args([
                "--native",
                "--emit-hosted-llvm",
                "x86_64-apple-darwin",
                "-o",
            ])
            .arg(&output)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let ir = fs::read_to_string(&output).unwrap();
        let mut found = [false; 2];
        for f in ir.split("define internal ") {
            let Some((sig, body)) = f.split_once('\n') else {
                continue;
            };
            if !sig.contains(" @f") || !sig.contains("ptr %inout0") {
                continue;
            }
            let visit = sig.contains("ptr %inout1");
            found[usize::from(visit)] = true;
            let loan = !visit || !same;
            assert_eq!(sig.contains("ptr %return,"), visit, "{sig}");
            assert_eq!(sig.contains("ptr %r0,"), loan, "{sig}");
            assert_eq!(
                body.split_once("\n}")
                    .unwrap()
                    .0
                    .contains("alloca i8, i64 128,"),
                !loan,
                "{sig}"
            );
        }
        assert_eq!(found, [true, true]);
        fs::remove_file(&output).unwrap();
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn register_enum_read(n: usize, local: bool) -> String {
    let call = if local {
        "var saved=count; let result=peek(rows,inout saved,bonus,i); count=saved; result"
    } else {
        "peek(rows,inout count,bonus,i)"
    };
    format!(
        r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
enum Bonus {{ None, Add(u32), }}
fn peek(rows:[Row;{n}],inout count:u64,bonus:Bonus,i:usize)->u64 !{{panic}} {{
    count=count+1_u64;
    let x=match rows[i].item {{Mark::Empty=>0_u64,Mark::Wide(v)=>v,}};
    match bonus {{Bonus::None=>x,Bonus::Add(k)=>x+u64(k),}}
}}
fn visit(inout count:u64,i:usize,add:bool)->u64 !{{panic}} {{
    let rows=[Row {{item:Mark::Wide(7_u64)}};{n}];
    let bonus=if add {{Bonus::Add(13_u32)}} else {{Bonus::None}};
    {call}
}}
fn main(i:usize,add:bool)->(u64,u64) !{{panic}} {{
    var count=4_u64;
    let seen=visit(inout count,i,add);
    (seen,count)
}}"#
    )
}

#[test]
fn register_enum_read_keeps_the_mutable_local_guard() {
    let dir = work_dir("register-enum-read");
    let source = dir.join("call.anvl");
    let output = dir.join("call.ll");
    let build = |local| {
        fs::write(&source, register_enum_read(589824, local)).unwrap();
        let mut cmd = cli("build", &source);
        cmd.args([
            "--native",
            "--emit-hosted-llvm",
            "x86_64-apple-darwin",
            "-o",
        ])
        .arg(&output);
        cmd
    };
    // One 9 MiB table per function. A second copy in visit cannot fit.
    let out = build(false).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let ir = fs::read_to_string(&output).unwrap();
    assert_eq!(ir.matches("alloca i8, i64 9437184,").count(), 2);
    fs::remove_file(&output).unwrap();
    rejected(&mut build(true), "native stack storage budget");
    assert!(!output.exists());
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
fn tagged_read_forwards_a_private_array_beside_an_inout_parameter() {
    let dir = work_dir("tagged-inout-call");
    let source = dir.join("call.anvl");
    let output = dir.join("call.ll");
    fs::write(
        &source,
        r#"module main;
enum Mark { Empty, Wide(u64), }
struct Row { item:Mark, }
fn peek(inout count:u64, rows:[Row;589824], i:usize)->u64 !{panic} {
    count=count+1_u64;
    match rows[i].item {Mark::Empty=>0_u64, Mark::Wide(n)=>n,}
}
fn visit(inout count:u64, i:usize)->u64 !{panic} {
    let rows=[Row {item:Mark::Empty};589824];
    peek(inout count,rows,i)
}
fn main(i:usize)->u64 !{panic} {
    var count=0_u64;
    let seen=visit(inout count,i);
    seen+count
}"#,
    )
    .unwrap();
    let out = cli("build", &source)
        .args([
            "--native",
            "--emit-hosted-llvm",
            "x86_64-apple-darwin",
            "-o",
        ])
        .arg(&output)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let ir = fs::read_to_string(&output).unwrap();
    // One private array in visit and one in peek. A local copy in visit
    // would overflow its frame even though count is passed through.
    assert_eq!(ir.matches("alloca i8, i64 9437184,").count(), 2);
    fs::remove_file(output).unwrap();
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
fn tagged_read_reuses_one_private_buffer_but_keeps_live_snapshots() {
    let dir = work_dir("tagged-call");
    let source = dir.join("call.anvl");
    let output = dir.join("call.ll");
    // The caller owns one physical buffer. The leaf is charged for its
    // input but reads that buffer directly. Two live versions still fail.
    for (body, fits) in [
        ("peek(rows, i)", true),
        (
            "let old=rows; rows[i]=Row {item:Mark::Wide(17_u64)};
             let seen=peek(rows, i);
             match old[i].item {Mark::Empty=>seen, Mark::Wide(n)=>n,}",
            false,
        ),
    ] {
        fs::write(
            &source,
            format!(
                r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
fn peek(rows:[Row;589824], i:usize)->u64 !{{panic}} {{
    match rows[i].item {{Mark::Empty=>0_u64, Mark::Wide(n)=>n,}}
}}
fn main(i:usize)->u64 !{{panic}} {{
    var rows=[Row {{item:Mark::Empty}};589824];
    {body}
}}"#
            ),
        )
        .unwrap();
        let mut cmd = cli("build", &source);
        cmd.args([
            "--native",
            "--emit-hosted-llvm",
            "x86_64-apple-darwin",
            "-o",
        ])
        .arg(&output);
        if fits {
            let out = cmd.output().unwrap();
            assert!(out.status.success(), "{out:?}");
            let ir = fs::read_to_string(&output).unwrap();
            assert_eq!(ir.matches("alloca i8, i64 9437184,").count(), 1);
            assert!(ir.lines().any(|l| l.starts_with("define internal ")
                && l.contains("@f")
                && l.contains("(ptr %r")));
            fs::remove_file(&output).unwrap();
        } else {
            rejected(&mut cmd, "native stack storage budget");
            assert!(!output.exists());
        }
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
fn llvm_frame_reports_the_borrowing_callee_before_emitting_an_object() {
    use anvl_native::shared::{Limits, Target, lower_and_verify, native};
    use anvl_semantic::{AdmissionBudget, AdmissionLimits};

    // The caller needs just the table. The callee borrows it, but also
    // needs 8 MiB of scratch. Only the combined charge exceeds 16 MiB.
    let source = b"module main;
enum Mark { Empty, Wide(u64), }
struct Row { item:Mark, }
fn peek(rows:[Row;589824], i:usize)->u64 !{panic} {
    let scratch=[3_u8;8388608];
    let n=u64(scratch[i]);
    match rows[i].item {Mark::Empty=>n, Mark::Wide(x)=>n+x,}
}
fn main(i:usize)->u64 !{panic} {
    let rows=[Row {item:Mark::Wide(7_u64)};589824];
    peek(rows,i)
}";
    let mut budget =
        AdmissionBudget::new(AdmissionLimits::new(10_000_000, 1_000_000, 256).unwrap());
    let unit = anvl_elaborate::compile_source_with_admission(
        source,
        anvl_runtime::TargetPointerWidth::W64,
        &mut budget,
    )
    .unwrap();
    let program = lower_and_verify(
        &unit.program,
        Target::DarwinX64V2,
        Limits::default(),
        std::num::NonZeroUsize::MIN,
    )
    .unwrap();
    let error = native::emit_hosted_llvm(&program).unwrap_err();
    assert!(format!("{error:?}").contains("native stack storage budget"));
    let native::NativeError::LlvmFrame(frame) = error else {
        panic!("missing frame breakdown");
    };
    assert!(!frame.entry_bridge);
    assert!(program.subjects().nth(frame.function).is_some());
    assert_eq!(frame.virtual_bytes, 9_437_184);
    assert!((8_388_608..8_392_704).contains(&frame.alloca_bytes));
    assert_eq!(frame.total_bytes, frame.alloca_bytes + 9_437_184);
    assert_eq!(frame.largest_bytes, 9_437_184);
    assert!(frame.largest.starts_with("borrowed register"));
    // Four bytes of tag, four of padding, then the eight-byte payload.
    assert!(
        frame
            .to_string()
            .contains("589824 elements at 16-byte stride"),
        "{frame}"
    );
}

#[test]
fn tagged_read_borrow_still_charges_the_callee_input() {
    let dir = work_dir("tagged-account");
    let source = dir.join("read.anvl");
    let output = dir.join("read.ll");
    // A 9 MiB borrowed parameter plus independent scratch. Only the
    // callee can exceed the budget, and only if the input stays charged.
    for (size, fits) in [(6291456, true), (9437184, false)] {
        fs::write(
            &source,
            format!(
                r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
fn peek(rows:[Row;589824], i:usize)->u64 !{{panic}} {{
    let scratch=[3_u8;{size}];
    let n=u64(scratch[i]);
    match rows[i].item {{Mark::Empty=>n, Mark::Wide(x)=>n+x,}}
}}
fn main(i:usize)->u64 !{{panic}} {{
    let rows=[Row {{item:Mark::Wide(7_u64)}};589824];
    peek(rows,i)
}}"#
            ),
        )
        .unwrap();
        let mut cmd = cli("build", &source);
        cmd.args([
            "--native",
            "--emit-hosted-llvm",
            "x86_64-apple-darwin",
            "-o",
        ])
        .arg(&output);
        if fits {
            let out = cmd.output().unwrap();
            assert!(out.status.success(), "{out:?}");
            let ir = fs::read_to_string(&output).unwrap();
            assert_eq!(ir.matches("alloca i8, i64 9437184,").count(), 1);
            assert_eq!(ir.matches("alloca i8, i64 6291456,").count(), 1);
            fs::remove_file(&output).unwrap();
        } else {
            rejected(&mut cmd, "native stack storage budget");
            assert!(!output.exists());
        }
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

const TAGGED_LEAVES: &str = r#"module main;
enum Mark { Empty, Wide(u64), }
struct Row { item:Mark, }
type Rows = [Row;4];
fn peek(left:Rows,right:Rows,i:usize)->u64 !{panic} {
    var turn=0_u64;
    var sum=0_u64;
    while turn<2_u64 {
        let x=match left[i].item { Mark::Empty=>0_u64, Mark::Wide(n)=>n, };
        let y=match right[i].item { Mark::Empty=>0_u64, Mark::Wide(n)=>n, };
        sum=sum+x+3_u64*y;
        turn=turn+1_u64;
    };
    sum
}
fn edit(rows:Rows,i:usize)->u64 !{panic} {
    var scratch=rows;
    scratch[i]=Row {item:Mark::Wide(19_u64)};
    match scratch[i].item { Mark::Empty=>0_u64, Mark::Wide(n)=>n, }
}
fn main(i:usize)->((u64,u64),u64) !{panic} {
    let old=[Row {item:Mark::Wide(7_u64)};4];
    var rows=old;
    rows[0_usize]=Row {item:Mark::Empty};
    let before=peek(old,rows,i);
    let changed=edit(old,i);
    ((before,changed),peek(rows,old,i))
}"#;

#[test]
fn tagged_read_borrow_loop_keeps_local_edits_private() {
    let dir = work_dir("tagged-leaves");
    let source = dir.join("read.anvl");
    let output = dir.join("read.ll");
    fs::write(&source, TAGGED_LEAVES).unwrap();
    let out = cli("build", &source)
        .args([
            "--native",
            "--emit-hosted-llvm",
            "x86_64-apple-darwin",
            "-o",
        ])
        .arg(&output)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let ir = fs::read_to_string(&output).unwrap();
    let mut functions = ir
        .split("define internal ")
        .filter_map(|s| s.split_once("\n}").map(|(body, _)| body));
    let peek = functions
        .clone()
        .find(|s| {
            s.lines()
                .next()
                .is_some_and(|line| line.matches("ptr %r").count() == 2)
        })
        .expect("both arrays borrowed");
    assert!(!peek.contains("alloca i8, i64 64,"));
    let edit = functions
        .find(|s| {
            s.lines()
                .next()
                .is_some_and(|line| line.contains("@f") && line.contains("(ptr %v"))
        })
        .expect("private input for edit");
    assert!(edit.contains("alloca i8, i64 64,"));
    fs::remove_file(output).unwrap();
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
fn tagged_read_repeated_calls_keep_only_the_live_arrays() {
    let dir = work_dir("tagged-repeated");
    let source = dir.join("read.anvl");
    let output = dir.join("read.ll");
    // Two 6 MiB buffers fit in each frame. Even one extra local would
    // exceed the cap. Two simultaneously live 9 MiB versions cannot fit.
    for (count, functions, slots) in [
        (
            393216,
            r#"
fn pair(a:Rows, b:Rows, i:usize)->u64 !{panic} {
    value(a[i])+value(b[i])
}
fn main(i:usize)->u64 !{panic} {
    let left=[Row {item:Mark::Wide(7_u64)};393216];
    let right=[Row {item:Mark::Empty};393216];
    pair(left,right,i)+pair(right,left,i)
}"#,
            Some((6291456, 4)),
        ),
        (
            589824,
            r#"
fn peek(rows:Rows, i:usize)->u64 !{panic} { value(rows[i]) }
fn main(i:usize)->u64 !{panic} {
    let rows=[Row {item:Mark::Empty};589824];
    peek(rows,i)+peek(rows,0_usize)
}"#,
            Some((9437184, 2)),
        ),
        (
            589824,
            r#"
fn peek(rows:Rows, i:usize)->u64 !{panic} { value(rows[i]) }
fn main(i:usize)->u64 !{panic} {
    var rows=[Row {item:Mark::Empty};589824];
    let old=rows;
    rows[i]=Row {item:Mark::Wide(7_u64)};
    peek(old,i)+peek(rows,i)
}"#,
            None,
        ),
    ] {
        fs::write(
            &source,
            format!(
                r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
type Rows = [Row;{count}];
fn value(row:Row)->u64 {{
    match row.item {{Mark::Empty=>0_u64, Mark::Wide(n)=>n,}}
}}
{functions}"#
            ),
        )
        .unwrap();
        let mut cmd = cli("build", &source);
        cmd.args([
            "--native",
            "--emit-hosted-llvm",
            "x86_64-apple-darwin",
            "-o",
        ])
        .arg(&output);
        if let Some((bytes, expected)) = slots {
            let out = cmd.output().unwrap();
            assert!(out.status.success(), "{functions}: {out:?}");
            let ir = fs::read_to_string(&output).unwrap();
            assert_eq!(
                ir.matches(&format!("alloca i8, i64 {bytes},")).count(),
                expected
            );
            fs::remove_file(&output).unwrap();
        } else {
            rejected(&mut cmd, "native stack storage budget");
            assert!(!output.exists());
        }
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn mixed_local_table(n: usize, save: bool) -> String {
    let (before, old) = if save {
        ("let saved=a;", "value(saved[i])")
    } else {
        ("let initial=value(a[0_usize]);", "initial")
    };
    format!(
        r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
type Rows=[Row;{n}];
fn value(row:Row)->u64 {{ match row.item {{Mark::Empty=>0_u64,Mark::Wide(v)=>v,}} }}
fn put(inout total:u64,inout a:Rows,i:usize)->text !{{panic}} {{
    total=total+1_u64;
    a[i]=Row {{item:Mark::Wide(19_u64)}};
    "abc"
}}
fn clear(inout a:Rows,inout total:u64,i:usize) !{{panic}} {{
    a[i]=Row {{item:Mark::Empty}};
    total=total+1_u64;
}}
fn visit(inout n:u64,i:usize)->(u64,u64,u64,usize) !{{panic}} {{
    var a=[Row {{item:Mark::Wide(7_u64)}};{n}];
    {before}
    let label=put(inout n,inout a,i);
    let seen=value(a[i]);
    clear(inout a,inout n,i);
    ({old},seen,value(a[i]),text::byte_len(label))
}}
fn main(i:usize)->((u64,u64,u64,usize),u64) !{{panic}} {{
    var count=0_u64;
    let result=visit(inout count,i);
    (result,count)
}}"#
    )
}

fn projected_local_table(n: usize, save: bool) -> String {
    mixed_local_table(n, save)
        .replace("struct Row", "struct Key { index:usize, }\nstruct Row")
        .replace(
            "let label=put(inout n,inout a,i);",
            "let key=Key {index:i}; let label=put(inout n,inout a,key.index);",
        )
        .replace(
            "clear(inout a,inout n,i);",
            "clear(inout a,inout n,0_usize);",
        )
}

#[test]
fn mixed_local_table_accepts_scalar_arguments_after_capture() {
    let dir = work_dir("capture-scalar");
    let source = dir.join("calls.anvl");
    let output = dir.join("calls.ll");
    for save in [false, true] {
        fs::write(&source, projected_local_table(589824, save)).unwrap();
        let mut cmd = cli("build", &source);
        cmd.args([
            "--native",
            "--emit-hosted-llvm",
            "x86_64-apple-darwin",
            "-o",
        ])
        .arg(&output);
        if save {
            rejected(&mut cmd, "native stack storage budget");
            assert!(!output.exists());
        } else {
            let out = cmd.output().unwrap();
            assert!(out.status.success(), "{out:?}");
            fs::remove_file(&output).unwrap();
        }
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
fn mixed_local_table_reuses_a_private_root_but_keeps_a_saved_version() {
    let dir = work_dir("mixed-local-table");
    let source = dir.join("calls.anvl");
    let output = dir.join("calls.ll");
    let build = |save| {
        fs::write(&source, mixed_local_table(589824, save)).unwrap();
        let mut cmd = cli("build", &source);
        cmd.args([
            "--native",
            "--emit-hosted-llvm",
            "x86_64-apple-darwin",
            "-o",
        ])
        .arg(&output);
        cmd
    };
    // One 9 MiB owner fits per frame. A second live version cannot.
    let out = build(false).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let ir = fs::read_to_string(&output).unwrap();
    assert!(
        !ir.lines()
            .any(|line| line.contains("%local") && line.contains("alloca i8, i64 9437184,"))
    );
    fs::remove_file(&output).unwrap();
    rejected(&mut build(true), "native stack storage budget");
    assert!(!output.exists());
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn record_reads(count: usize) -> String {
    format!(
        r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
type Rows = [Row;{count}];
struct Thing {{ left:u64, right:u64, mark:Mark, }}
fn value(m:Mark)->u64 {{
    match m {{ Mark::Empty=>0_u64, Mark::Wide(n)=>n, }}
}}
fn thing(a:Rows,b:Rows,marks:[Mark;4],i:usize)->Thing !{{panic}} {{
    Thing {{ left:value(a[i].item), right:value(b[i].item), mark:marks[i] }}
}}
fn main(i:usize)->(u64,u64) !{{panic}} {{
    var rows=[Row {{item:Mark::Wide(7_u64)}};{count}];
    let old=rows;
    rows[0_usize]=Row {{item:Mark::Wide(19_u64)}};
    var marks=[Mark::Wide(31_u64);4];
    let first=thing(old,rows,marks,i);
    marks[0_usize]=Mark::Empty;
    let second=thing(rows,old,marks,i);
    (first.left*100_u64+first.right+value(first.mark),
     second.left*100_u64+second.right+value(second.mark))
}}"#
    )
}

#[test]
fn scalar_table_return_has_one_destination_per_live_result() {
    let dir = work_dir("scalar-result");
    let source = dir.join("calls.anvl");
    let output = dir.join("calls.ll");
    for (count, fit) in [(327680, true), (589824, false)] {
        fs::write(
            &source,
            format!(
                r#"module main;
fn table(v:u128)->[u128;{count}] {{[v;{count}]}}
fn main(i:usize)->(u128,u128) !{{panic}} {{
    let a=table(7_u128);
    let b=table(31_u128);
    (a[i],b[i])
}}"#
            ),
        )
        .unwrap();
        let mut cmd = cli("build", &source);
        cmd.args([
            "--native",
            "--emit-hosted-llvm",
            "x86_64-apple-darwin",
            "-o",
        ])
        .arg(&output);
        // Two 5 MiB results fit only without the two unused locals.
        // Two 9 MiB results must stay live and still fail.
        if fit {
            let out = cmd.output().unwrap();
            assert!(out.status.success(), "{out:?}");
            let ir = fs::read_to_string(&output).unwrap();
            assert!(
                !ir.lines()
                    .any(|l| l.contains("%local") && l.contains("alloca i8, i64 5242880,"))
            );
            fs::remove_file(&output).unwrap();
        } else {
            rejected(&mut cmd, "native stack storage budget");
            assert!(!output.exists());
        }
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
fn direct_row_returns_keep_both_results_without_unused_locals() {
    let dir = work_dir("row-return");
    let source = dir.join("rows.anvl");
    let output = dir.join("rows.ll");
    let program = |count: usize| {
        format!(
            r#"module main;
struct Row {{ value:u64, other:u64, }}
type Rows = [Row;{count}];
fn rows(n:u64)->Rows {{ [Row {{ value:n, other:11_u64 }};{count}] }}
fn main(i:usize)->(u64,u64) !{{panic}} {{
    var current=rows(7_u64);
    let saved=current;
    current=rows(19_u64);
    (saved[i].value,current[i].value)
}}"#
        )
    };
    let export = || {
        let mut cmd = cli("build", &source);
        cmd.args([
            "--native",
            "--emit-hosted-llvm",
            "x86_64-apple-darwin",
            "-o",
        ])
        .arg(&output);
        cmd
    };
    // Two live 5 MiB results fit; reserving two unused locals as well does not.
    fs::write(&source, program(327680)).unwrap();
    let out = export().output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let ir = fs::read_to_string(&output).unwrap();
    assert!(
        !ir.lines()
            .any(|line| { line.contains("%local") && line.contains("alloca i8, i64 5242880,") })
    );
    fs::remove_file(&output).unwrap();

    // Both results are live after the second call. Two 9 MiB arrays cannot fit.
    fs::write(&source, program(589824)).unwrap();
    rejected(&mut export(), "native stack storage budget");
    assert!(!output.exists());

    #[cfg(all(
        anvl_llvm_sdk,
        any(target_os = "linux", target_os = "windows"),
        target_arch = "x86_64"
    ))]
    {
        fs::write(&source, program(4)).unwrap();
        for i in ["0", "3", "4"] {
            let out = cli("run", &source)
                .args(["--compare-native", "--llvm", i])
                .output()
                .unwrap();
            let bad = i == "4";
            assert_eq!(out.status.code(), Some(i32::from(bad)), "{out:?}");
            let (answer, diagnostic) = if bad {
                ("", "native: matched\nanvl: program panicked: Bounds\n")
            } else {
                ("(7, 19)\n", "native: matched\n")
            };
            assert_eq!(out.stdout, answer.as_bytes(), "{out:?}");
            assert_eq!(out.stderr, diagnostic.as_bytes(), "{out:?}");
        }
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
fn tagged_read_record_keeps_enum_copies_and_hidden_results() {
    let dir = work_dir("tagged-record");
    let source = dir.join("record.anvl");
    let output = dir.join("record.ll");
    // Two live 6 MiB arrays fit. A single extra capture would exceed 16 MiB.
    fs::write(&source, record_reads(393216)).unwrap();
    let out = cli("build", &source)
        .args([
            "--native",
            "--emit-hosted-llvm",
            "x86_64-apple-darwin",
            "-o",
        ])
        .arg(&output)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let ir = fs::read_to_string(&output).unwrap();
    assert_eq!(ir.matches("alloca i8, i64 6291456,").count(), 4);
    for size in [64, 32] {
        let allocation = format!(" = alloca i8, i64 {size},");
        let locals = ir
            .lines()
            .filter(|line| line.contains("%local") && line.contains(&allocation));
        assert_eq!(locals.count(), 2, "{size}-byte locals");
    }
    fs::remove_file(output).unwrap();
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn forwarded_reads(count: usize, scratch: usize) -> String {
    format!(
        r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
type Rows=[Row;{count}];
fn peek(rows:Rows,i:usize)->u64 !{{panic}} {{
    match rows[i].item {{Mark::Empty=>0_u64, Mark::Wide(n)=>n,}}
}}
fn middle(inout calls:u64,src:text,rows:Rows,i:usize)->u64 !{{panic}} {{
    calls=calls+1_u64;
    let n=peek(rows,i);
    let scratch=[0_u8;{scratch}];
    n+u64(text::byte_len(src))+u64(scratch[i])
}}
fn outer(inout calls:u64,src:text,rows:Rows,i:usize)->u64 !{{panic}} {{
    let first=middle(inout calls,src,rows,i);
    let last=middle(inout calls,src,rows,i);
    first*100_u64+last
}}
fn owner(inout calls:u64,i:usize)->(u64,u64) !{{panic}} {{
    var rows=[Row {{item:Mark::Wide(7_u64)}};{count}];
    let first=outer(inout calls,"abc",rows,i);
    rows[0_usize]=Row {{item:Mark::Empty}};
    let last=outer(inout calls,"z",rows,i);
    (first,last)
}}
fn main(i:usize)->((u64,u64),u64) !{{panic}} {{
    var calls=0_u64;
    let pair=owner(inout calls,i);
    (pair,calls)
}}"#
    )
}

const FORWARD_CONTROLS: &str = r#"module main;
enum Mark { Empty, Wide(u64), }
struct Row { item:Mark, }
type Rows=[Row;4];
fn peek(rows:Rows,i:usize)->u64 !{panic} {
    match rows[i].item {Mark::Empty=>0_u64, Mark::Wide(n)=>n,}
}
fn pair(a:Rows,b:Rows,i:usize)->u64 !{panic} { peek(a,i)+peek(b,i) }
fn edit(input:Rows,i:usize)->u64 !{panic} {
    var rows=input;
    let first=peek(rows,i);
    rows[0_usize]=Row {item:Mark::Wide(10_u64)};
    first+peek(rows,i)
}
fn main(i:usize)->(u64,u64,u64) !{panic} {
    let rows=[Row {item:Mark::Wide(9_u64)};4];
    (pair(rows,rows,i),edit(rows,i),peek(rows,i))
}"#;

fn owned_result_reads(count: usize) -> String {
    format!(
        r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
type Rows=[Row;{count}];
struct Place {{ path:text, start:usize, end:usize, }}
fn name(rows:Rows,label:text,i:usize)->text !{{alloc,panic}} {{
    match rows[i].item {{ Mark::Empty=>"", Mark::Wide(_)=>text::concat(label,"!"), }}
}}
fn find(rows:Rows,label:text,i:usize)->Option<Place> !{{alloc,panic}} {{
    match rows[i].item {{
        Mark::Empty=>Option::None,
        Mark::Wide(_)=>{{
            if i==0_usize {{ return Option::None; }};
            let p=Place {{path:text::concat(label,"."),start:i,end:i+1_usize}};
            Option::Some(take p)
        }},
    }}
}}
fn main(i:usize)->usize !{{alloc,panic}} {{
    let rows=[Row {{item:Mark::Wide(7_u64)}};{count}];
    let first=name(rows,"ab",0_usize);
    let old=find(rows,"xyz",1_usize);
    let next=name(rows,"wxyz",i);
    let last=find(rows,"z",i);
    let a=match old {{ Option::Some(p)=>text::byte_len(p.path), Option::None=>0_usize, }};
    let b=match last {{ Option::Some(p)=>text::byte_len(p.path), Option::None=>0_usize, }};
    text::byte_len(first)*1000_usize+text::byte_len(next)*100_usize+a*10_usize+b
}}"#
    )
}

#[test]
fn tagged_owned_results_keep_private_destinations_beside_one_table() {
    let dir = work_dir("tagged-owned");
    let source = dir.join("owned.anvl");
    let output = dir.join("owned.ll");
    fs::write(&source, owned_result_reads(589824)).unwrap();
    let out = cli("build", &source)
        .args([
            "--native",
            "--emit-hosted-llvm",
            "x86_64-apple-darwin",
            "-o",
        ])
        .arg(&output)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let ir = fs::read_to_string(&output).unwrap();
    // A second 9 MiB table in main would exceed the frame budget.
    // Four text inputs, two text results and two Option<Place> destinations stay private.
    for (size, expected) in [(9437184, 0), (24, 6), (48, 2)] {
        let pattern = format!(" = alloca i8, i64 {size},");
        assert_eq!(
            ir.lines()
                .filter(|l| l.contains("%local") && l.contains(&pattern))
                .count(),
            expected,
            "size {size}"
        );
    }
    fs::remove_file(output).unwrap();
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
fn tagged_forward_keeps_one_buffer_and_the_full_callee_charge() {
    let dir = work_dir("tagged-forward");
    let source = dir.join("nested.anvl");
    let output = dir.join("nested.ll");
    let build = |program: &str| {
        fs::write(&source, program).unwrap();
        let mut cmd = cli("build", &source);
        cmd.args([
            "--native",
            "--emit-hosted-llvm",
            "x86_64-apple-darwin",
            "-o",
        ])
        .arg(&output);
        cmd
    };
    let emit = |program: &str| {
        let out = build(program).output().unwrap();
        assert!(out.status.success(), "{out:?}");
        let ir = fs::read_to_string(&output).unwrap();
        fs::remove_file(&output).unwrap();
        ir
    };
    let ir = emit(&forwarded_reads(589824, 4));
    // Only owner allocates the table. The two intermediate functions
    // and peek still take read pointers, with no nested recapture.
    assert_eq!(ir.matches("alloca i8, i64 9437184,").count(), 1);
    assert_eq!(
        ir.lines()
            .filter(|line| line.starts_with("define internal ")
                && line.contains(" @f")
                && line
                    .split("ptr %r")
                    .skip(1)
                    .any(|s| s.starts_with(|c: char| c.is_ascii_digit())))
            .count(),
        3
    );
    rejected(
        &mut build(&forwarded_reads(589824, 8388608)),
        "native stack storage budget",
    );
    assert!(!output.exists());

    let ir = emit(FORWARD_CONTROLS);
    // main and edit each have a private table. pair has two private
    // parameters and its caller keeps both repeated-argument snapshots.
    assert_eq!(ir.matches("alloca i8, i64 64,").count(), 6);
    assert_eq!(
        ir.lines()
            .filter(|l| l.contains("%local") && l.contains(" = alloca i8, i64 64,"))
            .count(),
        2
    );
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn scalar_companion(n: usize, width: usize, dst: usize) -> String {
    format!(
        r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
type Rows=[Row;{n}];
type Values=[u64;{width}];
fn gather(rows:Rows, needs:[u64;8], i:usize)->Values !{{panic}} {{
    let v=match rows[i].item {{Mark::Empty=>0_u64, Mark::Wide(x)=>x,}};
    let sum=v+needs[i];
    [sum;{width}]
}}
fn fill(rows:Rows, needs:[u64;8], i:usize, inout dst:[u64;{dst}]) !{{panic}} {{
    let v=match rows[i].item {{Mark::Empty=>0_u64, Mark::Wide(x)=>x,}};
    dst[3_usize]=v+needs[i];
}}
fn main(i:usize)->(u64,u64,u64) !{{panic}} {{
    var rows=[Row {{item:Mark::Wide(7_u64)}};{n}];
    var needs=[3_u64;8];
    let before=gather(rows,needs,i);
    rows[0_usize]=Row {{item:Mark::Empty}};
    needs[0_usize]=19_u64;
    var dst=[0_u64;{dst}];
    fill(rows,needs,i,inout dst);
    (before[0_usize],dst[3_usize],needs[0_usize])
}}"#
    )
}

#[test]
fn scalar_companion_keeps_private_array_guards_beside_table_reads() {
    let dir = work_dir("scalar-companion");
    let source = dir.join("tables.anvl");
    let output = dir.join("tables.ll");
    let build = |width, dst| {
        fs::write(&source, scalar_companion(589824, width, dst)).unwrap();
        let mut cmd = cli("build", &source);
        cmd.args([
            "--native",
            "--emit-hosted-llvm",
            "x86_64-apple-darwin",
            "-o",
        ])
        .arg(&output);
        cmd
    };
    // Each call needs a different 64-byte input snapshot. Even one extra
    // 9 MiB row snapshot exceeds the caller's frame limit.
    let out = build(4, 4).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let ir = fs::read_to_string(&output).unwrap();
    let locals = |bytes| {
        let pattern = format!(" = alloca i8, i64 {bytes},");
        ir.lines()
            .filter(|l| l.contains("%local") && l.contains(&pattern))
            .count()
    };
    assert_eq!(locals(9437184), 0);
    assert_eq!(locals(64), 2);
    fs::remove_file(&output).unwrap();
    // Neither the result nor the inout may share the read array's type.
    for (width, dst) in [(8, 4), (4, 8)] {
        rejected(&mut build(width, dst), "native stack storage budget");
        assert!(!output.exists());
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn table_reads(count: usize) -> String {
    format!(
        r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
struct Word {{ digit:u32, present:bool, }}
struct Info {{ a:u64, b:u64, c:u64, }}
enum Bonus {{ Zero, Add(Info), }}
fn read_tables(rows:[Row;{count}], words:[Word;{count}], info:Info, bonus:Bonus,
    inout calls:u64, i:usize)->u64 !{{panic}} {{
    calls=calls+1_u64;
    let x=match rows[i].item {{Mark::Empty=>0_u64, Mark::Wide(n)=>n,}};
    let y=if words[i].present {{u64(words[i].digit)}} else {{0_u64}};
    let z=match bonus {{Bonus::Zero=>0_u64, Bonus::Add(v)=>v.c,}};
    x*100_u64+y*10_u64+info.a+z
}}
fn visit(inout calls:u64,i:usize)->(u64,u64) !{{panic}} {{
    var rows=[Row {{item:Mark::Wide(7_u64)}};{count}];
    var words=[Word {{digit:3_u32,present:true}};{count}];
    let info=Info {{a:1_u64,b:2_u64,c:4_u64}};
    let first=read_tables(rows,words,info,Bonus::Add(info),inout calls,i);
    rows[0_usize]=Row {{item:Mark::Empty}};
    words[1_usize]=Word {{digit:9_u32,present:false}};
    let last=read_tables(rows,words,info,Bonus::Zero,inout calls,i);
    (first,last)
}}
fn main(i:usize)->((u64,u64),u64) !{{panic}} {{
    var calls=0_u64;
    let pair=visit(inout calls,i);
    (pair,calls)
}}"#
    )
}

#[test]
fn tagged_read_tables_keep_guard_copies_and_reject_aliases_per_call() {
    let dir = work_dir("tagged-tables");
    let source = dir.join("tables.anvl");
    let output = dir.join("tables.ll");
    let emit = |program: &str| {
        fs::write(&source, program).unwrap();
        let out = cli("build", &source)
            .args([
                "--native",
                "--emit-hosted-llvm",
                "x86_64-apple-darwin",
                "-o",
            ])
            .arg(&output)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let ir = fs::read_to_string(&output).unwrap();
        fs::remove_file(&output).unwrap();
        ir
    };
    let locals = |ir: &str, bytes| {
        let pattern = format!(" = alloca i8, i64 {bytes},");
        ir.lines()
            .filter(|l| l.contains("%local") && l.contains(&pattern))
            .count()
    };
    // 8 MiB of tagged rows + 4 MiB of padded plain records per frame.
    // Either additional snapshot exceeds the limit including other locals.
    let ir = emit(&table_reads(524288));
    for bytes in [8388608, 4194304] {
        assert_eq!(ir.matches(&format!("alloca i8, i64 {bytes},")).count(), 2);
    }
    assert_eq!(locals(&ir, 24), 2);
    assert_eq!(locals(&ir, 32), 2);

    // A copy into y gives two distinct read captures. Collapsing their
    // roots loses forwarding for the 9 MiB table, which cannot fit twice.
    // Exercise enum arrays beside a hidden result and a crowded slot retry.
    let header = r#"module main;
enum Mark { Empty, Wide(u64), }
struct Row { item:Mark, }
type Rows=[Row;589824];
fn value(m:Mark)->u64 { match m { Mark::Empty=>0_u64, Mark::Wide(v)=>v, } }
"#;
    let enums = r#"type Marks=[Mark;4];
struct Triple { first:u64, second:u64, third:u64, }
fn sample(rows:Rows,x:Marks,y:Marks,i:usize)->Triple !{panic} {
    Triple { first:value(rows[i].item), second:value(x[i]), third:value(y[i]) }
}
fn main(i:usize)->u64 !{panic} {
    let rows=[Row {item:Mark::Wide(17_u64)};589824];
    let x=[Mark::Wide(7_u64);4];
    let y=x;
    let seen=sample(rows,x,y,i);
    seen.first+seen.second+seen.third
}"#;
    let declarations = r#"struct Word { digit:u64, }
type Words=[Word;8];
fn sample(rows:Rows,x:Words,y:Words,i:usize)->u64 !{panic} {
    value(rows[i].item)+x[i].digit+y[i].digit
}
"#;
    let mut words = String::from(
        r#"fn main(i:usize)->u64 !{panic} {
    var rows=[Row {item:Mark::Empty};589824];
    rows[i]=Row {item:Mark::Wide(17_u64)};
    let x=[Word {digit:7_u64};8];
    let y=x;
    var tiny=[0_u64;4];
"#,
    );
    for i in 1..=129 {
        words.push_str(&format!("    tiny[i]={i}_u64;\n"));
    }
    let ordinary = format!("{declarations}{words}    sample(rows,x,y,i)+tiny[i]\n}}");
    for body in [enums, ordinary.as_str()] {
        let ir = emit(&format!("{header}{body}"));
        assert_eq!(ir.matches("alloca i8, i64 9437184,").count(), 2);
        assert_eq!(locals(&ir, 9437184), 0);
    }

    // A local reload can redirect storage and block unrelated forwarding
    // whether the inout call names its callee or uses a function value.
    let bump = "fn bump(inout a:[u64;8])->unit !{panic} { a[0_usize]=7_u64; }\n";
    for call in ["bump(inout aux);", "let f=bump; f(inout aux);"] {
        let ir = emit(&format!(
            "{header}{declarations}{bump}{words}    var aux=[0_u64;8];\n    {call}\n    sample(rows,x,y,i)+tiny[i]+aux[0_usize]\n}}"
        ));
        assert_eq!(ir.matches("alloca i8, i64 9437184,").count(), 2);
        assert_eq!(locals(&ir, 9437184), 0);
    }

    // A borrowed companion disqualifies that whole call. A second call
    // with only the private tagged input must still elide its snapshot.
    let ir = emit(
        r#"module main;
enum Mark { Empty, Wide(u64), }
struct Row { item:Mark, }
struct Word { digit:u64, }
type Rows=[Row;4];
type Words=[Word;6];
fn only(rows:Rows)->u64 {1_u64}
fn both(rows:Rows,w:Words)->u64 {2_u64}
fn repeated(rows:Rows,x:Words,y:Words)->u64 {3_u64}
fn visit(w:Words)->u64 !{panic} {
    let rows=[Row {item:Mark::Empty};4];
    let local_words=[Word {digit:4_u64};6];
    only(rows)+both(rows,w)+repeated(rows,local_words,local_words)
}
fn main()->u64 !{panic} {
    let words=[Word {digit:5_u64};6];
    visit(words)
}"#,
    );
    // only borrows. both and repeated must still initialize all five snapshots,
    // but their lifetimes are disjoint across calls. Resolve scratch aliases
    // before checking that repeated's two Words arguments cannot clobber each other.
    assert_eq!(locals(&ir, 64), 1);
    assert_eq!(locals(&ir, 48), 2);
    let visit = ir
        .split("define internal ")
        .find(|body| body.contains("%local") && body.contains("alloca i8, i64 64,"))
        .unwrap();
    let mut roots = std::collections::HashMap::new();
    let mut pending = Vec::new();
    let mut calls = Vec::new();
    for line in visit.lines().map(str::trim) {
        if let Some((slot, init)) = line.split_once(" = ")
            && slot.starts_with("%local")
        {
            let root = init
                .strip_prefix("getelementptr i8, ptr ")
                .map_or(slot, |alias| alias.strip_suffix(", i64 0").unwrap());
            roots.insert(slot, root);
        }
        if let Some((op, args)) = line.split_once("(ptr ")
            && args.starts_with("%local")
        {
            let dst = args.split_once(',').unwrap().0;
            let kind = if op.starts_with("call void @copy") {
                "Rows"
            } else {
                assert!(op.starts_with("call void @llvm.memmove") && args.contains("i64 48,"));
                "Words"
            };
            pending.push((kind, roots[dst]));
        }
        if line.contains(" = call ") && line.contains(" i64 @f") {
            calls.push(std::mem::take(&mut pending));
        }
    }
    assert!(pending.is_empty());
    let [only, both, repeated] = calls.as_slice() else {
        panic!("expected three calls: {calls:?}");
    };
    assert!(only.is_empty());
    let [("Rows", rows), ("Words", words)] = both.as_slice() else {
        panic!("missing guard copies: {both:?}");
    };
    let [("Rows", again), ("Words", left), ("Words", right)] = repeated.as_slice() else {
        panic!("missing repeated copies: {repeated:?}");
    };
    assert_eq!(again, rows);
    assert_ne!(left, right);
    assert!(left == words || right == words);
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn mixed_reads(count: usize) -> String {
    format!(
        r#"module main;
enum Mark {{ Empty, Wide(u64), }}
enum Side {{ Base, Extra, }}
struct Row {{ item:Mark, }}
type Rows = [Row;{count}];
fn choose(rows:Rows, side:Side, i:usize)->u64 !{{panic}} {{
    let base=match side {{ Side::Base=>0_u64, Side::Extra=>10_u64, }};
    match rows[i].item {{ Mark::Empty=>base, Mark::Wide(n)=>base+n, }}
}}
fn append_digit(inout total:u64, inout bytes:usize, label:text, rows:Rows, i:usize) !{{panic}} {{
    bytes=bytes+text::byte_len(label);
    let digit=match rows[i].item {{ Mark::Empty=>0_u64, Mark::Wide(n)=>n, }};
    total=total*10_u64+digit;
}}
fn visit(inout total:u64,inout bytes:usize,label:text,i:usize)->u64 !{{panic}} {{
    var rows=[Row {{item:Mark::Wide(7_u64)}};{count}];
    let first=choose(rows,Side::Extra,i);
    append_digit(inout total,inout bytes,label,rows,i);
    rows[0_usize]=Row {{item:Mark::Empty}};
    append_digit(inout total,inout bytes,label,rows,i);
    first
}}
fn main(i:usize)->(u64,u64,usize) !{{alloc,panic}} {{
    let label=text::concat("ab","c");
    var total=1_u64;
    var bytes=0_usize;
    let first=visit(inout total,inout bytes,label,i);
    (first,total,bytes+text::byte_len(label))
}}"#
    )
}

#[test]
fn tagged_read_mixed_keeps_text_snapshots_but_removes_row_locals() {
    let dir = work_dir("tagged-mixed");
    let source = dir.join("mixed.anvl");
    let output = dir.join("mixed.ll");
    // One 9 MiB array per frame fits. A single extra capture in visit fails.
    fs::write(&source, mixed_reads(589824)).unwrap();
    let out = cli("build", &source)
        .args([
            "--native",
            "--emit-hosted-llvm",
            "x86_64-apple-darwin",
            "-o",
        ])
        .arg(&output)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let ir = fs::read_to_string(&output).unwrap();
    assert_eq!(ir.matches("alloca i8, i64 9437184,").count(), 3);
    let visit = ir
        .split("define internal ")
        .filter_map(|s| s.split_once("\n}").map(|(body, _)| body))
        .find(|body| body.contains("alloca i8, i64 9437184,") && body.contains("%local"))
        .expect("visit frame");
    let locals = visit
        .lines()
        .filter(|line| line.contains("%local") && line.contains(" = alloca i8, i64 24,"));
    assert_eq!(locals.count(), 2);
    assert!(
        !visit
            .lines()
            .any(|line| line.contains("%local") && line.contains(" = alloca i8, i64 9437184,"))
    );
    fs::remove_file(output).unwrap();
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn result_reads(count: usize) -> String {
    format!(
        r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
type Rows=[Row;{count}];
struct Number {{ digit:u64, size:usize, calls:u64, }}
fn wide(rows:Rows, label:text, inout n:u64, i:usize)->Option<Number> !{{panic}} {{
    n=n+1_u64;
    match rows[i].item {{
        Mark::Empty=>Option::None,
        Mark::Wide(x)=>Option::Some(Number {{digit:x,size:text::byte_len(label),calls:n}}),
    }}
}}
fn fraction(rows:Rows,i:usize)->Option<f64> !{{panic}} {{
    match rows[i].item {{ Mark::Empty=>Option::None, Mark::Wide(_)=>Option::Some(1.5), }}
}}
fn report(rows:Rows, inout n:u64, i:usize)->Number !{{panic}} {{
    n=n+10_u64;
    let x=match rows[i].item {{ Mark::Empty=>0_u64, Mark::Wide(v)=>v, }};
    Number {{digit:x,size:i,calls:n}}
}}
fn visit(inout n:u64,i:usize)->(u64,u64,u64) !{{panic}} {{
    var rows=[Row {{item:Mark::Wide(7_u64)}};{count}];
    let old=wide(rows,"abc",inout n,i);
    let first=fraction(rows,i);
    rows[0_usize]=Row {{item:Mark::Empty}};
    let next=wide(rows,"z",inout n,i);
    let last=fraction(rows,i);
    let end=report(rows,inout n,i);
    let a=match old {{ Option::Some(v)=>v.digit+u64(v.size)+v.calls, Option::None=>0_u64, }};
    let b=match next {{ Option::Some(v)=>v.digit+u64(v.size)+v.calls, Option::None=>0_u64, }};
    let x=match first {{ Option::Some(v)=>if v==1.5 {{100_u64}} else {{0_u64}}, Option::None=>0_u64, }};
    let y=match last {{ Option::Some(v)=>if v==1.5 {{200_u64}} else {{0_u64}}, Option::None=>0_u64, }};
    (a+x,b+y,end.digit+end.calls)
}}
fn main(i:usize)->(u64,u64,u64) !{{panic}} {{
    var n=0_u64;
    visit(inout n,i)
}}"#
    )
}

#[test]
fn tagged_read_result_preserves_hidden_storage_and_register_return() {
    let dir = work_dir("tagged-results");
    let source = dir.join("read.anvl");
    let output = dir.join("read.ll");
    fs::write(&source, result_reads(589824)).unwrap();
    let out = cli("build", &source)
        .args([
            "--native",
            "--emit-hosted-llvm",
            "x86_64-apple-darwin",
            "-o",
        ])
        .arg(&output)
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let ir = fs::read_to_string(&output).unwrap();
    // visit and its three callees each keep a single 9 MiB buffer.
    assert_eq!(ir.matches("alloca i8, i64 9437184,").count(), 4);
    let visit = ir
        .split("define internal ")
        .filter_map(|s| s.split_once("\n}").map(|(body, _)| body))
        .find(|body| body.contains("alloca i8, i64 9437184,") && body.contains("%local"))
        .expect("visit frame");
    // Two Option<Number> destinations, two text snapshots, one Number.
    for (size, expected) in [(32, 2), (24, 3), (9437184, 0)] {
        let pattern = format!(" = alloca i8, i64 {size},");
        assert_eq!(
            visit
                .lines()
                .filter(|l| l.contains("%local") && l.contains(&pattern))
                .count(),
            expected
        );
    }
    assert_eq!(visit.matches(" { i64, i64 } @f").count(), 2);
    fs::remove_file(output).unwrap();
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
fn tagged_read_keeps_captures_for_other_call_shapes() {
    let dir = work_dir("tagged-call-controls");
    let source = dir.join("call.anvl");
    let output = dir.join("call.ll");
    for (callee, call, captures) in [
        ("fn f(a:Rows)->[u64;3] {[1_u64;3]}", "f(rows)[0_usize]", 1),
        ("fn f(take a:Rows)->u64 {2_u64}", "f(take rows)", 1),
        (
            "fn f(inout n:u64,a:Rows)->u64 {n=7_u64;n}",
            "var n=1_u64; f(inout n,rows)",
            1,
        ),
        ("fn f(a:Rows,b:Rows)->u64 {3_u64}", "f(rows,rows)", 2),
        (
            "fn f(a:Rows,b:Rows)->Option<u64> {Option::Some(7_u64)}",
            "let v=f(rows,rows); match v {Option::Some(n)=>n,Option::None=>0_u64,}",
            2,
        ),
        (
            r#"fn f(a:Rows,b:Rows)->text {"xyz"}"#,
            "let v=f(rows,rows);u64(text::byte_len(v))",
            2,
        ),
        (
            "struct Place { path:text, start:usize, end:usize, } fn f(a:Rows,b:Rows)->Option<Place> {Option::None}",
            "let v=f(rows,rows); match v {Option::Some(_)=>1_u64,Option::None=>0_u64,}",
            2,
        ),
        (
            "fn f(a:Rows)->Option<text> {Option::None}",
            "let v=f(rows); match v {Option::Some(_)=>1_u64,Option::None=>0_u64,}",
            1,
        ),
        (
            "fn f(inout n:u64,a:Rows)->Option<u64> {n=7_u64;Option::Some(n)}",
            "var n=0_u64;let v=f(inout n,rows);match v {Option::Some(k)=>k,Option::None=>0_u64,}",
            1,
        ),
        (
            "fn f(take t:text,a:Rows)->u64 {2_u64}",
            r#"f("pin",rows)"#,
            1,
        ),
        (
            "fn f(t:text,a:Rows,b:Rows)->u64 {3_u64}",
            r#"f("pin",rows,rows)"#,
            2,
        ),
        (
            "fn f(t:text,a:Rows)->[u64;3] {[1_u64;3]}",
            r#"f("pin",rows)[0_usize]"#,
            1,
        ),
        (
            r#"fn f(inout a:Rows,t:text,b:Rows)->u64 !{panic} {
                a[0_usize]=Row {item:Mark::Empty};
                match b[0_usize].item {Mark::Empty=>0_u64,Mark::Wide(n)=>n,}
            }
            fn outer(inout a:Rows)->u64 !{panic} {
                let saved=a;
                f(inout a,"pin",saved)
            }"#,
            "outer(inout rows)",
            2,
        ),
        (
            "struct Pair { x:u64, y:u64, z:u64, } fn f(a:Rows,b:Rows)->Pair { Pair {x:1_u64,y:2_u64,z:3_u64} }",
            "let p=f(rows,rows); p.x",
            2,
        ),
        (
            "fn f(inout a:Rows)->u64 !{panic} {a[0_usize]=Row {item:Mark::Empty};4_u64}",
            "f(inout rows)",
            1,
        ),
    ] {
        fs::write(
            &source,
            format!(
                r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
type Rows = [Row;4];
{callee}
fn main()->u64 !{{panic}} {{
    var rows=[Row {{item:Mark::Wide(9_u64)}};4];
    {call}
}}"#
            ),
        )
        .unwrap();
        let out = cli("build", &source)
            .args([
                "--native",
                "--emit-hosted-llvm",
                "x86_64-apple-darwin",
                "-o",
            ])
            .arg(&output)
            .output()
            .unwrap();
        assert!(out.status.success(), "{call}: {out:?}");
        let ir = fs::read_to_string(&output).unwrap();
        let locals = ir
            .lines()
            .filter(|line| line.contains("%local") && line.contains(" = alloca i8, i64 64,"));
        assert_eq!(locals.count(), captures, "{call}");
        fs::remove_file(&output).unwrap();
    }
    fs::remove_file(source).unwrap();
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
    fn forwarded_tables_need_a_complete_bounded_call_chain() {
        let dir = work_dir("table-stack");
        let source = dir.join("table.anvl");
        let program = r#"module main;
type Table=[u64;349513];
fn peek(a:Table,b:Table,i:usize)->u64 !{panic} { a[i]+b[i] }
fn main(rounds:usize,index:usize,seed:u64)->u64 !{panic} {
    var a=[7_u64;349513];
    let b=[19_u64;349513];
    a[index]=seed;
    let saved=a;
    var total=0_u64;
    var j=0_usize;
    while j<rounds {
        let i=(index+j*37_usize)%349513_usize;
        let value=peek(a,b,i);
        total=total+value;
        a[i]=seed+u64(j)+1_u64;
        j=j+1_usize;
    };
    total+saved[index]*1000003_u64+a[index]*11_u64
}"#;
        fs::write(&source, program).unwrap();
        let run = |index: &str| {
            let mut cmd = cli("run", &source);
            cmd.args([
                "--native",
                "--llvm",
                "--native-opt",
                "speed",
                "--",
                "2",
                index,
                "5",
            ]);
            cmd
        };
        // Six charges of 2,796,104 plus scalars exceed the limit. Only
        // four buffers exist. The two rounds read 5+19, then 7+19.
        // The saved last element stays 5 and the new one becomes 6.
        expect(&mut run("349512"), "", Ok("5000131"));
        expect(&mut run("349513"), "", Err("Bounds"));

        let ir = dir.join("table.ll");
        rejected(
            cli("build", &source)
                .args([
                    "--native",
                    "--emit-hosted-llvm",
                    "x86_64-apple-darwin",
                    "-o",
                ])
                .arg(&ir),
            "native stack storage budget",
        );
        assert!(!ir.exists());

        // 6 MiB in peek fits its own frame but exceeds 16 MiB with the
        // caller's four buffers. Recursion has no static chain bound.
        for body in [
            "let pad=[1_u8;6291456]; a[i]+b[i]+u64(pad[i])",
            "if i==0_usize { a[i]+b[i] } else { peek(a,b,0_usize) }",
        ] {
            fs::write(&source, program.replace("a[i]+b[i]", body)).unwrap();
            rejected(&mut run("349512"), "native stack storage budget");
        }
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn forwarded_records_need_private_storage_and_a_bounded_chain() {
        let dir = work_dir("record-stack");
        let source = dir.join("record.anvl");
        // Eight calls capture the same two 1 MiB values. Charging the sixteen
        // snapshots alone would use the entire budget, before any real slot.
        let reads = ["peek(packet,bytes,i)"; 8].join("+");
        let program = format!(
            r#"module main;
struct Data {{ words:[u8;1048576], }}
struct Packet {{ data:Data, }}
fn peek(packet:Packet,bytes:[u8;1048576],i:usize)->u64 !{{panic}} {{
    u64(packet.data.words[i])*100_u64+u64(bytes[i])
}}
fn main(i:usize,x:u8,y:u8)->u64 !{{panic}} {{
    let packet=Packet {{data:Data {{words:[x;1048576]}}}};
    let bytes=[y;1048576];
    {reads}
}}"#
        );
        fs::write(&source, &program).unwrap();
        let run = |index: &str, opt: &str| {
            let mut cmd = cli("run", &source);
            cmd.args([
                "--native",
                "--llvm",
                "--native-opt",
                opt,
                "--",
                index,
                "7",
                "11",
            ]);
            cmd
        };
        // 8 * (7 * 100 + 11) = 5688.
        expect(&mut run("1048575", "speed"), "", Ok("5688"));
        expect(&mut run("1048576", "speed"), "", Err("Bounds"));

        let ir = dir.join("record.ll");
        rejected(
            cli("build", &source)
                .args([
                    "--native",
                    "--emit-hosted-llvm",
                    "x86_64-apple-darwin",
                    "-o",
                ])
                .arg(&ir),
            "native stack storage budget",
        );
        assert!(!ir.exists());

        // The caller alone needs more than 4 MiB. A 12 MiB pad fits in
        // peek but not alongside the caller. Keep a smaller positive control.
        fs::write(
            &source,
            program.replace(
                "u64(packet.data.words[i])*100_u64+u64(bytes[i])",
                "let pad=[1_u8;11534336]; u64(pad[i])",
            ),
        )
        .unwrap();
        expect(&mut run("1048575", "none"), "", Ok("8"));

        // The live inputs plus 15 MiB exceed the real limit. A terminating
        // recursive call still lacks a complete acyclic stack proof.
        for body in [
            "let pad=[1_u8;12582912]; u64(pad[i])",
            "let pad=[1_u8;15728640]; u64(pad[i])",
            "if i==0_usize { 1_u64 } else { peek(packet,bytes,0_usize) }",
        ] {
            fs::write(
                &source,
                program.replace("u64(packet.data.words[i])*100_u64+u64(bytes[i])", body),
            )
            .unwrap();
            for opt in ["none", "speed"] {
                rejected(&mut run("1048575", opt), "native stack storage budget");
            }
        }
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
    fn write_each_keeps_a_copied_sibling_separate_from_the_mutable_original() {
        let dir = work_dir("write-each-alias");
        let source = dir.join("tables.anvl");
        let output = dir.join("tables.ll");
        fs::write(
            &source,
            r#"module main;
enum Mark { Empty, Wide(u64), }
struct Row { item:Mark, }
type Rows=[Row;8];
type Counts=[u64;8];
fn edit(old:Counts,inout current:Counts,inout rows:Rows,i:usize,again:bool) !{panic} {
    if again { edit(old,inout current,inout rows,i,false); };
    current[i]=0_u64;
    rows[i]=Row {item:Mark::Wide(old[i])};
}
fn main(i:usize)->(u64,u64) !{panic} {
    var rows=[Row {item:Mark::Empty};8];
    var counts=[31_u64;8];
    let saved=counts;
    edit(saved,inout counts,inout rows,i,true);
    let seen=match rows[i].item {Mark::Empty=>0_u64,Mark::Wide(v)=>v,};
    (seen,counts[i])
}"#,
        )
        .unwrap();
        compare(&source, &["7"], Ok("(31, 0)"));
        compare(&source, &["8"], Err("Bounds"));
        let out = cli("build", &source)
            .args([
                "--native",
                "--emit-hosted-llvm",
                "x86_64-apple-darwin",
                "-o",
            ])
            .arg(&output)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let ir = fs::read_to_string(&output).unwrap();
        // main keeps both Counts captures, but can lend the distinct Rows.
        let main = ir
            .split("define internal ")
            .filter_map(|s| s.split_once("\n}").map(|(body, _)| body))
            .find(|body| {
                body.lines().next().is_some_and(|s| {
                    s.contains(" @f") && !s.contains("inout") && s.contains("i64 ")
                })
            })
            .expect("main");
        let locals = |size| {
            main.lines()
                .filter(|l| l.contains("%local") && l.contains(&format!("alloca i8, i64 {size},")))
                .count()
        };
        assert_eq!(locals(64), 2);
        assert_eq!(locals(128), 0);
        fs::remove_file(&output).unwrap();
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn mixed_table_read_survives_same_type_inout_clear() {
        let dir = work_dir("mixed-table-clear");
        let source = dir.join("clear.anvl");
        fs::write(
            &source,
            r#"module main;
enum Mark { Empty, Wide(u64), }
struct Row { item:Mark, }
type Rows=[Row;4];
fn value(row:Row)->u64 { match row.item {Mark::Empty=>0_u64,Mark::Wide(v)=>v,} }
fn clear(src:Rows,inout dst:Rows,i:usize)->u64 !{panic} {
    dst[i]=Row {item:Mark::Empty};
    value(src[i])
}
fn main(i:usize)->(u64,u64,u64) !{panic} {
    let original=[Row {item:Mark::Wide(31_u64)};4];
    var changed=[Row {item:Mark::Wide(7_u64)};4];
    let seen=clear(original,inout changed,i);
    (seen,value(changed[i]),value(original[i]))
}"#,
        )
        .unwrap();
        compare(&source, &["0"], Ok("(31, 0, 31)"));
        compare(&source, &["3"], Ok("(31, 0, 31)"));
        compare(&source, &["4"], Err("Bounds"));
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
    fn tagged_row_overflow_keeps_a_snapshot_live_through_copies() {
        let dir = work_dir("tagged-copy-values");
        let source = dir.join("versions.anvl");
        let updates = "rows[i]=Row {item:Mark::Wide(4294967303_u64)};\n".repeat(65);
        fs::write(
            &source,
            format!(
                r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
fn value(row:Row)->u64 {{
    match row.item {{ Mark::Empty=>0_u64, Mark::Wide(n)=>n, }}
}}
fn main(i:usize)->(u64,u64,u64) !{{panic}} {{
    var rows=[Row {{item:Mark::Empty}};4];
    rows[i]=Row {{item:Mark::Wide(19_u64)}};
    let saved=rows;
    {updates}
    let next=rows;
    rows[0_usize]=Row {{item:Mark::Empty}};
    (value(saved[i]),value(next[i]),value(rows[i]))
}}"#
            ),
        )
        .unwrap();
        compare(&source, &["0"], Ok("(19, 4294967303, 0)"));
        compare(&source, &["3"], Ok("(19, 4294967303, 4294967303)"));
        compare(&source, &["4"], Err("Bounds"));
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn local_inout_preserves_both_writebacks_and_bounds() {
        let dir = work_dir("local-inout-values");
        let source = dir.join("calls.anvl");
        for (pair, answer) in [(false, "(19, 26)"), (true, "(31, 0)")] {
            fs::write(&source, local_inout_program(4, pair)).unwrap();
            compare(&source, &["3"], Ok(answer));
            compare(&source, &["4"], Err("Bounds"));
        }
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn enum_table_reloads_preserve_saved_tags_and_bounds() {
        let dir = work_dir("enum-reloads");
        let source = dir.join("slots.anvl");
        for (save, result) in [(false, "(19, 0, 0)"), (true, "(19, 0, 4294967303)")] {
            fs::write(&source, enum_table_source(4, save)).unwrap();
            compare(&source, &["3"], Ok(result));
            compare(&source, &["4"], Err("Bounds"));
        }
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn tagged_reload_preserves_saved_values_across_a_backedge_and_bounds() {
        let dir = work_dir("tagged-reload-loop");
        let source = dir.join("loop.anvl");
        fs::write(
            &source,
            r#"module main;
enum Mark { Empty, Small(u8), Wide(u64), }
struct Row { item:Mark, }
fn value(row:Row)->u64 !{panic} {
    match row.item { Mark::Empty=>0_u64, Mark::Small(n)=>u64(n), Mark::Wide(n)=>n, }
}
fn flip(i:usize,inout a:[Row;4],inout b:[Row;3]) !{panic} {
    let first=a[i];
    a[i]=b[i];
    b[i]=first;
}
fn cycle(turns:usize,inout a:[Row;4],i:usize,inout b:[Row;3])->u64 !{panic} {
    let old=a;
    var j=0_usize;
    while j < turns {
        flip(i,inout a,inout b);
        j=j+1_usize;
    };
    value(old[i])
}
fn main(n:usize,i:usize)->(u64,u64,u64) !{panic} {
    var a=[Row {item:Mark::Wide(4294967303_u64)};4];
    var b=[Row {item:Mark::Small(19_u8)};3];
    let saved=cycle(n,inout a,i,inout b);
    (saved,value(a[i]),value(b[i]))
}"#,
        )
        .unwrap();
        compare(&source, &["1", "0"], Ok("(4294967303, 19, 4294967303)"));
        compare(&source, &["2", "2"], Ok("(4294967303, 4294967303, 19)"));
        compare(&source, &["1", "3"], Err("Bounds"));
        compare(&source, &["1", "4"], Err("Bounds"));
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn cutoff_local_keeps_writeback_and_bounds() {
        let dir = work_dir("cutoff-local-run");
        let source = dir.join("calls.anvl");
        for save in [false, true] {
            fs::write(&source, cutoff_locals(589824, 68, save)).unwrap();
            for (i, answer) in [("3", Ok("((5, 17), 1, 14)")), ("16384", Err("Bounds"))] {
                expect(
                    cli("run", &source).args(["--native", "--llvm", "--", i]),
                    "",
                    answer,
                );
            }
        }
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn mixed_local_table_projection_keeps_address_and_saved_value() {
        let dir = work_dir("projected-table-values");
        let source = dir.join("calls.anvl");
        for save in [false, true] {
            fs::write(&source, projected_local_table(4, save)).unwrap();
            // Put writes key.index, but clear always writes row zero.
            compare(&source, &["3"], Ok("((7, 19, 19, 3), 2)"));
            compare(&source, &["0"], Ok("((7, 19, 0, 3), 2)"));
            compare(&source, &["4"], Err("Bounds"));
        }
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn mixed_local_table_keeps_tags_results_and_bounds() {
        let dir = work_dir("mixed-local-table-values");
        let source = dir.join("calls.anvl");
        for save in [false, true] {
            fs::write(&source, mixed_local_table(4, save)).unwrap();
            compare(&source, &["3"], Ok("((7, 19, 0, 3), 2)"));
            compare(&source, &["4"], Err("Bounds"));
        }
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn tagged_row_swaps_preserve_snapshots_across_inout_and_panic() {
        let dir = work_dir("tagged-swaps");
        let source = dir.join("rows.anvl");
        fs::write(
            &source,
            r#"module main;
enum Mark { Empty, Small(u8), Wide(u64), }
struct Row { item: Mark, }
fn value(row: Row) -> u64 !{panic} {
    match row.item {
        Mark::Empty => 0_u64,
        Mark::Small(n) => u64(n),
        Mark::Wide(n) => n,
    }
}
fn edit(inout rows: [Row;4], i: usize) -> Row !{panic} {
    let old = rows;
    rows[0_usize] = Row { item: Mark::Small(253_u8) };
    old[i]
}
fn main(n: usize, i: usize) -> (u64,u64,u64,u64) !{panic} {
    var a = [Row { item: Mark::Empty };4];
    var b = [Row { item: Mark::Wide(4294967303_u64) };4];
    var j = 0_usize;
    while j < n {
        let tmp = a;
        a = b;
        b = tmp;
        j = j + 1_usize;
    };
    let before = a;
    let saved = edit(inout a, i);
    (value(before[0_usize]), value(saved), value(a[0_usize]), value(b[0_usize]))
}"#,
        )
        .unwrap();
        compare(&source, &["1", "0"], Ok("(4294967303, 4294967303, 253, 0)"));
        compare(&source, &["2", "0"], Ok("(0, 0, 253, 4294967303)"));
        compare(&source, &["1", "4"], Err("Bounds"));
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn tagged_read_result_keeps_prior_payloads_across_none_and_mutation() {
        let dir = work_dir("tagged-result-values");
        let source = dir.join("read.anvl");
        fs::write(&source, result_reads(4)).unwrap();
        // The first payload contributes 7 + 3 + 1. The second contributes
        // 7 + 1 + 2 only for the unchanged row. report sees call count 12.
        compare(&source, &["0"], Ok("(111, 0, 12)"));
        compare(&source, &["3"], Ok("(111, 210, 19)"));
        compare(&source, &["4"], Err("Bounds"));
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn tagged_owned_results_survive_later_calls_and_bounds() {
        let dir = work_dir("tagged-owned-values");
        let source = dir.join("owned.anvl");
        fs::write(&source, owned_result_reads(4)).unwrap();
        // Lengths of "ab!", "wxyz!", "xyz." and either no path or "z.".
        compare(&source, &["0"], Ok("3540"));
        compare(&source, &["3"], Ok("3542"));
        compare(&source, &["4"], Err("Bounds"));
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn tagged_forward_preserves_nested_reads_edits_and_bounds() {
        let dir = work_dir("tagged-forward-values");
        let source = dir.join("nested.anvl");
        fs::write(&source, forwarded_reads(4, 4)).unwrap();
        compare(&source, &["0"], Ok("((1010, 101), 4)"));
        compare(&source, &["3"], Ok("((1010, 808), 4)"));
        compare(&source, &["4"], Err("Bounds"));
        fs::write(&source, FORWARD_CONTROLS).unwrap();
        compare(&source, &["0"], Ok("(18, 19, 9)"));
        compare(&source, &["3"], Ok("(18, 18, 9)"));
        compare(&source, &["4"], Err("Bounds"));
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn scalar_companion_preserves_the_saved_result_and_separate_writeback() {
        let dir = work_dir("scalar-companion-values");
        let source = dir.join("tables.anvl");
        for (width, dst) in [(4, 4), (8, 4), (4, 8)] {
            fs::write(&source, super::scalar_companion(4, width, dst)).unwrap();
            compare(&source, &["0"], Ok("(10, 19, 19)"));
            compare(&source, &["3"], Ok("(10, 10, 19)"));
            compare(&source, &["4"], Err("Bounds"));
        }
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn tagged_read_tables_preserve_edits_tags_and_bounds() {
        let dir = work_dir("tagged-table-values");
        let source = dir.join("tables.anvl");
        fs::write(&source, table_reads(4)).unwrap();
        // 700 + 30 + 1 + 4 initially. The second call has no bonus.
        compare(&source, &["0"], Ok("((735, 31), 2)"));
        compare(&source, &["1"], Ok("((735, 701), 2)"));
        compare(&source, &["3"], Ok("((735, 731), 2)"));
        compare(&source, &["4"], Err("Bounds"));
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn tagged_read_mixed_observes_mutation_and_preserves_owned_text() {
        let dir = work_dir("tagged-mixed-results");
        let source = dir.join("mixed.anvl");
        fs::write(&source, mixed_reads(4)).unwrap();
        // Start at 1 and append 7, then 0 or 7. Three reads of "abc".
        compare(&source, &["0"], Ok("(17, 170, 9)"));
        compare(&source, &["3"], Ok("(17, 177, 9)"));
        compare(&source, &["4"], Err("Bounds"));
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn tagged_read_borrow_keeps_the_callers_old_value_and_bounds() {
        let dir = work_dir("tagged-leaf-results");
        let source = dir.join("read.anvl");
        fs::write(&source, TAGGED_LEAVES).unwrap();
        // Two turns of x+3*y. The local edit returns 19 but old[i] stays 7.
        compare(&source, &["0"], Ok("((14, 19), 42)"));
        compare(&source, &["3"], Ok("((56, 19), 56)"));
        compare(&source, &["4"], Err("Bounds"));
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn tagged_read_record_preserves_both_versions_and_the_first_result() {
        let dir = work_dir("tagged-record-results");
        let source = dir.join("record.anvl");
        fs::write(&source, record_reads(4)).unwrap();
        // 7*100 + 19 + 31, then 19*100 + 7 + 0. The last row never changes.
        compare(&source, &["0"], Ok("(750, 1907)"));
        compare(&source, &["3"], Ok("(738, 738)"));
        compare(&source, &["4"], Err("Bounds"));
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn tagged_read_repeated_pairs_preserve_order_and_the_snapshot() {
        let dir = work_dir("tagged-pairs");
        let source = dir.join("pairs.anvl");
        fs::write(
            &source,
            r#"module main;
enum Mark { Empty, Small(u8), Wide(u64), }
struct Row { item:Mark, }
type Rows = [Row;4];
fn value(row:Row)->u64 !{panic} {
    match row.item { Mark::Empty=>0_u64, Mark::Small(n)=>u64(n), Mark::Wide(n)=>n, }
}
fn pair(a:Rows, b:Rows, inout calls:u64, i:usize)->u64 !{panic} {
    calls=calls+1_u64;
    value(a[i])*1000_u64+value(b[i])
}
fn visit(inout calls:u64, i:usize)->(u64,u64) !{panic} {
    var rows=[Row {item:Mark::Empty};4];
    rows[0_usize]=Row {item:Mark::Wide(4294967303_u64)};
    let old=rows;
    rows[0_usize]=Row {item:Mark::Small(19_u8)};
    let a=pair(old,rows,inout calls,i);
    let b=pair(rows,old,inout calls,i);
    (a,b)
}
fn main(i:usize)->((u64,u64),u64) !{panic} {
    var calls=3_u64;
    let seen=visit(inout calls,i);
    (seen,calls)
}"#,
        )
        .unwrap();
        compare(&source, &["0"], Ok("((4294967303019, 4294986303), 5)"));
        compare(&source, &["3"], Ok("((0, 0), 5)"));
        compare(&source, &["4"], Err("Bounds"));
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn guarded_table_read_observes_edits_owned_writeback_and_bounds() {
        let dir = work_dir("guarded-table-values");
        let source = dir.join("read.anvl");
        for (repeated, returns_text) in [(false, false), (true, false), (false, true), (true, true)]
        {
            fs::write(
                &source,
                super::guarded_table_read(4, repeated, returns_text),
            )
            .unwrap();
            compare(
                &source,
                &["0"],
                Ok(if repeated { "(1400, 3)" } else { "(700, 3)" }),
            );
            compare(
                &source,
                &["3"],
                Ok(if repeated { "(1414, 3)" } else { "(707, 3)" }),
            );
            compare(&source, &["4"], Err("Bounds"));
        }
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn nested_tables_keep_saved_values_swapped_arguments_and_bounds() {
        let dir = work_dir("nested-tables-values");
        let source = dir.join("tables.anvl");
        for saved in [false, true] {
            fs::write(&source, super::nested_tables(saved)).unwrap();
            // B advances 2 -> 3 -> 4. A advances 7 -> 10 -> 14.
            let expected = if saved {
                "(704, 2, 14, 4)"
            } else {
                "(1404, 2, 14, 4)"
            };
            compare(&source, &["0"], Ok(expected));
            compare(&source, &["1023"], Ok(expected));
            // The first index commits B before A fails. The second fails on B.
            compare(&source, &["1024"], Err("Bounds"));
            compare(&source, &["1025"], Err("Bounds"));
        }
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn nested_tables_update_preserves_loop_writeback_and_first_fault() {
        let dir = work_dir("nested-tables-update-values");
        let source = dir.join("tables.anvl");
        for same in [false, true] {
            fs::write(&source, super::nested_tables_update(same)).unwrap();
            // B goes 2 -> 3 -> 4. A goes 7 + 4 + 3 = 14, then 14 + 4 + 4 = 22.
            compare(&source, &["1023", "3"], Ok("(2204, 22, 4)"));
            // At 1024 only the longer B can commit before the division.
            compare(
                &source,
                &["1024", "0"],
                Err(if same { "Bounds" } else { "DivideByZero" }),
            );
            compare(&source, &["1024", "3"], Err("Bounds"));
            compare(&source, &["1025", "0"], Err("Bounds"));
        }
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn nested_tables_update_keeps_the_last_local_write_private() {
        let dir = work_dir("nested-tables-private");
        let source = dir.join("tables.anvl");
        fs::write(
            &source,
            r#"module main;
enum Mark { Empty, Wide(u64), }
struct Row { item:Mark, }
type A=[Row;1024];
type B=[Row;1025];
fn value(m:Mark)->u64 { match m {Mark::Empty=>0_u64,Mark::Wide(v)=>v,} }
fn edit(inout b:B,inout a:A,i:usize,d:u64) !{panic} {
    b[i]=Row {item:Mark::Wide(value(b[i].item)+1_u64)};
    let step=12_u64/d;
    a[i]=Row {item:Mark::Wide(value(a[i].item)+step)};
}
fn visit(i:usize,inout a:A,inout b:B)->u64 !{panic} {
    edit(inout b,inout a,i,3_u64);
    var scratch=a;
    scratch[i]=Row {item:Mark::Empty};
    value(scratch[i].item)
}
fn main(i:usize)->(u64,u64,u64) !{panic} {
    var a=[Row {item:Mark::Wide(7_u64)};1024];
    var b=[Row {item:Mark::Wide(2_u64)};1025];
    let seen=visit(i,inout a,inout b);
    (seen,value(a[i].item),value(b[i].item))
}"#,
        )
        .unwrap();
        // The last use of a inside visit is a copy, not a commit to its caller.
        // Clearing scratch must leave 7 + 12/3 in a and 2 + 1 in b.
        let expected = Ok("(0, 11, 3)");
        expect(cli("run", &source).arg("1023"), "", expected);
        for opt in ["none", "speed"] {
            expect(
                cli("run", &source).args(["--native", "--llvm", "--native-opt", opt, "1023"]),
                "",
                expected,
            );
        }
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn nested_tables_plain_keeps_old_rows_writeback_and_later_bounds() {
        let dir = work_dir("nested-plain-values");
        let source = dir.join("rows.anvl");
        for saved in [false, true] {
            fs::write(&source, super::nested_tables_plain(saved)).unwrap();
            let expected = if saved {
                "(7, 19, true, 1)"
            } else {
                "(19, 19, true, 1)"
            };
            compare(&source, &["0"], Ok(expected));
            compare(&source, &["3"], Ok("(0, 19, true, 1)"));
            compare(&source, &["4"], Err("Bounds"));
        }
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn chain_loans_preserve_swapped_mutations_repeated_reads_and_bounds() {
        let dir = work_dir("chain-loans-values");
        let source = dir.join("chain.anvl");
        for recursive in [true, false] {
            fs::write(&source, super::chain_loans(recursive)).unwrap();
            // (A,B,notes) advances (7,2,1) -> (10,3,6) -> (14,4,11).
            let expected = if recursive {
                "(22, 14, 4, 11)"
            } else {
                "(12, 10, 3, 6)"
            };
            compare(&source, &["15"], Ok(expected));
            compare(&source, &["16"], Err("Bounds"));
        }
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn whole_loans_keep_saved_payload_repeated_reads_and_bounds() {
        let dir = work_dir("whole-loans-values");
        let source = dir.join("whole.anvl");
        for recursive in [true, false] {
            fs::write(&source, super::whole_loans(recursive)).unwrap();
            // Some(7, 5+5+3) survives the update. The later read gives None.
            compare(&source, &["7"], Ok("(20, 0)"));
            compare(&source, &["8"], Err("Bounds"));
        }
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn seed_mixed_keeps_register_results_and_first_fault() {
        let dir = work_dir("seed-mixed-values");
        let source = dir.join("mixed.anvl");
        for indirect in [false, true] {
            fs::write(&source, super::seed_mixed_source(true, indirect)).unwrap();
            // 5 + 11 + 12/3 plus the original row. The empty tag selects 29.
            compare(&source, &["0", "3"], Ok("(20, 11, 22, 29)"));
            compare(&source, &["7", "3"], Ok("(27, 11, 22, 7)"));
            compare(&source, &["7", "0"], Err("DivideByZero"));
            compare(&source, &["8", "0"], Err("Bounds"));
        }
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn seed_text_preserves_saved_rows_and_first_fault() {
        let dir = work_dir("seed-text-values");
        let source = dir.join("rows.anvl");
        for saved in [false, true] {
            fs::write(&source, super::seed_text_source(true, saved)).unwrap();
            // Writes add 3+0+2 then 3+1+2. The read adds the text length once more.
            compare(
                &source,
                &["0", "3"],
                Ok(if saved { "(3, 11)" } else { "(14, 11)" }),
            );
            compare(
                &source,
                &["1023", "3"],
                Ok(if saved { "(10, 18)" } else { "(21, 18)" }),
            );
            compare(&source, &["1023", "0"], Err("DivideByZero"));
            compare(&source, &["1024", "0"], Err("Bounds"));
        }
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn seed_reads_keep_the_cursor_snapshot_and_first_fault() {
        let dir = work_dir("seed-reads-values");
        let source = dir.join("reader.anvl");
        for indirect in [false, true] {
            fs::write(&source, super::seed_reader(true, indirect)).unwrap();
            // Add the three text bytes and slot value 3 to the row before and after its edit.
            compare(&source, &["0", "3"], Ok("(1, 7, 4, 13, 17)"));
            compare(&source, &["6", "3"], Ok("(7, 0, 4, 6, 17)"));
            compare(&source, &["6", "0"], Err("DivideByZero"));
            compare(&source, &["7", "0"], Err("Bounds"));
        }
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn seed_updates_preserve_tags_snapshots_and_first_fault() {
        let dir = work_dir("seed-updates-values");
        let source = dir.join("rows.anvl");
        for saved in [false, true] {
            fs::write(&source, super::seed_rows(true, true, saved)).unwrap();
            // Two passes add 4 + 6/3 each to the initially empty or full row.
            compare(
                &source,
                &["0", "3"],
                Ok(if saved { "(0, 12)" } else { "(12, 12)" }),
            );
            compare(
                &source,
                &["1023", "3"],
                Ok(if saved { "(7, 19)" } else { "(19, 19)" }),
            );
            compare(&source, &["1023", "0"], Err("DivideByZero"));
            compare(&source, &["1024", "0"], Err("Bounds"));
        }
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn seed_needs_wide_limbs_saved_rows_and_first_fault() {
        let dir = work_dir("seed-needs-values");
        let source = dir.join("tables.anvl");
        for saved in [false, true] {
            fs::write(&source, super::seed_needs_source(true, saved)).unwrap();
            // Two increments change the low limb from 1 to 3. The observed
            // value adds 6/3, and the cursor advances past the final word.
            compare(
                &source,
                &["7", "3"],
                Ok(if saved {
                    "(18446744073709551619, 18446744073709551619, 7, 31, 8)"
                } else {
                    "(18446744073709551621, 18446744073709551619, 31, 31, 8)"
                }),
            );
            compare(&source, &["7", "0"], Err("DivideByZero"));
            compare(&source, &["8", "0"], Err("Bounds"));
        }
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn scalar_scratch_keeps_intermediate_values_and_first_faults() {
        let dir = work_dir("scalar-scratch-values");
        let source = dir.join("scratch.anvl");
        for saved in [false, true] {
            fs::write(&source, super::scalar_scratch(saved, true)).unwrap();
            // The first two edits leave (9,6). Scratch keeps 9 across the third.
            let expected = if saved {
                "(907, 10, 8)"
            } else {
                "(910, 10, 8)"
            };
            compare(&source, &["3", "1"], Ok(expected));
            compare(&source, &["4", "1"], Err("Bounds"));
            // Division precedes the scratch index but follows the B write.
            compare(&source, &["4", "0"], Err("DivideByZero"));
            compare(&source, &["1025", "0"], Err("Bounds"));
        }
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn write_each_locals_preserve_saved_tags_and_first_faults() {
        let dir = work_dir("write-each-values");
        let source = dir.join("tables.anvl");
        for save in [false, true] {
            fs::write(&source, super::write_each_program(8, save)).unwrap();
            // (row, flag) goes (7,0) -> (0,13) -> (13,6) -> (6,19).
            // The count starts at 10 and adds 3, 4 and 5.
            compare(
                &source,
                &["7", "1"],
                Ok(if save {
                    "(7, 6, 19, 5, 22)"
                } else {
                    "(6, 6, 19, 5, 22)"
                }),
            );
            compare(&source, &["7", "0"], Err("DivideByZero"));
            compare(&source, &["8", "0"], Err("Bounds"));
        }
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn table_companions_preserve_tags_results_writeback_and_bounds() {
        let dir = work_dir("table-companion-values");
        let source = dir.join("call.anvl");
        for repeated in [false, true] {
            fs::write(&source, super::table_companions(4, repeated)).unwrap();
            // 70 + 11 + 2 + 3 + 5, then the saved Info holds 7 + 3 + 3.
            compare(
                &source,
                &["0"],
                Ok(if repeated {
                    "((91, false, 13, 3, 0), 3)"
                } else {
                    "((91, true, 13, 3, 0), 3)"
                }),
            );
            compare(&source, &["3"], Ok("((91, false, 13, 3, 7), 3)"));
            compare(&source, &["4"], Err("Bounds"));
        }
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn path_loans_preserve_saved_results_and_first_bounds() {
        let dir = work_dir("path-loans-values");
        let source = dir.join("path.anvl");
        for same in [false, true] {
            fs::write(&source, super::path_inputs(same)).unwrap();
            compare(&source, &["0"], Ok("(10, 8, 15, 7, 0)"));
            compare(&source, &["7"], Ok("(3, 1, 0, 0, 0)"));
            compare(&source, &["8"], Err("Bounds"));
        }
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn mixed_loans_keep_snapshots_and_first_bounds() {
        let dir = work_dir("mixed-loans-values");
        let source = dir.join("reads.anvl");
        for same in [false, true] {
            fs::write(&source, super::mixed_loans(same)).unwrap();
            // (7+3+2)*100+77, then the empty row contributes zero twice.
            compare(&source, &["0"], Ok("(1277, 13, 0, 1)"));
            compare(&source, &["7"], Ok("(500, 13, 0, 1)"));
            compare(&source, &["8"], Err("Bounds"));
        }
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn recursive_reads_keep_results_snapshots_and_bounds() {
        let dir = work_dir("recursive-reads-values");
        let source = dir.join("reads.anvl");
        for same in [false, true] {
            fs::write(&source, super::recursive_reads(same)).unwrap();
            // Three read_at calls plus two visits. The saved destination stays 13.
            compare(&source, &["0"], Ok("(11, 7, 9, 13, 13, 0, 5)"));
            compare(&source, &["7"], Ok("(4, 0, 9, 13, 13, 0, 5)"));
            compare(&source, &["8"], Err("Bounds"));
        }
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn register_enum_read_preserves_payload_and_writeback() {
        let dir = work_dir("register-enum-values");
        let source = dir.join("call.anvl");
        for local in [false, true] {
            fs::write(&source, super::register_enum_read(4, local)).unwrap();
            compare(&source, &["3", "true"], Ok("(20, 5)"));
            compare(&source, &["0", "false"], Ok("(7, 5)"));
            compare(&source, &["4", "true"], Err("Bounds"));
        }
        fs::remove_file(source).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn tagged_read_with_inout_preserves_old_tags_payloads_and_bounds() {
        let dir = work_dir("tagged-parameter");
        let source = dir.join("read.anvl");
        fs::write(
            &source,
            r#"module main;
enum Mark { Empty, Small(u8), Wide(u64), }
struct Row { item:Mark, }
type Rows = [Row;4];
fn peek(inout count:u64, rows:Rows, i:usize)->u64 !{panic} {
    count=count+1_u64;
    match rows[i].item {
        Mark::Empty=>0_u64, Mark::Small(n)=>u64(n), Mark::Wide(n)=>n,
    }
}
fn visit(inout count:u64, rows:Rows, i:usize)->u64 !{panic} {
    peek(inout count,rows,i)
}
fn main(i:usize)->(u64,u64,u64) !{panic} {
    var rows=[Row {item:Mark::Empty};4];
    rows[0_usize]=Row {item:Mark::Wide(4294967303_u64)};
    rows[1_usize]=Row {item:Mark::Small(253_u8)};
    let old=rows;
    rows[0_usize]=Row {item:Mark::Small(19_u8)};
    var count=5_u64;
    let before=visit(inout count,old,i);
    let after=visit(inout count,rows,i);
    (before,after,count)
}"#,
        )
        .unwrap();
        compare(&source, &["0"], Ok("(4294967303, 19, 7)"));
        compare(&source, &["1"], Ok("(253, 253, 7)"));
        compare(&source, &["3"], Ok("(0, 0, 7)"));
        compare(&source, &["4"], Err("Bounds"));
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

// Like lower_binary, visit reads one tagged table across nested calls,
// forwards a mutable parameter, and updates a different table itself.
fn nested_table_cases() -> [(String, bool, &'static str); 3] {
    let program = r#"module main;
enum Mark { Empty, Wide(u64), }
struct Row { item:Mark, }
type Rows=[Row;8];
type Dest=[Row;9];
fn peek(rows:Rows,inout counts:[u64;4],i:usize)->u64 !{panic} {
    counts[0_usize]=counts[0_usize]+1_u64;
    match rows[i].item {Mark::Empty=>0_u64, Mark::Wide(n)=>n,}
}
fn visit(rows:Rows,inout dst:Dest,inout counts:[u64;4],i:usize)->u64 !{panic} {
    let first=peek(rows,inout counts,i);
    dst[0_usize]=Row {item:Mark::Empty};
    let last=peek(rows,inout counts,i);
    first*10_u64+last
}
fn main(i:usize)->(u64,u64,u64,u64) !{panic} {
    var rows=[Row {item:Mark::Wide(7_u64)};8];
    rows[7_usize]=Row {item:Mark::Empty};
    var dst=[Row {item:Mark::Wide(5_u64)};9];
    var counts=[3_u64;4];
    let result=visit(rows,inout dst,inout counts,i);
    let old=match rows[0_usize].item {Mark::Empty=>0_u64,Mark::Wide(n)=>n,};
    let changed=match dst[0_usize].item {Mark::Empty=>0_u64,Mark::Wide(n)=>n,};
    (result,old,changed,counts[0_usize])
}"#;
    let same_type = program
        .replace("type Dest=[Row;9];", "type Dest=[Row;8];")
        .replace("var dst=[Row {item:Mark::Wide(5_u64)};9];", "var dst=rows;");
    let edited = program.replace(
        "let last=peek(rows,inout counts,i);",
        "var next=rows; next[0_usize]=Row {item:Mark::Wide(2_u64)};
         let last=peek(next,inout counts,i);",
    );
    // Two reads of 7 (or 7 then 2), original 7, cleared destination and 3+2 calls.
    [
        (program.to_owned(), true, "(77, 7, 0, 5)"),
        (same_type, false, "(77, 7, 0, 5)"),
        (edited, false, "(72, 7, 0, 5)"),
    ]
}

#[test]
fn nested_table_borrows_only_beside_disjoint_updates() {
    let dir = work_dir("nested-table-ir");
    let source = dir.join("nested.anvl");
    let output = dir.join("nested.ll");
    for (program, borrow, _) in nested_table_cases() {
        fs::write(&source, program).unwrap();
        let out = cli("build", &source)
            .args([
                "--native",
                "--emit-hosted-llvm",
                "x86_64-apple-darwin",
                "-o",
            ])
            .arg(&output)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        let ir = fs::read_to_string(&output).unwrap();
        // Only visit has two inouts. Its read parameter is eight 16-byte rows.
        let (sig, body) = ir
            .split("define internal ")
            .filter_map(|f| f.split_once('\n'))
            .find(|(s, _)| s.contains(" @f") && s.contains("ptr %inout1"))
            .unwrap();
        let body = body.split_once("\n}").unwrap().0;
        assert_eq!(sig.contains("ptr %r"), borrow, "{sig}");
        assert_eq!(body.contains("alloca i8, i64 128,"), !borrow, "{sig}");
        fs::remove_file(&output).unwrap();
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[cfg(all(
    anvl_llvm_sdk,
    any(target_os = "linux", target_os = "windows"),
    target_arch = "x86_64"
))]
#[test]
fn nested_table_preserves_snapshots_writeback_and_bounds() {
    let dir = work_dir("nested-table-values");
    let source = dir.join("nested.anvl");
    for (program, _, answer) in nested_table_cases() {
        fs::write(&source, program).unwrap();
        for (index, result) in [
            ("0", Some(answer)),
            ("7", Some("(0, 7, 0, 5)")),
            ("8", None),
        ] {
            let out = cli("run", &source)
                .args(["--compare-native", "--llvm", "--", index])
                .output()
                .unwrap();
            let (code, stdout, stderr) = match result {
                Some(value) => (0, format!("{value}\n"), "native: matched\n"),
                None => (
                    1,
                    String::new(),
                    "native: matched\nanvl: program panicked: Bounds\n",
                ),
            };
            assert_eq!(out.status.code(), Some(code), "{out:?}");
            assert_eq!(out.stdout, stdout.as_bytes(), "{out:?}");
            assert_eq!(out.stderr, stderr.as_bytes(), "{out:?}");
        }
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn local_inout_program(n: usize, pair: bool) -> String {
    let body = if pair {
        r#"var b=[Row {item:Mark::Wide(31_u64)};COUNT];
    edit(inout a,inout b,i);
    (value(a[i]),value(b[i]))"#
    } else {
        r#"set(inout a,i,19_u64);
    let first=value(a[i]);
    let next=first+7_u64;
    set(inout a,i,next);
    (first,value(a[i]))"#
    };
    format!(
        r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
type Rows=[Row;{n}];
fn value(row:Row)->u64 {{ match row.item {{ Mark::Empty=>0_u64, Mark::Wide(v)=>v, }} }}
fn set(inout a:Rows,i:usize,v:u64) !{{panic}} {{ a[i]=Row {{item:Mark::Wide(v)}}; }}
fn edit(inout a:Rows,inout b:Rows,i:usize) !{{panic}} {{
    a[i]=b[i];
    b[i]=Row {{item:Mark::Empty}};
}}
fn main(i:usize)->(u64,u64) !{{panic}} {{
    var a=[Row {{item:Mark::Empty}};{n}];
    {}
}}"#,
        body.replace("COUNT", &n.to_string())
    )
}

#[test]
fn local_inout_snapshots_share_only_after_reload() {
    let dir = work_dir("local-inout");
    let source = dir.join("calls.anvl");
    let output = dir.join("calls.ll");
    let build = || {
        let mut cmd = cli("build", &source);
        cmd.args([
            "--native",
            "--emit-hosted-llvm",
            "x86_64-apple-darwin",
            "-o",
        ])
        .arg(&output);
        cmd
    };
    // The owner plus one 6 MiB snapshot fit. A second snapshot does not.
    fs::write(&source, local_inout_program(393216, false)).unwrap();
    let out = build().output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let ir = fs::read_to_string(&output).unwrap();
    assert_eq!(
        ir.lines()
            .filter(|s| s.contains("%local") && s.contains("alloca i8, i64 6291456,"))
            .count(),
        1
    );
    fs::remove_file(&output).unwrap();
    // Two 5 MiB owners and two concurrent snapshots must still exceed the cap.
    fs::write(&source, local_inout_program(327680, true)).unwrap();
    rejected(&mut build(), "native stack storage budget");
    assert!(!output.exists());
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

// The local inout prevents forwarding the read arguments to the callee.
// Their snapshots need to coexist only within one call.
fn capture_program(n: usize) -> String {
    format!(
        r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
struct Cost {{ value:u64, }}
type Rows=[Row;{n}];
fn sample(inout calls:u64, rows:Rows, costs:[Cost;4], i:usize)->u64 !{{panic}} {{
    calls=calls+1_u64;
    let x=match rows[i].item {{Mark::Empty=>0_u64,Mark::Wide(v)=>v,}};
    x*10_u64+costs[i].value
}}
fn main(i:usize)->(u64,u64,u64) !{{panic}} {{
    var rows=[Row {{item:Mark::Wide(7_u64)}};{n}];
    var costs=[Cost {{value:3_u64}};4];
    var calls=0_u64;
    let first=sample(inout calls,rows,costs,i);
    rows[0_usize]=Row {{item:Mark::Empty}};
    costs[0_usize]=Cost {{value:9_u64}};
    let last=sample(inout calls,rows,costs,i);
    (first,last,calls)
}}"#
    )
}

#[test]
fn captures_share_between_calls_but_never_within_one_call() {
    let dir = work_dir("capture-slots");
    let source = dir.join("calls.anvl");
    let output = dir.join("calls.ll");
    let build = |program: &str| {
        fs::write(&source, program).unwrap();
        let mut cmd = cli("build", &source);
        cmd.args([
            "--native",
            "--emit-hosted-llvm",
            "x86_64-apple-darwin",
            "-o",
        ])
        .arg(&output);
        cmd
    };
    // The owner and one snapshot occupy 12 MiB. Three buffers exceed 16 MiB.
    let program = capture_program(393216);
    let out = build(&program).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let ir = fs::read_to_string(&output).unwrap();
    for bytes in [6291456, 32] {
        let pattern = format!(" = alloca i8, i64 {bytes},");
        assert_eq!(
            ir.lines()
                .filter(|s| s.contains("%local") && s.contains(&pattern))
                .count(),
            1
        );
    }
    fs::remove_file(&output).unwrap();
    let simultaneous=program.replace("rows:Rows, costs:", "rows:Rows, other:Rows, costs:")
        .replace("calls,rows,costs,i","calls,rows,rows,costs,i")
        .replace("x*10_u64+costs[i].value","let y=match other[i].item {Mark::Empty=>0_u64,Mark::Wide(v)=>v,}; x*10_u64+costs[i].value+y");
    rejected(&mut build(&simultaneous), "native stack storage budget");
    assert!(!output.exists());
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[cfg(all(
    anvl_llvm_sdk,
    any(target_os = "linux", target_os = "windows"),
    target_arch = "x86_64"
))]
#[test]
fn captures_refresh_values_and_preserve_writeback_and_bounds() {
    let dir = work_dir("capture-values");
    let source = dir.join("calls.anvl");
    fs::write(&source, capture_program(4)).unwrap();
    for (index, code, answer, diagnostic) in [
        ("0", 0, "(73, 9, 2)\n", "native: matched\n"),
        ("3", 0, "(73, 73, 2)\n", "native: matched\n"),
        (
            "4",
            1,
            "",
            "native: matched\nanvl: program panicked: Bounds\n",
        ),
    ] {
        let out = cli("run", &source)
            .args(["--compare-native", "--llvm", "--", index])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(code), "{out:?}");
        assert_eq!(out.stdout, answer.as_bytes(), "{out:?}");
        assert_eq!(out.stderr, diagnostic.as_bytes(), "{out:?}");
    }
    // Two same-type captures must stay distinct, even when both change before a second call.
    let pair = r#"module main;
enum Mark { Empty, Wide(u64), }
struct Row { item:Mark, }
type Rows=[Row;4];
fn sample(inout calls:u64, a:Rows, b:Rows, i:usize)->u64 !{panic} {
    calls=calls+1_u64;
    let x=match a[i].item {Mark::Empty=>0_u64,Mark::Wide(v)=>v,};
    let y=match b[i].item {Mark::Empty=>0_u64,Mark::Wide(v)=>v,};
    x*10_u64+y
}
fn main(i:usize)->(u64,u64,u64) !{panic} {
    var a=[Row {item:Mark::Wide(7_u64)};4];
    var b=[Row {item:Mark::Wide(2_u64)};4];
    var calls=0_u64;
    let first=sample(inout calls,a,b,i);
    a[0_usize]=Row {item:Mark::Wide(3_u64)};
    b[0_usize]=Row {item:Mark::Wide(8_u64)};
    let last=sample(inout calls,a,b,i);
    (first,last,calls)
}"#;
    fs::write(&source, pair).unwrap();
    let out = cli("run", &source)
        .args(["--compare-native", "--llvm", "--", "0"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(out.stdout, b"(72, 38, 2)\n");
    assert_eq!(out.stderr, b"native: matched\n");
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn enum_capture_program(count: usize, pair: bool, update: &str) -> String {
    let (param, other, args, extra) = if pair {
        (
            ",b:Marks",
            format!("let b=[Mark::Wide(2_u64);{count}];"),
            ",b",
            "+value(b[i])",
        )
    } else {
        ("", String::new(), "", "")
    };
    format!(
        r#"module main;
enum Mark {{ Empty, Wide(u64), }}
struct Row {{ item:Mark, }}
type Marks=[Mark;{count}];
fn value(m:Mark)->u64 {{ match m {{Mark::Empty=>0_u64,Mark::Wide(v)=>v,}} }}
fn sample(inout total:u64,rows:[Row;4],a:Marks{param},i:usize) !{{panic}} {{
    total=total*100_u64+value(rows[0_usize].item)+value(a[i])*10_u64{extra};
}}
fn main(i:usize)->u64 !{{panic}} {{
    let rows=[Row {{item:Mark::Wide(3_u64)}};4];
    var a=[Mark::Wide(7_u64);{count}];
    {other}
    var total=0_u64;
    sample(inout total,rows,a{args},i);
    {update}
    sample(inout total,rows,a{args},i);
    total
}}"#
    )
}

#[test]
fn enum_capture_reuses_only_finished_reads() {
    let dir = work_dir("enum-capture");
    let source = dir.join("call.anvl");
    let output = dir.join("call.ll");
    let build = |pair| {
        fs::write(
            &source,
            enum_capture_program(if pair { 294912 } else { 393216 }, pair, ""),
        )
        .unwrap();
        let mut cmd = cli("build", &source);
        cmd.args([
            "--native",
            "--emit-hosted-llvm",
            "x86_64-apple-darwin",
            "-o",
        ])
        .arg(&output);
        cmd
    };
    // The owner and one read snapshot use 12 MiB. A third buffer cannot fit.
    let out = build(false).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let ir = fs::read_to_string(&output).unwrap();
    assert_eq!(
        ir.lines()
            .filter(|s| s.contains("%local") && s.contains(" = alloca i8, i64 6291456,"))
            .count(),
        1
    );
    fs::remove_file(&output).unwrap();
    // Two 4.5 MiB owners and two simultaneous captures need 18 MiB.
    rejected(&mut build(true), "native stack storage budget");
    assert!(!output.exists());
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[cfg(all(
    anvl_llvm_sdk,
    any(target_os = "linux", target_os = "windows"),
    target_arch = "x86_64"
))]
#[test]
fn enum_capture_refreshes_tags_without_clobbering_the_other_argument() {
    let dir = work_dir("enum-capture-values");
    let source = dir.join("call.anvl");
    for pair in [false, true] {
        fs::write(
            &source,
            enum_capture_program(4, pair, "a[0_usize]=Mark::Empty;"),
        )
        .unwrap();
        for (i, code, answer, message) in [
            (
                "0",
                0,
                if pair { "7505\n" } else { "7303\n" },
                "native: matched\n",
            ),
            (
                "3",
                0,
                if pair { "7575\n" } else { "7373\n" },
                "native: matched\n",
            ),
            (
                "4",
                1,
                "",
                "native: matched\nanvl: program panicked: Bounds\n",
            ),
        ] {
            let out = cli("run", &source)
                .args(["--compare-native", "--llvm", "--", i])
                .output()
                .unwrap();
            assert_eq!(out.status.code(), Some(code), "{out:?}");
            assert_eq!(out.stdout, answer.as_bytes(), "{out:?}");
            assert_eq!(out.stderr, message.as_bytes(), "{out:?}");
        }
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn plain_reload_program(rows: usize, scratch: usize, saved: bool, again: &str) -> String {
    let (save, observe) = if saved {
        ("let old=a;", "old")
    } else {
        ("", "a")
    };
    format!(
        r#"module main;
struct Row {{ value:u64, }}
type Rows=[Row;{rows}];
fn change(i:usize,inout a:Rows,inout b:[Row;4]) !{{panic}} {{
    let first=a[i].value;
    a[i]=Row {{value:b[i].value+1_u64}};
    b[i]=Row {{value:first+2_u64}};
}}
fn twice(i:usize,inout a:Rows,inout b:[Row;4])->u64 !{{panic}} {{
    let scratch=[3_u8;{scratch}];
    {save}
    change(i,inout a,inout b);
    let mid=a[i].value;
    {again}
    mid*100_u64+{observe}[i].value+u64(scratch[i])
}}
fn main(i:usize)->(u64,u64,u64) !{{panic}} {{
    var a=[Row {{value:7_u64}};{rows}];
    var b=[Row {{value:19_u64}};4];
    let answer=twice(i,inout a,inout b);
    (answer,a[i].value,b[i].value)
}}"#
    )
}

#[test]
fn plain_reload_reuses_private_buffers_only_after_the_last_read() {
    let dir = work_dir("plain-reload");
    let source = dir.join("reload.anvl");
    let output = dir.join("reload.ll");
    let build = |saved| {
        fs::write(
            &source,
            plain_reload_program(786432, 5242880, saved, "change(i,inout a,inout b);"),
        )
        .unwrap();
        let mut cmd = cli("build", &source);
        cmd.args([
            "--native",
            "--emit-hosted-llvm",
            "x86_64-apple-darwin",
            "-o",
        ])
        .arg(&output);
        cmd
    };
    // One 6 MiB table plus 5 MiB scratch fits. A second live table does not.
    let out = build(false).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let ir = fs::read_to_string(&output).unwrap();
    let twice = ir
        .split("define internal ")
        .filter_map(|s| s.split_once("\n}").map(|(body, _)| body))
        .find(|body| body.contains("alloca i8, i64 5242880,"))
        .expect("twice frame");
    for size in [6291456, 32] {
        assert_eq!(twice.matches(&format!("alloca i8, i64 {size},")).count(), 1);
    }
    fs::remove_file(&output).unwrap();
    rejected(&mut build(true), "native stack storage budget");
    assert!(!output.exists());
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[cfg(all(
    anvl_llvm_sdk,
    any(target_os = "linux", target_os = "windows"),
    target_arch = "x86_64"
))]
#[test]
fn plain_reload_keeps_snapshots_and_distinct_inouts_across_backedges() {
    let dir = work_dir("plain-reload-values");
    let source = dir.join("reload.anvl");
    // Same-type parameters: (7,19) -> (20,9) -> (10,22) -> (23,12).
    // With a saved input the answer must use the original 7 throughout.
    let again = "var j=0_usize; while j<i { change(i,inout a,inout b); j=j+1_usize; };";
    for saved in [false, true] {
        fs::write(&source, plain_reload_program(4, 4, saved, again)).unwrap();
        for (index, code, value, diagnostic) in [
            (
                "0",
                0,
                if saved {
                    "(2010, 20, 9)\n"
                } else {
                    "(2023, 20, 9)\n"
                },
                "native: matched\n",
            ),
            (
                "2",
                0,
                if saved {
                    "(2010, 23, 12)\n"
                } else {
                    "(2026, 23, 12)\n"
                },
                "native: matched\n",
            ),
            (
                "4",
                1,
                "",
                "native: matched\nanvl: program panicked: Bounds\n",
            ),
        ] {
            let out = cli("run", &source)
                .args(["--compare-native", "--llvm", "--", index])
                .output()
                .unwrap();
            assert_eq!(out.status.code(), Some(code), "{out:?}");
            assert_eq!(out.stdout, value.as_bytes(), "{out:?}");
            assert_eq!(out.stderr, diagnostic.as_bytes(), "{out:?}");
        }
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

fn edge_snapshots(count: usize) -> String {
    format!(
        r#"module main;
enum Mark {{ Empty, Wide(u64), }}
fn pick(flag:bool)->[[Mark;1];{count}] {{
    if flag {{ [[Mark::Wide(4294967303_u64);1];{count}] }} else {{ [[Mark::Empty;1];{count}] }}
}}
fn main(flag:bool,i:usize)->u64 !{{panic}} {{
    match pick(flag)[i][0_usize] {{ Mark::Empty=>0_u64, Mark::Wide(n)=>n, }}
}}"#
    )
}

const EDGE_SWAP: &str = r#"module main;
enum Mark { Empty, Wide(u64), }
fn value(m:Mark)->u64 { match m { Mark::Empty=>0_u64, Mark::Wide(n)=>n, } }
fn main(n:usize,i:usize)->(u64,u64) !{panic} {
    var a=[[Mark::Wide(19_u64);1];4];
    var b=[[Mark::Empty;1];4];
    var j=0_usize;
    while j<n {
        let saved=a;
        a=b;
        b=saved;
        j=j+1_usize;
    };
    (value(a[i][0_usize]),value(b[i][0_usize]))
}"#;

#[test]
fn edge_snapshots_share_across_predecessors_but_never_within_a_swap() {
    let dir = work_dir("edge-pressure");
    let source = dir.join("edges.anvl");
    let output = dir.join("edges.ll");
    let build = |program: &str| {
        fs::write(&source, program).unwrap();
        let mut cmd = cli("build", &source);
        cmd.args([
            "--native",
            "--emit-hosted-llvm",
            "x86_64-apple-darwin",
            "-o",
        ])
        .arg(&output);
        cmd
    };
    // The outer array has nested array elements, outside row/enum coalescing.
    // Each Mark has a padded tag and a u64 payload. In pick, two repeats
    // and their join plus one edge snapshot take 14 MiB. Five take 17.5.
    for (program, bytes, simultaneous) in [
        (edge_snapshots(229376), 3670016, 1),
        (EDGE_SWAP.to_owned(), 64, 2),
    ] {
        let out = build(&program).output().unwrap();
        assert!(out.status.success(), "{out:?}");
        let ir = fs::read_to_string(&output).unwrap();
        let slot = format!(" = alloca i8, i64 {bytes},");
        assert_eq!(
            ir.lines()
                .filter(|line| line.starts_with("  %v") && line.contains(&slot))
                .count(),
            simultaneous
        );
        fs::remove_file(&output).unwrap();
    }
    // Four 4 MiB buffers leave no room for even the flag or the tags.
    rejected(
        &mut build(&edge_snapshots(262144)),
        "native stack storage budget",
    );
    assert!(!output.exists());
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[cfg(all(
    anvl_llvm_sdk,
    any(target_os = "linux", target_os = "windows"),
    target_arch = "x86_64"
))]
#[test]
fn edge_snapshots_keep_active_payloads_and_parallel_backedges() {
    let dir = work_dir("edge-values");
    let source = dir.join("edges.anvl");
    for (program, cases) in [
        (
            edge_snapshots(4),
            [
                ("true", "3", "4294967303\n"),
                ("false", "0", "0\n"),
                ("true", "4", ""),
            ],
        ),
        (
            EDGE_SWAP.to_owned(),
            [
                ("1", "3", "(0, 19)\n"),
                ("2", "0", "(19, 0)\n"),
                ("3", "4", ""),
            ],
        ),
    ] {
        fs::write(&source, program).unwrap();
        for (arg, index, answer) in cases {
            let out = cli("run", &source)
                .args(["--compare-native", "--llvm", "--", arg, index])
                .output()
                .unwrap();
            let (status, message) = if answer.is_empty() {
                (1, "native: matched\nanvl: program panicked: Bounds\n")
            } else {
                (0, "native: matched\n")
            };
            assert_eq!(out.status.code(), Some(status), "{out:?}");
            assert_eq!(out.stdout, answer.as_bytes(), "{out:?}");
            assert_eq!(out.stderr, message.as_bytes(), "{out:?}");
        }
    }
    fs::remove_file(source).unwrap();
    fs::remove_dir(dir).unwrap();
}
