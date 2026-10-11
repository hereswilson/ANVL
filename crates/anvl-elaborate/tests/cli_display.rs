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
