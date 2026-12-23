//! Bounded source tests through the ordinary reference and checked SSA interpreters.
use super::{
    AdmissionBudget, AdmissionLimits, CanonicalType, CompilationLimits, ParameterMode,
    PrimitiveType, SsaType, TargetPointerWidth,
};
use anvl_runtime::{Outcome, PanicPayload, RuntimeValue};
use serde::Serialize;
use serde_json::json;
use std::{
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
};

const MAX_CASES: usize = 256;
const MAX_ENTRIES: usize = 4096;

struct Plan<'a> {
    mode: &'static str,
    domain: &'static str,
    filter: Option<&'a str>,
    seed: Option<u64>,
    alphabet: Option<&'a str>,
    depth: Option<usize>,
    replay: bool,
    inputs: Vec<String>,
}

fn property(seed: u64) -> Vec<String> {
    // Keep boundaries first. Shuffle the remaining bytes with a reproducible seed.
    let edges = [0, 1, 127, 128, 254, 255];
    let mut rest: Vec<_> = (0..=u8::MAX).filter(|x| !edges.contains(x)).collect();
    let mut state = seed;
    for i in (1..rest.len()).rev() {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        rest.swap(i, (state >> 32) as usize % (i + 1));
    }
    edges
        .into_iter()
        .chain(rest)
        .take(32)
        .map(|x| x.to_string())
        .collect()
}

fn model(alphabet: &str, depth: usize) -> Result<Vec<String>, String> {
    if alphabet.is_empty()
        || alphabet.len() > 52
        || !alphabet.bytes().all(|b| b.is_ascii_alphabetic())
        || alphabet
            .bytes()
            .enumerate()
            .any(|(i, b)| alphabet.as_bytes()[..i].contains(&b))
    {
        return Err("--model needs distinct ASCII letters".into());
    }
    if !(1..=8).contains(&depth) {
        return Err("--depth must be 1..8".into());
    }
    let mut total = 1;
    for _ in 0..depth {
        total = 1 + total * alphabet.len();
        if total > MAX_CASES {
            return Err(
                "model exceeds 256 traces including empty. Reduce --depth or the alphabet".into(),
            );
        }
    }
    let mut traces = vec![String::new()];
    let mut parent = 0;
    while traces.len() < total {
        for letter in alphabet.chars() {
            let mut next = traces[parent].clone();
            next.push(letter);
            traces.push(next);
        }
        parent += 1;
    }
    Ok(traces)
}

fn decimal<T: std::str::FromStr>(value: &str, flag: &str) -> Result<T, String> {
    if !value.is_empty()
        && value.bytes().all(|b| b.is_ascii_digit())
        && let Ok(n) = value.parse()
    {
        return Ok(n);
    }
    Err(format!("{flag} needs an unsigned decimal integer in range"))
}

