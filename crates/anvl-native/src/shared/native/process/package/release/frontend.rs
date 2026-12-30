//! A trusted build binds its ordered compiler inputs to a verified dev link.
//! The digest detects stale inputs and damage. Only the build can supply bytes.
use super::*;

#[cfg(anvl_built_frontend)]
const BUILT: Option<&[u8]> = Some(include_bytes!(env!("ANVL_BUILT_FRONTEND")));
#[cfg(not(anvl_built_frontend))]
const BUILT: Option<&[u8]> = None;

const MISMATCH: NativeError = NativeError::Invalid("built frontend mismatch");
const SHAPE: NativeError = NativeError::Invalid("built frontend requires text -> text");

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Description {
    contract: [u8; 32],
    infallible_requests: bool,
    interface: Interface,
}

impl Description {
    fn check(&self) -> Result<(), NativeError> {
        let interface = &self.interface;
        interface.check()?;
        if !matches!(interface.parameters.as_slice(), [None])
            || interface.layouts.len() != 1
            || !matches!(
                interface
                    .result
                    .0
                    .aggregate_id()
                    .and_then(|id| interface.layouts.get(&id)),
                Some(Reply::Text)
            )
        {
            return Err(SHAPE);
        }
        Ok(())
    }
}

// Hash stable runtime inputs, not a second build's timestamped object. The
// actual linked runtime is covered by the original contract and image bytes.
fn binding(sources: &[(&str, &str)], body: &[u8]) -> Result<[u8; 32], NativeError> {
    if !matches!(sources.first(), Some(("main", _))) {
        return Err(MISMATCH);
    }
    let target = host_target()?;
    let mut hash = Sha256::new();
    hash.update(b"ANVL.built-frontend.v1\0");
    let mut field = |bytes: &[u8]| {
        hash.update((bytes.len() as u64).to_le_bytes());
        hash.update(bytes);
    };
    field(target.triple().as_bytes());
    field(target.cpu().as_bytes());
    field(target.abi_version().as_bytes());
    field(target.runtime_abi_version().as_bytes());
    field(include_bytes!("../../../../native-sdk.json"));
    field(include_bytes!("../../../../native_runtime.c"));
    field(include_bytes!("../../../../native_numeric.h"));
    field(include_bytes!("../../../../native_aggregate_runtime.h"));
    field(include_bytes!("../../../../native_owned_runtime.h"));
    #[cfg(windows)]
    field(include_bytes!("../../../../native_launcher_windows.c"));
    #[cfg(target_os = "linux")]
    field(include_bytes!("../../../../native_sandbox_linux.h"));
    field(&(sources.len() as u64).to_le_bytes());
    let mut names = BTreeSet::new();
    for &(name, source) in sources {
        if name.is_empty() || !names.insert(name) {
            return Err(MISMATCH);
        }
        field(name.as_bytes());
        field(source.as_bytes());
    }
    field(body);
    Ok(hash.finalize().into())
}

impl LinkedProgram<'_> {
    /// The build must supply the exact modules used to compile this worker,
    /// starting with ("main", entry_source). No program is run here.
    pub fn frontend_bundle(&self, sources: &[(&str, &str)]) -> Result<Vec<u8>, NativeError> {
        let program = self.lowered();
        if !self.dev_link || program.stream {
            return Err(NativeError::Invalid(
                "built frontend requires a development link",
            ));
        }
        entry(self.program)?;
        if !text_entry(program)
            || program.functions[program.entry as usize]
                .signature
                .result_wire
                .class
                != WireClass::Address
        {
            return Err(SHAPE);
        }
        let (contract, starts) = codegen::artifact_identity(program)?;
        if contract != self.contract || starts != self.site_starts {
            return Err(MISMATCH);
        }
        let description = Description {
            contract,
            infallible_requests: self.only_infallible_requests(),
            interface: Interface::project(self)?,
        };
        description.check()?;

        // Digest, little-endian description length, description, exact image.
        let mut bytes = vec![0; 36 + MAX_PAYLOAD];
        let mut writer = std::io::Cursor::new(&mut bytes[36..]);
        serde_json::to_writer(&mut writer, &description).map_err(|_| MISMATCH)?;
        let size = writer.position() as usize;
        bytes[32..36].copy_from_slice(&(size as u32).to_le_bytes());
        bytes.truncate(36 + size);
        let start = bytes.len();
        let file = fs::File::open(&self.executable).map_err(io_error)?;
        let metadata = file.metadata().map_err(io_error)?;
        if !metadata.is_file() || metadata.len() == 0 || metadata.len() > (MAX_IMAGE - start) as u64
        {
            return Err(MISMATCH);
        }
        let count = file
            .take(metadata.len() + 1)
            .read_to_end(&mut bytes)
            .map_err(io_error)?;
        if count as u64 != metadata.len() {
            return Err(MISMATCH);
        }
        validate_executable(
            &::object::File::parse(&bytes[start..]).map_err(|_| CORRUPT)?,
            false,
        )?;
        let digest = binding(sources, &bytes[32..])?;
        bytes[..32].copy_from_slice(&digest);
        Ok(bytes)
    }
}

