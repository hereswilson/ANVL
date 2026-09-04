use crate::{ElaborationLimits, elaborate_checked_module, runtime_parameter_mode};
use anvl_resolve::{ModuleInput, ResolveLimits, resolve_graph};
use anvl_runtime::TargetPointerWidth;
use anvl_semantic::{DigestDescriptor, HashContext, SemanticLimits, materialize_checked_modules};
use anvl_spec::{EDITION, RULE_SET_HASH, SEMANTIC_CONFIGURATION_HASH};
use anvl_ssa::{
    LoweringParameter, LoweringSignature, Ownership, SsaLimits, SsaType, lower_program,
};
use anvl_syntax::{LexLimits, ParseLimits, SourceText, TreeLimits, lex, parse};
use anvl_type::{
    CanonicalType, CheckMode, ConstConfig, PatternConfig, PrimitiveType, TypeLimits, check_modules,
};

/// The same checked pipeline feeds both interpreters and backend lowering.
pub struct Compilation {
    pub semantic: anvl_semantic::BuildGraph,
    pub interface: anvl_semantic::SourceInterface,
    pub graph: anvl_runtime::ExecutableGraph,
    pub program: anvl_ssa::VerifiedProgram,
}

pub fn compile_source(bytes: &[u8], target: TargetPointerWidth) -> Result<Compilation, String> {
    if bytes.len() > 65_536 {
        return Err("source exceeds 65536 bytes".into());
    }
    let source = SourceText::new(bytes.to_vec());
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
        ConstConfig::core0(u16::from(target.bits())).map_err(debug)?,
        PatternConfig::core0(),
    )
    .map_err(debug)?;
    if !checked.is_build_accepted() {
        return Err(format!("program rejected: {:?}", checked.diagnostics()));
    }
    let semantic_limits = SemanticLimits::new(
        64, 512, 2048, 65_536, 512, 2048, 64, 2048, 262_144, 262_144, 128, 128, 512, 524_288,
    )
    .map_err(debug)?;
    let semantic = materialize_checked_modules(
        &inputs,
        &resolved,
        &checked,
        hash_context()?,
        semantic_limits,
        u16::from(target.bits()),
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
        target,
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
                    .zip(definition.parameters())
                    .any(|(checked, runtime)| {
                        runtime_parameter_mode(checked.mode).ok() != Some(runtime.mode())
                    })
            {
                return Err("checked and executable parameter modes disagree");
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
                        .with_mode(runtime.mode())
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
    let interface_entries = resolved.modules()[0]
        .symbols()
        .iter()
        .map(|symbol| {
            let ty = checked
                .declaration(symbol.id())
                .and_then(|decl| decl.ty())
                .ok_or("missing interface type")?;
            Ok(anvl_semantic::SourceInterfaceEntry::new(
                symbol.is_public(),
                symbol.normalized_name(),
                symbol.id(),
                anvl_semantic::DeclarationKind::Function,
                symbol.generic_arity() as u32,
                ty.clone(),
            ))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let interface =
        anvl_semantic::source_interface(&hash_context()?, &interface_entries, semantic_limits)
            .map_err(debug)?;
    Ok(Compilation {
        semantic,
        interface,
        graph,
        program,
    })
}

fn ownership(ty: &CanonicalType) -> Ownership {
    match ty {
        CanonicalType::Primitive(PrimitiveType::Text) => Ownership::Affine,
        CanonicalType::Primitive(_) => Ownership::Copy,
        _ => Ownership::Affine,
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