fn parse<'a>(command: &str, options: &[&'a str]) -> Result<Plan<'a>, String> {
    let verify = command == "verify";
    let mut sample = false;
    let (mut filter, mut seed, mut alphabet, mut depth, mut replay) =
        (None, None, None, None, None);
    let mut seen = std::collections::BTreeSet::new();
    let mut args = options.iter().copied();
    while let Some(flag) = args.next() {
        if !seen.insert(flag) {
            return Err(format!("duplicate option {flag}"));
        }
        if flag == "--json" {
            continue;
        }
        if verify {
            return Err("verify accepts only FILE.anvl and --json".into());
        }
        let mut value = || {
            args.next()
                .filter(|v| !v.starts_with("--"))
                .ok_or_else(|| format!("missing value for {flag}"))
        };
        match flag {
            "--property" => sample = true,
            "--filter" => filter = Some(value()?),
            "--model" => alphabet = Some(value()?),
            "--depth" => depth = Some(decimal::<usize>(value()?, flag)?),
            "--seed" => seed = Some(decimal::<u64>(value()?, flag)?),
            "--replay" => replay = Some(value()?),
            _ => {
                return Err(format!(
                    "unexpected test argument {flag:?}. Use --filter, --property or --model"
                ));
            }
        }
    }
    if sample && alphabet.is_some() {
        return Err("choose either --property or --model".into());
    }
    if filter.is_some() && (sample || alphabet.is_some() || filter == Some("")) {
        return Err("--filter needs a nonempty substring and ordinary tests".into());
    }
    if !sample && seed.is_some() {
        return Err("--seed requires --property".into());
    }
    if alphabet.is_some() != depth.is_some() {
        return Err("use --model LETTERS with --depth 1..8".into());
    }
    let (mode, mut domain, mut inputs) = if verify {
        (
            "verify",
            "all u8 values 0..255",
            (0..=u8::MAX).map(|n| n.to_string()).collect(),
        )
    } else if sample {
        (
            "property",
            "32 distinct u8 samples",
            property(*seed.get_or_insert(0)),
        )
    } else if let (Some(letters), Some(n)) = (alphabet, depth) {
        (
            "model",
            "traces from empty through depth",
            model(letters, n)?,
        )
    } else {
        ("test", "main()", vec![String::new()])
    };
    if let Some(input) = replay {
        let witness = if sample {
            decimal::<u8>(input, "--replay")
                .map_err(|_| "--replay requires a byte in 0..255")?
                .to_string()
        } else if alphabet.is_some() {
            if !inputs.iter().any(|s| s == input) {
                return Err("--replay trace is outside the model alphabet or depth".into());
            }
            input.to_owned()
        } else {
            return Err("--replay requires --property or --model".into());
        };
        domain = if sample {
            "one u8 replay"
        } else {
            "one trace replay"
        };
        inputs = vec![witness];
    }
    Ok(Plan {
        mode,
        domain,
        filter,
        seed,
        alphabet,
        depth,
        replay: replay.is_some(),
        inputs,
    })
}

fn link(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        // Also exclude junctions and other Windows reparse points.
        meta.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    meta.is_symlink()
}

fn discover(path: &Path, plan: &Plan<'_>) -> Result<Vec<PathBuf>, String> {
    let io = |err: std::io::Error| format!("cannot inspect test path: {err}");
    let mut parts = PathBuf::new();
    for part in path.components() {
        parts.push(part);
        if matches!(part, std::path::Component::Normal(_))
            && link(&parts.symlink_metadata().map_err(io)?)
        {
            return Err("use a test path without symbolic links or junctions".into());
        }
    }
    let selected = |p: &Path| {
        p.file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.contains(plan.filter.unwrap_or("")))
    };
    let meta = path.symlink_metadata().map_err(io)?;
    let mut files = Vec::new();
    if meta.is_file() && path.extension().is_some_and(|e| e == "anvl") {
        if selected(path) {
            files.push(path.to_owned());
        }
    } else if meta.is_dir() && plan.mode == "test" {
        for (i, entry) in fs::read_dir(path).map_err(io)?.enumerate() {
            if i == MAX_ENTRIES {
                return Err("more than 4096 directory entries. Select a smaller directory".into());
            }
            let entry = entry.map_err(io)?;
            let name = entry.file_name();
            let name = name
                .to_str()
                .ok_or("test directory contains a non-UTF-8 filename")?;
            if !name.ends_with("_test.anvl") || !selected(&entry.path()) {
                continue;
            }
            let info = entry.path().symlink_metadata().map_err(io)?;
            if info.is_file() && !link(&info) {
                if files.len() == MAX_CASES {
                    return Err("more than 256 tests. Narrow --filter".into());
                }
                files.push(entry.path());
            }
        }
        files.sort();
    } else {
        return Err("expected a regular .anvl file or a directory for ordinary tests".into());
    }
    if files.is_empty() {
        return Err("no matching tests. Check --filter or use *_test.anvl filenames".into());
    }
    Ok(files)
}

#[derive(Clone, PartialEq)]
enum Failure {
    False,
    Panic(PanicPayload),
}

#[derive(Serialize)]
struct Witness {
    kind: &'static str,
    payload: Option<String>,
    original: Option<String>,
    minimal: Option<String>,
    replay_args: Vec<String>,
}

#[derive(Default, Serialize)]
struct Row {
    #[serde(skip_serializing_if = "Option::is_none")]
    reused: Option<bool>,
    status: &'static str,
    file: String,
    passed: usize,
    failed: usize,
    shrink_checks: usize,
    witness: Option<Witness>,
    error: Option<String>,
}

