//! Source-free native packages. Only the verified linker result can supply a worker.
//! The manifest describes the wire boundary. It cannot construct a lowered program.
use super::*;
use crate::shared::native::value::{Output, Outputs};
use anvl_runtime::ContractPhase;
use anvl_type::PrimitiveType;
#[cfg(target_os = "linux")]
use rustix::event::{PollFd, PollFlags, Timespec, poll};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
#[cfg(target_os = "linux")]
use std::os::fd::AsRawFd;
mod frontend;
pub use frontend::Frontend;
#[cfg(target_os = "linux")]
mod session;

// The panic-row manifest needs a matching template. The v3 image checksum
// and footer layout are unchanged, but a v3 launcher cannot read these rows.
const TAG: [u8; 16] = *b"ANVL.release.v4!";
static MARKER: Slot = Slot {
    tag: TAG,
    armed: AtomicU8::new(0),
    digest: [const { AtomicU8::new(0) }; 32],
    digest_offset: [const { AtomicU8::new(0) }; 4],
};

// The runtime ABI encodes both unit and never as zero. Preserve the distinction
// in the reply schema so an impossible return remains invalid.
#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(try_from = "u32", into = "u32")]
struct Kind(Repr);
impl From<Kind> for u32 {
    fn from(kind: Kind) -> u32 {
        match kind.0.shape() {
            Shape::Scalar(ScalarType::Never) => u32::MAX,
            _ => layout::type_id(kind.0) as u32,
        }
    }
}
impl TryFrom<u32> for Kind {
    type Error = &'static str;
    fn try_from(code: u32) -> Result<Self, Self::Error> {
        use ScalarType::*;
        if let 0x8000_0000..=0x83ff_ffff = code {
            return Ok(Self(Repr::aggregate(code & 0x03ff_ffff)));
        }
        if code == u32::MAX {
            return Ok(Self(Repr::scalar(Never)));
        }
        [Unit, Bool, Char, Usize, F32, F64]
            .into_iter()
            .chain(
                [8, 16, 32, 64, 128]
                    .into_iter()
                    .flat_map(|n| [Signed(n), Unsigned(n)]),
            )
            .find(|&k| scalar_code(k) == code)
            .map(|k| Self(Repr::scalar(k)))
            .ok_or("invalid native value kind")
    }
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(try_from = "(String, String)", into = "(String, String)")]
struct Id(DigestDescriptor);
impl From<Id> for (String, String) {
    fn from(id: Id) -> Self {
        (id.0.domain().into(), id.0.digest().into())
    }
}
impl TryFrom<(String, String)> for Id {
    type Error = &'static str;
    fn try_from((domain, digest): (String, String)) -> Result<Self, Self::Error> {
        DigestDescriptor::parse("anvl-digest/1", &domain, "sha256", &digest)
            .map(Self)
            .map_err(|_| "invalid native identity")
    }
}

#[derive(Serialize, Deserialize)]
enum Reply {
    Text,
    Boxed(Kind),
    Variants(Id, Vec<Option<Kind>>),
    Array(Kind, usize),
    Fields(Option<Id>, Vec<Kind>),
}
impl Output for Reply {
    fn text(&self) -> bool {
        matches!(self, Self::Text)
    }
    fn boxed(&self) -> Option<Repr> {
        match self {
            Self::Boxed(k) => Some(k.0),
            _ => None,
        }
    }
    fn variants(&self) -> bool {
        matches!(self, Self::Variants(..))
    }
    fn variant(&self, tag: usize) -> Option<Option<Repr>> {
        match self {
            Self::Variants(_, v) => v.get(tag).map(|kind| kind.map(|k| k.0)),
            _ => None,
        }
    }
    fn callable(&self) -> bool {
        false
    }
    fn fields(&self) -> impl Iterator<Item = Repr> {
        let (fields, count) = match self {
            Self::Fields(_, fields) => (fields.as_slice(), fields.len()),
            Self::Array(k, n) => (std::slice::from_ref(k), *n),
            _ => (&[][..], 0),
        };
        fields.iter().cycle().take(count).map(|k| k.0)
    }
    fn array(&self) -> bool {
        matches!(self, Self::Array(..))
    }
    fn definition(&self) -> Option<&DigestDescriptor> {
        match self {
            Self::Variants(id, _) | Self::Fields(Some(id), _) => Some(&id.0),
            _ => None,
        }
    }
}

