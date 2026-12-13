//! Linux executables retain a trusted parent and its exact linked worker.
//! The digest detects corruption. It is not a signature or a trust decision
//! about an executable obtained from somebody else.
mod release;
use super::*;
use ::object::{Object, ObjectSection, read::ReadCache};
pub use release::Release;
use sha2::{Digest, Sha256};
use std::io::Seek;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::sync::atomic::AtomicU8;

const MAX_PAYLOAD: usize = 4 * 1024 * 1024;
const MAX_IMAGE: usize = 256 * 1024 * 1024;
const CORRUPT: NativeError = NativeError::Invalid("corrupt standalone executable");

// The packager fills this slot in the output ELF's writable data segment.
// Appending bytes to an ordinary CLI never enables standalone execution.
#[repr(C)]
struct Slot {
    tag: [u8; 16],
    armed: AtomicU8,
    digest: [AtomicU8; 32],
}
#[used]
static SLOT: Slot = Slot {
    tag: *b"ANVL.package.v1!",
    armed: AtomicU8::new(0),
    digest: [const { AtomicU8::new(0) }; 32],
};

fn image(tag: &[u8; 16]) -> Result<(fs::File, usize, usize), NativeError> {
    let mut image = fs::File::open("/proc/self/exe").map_err(io_error)?;
    let len = image.metadata().map_err(io_error)?.len();
    if len > MAX_IMAGE as u64 {
        return Err(NativeError::Unsupported("standalone executable size"));
    }
    // Locate the slot from ELF metadata without materializing the whole launcher.
    let cache = ReadCache::new(&mut image);
    let slot = digest_offset(&cache, tag)?;
    image.rewind().map_err(io_error)?;
    Ok((image, len as usize, slot))
}

fn digest_offset<'a>(
    data: impl ::object::read::ReadRef<'a>,
    tag: &[u8; 16],
) -> Result<usize, NativeError> {
    let file = ::object::File::parse(data).map_err(|_| CORRUPT)?;
    let section = file.section_by_name(".data").ok_or(CORRUPT)?;
    let (start, _) = section.file_range().ok_or(CORRUPT)?;
    let data = section.data().map_err(|_| CORRUPT)?;
    let mut slots = data
        .windows(size_of::<Slot>())
        .enumerate()
        .filter(|(_, slot)| slot.starts_with(tag));
    let (position, _) = slots.next().ok_or(CORRUPT)?;
    if slots.next().is_some() {
        return Err(CORRUPT);
    }
    Ok(start as usize + position + std::mem::offset_of!(Slot, digest))
}

fn entry(program: &VerifiedLoweredProgram) -> Result<(), NativeError> {
    let p = &program.program;
    let parameters = &p.functions[p.entry as usize].signature.parameters;
    if p.target != Target::LinuxX64V2
        || parameters.len() > 128
        || !text_entry(p)
            && parameters.iter().any(|(repr, mode, _)| {
                *mode != ParameterMode::Read
                    || !matches!(
                        repr.scalar_kind(),
                        Some(
                            ScalarType::Bool
                                | ScalarType::Signed(_)
                                | ScalarType::Unsigned(_)
                                | ScalarType::Usize
                        )
                    )
            })
    {
        return Err(NativeError::Unsupported(
            "standalone requires Linux x64 with read-only integers or bools, or one read-only text argument",
        ));
    }
    Ok(())
}