type Verdict = Result<Option<Failure>, String>;

fn shrink(
    original: u8,
    failure: &Failure,
    checks: &mut usize,
    mut run: impl FnMut(&str) -> Verdict,
) -> Result<u8, String> {
    for value in 0..original {
        *checks += 1;
        if run(&value.to_string())?.as_ref() == Some(failure) {
            return Ok(value);
        }
    }
    Ok(original)
}

fn witness(plan: &Plan<'_>, input: &str, failure: &Failure) -> Witness {
    let (kind, payload) = match failure {
        Failure::False => ("false", None),
        Failure::Panic(info) => ("panic", Some(format!("{info:?}"))),
    };
    let generated = plan.mode != "test";
    let mut replay_args = match (plan.alphabet, plan.depth) {
        (Some(letters), Some(depth)) => vec![
            "--model".into(),
            letters.into(),
            "--depth".into(),
            depth.to_string(),
        ],
        _ if generated => vec!["--property".into()],
        _ => vec![],
    };
    if generated {
        replay_args.extend(["--replay".to_owned(), input.to_owned()]);
    }
    Witness {
        kind,
        payload,
        original: generated.then(|| input.to_owned()),
        minimal: None,
        replay_args,
    }
}

fn evaluate(
    plan: &Plan<'_>,
    row: &mut Row,
    mut run: impl FnMut(&str) -> Verdict,
) -> Result<(), String> {
    let mut first = None;
    for input in &plan.inputs {
        match run(input) {
            Ok(None) => row.passed += 1,
            Ok(Some(reason)) => {
                row.failed += 1;
                if first.is_none() {
                    row.witness = Some(witness(plan, input, &reason));
                    first = Some((input, reason));
                }
            }
            Err(error) => return Err(format!("incomplete at input {input:?}: {error}")),
        }
    }
    if !plan.replay
        && plan.mode != "test"
        && let (Some((input, failure)), Some(w)) = (first, &mut row.witness)
    {
        // Verification and model inputs are already in minimal-witness order.
        let minimal = if plan.mode == "property" {
            let original = decimal::<u8>(input, "property input")?;
            shrink(original, &failure, &mut row.shrink_checks, run)?.to_string()
        } else {
            input.to_owned()
        };
        if let Some(arg) = w.replay_args.last_mut() {
            arg.clone_from(&minimal);
        }
        w.minimal = Some(minimal);
    }
    Ok(())
}

fn read_test(path: &Path) -> Result<Vec<u8>, String> {
    // Other files may have been compiled since discovery.
    let meta = path
        .symlink_metadata()
        .map_err(|e| format!("cannot inspect source: {e}"))?;
    if !meta.is_file() || link(&meta) {
        return Err("expected a regular source file without a symbolic link".into());
    }
    super::read_source(path)
}

