//! `anvl run --native --self-hosted`. The compiler written in ANVL builds the program, and the
//! result has to be the one that was worked out by hand here. Making that compiler takes a while,
//! so there are only a few programs, each with several things to go wrong. run.py does the same
//! for all examples.
use std::{fs, path::PathBuf, process::Command};

const BUILT: &str = "self-hosted: built by the compiler written in ANVL";

/// A folder with these files, which goes away afterwards.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str, files: &[(&str, &str)]) -> Self {
        let folder = std::env::temp_dir().join(format!("anvl-own-{}-{name}", std::process::id()));
        fs::create_dir(&folder).unwrap();
        for (name, text) in files {
            fs::write(folder.join(name), text).unwrap();
        }
        Self(folder)
    }

    /// The exit code, the output, and the lines about the program on stderr.
    fn anvl(&self, arguments: &[&str]) -> (Option<i32>, String, Vec<String>) {
        let output = Command::new(env!("CARGO_BIN_EXE_anvl"))
            .args(arguments)
            .current_dir(&self.0)
            .output()
            .unwrap();
        let said = String::from_utf8(output.stderr).unwrap();
        let said = said
            .lines()
            .filter(|line| !line.starts_with("generic copies: "));
        (
            output.status.code(),
            String::from_utf8(output.stdout).unwrap(),
            said.map(String::from).collect(),
        )
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const NATIVE: [&str; 2] = ["--native", "--self-hosted"];

/// Two files, arguments, text and a value with parts. 3 * 4 = 12 and 12 + 30 = 42.
#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host"
)]
fn a_program_of_two_files_gives_its_result() {
    let main = "use shapes::{Shape, area};

fn describe(shape: Shape, more: u32) -> (text, u32) !{alloc, panic} {
    let name = match shape { Shape::Square(_) => \"square\", Shape::Box { .. } => \"box\", };
    (text::concat(\"a \", name), area(shape) + more)
}

fn main(wide: u32, high: u32) -> (text, u32) !{alloc, panic} {
    describe(Shape::Box { wide: wide, high: high }, 30)
}
";
    let shapes = "pub enum Shape { Square(u32), Box { wide: u32, high: u32, }, }

pub fn area(shape: Shape) -> u32 !{panic} {
    match shape { Shape::Square(side) => side * side, Shape::Box { wide, high } => wide * high, }
}
";
    let folder = Folder::new("files", &[("main.anvl", main), ("shapes.anvl", shapes)]);
    let run = ["run", "main.anvl", "--module", "shapes=shapes.anvl"];
    let run = [&run[..], &NATIVE, &["--", "3", "4"]].concat();
    let answer = "(\"a box\", 42)\n".to_string();
    assert_eq!(folder.anvl(&run), (Some(0), answer, vec![BUILT.into()]));
}

/// A generic function fails, on the other backend and with an input file. The index is 3.
#[test]
#[cfg_attr(
    not(all(anvl_native_sdk, anvl_llvm_sdk)),
    ignore = "the pinned native SDK is not usable on this host"
)]
fn a_failure_has_the_same_reason_and_name() {
    let main = "fn pick<T>(take first: T, take second: T, at: usize) -> T !{panic} {
    let second_one = [false, true, false];
    if second_one[at] { take second } else { take first }
}

fn main(source: text) -> text !{alloc, panic} {
    pick(\"few\", \"many\", text::byte_len(source))
}
";
    let files = [("main.anvl", main), ("one", "a"), ("three", "abc")];
    let folder = Folder::new("failure", &files);
    let run = |input| {
        let run = ["run", "main.anvl", "--llvm", "--native-opt", "none"];
        folder.anvl(&[&run[..], &NATIVE, &["--input", input]].concat())
    };
    let (few, many) = std::thread::scope(|scope| {
        let few = scope.spawn(|| run("three"));
        (few.join().unwrap(), run("one"))
    });
    let failed = "anvl: program panicked: Bounds in pick<text>";
    let said = vec![BUILT.to_string(), failed.into()];
    assert_eq!(few, (Some(1), String::new(), said));
    assert_eq!(many, (Some(0), "many\n".into(), vec![BUILT.into()]));
}

/// One input of that compiler has room for 65,536 bytes. The Rust compiler takes larger files.
#[test]
#[cfg_attr(
    not(anvl_native_sdk),
    ignore = "the pinned native SDK is not usable on this host"
)]
fn the_rust_compiler_builds_what_the_other_one_cannot() {
    let main = format!(
        "{}fn main() -> u8 !{{}} {{ 7 }}\n",
        "// a line\n".repeat(7_000)
    );
    let folder = Folder::new("large", &[("main.anvl", main.as_str())]);
    let run = folder.anvl(&[&["run", "main.anvl"][..], &NATIVE].concat());
    let note = "self-hosted: the compiler written in ANVL cannot build this program yet: it stopped (a file and what it uses have more than 65,536 bytes). The Rust compiler builds it.";
    assert_eq!(run, (Some(0), "7\n".into(), vec![note.into()]));
}

/// The Rust compiler speaks first, so nothing about a wrong program or call changes.
#[test]
fn a_wrong_program_or_call_gets_the_usual_message() {
    let files = [
        ("wrong.anvl", "fn main() -> u8 !{} { true }\n"),
        ("right.anvl", "fn main(n: u8) -> u8 !{} { n }\n"),
    ];
    let folder = Folder::new("wrong", &files);
    for arguments in [
        &["wrong.anvl"][..],
        &["right.anvl", "--", "300"],
        &["right.anvl"],
    ] {
        let (file, rest) = arguments.split_first().unwrap();
        let plain = folder.anvl(&[&["run", file, "--native"], rest].concat());
        let own = folder.anvl(&[&["run", file][..], &NATIVE, rest].concat());
        assert_eq!(plain.0, Some(1));
        assert_eq!(plain, own, "{arguments:?}");
    }
    for arguments in [
        &["check", "right.anvl", "--self-hosted"][..],
        &["run", "right.anvl", "--self-hosted", "--", "3"],
        &[
            "run",
            "right.anvl",
            "--compare-native",
            "--self-hosted",
            "--",
            "3",
        ],
        &[
            "run",
            "right.anvl",
            "--native",
            "--compare-lowered",
            "--self-hosted",
            "--",
            "3",
        ],
    ] {
        let (code, output, said) = folder.anvl(arguments);
        assert_eq!((code, output.as_str()), (Some(1), ""), "{arguments:?}");
        let rule = "anvl: --self-hosted requires run --native, without a comparison";
        assert_eq!(said, [rule], "{arguments:?}");
    }
}
