#![forbid(unsafe_code)]

#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[path = "anvl/build.rs"]
mod build;
#[path = "anvl/display.rs"]
mod display;
#[path = "anvl/impact.rs"]
mod impact;
#[path = "anvl/serve.rs"]
mod serve;

use std::{env, fs, path::Path, process::ExitCode};

use anvl_elaborate::{CompilationLimits, compile_source_for_process_exit_with_workers};
use anvl_native::shared;
use anvl_runtime::{
    IntegerWidth, Interpreter, MachineInput, MachineLimits, Outcome, ParameterMode,
    ReferenceCostPolicy, RuntimeValue, TargetPointerWidth, ValidatedValue,
};
use anvl_semantic::{AdmissionBudget, AdmissionError, AdmissionLimit, AdmissionLimits};
use anvl_ssa::{SsaInterpreter, SsaType};
use anvl_type::{CanonicalType, PrimitiveType};
use std::io::Read;

fn main() -> ExitCode {
    anvl_alloc_config::configure_one_shot_cli();
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("anvl: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let compilation_started = std::time::Instant::now();
    let mut arguments = env::args_os().skip(1);
    let mut embedded = build::embedded()?;
    let (command, path) = if embedded.is_some() {
        (String::from("run"), std::ffi::OsString::from("<embedded>"))
    } else {
        let command = arguments
            .next()
            .and_then(|value| value.into_string().ok())
            .ok_or_else(usage)?;
        (command, arguments.next().ok_or_else(usage)?)
    };
    let candidate = if command == "impact" {
        Some(arguments.next().ok_or_else(usage)?)
    } else {
        None
    };
    let mut cases: Vec<Vec<String>> = Vec::new();
    let mut output = None;
    let mut object_target = None;
    let mut hosted_ir = false;
    let mut explicit_optimization = false;
    let mut input_path = None;
    let mut explicit_value_bytes = false;
    let mut listen = None;
    let mut unwrap = false;
    let mut with_std = false;
    let serving = command == "serve";
    let mut limits = [100_000_000, 10_000_000, 256];
    let mut machine_limits = if serving {
        MachineLimits::generous()
    } else {
        MachineLimits::generous()
            .with_transitions(1_000_000_000)
            .with_value_elements(1_000_000_000)
            .with_value_bytes(2_000_000_000)
    };
    let mut workers = std::thread::available_parallelism().unwrap_or(std::num::NonZeroUsize::MIN);
    if serving {
        workers = workers.min(std::num::NonZeroUsize::new(4).unwrap());
    }
    let mut values = Vec::new();
    let mut compare_lowered = false;
    let mut native = embedded.is_some();
    let mut compare_native = false;
    let mut llvm = false;
    let mut native_optimization = shared::native::Optimization::Speed;
    let mut positional = false;
    while let Some(argument) = arguments.next() {
        let text = argument.to_str().ok_or_else(usage)?;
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
                "-o" | "--native"
                    | "--llvm"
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
        } else if text == "--compare-native" {
            compare_native = true;
        } else if text == "--native-opt" {
            explicit_optimization = true;
            native_optimization = match arguments.next().as_deref().and_then(|s| s.to_str()) {
                Some("none") => shared::native::Optimization::None,
                Some("speed") => shared::native::Optimization::Speed,
                _ => return Err(usage()),
            };
        } else if text == "--compare-lowered" {
            compare_lowered = true;
        } else if text == "--workers" {
            let count = arguments.next().ok_or_else(usage)?;
            let count = usize::try_from(positive_limit(count.to_str().ok_or_else(usage)?, text)?)
                .map_err(|_| usage())?;
            workers = std::num::NonZeroUsize::new(count).ok_or_else(usage)?;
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
    let limits = AdmissionLimits::new(limits[0], limits[1], limits[2]).ok_or_else(usage)?;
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
    if hosted_ir && explicit_optimization {
        return Err("--native-opt is unavailable for hosted LLVM export. Select the optimization level with Clang.".into());
    }
    if matches!(object_target, Some(shared::Target::Freestanding(_))) && explicit_optimization {
        return Err("--native-opt selects Cranelift optimization. Optimize the emitted IR with LLVM instead.".into());
    }
    let bytes = if let Some(bundle) = &mut embedded {
        bundle.take_source()
    } else {
        let mut bytes = read_source(Path::new(&path))?;
        if with_std {
            // Append declarations so application spans and the module header stay intact.
            // Standalone builds already carry the complete source in their bundle.
            for library in [
                include_bytes!("../../../../library/vec.anvl").as_slice(),
                include_bytes!("../../../../library/map.anvl"),
                include_bytes!("../../../../library/string_builder.anvl"),
            ] {
                bytes.push(b'\n');
                bytes.extend_from_slice(library);
            }
        }
        bytes
    };
    let mut diagnostic = None;
    let compile = if native || compare_native {
        anvl_elaborate::compile_source_for_native_with_workers(
            &bytes,
            object_target.map_or(TargetPointerWidth::W64, shared::Target::pointer_width),
            &mut budget,
            &mut diagnostic,
            workers,
        )
    } else {
        compile_source_for_process_exit_with_workers(
            &bytes,
            TargetPointerWidth::W64,
            &mut budget,
            &mut diagnostic,
            workers,
        )
    };
    let compiled =
        compile.map_err(|error| source_error(error, diagnostic, &bytes, Path::new(&path)))?;
    for (name, count) in &compiled.generic_copies {
        eprintln!("generic copies: {name}: {count}");
    }
    let total = compiled.generic_copies.values().sum::<usize>();
    if total > 10_000 {
        eprintln!("warning: {total} generic copies (more than 10,000)");
    }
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
            let lowered = compare_lowering(&program, workers, None)?;
            std::mem::forget((program, lowered));
        } else {
            std::mem::forget(compiled);
        }
        println!("checked: main");
        return Ok(());
    }
    let shared = if compare_lowered || native || compare_native {
        compare_lowering(&compiled.program, workers, object_target)?
    } else {
        None
    };
    if let Some(output) = output {
        let program = shared.as_ref().ok_or("native lowering is unsupported")?;
        if hosted_ir || matches!(program.target(), shared::Target::Freestanding(_)) {
            return build::emit_llvm(program, Path::new(&output));
        }
        let options = shared::native::Options {
            workers,
            optimization: native_optimization,
            verifier: true,
            debug: if llvm {
                shared::native::DebugLines::default()
            } else {
                native_debug_lines(&path, &bytes, &compiled.source_locations, &compiled.program)
            },
        };
        if object_target.is_some() {
            return build::emit_object(program, Path::new(&output), options);
        }
        return build::emit(program, &bytes, Path::new(&output), options, llvm);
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
            bundle.execute(shared, &input)?
        } else {
            execute_native(
                shared,
                &input,
                workers,
                native_optimization,
                llvm,
                debug,
                compilation_started,
            )?
        };
        let output = render_outcome(
            &observation,
            &compiled.display_names,
            &compiled.instance_names,
            unwrap,
        )?;
        println!("{output}");
        return Ok(());
    }
    let native_input = compare_native.then(|| input.clone());
    let shared_input = (compare_lowered && shared.is_some()).then(|| input.clone());
    let direct = interpret(&graph, &program, input, &mut budget)?;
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
                match native_comparison(shared, input, workers, optimization, debug.clone(), llvm)?
                {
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
    println!("{output}");
    Ok(())
}