fn check_file(
    bytes: &[u8],
    plan: &Plan<'_>,
    row: &mut Row,
    executed: &mut usize,
) -> Result<bool, String> {
    let [nodes, instantiations, depth] = super::DEFAULT_ADMISSION;
    let limits =
        AdmissionLimits::new(nodes, instantiations, depth).ok_or("invalid CLI admission limits")?;
    let mut budget = AdmissionBudget::new(limits);
    let mut diagnostic = None;
    let compiled = anvl_elaborate::compile_source_with_profile_and_workers(
        bytes,
        TargetPointerWidth::W64,
        &mut budget,
        CompilationLimits::ordinary_programs(),
        &mut diagnostic,
        std::thread::available_parallelism().unwrap_or(std::num::NonZeroUsize::MIN),
    )
    .map_err(|error| super::source_error(error, diagnostic, bytes, Path::new(&row.file)))?;
    let program = &compiled.program;
    let signature = super::entry_signature(program)?;
    let primitive = |ty| SsaType::Language(CanonicalType::Primitive(ty));
    let (params, expected) = match plan.mode {
        "test" => (vec![], "main() -> bool"),
        "model" => (
            vec![primitive(PrimitiveType::Text)],
            "main(trace: text) -> bool",
        ),
        _ => (vec![primitive(PrimitiveType::U8)], "main(x: u8) -> bool"),
    };
    if signature.result() != &primitive(PrimitiveType::Bool)
        || signature.parameters() != params.as_slice()
        || signature
            .parameter_modes()
            .iter()
            .any(|mode| *mode != ParameterMode::Read)
    {
        return Err(format!(
            "{} expects {expected} with read-only parameters",
            plan.mode
        ));
    }
    evaluate(plan, row, |input| {
        // Ordinary tests share compilation and execution admission like run.
        // Generated observations each get fresh I/O admission like impact cases.
        let mut case = AdmissionBudget::new(limits);
        let admission = if plan.mode == "test" {
            &mut budget
        } else {
            &mut case
        };
        let args = [input];
        let values = if plan.mode == "test" {
            &[][..]
        } else {
            &args[..]
        };
        let input = super::admit_input(
            program,
            signature,
            values,
            super::runtime::limits(),
            false,
            admission,
        )?;
        *executed += 1;
        let observation = super::interpret(&compiled.graph, program, input, admission)
            .map_err(|error| {
                if error.contains("raise --") {
                    format!("{error}. Limit flags apply only when reproducing with anvl run. test and verify use fixed limits")
                } else {
                    error
                }
            })?;
        match observation.outcome() {
            Some(Outcome::Return(RuntimeValue::Bool(true))) => Ok(None),
            Some(Outcome::Return(RuntimeValue::Bool(false))) => Ok(Some(Failure::False)),
            Some(Outcome::Panic(info)) => Ok(Some(Failure::Panic(info.payload().clone()))),
            Some(Outcome::ResourceAbort(reason)) => Err(format!("resource exhausted: {reason:?}")),
            _ => Err("no complete boolean outcome".into()),
        }
    })?;
    // Only session rows are candidates. Include all verified callees, even
    // indirect ones, and reject unknown effects by default (Decision 0052).
    use anvl_type::Effect;
    Ok(row.reused.is_some()
        && program.functions().iter().all(|f| {
            f.function()
                .declared_effects()
                .iter()
                .all(|effect| matches!(effect, Effect::Panic | Effect::Alloc))
        }))
}

fn status(incomplete: bool, failed: usize) -> &'static str {
    if incomplete {
        "incomplete"
    } else if failed != 0 {
        "fail"
    } else {
        "pass"
    }
}

// The only reusable outcome is one complete true result. Any other fresh
// outcome, including an admission error, disproves a matching cached pass.
fn observe(
    plan: &Plan<'_>,
    row: &mut Row,
    source: Result<Vec<u8>, String>,
    previous: Option<&[u8]>,
    verify: bool,
    executed: &mut usize,
) -> Result<Option<Vec<u8>>, String> {
    let hit = matches!((previous, source.as_deref()), (Some(old), Ok(bytes)) if old == bytes);
    if let Some(reused) = &mut row.reused {
        *reused = hit;
    }
    if hit && !verify {
        row.passed = 1;
        row.status = "pass";
        return Ok(source.ok());
    }
    let mut retain = None;
    row.error = source
        .and_then(|bytes| {
            if check_file(&bytes, plan, row, executed)? && row.passed == 1 && row.failed == 0 {
                retain = Some(bytes);
            }
            Ok(())
        })
        .err()
        .map(|error| {
            if row.shrink_checks > 0 {
                format!("shrinking incomplete: {error}")
            } else {
                error
            }
        });
    row.status = status(row.error.is_some(), row.failed);
    if hit && retain.is_none() {
        let reason = row
            .error
            .as_deref()
            .or_else(|| row.witness.as_ref().map(|w| w.kind))
            .unwrap_or("ineligible result");
        return Err(format!(
            "test reuse mismatch for {}: cached pass, fresh {reason}",
            row.file
        ));
    }
    Ok(retain)
}

// The ordinary compiler accepts one source and no imports. If external
// dependencies become possible, their identities must join this key.
#[derive(Default)]
pub(super) struct Session {
    passes: std::collections::BTreeMap<OsString, Box<[u8]>>,
}

