//! Standalone executables retain a trusted parent and its exact linked worker.
//! The digest detects corruption. It is not a signature or a trust decision
//! about an executable obtained from somebody else.
mod release;
use super::*;
use ::object::{Object, ObjectSection};
#[cfg(target_os = "linux")]
pub use release::PreparedWorker;
pub use release::{Frontend, Release};
use sha2::{Digest, Sha256};
use std::ops::Range;
#[cfg(unix)]
use std::os::unix::fs::{FileExt, OpenOptionsExt, PermissionsExt};
use std::sync::atomic::AtomicU8;

const MAX_PAYLOAD: usize = 4 * 1024 * 1024;
pub(super) const MAX_IMAGE: usize = 256 * 1024 * 1024;
const CORRUPT: NativeError = NativeError::Invalid("corrupt standalone executable");

// The packager fills this slot in the output ELF or PE writable data section.
// Appending bytes to an ordinary CLI never enables standalone execution.
#[repr(C)]
struct Slot {
    tag: [u8; 16],
    armed: AtomicU8,
    digest: [AtomicU8; 32],
    // The packager resolves the unique .data slot once. The offset is
    // covered by the digest, just like the tag and armed byte.
    digest_offset: [AtomicU8; 4],
}
const DIGEST_START: usize = std::mem::offset_of!(Slot, digest);
const DIGEST_AND_OFFSET: usize = size_of::<Slot>() - DIGEST_START;
const FOOTER: usize = 32 + 4 + 4; // worker contract and two lengths

#[used]
static SLOT: Slot = Slot {
    tag: *b"ANVL.package.v3!",
    armed: AtomicU8::new(0),
    digest: [const { AtomicU8::new(0) }; 32],
    digest_offset: [const { AtomicU8::new(0) }; 4],
};

type Hash = sha2::digest::Output<Sha256>;

// v3 binds the exact length, digest position and three ordered SHA-256
// hashes. Only the digest field itself is zeroed. The split is deterministic
// and never derived from unverified payload or worker lengths.
fn root(len: usize, slot: usize, parts: [Hash; 3]) -> Hash {
    let mut h = Sha256::new();
    h.update(b"ANVL.image.v3\0");
    h.update((len as u64).to_le_bytes());
    h.update((slot as u64).to_le_bytes());
    for part in parts {
        h.update(part);
    }
    h.finalize()
}

