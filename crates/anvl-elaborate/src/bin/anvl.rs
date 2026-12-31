#![forbid(unsafe_code)]

#[global_allocator]
static ALLOCATOR: anvl_alloc_config::Capped<mimalloc::MiMalloc> =
    anvl_alloc_config::Capped(mimalloc::MiMalloc);

#[path = "anvl/build.rs"]
mod build;
#[path = "anvl/display.rs"]
mod display;
#[path = "anvl/impact.rs"]
mod impact;
#[path = "anvl/runtime.rs"]
mod runtime;
#[path = "anvl/self_hosted.rs"]
mod self_hosted;
#[path = "anvl/serve.rs"]
mod serve;

#[path = "anvl/session.rs"]
mod session;
#[path = "anvl/testing.rs"]
mod testing;

use std::{env, fs, path::Path, process::ExitCode};

use anvl_elaborate::{
    CompilationLimits, MAX_PROGRAM_FILES, ModuleSource,
    compile_modules_for_process_exit_with_workers, library,
};
use anvl_native::shared;
use anvl_runtime::{
    Interpreter, MachineInput, MachineLimits, ParameterMode, ReferenceCostPolicy,
    TargetPointerWidth, ValidatedValue,
};
use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimit, AdmissionLimits};
use anvl_ssa::{SsaInterpreter, SsaType};
use anvl_type::{CanonicalType, PrimitiveType};
use runtime::{parse_argument, read_input, render_outcome};
use std::io::Read;

const DEFAULT_ADMISSION: [usize; 3] = [100_000_000, 10_000_000, 256];

fn main() -> ExitCode {
    runtime::finish(run())
}

/// A file named by `--module NAME=FILE`. Nothing else is read or searched for.
struct ModuleFile {
    name: String,
    path: std::path::PathBuf,
}

fn module_option(
    value: Option<std::ffi::OsString>,
    listed: &[ModuleFile],
) -> Result<ModuleFile, String> {
    const FORM: &str = "--module requires NAME=FILE, for example --module tokens=tokens.anvl";
    let value = value
        .and_then(|value| value.into_string().ok())
        .ok_or(FORM)?;
    let (name, path) = value
        .split_once('=')
        .filter(|(_, path)| !path.is_empty())
        .ok_or(FORM)?;
    if !anvl_resolve::valid_module_path(name) {
        return Err(format!(
            "invalid module name `{name}`. Use lowercase names such as tokens or syntax::tokens"
        ));
    }
    if name == "main" {
        return Err("`main` names the program file and cannot be a listed module".into());
    }
    if listed.iter().any(|module| module.name == name) {
        return Err(format!("module `{name}` is listed twice"));
    }
    if listed.len() + 1 == MAX_PROGRAM_FILES {
        return Err(format!(
            "a program can have at most {MAX_PROGRAM_FILES} files"
        ));
    }
    Ok(ModuleFile {
        name: name.into(),
        path: path.into(),
    })
}

enum BuildMode {
    Development,
    NativeRelease,
    IsolatedRelease,
}

fn native_release_target() -> Result<shared::Target, String> {
    let triple = if cfg!(all(
        target_arch = "x86_64",
        target_os = "windows",
        target_env = "msvc"
    )) {
        "x86_64-pc-windows-msvc"
    } else if cfg!(all(
        target_arch = "x86_64",
        target_os = "linux",
        target_env = "gnu",
        target_pointer_width = "64"
    )) {
        "x86_64-unknown-linux-gnu"
    } else {
        return Err("native-release requires x86-64 Windows MSVC or x86-64 Linux GNU".into());
    };
    shared::llvm::target(triple).map_err(|e| format!("native-release target failed: {e:?}"))
}

fn native_release_unsupported(reason: &str) -> String {
    format!(
        "native-release requires a freestanding scalar program: {reason}. Try --mode isolated-release."
    )
}

