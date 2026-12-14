//! Both standalone formats retain a trusted parent and its exact linked worker.
//! The digest detects corruption. It is not a signature or a trust decision
//! about an executable obtained from somebody else.
use super::*;
use ::object::{Object, ObjectSection};
use sha2::{Digest, Sha256};
#[cfg(unix)]
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::sync::atomic::AtomicU8;

mod release;
pub use release::Release;

const MAX_PAYLOAD: usize = 4 * 1024 * 1024;
const MAX_IMAGE: usize = 256 * 1024 * 1024;
const CORRUPT: NativeError = NativeError::Invalid("corrupt standalone executable");

// The packager fills this slot in the output ELF or PE writable data section.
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

fn image(tag: &[u8; 16]) -> Result<(Vec<u8>, usize), NativeError> {
    let mut bytes = Vec::new();
    #[cfg(windows)]
    let path = std::env::current_exe().map_err(io_error)?;
    #[cfg(unix)]
    let path = "/proc/self/exe";
    fs::File::open(path)
        .and_then(|file| file.take(MAX_IMAGE as u64 + 1).read_to_end(&mut bytes))
        .map_err(io_error)?;
    if bytes.len() > MAX_IMAGE {
        return Err(NativeError::Unsupported("standalone executable size"));
    }
    let offset = digest_offset(&bytes, tag)?;
    Ok((bytes, offset))
}

fn digest_offset(bytes: &[u8], tag: &[u8; 16]) -> Result<usize, NativeError> {
    let file = ::object::File::parse(bytes).map_err(|_| CORRUPT)?;
    // The trusted Rust parent can be a position-independent ELF executable.
    // The worker remains a fixed executable and is checked separately below.
    validate_executable(&file, true)?;
    let (start, size) = file
        .section_by_name(".data")
        .and_then(|section| section.file_range())
        .ok_or(CORRUPT)?;
    let end = start.checked_add(size).ok_or(CORRUPT)?;
    let data = bytes.get(start as usize..end as usize).ok_or(CORRUPT)?;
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

fn validate_executable(image: &::object::File<'_>, parent: bool) -> Result<(), NativeError> {
    let expected = if cfg!(windows) {
        ::object::BinaryFormat::Pe
    } else {
        ::object::BinaryFormat::Elf
    };
    let pie = parent && cfg!(unix) && image.kind() == ::object::ObjectKind::Dynamic;
    if image.format() != expected
        || !image.is_64()
        || image.architecture() != ::object::Architecture::X86_64
        || (!pie && image.kind() != ::object::ObjectKind::Executable)
    {
        return Err(CORRUPT);
    }
    Ok(())
}

fn entry(program: &VerifiedLoweredProgram) -> Result<(), NativeError> {
    let p = &program.program;
    let parameters = &p.functions[p.entry as usize].signature.parameters;
    if p.target != host_target()?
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
            "standalone requires read-only integers or bools, or one read-only text argument",
        ));
    }
    Ok(())
}

impl LinkedProgram<'_> {
    /// Only the worker freshly emitted by the admitted linker can be packaged.
    pub fn save(&self, source: &[u8], output: &Path) -> Result<(), NativeError> {
        entry(self.program)?;
        let (bytes, slot) = image(&SLOT.tag)?;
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
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        options.mode(0o600);
        let mut file = options.open(output).map_err(|error| match error.kind() {
            std::io::ErrorKind::AlreadyExists => NativeError::Invalid("output already exists"),
            _ => io_error(error),
        })?;
        file.write_all(&bytes)
            .and_then(|()| file.sync_all())
            .map_err(io_error)?;
        #[cfg(unix)]
        file.set_permissions(fs::Permissions::from_mode(0o700))
            .map_err(io_error)?;
        Ok(())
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
        let (bytes, slot) = image(&marker.tag)?;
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
        let payload_len = get32(&bytes, footer + 32)? as usize;
        let worker_len = get32(&bytes, footer + 36)? as usize;
        let worker = footer.checked_sub(worker_len).ok_or(CORRUPT)?;
        let payload = worker.checked_sub(payload_len).ok_or(CORRUPT)?;
        if payload_len > MAX_PAYLOAD || payload < slot + 32 {
            return Err(CORRUPT);
        }
        let image = ::object::File::parse(&bytes[worker..footer]).map_err(|_| CORRUPT)?;
        validate_executable(&image, false)?;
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
        #[cfg(unix)]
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

    #[test]
    fn reused_process_id_never_reopens_or_cleans_an_existing_worker() {
        let base = Directory::create().unwrap();
        let old = Directory::reserve(&base.0, &AtomicU64::new(0)).unwrap();
        let worker = old.write("program.exe", b"previous").unwrap();
        let next = Directory::reserve(&base.0, &AtomicU64::new(0)).unwrap();
        assert_ne!(old.0, next.0);
        next.write("program.exe", b"new").unwrap();
        drop(next);
        assert_eq!(fs::read(worker).unwrap(), b"previous");
    }

    #[cfg(windows)]
    fn header(arm: bool, executable: bool) -> Vec<u8> {
        let mut header = [0; 4096];
        fs::File::open(std::env::current_exe().unwrap())
            .unwrap()
            .read_exact(&mut header)
            .unwrap();
        let coff = get32(&header, 0x3c).unwrap() as usize + 4;
        if arm {
            header[coff..coff + 2]
                .copy_from_slice(&::object::pe::IMAGE_FILE_MACHINE_ARM64.to_le_bytes());
        }
        if !executable {
            header[coff + 19] |= 0x20; // IMAGE_FILE_DLL
        }
        header.to_vec()
    }

    #[cfg(unix)]
    fn header(arm: bool, executable: bool) -> Vec<u8> {
        use ::object::{Architecture, BinaryFormat, Endianness};
        let arch = if arm {
            Architecture::Aarch64
        } else {
            Architecture::X86_64
        };
        let mut bytes = ::object::write::Object::new(BinaryFormat::Elf, arch, Endianness::Little)
            .write()
            .unwrap();
        if executable {
            bytes[16..18].copy_from_slice(&::object::elf::ET_EXEC.to_le_bytes());
        }
        bytes
    }

    fn fixture(header: &[u8]) -> (Vec<u8>, [u8; 32]) {
        let mut bytes = vec![0; 64];
        bytes.extend_from_slice(b"src");
        bytes.extend_from_slice(header);
        bytes.extend_from_slice(&[0x42; 32]);
        put32(&mut bytes, 3);
        put32(&mut bytes, header.len() as u32);
        let digest: [u8; 32] = Sha256::digest(&bytes).into();
        bytes[8..40].copy_from_slice(&digest);
        (bytes, digest)
    }

    #[test]
    fn altered_launcher_source_worker_contract_or_lengths_never_reach_staging() {
        let header = header(false, true);
        let (mut bytes, digest) = fixture(&header);
        let admitted = Standalone::decode(bytes.clone(), 8, digest).unwrap();
        assert_eq!(admitted.payload, b"src");
        assert_eq!(admitted.worker, header);
        assert_eq!(admitted.contract, [0x42; 32]);
        let n = bytes.len();
        for index in [3, 12, 64, 69, n - 40, n - 8, n - 4] {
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

    #[test]
    fn a_matching_digest_cannot_admit_a_foreign_or_non_executable_worker() {
        for worker in [vec![0; 64], header(true, true), header(false, false)] {
            let (bytes, digest) = fixture(&worker);
            assert!(matches!(Standalone::decode(bytes, 8, digest), Err(CORRUPT)));
        }
    }
}
