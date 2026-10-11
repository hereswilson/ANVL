//! Experimental Decision0046 raw transport, not an admitted ANVL host binding.
//! The caller must authenticate the binding/effect/grant and provide contained,
//! blocking handles. This module opens nothing, retains no history and retries
//! nothing. Source dispatch and containment are not implemented by this layer.

use std::io::{Error, ErrorKind, Read, Write};

pub const CHUNK_BYTES: usize = 4096;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IoFailure {
    Interrupted,
    Unavailable,
    Failed,
}

// A fixed value is the accepted contract; boxing would add an allocation/read.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Eq, PartialEq)]
pub enum ReadResult {
    Data { used: u32, bytes: [u8; CHUNK_BYTES] },
    End,
    Failed(IoFailure),
}

#[derive(Debug, Eq, PartialEq)]
pub enum WriteResult {
    Accepted(u32),
    Failed(IoFailure),
}

#[derive(Debug, Eq, PartialEq)]
pub enum FlushResult {
    Done,
    Failed(IoFailure),
}

/// A malformed request/response, distinct from an ordinary I/O failure.
#[derive(Debug, Eq, PartialEq)]
pub struct ProtocolViolation;

/// Borrow or own exactly the handles supplied by the trusted launcher.
/// Rust types here are implementation details, not the published ANVL ABI.
pub struct Transport<R, O, E> {
    input: R,
    stdout: O,
    stderr: E,
    stopped: bool,
}

impl<R: Read, O: Write, E: Write> Transport<R, O, E> {
    pub fn new(input: R, stdout: O, stderr: E) -> Self {
        Self {
            input,
            stdout,
            stderr,
            stopped: false,
        }
    }

    pub fn read_chunk(&mut self, max: u32) -> Result<ReadResult, ProtocolViolation> {
        self.check((1..=4096).contains(&max))?;
        let mut bytes = [0; CHUNK_BYTES];
        let first = self.input.read(&mut bytes[..max as usize]);
        let response = match first {
            Err(error) if error.kind() == ErrorKind::Interrupted => {
                self.input.read(&mut bytes[..max as usize])
            }
            other => other,
        };
        match response {
            Ok(used) => {
                self.check(used <= max as usize)?;
                if used == 0 {
                    return Ok(ReadResult::End);
                }
                bytes[used..].fill(0);
                Ok(ReadResult::Data {
                    used: used as u32,
                    bytes,
                })
            }
            Err(error) => Ok(ReadResult::Failed(io_failure(error))),
        }
    }

    pub fn write_chunk(
        &mut self,
        channel: u8,
        bytes: &[u8; CHUNK_BYTES],
        used: u32,
    ) -> Result<WriteResult, ProtocolViolation> {
        self.check(matches!(channel, 1 | 2) && (1..=4096).contains(&used))?;
        let result = if channel == 1 {
            self.stdout.write(&bytes[..used as usize])
        } else {
            self.stderr.write(&bytes[..used as usize])
        };
        match result {
            Ok(accepted) => {
                self.check(accepted <= used as usize)?;
                if accepted == 0 {
                    Ok(WriteResult::Failed(IoFailure::Failed))
                } else {
                    Ok(WriteResult::Accepted(accepted as u32))
                }
            }
            Err(error) => Ok(WriteResult::Failed(io_failure(error))),
        }
    }

    pub fn flush(&mut self, channel: u8) -> Result<FlushResult, ProtocolViolation> {
        self.check(matches!(channel, 1 | 2))?;
        let result = if channel == 1 {
            self.stdout.flush()
        } else {
            self.stderr.flush()
        };
        Ok(match result {
            Ok(()) => FlushResult::Done,
            Err(error) => FlushResult::Failed(io_failure(error)),
        })
    }

    fn check(&mut self, valid: bool) -> Result<(), ProtocolViolation> {
        self.stopped |= !valid;
        if self.stopped {
            Err(ProtocolViolation)
        } else {
            Ok(())
        }
    }
}

fn io_failure(error: Error) -> IoFailure {
    match error.kind() {
        ErrorKind::Interrupted => IoFailure::Interrupted,
        ErrorKind::WouldBlock => IoFailure::Unavailable,
        _ => IoFailure::Failed,
    }
}
