use anvl_host::log_stream::{
    FlushResult, IoFailure, ProtocolViolation, ReadResult, Transport, WriteResult,
};
use std::collections::VecDeque;
use std::io::{self, Cursor, Read, Write};

// Exact call probes, not authority mocks or the Python model.
struct Reader {
    replies: VecDeque<io::Result<usize>>,
    calls: Vec<usize>,
}
impl Reader {
    fn new(replies: impl IntoIterator<Item = io::Result<usize>>) -> Self {
        Self {
            replies: replies.into_iter().collect(),
            calls: vec![],
        }
    }
}
impl Read for Reader {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        self.calls.push(bytes.len());
        bytes.fill(0xa5); // Deliberately scribble beyond the reported prefix.
        self.replies.pop_front().expect("unexpected read/retry")
    }
}
#[derive(Default)]
struct Writer {
    replies: VecDeque<io::Result<usize>>,
    flushes: VecDeque<io::Result<()>>,
    offered: Vec<Vec<u8>>,
    committed: Vec<u8>,
    flush_calls: usize,
}
impl Writer {
    fn new(replies: impl IntoIterator<Item = io::Result<usize>>) -> Self {
        Self {
            replies: replies.into_iter().collect(),
            ..Self::default()
        }
    }
}
impl Write for Writer {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.offered.push(bytes.to_vec());
        let n = self.replies.pop_front().expect("unexpected write/retry")?;
        if n <= bytes.len() {
            self.committed.extend_from_slice(&bytes[..n]);
        }
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.flush_calls += 1;
        self.flushes.pop_front().expect("unexpected flush/retry")
    }
}
fn data(value: Result<ReadResult, ProtocolViolation>, expected: &[u8]) {
    let ReadResult::Data { used, bytes } = value.expect("valid read") else {
        panic!("expected data, not EOF/failure")
    };
    assert_eq!(used as usize, expected.len(), "read prefix length");
    assert_eq!(&bytes[..expected.len()], expected, "read prefix bytes");
    assert!(
        bytes[expected.len()..].iter().all(|b| *b == 0),
        "unused read bytes must be zero"
    );
}

#[test]
fn raw_bytes_short_reads_and_eof_are_distinct() {
    let mut input = Cursor::new([0, 0xff, 0xc3, 0xa9, b'\n']);
    let mut out = Writer::default();
    let mut err = Writer::default();
    {
        let mut stream = Transport::new(&mut input, &mut out, &mut err);
        data(stream.read_chunk(1), &[0]);
        data(stream.read_chunk(2), &[0xff, 0xc3]);
        data(stream.read_chunk(4096), &[0xa9, b'\n']);
        assert_eq!(stream.read_chunk(4096), Ok(ReadResult::End));
    }
    assert!(out.offered.is_empty() && err.offered.is_empty());
    assert_eq!((out.flush_calls, err.flush_calls), (0, 0));
}

#[test]
fn unused_read_bytes_are_zero_even_if_reader_scribbles() {
    let mut input = Reader::new([Ok(4096), Ok(1), Ok(0)]);
    let mut stream = Transport::new(&mut input, io::sink(), io::sink());
    data(stream.read_chunk(4096), &[0xa5; 4096]);
    data(stream.read_chunk(4096), &[0xa5]);
    assert_eq!(stream.read_chunk(1), Ok(ReadResult::End));
    assert_eq!(input.calls, [4096, 4096, 1]);
}

#[test]
fn invalid_requests_stop_all_further_effects() {
    for (operation, number) in [
        (0, 0),
        (0, 4097),
        (0, u32::MAX),
        (1, 0),
        (1, 4097),
        (1, u32::MAX),
        (2, 0),
        (2, 3),
        (2, 255),
        (3, 0),
        (3, 3),
        (3, 255),
    ] {
        let mut input = Reader::new([]);
        let mut out = Writer::default();
        let mut err = Writer::default();
        {
            let mut stream = Transport::new(&mut input, &mut out, &mut err);
            let rejected = match operation {
                0 => stream.read_chunk(number).is_err(),
                1 => stream.write_chunk(1, &[7; 4096], number).is_err(),
                2 => stream.write_chunk(number as u8, &[7; 4096], 1).is_err(),
                _ => stream.flush(number as u8).is_err(),
            };
            assert!(rejected, "invalid request {operation}/{number}");
            assert_eq!(stream.read_chunk(1), Err(ProtocolViolation));
            assert_eq!(stream.write_chunk(2, &[7; 4096], 1), Err(ProtocolViolation));
            assert_eq!(stream.flush(1), Err(ProtocolViolation));
        }
        assert!(input.calls.is_empty() && out.offered.is_empty() && err.offered.is_empty());
        assert_eq!((out.flush_calls, err.flush_calls), (0, 0));
    }
}