#[derive(Serialize, Deserialize)]
struct FunctionSites {
    subject: Id,
    // Offsets match the worker's site numbering. Calls occupy a slot but
    // cannot report a panic. The subject digest is shared by the whole row.
    sites: Vec<Option<PanicSite>>,
}

/// Wire tuple of source node, payload tag and payload data.
#[derive(Serialize, Deserialize)]
struct PanicSite(u32, u64, u64);
impl PanicSite {
    fn payload(&self) -> Result<PanicPayload, NativeError> {
        use PanicPayload::*;
        let Self(_, tag, data) = *self;
        Ok(match (tag, data) {
            (0, 0) => Explicit("".into()), // dynamic bytes arrive with the outcome
            (1, 0) => Overflow,
            (2, 0) => DivideByZero,
            (3, 0) => InvalidShift,
            (4, 0) => Bounds,
            (5, 0) => AssertionFailed,
            (6, data) if data >> 32 <= 1 => ContractViolation {
                phase: if data >> 32 == 0 {
                    ContractPhase::Requires
                } else {
                    ContractPhase::Ensures
                },
                ordinal: data as u32,
            },
            _ => return Err(CORRUPT),
        })
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Interface {
    parameters: Vec<Option<Kind>>,
    result: Kind,
    layouts: BTreeMap<u32, Reply>,
    // Reject incompatible per-site manifests even when both maps are empty.
    #[serde(rename = "panic_rows_v1")]
    panics: BTreeMap<u32, FunctionSites>,
    #[cfg(target_os = "linux")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    scan_v1: Option<ScanPlan>,
}
impl Interface {
    fn project(linked: &LinkedProgram<'_>) -> Result<Self, NativeError> {
        let p = linked.lowered();
        let parameters = linked
            .arguments()?
            .into_iter()
            .map(|k| k.map(|k| Kind(Repr::scalar(k))))
            .collect();
        let result = Kind(linked.result());
        let mut layouts = BTreeMap::new();
        let mut pending = vec![result.0];
        while let Some(repr) = pending.pop() {
            let Some(id) = repr.aggregate_id() else {
                continue;
            };
            if layouts.contains_key(&id) {
                continue;
            }
            let l = &p.layouts[id as usize];
            let definition = l.definition.clone().map(Id);
            let mut child = |r| {
                pending.push(r);
                Kind(r)
            };
            let reply = if l.is_text {
                Reply::Text
            } else if let Some(k) = l.box_element {
                Reply::Boxed(child(k))
            } else if let Some(e) = &l.enum_schema {
                Reply::Variants(
                    definition.ok_or(CORRUPT)?,
                    e.variants
                        .iter()
                        .map(|v| v.payload.map(&mut child))
                        .collect(),
                )
            } else if let Some(a) = l.array {
                Reply::Array(child(a.element), a.count)
            } else if l.callable.is_some() {
                return Err(NativeError::Unsupported("release function-valued output"));
            } else {
                Reply::Fields(definition, l.fields.iter().map(|f| child(f.repr)).collect())
            };
            layouts.insert(id, reply);
        }
        let mut panics = BTreeMap::new();
        for (f, &base) in p.functions.iter().zip(&linked.site_starts) {
            if f.sites.iter().all(|site| site.payload.is_none()) {
                continue;
            }
            let sites = f
                .sites
                .iter()
                .map(|site| {
                    site.payload.as_ref().map(|payload| {
                        let (tag, data) = panic_code(payload);
                        PanicSite(site.node, tag, data)
                    })
                })
                .collect();
            panics.insert(
                base,
                FunctionSites {
                    subject: Id(f.subject.clone()),
                    sites,
                },
            );
        }
        Ok(Self {
            parameters,
            result,
            layouts,
            panics,
            #[cfg(target_os = "linux")]
            scan_v1: None,
        })
    }

    fn check(&self) -> Result<(), NativeError> {
        if self.parameters.len() > 128
            || (self.parameters.iter().any(Option::is_none) && self.parameters.len() != 1)
        {
            return Err(CORRUPT);
        }
        for param in &self.parameters {
            primitive(*param)?;
        }
        let check = |kind: Kind| -> Result<(), NativeError> {
            if let Some(id) = kind.0.aggregate_id()
                && !self.layouts.contains_key(&id)
            {
                return Err(CORRUPT);
            }
            Ok(())
        };
        check(self.result)?;
        #[cfg(target_os = "linux")]
        if let Some(plan) = &self.scan_v1 {
            let usize_type = Repr::scalar(ScalarType::Usize);
            let arity = match self.result.0.aggregate_id() {
                None if self.result.0 == usize_type => 1,
                Some(id) => match self.layout(id)? {
                    Reply::Fields(Some(_), fields) if fields.iter().all(|k| k.0 == usize_type) => {
                        fields.len()
                    }
                    _ => return Err(CORRUPT),
                },
                _ => return Err(CORRUPT),
            };
            if !matches!(self.parameters.as_slice(), [None])
                || !plan.valid()
                || plan.output.len() != arity
            {
                return Err(CORRUPT);
            }
        }
        for l in self.layouts.values() {
            match l {
                Reply::Text => (),
                Reply::Boxed(k) | Reply::Array(k, _) => check(*k)?,
                Reply::Fields(_, fields) => {
                    for k in fields {
                        check(*k)?;
                    }
                }
                Reply::Variants(_, variants) => {
                    for k in variants.iter().flatten() {
                        check(*k)?;
                    }
                }
            }
        }
        let mut end = 0;
        for (&base, row) in &self.panics {
            if base < end || row.sites.is_empty() {
                return Err(CORRUPT);
            }
            end = base
                .checked_add(u32::try_from(row.sites.len()).map_err(|_| CORRUPT)?)
                .ok_or(CORRUPT)?;
            for site in row.sites.iter().flatten() {
                site.payload()?;
            }
        }
        Ok(())
    }
}

fn primitive(kind: Option<Kind>) -> Result<PrimitiveType, NativeError> {
    use PrimitiveType as P;
    use ScalarType::*;
    let Some(k) = kind else {
        return Ok(P::Text);
    };
    Ok(match k.0.scalar_kind().ok_or(CORRUPT)? {
        Bool => P::Bool,
        Usize => P::Usize,
        Signed(8) => P::I8,
        Signed(16) => P::I16,
        Signed(32) => P::I32,
        Signed(64) => P::I64,
        Signed(128) => P::I128,
        Unsigned(8) => P::U8,
        Unsigned(16) => P::U16,
        Unsigned(32) => P::U32,
        Unsigned(64) => P::U64,
        Unsigned(128) => P::U128,
        _ => return Err(CORRUPT),
    })
}

impl Outputs for Interface {
    type Item = Reply;
    fn layout(&self, id: u32) -> Result<&Reply, NativeError> {
        self.layouts.get(&id).ok_or(CORRUPT)
    }
}
impl WorkerContract for Interface {
    fn arguments(&self) -> Result<Vec<Option<ScalarType>>, NativeError> {
        self.parameters
            .iter()
            .map(|k| {
                k.map(|kind| kind.0.scalar_kind().ok_or(CORRUPT))
                    .transpose()
            })
            .collect()
    }
    fn result(&self) -> Repr {
        self.result.0
    }
    fn panic_site(&self, index: u32) -> Result<(DigestDescriptor, u32, PanicPayload), NativeError> {
        let (&base, row) = self
            .panics
            .range(..=index)
            .next_back()
            .ok_or(NativeError::Protocol("panic site"))?;
        let site = row
            .sites
            .get((index - base) as usize)
            .and_then(Option::as_ref)
            .ok_or(NativeError::Protocol("panic site"))?;
        Ok((row.subject.0.clone(), site.0, site.payload()?))
    }
}

impl LinkedProgram<'_> {
    /// The launch template is a trusted compiler build input. Only this
    /// program's admitted linked worker can be embedded. Export presentation
    /// names only for result types and definitions that can report panics.
    pub fn save_release(
        &self,
        template: &'static [u8],
        output: &Path,
        display: impl FnOnce(&BTreeSet<&DigestDescriptor>, &mut dyn Write) -> Result<(), NativeError>,
    ) -> Result<(), NativeError> {
        self.save_release_with_scan(template, output, false, display)
    }

    /// Optionally include a data-only plan for an entire proven text scan.
    /// Unproved programs retain their original worker for every invocation.
    pub fn save_release_with_scan(
        &self,
        template: &'static [u8],
        output: &Path,
        single_process: bool,
        display: impl FnOnce(&BTreeSet<&DigestDescriptor>, &mut dyn Write) -> Result<(), NativeError>,
    ) -> Result<(), NativeError> {
        entry(self.program)?;
        if template.len() > MAX_IMAGE {
            return Err(NativeError::Unsupported("standalone executable size"));
        }
        let slot = digest_offset(template, &TAG)?;
        let interface = Interface::project(self)?;
        #[cfg(target_os = "linux")]
        let interface = if single_process {
            Interface {
                scan_v1: codegen::whole_scan(self.program),
                ..interface
            }
        } else {
            interface
        };
        #[cfg(not(target_os = "linux"))]
        if single_process {
            return Err(NativeError::Unsupported(
                "single-process scans require Linux x86-64",
            ));
        }
        interface.check()?;
        let visible = interface
            .layouts
            .values()
            .filter_map(Output::definition)
            .chain(interface.panics.values().map(|site| &site.subject.0))
            .collect();
        // Bound both encoders before allocating or copying the launcher image.
        let mut payload = vec![0; MAX_PAYLOAD];
        let mut writer = std::io::Cursor::new(&mut payload[..MAX_PAYLOAD - 4]);
        serde_json::to_writer(&mut writer, &interface)
            .map_err(|_| NativeError::Unsupported("release interface size"))?;
        let start = writer.position();
        display(&visible, &mut writer)?;
        let end = writer.position();
        payload.truncate(end as usize);
        put32(&mut payload, (end - start) as u32);
        self.pack(template.to_vec(), slot, &payload, output)
    }
}

enum Image {
    Portable(Standalone),
    #[cfg(target_os = "linux")]
    Sealed {
        payload: Vec<u8>,
        worker: fs::File,
        contract: [u8; 32],
    },
}
impl Image {
    fn payload(&self) -> &[u8] {
        match self {
            Self::Portable(bundle) => bundle.payload(),
            #[cfg(target_os = "linux")]
            Self::Sealed { payload, .. } => payload,
        }
    }
}

/// A worker and its checked I/O contract. Never admit a worker path from
/// arguments or the environment, or turn this into a compiler witness.
pub struct Release {
    bundle: Image,
    interface: Interface,
    display: std::ops::Range<usize>,
}
impl Release {
    pub fn current() -> Result<Self, NativeError> {
        let bundle =
            Standalone::open(&MARKER)?.ok_or(NativeError::Invalid("unpackaged launch template"))?;
        Self::admit(Image::Portable(bundle))
    }
    /// Entry point for the separate sealed launch template only.
    #[cfg(target_os = "linux")]
    pub fn session() -> Result<Self, NativeError> {
        Self::admit(session::open()?)
    }
    fn admit(bundle: Image) -> Result<Self, NativeError> {
        let bytes = bundle.payload();
        let end = bytes.len().checked_sub(4).ok_or(CORRUPT)?;
        let start = end
            .checked_sub(get32(bytes, end)? as usize)
            .ok_or(CORRUPT)?;
        let interface: Interface = serde_json::from_slice(&bytes[..start]).map_err(|_| CORRUPT)?;
        interface.check()?;
        Ok(Self {
            bundle,
            interface,
            display: start..end,
        })
    }
    pub fn parameters(&self) -> Result<Vec<PrimitiveType>, NativeError> {
        self.interface
            .parameters
            .iter()
            .copied()
            .map(primitive)
            .collect()
    }
    pub fn metadata(&self) -> &[u8] {
        &self.bundle.payload()[self.display.clone()]
    }
    /// Stage the already verified portable worker at most once per batch
    /// on hosts with executable memfds. Installed sessions are already sealed.
    #[cfg(target_os = "linux")]
    pub fn prepare_batch(&mut self) -> Result<(), NativeError> {
        if let Image::Portable(bundle) = &self.bundle
            && let Some(worker) = session::batch_worker(bundle.worker())?
        {
            self.bundle = Image::Sealed {
                payload: bundle.payload().to_vec(),
                worker,
                contract: bundle.contract,
            };
        }
        Ok(())
    }