impl Session {
    pub(super) fn run(&mut self, path: &Path, verify: bool) -> Result<serde_json::Value, String> {
        let plan = parse("test", &[])?;
        let (rows, executed) = collect(path, &plan, Some(self), verify)?;
        let reused = rows.iter().filter(|r| r.reused == Some(true)).count();
        let (passed, failed, incomplete) = totals(&rows);
        Ok(json!({
            "version":1,"mode":"test","status":status(incomplete!=0,failed),
            "planned":rows.len(),"passed":passed,"failed":failed,"incomplete_files":incomplete,
            "executed":executed,"reused":reused,"compared":if verify {reused} else {0},
            "results":rows,
        }))
    }
}

fn collect(
    path: &Path,
    plan: &Plan<'_>,
    mut session: Option<&mut Session>,
    verify: bool,
) -> Result<(Vec<Row>, usize), String> {
    // Take before discovery so errors and comparison failures discard history.
    let mut previous = session
        .as_deref_mut()
        .map(std::mem::take)
        .unwrap_or_default()
        .passes;
    if path.to_str().is_none() {
        return Err("test paths and options must be UTF-8".into());
    }
    let paths = discover(path, plan)?;
    let mut next = Session::default();
    // Account for both old and new keys and snapshots during replacement.
    // A deleted file can cost a miss here, but never survives the request.
    let mut room = CompilationLimits::ordinary_programs().max_source_bytes;
    for (key, bytes) in &previous {
        room -= key.len() + bytes.len();
    }
    let mut executed = 0;
    let mut rows = Vec::new();
    for path in paths {
        let file = path
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or("expected UTF-8 filename")?
            .to_owned();
        let mut row = Row {
            file,
            reused: session.as_ref().map(|_| false),
            ..Row::default()
        };
        let old = previous.remove(path.as_os_str());
        let retain = observe(
            plan,
            &mut row,
            read_test(&path),
            old.as_deref(),
            verify,
            &mut executed,
        )?;
        if let Some(bytes) = old {
            room += path.as_os_str().len() + bytes.len();
        }
        if let Some(bytes) = retain {
            let size = path.as_os_str().len() + bytes.len();
            if size <= room {
                room -= size;
                next.passes
                    .insert(path.into_os_string(), bytes.into_boxed_slice());
            }
        }
        rows.push(row);
    }
    if let Some(session) = session
        && rows.iter().all(|row| row.error.is_none())
    {
        *session = next;
    }
    Ok((rows, executed))
}

fn totals(rows: &[Row]) -> (usize, usize, usize) {
    let passed = rows.iter().map(|r| r.passed).sum();
    let failed = rows.iter().map(|r| r.failed).sum();
    let incomplete = rows.iter().filter(|r| r.error.is_some()).count();
    (passed, failed, incomplete)
}

fn suite(command: &str, args: &[&str], json_output: bool) -> Result<bool, String> {
    let (&name, options) = args
        .split_first()
        .filter(|(path, _)| !path.is_empty() && !path.starts_with("--"))
        .ok_or_else(|| format!("{command} requires a path before options"))?;
    let plan = parse(command, options)?;
    let (rows, _) = collect(Path::new(name), &plan, None, false)?;
    let (passed, failed, incomplete) = totals(&rows);
    let result = status(incomplete != 0, failed);
    let replay = plan.replay.then(|| plan.inputs[0].as_str());
    let planned = plan.inputs.len() * rows.len();
    if json_output {
        println!(
            "{}",
            json!({
                "version":1,"mode":plan.mode,"status":result,"domain":plan.domain,
                "seed":plan.seed,"alphabet":plan.alphabet,"depth":plan.depth,
                "replay":plan.replay,"replay_input":replay,
                "planned":planned,"passed":passed,"failed":failed,"incomplete_files":incomplete,
                "results":rows,
            })
        );
    } else {
        print!("{} ({})", plan.mode, plan.domain);
        if let Some(seed) = plan.seed {
            print!(" seed={seed}");
        }
        if let (Some(letters), Some(depth)) = (plan.alphabet, plan.depth) {
            print!(" alphabet={letters} depth={depth}");
        }
        if let Some(value) = replay {
            print!(" replay={value:?}");
        }
        println!();
        for row in &rows {
            println!(
                "{} {:?}: {} passed, {} failed",
                row.status, row.file, row.passed, row.failed
            );
            if let Some(w) = &row.witness {
                println!("  {} {}", w.kind, w.payload.as_deref().unwrap_or_default());
                if let Some(original) = &w.original {
                    println!(
                        "  original={original:?}, shrink checks={}",
                        row.shrink_checks
                    );
                    if let Some(minimal) = &w.minimal {
                        println!("  minimal={minimal:?}");
                    }
                    print!("  replay options for anvl test FILE.anvl:");
                    for a in &w.replay_args {
                        print!(" {}", if a.is_empty() { "\"\"" } else { a });
                    }
                    println!();
                }
            }
            if let Some(message) = &row.error {
                println!("  {message}");
            }
        }
        println!(
            "{result}: {planned} planned, {passed} passed, {failed} failed, {incomplete} incomplete files"
        );
    }
    Ok(result == "pass")
}

