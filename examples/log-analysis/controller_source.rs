//! Fixed source composition shared by the private worker and controller replays.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SourceAssemblyError;

pub fn controller_source() -> Result<String, SourceAssemblyError> {
    let kernel = include_str!("kernel.anvl");
    let stream = include_str!("stream.anvl");
    const BOUNDARY: &str = "// Standalone kernel helpers only";
    let (common, standalone) = kernel.split_once(BOUNDARY).ok_or(SourceAssemblyError)?;
    if standalone.contains(BOUNDARY)
        || standalone.matches("fn main(").count() != 1
        || common.contains("fn main(")
        || stream.matches("module main;").count() != 1
    {
        return Err(SourceAssemblyError);
    }
    let common = common
        .strip_prefix("module main;")
        .ok_or(SourceAssemblyError)?;
    // The shared and log_stream modules are separate compiler inputs.
    let imports = "module main;
use shared::{decimal_begin, decimal_push, quote_json_bytes, utf8_step, put_decimal};
use log_stream::{read_chunk, ReadResult, flush, FlushResult};";
    Ok(format!(
        "{}\n{}\n{}\n{}",
        stream.replacen("module main;", imports, 1),
        common,
        include_str!("startup.anvl"),
        include_str!("application.anvl"),
    ))
}