    fn stage(&self) -> Result<(Directory, PathBuf, [u8; 32]), NativeError> {
        Ok(match &self.bundle {
            Image::Portable(bundle) => {
                let (dir, path) = bundle.stage()?;
                (dir, path, bundle.contract)
            }
            #[cfg(target_os = "linux")]
            Image::Sealed {
                worker, contract, ..
            } => {
                // Keep this exact sealed descriptor open through spawn.
                let path = PathBuf::from(format!("/proc/self/fd/{}", worker.as_raw_fd()));
                (Directory::create()?, path, *contract)
            }
        })
    }

    /// Share only the immutable, admitted image and interface. Each request
    /// gets a new private directory, sandboxed worker and validated exchange.
    pub fn execute(&self, input: &MachineInput) -> Result<Execution, NativeError> {
        let (dir, path, contract) = self.stage()?;
        self.interface
            .execute_worker(input, || Worker::launch(&dir, &path, contract, false))
    }

    /// Final operation of a one-shot launcher only. A data-only scan
    /// permanently narrows the launcher's own resource limits. No generated
    /// code may execute here. All native code still runs via execute_worker.
    #[cfg(target_os = "linux")]
    pub fn execute_once(self, input: &MachineInput) -> Result<Execution, NativeError> {
        let Some(plan) = &self.interface.scan_v1 else {
            return self.execute(input);
        };
        let started = Instant::now();
        let [anvl_runtime::RuntimeValue::Text(text)] = input.arguments() else {
            return Err(NativeError::Protocol("entry text validity"));
        };
        if text.len() > 65_536 {
            return Err(NativeError::Unsupported(
                "native text input exceeds 65536 bytes",
            ));
        }
        if !input.allocator().is_empty() {
            return Err(NativeError::InvalidInput(
                anvl_runtime::InvalidInput::ExtraAllocatorResponse,
            ));
        }
        if !input.host().is_empty() {
            return Err(NativeError::InvalidInput(
                anvl_runtime::InvalidInput::ExtraHostResponse,
            ));
        }
        restrict_scan()?;
        let kernel = Instant::now();
        let (bytes, length) = plan.evaluate(text);
        let kernel_time = kernel.elapsed();
        let value = value::decode(
            &self.interface,
            self.interface.result(),
            &bytes[..length],
            input.limits(),
            &[],
        )?;
        let wall_time = started.elapsed();
        if wall_time > TIMEOUT {
            return Err(NativeError::Protocol("native time limit"));
        }
        Ok(Execution {
            observation: SemanticObservation::new(
                true,
                Some(Outcome::Return(value)),
                None,
                None,
                [],
                vec![],
                [],
            ),
            wall_time,
            kernel_time,
        })
    }