fn run() -> Result<(), String> {
    let compilation_started = std::time::Instant::now();
    let arguments = env::args_os().skip(1).collect::<Vec<_>>();
    let mut embedded = build::embedded()?;
    if embedded.is_none()
        && let Some(result) = session::dispatch(&arguments)
    {
        return result;
    }
    // Resident processes keep the allocator's normal purging policy.
    anvl_alloc_config::configure_one_shot_cli();
    let mut arguments = arguments.into_iter();
    let (command, path) = if embedded.is_some() {
        (String::from("run"), std::ffi::OsString::from("<embedded>"))
    } else {
        let command = arguments
            .next()
            .and_then(|value| value.into_string().ok())
            .ok_or_else(usage)?;
        if matches!(command.as_str(), "test" | "verify") {
            return testing::run(&command, arguments);
        }
        (command, arguments.next().ok_or_else(usage)?)
    };
    let candidate = if command == "impact" {
        Some(arguments.next().ok_or_else(usage)?)
    } else {
        None
    };
    let mut cases: Vec<Vec<String>> = Vec::new();
    let mut output = None;
    let mut build_mode = None;
    let mut worker_options = 0usize;
    let mut release = false;
    let mut minimal = false;
    let mut single_process = false;
    let mut object_target = None;
    let mut hosted_ir = false;
    let mut explicit_optimization = false;
    let mut input_path = None;
    let mut explicit_value_bytes = false;
    let mut restricted_limit = None;
    let mut listen = None;
    let mut unwrap = false;
    let mut with_std = false;
    let mut module_files = Vec::new();
    let serving = command == "serve";
    let mut limits = DEFAULT_ADMISSION;
    let mut machine_limits = if serving {
        MachineLimits::generous()
    } else {
        runtime::limits()
    };
    let mut workers = std::thread::available_parallelism().unwrap_or(std::num::NonZeroUsize::MIN);
    if serving {
        workers = workers.min(std::num::NonZeroUsize::new(4).unwrap());
    }
    let mut values = Vec::new();
    let mut compare_ssa = false;
    let mut compare_lowered = false;
    let mut native = embedded.is_some();
    let mut compare_native = false;
    let mut llvm = false;
    let mut self_hosted = false;
    let mut native_optimization = shared::native::Optimization::Speed;
    let mut positional = false;
    while let Some(argument) = arguments.next() {
        let text = argument.to_str().ok_or_else(usage)?;
        if !positional && text == "--module" && embedded.is_none() {
            if !matches!(command.as_str(), "check" | "run") {
                return Err("--module is available on check and run".into());
            }
            module_files.push(module_option(arguments.next(), &module_files)?);
            continue;
        }
        if candidate.is_some() {
            if !positional && text == "--case" {
                if cases.len() == 16 {
                    return Err("impact accepts at most 16 cases".into());
                }
                cases.push(Vec::new());
                continue;
            }
            if let Some(case) = cases.last_mut() {
                if !positional && text == "--" {
                    positional = true;
                } else if case.len() == 128 || (!positional && text.starts_with("--")) {
                    return Err(usage());
                } else {
                    case.push(argument.into_string().map_err(|_| usage())?);
                }
                continue;
            }
            if !text.starts_with("--")
                || matches!(
                    text,
                    "--" | "--std"
                        | "--native"
                        | "--llvm"
                        | "--native-opt"
                        | "--compare-native"
                        | "--compare-lowered"
                )
            {
                return Err(usage());
            }
        }
        if command == "build"
            && !matches!(
                text,
                "-o" | "--mode"
                    | "--native"
                    | "--llvm"
                    | "--release"
                    | "--minimal"
                    | "--single-process"
                    | "--workers"
                    | "--native-opt"
                    | "--std"
                    | "--emit-object"
                    | "--emit-llvm"
                    | "--emit-hosted-llvm"
            )
        {
            return Err(usage());
        }
        if positional || (!text.starts_with("--") && !(command == "build" && text == "-o")) {
            if values.len() == 128 {
                return Err(usage());
            }
            values.push(argument.into_string().map_err(|_| usage())?);
        } else if text == "--" {
            positional = true;
        } else if embedded.is_some() && !matches!(text, "--input" | "--unwrap") {
            return Err(
                "standalone options are --input, --unwrap and -- before literal arguments".into(),
            );
        } else if text == "--std" && !with_std {
            with_std = true;
        } else if command == "build" && text == "-o" && output.is_none() {
            output = Some(arguments.next().ok_or_else(usage)?);
        } else if text == "--mode" {
            if command != "build" || build_mode.is_some() {
                return Err("--mode is available only once on build".into());
            }
            build_mode = Some(match arguments.next().as_deref().and_then(|s| s.to_str()) {
                Some("development") => BuildMode::Development,
                Some("native-release") => BuildMode::NativeRelease,
                Some("isolated-release") => BuildMode::IsolatedRelease,
                _ => {
                    return Err(
                        "--mode requires development, native-release or isolated-release".into(),
                    );
                }
            });
        } else if text == "--release" {
            if command != "build" || release {
                return Err(usage());
            }
            release = true;
        } else if text == "--minimal" {
            if command != "build" || minimal {
                return Err(usage());
            }
            minimal = true;
        } else if text == "--single-process" {
            if command != "build" || single_process {
                return Err(usage());
            }
            single_process = true;
        } else if command == "build" && text == "--emit-object" && object_target.is_none() {
            let triple = arguments.next().ok_or_else(usage)?;
            object_target = Some(build::object_target(&triple));
        } else if command == "build" && text == "--emit-llvm" && object_target.is_none() {
            let triple = arguments.next().ok_or_else(usage)?;
            object_target = Some(
                shared::llvm::target(triple.to_str().ok_or_else(usage)?)
                    .map_err(|_| "unsupported LLVM target triple".to_owned()),
            );
        } else if command == "build" && text == "--emit-hosted-llvm" && object_target.is_none() {
            let triple = arguments.next().ok_or_else(usage)?;
            hosted_ir = true;
            object_target = Some(match triple.to_str().ok_or_else(usage)? {
                "aarch64-unknown-linux-gnu" => build::object_target(&triple),
                "aarch64-apple-darwin" => Ok(shared::Target::DarwinArm64),
                "x86_64-apple-darwin" => Ok(shared::Target::DarwinX64V2),
                _ => Err("unsupported hosted LLVM target".into()),
            });
        } else if matches!(text, "--emit-object" | "--emit-llvm" | "--emit-hosted-llvm") {
            return Err(usage());
        } else if command == "run" && text == "--input" && input_path.is_none() {
            input_path = Some(arguments.next().ok_or_else(usage)?);
        } else if serving && text == "--listen" && listen.is_none() {
            listen = Some(
                arguments
                    .next()
                    .and_then(|s| s.into_string().ok())
                    .ok_or_else(usage)?,
            );
        } else if text == "--unwrap" && (serving || command == "run") {
            unwrap = true;
        } else if matches!(text, "--input" | "--listen" | "--unwrap") {
            return Err(usage());
        } else if text == "--native" {
            native = true;
        } else if text == "--llvm" && !llvm {
            llvm = true;
        } else if text == "--self-hosted" && !self_hosted {
            self_hosted = true;
        } else if text == "--compare-native" {
            compare_native = true;
        } else if text == "--native-opt" {
            explicit_optimization = true;
            native_optimization = match arguments.next().as_deref().and_then(|s| s.to_str()) {
                Some("none") => shared::native::Optimization::None,
                Some("speed") => shared::native::Optimization::Speed,
                _ => return Err(usage()),
            };
        } else if text == "--compare-ssa" {
            if command != "run" || compare_ssa {
                return Err(
                    "--compare-ssa requires interpreted run and may appear only once".into(),
                );
            }
            compare_ssa = true;
        } else if text == "--compare-lowered" {
            compare_lowered = true;
        } else if text == "--workers" {
            worker_options += 1;
            let count = arguments.next().ok_or_else(usage)?;
            let count = usize::try_from(positive_limit(count.to_str().ok_or_else(usage)?, text)?)
                .map_err(|_| usage())?;
            workers = std::num::NonZeroUsize::new(count).ok_or_else(usage)?;
        } else if text == "--memory" {
            let count = arguments.next().ok_or_else(usage)?;
            let count = positive_limit(count.to_str().ok_or_else(usage)?, text)?;
            let count = usize::try_from(count).ok();
            count
                .and_then(anvl_alloc_config::allow_gib)
                .ok_or("--memory is too large for this machine")?;
        } else if text == "--admission-budget" {
            let limit_text = arguments.next().ok_or_else(usage)?;
            let parts = limit_text
                .to_str()
                .ok_or_else(usage)?
                .split(',')
                .collect::<Vec<_>>();
            if parts.len() != 3 {
                return Err(usage());
            }
            for (limit, part) in limits.iter_mut().zip(parts) {
                *limit = usize::try_from(positive_limit(part, text)?).map_err(|_| usage())?;
            }
        } else {
            let limit_text = arguments.next().ok_or_else(usage)?;
            let value = positive_limit(limit_text.to_str().ok_or_else(usage)?, text)?;
            // --native may follow the limit. Validate the mode once all options are parsed.
            if command == "check"
                || matches!(
                    text,
                    "--transitions"
                        | "--frames"
                        | "--continuations"
                        | "--locals"
                        | "--report-frames"
                )
            {
                restricted_limit.get_or_insert_with(|| text.to_owned());
            }
            if text == "--transitions" {
                machine_limits = machine_limits.with_transitions(value);
                continue;
            }
            let value = usize::try_from(value)
                .map_err(|_| format!("{text} is too large for this machine"))?;
            machine_limits = match text {
                "--frames" => machine_limits.with_frames(value),
                "--continuations" => machine_limits.with_continuations(value),
                "--locals" => machine_limits.with_locals(value),
                "--heap-objects" => machine_limits.with_heap_objects(value),
                "--value-bytes" => {
                    explicit_value_bytes = true;
                    machine_limits.with_value_bytes(value)
                }
                "--value-elements" => machine_limits.with_value_elements(value),
                "--value-depth" => machine_limits.with_value_depth(value),
                "--trace-events" => machine_limits.with_trace_events(value),
                "--allocator-requests" => machine_limits.with_allocator_requests(value),
                "--host-requests" => machine_limits.with_host_requests(value),
                "--report-frames" => machine_limits.with_report_frames(value),
                _ => return Err(usage()),
            };
        }
    }
    // Resolve modes after parsing so legacy flags cannot override them in either order.
    let native_release = matches!(build_mode, Some(BuildMode::NativeRelease));
    if let Some(mode) = build_mode {
        if native
            || llvm
            || release
            || minimal
            || single_process
            || explicit_optimization
            || object_target.is_some()
        {
            return Err("--mode cannot be combined with backend, packaging or export flags".into());
        }
        if worker_options > 1 {
            return Err("use --workers only once with --mode".into());
        }
        native = true;
        match mode {
            BuildMode::Development => native_optimization = shared::native::Optimization::None,
            BuildMode::NativeRelease => object_target = Some(native_release_target()),
            BuildMode::IsolatedRelease => {
                llvm = true;
                release = true;
                native_optimization = shared::native::Optimization::Speed;
            }
        }
    }
    let limits = AdmissionLimits::new(limits[0], limits[1], limits[2]).ok_or_else(usage)?;
    if compare_ssa && native {
        return Err("--compare-ssa requires interpreted run, not --native".into());
    }
    if self_hosted && (command != "run" || !native || compare_lowered || compare_native) {
        return Err("--self-hosted requires run --native, without a comparison".into());
    }
    if (minimal || single_process) && (!native || !release) {
        return Err(usage());
    }
    if minimal && llvm {
        return Err("--minimal requires the Cranelift backend".into());
    }
    if (minimal || single_process) && !cfg!(target_os = "linux") {
        return Err("--minimal and --single-process require Linux x86-64".into());
    }
    if release && object_target.is_some() {
        return Err(usage());
    }
    if release && !native {
        return Err(
            "--release requires --native and cannot be combined with object or IR export".into(),
        );
    }
    if llvm && (!(native || compare_native) || object_target.is_some()) {
        return Err("--llvm requires --native or --compare-native and cannot be combined with object or IR export".into());
    }
    let object_target = object_target.transpose()?;
    if let Some(candidate) = candidate {
        return impact::report(
            Path::new(&path),
            Path::new(&candidate),
            &cases,
            limits,
            machine_limits,
            workers,
        );
    }
    let mut budget = AdmissionBudget::new(limits);
    if (command != "run" && !values.is_empty())
        || !matches!(command.as_str(), "check" | "run" | "build" | "serve")
        || (serving
            && (listen.is_none()
                || native
                || compare_native
                || compare_lowered
                || workers.get() > 16))
        || (input_path.is_some() && !values.is_empty())
        || (command == "build" && (!native || output.is_none() || compare_lowered))
        || (command == "check" && (native || compare_native))
        || (native && compare_native)
    {
        return Err(usage());
    }
    if let Some(flag) = restricted_limit {
        if command == "check" {
            return Err(format!(
                "{flag} does not apply to check because it executes no code. Use --admission-budget for program admission."
            ));
        }
        if native {
            return Err(format!(
                "{flag} is an interpreter limit and does not apply to run --native. Run without --native and --llvm to use the interpreter."
            ));
        }
    }
    if hosted_ir && explicit_optimization {
        return Err("--native-opt is unavailable for hosted LLVM export. Select the optimization level with Clang.".into());
    }
    if matches!(object_target, Some(shared::Target::Freestanding(_))) && explicit_optimization {
        return Err("--native-opt selects Cranelift optimization. Optimize the emitted IR with LLVM instead.".into());
    }
    let mut bytes = if let Some(bundle) = &mut embedded {
        // Standalone builds already carry the complete source in their bundle.
        bundle.take_source()
    } else {
        read_source(Path::new(&path))?
    };
    let program_bytes = bytes.len();
    if with_std {
        library::append(&mut bytes);
    }
    // The files share one allowance, so listing more never reads much more.
    let max_source_bytes = CompilationLimits::ordinary_programs().max_source_bytes;
    let mut remaining = max_source_bytes.saturating_sub(bytes.len());
    let mut module_bytes = Vec::with_capacity(module_files.len());
    for module in &module_files {
        let source = read_limited(&module.path, remaining).map_err(|error| {
            format!(
                "cannot read module `{}` from {}: {error}",
                module.name,
                module.path.display()
            )
        })?;
        if source.len() > remaining {
            return Err(format!(
                "source files exceed {max_source_bytes} bytes in total"
            ));
        }
        remaining -= source.len();
        module_bytes.push(source);
    }
    let modules = module_files
        .iter()
        .zip(&module_bytes)
        .map(|(file, bytes)| ModuleSource {
            path: &file.name,
            bytes,
        })
        .collect::<Vec<_>>();
    // Never hold a gated launcher across file or stdin input.
    let embedded = embedded.map(|bundle| bundle.prepare(input_path.is_none()));
    let mut diagnostic = None;
    let compile = if native || compare_native {
        anvl_elaborate::compile_modules_for_native_with_workers(
            &bytes,
            &modules,
            object_target.map_or(TargetPointerWidth::W64, shared::Target::pointer_width),
            &mut budget,
            &mut diagnostic,
            workers,
        )
    } else {
        let compile = if command == "check" {
            anvl_elaborate::compile_modules_for_check_with_workers
        } else {
            compile_modules_for_process_exit_with_workers
        };
        compile(
            &bytes,
            &modules,
            TargetPointerWidth::W64,
            &mut budget,
            &mut diagnostic,
            workers,
        )
    };
    let mut compiled = compile.map_err(|error| {
        let (program, path) = (&bytes[..program_bytes], Path::new(&path));
        let (bytes, path) = match &mut diagnostic {
            None => (program, path),
            Some(issue) if issue.file == 0 => library::relocate(program, path, issue),
            Some(issue) => (
                module_bytes[issue.file - 1].as_slice(),
                module_files[issue.file - 1].path.as_path(),
            ),
        };
        source_error(error, diagnostic, bytes, path)
    })?;
    // A library function that the program doesn't use has nothing to report.
    for place in compiled.function_places.values() {
        if place.file == 0
            && library::locate(program_bytes, place.offset).is_some()
            && compiled.generic_copies.get(&place.name) == Some(&0)
        {
            compiled.generic_copies.remove(&place.name);
        }
    }
    report_generic_copies(&compiled.generic_copies);
    if command == "check" {
        if compare_lowered {
            // Checking the native form needs SSA, not either interpreter's inputs.
            let program = compiled.program;
            let started = std::time::Instant::now();
            drop((
                compiled.semantic,
                compiled.interface,
                compiled.graph,
                compiled.display_names,
                compiled.generic_copies,
                compiled.instance_names,
                compiled.source_locations,
            ));
            if env::var_os("ANVL_PROFILE_COMPILE").is_some() {
                eprintln!(
                    "compile stage: release interpreter inputs: {:.3} ms",
                    started.elapsed().as_secs_f64() * 1000.0
                );
            }
            let lowered = compare_lowering(&program, workers, None, false, false)?;
            std::mem::forget((program, lowered));
        } else {
            std::mem::forget(compiled);
        }
        println!("checked: main");
        return Ok(());
    }
    // With --self-hosted, this waits until the compiler written in ANVL has had its turn.
    let mut shared = if !self_hosted && (compare_lowered || native || compare_native) {
        // Both Cranelift and LLVM source-carrying packages run this same
        // embedded recheck. Compact release launchers do not embed source.
        let dev_package =
            embedded.is_some() || (output.is_some() && object_target.is_none() && !release);
        compare_lowering(
            &compiled.program,
            workers,
            object_target,
            native_release,
            dev_package,
        )?
    } else {
        None
    };
    // Lowered slots can differ from source order. Match only the verified subject,
    // including the concrete instance when the declaration is generic.
    let name = |lowered: &shared::VerifiedLoweredProgram, index| {
        let subject = lowered.subjects().nth(index)?;
        compiled
            .instance_names
            .get(subject)
            .or_else(|| compiled.function_places.get(subject).map(|p| &p.name))
            .map(ToString::to_string)
    };
    if let Some(output) = output {
        let program = shared.as_ref().ok_or("native lowering is unsupported")?;
        let report = build::LlvmReport {
            name: &|index| name(program, index),
            stack: None,
        };
        if native_release {
            return shared::native::save_native_release(program, Path::new(&output), workers)
                .map_err(|error| match error {
                    shared::native::NativeError::Unsupported(reason) => {
                        native_release_unsupported(reason)
                    }
                    other => format!("native-release build failed: {other:?}"),
                });
        }
        if hosted_ir || matches!(program.target(), shared::Target::Freestanding(_)) {
            return build::emit_llvm(program, Path::new(&output), &report);
        }
        let options = shared::native::Options {
            workers,
            optimization: native_optimization,
            verifier: true,
            debug: if llvm || release {
                shared::native::DebugLines::default()
            } else {
                native_debug_lines(&path, &bytes, &compiled.source_locations, &compiled.program)
            },
        };
        if object_target.is_some() {
            return build::emit_object(program, Path::new(&output), options);
        }
        return build::emit(
            program,
            &bytes,
            Some(build::Package {
                release: release.then_some(&compiled),
                report,
            }),
            build::Backend {
                llvm,
                minimal,
                single_process,
            },
            Path::new(&output),
            options,
            None,
        );
    }
    let graph = compiled.graph;
    let program = compiled.program;
    let input_started = std::time::Instant::now();

    let signature = entry_signature(&program)?;
    let text_entry = matches!(
        signature.parameters(),
        [SsaType::Language(CanonicalType::Primitive(
            PrimitiveType::Text
        ))]
    ) && signature.parameter_modes() == [ParameterMode::Read];
    if (input_path.is_some() || serving) && !text_entry {
        return Err("file and HTTP input require a single read-only text parameter".into());
    }
    // Native limits bound storage and serialized output, while interpreter
    // limits count evaluated bytes cumulatively.
    if text_entry && explicit_value_bytes && (native || compare_native) {
        return Err("--value-bytes requires interpreted execution for text input".into());
    }
    if let Some(address) = listen {
        // Compile once. No budget, interpreter state or data is shared between requests.
        return serve::serve(&address, workers.get(), |body| {
            let mut request = AdmissionBudget::new(limits);
            let input = admit_input(
                &program,
                signature,
                &[body],
                machine_limits,
                false,
                &mut request,
            )?;
            let observation = interpret(&graph, &program, input, &mut request)?;
            render_outcome(
                &observation,
                &compiled.display_names,
                &compiled.instance_names,
                unwrap,
            )
        });
    }
    if let Some(path) = input_path {
        values.push(read_input(Path::new(&path))?);
    }
    let args: Vec<_> = values.iter().map(String::as_str).collect();
    let input = admit_input(
        &program,
        signature,
        &args,
        machine_limits,
        native || compare_native,
        &mut budget,
    )?;
    if self_hosted {
        let modules = module_files.iter().zip(&module_bytes);
        let modules = modules.map(|(file, bytes)| (&*file.name, &*file.path, bytes.as_slice()));
        let files = std::iter::once(("main", Path::new(&path), bytes.as_slice())).chain(modules);
        if let Some(own) = self_hosted::build(files, limits, workers)? {
            // Another compilation has other identities, so it admits the arguments again, within
            // the same limits.
            let signature = entry_signature(&own)?;
            let mut budget = AdmissionBudget::new(limits);
            let input = admit_input(&own, signature, &args, machine_limits, true, &mut budget)?;
            let ran = self_hosted::run(&own, &input, llvm, native_optimization, workers)?;
            if let Some(observation) = ran {
                let output = render_outcome(
                    &observation,
                    &compiled.display_names,
                    &compiled.instance_names,
                    unwrap,
                )?;
                println!("{output}");
                return Ok(());
            }
        }
        shared = compare_lowering(&program, workers, None, false, false)?;
    }
    let mut report = build::LlvmReport {
        name: &|index| name(shared.as_ref()?, index),
        stack: None,
    };
    if native && env::var_os("ANVL_PROFILE_COMPILE").is_some() {
        eprintln!(
            "compile stage: native input admission: {:.3} ms",
            input_started.elapsed().as_secs_f64() * 1000.
        );
    }
    let debug_started = std::time::Instant::now();
    let debug = if !llvm && embedded.is_none() && (native || compare_native) {
        native_debug_lines(&path, &bytes, &compiled.source_locations, &program)
    } else {
        shared::native::DebugLines::default()
    };
    if native {
        if env::var_os("ANVL_PROFILE_COMPILE").is_some() {
            eprintln!(
                "compile stage: native line tables: {:.3} ms",
                debug_started.elapsed().as_secs_f64() * 1000.
            );
        }
        let shared = shared.as_ref().ok_or("native lowering is unsupported")?;
        let release_started = std::time::Instant::now();
        drop((
            graph,
            program,
            compiled.interface,
            compiled.generic_copies,
            compiled.semantic,
            compiled.source_locations,
            bytes,
        ));
        if env::var_os("ANVL_PROFILE_COMPILE").is_some() {
            eprintln!(
                "compile stage: native release inputs: {:.3} ms",
                release_started.elapsed().as_secs_f64() * 1000.
            );
        }
        let observation = if let Some(bundle) = embedded {
            bundle(shared, &input)?
        } else {
            execute_native(
                shared,
                &input,
                shared::native::Options {
                    workers,
                    optimization: native_optimization,
                    verifier: false,
                    debug,
                },
                llvm,
                compilation_started,
                &mut report,
            )?
        };
        let output = render_outcome(
            &observation,
            &compiled.display_names,
            &compiled.instance_names,
            unwrap,
        )?;
        if llvm {
            report.profile();
        }
        println!("{output}");
        return Ok(());
    }
    let native_input = compare_native.then(|| input.clone());
    let shared_input = (compare_lowered && shared.is_some()).then(|| input.clone());
    let direct = run_interpreters(
        &graph,
        &program,
        input,
        &mut budget,
        compare_ssa || compare_lowered || compare_native,
    )?;
    if compare_ssa && direct.complete() {
        eprintln!("ssa: matched");
    }
    if compare_lowered && let Some(shared) = shared.as_ref() {
        let observation = shared::interpret_with_input(
            shared,
            &shared_input.ok_or("missing lowered input")?,
            shared::ExecutionLimits::default(),
        )
        .map_err(|error| format!("lowered comparison failed: interpreter: {error:?}"))?;
        if !observation.complete() || observation != direct {
            return Err(format!(
                "lowered comparison failed: observations differ: {observation:?} versus {direct:?}"
            ));
        }
        eprintln!("lowered: matched");
    }
    if compare_native {
        if let Some(shared) = shared.as_ref() {
            let input = native_input.as_ref().ok_or("missing native input")?;
            let mut supported = true;
            for optimization in [
                shared::native::Optimization::None,
                shared::native::Optimization::Speed,
            ] {
                match native_comparison(
                    shared,
                    input,
                    workers,
                    optimization,
                    debug.clone(),
                    llvm,
                    &mut report,
                )? {
                    Some(observation) if observation == direct && observation.complete() => {}
                    Some(_) => return Err("native comparison failed: observations differ".into()),
                    None => {
                        supported = false;
                        break;
                    }
                }
            }
            if supported {
                eprintln!("native: matched");
            }
        } else if llvm {
            return Err("LLVM comparison requires shared lowering".into());
        } else {
            eprintln!("native: unsupported: shared lowering");
        }
    }
    let output = render_outcome(
        &direct,
        &compiled.display_names,
        &compiled.instance_names,
        unwrap,
    )?;
    if llvm && compare_native {
        report.profile();
    }
    println!("{output}");
    Ok(())
}

