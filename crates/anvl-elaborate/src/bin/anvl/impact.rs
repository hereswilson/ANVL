use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    num::NonZeroUsize,
    path::Path,
};

use anvl_elaborate::{Compilation, FunctionImpact, compile_source_for_impact};
use anvl_runtime::{
    MachineLimits, Outcome, SemanticObservation, TargetPointerWidth, language_equal,
};
use anvl_semantic::{AdmissionBudget, AdmissionLimits};
use anvl_type::{CanonicalType, ParameterMode};

type Functions = BTreeMap<String, FunctionImpact>;

fn load(
    path: &Path,
    limits: AdmissionLimits,
    workers: NonZeroUsize,
) -> Result<Compilation<Functions>, String> {
    let bytes = super::read_source(path)?;
    let mut diagnostic = None;
    compile_source_for_impact(
        &bytes,
        TargetPointerWidth::W64,
        &mut AdmissionBudget::new(limits),
        &mut diagnostic,
        workers,
    )
    .map_err(|error| super::source_error(error, diagnostic, &bytes, path))
}

// Traverse each version separately. A path assembled from edges in different
// revisions need never have existed. Keep each edge once, even in cycles.
fn callers<'a>(
    functions: &'a Functions,
    edits: &BTreeSet<&'a str>,
) -> BTreeSet<(&'a str, &'a str)> {
    let mut reverse = BTreeMap::<&str, Vec<&str>>::new();
    for (caller, info) in functions {
        for callee in &info.calls {
            reverse.entry(callee).or_default().push(caller);
        }
    }
    let mut seen = edits.clone();
    let mut queue = VecDeque::from_iter(edits.iter().copied());
    let mut edges = BTreeSet::new();
    while let Some(callee) = queue.pop_front() {
        if let Some(incoming) = reverse.get(callee) {
            for &caller in incoming {
                edges.insert((caller, callee));
                if seen.insert(caller) {
                    queue.push_back(caller);
                }
            }
        }
    }
    edges
}

fn effects(info: &FunctionImpact) -> String {
    let CanonicalType::Function { effects, .. } = &info.signature else {
        return "unknown".into();
    };
    let names = effects
        .iter()
        .map(|effect| effect.as_str())
        .collect::<Vec<_>>();
    format!("!{{{}}}", names.join(", "))
}

fn mode_name(mode: ParameterMode) -> &'static str {
    match mode {
        ParameterMode::Read => "read",
        ParameterMode::Write => "inout",
        ParameterMode::Take => "take",
    }
}

fn parameter_changes(old: &CanonicalType, new: &CanonicalType, lines: &mut Vec<String>) {
    let (
        CanonicalType::Function {
            parameters: before, ..
        },
        CanonicalType::Function {
            parameters: after, ..
        },
    ) = (old, new)
    else {
        return;
    };
    for i in 0..before.len().max(after.len()) {
        let a = before.get(i).map(|p| mode_name(p.mode));
        let b = after.get(i).map(|p| mode_name(p.mode));
        if a != b {
            lines.push(format!(
                "  parameter {}: {} -> {}",
                i + 1,
                a.unwrap_or("absent"),
                b.unwrap_or("absent")
            ));
        }
    }
}

fn describe(base: &Functions, candidate: &Functions, lines: &mut Vec<String>) {
    let mut edits = BTreeSet::new();
    let names = base.keys().chain(candidate.keys()).collect::<BTreeSet<_>>();
    for name in names {
        match (base.get(name), candidate.get(name)) {
            (Some(a), Some(b)) => {
                let api_changed = a.signature != b.signature
                    || a.generic_arity != b.generic_arity
                    || a.contracts != b.contracts;
                if a.tokens != b.tokens || a.public != b.public {
                    lines.push(format!("changed: {name}"));
                } else if api_changed || a.calls != b.calls || a.indirect != b.indirect {
                    lines.push(format!("checked facts only: {name}"));
                } else {
                    continue;
                }
                if a.public != b.public {
                    lines.push(format!("  public: {} -> {}", a.public, b.public));
                }
                if a.generic_arity != b.generic_arity {
                    lines.push(format!(
                        "  generic arity: {} -> {}",
                        a.generic_arity, b.generic_arity
                    ));
                }
                if a.signature != b.signature {
                    lines.push("  signature changed".into());
                    parameter_changes(&a.signature, &b.signature, lines);
                    let (before, after) = (effects(a), effects(b));
                    if before != after {
                        lines.push(format!("  checked effects: {before} -> {after}"));
                    }
                }
                if a.contracts != b.contracts {
                    lines.push("  contracts changed".into());
                }
                if a.public && (!b.public || api_changed) {
                    lines.push(format!("  public API risk: {name}"));
                }
            }
            (Some(a), None) => {
                lines.push(format!("removed: {name} {}", effects(a)));
                if a.public {
                    lines.push(format!("  public API risk: {name} removed"));
                }
            }
            (None, Some(b)) => lines.push(format!("added: {name} {}", effects(b))),
            (None, None) => unreachable!(),
        }
        edits.insert(name.as_str());
    }
    if edits.is_empty() {
        lines.push("No function edits".into());
    } else {
        let old = callers(base, &edits);
        let new = callers(candidate, &edits);
        lines.push("Possible callers via checked direct calls:".into());
        if old.is_empty() && new.is_empty() {
            lines.push("  none found".into());
        }
        for edge @ (caller, callee) in old.union(&new) {
            let side = if !old.contains(edge) {
                "candidate"
            } else if !new.contains(edge) {
                "base"
            } else {
                "both"
            };
            lines.push(format!("  {caller} -> {callee} [{side}]"));
        }
    }
    for (side, functions) in [("base", base), ("candidate", candidate)] {
        for (name, info) in functions {
            if info.indirect {
                lines.push(format!("Indirect targets unresolved in {name} [{side}]"));
            }
        }
    }
}

