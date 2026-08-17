#![forbid(unsafe_code)]

use std::{
    env,
    error::Error,
    fmt, fs,
    fs::OpenOptions,
    io::Write,
    path::{Path, PathBuf},
};

use anvl_change::{
    ApplicationReceipt, ApprovalGrant, ChangeClass, ChangeMode, ChangeTask, Proposal,
    ValidationReceipt, apply, approve, propose, replay, validate,
};

const CAPABILITY: &str = "workspace.write:task.anvl";

#[derive(Debug)]
struct CliError(String);

impl fmt::Display for CliError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Error for CliError {}

fn main() {
    if let Err(error) = run() {
        eprintln!("anvl: {error}");
        std::process::exit(2);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let mut arguments = env::args().skip(1);
    require(&mut arguments, "change")?;
    let command = next(&mut arguments, "change command")?;
    match command.as_str() {
        "propose" => command_propose(&mut arguments)?,
        "validate" => command_validate(&mut arguments)?,
        "approve" => command_approve(&mut arguments)?,
        "apply" => command_apply(&mut arguments)?,
        "replay" => command_replay(&mut arguments)?,
        "review" => command_review(&mut arguments)?,
        "inspect" => command_inspect(&mut arguments)?,
        "context" => command_context(&mut arguments)?,
        _ => return Err(CliError(format!("unknown change command: {command}")).into()),
    }
    if let Some(extra) = arguments.next() {
        return Err(CliError(format!("unexpected argument: {extra}")).into());
    }
    Ok(())
}

fn command_propose(arguments: &mut impl Iterator<Item = String>) -> Result<(), Box<dyn Error>> {
    let mode = parse_mode(&next(arguments, "mode")?)?;
    let class = parse_class(&next(arguments, "change class")?)?;
    let expected = number::<u8>(&next(arguments, "expected u8")?, "expected u8")?;
    let workspace_version =
        number::<u64>(&next(arguments, "workspace version")?, "workspace version")?;
    let task_id = next(arguments, "task id")?;
    let task = ChangeTask::new(&task_id, class, expected)?;
    let base = path(arguments, "base source")?;
    let candidate = path(arguments, "candidate source")?;
    let proposer = next(arguments, "proposer")?;
    let output = path(arguments, "proposal output")?;
    let proposal = propose(
        &task,
        mode,
        workspace_version,
        &fs::read(base)?,
        &fs::read(candidate)?,
        &proposer,
        [CAPABILITY],
    )?;
    write_new(&output, &proposal.encode_private())?;
    println!("proposal {} task {task_id}", proposal.id());
    Ok(())
}

fn command_validate(arguments: &mut impl Iterator<Item = String>) -> Result<(), Box<dyn Error>> {
    let task = task(arguments)?;
    let workspace_version =
        number::<u64>(&next(arguments, "workspace version")?, "workspace version")?;
    let base = path(arguments, "base source")?;
    let proposal_path = path(arguments, "proposal")?;
    let budget = number(&next(arguments, "budget")?, "budget")?;
    let output = path(arguments, "validation output")?;
    let proposal = Proposal::decode_private(&fs::read(proposal_path)?)?;
    let receipt = validate(
        &task,
        workspace_version,
        &fs::read(base)?,
        &proposal,
        budget,
    )?;
    write_new(&output, &receipt.encode_private())?;
    println!(
        "validation {} complete={} accepted={} reason={}",
        receipt.id(),
        receipt.complete(),
        receipt.accepted(),
        receipt.reason()
    );
    if !receipt.accepted() {
        return Err(CliError(format!("validation rejected: {}", receipt.reason())).into());
    }
    Ok(())
}

fn command_approve(arguments: &mut impl Iterator<Item = String>) -> Result<(), Box<dyn Error>> {
    let proposal = Proposal::decode_private(&fs::read(path(arguments, "proposal")?)?)?;
    let validation = ValidationReceipt::decode_private(&fs::read(path(arguments, "validation")?)?)?;
    let approver = next(arguments, "approver")?;
    let output = path(arguments, "approval output")?;
    let approval = approve(&proposal, &validation, &approver, [CAPABILITY])?;
    write_new(&output, &approval.encode_private())?;
    println!(
        "approval {} approver {}",
        approval.id(),
        approval.approver()
    );
    Ok(())
}

fn command_apply(arguments: &mut impl Iterator<Item = String>) -> Result<(), Box<dyn Error>> {
    let base = fs::read(path(arguments, "base source")?)?;
    let proposal = Proposal::decode_private(&fs::read(path(arguments, "proposal")?)?)?;
    let validation = ValidationReceipt::decode_private(&fs::read(path(arguments, "validation")?)?)?;
    let approval = ApprovalGrant::decode_private(&fs::read(path(arguments, "approval")?)?)?;
    let output = path(arguments, "output generation")?;
    let receipt_output = path(arguments, "application receipt output")?;
    if receipt_output.try_exists()? {
        return Err(CliError("application receipt output already exists".into()).into());
    }
    let receipt = apply(&base, &proposal, &validation, &approval, &output)?;
    write_new(&receipt_output, &receipt.encode_private())?;
    println!("application {} complete", receipt.id());
    Ok(())
}

fn command_replay(arguments: &mut impl Iterator<Item = String>) -> Result<(), Box<dyn Error>> {
    let task = task(arguments)?;
    let base = fs::read(path(arguments, "base source")?)?;
    let proposal = Proposal::decode_private(&fs::read(path(arguments, "proposal")?)?)?;
    let validation = ValidationReceipt::decode_private(&fs::read(path(arguments, "validation")?)?)?;
    let approval = ApprovalGrant::decode_private(&fs::read(path(arguments, "approval")?)?)?;
    let application =
        ApplicationReceipt::decode_private(&fs::read(path(arguments, "application")?)?)?;
    println!(
        "{}",
        replay(
            &task,
            &base,
            &proposal,
            &validation,
            &approval,
            &application,
        )?
    );
    Ok(())
}

fn command_inspect(arguments: &mut impl Iterator<Item = String>) -> Result<(), Box<dyn Error>> {
    let record = fs::read(path(arguments, "record")?)?;
    let stage = record
        .get(8)
        .copied()
        .ok_or_else(|| CliError("invalid record".into()))?;
    match stage {
        1 => {
            let proposal = Proposal::decode_private(&record)?;
            println!(
                "proposal {} mode={:?} candidate_bytes={}",
                proposal.id(),
                proposal.mode(),
                proposal.candidate().len()
            );
        }
        2 => {
            let validation = ValidationReceipt::decode_private(&record)?;
            println!(
                "validation {} complete={} accepted={} reason={} context_bytes={} semantic_nodes={} runtime_transitions={}",
                validation.id(),
                validation.complete(),
                validation.accepted(),
                validation.reason(),
                validation.context_bytes(),
                validation.semantic_nodes(),
                validation.runtime_transitions()
            );
        }
        3 => {
            let approval = ApprovalGrant::decode_private(&record)?;
            println!(
                "approval {} approver={}",
                approval.id(),
                approval.approver()
            );
        }
        4 => {
            let application = ApplicationReceipt::decode_private(&record)?;
            println!(
                "application {} complete={}",
                application.id(),
                application.complete()
            );
        }
        _ => return Err(CliError("unknown private record stage".into()).into()),
    }
    Ok(())
}

fn command_review(arguments: &mut impl Iterator<Item = String>) -> Result<(), Box<dyn Error>> {
    let proposal = Proposal::decode_private(&fs::read(path(arguments, "proposal")?)?)?;
    let validation = ValidationReceipt::decode_private(&fs::read(path(arguments, "validation")?)?)?;
    if validation.proposal_id() != proposal.id() {
        return Err(
            CliError("proposal and validation do not belong to the same change".into()).into(),
        );
    }
    let source = std::str::from_utf8(proposal.candidate())?;
    let context = validation
        .context_hash()
        .map_or_else(|| "none".into(), |hash| hash.to_string());
    let additional_context_bytes = validation
        .context_bytes()
        .saturating_sub(proposal.candidate().len());
    println!(
        "VALIDATION {} complete={} accepted={} reason={} observed={}",
        validation.id(),
        validation.complete(),
        validation.accepted(),
        validation.reason(),
        validation
            .observed_value()
            .map_or_else(|| "none".into(), |value| value.to_string())
    );
    println!("SOURCE\n{source}");
    println!(
        "EVIDENCE context={context} context_bytes={} additional_context_bytes={} semantic_nodes={} runtime_transitions={}",
        validation.context_bytes(),
        additional_context_bytes,
        validation.semantic_nodes(),
        validation.runtime_transitions()
    );
    for requirement in validation.capability_requirements() {
        println!(
            "AUTHORITY required_capability={} cause={}",
            requirement.capability(),
            requirement.cause()
        );
    }
    Ok(())
}

fn command_context(arguments: &mut impl Iterator<Item = String>) -> Result<(), Box<dyn Error>> {
    let validation = ValidationReceipt::decode_private(&fs::read(path(arguments, "validation")?)?)?;
    let context = std::str::from_utf8(validation.context())?;
    print!("{context}");
    Ok(())
}

fn task(arguments: &mut impl Iterator<Item = String>) -> Result<ChangeTask, Box<dyn Error>> {
    let class = parse_class(&next(arguments, "change class")?)?;
    let expected = number::<u8>(&next(arguments, "expected u8")?, "expected u8")?;
    let id = next(arguments, "task id")?;
    Ok(ChangeTask::new(&id, class, expected)?)
}

fn parse_mode(value: &str) -> Result<ChangeMode, Box<dyn Error>> {
    match value {
        "text" => Ok(ChangeMode::TextPatch),
        "semantic" => Ok(ChangeMode::SemanticCapsule),
        _ => Err(CliError(format!("unknown mode: {value}")).into()),
    }
}

fn parse_class(value: &str) -> Result<ChangeClass, Box<dyn Error>> {
    match value {
        "repair" => Ok(ChangeClass::DiagnosticRepair),
        "refactor" => Ok(ChangeClass::SemanticsPreservingRefactor),
        "hole" => Ok(ChangeClass::TypedHole),
        _ => Err(CliError(format!("unknown class: {value}")).into()),
    }
}

fn next(
    arguments: &mut impl Iterator<Item = String>,
    description: &str,
) -> Result<String, Box<dyn Error>> {
    arguments
        .next()
        .ok_or_else(|| CliError(format!("missing {description}")).into())
}

fn require(
    arguments: &mut impl Iterator<Item = String>,
    expected: &str,
) -> Result<(), Box<dyn Error>> {
    let actual = next(arguments, expected)?;
    if actual != expected {
        return Err(CliError(format!("expected {expected}, found {actual}")).into());
    }
    Ok(())
}

fn number<T: std::str::FromStr>(value: &str, description: &str) -> Result<T, Box<dyn Error>> {
    value
        .parse()
        .map_err(|_| CliError(format!("invalid {description}: {value}")).into())
}

fn path(
    arguments: &mut impl Iterator<Item = String>,
    description: &str,
) -> Result<PathBuf, Box<dyn Error>> {
    Ok(PathBuf::from(next(arguments, description)?))
}

fn write_new(path: &Path, bytes: &[u8]) -> Result<(), Box<dyn Error>> {
    let mut file = OpenOptions::new().create_new(true).write(true).open(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}