    /// Authenticate one sandboxed child before the caller supplies input.
    /// No ANVL code has run. Dropping the reservation cancels it.
    #[cfg(target_os = "linux")]
    pub fn prewarm(&self) -> Result<PreparedWorker<'_>, NativeError> {
        let (dir, path, contract) = self.stage()?;
        Ok(PreparedWorker {
            worker: Worker::launch(&dir, &path, contract, true)?,
            _directory: dir,
            interface: &self.interface,
        })
    }
}

#[cfg(target_os = "linux")]
fn restrict_scan() -> Result<(), NativeError> {
    use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};
    rustix::thread::set_no_new_privs(true).map_err(|e| io_error(e.into()))?;
    // Preserve any stricter limits inherited from the caller.
    for (resource, cap) in [
        (Resource::Cpu, TIMEOUT.as_secs()),
        (Resource::As, 512 << 20),
        (Resource::Stack, 64 << 20),
        (Resource::Nofile, 16),
    ] {
        let old = getrlimit(resource);
        let restrict = |limit: Option<u64>| Some(limit.unwrap_or(cap).min(cap));
        setrlimit(
            resource,
            Rlimit {
                current: restrict(old.current),
                maximum: restrict(old.maximum),
            },
        )
        .map_err(|e| io_error(e.into()))?;
    }
    Ok(())
}

