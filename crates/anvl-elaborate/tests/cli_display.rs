use std::{path::PathBuf, process::Command};

#[test]
fn cli_renders_owner_approved_provisional_aggregate_results() {
    for (file, expected) in [
        ("48_record_result.anvl", "Point { x: 1, y: 2 }\n"),
        ("49_array_result.anvl", "[1, 2]\n"),
        (
            "50_record_in_array.anvl",
            "[Point { x: 1, y: 2 }, Point { x: 3, y: 4 }]\n",
        ),
        ("52_empty_array_result.anvl", "[]\n"),
        ("53_negative_array_result.anvl", "[-3, -7]\n"),
    ] {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../examples/basics")
            .join(file);
        let output = Command::new(env!("CARGO_BIN_EXE_anvl"))
            .arg("run")
            .arg(path)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{file}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(output.stdout, expected.as_bytes(), "{file}");
    }
}

#[test]
fn record_display_preserves_original_identifier_spelling() {
    use std::io::Write;
    let path =
        std::env::temp_dir().join(format!("anvl-display-spelling-{}.anvl", std::process::id()));
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .unwrap();
    file.write_all("module main; struct Cafe\u{301} { e\u{301}: u32, } fn main() -> Cafe\u{301} !{} { Cafe\u{301} { e\u{301}: 1_u32, } }".as_bytes()).unwrap();
    drop(file);
    let output = Command::new(env!("CARGO_BIN_EXE_anvl"))
        .arg("run")
        .arg(&path)
        .output()
        .unwrap();
    std::fs::remove_file(path).unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, "Cafe\u{301} { e\u{301}: 1 }\n".as_bytes());
}

#[test]
fn cli_renders_enum_and_prelude_results_in_the_approved_format() {
    use std::io::Write;
    for (index, source, expected) in [
        (
            0,
            "module main; enum Shape { Circle(u32), Square(u32), } fn main() -> Shape !{} { Shape::Square(4_u32) }",
            "Shape::Square(4)\n",
        ),
        (
            1,
            "module main; fn main() -> Option<u32> !{} { Option::Some(3_u32) }",
            "Option::Some(3)\n",
        ),
        (
            2,
            "module main; fn main() -> Option<u32> !{} { Option::None }",
            "Option::None\n",
        ),
        (
            3,
            "module main; fn main() -> Result<u32,bool> !{} { Result::Err(false) }",
            "Result::Err(false)\n",
        ),
        (
            4,
            "module main; enum E { V((bool,bool)), } fn main() -> E !{} { E::V((true,false)) }",
            "E::V((true, false))\n",
        ),
        (
            5,
            "module main; enum E { Empty(), } fn main() -> E !{} { E::Empty() }",
            "E::Empty()\n",
        ),
    ] {
        let path = std::env::temp_dir().join(format!(
            "anvl-variant-display-{index}-{}.anvl",
            std::process::id()
        ));
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .unwrap();
        file.write_all(source.as_bytes()).unwrap();
        drop(file);
        let output = Command::new(env!("CARGO_BIN_EXE_anvl"))
            .arg("run")
            .arg(&path)
            .output()
            .unwrap();
        std::fs::remove_file(path).unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(output.stdout, expected.as_bytes());
    }
}
