use super::*;

pub(super) fn lowered(source: &str) -> VerifiedLoweredProgram {
    let mut budget = anvl_semantic::AdmissionBudget::new(
        anvl_semantic::AdmissionLimits::new(10_000_000, 1_000_000, 256).unwrap(),
    );
    let source = anvl_elaborate::compile_source_with_admission(
        source.as_bytes(),
        anvl_runtime::TargetPointerWidth::W64,
        &mut budget,
    )
    .unwrap();
    let target = if cfg!(windows) {
        Target::WindowsX64V2
    } else {
        Target::LinuxX64V2
    };
    lower_and_verify(
        &source.program,
        target,
        Limits::default(),
        NonZeroUsize::MIN,
    )
    .unwrap()
}

pub(super) fn entry_body(
    lowered: &VerifiedLoweredProgram,
    optimization: Optimization,
) -> ir::Function {
    let p = &lowered.program;
    let options = Options {
        optimization,
        ..Options::default()
    };
    let target = isa(p.target, &options).unwrap();
    let meta = Metadata {
        layouts: layout::collect(p).unwrap(),
        signatures: p
            .functions
            .iter()
            .map(|f| signature(&f.signature, p.target))
            .collect(),
        site_starts: artifact_identity(p).unwrap().1,
        literal_starts: vec![],
        helper_cc: target.default_call_conv(),
    };
    let mut body = ir::Function::new();
    build_function(
        p,
        p.entry as usize,
        &meta,
        &options,
        &mut body,
        &mut FunctionBuilderContext::new(),
        target.frontend_config(),
    )
    .unwrap();
    body
}