fn image() -> Result<(fs::File, usize), NativeError> {
    #[cfg(windows)]
    let path = std::env::current_exe().map_err(io_error)?;
    #[cfg(unix)]
    let path = "/proc/self/exe";
    let image = fs::File::open(path).map_err(io_error)?;
    let len = image.metadata().map_err(io_error)?.len();
    if len > MAX_IMAGE as u64 {
        return Err(NativeError::Unsupported("standalone executable size"));
    }
    Ok((image, len as usize))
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
    Ok(start as usize + position + DIGEST_START)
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

fn stage_worker(worker: &[u8]) -> Result<(Directory, PathBuf), NativeError> {
    let mut directory = Directory::create()?;
    let executable = directory.write("program.exe", worker)?;
    #[cfg(unix)]
    fs::set_permissions(&executable, fs::Permissions::from_mode(0o700)).map_err(io_error)?;
    Ok((directory, executable))
}

fn development_capacity(parent: usize, payload: usize, worker: u64) -> Option<usize> {
    if payload > MAX_PAYLOAD {
        return None;
    }
    parent
        .checked_add(payload)?
        .checked_add(FOOTER)?
        .checked_add(usize::try_from(worker).ok()?)
        .filter(|&size| size <= MAX_IMAGE)
}

impl LinkedProgram<'_> {
    /// Only the worker freshly emitted by the admitted linker can be packaged.
    pub fn save(&self, source: &[u8], output: &Path) -> Result<(), NativeError> {
        self.save_dev(source, output, None)
    }

    pub(super) fn save_dev(
        &self,
        source: &[u8],
        output: &Path,
        saved: Option<&mut SavedLink>,
    ) -> Result<(), NativeError> {
        entry(self.program)?;
        #[cfg(target_os = "linux")]
        if self.minimal {
            return Err(NativeError::Unsupported(
                "minimal worker requires release packaging",
            ));
        }
        let (mut image, len) = image()?;
        // Avoid growing a full CLI buffer on the first append. Metadata is
        // only a hint: pack still reads and bounds the actual worker bytes.
        let mut bytes = Vec::new();
        let size = match saved.as_ref() {
            Some(link) if link.reused => link.worker.as_ref().map(|w| w.len() as u64),
            _ => fs::metadata(&self.executable).ok().map(|m| m.len()),
        };
        if let Some(capacity) = size.and_then(|n| development_capacity(len, source.len(), n)) {
            let _ = bytes.try_reserve_exact(capacity);
        }
        bytes.resize(len, 0);
        image.read_exact(&mut bytes).map_err(io_error)?;
        let slot = digest_offset(&bytes, &SLOT.tag)?;
        self.pack_worker(bytes, slot, source, output, saved)
    }

    fn pack(
        &self,
        bytes: Vec<u8>,
        slot: usize,
        payload: &[u8],
        output: &Path,
    ) -> Result<(), NativeError> {
        self.pack_worker(bytes, slot, payload, output, None)
    }

    fn pack_worker(
        &self,
        mut bytes: Vec<u8>,
        slot: usize,
        payload: &[u8],
        output: &Path,
        saved: Option<&mut SavedLink>,
    ) -> Result<(), NativeError> {
        if bytes[slot - 1..slot + DIGEST_AND_OFFSET] != [0; 1 + DIGEST_AND_OFFSET]
            || payload.len() > MAX_PAYLOAD
        {
            return Err(CORRUPT);
        }
        bytes.extend_from_slice(payload);
        let before = bytes.len();
        if let Some(link) = saved.as_ref().filter(|link| link.reused) {
            bytes.extend_from_slice(link.worker.as_deref().ok_or(CORRUPT)?);
        } else {
            fs::File::open(&self.executable)
                .and_then(|worker| worker.take(MAX_IMAGE as u64 + 1).read_to_end(&mut bytes))
                .map_err(io_error)?;
            if let Some(expected) = saved.as_ref().and_then(|link| link.worker.as_deref())
                && expected != &bytes[before..]
            {
                return Err(NativeError::Invalid("session link mismatch"));
            }
        }
        let worker_len = bytes.len() - before;
        bytes.extend_from_slice(&self.contract);
        put32(&mut bytes, payload.len() as u32);
        put32(&mut bytes, worker_len as u32);
        if bytes.len() > MAX_IMAGE {
            return Err(NativeError::Unsupported("standalone executable size"));
        }
        bytes[slot - 1] = 1;
        bytes[slot + 32..slot + DIGEST_AND_OFFSET].copy_from_slice(&(slot as u32).to_le_bytes());
        let (prefix, tail) = bytes.split_at(slot);
        let (first, last) = tail.split_at(tail.len() / 2);
        let digest = root(bytes.len(), slot, [prefix, first, last].map(Sha256::digest));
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
        // Retain the published bytes without reopening or retaining the output path.
        if let Some(link) = saved
            && link.worker.is_none()
            && worker_len != 0
        {
            let mut copy = Vec::new();
            if copy.try_reserve_exact(worker_len).is_ok() {
                copy.extend_from_slice(&bytes[before..before + worker_len]);
                link.worker = Some(copy);
            }
        }
        Ok(())
    }
}

pub struct Standalone {
    bytes: Vec<u8>,
    payload: Range<usize>,
    worker: Range<usize>,
    contract: [u8; 32],
}

impl Standalone {
    pub fn current() -> Result<Option<Self>, NativeError> {
        Self::open(&SLOT)
    }
    fn open(marker: &Slot) -> Result<Option<Self>, NativeError> {
        let digest = marker.digest.each_ref().map(|b| b.load(Ordering::Relaxed));
        let slot = u32::from_le_bytes(
            marker
                .digest_offset
                .each_ref()
                .map(|b| b.load(Ordering::Relaxed)),
        ) as usize;
        match (
            marker.armed.load(Ordering::Relaxed),
            digest == [0; 32],
            slot,
        ) {
            (0, true, 0) => return Ok(None),
            (1, false, DIGEST_START..) => {}
            _ => return Err(CORRUPT),
        }
        let (image, len) = image()?;
        #[cfg(unix)]
        let read = |out: &mut [u8], pos: usize| image.read_exact_at(out, pos as u64);
        #[cfg(windows)]
        let read = |mut out: &mut [u8], mut pos: usize| {
            use std::io::ErrorKind;
            use std::os::windows::fs::FileExt;
            // Each call supplies its own offset, even on short reads. Never
            // depend on the file cursor shared with the other hash threads.
            while !out.is_empty() {
                match image.seek_read(out, pos as u64) {
                    Ok(0) => return Err(ErrorKind::UnexpectedEof.into()),
                    Ok(n) => {
                        out = &mut out[n..];
                        pos += n;
                    }
                    Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                    Err(e) => return Err(e),
                }
            }
            Ok(())
        };
        Self::decode(read, len, slot, digest).map(Some)
    }

