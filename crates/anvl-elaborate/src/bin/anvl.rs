#![forbid(unsafe_code)]

use std::{env, fs, path::Path, process::ExitCode};

use anvl_elaborate::{ElaborationLimits, elaborate_checked_module};
use anvl_resolve::{ModuleInput, ResolveLimits, resolve_graph};
use anvl_runtime::{
    Interpreter, MachineInput, MachineLimits, Outcome, RuntimeValue, TargetPointerWidth,
};
use anvl_semantic::{DigestDescriptor, HashContext, SemanticLimits, materialize_checked_modules};
use anvl_spec::{EDITION, RULE_SET_HASH, SEMANTIC_CONFIGURATION_HASH};
use anvl_ssa::{
    LoweringParameter, LoweringSignature, Ownership, SsaInterpreter, SsaLimits, SsaType,
    lower_program,
};
use anvl_syntax::{LexLimits, ParseLimits, SourceText, TreeLimits, lex, parse};
use anvl_type::{
    CanonicalType, CheckMode, ConstConfig, ParameterMode, PatternConfig, PrimitiveType, TypeLimits,
    check_modules,
};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("anvl: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut arguments = env::args_os().skip(1);
    let command = arguments
        .next()
        .and_then(|value| value.into_string().ok())
        .ok_or_else(usage)?;
    let path = arguments.next().ok_or_else(usage)?;
    if arguments.next().is_some() || !matches!(command.as_str(), "check" | "run") {
        return Err(usage());
    }
    let (graph, program) = compile(Path::new(&path))?;
    if command == "check" {
        println!("checked: main");
        return Ok(());
    }

    let input = MachineInput::new([], [], [], MachineLimits::generous())
        .map_err(|error| format!("invalid execution input: {error:?}"))?;
    let direct = Interpreter::new(&graph, input.clone()).run();
    let lowered = SsaInterpreter::new(&program, input).run();
    if direct.semantic_observation() != lowered {
        return Err("reference and checked SSA execution disagree".into());
    }
    match direct.outcome() {
        Some(Outcome::Return(value)) => println!("{}", display_value(value)?),
        Some(Outcome::Panic(info)) => {
            return Err(format!("program panicked: {:?}", info.payload()));
        }
        Some(Outcome::ResourceAbort(reason)) => {
            return Err(format!("program exhausted a resource: {reason:?}"));
        }
        None => return Err("execution did not produce a complete outcome".into()),
    }
    Ok(())
}