fn report_generic_copies(copies: &std::collections::BTreeMap<Box<str>, usize>) {
    for (name, count) in copies {
        eprintln!("generic copies: {name}: {count}");
    }
    let total = copies.values().sum::<usize>();
    if total > 10_000 {
        eprintln!("warning: {total} generic copies (more than 10,000)");
    }
}

fn read_source(path: &Path) -> Result<Vec<u8>, String> {
    read_limited(
        path,
        CompilationLimits::ordinary_programs().max_source_bytes,
    )
    .map_err(|error| format!("cannot read source: {error}"))
}

/// One extra byte lets the caller tell a full file from one that is too large.
fn read_limited(path: &Path, limit: usize) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn source_error(
    error: anvl_elaborate::CheckedCompilationError,
    diagnostic: Option<anvl_elaborate::CompilationDiagnostic>,
    bytes: &[u8],
    path: &Path,
) -> String {
    let hint = match &error {
        anvl_elaborate::CheckedCompilationError::Link(anvl_ssa::LoweringError::Admission(
            reason,
        )) => admission_hint(reason),
        _ => String::new(),
    };
    error.report(diagnostic.as_ref(), path, bytes) + &hint
}

fn entry_signature(
    program: &anvl_ssa::VerifiedProgram,
) -> Result<&anvl_ssa::FunctionSignature, String> {
    Ok(program
        .functions()
        .iter()
        .find(|function| function.function().subject() == program.entry())
        .ok_or("missing entry signature")?
        .function()
        .signature())
}