fn read_input(path: &Path) -> Result<String, String> {
    const MAX: u64 = 64 * 1024;
    let invalid = "input must be a regular file of at most 65536 bytes";
    let metadata = fs::metadata(path).map_err(|e| format!("cannot read input: {e}"))?;
    if !metadata.is_file() || metadata.len() > MAX {
        return Err(invalid.into());
    }
    let file = fs::File::open(path).map_err(|e| format!("cannot open input: {e}"))?;
    if !file.metadata().is_ok_and(|m| m.is_file()) {
        return Err(invalid.into());
    }
    let mut bytes = Vec::new();
    file.take(MAX + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("cannot read input: {e}"))?;
    if bytes.len() as u64 > MAX {
        return Err(invalid.into());
    }
    String::from_utf8(bytes).map_err(|_| "input file must be valid UTF-8".into())
}

fn read_source(path: &Path) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    fs::File::open(path)
        .and_then(|file| {
            file.take(CompilationLimits::ordinary_programs().max_source_bytes as u64 + 1)
                .read_to_end(&mut bytes)
        })
        .map_err(|error| format!("cannot read source: {error}"))?;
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
    if let Some(issue) = diagnostic {
        let offset = bytes
            .get(issue.offset..)
            .and_then(|tail| tail.iter().position(|byte| !byte.is_ascii_whitespace()))
            .map_or(issue.offset, |next| issue.offset + next);
        let source = anvl_syntax::SourceText::new(bytes.to_vec());
        let position = source
            .position(offset)
            .map(|position| position.human())
            .unwrap_or(anvl_syntax::HumanPosition { line: 1, column: 1 });
        format!(
            "source admission failed: {}:{}:{}: {}: {}",
            path.display(),
            position.line,
            position.column,
            issue.code,
            issue.message
        )
    } else {
        format!("source admission failed: {error:?}{hint}")
    }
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
    let context = program.nominal_context().ok_or("missing checked context")?;
    let direct = Interpreter::new_with_admitted_input(graph, input.clone())
        .map_err(|error| {
            format!(
                "reference input admission failed: {error:?}{}",
                admission_hint(&error)
            )
        })?
        .with_cost_policy(ReferenceCostPolicy::ElementChargeV2)
        .run()
        .into_semantic_observation();
    let lowered = SsaInterpreter::new_with_admitted_input(program, input)
        .map_err(|error| {
            format!(
                "SSA input admission failed: {error:?}{}",
                admission_hint(&error)
            )
        })?
        .with_cost_policy(ReferenceCostPolicy::ElementChargeV2)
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
        })?
        .into_output();
    // This source-owned reference graph supports structural checking, not a
    // claim of independently authenticated reference execution provenance.
    let direct = direct
        .validate_structure(context, program.entry(), TargetPointerWidth::W64, budget)
        .map_err(|failure| output_failure("reference", &failure.reason))?;
    let recover = |output| match output {
        anvl_runtime::StructurallyValidatedOutput::Complete(output) => output.into_observation(),
        anvl_runtime::StructurallyValidatedOutput::Stopped(observation) => observation,
    };
    let direct = recover(direct);
    let lowered = recover(lowered);
    let agree = direct == lowered;
    let stops = [
        ("reference", direct.limit()),
        ("checked SSA", lowered.limit()),
    ]
    .into_iter()
    .filter_map(|(engine, limit)| limit.map(|limit| limit_message(engine, limit)))
    .collect::<Vec<_>>();
    if !stops.is_empty() {
        return Err(stops.join("; "));
    }
    if !agree {
        return Err("reference and checked SSA execution disagree".into());
    }
    Ok(direct)
}

