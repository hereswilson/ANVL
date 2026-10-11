use anvl_elaborate::{Compilation, compile_source_with_admission};
use anvl_runtime::{Interpreter, MachineInput, MachineLimits, TargetPointerWidth};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_ssa::SsaInterpreter;
use anvl_wasm::{EXPORT, emit};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

fn linux_path(path: &Path) -> String {
    let text = path.to_str().unwrap().replace('\\', "/");
    assert!(
        text.starts_with("C:/"),
        "WSL experiment paths must be on C:"
    );
    format!("/mnt/c/{}", &text[3..])
}

fn admitted_source(source: &str) -> (Compilation, MachineInput) {
    let mut budget = AdmissionBudget::new(AdmissionLimits::new(100_000, 10_000, 128).unwrap());
    let compiled =
        compile_source_with_admission(source.as_bytes(), TargetPointerWidth::W32, &mut budget)
            .unwrap();
    let input = MachineInput::from_typed(
        vec![],
        [],
        [],
        MachineLimits::generous(),
        compiled.program.nominal_context().unwrap(),
        compiled.program.entry(),
        TargetPointerWidth::W32,
        &mut budget,
    )
    .unwrap();
    (compiled, input)
}

fn execute(module: &Path) -> i64 {
    let runtime = PathBuf::from(
        env::var_os("ANVL_WASM_RUNTIME").expect("focused gate must set pinned runtime"),
    );
    let mut command = if env::var_os("ANVL_WASM_WSL").is_some() {
        let mut command = Command::new(r"C:\Windows\System32\wsl.exe");
        command.args(["-d", "Ubuntu", "--exec", &linux_path(&runtime)]);
        command
    } else {
        Command::new(runtime)
    };
    let path = if env::var_os("ANVL_WASM_WSL").is_some() {
        linux_path(module)
    } else {
        module.to_str().unwrap().to_owned()
    };
    let mut child = command
        .args([
            "run",
            "-W",
            "fuel=1000000,timeout=1s",
            "--invoke",
            EXPORT,
            &path,
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let started = Instant::now();
    while child.try_wait().unwrap().is_none() {
        if started.elapsed() > Duration::from_secs(15) {
            let _ = child.kill();
            let _ = child.wait();
            panic!("runtime process exceeded experiment deadline");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "engine failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .unwrap()
        .trim()
        .parse()
        .expect("runtime must return exactly one i64")
}

#[test]
#[ignore = "run by experiments/wasm-emitter-001/check.ps1 with hash-pinned runtime"]
fn full_observations_match_in_a_real_engine() {
    let mut expressions = [
        "0_u8",
        "255_u8",
        "true",
        "false",
        "40_u8 + 2_u8",
        "255_u8 + 1_u8",
        "0_u8 - 1_u8",
        "255_u8 - 255_u8",
        "15_u8 * 17_u8",
        "16_u8 * 16_u8",
        "0_u8 * 255_u8",
        "255_u8 / 1_u8",
        "1_u8 / 0_u8",
        "255_u8 % 2_u8",
        "1_u8 % 0_u8",
        "(255_u8 + 1_u8) / 0_u8",
        "(1_u8 / 0_u8) + (255_u8 + 1_u8)",
        "if true { 42_u8 } else { 1_u8 / 0_u8 }",
        "if false { 1_u8 / 0_u8 } else { 42_u8 }",
        "if true { if false { 3_u8 } else { 42_u8 } } else { 4_u8 }",
        "let x = 3_u8; let y = x + 2_u8; y * 4_u8",
        "let x = if false { 1_u8 } else { 40_u8 }; x + 2_u8",
    ]
    .map(str::to_owned)
    .to_vec();
    let mut seed = 0x0042_0039_u32;
    for operator in ["+", "-", "*", "/", "%"] {
        for _ in 0..16 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let a = seed >> 24;
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let b = seed >> 24;
            expressions.push(format!("{a}_u8 {operator} {b}_u8"));
        }
    }
    let directory = env::temp_dir().join(format!("anvl-m2-engine-{}", std::process::id()));
    fs::create_dir(&directory).unwrap();
    let module = directory.join("case.wasm");
    for expression in &expressions {
        let ty = if expression == "true" || expression == "false" {
            "bool"
        } else {
            "u8"
        };
        let source = format!("module main; fn main() -> {ty} !{{panic}} {{ {expression} }}");
        let (compiled, input) = admitted_source(&source);
        let artifact = emit(&compiled.program).unwrap();
        assert_eq!(artifact.bytes(), emit(&compiled.program).unwrap().bytes());
        fs::write(&module, artifact.bytes()).unwrap();
        let reference = Interpreter::new_with_admitted_input(&compiled.graph, input.clone())
            .unwrap()
            .run()
            .semantic_observation();
        assert_eq!(
            reference,
            SsaInterpreter::new_with_admitted_input(&compiled.program, input)
                .unwrap()
                .run(),
            "{expression}"
        );
        assert_eq!(
            reference,
            artifact.decode(execute(&module)).unwrap(),
            "{expression}"
        );
        // Formatting and local alpha-renaming should leave semantic output and Wasm unchanged.
        let alternate = source.replace(" x", " renamed").replace(";", ";\n  ");
        let (recompiled, input) = admitted_source(&alternate);
        let other = emit(&recompiled.program).unwrap();
        assert_eq!(
            artifact.bytes(),
            other.bytes(),
            "metamorphic emission: {expression}"
        );
        assert_eq!(
            reference,
            Interpreter::new_with_admitted_input(&recompiled.graph, input)
                .unwrap()
                .run()
                .semantic_observation(),
            "metamorphic semantics: {expression}"
        );
    }
    fs::remove_file(module).unwrap();
    fs::remove_dir(directory).unwrap();
    println!(
        "{} source cases: reference = SSA = Wasm; deterministic + metamorphic replay",
        expressions.len()
    );
}