    fn decode(
        read: impl Fn(&mut [u8], usize) -> std::io::Result<()> + Sync,
        len: usize,
        slot: usize,
        digest: [u8; 32],
    ) -> Result<Self, NativeError> {
        let tail = len
            .checked_sub(slot)
            .filter(|&n| n >= DIGEST_AND_OFFSET + FOOTER)
            .ok_or(CORRUPT)?;
        let prefix = || -> Result<Hash, NativeError> {
            let mut h = Sha256::new();
            let mut buffer = [0; 64 * 1024];
            for pos in (0..slot).step_by(buffer.len()) {
                let n = (slot - pos).min(buffer.len());
                read(&mut buffer[..n], pos).map_err(io_error)?;
                h.update(&buffer[..n]);
            }
            Ok(h.finalize())
        };
        let first = |out: &mut [u8]| {
            read(out, slot).map_err(io_error)?;
            if out[..32] != digest || out[32..DIGEST_AND_OFFSET] != (slot as u32).to_le_bytes() {
                return Err(CORRUPT);
            }
            out[..32].fill(0);
            Ok(Sha256::digest(out))
        };
        let last = |out: &mut [u8]| {
            read(out, slot + tail / 2).map_err(io_error)?;
            Ok(Sha256::digest(out))
        };
        let mut bytes = vec![0; tail];
        let (a, b) = bytes.split_at_mut(tail / 2);
        // One file handle, disjoint positional reads. Fall back to serial
        // verification when thread creation is unavailable.
        // The 64 KiB prefix scratch must fit even with a small RUST_MIN_STACK.
        let verifier = || thread::Builder::new().stack_size(256 * 1024);
        let (head, middle, end) = thread::scope(|scope| {
            // When both tail halves fit in one prefix chunk, there's little
            // work to overlap with a helper. Reuse the serial fallback below.
            #[cfg(target_os = "linux")]
            if tail <= 64 * 1024 && tail <= slot / 2 {
                return (None, first(a), Some(last(b)));
            }
            let head = verifier().spawn_scoped(scope, prefix).ok();
            // With a small worker, one thread can verify both tail halves
            // while the other streams the much larger launcher.
            if tail <= slot / 2 {
                let middle = first(a);
                let end = last(b);
                return (
                    head.map(|h| h.join().unwrap_or(Err(CORRUPT))),
                    middle,
                    Some(end),
                );
            }
            let end = verifier().spawn_scoped(scope, || last(b)).ok();
            let middle = first(a);
            (
                head.map(|h| h.join().unwrap_or(Err(CORRUPT))),
                middle,
                end.map(|h| h.join().unwrap_or(Err(CORRUPT))),
            )
        });
        let hashes = [
            head.unwrap_or_else(prefix)?,
            middle?,
            end.unwrap_or_else(|| last(b))?,
        ];
        if root(len, slot, hashes)[..] != digest {
            return Err(CORRUPT);
        }
        let footer = bytes.len() - FOOTER;
        let payload_len = get32(&bytes, footer + 32)? as usize;
        let worker_len = get32(&bytes, footer + 36)? as usize;
        let worker = footer.checked_sub(worker_len).ok_or(CORRUPT)?;
        let payload = worker.checked_sub(payload_len).ok_or(CORRUPT)?;
        if payload_len > MAX_PAYLOAD || payload < DIGEST_AND_OFFSET {
            return Err(CORRUPT);
        }
        let image = ::object::File::parse(&bytes[worker..footer]).map_err(|_| CORRUPT)?;
        validate_executable(&image, false)?;
        // Stage exactly the slice we hashed. The worker dominates the tail,
        // so keep that allocation rather than making a second full copy.
        Ok(Self {
            payload: payload..worker,
            worker: worker..footer,
            contract: bytes[footer..footer + 32].try_into().map_err(|_| CORRUPT)?,
            bytes,
        })
    }