fn compile(
    path: &Path,
) -> Result<(anvl_runtime::ExecutableGraph, anvl_ssa::VerifiedProgram), String> {
    let bytes =
        fs::read(path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let source = SourceText::new(bytes);
    let lexed = lex(&source, LexLimits::new(65_536)).map_err(debug)?;
    let parsed = parse(
        &source,
        &lexed,
        ParseLimits::new(100_000, 100_000, 256, TreeLimits::new(65_536, 100_000, 256)),
    )
    .map_err(debug)?;
    if !parsed.is_build_accepted() {
        return Err(format!("source rejected: {:?}", parsed.diagnostics()));
    }
    let input = ModuleInput::new("pkg:cli", "main", &parsed);
    let inputs = [input];
    let resolved =
        resolve_graph(&inputs, ResolveLimits::new(1, 64, 0, 100_000, 64, 65_536)).map_err(debug)?;
    let checked = check_modules(
        &inputs,
        &resolved,
        TypeLimits::new(128, 100_000, 1024, 4096, 128, 4096, 65_536).map_err(debug)?,
        CheckMode::Build,
        ConstConfig::core0(64).map_err(debug)?,
        PatternConfig::core0(),
    )
    .map_err(debug)?;
    if !checked.is_build_accepted() {
        return Err(format!("program rejected: {:?}", checked.diagnostics()));
    }
    let semantic = materialize_checked_modules(
        &inputs,
        &resolved,
        &checked,
        hash_context()?,
        SemanticLimits::new(
            64, 512, 2048, 65_536, 512, 2048, 64, 2048, 262_144, 262_144, 128, 128, 512, 524_288,
        )
        .map_err(debug)?,
        64,
        1,
    )
    .map_err(debug)?;
    let entry = resolved.modules()[0]
        .symbol("main")
        .ok_or("program must define fn main".to_owned())?
        .id();
    let graph = elaborate_checked_module(
        input,
        &resolved,
        &checked,
        &semantic,
        entry,
        TargetPointerWidth::W64,
        ElaborationLimits::new(64, 1024, 128),
    )
    .map_err(debug)?;

    let mut symbols = resolved.modules()[0].symbols().iter().collect::<Vec<_>>();
    symbols.sort_by_key(|symbol| symbol.span().start);
    let signatures = symbols
        .into_iter()
        .enumerate()
        .map(|(index, symbol)| {
            let declaration = checked
                .declaration(symbol.id())
                .and_then(|declaration| declaration.ty())
                .ok_or("missing checked function signature")?;
            let CanonicalType::Function {
                parameters,
                result,
                effects,
            } = declaration
            else {
                return Err("the executable slice supports functions only");
            };
            let definition = graph
                .definitions()
                .get(index)
                .ok_or("missing executable definition")?;
            if parameters.len() != definition.parameters().len()
                || parameters
                    .iter()
                    .any(|parameter| parameter.mode != ParameterMode::Read)
            {
                return Err("the executable slice supports read parameters only");
            }
            let lowered_parameters =
                definition
                    .parameters()
                    .iter()
                    .zip(parameters)
                    .map(|(runtime, checked)| {
                        LoweringParameter::new(
                            runtime.binder().clone(),
                            SsaType::Language(checked.ty.clone()),
                            ownership(&checked.ty),
                        )
                    });
            Ok((
                anvl_runtime::DefinitionIndex::new(index as u32),
                LoweringSignature::new(
                    lowered_parameters,
                    SsaType::Language((**result).clone()),
                    effects.iter().copied(),
                ),
            ))
        })
        .collect::<Result<Vec<_>, &str>>()?;
    let program = lower_program(
        &graph,
        signatures,
        SsaLimits::new(512, 512, 4096, 4096, 4096, 4096, 8192, 65_536, 4096, 128).map_err(debug)?,
    )
    .map_err(debug)?;
    Ok((graph, program))
}

fn ownership(ty: &CanonicalType) -> Ownership {
    match ty {
        CanonicalType::Primitive(PrimitiveType::Text) => Ownership::Affine,
        CanonicalType::Primitive(_) => Ownership::Copy,
        _ => Ownership::Affine,
    }
}

fn display_value(value: &RuntimeValue) -> Result<String, String> {
    match value {
        RuntimeValue::Unit => Ok("()".into()),
        RuntimeValue::Bool(value) => Ok(value.to_string()),
        RuntimeValue::Character(value) => Ok(value.to_string()),
        RuntimeValue::Signed { value, .. } => Ok(value.to_string()),
        RuntimeValue::Unsigned { value, .. } => Ok(value.to_string()),
        RuntimeValue::Text(value) => Ok(value.to_string()),
        _ => Err("the CLI cannot yet render this result type".into()),
    }
}

fn hash_context() -> Result<HashContext, String> {
    let descriptor = |domain: &str, qualified: &str| {
        DigestDescriptor::parse(
            "anvl-digest/1",
            domain,
            "sha256",
            qualified.strip_prefix("sha256:").unwrap_or_default(),
        )
        .map_err(debug)
    };
    HashContext::new(
        EDITION,
        "anvl-semantic/1",
        descriptor("anvl-rule-set-v1", RULE_SET_HASH)?,
        descriptor(
            "anvl-semantic-configuration-v1",
            SEMANTIC_CONFIGURATION_HASH,
        )?,
    )
    .map_err(debug)
}

fn debug(error: impl std::fmt::Debug) -> String {
    format!("{error:?}")
}

fn usage() -> String {
    "usage: anvl <check|run> FILE.anvl".into()
}