pub(super) fn run(command: &str, arguments: impl Iterator<Item = OsString>) -> Result<(), String> {
    let args: Vec<_> = arguments.collect();
    let json_output = args.iter().any(|a| a == "--json");
    let result = args
        .iter()
        .map(|arg| {
            arg.to_str()
                .ok_or_else(|| "test paths and options must be UTF-8".to_owned())
        })
        .collect::<Result<Vec<_>, _>>()
        .and_then(|args| suite(command, &args, json_output));
    match result {
        Ok(true) => Ok(()),
        Ok(false) => Err(format!("{command} failed or incomplete")),
        Err(error) => {
            if json_output {
                let file = args
                    .first()
                    .and_then(|s| s.to_str())
                    .filter(|s| !s.starts_with("--"))
                    .and_then(|s| Path::new(s).file_name())
                    .and_then(|s| s.to_str());
                println!(
                    "{}",
                    json!({"version":1,"mode":command,"file":file,"status":"incomplete","error":error,
                    "planned":0,"passed":0,"failed":0,"incomplete_files":0,"results":[]})
                );
            }
            Err(error)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comparing_a_spurious_pass_rejects_the_fresh_false_result() {
        let plan = parse("test", &[]).unwrap();
        let bad = b"module main;\nfn main() -> bool !{} { false }\n";
        let mut executed = 0;
        let mut row = Row {
            file: "wrong.anvl".into(),
            reused: Some(false),
            ..Row::default()
        };
        let result = observe(
            &plan,
            &mut row,
            Ok(bad.to_vec()),
            Some(bad),
            true,
            &mut executed,
        );
        assert_eq!(executed, 1);
        assert_eq!(row.failed, 1);
        assert_eq!(row.witness.unwrap().kind, "false");
        assert!(result.unwrap_err().contains("reuse mismatch"));
    }

    #[test]
    fn sample_is_seeded_distinct_and_includes_boundaries() {
        let sample = property(17);
        assert_eq!(sample, property(17));
        assert_ne!(sample, property(18));
        assert_eq!(sample.len(), 32);
        let bytes: std::collections::BTreeSet<_> =
            sample.iter().map(|v| v.parse::<u8>().unwrap()).collect();
        assert_eq!(bytes.len(), 32);
        for n in [0, 1, 127, 128, 254, 255] {
            assert!(bytes.contains(&n));
        }
    }

    #[test]
    fn model_includes_empty_and_breaks_ties_in_alphabet_order() {
        let plan = parse("test", &["--model", "BA", "--depth", "2"]).unwrap();
        assert_eq!(plan.inputs, ["", "B", "A", "BB", "BA", "AB", "AA"]);
        let mut row = Row::default();
        evaluate(&plan, &mut row, |x| {
            Ok((x == "BA" || x.starts_with('A')).then_some(Failure::False))
        })
        .unwrap();
        assert_eq!(row.witness.unwrap().minimal.as_deref(), Some("A"));
        assert_eq!(row.passed + row.failed, 7);
        assert_eq!(
            parse("test", &["--model", "ab", "--depth", "7"])
                .unwrap()
                .inputs
                .len(),
            255
        );
    }

    #[test]
    fn shrink_keeps_kind_and_payload_and_propagates_stops() {
        let failure = Failure::Panic(PanicPayload::Explicit("A".into()));
        let mut probes = 0;
        let found = shrink(8, &failure, &mut probes, |x| {
            Ok(match x {
                "0" => Some(Failure::False),
                "1" => Some(Failure::Panic(PanicPayload::Explicit("B".into()))),
                "3" => Some(failure.clone()),
                _ => None,
            })
        })
        .unwrap();
        assert_eq!((found, probes), (3, 4));
        assert_eq!(
            shrink(8, &Failure::False, &mut probes, |_| Ok(Some(
                Failure::False
            )))
            .unwrap(),
            0
        );
        let mut row = Row::default();
        let plan = parse("test", &["--property"]).unwrap();
        let mut calls = 0;
        let result = evaluate(&plan, &mut row, |x| {
            calls += 1;
            if calls > 32 {
                return Err("limit".into());
            }
            Ok((x == "255").then_some(Failure::False))
        });
        assert_eq!(result, Err("limit".into()));
        assert!(row.witness.unwrap().minimal.is_none());
        assert_eq!(calls, 33);
    }

    #[test]
    fn stop_after_a_failure_keeps_the_witness_without_attempting_to_shrink() {
        let mut row = Row::default();
        let plan = parse("test", &["--property"]).unwrap();
        let result = evaluate(&plan, &mut row, |x| match x {
            "0" => Ok(Some(Failure::False)),
            "1" => Err("engines disagree".into()),
            _ => panic!("continued past an incomplete result"),
        });
        assert_eq!(
            result.unwrap_err(),
            "incomplete at input \"1\": engines disagree"
        );
        assert_eq!((row.failed, row.shrink_checks), (1, 0));
        let witness = row.witness.unwrap();
        assert_eq!(witness.original.as_deref(), Some("0"));
        assert!(witness.minimal.is_none());
    }

    #[test]
    fn replay_is_one_case_and_verification_covers_the_whole_byte() {
        for args in [
            &["--property", "--replay", "42"][..],
            &["--model", "BA", "--depth", "2", "--replay", ""],
        ] {
            let plan = parse("test", args).unwrap();
            assert!(plan.replay);
            assert_eq!(plan.inputs.len(), 1);
            let mut row = Row::default();
            evaluate(&plan, &mut row, |_| Ok(Some(Failure::False))).unwrap();
            assert_eq!((row.failed, row.shrink_checks), (1, 0));
            assert!(row.witness.unwrap().minimal.is_none());
        }
        let plan = parse("verify", &[]).unwrap();
        let mut row = Row::default();
        let mut calls = 0;
        evaluate(&plan, &mut row, |x| {
            assert_eq!(x, calls.to_string());
            calls += 1;
            Ok((x == "1" || x == "255").then_some(Failure::False))
        })
        .unwrap();
        assert_eq!((calls, row.passed, row.failed), (256, 254, 2));
        assert_eq!(row.witness.unwrap().minimal.as_deref(), Some("1"));
    }

    #[test]
    fn reject_invalid_options_before_execution() {
        assert_eq!(
            parse("test", &["--model", "ab", "--depth", "8", "--replay", "a"])
                .err()
                .as_deref(),
            Some("model exceeds 256 traces including empty. Reduce --depth or the alphabet")
        );
        assert_eq!(
            parse("test", &["--json", "--json"]).err().as_deref(),
            Some("duplicate option --json")
        );
        for args in [
            &["--json", "--json"][..],
            &["--filter", ""],
            &["--seed", "3"],
            &["--property", "--property"],
            &["--model", "AA", "--depth", "2"],
            &["--model", "a1", "--depth", "1"],
            &["--model", "a", "--depth", "0"],
            &["--model", "a", "--depth", "9"],
            &["--model", "ab", "--depth", "8", "--replay", "a"],
            &["--model", "ab", "--depth", "1", "--replay", "aa"],
            &["--model", "ab", "--depth", "1", "--replay", "c"],
            &["--property", "--model", "a", "--depth", "2"],
            &["--property", "--replay", "256"],
            &["--property", "--seed", "-1"],
            &["--filter", "a", "--property"],
            &["--replay", "1"],
            &["--depth", "2"],
            &["--property", "--seed", "1", "--seed", "2"],
            &["--model", "a"],
            &["--bogus"],
        ] {
            assert!(parse("test", args).is_err(), "{args:?}");
        }
        assert!(parse("verify", &["--property"]).is_err());
    }
}
