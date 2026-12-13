//! Linux dev executables retain the trusted parent and its exact linked worker.
//! The digest detects corruption. It is not a signature or a trust decision
//! about an executable obtained from somebody else.
use super::*;
use ::object::{Object, ObjectSection};
use sha2::{Digest, Sha256};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::sync::atomic::AtomicU8;

const MAX_SOURCE: usize = 4 * 1024 * 1024;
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

fn image() -> Result<(Vec<u8>, usize), NativeError> {
    let mut bytes = Vec::new();
    fs::File::open("/proc/self/exe")
        .and_then(|file| file.take(MAX_IMAGE as u64 + 1).read_to_end(&mut bytes))
        .map_err(io_error)?;
    if bytes.len() > MAX_IMAGE {
        return Err(NativeError::Unsupported("standalone executable size"));
    }
    let file = ::object::File::parse(&*bytes).map_err(|_| CORRUPT)?;
    let (start, size) = file
        .section_by_name(".data")
        .and_then(|section| section.file_range())
        .ok_or(CORRUPT)?;
    let end = start.checked_add(size).ok_or(CORRUPT)?;
    let data = bytes.get(start as usize..end as usize).ok_or(CORRUPT)?;
    let mut slots = data
        .windows(size_of::<Slot>())
        .enumerate()
        .filter(|(_, slot)| slot.starts_with(&SLOT.tag));
    let (position, _) = slots.next().ok_or(CORRUPT)?;
    if slots.next().is_some() {
        return Err(CORRUPT);
    }
    Ok((
        bytes,
        start as usize + position + std::mem::offset_of!(Slot, digest),
    ))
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
        let (mut bytes, slot) = image()?;
        if bytes[slot - 1..slot + 32] != [0; 33] || source.len() > MAX_SOURCE {
            return Err(CORRUPT);
        }
        bytes.extend_from_slice(source);
        let before = bytes.len();
        fs::File::open(&self.executable)
            .and_then(|worker| worker.take(MAX_IMAGE as u64 + 1).read_to_end(&mut bytes))
            .map_err(io_error)?;
        let worker_len = bytes.len() - before;
        bytes.extend_from_slice(&self.contract);
        put32(&mut bytes, source.len() as u32);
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
    source: Vec<u8>,
    worker: Vec<u8>,
    contract: [u8; 32],
}

impl Standalone {
    pub fn current() -> Result<Option<Self>, NativeError> {
        let digest = SLOT.digest.each_ref().map(|b| b.load(Ordering::Relaxed));
        match (SLOT.armed.load(Ordering::Relaxed), digest == [0; 32]) {
            (0, true) => return Ok(None),
            (1, false) => {}
            _ => return Err(CORRUPT),
        }
        let (bytes, slot) = image()?;
        Self::decode(bytes, slot, digest).map(Some)
    }

    fn decode(mut bytes: Vec<u8>, slot: usize, digest: [u8; 32]) -> Result<Self, NativeError> {
        let field = bytes
            .get_mut(slot..slot.checked_add(32).ok_or(CORRUPT)?)
            .ok_or(CORRUPT)?;
        if field != digest {
            return Err(CORRUPT);
        }
        field.fill(0);
        if Sha256::digest(&bytes)[..] != digest {
            return Err(CORRUPT);
        }
        let footer = bytes.len().checked_sub(40).ok_or(CORRUPT)?;
        let source_len = get32(&bytes, footer + 32)? as usize;
        let worker_len = get32(&bytes, footer + 36)? as usize;
        let worker = footer.checked_sub(worker_len).ok_or(CORRUPT)?;
        let source = worker.checked_sub(source_len).ok_or(CORRUPT)?;
        if source_len > MAX_SOURCE
            || source < slot + 32
            || !bytes[worker..footer].starts_with(b"\x7fELF")
        {
            return Err(CORRUPT);
        }
        Ok(Self {
            source: bytes[source..worker].to_vec(),
            worker: bytes[worker..footer].to_vec(),
            contract: bytes[footer..footer + 32].try_into().map_err(|_| CORRUPT)?,
        })
    }

    pub fn take_source(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.source)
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
        let directory = Directory::create()?;
        let executable = directory.write("program.exe", &self.worker)?;
        fs::set_permissions(&executable, fs::Permissions::from_mode(0o700)).map_err(io_error)?;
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

    #[test]
    fn altered_launcher_source_worker_contract_or_lengths_never_reach_staging() {
        // A synthetic image exercises admission only. No worker is executed.
        let mut bytes = vec![0; 64];
        bytes.extend_from_slice(b"src\x7fELF");
        bytes.extend_from_slice(&[0x42; 32]);
        bytes.extend_from_slice(&[3, 0, 0, 0, 4, 0, 0, 0]);
        let digest: [u8; 32] = Sha256::digest(&bytes).into();
        bytes[8..40].copy_from_slice(&digest);
        let admitted = Standalone::decode(bytes.clone(), 8, digest).unwrap();
        assert_eq!(admitted.source, b"src");
        assert_eq!(admitted.worker, b"\x7fELF");
        assert_eq!(admitted.contract, [0x42; 32]);
        for index in [3, 12, 64, 69, 73, 103, 107] {
            let mut changed = bytes.clone();
            changed[index] ^= 1;
            assert!(matches!(
                Standalone::decode(changed, 8, digest),
                Err(CORRUPT)
            ));
        }
        bytes.pop();
        assert!(matches!(Standalone::decode(bytes, 8, digest), Err(CORRUPT)));
    }
}