fn observe(
    compiled: &Compilation<Functions>,
    args: &[&str],
    limits: AdmissionLimits,
    machine: MachineLimits,
) -> Result<(SemanticObservation, String), String> {
    let mut budget = AdmissionBudget::new(limits);
    let signature = super::entry_signature(&compiled.program)?;
    let input = super::admit_input(
        &compiled.program,
        signature,
        args,
        machine,
        false,
        &mut budget,
    )?;
    let observation = super::interpret(&compiled.graph, &compiled.program, input, &mut budget)?;
    let result = match observation.outcome() {
        Some(Outcome::Panic(info)) => format!("panic {:?}", info.payload()),
        Some(Outcome::Return(value)) => {
            let mut text = String::new();
            super::display::render(value, &compiled.display_names, true, &mut text)?;
            text
        }
        _ => super::render_outcome(
            &observation,
            &compiled.display_names,
            &compiled.instance_names,
            false,
        )?,
    };
    Ok((observation, result))
}

pub(super) fn report(
    base: &Path,
    candidate: &Path,
    cases: &[Vec<String>],
    limits: AdmissionLimits,
    machine: MachineLimits,
    workers: NonZeroUsize,
) -> Result<(), String> {
    let base =
        load(base, limits, workers).map_err(|e| format!("impact unavailable (base): {e}"))?;
    let candidate = load(candidate, limits, workers)
        .map_err(|e| format!("impact unavailable (candidate): {e}"))?;
    let interface = if base.interface.fingerprint() == candidate.interface.fingerprint() {
        "unchanged"
    } else {
        "changed"
    };
    let mut lines = vec![
        format!("Checked function comparison (single module), public interface: {interface}"),
        "Caller analysis excludes dependencies through constants, types and indirect calls.".into(),
    ];
    describe(&base.semantic, &candidate.semantic, &mut lines);
    let generics = base
        .generic_copies
        .keys()
        .chain(candidate.generic_copies.keys())
        .collect::<BTreeSet<_>>();
    for name in generics {
        let old = base.generic_copies.get(name).copied().unwrap_or_default();
        let new = candidate
            .generic_copies
            .get(name)
            .copied()
            .unwrap_or_default();
        if old != new {
            lines.push(format!("generic copies: {name}: {old} -> {new}"));
        }
    }
    if cases.is_empty() {
        lines.push("No cases supplied. Behavior untested.".into());
    } else {
        if super::entry_signature(&base.program)? != super::entry_signature(&candidate.program)? {
            return Err("cannot compare cases with different entry signatures".into());
        }
        lines.push(
            "Observed returns or panic payloads for supplied cases only (reference and SSA agree):"
                .into(),
        );
    }
    for (index, case) in cases.iter().enumerate() {
        let args = case.iter().map(String::as_str).collect::<Vec<_>>();
        let run = |side, compiled| {
            observe(compiled, &args, limits, machine)
                .map_err(|e| format!("case {} ({side}): {e}", index + 1))
        };
        let (a, before) = run("base", &base)?;
        let (b, after) = run("candidate", &candidate)?;
        let equal = match (a.outcome(), b.outcome()) {
            (Some(Outcome::Panic(a)), Some(Outcome::Panic(b))) => a.payload() == b.payload(),
            (Some(Outcome::Return(a)), Some(Outcome::Return(b))) => language_equal(a, b),
            _ => false,
        };
        let status = if equal { "unchanged" } else { "changed" };
        let args = args
            .iter()
            .map(|s| s.escape_debug().to_string())
            .collect::<Vec<_>>()
            .join(", ");
        lines.push(format!("main({args}): {before} -> {after} [{status}]"));
    }
    // No partial evidence if a later case fails admission or hits a limit.
    println!("{}", lines.join("\n"));
    Ok(())
}
