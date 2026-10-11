use std::process::Command;

#[test]
fn cli_default_compilation_accepts_a_thousand_functions_and_ten_thousand_lines() {
    use std::io::Write;
    let mut source = String::from("module main;\n");
    for index in 0..1000 {
        source.push_str(&format!(
            "fn f_{index}() -> u32 !{{}} {{\n {index}_u32\n}}\n"
        ));
        source.push_str("\n\n\n\n\n\n\n");
    }
    source.push_str("fn main() -> u32 !{panic} {\n var total = 0_u32;\n");
    for index in 0..1000 {
        source.push_str(&format!(" total = total + f_{index}();\n"));
    }
    source.push_str(" total\n}\n");
    assert!(source.lines().count() > 10_000);
    assert!(source.len() > 65_536);
    let path = std::env::temp_dir().join(format!("anvl-cli-thousand-{}.anvl", std::process::id()));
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
    std::fs::remove_file(&path).unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    // Independently, 0 + ... + 999 = 999 * 1000 / 2.
    assert_eq!(output.stdout, b"499500\n");
}