impl LinkedProgram<'_> {
    /// Only the worker freshly emitted by the admitted linker can be packaged.
    pub fn save(&self, source: &[u8], output: &Path) -> Result<(), NativeError> {
        entry(self.program)?;
        let (mut image, len, slot) = image(&SLOT.tag)?;
        let mut bytes = vec![0; len];
        image.read_exact(&mut bytes).map_err(io_error)?;
        self.pack(bytes, slot, source, output)
    }

    fn pack(
        &self,
        mut bytes: Vec<u8>,
        slot: usize,
        payload: &[u8],
        output: &Path,
    ) -> Result<(), NativeError> {
        if bytes[slot - 1..slot + 32] != [0; 33] || payload.len() > MAX_PAYLOAD {
            return Err(CORRUPT);
        }
        bytes.extend_from_slice(payload);
        let before = bytes.len();
        fs::File::open(&self.executable)
            .and_then(|worker| worker.take(MAX_IMAGE as u64 + 1).read_to_end(&mut bytes))
            .map_err(io_error)?;
        let worker_len = bytes.len() - before;
        bytes.extend_from_slice(&self.contract);
        put32(&mut bytes, payload.len() as u32);
        put32(&mut bytes, worker_len as u32);
        if bytes.len() > MAX_IMAGE {
            return Err(NativeError::Unsupported("standalone executable size"));
        }
        bytes[slot - 1] = 1;
        let digest = Sha256::digest(&bytes);
        bytes[slot..slot + 32].copy_from_slice(&digest);
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(output)
            .map_err(|error| match error.kind() {
                std::io::ErrorKind::AlreadyExists => NativeError::Invalid("output already exists"),
                _ => io_error(error),
            })?;
        file.write_all(&bytes)
            .and_then(|()| file.sync_all())
            .and_then(|()| file.set_permissions(fs::Permissions::from_mode(0o700)))
            .map_err(io_error)
    }
}

pub struct Standalone {
    payload: Vec<u8>,
    worker: Vec<u8>,
    contract: [u8; 32],
}

impl Standalone {
    pub fn current() -> Result<Option<Self>, NativeError> {
        Self::open(&SLOT)
    }
    fn open(marker: &Slot) -> Result<Option<Self>, NativeError> {
        let digest = marker.digest.each_ref().map(|b| b.load(Ordering::Relaxed));
        match (marker.armed.load(Ordering::Relaxed), digest == [0; 32]) {
            (0, true) => return Ok(None),
            (1, false) => {}
            _ => return Err(CORRUPT),
        }
        let (image, len, slot) = image(&marker.tag)?;
        Self::decode(image, len, slot, digest).map(Some)
    }

    fn decode(
        mut image: impl Read,
        len: usize,
        slot: usize,
        digest: [u8; 32],
    ) -> Result<Self, NativeError> {
        // Hash the same v1 image as save(), with only the digest field zeroed.
        // All payload offsets below are relative to the start of that field.
        let tail = len.checked_sub(slot).ok_or(CORRUPT)?;
        let mut hash = Sha256::new();
        let mut buffer = [0; 64 * 1024];
        let mut remaining = slot;
        while remaining > 0 {
            let n = remaining.min(buffer.len());
            image.read_exact(&mut buffer[..n]).map_err(io_error)?;
            hash.update(&buffer[..n]);
            remaining -= n;
        }
        let mut bytes = vec![0; tail];
        image.read_exact(&mut bytes).map_err(io_error)?;
        let field = bytes.get_mut(..32).ok_or(CORRUPT)?;
        if field != digest {
            return Err(CORRUPT);
        }
        field.fill(0);
        if hash.chain_update(&bytes).finalize()[..] != digest {
            return Err(CORRUPT);
        }
        let footer = bytes.len().checked_sub(40).ok_or(CORRUPT)?;
        let payload_len = get32(&bytes, footer + 32)? as usize;
        let worker_len = get32(&bytes, footer + 36)? as usize;
        let worker = footer.checked_sub(worker_len).ok_or(CORRUPT)?;
        let payload = worker.checked_sub(payload_len).ok_or(CORRUPT)?;
        if payload_len > MAX_PAYLOAD
            || payload < 32
            || !bytes[worker..footer].starts_with(b"\x7fELF")
        {
            return Err(CORRUPT);
        }
        Ok(Self {
            payload: bytes[payload..worker].to_vec(),
            worker: bytes[worker..footer].to_vec(),
            contract: bytes[footer..footer + 32].try_into().map_err(|_| CORRUPT)?,
        })
    }