/// Bound to one release and consumed by exactly one exchange. Drop the
/// child before removing its private directory, including on input errors.
#[cfg(target_os = "linux")]
pub struct PreparedWorker<'a> {
    worker: Worker,
    _directory: Directory,
    interface: &'a Interface,
}

#[cfg(target_os = "linux")]
fn wait_pipe(file: &fs::File, events: PollFlags, deadline: Instant) -> std::io::Result<()> {
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(std::io::ErrorKind::TimedOut.into());
        }
        let timeout = Timespec::try_from(left).map_err(|_| std::io::ErrorKind::InvalidInput)?;
        match poll(&mut [PollFd::new(file, events)], Some(&timeout)) {
            Ok(0) => return Err(std::io::ErrorKind::TimedOut.into()),
            Ok(_) => return Ok(()), // Read/write distinguishes EOF and pipe errors.
            Err(rustix::io::Errno::INTR) => continue,
            Err(e) => return Err(e.into()),
        }
    }
}

#[cfg(target_os = "linux")]
impl PreparedWorker<'_> {
    /// The launcher uses dedicated, unbuffered batch pipes. Account for
    /// readiness delivery and partial input against the same worker deadline.
    pub fn announce(&self, output: &mut fs::File) -> std::io::Result<()> {
        wait_pipe(output, PollFlags::OUT, self.worker.started + TIMEOUT)?;
        output.write_all(&[0; 4])
    }

    pub fn read_exact(&self, input: &mut fs::File, mut bytes: &mut [u8]) -> std::io::Result<()> {
        while !bytes.is_empty() {
            wait_pipe(input, PollFlags::IN, self.worker.started + TIMEOUT)?;
            match input.read(bytes) {
                Ok(0) => return Err(std::io::ErrorKind::UnexpectedEof.into()),
                Ok(n) => bytes = &mut bytes[n..],
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }

    pub fn execute(self, input: &MachineInput) -> Result<Execution, NativeError> {
        self.interface.execute_worker(input, || Ok(self.worker))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "linux")]
    #[test]
    fn reject_malformed_scan_before_evaluation() {
        let mut interface = Interface {
            parameters: vec![None],
            result: Kind(Repr::scalar(ScalarType::Usize)),
            layouts: BTreeMap::new(),
            panics: BTreeMap::new(),
            scan_v1: Some(ScanPlan {
                transitions: vec![8; 129],
                output: vec![ScanField::Count],
            }),
        };
        interface.check().unwrap();
        for n in [0, 128, 130, 129 * 3, 129 * 16] {
            interface.scan_v1.as_mut().unwrap().transitions = vec![0; n];
            assert_eq!(interface.check(), Err(CORRUPT));
        }
        interface.scan_v1.as_mut().unwrap().transitions = vec![0; 129 * 2];
        for invalid in [2, 10, 16, 255] {
            interface.scan_v1.as_mut().unwrap().transitions[257] = invalid;
            assert_eq!(interface.check(), Err(CORRUPT));
        }
        interface.scan_v1.as_mut().unwrap().transitions[257] = 9;
        interface.check().unwrap();
        interface.parameters.clear();
        assert_eq!(interface.check(), Err(CORRUPT));
        interface.parameters.push(Some(interface.result));
        assert_eq!(interface.check(), Err(CORRUPT));
        interface.parameters[0] = None;
        interface.result = Kind(Repr::scalar(ScalarType::Bool));
        assert_eq!(interface.check(), Err(CORRUPT));
        interface.result = Kind(Repr::aggregate(0));
        let size = Kind(Repr::scalar(ScalarType::Usize));
        let id = Id(
            DigestDescriptor::parse("anvl-digest/1", "node-v1", "sha256", &"a".repeat(64)).unwrap(),
        );
        interface
            .layouts
            .insert(0, Reply::Fields(Some(id.clone()), vec![size; 2]));
        assert_eq!(interface.check(), Err(CORRUPT));
        interface
            .scan_v1
            .as_mut()
            .unwrap()
            .output
            .push(ScanField::Bytes);
        interface.check().unwrap();
        interface
            .layouts
            .insert(0, Reply::Fields(None, vec![size; 2]));
        assert_eq!(interface.check(), Err(CORRUPT));
        interface.layouts.insert(
            0,
            Reply::Fields(
                Some(id.clone()),
                vec![size, Kind(Repr::scalar(ScalarType::Bool))],
            ),
        );
        assert_eq!(interface.check(), Err(CORRUPT));
        for n in [0, 9] {
            interface
                .layouts
                .insert(0, Reply::Fields(Some(id.clone()), vec![size; n]));
            interface.scan_v1.as_mut().unwrap().output = vec![ScanField::Bytes; n];
            assert_eq!(interface.check(), Err(CORRUPT));
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn prewarm_deadline_is_absolute_even_with_input_pending() {
        let (reader, writer) = rustix::pipe::pipe().unwrap();
        let file = fs::File::from(reader);
        rustix::io::write(writer, b"x").unwrap();
        wait_pipe(&file, PollFlags::IN, Instant::now() + TIMEOUT).unwrap();
        let error = wait_pipe(&file, PollFlags::IN, Instant::now()).unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::TimedOut);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn batch_preserves_metadata_contract_and_the_same_sealed_worker() {
        use rustix::io::{FdFlags, fcntl_getfd};
        use std::os::unix::fs::MetadataExt;

        // Synthetic image for staging only. No worker is executed.
        let mut release = Release {
            bundle: Image::Portable(Standalone {
                bytes: b"metadata\x7fELFtail".to_vec(),
                payload: 0..8,
                worker: 8..12,
                contract: [17; 32],
            }),
            interface: Interface {
                parameters: vec![None],
                result: Kind(Repr::scalar(ScalarType::Bool)),
                layouts: BTreeMap::new(),
                panics: BTreeMap::new(),
                #[cfg(target_os = "linux")]
                scan_v1: None,
            },
            display: 0..8,
        };
        let mut identity = None;
        for _ in 0..2 {
            release.prepare_batch().unwrap();
            assert_eq!(release.metadata(), b"metadata");
            let Image::Sealed {
                worker, contract, ..
            } = &release.bundle
            else {
                // A host that creates non-executable memfds should keep
                // the original portable image. Don't accept that fallback
                // silently on a host where executable memfds work.
                use rustix::fs::{Access, MemfdFlags, access, memfd_create};
                let probe = memfd_create("probe", MemfdFlags::ALLOW_SEALING).unwrap();
                assert!(
                    access(
                        format!("/proc/self/fd/{}", probe.as_raw_fd()),
                        Access::EXEC_OK
                    )
                    .is_err()
                );
                assert!(identity.is_none());
                return;
            };
            assert_eq!(contract, &[17; 32]);
            let m = worker.metadata().unwrap();
            assert_eq!(m.len(), 4);
            assert_eq!(m.mode() & 0o777, 0o500);
            assert!(fcntl_getfd(worker).unwrap().contains(FdFlags::CLOEXEC));
            assert!(worker.write_at(b"x", 0).is_err());
            let mut bytes = [0; 4];
            worker.read_exact_at(&mut bytes, 0).unwrap();
            assert_eq!(&bytes, b"\x7fELF");
            let id = (m.dev(), m.ino());
            assert_eq!(*identity.get_or_insert(id), id);
        }
    }

    #[test]
    fn panic_ranges_preserve_call_holes_and_reject_overlap() {
        let row = |digit: &str| FunctionSites {
            subject: Id::try_from(("definition-v2".into(), digit.repeat(64))).unwrap(),
            sites: vec![None, Some(PanicSite(19, 2, 0))],
        };
        let mut interface = Interface {
            parameters: vec![],
            result: Kind(Repr::scalar(ScalarType::Unit)),
            layouts: BTreeMap::new(),
            #[cfg(target_os = "linux")]
            scan_v1: None,
            panics: BTreeMap::from([(1, row("a")), (5, row("b"))]),
        };
        interface.check().unwrap();
        for index in [0, 1, 3, 4, 5, 7, u32::MAX] {
            assert!(interface.panic_site(index).is_err());
        }
        for (index, digit) in [(2, "a"), (6, "b")] {
            let (id, node, payload) = interface.panic_site(index).unwrap();
            assert_eq!(id.digest(), digit.repeat(64));
            assert_eq!(node, 19);
            assert_eq!(payload, PanicPayload::DivideByZero);
        }
        interface.panics.insert(2, row("c"));
        assert_eq!(interface.check(), Err(CORRUPT));
    }

    #[test]
    fn reject_dangling_result_layouts_and_invalid_arguments_before_launch() {
        let mut interface = Interface {
            parameters: vec![None],
            result: Kind(Repr::aggregate(3)),
            layouts: BTreeMap::from([(3, Reply::Fields(None, vec![Kind(Repr::aggregate(7))]))]),
            panics: BTreeMap::new(),
            #[cfg(target_os = "linux")]
            scan_v1: None,
        };
        assert_eq!(interface.check(), Err(CORRUPT));
        interface.layouts.insert(7, Reply::Text);
        interface.check().unwrap();
        interface
            .parameters
            .push(Some(Kind(Repr::scalar(ScalarType::Bool))));
        assert_eq!(interface.check(), Err(CORRUPT));
        interface.parameters = vec![Some(Kind(Repr::aggregate(7)))];
        assert_eq!(interface.check(), Err(CORRUPT));
    }

    #[test]
    fn reply_codes_distinguish_unit_never_and_exact_integer_widths() {
        for (code, kind) in [
            (0, ScalarType::Unit),
            (u32::MAX, ScalarType::Never),
            (0x180, ScalarType::Signed(128)),
            (0x240, ScalarType::Usize),
            (64, ScalarType::Unsigned(64)),
        ] {
            assert_eq!(Kind::try_from(code).unwrap().0, Repr::scalar(kind));
            assert_eq!(u32::from(Kind(Repr::scalar(kind))), code);
        }
        for code in [24, 0x10f, 0x8400_0000] {
            assert!(Kind::try_from(code).is_err());
        }
    }
}