#[test]
fn short_write_commits_once_and_caller_supplies_suffix() {
    let mut out = Writer::new([Ok(2), Ok(3), Ok(4096)]);
    out.flushes.push_back(Ok(()));
    let mut err = Writer::new([Ok(1)]);
    err.flushes.push_back(Ok(()));
    let mut bytes = [0xee; 4096];
    bytes[..5].copy_from_slice(b"hello");
    {
        let mut stream = Transport::new(io::empty(), &mut out, &mut err);
        assert_eq!(
            stream.write_chunk(1, &bytes, 5),
            Ok(WriteResult::Accepted(2))
        );
        bytes[..3].copy_from_slice(b"llo");
        assert_eq!(
            stream.write_chunk(1, &bytes, 3),
            Ok(WriteResult::Accepted(3))
        );
        assert_eq!(
            stream.write_chunk(2, &[b'!'; 4096], 1),
            Ok(WriteResult::Accepted(1))
        );
        assert_eq!(
            stream.write_chunk(1, &[7; 4096], 4096),
            Ok(WriteResult::Accepted(4096))
        );
        assert_eq!(stream.flush(1), Ok(FlushResult::Done));
        assert_eq!(stream.flush(2), Ok(FlushResult::Done));
    }
    assert_eq!(
        out.offered,
        [b"hello".to_vec(), b"llo".to_vec(), vec![7; 4096]]
    );
    assert_eq!(&out.committed[..5], b"hello");
    assert_eq!(&out.committed[5..], &[7; 4096]);
    assert_eq!(err.committed, b"!");
    assert_eq!((out.flush_calls, err.flush_calls), (1, 1));
}

#[test]
fn errors_surface_once_with_no_retry_or_payload_echo() {
    for (kind, expected) in [
        (io::ErrorKind::Interrupted, IoFailure::Interrupted),
        (io::ErrorKind::WouldBlock, IoFailure::Unavailable),
        (io::ErrorKind::BrokenPipe, IoFailure::Failed),
        (io::ErrorKind::PermissionDenied, IoFailure::Failed),
        (io::ErrorKind::Other, IoFailure::Failed),
    ] {
        let error = || io::Error::new(kind, "secret input/path must not escape");
        // A retry has a valid reply so its fault reaches the unchanged result
        // assertion, not the probe's unexpected-call panic.
        let mut input = Reader::new([Err(error()), Ok(1)]);
        let mut out = Writer::new([Err(error())]);
        out.flushes.push_back(Err(error()));
        let mut err = Writer::new([Ok(1)]);
        {
            let mut stream = Transport::new(&mut input, &mut out, &mut err);
            assert_eq!(stream.read_chunk(4096), Ok(ReadResult::Failed(expected)));
            assert_eq!(
                stream.write_chunk(1, &[7; 4096], 3),
                Ok(WriteResult::Failed(expected))
            );
            assert_eq!(stream.flush(1), Ok(FlushResult::Failed(expected)));
            // Ordinary failure still allows ANVL's diagnostic on stderr.
            assert_eq!(
                stream.write_chunk(2, &[b'!'; 4096], 1),
                Ok(WriteResult::Accepted(1))
            );
        }
        assert_eq!(input.calls, [4096]);
        assert_eq!(out.offered, [vec![7; 3]]);
        assert!(out.committed.is_empty());
        assert_eq!(out.flush_calls, 1);
        assert_eq!(err.committed, b"!");
    }
}

#[test]
fn zero_progress_is_io_failure_and_prior_success_is_not_rolled_back() {
    let mut out = Writer::new([Ok(1), Ok(0), Err(io::ErrorKind::BrokenPipe.into())]);
    out.flushes.push_back(Err(io::ErrorKind::Other.into()));
    {
        let mut stream = Transport::new(io::empty(), &mut out, io::sink());
        assert_eq!(
            stream.write_chunk(1, &[b'x'; 4096], 2),
            Ok(WriteResult::Accepted(1))
        );
        assert_eq!(
            stream.write_chunk(1, &[b'y'; 4096], 1),
            Ok(WriteResult::Failed(IoFailure::Failed))
        );
        assert_eq!(
            stream.write_chunk(1, &[b'z'; 4096], 1),
            Ok(WriteResult::Failed(IoFailure::Failed))
        );
        assert_eq!(stream.flush(1), Ok(FlushResult::Failed(IoFailure::Failed)));
    }
    assert_eq!(out.committed, b"x");
    assert_eq!(out.offered, [b"xx".to_vec(), b"y".to_vec(), b"z".to_vec()]);
    assert_eq!(out.flush_calls, 1);
}

#[test]
fn impossible_counts_stop_before_another_effect() {
    for read in [true, false] {
        for count in [2, 4097, usize::MAX] {
            let mut input = Reader::new([Ok(count)]);
            let mut out = Writer::new([Ok(count)]);
            let mut err = Writer::default();
            {
                let mut stream = Transport::new(&mut input, &mut out, &mut err);
                if read {
                    assert_eq!(stream.read_chunk(1), Err(ProtocolViolation));
                } else {
                    assert_eq!(stream.write_chunk(1, &[7; 4096], 1), Err(ProtocolViolation));
                }
                assert_eq!(stream.read_chunk(1), Err(ProtocolViolation));
                assert_eq!(stream.write_chunk(2, &[7; 4096], 1), Err(ProtocolViolation));
                assert_eq!(stream.flush(1), Err(ProtocolViolation));
            }
            assert_eq!(input.calls.len(), usize::from(read));
            assert_eq!(out.offered.len(), usize::from(!read));
            assert!(err.offered.is_empty());
            assert_eq!((out.flush_calls, err.flush_calls), (0, 0));
        }
    }
}

#[test]
fn actual_file_read_preserves_source_bytes_without_parsing() {
    // Existing source is a read-only fixture; this test creates no output file.
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/lib.rs");
    let input = std::fs::File::open(path).expect("source fixture");
    let mut stream = Transport::new(input, io::sink(), io::sink());
    data(stream.read_chunk(23), b"#![forbid(unsafe_code)]");
    assert_eq!(stream.flush(1), Ok(FlushResult::Done));
}