fn decode<'a>(
    sources: &[(&str, &str)],
    bytes: &'a [u8],
) -> Result<(Description, &'a [u8]), NativeError> {
    if !(36..=MAX_IMAGE).contains(&bytes.len()) || binding(sources, &bytes[32..])? != bytes[..32] {
        return Err(MISMATCH);
    }
    let size = get32(bytes, 32)? as usize;
    if size > MAX_PAYLOAD || size >= bytes.len() - 36 {
        return Err(MISMATCH);
    }
    let (metadata, worker) = bytes[36..].split_at(size);
    let description: Description = serde_json::from_slice(metadata).map_err(|_| MISMATCH)?;
    description.check()?;
    validate_executable(&::object::File::parse(worker).map_err(|_| CORRUPT)?, false)?;
    Ok((description, worker))
}

/// One fresh staging directory per preparation. No worker survives a call.
pub struct Frontend {
    description: Description,
    directory: Directory,
    executable: PathBuf,
}

impl Frontend {
    pub fn prepare(sources: &[(&str, &str)], workers: NonZeroUsize) -> Result<Self, NativeError> {
        let bytes = BUILT.ok_or(NativeError::Unsupported("no built frontend"))?;
        RUNTIME.map_err(|reason| NativeError::Sdk(reason.into()))?;
        let sdk = admit_sdk(host_target()?)?;
        // Stage only the trusted launcher early. Verification errors still take
        // precedence over staging errors, and no worker bytes are written yet.
        #[cfg(windows)]
        let directory = Directory::create();
        sdk.check_link_inputs_with_workers(workers.get())
            .map_err(NativeError::Sdk)?;
        #[cfg(windows)]
        if std::env::var_os("SystemRoot").is_none() {
            return Err(NativeError::Invalid("SystemRoot"));
        }
        let (description, worker) = decode(sources, bytes)?;
        #[cfg(windows)]
        let (directory, executable) = {
            let mut directory = directory?;
            let executable = directory.write("program.exe", worker)?;
            (directory, executable)
        };
        #[cfg(not(windows))]
        let (directory, executable) = stage_worker(worker)?;
        Ok(Self {
            description,
            directory,
            executable,
        })
    }

    pub fn execute(&self, input: &MachineInput) -> Result<Execution, NativeError> {
        let local = self.description.infallible_requests && ordinary_resources(input);
        self.description.interface.run_staged(
            input,
            local,
            &self.directory,
            &self.executable,
            self.description.contract,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordered_binding_covers_names_boundaries_and_entry() {
        let files = [("main", "entry"), ("ab", "c"), ("z", "last")];
        let original = binding(&files, b"image").unwrap();
        for changed in [
            [files[0], files[2], files[1]],
            [files[0], ("a", "bc"), files[2]],
            [files[0], ("ab", "d"), files[2]],
            [("main", "other"), files[1], files[2]],
        ] {
            assert_ne!(binding(&changed, b"image").unwrap(), original);
        }
        assert_eq!(binding(&files[1..], b"image"), Err(MISMATCH));
        assert_eq!(binding(&[files[0], files[0]], b"image"), Err(MISMATCH));
    }

    #[cfg(not(anvl_built_frontend))]
    #[test]
    fn missing_frontend_is_not_a_runtime_lookup() {
        assert_eq!(
            Frontend::prepare(&[], NonZeroUsize::MIN).err(),
            Some(NativeError::Unsupported("no built frontend"))
        );
    }

    #[cfg(anvl_native_sdk)]
    #[test]
    fn frontend_binds_text_shape_contract_and_worker_before_staging() {
        use crate::shared::native::conformance::lowered;
        let source = r#"module main;fn main(src:text)->text !{alloc,panic}{text::concat(src,"!")}"#;
        let sources = [("main", source)];
        let program = lowered(source);
        let options = Options {
            optimization: Optimization::None,
            verifier: true,
            ..Options::default()
        };
        let artifact = compile(&program, &options).unwrap();
        let linked = artifact.link(NonZeroUsize::MIN).unwrap();
        let mut bytes = linked.frontend_bundle(&sources).unwrap();
        let (mut description, image) = decode(&sources, &bytes).unwrap();
        assert_eq!(description.contract, linked.contract);
        assert!(description.infallible_requests);
        assert_eq!(image, fs::read(&linked.executable).unwrap());
        assert_eq!(description.interface.arguments().unwrap(), [None]);
        description.interface.parameters = vec![Some(Kind(Repr::scalar(ScalarType::Bool)))];
        assert_eq!(description.check(), Err(SHAPE));
        description.interface.parameters = vec![None];
        description.interface.result = Kind(Repr::scalar(ScalarType::Bool));
        assert_eq!(description.check(), Err(SHAPE));
        assert_eq!(decode(&[("main", "changed")], &bytes).err(), Some(MISMATCH));
        for at in [0, 32, 36, bytes.len() - 1] {
            bytes[at] ^= 1;
            assert_eq!(decode(&sources, &bytes).err(), Some(MISMATCH));
            bytes[at] ^= 1;
        }
        assert_eq!(decode(&sources, &bytes[..35]).err(), Some(MISMATCH));
        let release = artifact.link_release(NonZeroUsize::MIN).unwrap();
        assert_eq!(
            release.frontend_bundle(&sources).err(),
            Some(NativeError::Invalid(
                "built frontend requires a development link"
            ))
        );
    }
}