    fn payload(&self) -> &[u8] {
        &self.bytes[self.payload.clone()]
    }

    fn worker(&self) -> &[u8] {
        &self.bytes[self.worker.clone()]
    }

    pub fn take_source(&mut self) -> Vec<u8> {
        self.bytes[std::mem::take(&mut self.payload)].to_vec()
    }

    fn stage(&self) -> Result<(Directory, PathBuf), NativeError> {
        stage_worker(self.worker())
    }

    fn checked_sites(&self, program: &VerifiedLoweredProgram) -> Result<Vec<u32>, NativeError> {
        entry(program)?;
        let (contract, site_starts) = codegen::artifact_identity(&program.program)?;
        if contract != self.contract {
            return Err(NativeError::Invalid("standalone program contract mismatch"));
        }
        Ok(site_starts)
    }

    fn linked<'a>(
        &self,
        program: &'a VerifiedLoweredProgram,
        site_starts: Vec<u32>,
        directory: Directory,
        executable: PathBuf,
    ) -> LinkedProgram<'a> {
        LinkedProgram {
            dev_link: false,
            program,
            #[cfg(target_os = "linux")]
            minimal: false,
            contract: self.contract,
            site_starts,
            directory,
            executable,
            sdk_time: Duration::ZERO,
            staging_time: Duration::ZERO,
            link_time: Duration::ZERO,
        }
    }

    pub fn execute(
        self,
        program: &VerifiedLoweredProgram,
        input: &MachineInput,
    ) -> Result<Execution, NativeError> {
        let sites = self.checked_sites(program)?;
        let (directory, executable) = self.stage()?;
        self.linked(program, sites, directory, executable)
            .execute(input)
    }

    /// Only overlap the trusted launcher with a recheck that needs no further
    /// external input. Dropping the continuation cancels the gated launch.
    #[cfg(windows)]
    pub fn prepare_recheck(
        self,
        eligible: bool,
    ) -> impl FnOnce(
        &VerifiedLoweredProgram,
        &MachineInput,
    ) -> Result<(Execution, Option<Duration>), NativeError> {
        struct Reservation {
            // Field order reaps the launcher before cleanup on cancellation,
            // including a failed source check, contract check or worker write.
            pending: Result<launch::Pending, NativeError>,
            directory: Directory,
        }
        let early = (eligible && cfg!(anvl_native_sdk)).then(|| {
            Directory::create().map(|directory| Reservation {
                pending: launch::Pending::start(
                    &directory,
                    &directory.0.join("program.exe"),
                    self.contract,
                ),
                directory,
            })
        });
        move |program, input| {
            let Some(reserved) = early else {
                return self
                    .execute(program, input)
                    .map(|execution| (execution, None));
            };
            let rechecked = Instant::now();
            let sites = self.checked_sites(program)?;
            // Defer directory errors until staging and launcher errors until
            // execute_worker has validated and encoded the complete input.
            let mut reservation = reserved?;
            let executable = reservation.directory.write("program.exe", self.worker())?;
            let linked = self.linked(program, sites, reservation.directory, executable);
            let pending = reservation.pending;
            let mut overlap = Duration::ZERO;
            let execution = linked.execute_worker(input, || {
                let worker = pending?.finish()?;
                overlap = rechecked.saturating_duration_since(worker.started);
                Ok(worker)
            })?;
            Ok((execution, Some(overlap)))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn development_capacity_includes_the_footer_and_rejects_impossible_hints() {
        assert_eq!(development_capacity(101, 7, 13), Some(161));
        assert_eq!(development_capacity(MAX_IMAGE - 60, 7, 13), Some(MAX_IMAGE));
        assert_eq!(development_capacity(MAX_IMAGE - 59, 7, 13), None);
        assert_eq!(development_capacity(101, MAX_PAYLOAD + 1, 13), None);
        assert_eq!(development_capacity(101, 7, u64::MAX), None);
    }

    #[test]
    fn reused_process_id_never_reopens_or_cleans_an_existing_worker() {
        let base = Directory::create().unwrap();
        let mut old = Directory::reserve(&base.0, &AtomicU64::new(0)).unwrap();
        let worker = old.write("program.exe", b"previous").unwrap();
        let mut next = Directory::reserve(&base.0, &AtomicU64::new(0)).unwrap();
        assert_ne!(old.0, next.0);
        next.write("program.exe", b"new").unwrap();
        drop(next);
        assert_eq!(fs::read(worker).unwrap(), b"previous");
    }

    #[test]
    fn reused_process_id_survives_sixteen_occupied_staging_names() {
        let base = Directory::empty().expect("private test parent");
        let pid = std::process::id();
        let previous = AtomicU64::new(0);
        let mut occupied = Vec::new();
        for index in 0_u8..16 {
            let mut old = Directory::reserve(&base.0, &previous).unwrap();
            assert_eq!(old.0, base.0.join(format!("anvl-native-{pid}-{index}")));
            old.write("program.exe", &[index]).unwrap();
            occupied.push((old, index));
        }

        let sequence = AtomicU64::new(0);
        let mut next = Directory::reserve(&base.0, &sequence).unwrap();
        assert_eq!(sequence.load(Ordering::Relaxed), 2);
        let path = next.0.clone();
        assert_eq!(path.parent(), Some(base.0.as_path()));
        next.write("program.exe", b"new").unwrap();
        drop(next);
        assert!(!path.try_exists().unwrap());
        for (old, index) in occupied {
            assert_eq!(fs::read(old.0.join("program.exe")).unwrap(), [index]);
        }
    }

    fn reader(bytes: &[u8]) -> impl Fn(&mut [u8], usize) -> std::io::Result<()> + Sync {
        move |out, offset| (&bytes[offset..]).read_exact(out)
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

    fn fixture(slot: usize, source_len: u32, worker: &[u8]) -> (Vec<u8>, [u8; 32]) {
        // A synthetic image exercises admission only. No worker is executed.
        let mut bytes = vec![0; slot + 56];
        bytes[slot + 32..slot + 36].copy_from_slice(&(slot as u32).to_le_bytes());
        bytes.extend_from_slice(b"src");
        bytes.extend_from_slice(worker);
        bytes.extend_from_slice(&[0x42; 32]);
        bytes.extend_from_slice(&source_len.to_le_bytes());
        bytes.extend_from_slice(&(worker.len() as u32).to_le_bytes());
        // Independent v3 transcript. Cover an odd tail and the split itself.
        let mid = slot + (bytes.len() - slot) / 2;
        let mut transcript = b"ANVL.image.v3\0".to_vec();
        transcript.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
        transcript.extend_from_slice(&(slot as u64).to_le_bytes());
        for part in [&bytes[..slot], &bytes[slot..mid], &bytes[mid..]] {
            transcript.extend_from_slice(&Sha256::digest(part));
        }
        let digest: [u8; 32] = Sha256::digest(&transcript).into();
        bytes[slot..slot + 32].copy_from_slice(&digest);
        (bytes, digest)
    }

    #[test]
    fn altered_launcher_source_worker_contract_or_lengths_never_reach_staging() {
        let worker = header(false, true);
        // Cover both sides of the small-worker scheduling threshold, including
        // the host-specific header in the tail size.
        let threshold = 2 * fixture(0, 3, &worker).0.len();
        for slot in [8, threshold - 1, threshold] {
            check_image_integrity(slot, &worker);
        }
    }

    fn check_image_integrity(slot: usize, worker: &[u8]) {
        let (mut bytes, digest) = fixture(slot, 3, worker);
        let decode = |bytes: &[u8]| Standalone::decode(reader(bytes), bytes.len(), slot, digest);
        let admitted = decode(&bytes).unwrap();
        assert_eq!(admitted.payload(), b"src");
        assert_eq!(admitted.worker(), worker);
        assert_eq!(admitted.contract, [0x42; 32]);
        for index in 0..bytes.len() {
            let mut changed = bytes.clone();
            changed[index] ^= 1;
            assert!(matches!(decode(&changed), Err(CORRUPT)));
        }
        bytes.pop();
        assert!(matches!(decode(&bytes), Err(CORRUPT)));
    }

    #[test]
    fn valid_digest_does_not_allow_source_to_overlap_the_digest_or_offset() {
        // 20 bytes of padding and three source bytes follow the offset.
        let worker = header(false, true);
        let decode = |source_len| {
            let (bytes, digest) = fixture(8, source_len, &worker);
            Standalone::decode(reader(&bytes), bytes.len(), 8, digest)
        };
        assert_eq!(decode(23).unwrap().payload().len(), 23);
        for length in [24, 28] {
            assert!(matches!(decode(length), Err(CORRUPT)));
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn small_tails_stay_on_the_caller_and_all_three_regions_are_checked() {
        let slot = 2 * 65_536 + 7;
        let owner = thread::current().id();
        for tail in [65_535, 65_536, 65_537] {
            let mut worker = header(false, true);
            // The fixture has 56 bytes of slot and padding, three source
            // bytes and a 40-byte footer in addition to the worker.
            worker.resize(tail - 99, 0);
            let (mut bytes, digest) = fixture(slot, 3, &worker);
            let decode = |image: &[u8]| {
                Standalone::decode(
                    |out, offset| {
                        if tail <= 65_536 && thread::current().id() != owner {
                            return Err(std::io::Error::other("off-thread small image read"));
                        }
                        reader(image)(out, offset)
                    },
                    image.len(),
                    slot,
                    digest,
                )
            };
            let admitted = decode(&bytes).unwrap();
            assert_eq!(admitted.worker(), worker);
            assert_eq!(admitted.payload(), b"src");
            let split = slot + tail / 2;
            for i in [slot - 1, slot, slot + 32, split - 1, split, slot + tail - 1] {
                bytes[i] ^= 1;
                assert!(
                    matches!(decode(&bytes), Err(CORRUPT)),
                    "tail {tail}, byte {i}"
                );
                bytes[i] ^= 1;
            }
        }
    }

    #[test]
    fn impossible_slot_or_truncated_footer_is_rejected_before_reading() {
        // An attempted read would instead yield a process I/O error.
        for offset in [181, 180, 105] {
            assert!(matches!(
                Standalone::decode(|_, _| panic!("unexpected read"), 180, offset, [1; 32]),
                Err(CORRUPT)
            ));
        }
    }

    #[test]
    fn taking_source_once_leaves_only_the_exact_worker_for_staging() {
        let worker = header(false, true);
        let (bytes, digest) = fixture(8, 3, &worker);
        let mut admitted = Standalone::decode(reader(&bytes), bytes.len(), 8, digest).unwrap();
        assert_eq!(admitted.take_source(), b"src");
        assert!(admitted.take_source().is_empty());
        let (_directory, executable) = admitted.stage().unwrap();
        assert_eq!(fs::read(executable).unwrap(), worker);
        assert_eq!(admitted.contract, [0x42; 32]);
    }

    #[test]
    fn launcher_prefix_is_verified_in_bounded_reads_including_the_partial_last_block() {
        let slot = 2 * 64 * 1024 + 7;
        let worker = header(false, true);
        let (mut bytes, digest) = fixture(slot, 3, &worker);
        let decode = |bytes: &[u8]| {
            Standalone::decode(
                |out, pos| {
                    assert!(out.len() <= 64 * 1024, "read the entire launcher at once");
                    reader(bytes)(out, pos)
                },
                bytes.len(),
                slot,
                digest,
            )
        };
        let admitted = decode(&bytes).unwrap();
        assert_eq!(admitted.worker(), worker);
        assert_eq!(admitted.payload(), b"src");
        for i in [0, 65535, 65536, slot - 1, slot, slot + 32, bytes.len() - 1] {
            bytes[i] ^= 1;
            assert!(matches!(decode(&bytes), Err(CORRUPT)));
            bytes[i] ^= 1;
        }
    }

    #[test]
    fn a_matching_digest_cannot_admit_a_foreign_or_non_executable_worker() {
        for worker in [vec![0; 64], header(true, true), header(false, false)] {
            let (bytes, digest) = fixture(8, 3, &worker);
            assert!(matches!(
                Standalone::decode(reader(&bytes), bytes.len(), 8, digest),
                Err(CORRUPT)
            ));
        }
    }
}