fn admit_input(
    program: &anvl_ssa::VerifiedProgram,
    signature: &anvl_ssa::FunctionSignature,
    values: &[&str],
    machine_limits: MachineLimits,
    native: bool,
    budget: &mut AdmissionBudget,
) -> Result<MachineInput, String> {
    if values.len() != signature.parameters().len()
        || signature
            .parameter_modes()
            .iter()
            .any(|mode| *mode != ParameterMode::Read)
    {
        return Err(
            "argument admission failed: arguments must match read-only scalar entry parameters"
                .into(),
        );
    }
    let values = values
        .iter()
        .zip(signature.parameters())
        .map(|(value, ty)| {
            let SsaType::Language(CanonicalType::Primitive(primitive)) = ty else {
                return Err("argument admission failed: expected a primitive scalar argument");
            };
            if *primitive == PrimitiveType::Text && native
                && (values.len() != 1 || value.len() > 65_536)
            {
                return Err("argument admission failed: native text entry requires one text argument of at most 65536 bytes");
            }
            parse_argument(value, *primitive)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let context = program.nominal_context().ok_or("missing checked context")?;
    let values = values
        .into_iter()
        .zip(signature.parameters())
        .map(|(value, ty)| {
            let SsaType::Language(ty) = ty else {
                return Err("run supports only language scalar arguments".to_owned());
            };
            // Parsing above accepts only primitive arguments; no recursive type clone.
            ValidatedValue::from_untyped(
                value,
                ty.clone(),
                context.clone(),
                TargetPointerWidth::W64,
                budget,
            )
            .map_err(|error| {
                format!(
                    "argument admission failed: {error:?}{}",
                    admission_hint(&error)
                )
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(MachineInput::from_typed(
        values,
        [],
        [],
        machine_limits,
        context.clone(),
        program.entry(),
        TargetPointerWidth::W64,
        budget,
    )
    .map_err(|error| {
        let hint = match &error {
            anvl_runtime::TypedInputError::Admission(reason) => admission_hint(reason),
            _ => String::new(),
        };
        format!("invalid execution input: {error:?}{hint}")
    })?
    .with_sufficient_resources())
}

fn interpret(
    graph: &anvl_runtime::ExecutableGraph,
    program: &anvl_ssa::VerifiedProgram,
    input: MachineInput,
    budget: &mut AdmissionBudget,
) -> Result<anvl_runtime::SemanticObservation, String> {
    // Test, verify, impact and serve always check both engines.
    run_interpreters(graph, program, input, budget, true)
}

fn run_interpreters(
    graph: &anvl_runtime::ExecutableGraph,
    program: &anvl_ssa::VerifiedProgram,
    input: MachineInput,
    budget: &mut AdmissionBudget,
    compare: bool,
) -> Result<anvl_runtime::SemanticObservation, String> {
    let context = program.nominal_context().ok_or("missing checked context")?;
    let ssa_input = compare.then(|| input.clone());
    let direct = Interpreter::new_with_admitted_input(graph, input)
        .map_err(|error| {
            format!(
                "reference input admission failed: {error:?}{}",
                admission_hint(&error)
            )
        })?
        .with_cost_policy(ReferenceCostPolicy::LentOnceV3)
        .run()
        .into_semantic_observation();
    // Preserve validation order and shared admission fuel when comparing.
    let lowered = ssa_input
        .map(|input| interpret_ssa(program, input, budget))
        .transpose()?;
    // Structural validation does not authenticate execution provenance.
    let direct = direct
        .validate_structure(context, program.entry(), TargetPointerWidth::W64, budget)
        .map_err(|failure| output_failure("reference", &failure.reason))?;
    let recover = |output| match output {
        anvl_runtime::StructurallyValidatedOutput::Complete(output) => output.into_observation(),
        anvl_runtime::StructurallyValidatedOutput::Stopped(observation) => observation,
    };
    let direct = recover(direct);
    let lowered = lowered.map(recover);
    let stops = [
        ("reference", direct.limit()),
        ("checked SSA", lowered.as_ref().and_then(|obs| obs.limit())),
    ]
    .into_iter()
    .filter_map(|(engine, limit)| limit.map(|limit| limit_message(engine, limit)))
    .collect::<Vec<_>>();
    if !stops.is_empty() {
        return Err(stops.join("; "));
    }
    if lowered.is_some_and(|obs| obs != direct) {
        return Err("reference and checked SSA execution disagree".into());
    }
    Ok(direct)
}

fn interpret_ssa(
    program: &anvl_ssa::VerifiedProgram,
    input: MachineInput,
    budget: &mut AdmissionBudget,
) -> Result<anvl_runtime::StructurallyValidatedOutput, String> {
    SsaInterpreter::new_with_admitted_input(program, input)
        .map_err(|error| {
            format!(
                "SSA input admission failed: {error:?}{}",
                admission_hint(&error)
            )
        })?
        .with_cost_policy(ReferenceCostPolicy::LentOnceV3)
        .run_with_typed_output(budget)
        .map_err(|error| match error {
            anvl_ssa::TypedExecutionError::BeforeExecution(reason) => {
                format!(
                    "SSA input admission failed: {reason:?}{}",
                    admission_hint(&reason)
                )
            }
            anvl_ssa::TypedExecutionError::AfterExecution(failure) => {
                output_failure("SSA", &failure.reason)
            }
        })
        .map(|execution| execution.into_output())
}

fn native_debug_lines(
    path: &std::ffi::OsStr,
    bytes: &[u8],
    reports: &anvl_elaborate::SourceLocations,
    program: &anvl_ssa::VerifiedProgram,
) -> shared::native::DebugLines {
    let mut line = 1 + bytes.iter().filter(|b| **b == b'\n').count() as u32;
    let mut next = line;
    let mut lines = vec![line; bytes.len() + 1];
    for (i, byte) in bytes.iter().enumerate().rev() {
        if *byte == b'\n' {
            line -= 1;
        }
        if !byte.is_ascii_whitespace() {
            next = line;
        }
        lines[i] = next;
    }
    let reports = reports
        .iter()
        .map(|(owner, offsets)| (owner, offsets))
        .collect::<std::collections::HashMap<_, _>>();
    shared::native::DebugLines {
        file: Path::new(path).to_string_lossy().into_owned(),
        by_function: program
            .functions()
            .iter()
            .map(|f| {
                reports
                    .get(f.function().subject())
                    .map_or_else(Vec::new, |offsets| {
                        offsets
                            .iter()
                            .map(|offset| offset.map_or(0, |n| lines[n]))
                            .collect()
                    })
            })
            .collect(),
    }
}
fn execute_native(
    program: &shared::VerifiedLoweredProgram,
    input: &MachineInput,
    options: shared::native::Options,
    llvm: bool,
    compilation_started: std::time::Instant,
    diagnostic: &mut build::LlvmReport<'_>,
) -> Result<anvl_runtime::SemanticObservation, String> {
    let workers = options.workers;
    let artifact = build::compile(llvm, program, &options)
        .map_err(|e| format!("native execution failed: {}", diagnostic.reason(&e)))?;
    diagnostic.stack = artifact.times.llvm_stack;
    drop(options);
    let report = |linked: &shared::native::LinkedProgram<'_>| {
        if env::var_os("ANVL_PROFILE_COMPILE").is_some() {
            for (stage, time) in [
                if llvm {
                    ("LLVM IR", artifact.times.llvm)
                } else {
                    ("Cranelift", artifact.times.cranelift)
                },
                ("native object", artifact.times.object),
                ("native SDK verification", linked.sdk_time),
                ("native staging", linked.staging_time),
                ("native link", linked.link_time),
                ("clean native build", compilation_started.elapsed()),
            ] {
                eprintln!(
                    "compile stage: {stage}: {:.3} ms",
                    time.as_secs_f64() * 1000.
                );
            }
        }
    };
    #[cfg(windows)]
    let (execution, overlap) = artifact
        .link_and_execute_ordinary(workers, input, report)
        .map_err(|e| format!("native execution failed: {e:?}"))?;
    #[cfg(not(windows))]
    let execution = {
        let linked = artifact
            .link(workers)
            .map_err(|e| format!("native execution failed: {e:?}"))?;
        report(&linked);
        linked
            .execute_ordinary(input)
            .map_err(|e| format!("native execution failed: {e:?}"))?
    };
    if env::var_os("ANVL_PROFILE_COMPILE").is_some() {
        for (stage, time) in [
            #[cfg(windows)]
            ("native link child overlap", overlap),
            ("native child", execution.wall_time),
            ("native kernel", execution.kernel_time),
        ] {
            eprintln!(
                "compile stage: {stage}: {:.3} ms",
                time.as_secs_f64() * 1000.
            );
        }
    }
    Ok(execution.observation)
}
fn native_comparison(
    program: &shared::VerifiedLoweredProgram,
    input: &MachineInput,
    workers: std::num::NonZeroUsize,
    optimization: shared::native::Optimization,
    debug: shared::native::DebugLines,
    llvm: bool,
    diagnostic: &mut build::LlvmReport<'_>,
) -> Result<Option<anvl_runtime::SemanticObservation>, String> {
    let artifact = match build::compile(
        llvm,
        program,
        &shared::native::Options {
            workers,
            optimization,
            verifier: true,
            debug,
        },
    ) {
        Ok(artifact) => artifact,
        Err(shared::native::NativeError::Unsupported(reason)) if !llvm => {
            eprintln!("native: unsupported: {reason}");
            return Ok(None);
        }
        Err(e) => {
            return Err(format!(
                "native comparison failed: adapter: {}",
                diagnostic.reason(&e)
            ));
        }
    };
    diagnostic.stack = artifact.times.llvm_stack;
    let linked = artifact
        .link(workers)
        .map_err(|e| format!("native comparison failed: link: {e:?}"))?;
    let execution = linked
        .execute(input)
        .map_err(|e| format!("native comparison failed: execution: {e:?}"))?;
    Ok(Some(execution.observation))
}

fn compare_lowering(
    program: &anvl_ssa::VerifiedProgram,
    workers: std::num::NonZeroUsize,
    target: Option<shared::Target>,
    native_release: bool,
    dev_package: bool,
) -> Result<Option<shared::VerifiedLoweredProgram>, String> {
    let target = target.unwrap_or(if cfg!(windows) {
        shared::Target::WindowsX64V2
    } else {
        shared::Target::LinuxX64V2
    });
    let started = std::time::Instant::now();
    let lower = if dev_package {
        shared::lower_and_verify_dev
    } else {
        shared::lower_and_verify
    };
    let verified = match lower(program, target, shared::Limits::default(), workers) {
        Ok(verified) => verified,
        Err(shared::Error::Unsupported(reason)) => {
            if native_release {
                return Err(native_release_unsupported(reason));
            }
            eprintln!("lowered: unsupported: {reason}");
            return Ok(None);
        }
        Err(error) => {
            return Err(format!(
                "lowered comparison failed: lowering/verifier: {error:?}"
            ));
        }
    };
    if env::var_os("ANVL_PROFILE_COMPILE").is_some() {
        eprintln!(
            "compile stage: shared lowering+verify: {:.3} ms",
            started.elapsed().as_secs_f64() * 1000.
        );
    }
    Ok(Some(verified))
}

fn admission_hint(reason: &AdmissionError) -> String {
    match reason {
        AdmissionError::Limit(AdmissionLimit::CounterOverflow) => {
            "; admission engine hit CounterOverflow; finite counters cannot be raised".into()
        }
        AdmissionError::Limit(AdmissionLimit::TypeParts) => {
            "; one type has more than 65,536 parts, which no budget changes".into()
        }
        AdmissionError::Limit(limit) => format!(
            "; admission engine hit {limit:?}; raise --admission-budget NODES,INSTANTIATIONS,DEPTH"
        ),
        _ => String::new(),
    }
}

fn output_failure(engine: &str, reason: &anvl_runtime::OutputValidationError) -> String {
    let hint = match reason {
        anvl_runtime::OutputValidationError::Admission(reason) => admission_hint(reason),
        _ => String::new(),
    };
    format!(
        "{engine} post-execution output validation failed: {reason:?}; execution was not retried{hint}"
    )
}

fn limit_message(engine: &str, limit: anvl_runtime::EvaluationLimit) -> String {
    use anvl_runtime::EvaluationLimit as L;
    let flag = match limit {
        L::Transitions => "--transitions",
        L::Frames => "--frames",
        L::Continuations => "--continuations",
        L::Locals => "--locals",
        L::HeapObjects => "--heap-objects",
        L::ValueBytes => "--value-bytes",
        L::ValueElements => "--value-elements",
        L::ValueDepth => "--value-depth",
        L::TraceEvents => "--trace-events",
        L::AllocatorRequests => "--allocator-requests",
        L::HostRequests => "--host-requests",
        L::ReportFrames => "--report-frames",
        L::CounterOverflow => {
            return format!(
                "{engine} engine hit CounterOverflow; finite counters cannot be raised"
            );
        }
    };
    format!("{engine} engine hit {limit:?}; raise {flag}")
}

fn usage() -> String {
    "usage: anvl check FILE.anvl [--workers N] [--admission-budget NODES,INSTANTIATIONS,DEPTH]
RUN: anvl run FILE.anvl [LIMITS] [--compare-ssa] [--unwrap] [--input PATH | [--] ARGS...]
TEST: anvl test PATH [--filter SUBSTRING] [--json] (main() -> bool, immediate *_test.anvl files)
PROPERTY: anvl test FILE.anvl --property [--seed N] [--replay BYTE] [--json] (main(x: u8) -> bool, 32 samples)
MODEL: anvl test FILE.anvl --model LETTERS --depth 1..8 [--replay TRACE] [--json] (main(trace: text) -> bool, at most 256 traces including empty)
VERIFY: anvl verify FILE.anvl [--json] (main(x: u8) -> bool, exhaustive evaluation of 0..255 only)
IMPACT: anvl impact BASE.anvl CANDIDATE.anvl [LIMITS] [--case ARGS...]... (up to 16 cases)
SERVE: anvl serve FILE.anvl --listen 127.0.0.1:PORT [--workers 1..16] [--unwrap]
BUILD: anvl build FILE.anvl --mode development|native-release|isolated-release [--workers N] -o OUT
  development builds a Cranelift package with --native-opt none and source rechecking.
  native-release links a trusted freestanding component without worker isolation on x86-64 Windows MSVC or Linux GNU.
    Only effect-free acyclic scalar code with bool or 8/16/32-bit integers. Typed arguments in, result on stdout.
  isolated-release builds an optimized LLVM package with an isolated worker and input and result checks.
  Use one --mode or the existing flags below. Testing and assurance remain separate.
BUILD: anvl build FILE.anvl --native [[--llvm] [--release [--minimal] [--single-process]] | --emit-object aarch64-unknown-linux-gnu | --emit-llvm TRIPLE | --emit-hosted-llvm TRIPLE] [--workers N] -o OUT
MODULES: --module NAME=FILE adds one source file to check or run. Repeat it per file. Imports never search for files.
LIBRARY: --std adds Vec, Map and StringBuilder to check, run, serve and build
NATIVE: --native [--llvm] [--native-opt speed|none] (opt-in child execution)
  --self-hosted lets the compiler written in ANVL build the program for run --native. Rust checks and verifies it,
    and builds what that one cannot build yet. A note on stderr says which of them did.
COMPARISON: run uses the reference interpreter by default. --compare-ssa also runs checked SSA and reports agreement on stderr.
  --compare-lowered and --compare-native [--llvm] (native speed and none) also compare both interpreters.
LIMITS (positive finite integers):
  Compilation: --workers N, --admission-budget NODES,INSTANTIATIONS,DEPTH
  Memory: --memory GIB (4 by default) stops check, run or serve before it takes more
  Execution: --heap-objects N, --value-bytes N, --value-elements N, --value-depth N, --trace-events N, --allocator-requests N, --host-requests N
  Interpreter: --transitions N, --frames N, --continuations N, --locals N, --report-frames N
  check accepts compilation limits only. For build, the only limit option is --workers.
  serve accepts execution and interpreter limits and applies them to each request.
  All positive values of --report-frames currently have the same effect.
  run --native rejects interpreter limits, including with --llvm.
  With --compare-native, interpreter limits apply only to the interpreted run.
  For text input, --value-bytes requires interpreted execution without native comparison.".into()
}

fn positive_limit(text: &str, flag: &str) -> Result<u64, String> {
    if !text.is_empty()
        && text.bytes().all(|byte| byte.is_ascii_digit())
        && let Ok(value) = text.parse::<u64>()
        && value > 0
    {
        return Ok(value);
    }
    Err(format!("{flag} requires a positive finite integer"))
}
