//! Experimental Decision0046 raw transport, not an admitted ANVL host binding.
//! The caller must authenticate the binding/effect/grant and provide contained,
//! blocking handles. This module opens nothing, retains no history and retries
//! nothing. Source dispatch and containment are not implemented by this layer.

use std::io::{Read, Write};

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

    pub fn read_chunk(&mut self, _max: u32) -> Result<ReadResult, ProtocolViolation> {
        let _ = (
            &mut self.input,
            &mut self.stdout,
            &mut self.stderr,
            self.stopped,
        );
        Ok(ReadResult::End)
    }

    pub fn write_chunk(
        &mut self,
        _channel: u8,
        _bytes: &[u8; CHUNK_BYTES],
        _used: u32,
    ) -> Result<WriteResult, ProtocolViolation> {
        Ok(WriteResult::Failed(IoFailure::Failed))
    }

    pub fn flush(&mut self, _channel: u8) -> Result<FlushResult, ProtocolViolation> {
        Ok(FlushResult::Done)
    }
}