    pub fn take_source(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.payload)
    }

    fn stage(&self) -> Result<(Directory, PathBuf), NativeError> {
        let directory = Directory::create()?;
        let executable = directory.write("program.exe", &self.worker)?;
        fs::set_permissions(&executable, fs::Permissions::from_mode(0o700)).map_err(io_error)?;
        Ok((directory, executable))
    }

    pub fn execute(
        self,
        program: &VerifiedLoweredProgram,
        input: &MachineInput,
    ) -> Result<Execution, NativeError> {
        entry(program)?;
        let (contract, site_starts) = codegen::artifact_identity(&program.program)?;
        if contract != self.contract {
            return Err(NativeError::Invalid("standalone program contract mismatch"));
        }
        let (directory, executable) = self.stage()?;
        LinkedProgram {
            program,
            contract,
            site_starts,
            directory,
            executable,
            sdk_time: Duration::ZERO,
            staging_time: Duration::ZERO,
            link_time: Duration::ZERO,
        }
        .execute(input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(slot: usize, source_len: u32) -> (Vec<u8>, [u8; 32]) {
        // A synthetic image exercises admission only. No worker is executed.
        let mut bytes = vec![0; slot + 56];
        bytes.extend_from_slice(b"src\x7fELF");
        bytes.extend_from_slice(&[0x42; 32]);
        bytes.extend_from_slice(&source_len.to_le_bytes());
        bytes.extend_from_slice(&4u32.to_le_bytes());
        let digest: [u8; 32] = Sha256::digest(&bytes).into();
        bytes[slot..slot + 32].copy_from_slice(&digest);
        (bytes, digest)
    }

    #[test]
    fn altered_launcher_source_worker_contract_or_lengths_never_reach_staging() {
        let (mut bytes, digest) = fixture(8, 3);
        let decode = |bytes: &[u8]| Standalone::decode(bytes, bytes.len(), 8, digest);
        let admitted = decode(&bytes).unwrap();
        assert_eq!(admitted.payload, b"src");
        assert_eq!(admitted.worker, b"\x7fELF");
        assert_eq!(admitted.contract, [0x42; 32]);
        for index in [3, 12, 64, 69, 73, 103, 107] {
            let mut changed = bytes.clone();
            changed[index] ^= 1;
            assert!(matches!(decode(&changed), Err(CORRUPT)));
        }
        bytes.pop();
        assert!(matches!(decode(&bytes), Err(CORRUPT)));
    }

    #[test]
    fn valid_digest_does_not_allow_source_to_overlap_the_digest_field() {
        // 24 bytes of padding and three source bytes follow the digest.
        let decode = |source_len| {
            let (bytes, digest) = fixture(8, source_len);
            Standalone::decode(&*bytes, bytes.len(), 8, digest)
        };
        assert_eq!(decode(27).unwrap().payload.len(), 27);
        assert!(matches!(decode(28), Err(CORRUPT)));
    }

    #[test]
    fn launcher_prefix_is_verified_in_bounded_reads_including_the_partial_last_block() {
        struct Limited<'a>(&'a [u8]);
        impl Read for Limited<'_> {
            fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
                assert!(out.len() <= 64 * 1024, "read the entire launcher at once");
                self.0.read(out)
            }
        }
        let slot = 2 * 64 * 1024 + 7;
        let (mut bytes, digest) = fixture(slot, 3);
        let decode = |bytes: &[u8]| Standalone::decode(Limited(bytes), bytes.len(), slot, digest);
        let admitted = decode(&bytes).unwrap();
        assert_eq!(admitted.worker, b"\x7fELF");
        assert_eq!(admitted.payload, b"src");
        for i in [0, 65535, 65536, slot - 1, slot, slot + 32, bytes.len() - 1] {
            bytes[i] ^= 1;
            assert!(matches!(decode(&bytes), Err(CORRUPT)));
            bytes[i] ^= 1;
        }
    }
}
