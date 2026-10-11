//! Private invocation/source boundary. This module never opens the selected input.
#![forbid(unsafe_code)]

use anvl_runtime::{IntegerWidth, RuntimeValue, TargetPointerWidth};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvocationError;

#[derive(Debug)]
pub struct Invocation {
    input: PathBuf,
    human: bool,
    maximum_line: usize,
    maximum_depth: usize,
    maximum_service: usize,
    maximum_groups: usize,
    minimum: u8,
    filter: [u8; 256],
    filter_length: usize,
    enabled: bool,
}

impl Invocation {
    pub fn input(&self) -> &Path {
        &self.input
    }

    pub fn arguments(&self, target: TargetPointerWidth) -> Vec<RuntimeValue> {
        let width = match target {
            TargetPointerWidth::W32 => IntegerWidth::Pointer32,
            TargetPointerWidth::W64 => IntegerWidth::Pointer64,
        };
        vec![
            RuntimeValue::Bool(self.human),
            unsigned(width, self.maximum_line as u128),
            unsigned(width, self.maximum_depth as u128),
            unsigned(width, self.maximum_service as u128),
            unsigned(width, self.maximum_groups as u128),
            unsigned(IntegerWidth::W8, u128::from(self.minimum)),
            RuntimeValue::Array(
                self.filter
                    .iter()
                    .map(|byte| unsigned(IntegerWidth::W8, u128::from(*byte)))
                    .collect(),
            ),
            unsigned(width, self.filter_length as u128),
            RuntimeValue::Bool(self.enabled),
        ]
    }
}

/// Arguments exclude the executable name. Parsing has no I/O side effects.
pub fn parse_args(args: &[OsString]) -> Result<Invocation, InvocationError> {
    let args = args
        .iter()
        .map(|arg| {
            arg.to_str()
                .filter(|arg| !arg.contains('\0'))
                .ok_or(InvocationError)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut invocation = Invocation {
        input: PathBuf::new(),
        human: false,
        maximum_line: 65536,
        maximum_depth: 32,
        maximum_service: 256,
        maximum_groups: 4096,
        minimum: 0,
        filter: [0; 256],
        filter_length: 0,
        enabled: false,
    };
    let mut index = 0;
    let mut seen = 0_u8;
    while index < args.len() && args[index] != "--" {
        let option = args[index];
        let value = *args.get(index + 1).ok_or(InvocationError)?;
        let bit = match option {
            "--format" => 1,
            "--service" => 2,
            "--min-level" => 4,
            "--max-line-bytes" => 8,
            "--max-depth" => 16,
            "--max-groups" => 32,
            "--max-service-bytes" => 64,
            _ => return Err(InvocationError),
        };
        if seen & bit != 0 {
            return Err(InvocationError);
        }
        seen |= bit;
        match option {
            "--format" => {
                invocation.human = match value {
                    "json" => false,
                    "table" => true,
                    _ => return Err(InvocationError),
                };
            }
            "--service" => {
                if value.is_empty() {
                    return Err(InvocationError);
                }
                let bytes = value.as_bytes();
                let used = bytes.len().min(invocation.filter.len());
                invocation.filter[..used].copy_from_slice(&bytes[..used]);
                // Records above 256 decoded bytes fail before filtering. The existing
                // source comparison rejects lengths above 256, preserving no-match
                // semantics without imposing a new invocation limit or truncating keys.
                invocation.filter_length = bytes.len().min(257);
                invocation.enabled = true;
            }
            "--min-level" => {
                invocation.minimum = match value {
                    "debug" => 0,
                    "info" => 1,
                    "warn" => 2,
                    "error" => 3,
                    _ => return Err(InvocationError),
                };
            }
            "--max-line-bytes" => invocation.maximum_line = decimal(value, 65536)?,
            "--max-depth" => invocation.maximum_depth = decimal(value, 32)?,
            "--max-groups" => invocation.maximum_groups = decimal(value, 4096)?,
            "--max-service-bytes" => invocation.maximum_service = decimal(value, 256)?,
            _ => return Err(InvocationError),
        }
        index += 2;
    }
    if index + 2 != args.len() || args.get(index) != Some(&"--") || args[index + 1].is_empty() {
        return Err(InvocationError);
    }
    invocation.input = PathBuf::from(args[index + 1]);
    Ok(invocation)
}

fn decimal(text: &str, ceiling: usize) -> Result<usize, InvocationError> {
    if text.is_empty() {
        return Err(InvocationError);
    }
    let mut value = 0_usize;
    for byte in text.bytes() {
        if !byte.is_ascii_digit() {
            return Err(InvocationError);
        }
        value = value
            .checked_mul(10)
            .and_then(|value| value.checked_add(usize::from(byte - b'0')))
            .filter(|value| *value <= ceiling)
            .ok_or(InvocationError)?;
    }
    if value == 0 {
        Err(InvocationError)
    } else {
        Ok(value)
    }
}

fn unsigned(width: IntegerWidth, value: u128) -> RuntimeValue {
    RuntimeValue::Unsigned { width, value }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SourceAssemblyError;

/// Only repository-owned source is assembled; option values are runtime arguments.
pub fn application_source() -> Result<String, SourceAssemblyError> {
    let kernel = include_str!("../../../../examples/log-analysis/kernel.anvl");
    let stream = include_str!("../../../../examples/log-analysis/stream.anvl");
    if kernel.matches("fn main(").count() != 1 || stream.matches("module main;").count() != 1 {
        return Err(SourceAssemblyError);
    }
    let kernel = kernel
        .strip_prefix("module main;")
        .ok_or(SourceAssemblyError)?
        .replace("fn main(", "fn decimal_entry(");
    Ok(format!(
        "{}\n{}\n{}\n{}\nfn main(human: bool, maximum_line: usize, maximum_depth: usize, maximum_service: usize, maximum_groups: usize, minimum: u8, filter: [u8; 256], filter_length: usize, enabled: bool) -> u8 !{{io, panic}} {{ run_log(human, maximum_line, maximum_depth, maximum_service, maximum_groups, minimum, filter, filter_length, enabled) }}",
        stream.replacen("module main;", "module main; use log_stream::read_chunk; use log_stream::ReadResult; use log_stream::flush; use log_stream::FlushResult;", 1),
        kernel,
        include_str!("../../../../examples/log-analysis/startup.anvl"),
        include_str!("../../../../examples/log-analysis/application.anvl"),
    ))
}
