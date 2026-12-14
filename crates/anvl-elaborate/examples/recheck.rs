//! Compile and admit successive snapshots in one process. No ANVL code executes.
use anvl_elaborate::{CompilationLimits, ResidentCompiler, compile_source_with_compilation_limits};
use anvl_runtime::TargetPointerWidth;
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use std::{fs::File, io::Read, path::Path, process::ExitCode, time::Instant};

fn recheck(path: &Path, compiler: &mut Option<ResidentCompiler>) -> Result<(), String> {
    let limits = CompilationLimits::ordinary_programs();
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|file| {
            file.take(limits.max_source_bytes as u64 + 1)
                .read_to_end(&mut bytes)
        })
        .map_err(|err| err.to_string())?;
    let start = Instant::now();
    let target = TargetPointerWidth::W64;
    let mut compiled = if let Some(c) = compiler {
        let mut diagnostic = None;
        c.compile(&bytes, target, limits, &mut diagnostic)
            .map_err(|err| match diagnostic {
                Some(d) => format!("{} at byte {}: {}", d.code, d.offset, d.message),
                None => err,
            })?
    } else {
        compile_source_with_compilation_limits(&bytes, target, limits)?
    };
    let mut budget =
        AdmissionBudget::new(AdmissionLimits::new(100_000_000, 10_000_000, 256).unwrap());
    compiled.program = compiled
        .program
        .admit(&mut budget)
        .map_err(|err| format!("{err:?}"))?;
    let elapsed = start.elapsed().as_micros();
    print!("{} elapsed_us={elapsed}", path.display());
    if let Some(c) = compiler {
        let stats = c.stats();
        print!(
            " checked={} reused={} compared={} invalidated_unchanged={}",
            stats.checked, stats.reused, stats.compared, stats.invalidated_unchanged
        );
        let ssa = c.ssa_stats();
        print!(
            " ssa_verified={} ssa_reused={} ssa_compared={} ssa_context_dependent={} ssa_invalidated_unchanged={}",
            ssa.verified,
            ssa.reused,
            ssa.compared,
            ssa.context_dependent,
            ssa.invalidated_unchanged
        );
    }
    println!();
    Ok(())
}

fn main() -> ExitCode {
    let mut paths = std::env::args_os().skip(1).peekable();
    let compiler_mode = paths.next_if(|arg| arg == "--fresh" || arg == "--verify");
    let mut compiler = match compiler_mode.as_deref().and_then(|s| s.to_str()) {
        Some("--fresh") => None,
        mode => Some(ResidentCompiler::new(mode == Some("--verify"))),
    };
    if paths.peek().is_none() {
        eprintln!("usage: recheck [--verify|--fresh] SOURCE.anvl [NEXT.anvl ...]");
        return ExitCode::FAILURE;
    }
    let mut status = ExitCode::SUCCESS;
    for name in paths {
        let path = Path::new(&name);
        if let Err(err) = recheck(path, &mut compiler) {
            eprintln!("{}: {err}", path.display());
            status = ExitCode::FAILURE;
        }
    }
    status
}