fn render_outcome(
    observation: &anvl_runtime::SemanticObservation,
    names: &std::collections::BTreeMap<
        anvl_semantic::DigestDescriptor,
        anvl_elaborate::NominalDisplay,
    >,
    instances: &std::collections::BTreeMap<anvl_semantic::DigestDescriptor, Box<str>>,
    unwrap: bool,
) -> Result<String, String> {
    match observation.outcome() {
        Some(Outcome::Return(value)) if unwrap => display::unwrap_result(value, names),
        Some(Outcome::Return(value)) => display::display_value(value, names),
        Some(Outcome::Panic(info)) => {
            if let Some(name) = instances.get(info.definition()) {
                return Err(format!("program panicked: {:?} in {name}", info.payload()));
            }
            Err(format!("program panicked: {:?}", info.payload()))
        }
        Some(Outcome::ResourceAbort(reason)) => {
            Err(format!("program exhausted a resource: {reason:?}"))
        }
        None => Err("execution did not produce a complete outcome".into()),
    }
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
    workers: std::num::NonZeroUsize,
    optimization: shared::native::Optimization,
    llvm: bool,
    debug: shared::native::DebugLines,
    compilation_started: std::time::Instant,
) -> Result<anvl_runtime::SemanticObservation, String> {
    let artifact = build::compile(
        llvm,
        program,
        &shared::native::Options {
            workers,
            optimization,
            verifier: false,
            debug,
        },
    )
    .map_err(|e| format!("native execution failed: {e:?}"))?;
    let linked = artifact
        .link(workers)
        .map_err(|e| format!("native execution failed: {e:?}"))?;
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
    let execution = linked
        .execute(input)
        .map_err(|e| format!("native execution failed: {e:?}"))?;
    if env::var_os("ANVL_PROFILE_COMPILE").is_some() {
        for (stage, time) in [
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
        Err(e) => return Err(format!("native comparison failed: adapter: {e:?}")),
    };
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
) -> Result<Option<shared::VerifiedLoweredProgram>, String> {
    let target = target.unwrap_or(if cfg!(windows) {
        shared::Target::WindowsX64V2
    } else {
        shared::Target::LinuxX64V2
    });
    let started = std::time::Instant::now();
    let verified =
        match shared::lower_and_verify(program, target, shared::Limits::default(), workers) {
            Ok(verified) => verified,
            Err(shared::Error::Unsupported(reason)) => {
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

fn parse_argument(value: &str, primitive: PrimitiveType) -> Result<RuntimeValue, &'static str> {
    if primitive == PrimitiveType::Text {
        return Ok(RuntimeValue::Text(value.into()));
    }
    if primitive == PrimitiveType::Bool {
        return value
            .parse::<bool>()
            .map(RuntimeValue::Bool)
            .map_err(|_| "argument admission failed: expected true or false");
    }
    let (signed, width) = match primitive {
        PrimitiveType::U8 => (false, IntegerWidth::W8),
        PrimitiveType::U16 => (false, IntegerWidth::W16),
        PrimitiveType::U32 => (false, IntegerWidth::W32),
        PrimitiveType::U64 => (false, IntegerWidth::W64),
        PrimitiveType::U128 => (false, IntegerWidth::W128),
        PrimitiveType::Usize => (false, IntegerWidth::Pointer64),
        PrimitiveType::I8 => (true, IntegerWidth::W8),
        PrimitiveType::I16 => (true, IntegerWidth::W16),
        PrimitiveType::I32 => (true, IntegerWidth::W32),
        PrimitiveType::I64 => (true, IntegerWidth::W64),
        PrimitiveType::I128 => (true, IntegerWidth::W128),
        _ => return Err("argument admission failed: expected a decimal integer, bool or text"),
    };
    let digits = if signed {
        value.strip_prefix('-').unwrap_or(value)
    } else {
        value
    };
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err("argument admission failed: expected a decimal integer");
    }
    // Parse the full mathematical value; typed admission below checks the selected width.
    if signed {
        value
            .parse::<i128>()
            .map(|value| RuntimeValue::Signed { width, value })
            .map_err(|_| "argument admission failed: signed integer out of range")
    } else {
        value
            .parse::<u128>()
            .map(|value| RuntimeValue::Unsigned { width, value })
            .map_err(|_| "argument admission failed: unsigned integer out of range")
    }
}

fn admission_hint(reason: &AdmissionError) -> String {
    match reason {
        AdmissionError::Limit(AdmissionLimit::CounterOverflow) => {
            "; admission engine hit CounterOverflow; finite counters cannot be raised".into()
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
    "usage: anvl check FILE.anvl [LIMITS] | anvl run FILE.anvl [LIMITS] [--unwrap] [--input PATH | [--] ARGS...]\nIMPACT: anvl impact BASE.anvl CANDIDATE.anvl [LIMITS] [--case ARGS...]... (up to 16 cases)\nSERVE: anvl serve FILE.anvl --listen 127.0.0.1:PORT [--workers 1..16] [--unwrap]\nBUILD: anvl build FILE.anvl --native [--llvm | --emit-object aarch64-unknown-linux-gnu | --emit-llvm TRIPLE | --emit-hosted-llvm TRIPLE] -o OUT\nLIBRARY: --std adds Vec, Map and StringBuilder to check, run, serve and build\nNATIVE: --native [--llvm] [--native-opt speed|none] (opt-in child execution);\nCOMPARISON: --compare-lowered; --compare-native [--llvm] (native speed and none);\nLIMITS: --workers N; --admission-budget NODES,INSTANTIATIONS,DEPTH; --transitions N; --frames N; --continuations N; --locals N; --heap-objects N; --value-bytes N; --value-elements N; --value-depth N; --trace-events N; --allocator-requests N; --host-requests N; --report-frames N (all limits must be positive finite integers)".into()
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

#[cfg(test)]
mod argument_tests {
    use super::*;

    #[test]
    fn decimal_arguments_preserve_all_128_bits_and_signed_minimum() {
        assert_eq!(
            parse_argument(
                "340282366920938463463374607431768211455",
                PrimitiveType::U128
            ),
            Ok(RuntimeValue::Unsigned {
                width: IntegerWidth::W128,
                value: u128::MAX
            })
        );
        assert_eq!(
            parse_argument(
                "-170141183460469231731687303715884105728",
                PrimitiveType::I128
            ),
            Ok(RuntimeValue::Signed {
                width: IntegerWidth::W128,
                value: i128::MIN
            })
        );
        for (text, ty) in [
            ("", PrimitiveType::U32),
            ("+1", PrimitiveType::U32),
            ("-1", PrimitiveType::U32),
            ("12x", PrimitiveType::I32),
            ("-", PrimitiveType::I32),
            ("1", PrimitiveType::Bool),
            (
                "340282366920938463463374607431768211456",
                PrimitiveType::U128,
            ),
            (
                "170141183460469231731687303715884105728",
                PrimitiveType::I128,
            ),
        ] {
            assert!(parse_argument(text, ty).is_err(), "{text} {ty:?}");
        }
    }
}
