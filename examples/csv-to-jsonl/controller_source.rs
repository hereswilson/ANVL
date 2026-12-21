//! Fixed source assembly for the private CSV controller.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SourceAssemblyError;

pub fn controller_source() -> Result<String, SourceAssemblyError> {
    const MODULE: &str = "module main;";
    const FIELDS_IMPORT: &str = "use shared::{DecimalState, decimal_begin, decimal_push};";
    const SHARED_IMPORT: &str = "use shared::{put_decimal, utf8_step};";
    const READ_IMPORTS: &str = "use log_stream::read_chunk; use log_stream::ReadResult; use log_stream::flush; use log_stream::FlushResult;";
    let fields = include_str!("fields.anvl")
        .strip_prefix(MODULE)
        .ok_or(SourceAssemblyError)?
        .trim_start()
        .strip_prefix(FIELDS_IMPORT)
        .ok_or(SourceAssemblyError)?;
    let application = include_str!("application.anvl")
        .strip_prefix(SHARED_IMPORT)
        .ok_or(SourceAssemblyError)?;
    let stream = include_str!("../log-analysis/stream.anvl")
        .strip_prefix(MODULE)
        .ok_or(SourceAssemblyError)?;
    if fields.contains("fn main(")
        || stream.contains("fn main(")
        || application.matches("fn main(").count() != 1
    {
        return Err(SourceAssemblyError);
    }
    Ok(format!(
        "{MODULE}\n{READ_IMPORTS}\n{FIELDS_IMPORT}\n{SHARED_IMPORT}\n{stream}\n{fields}\n{application}"
    ))
}
