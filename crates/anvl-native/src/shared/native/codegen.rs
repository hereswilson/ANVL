use super::*;
use anvl_runtime::{BinaryOperator as B, UnaryOperator as U};
use cranelift_codegen::{
    Context,
    control::ControlPlane,
    ir::condcodes::{FloatCC, IntCC},
    ir::{
        AbiParam, BlockArg, ExtFuncData, ExternalName, GlobalValueData, InstBuilder, MemFlagsData,
        SourceLoc, StackSlotData, StackSlotKind, UserExternalName, UserFuncName, Value, types,
    },
    settings::{self, Configurable},
};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use rustc_hash::FxHashMap;
use sha2::{Digest, Sha256};
use smallvec::SmallVec;
use std::time::Instant;

#[cfg(test)]
mod array_tests;
pub(super) mod arrays;
mod bounds;
mod scan;
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
pub(super) use scan::whole_scan;
#[cfg(test)]
mod scan_tests;
mod session;
pub use session::SessionCodegen;
pub(super) mod storage;
#[cfg(test)]
mod test_support;
mod text;

type Values = SmallVec<[Value; 4]>;

#[cfg(all(test, anvl_native_sdk))]
#[derive(Clone, Copy)]
pub(super) enum TestFault {
    None,
    OmitNaN,
    ZeroExtend,
}
#[cfg(all(test, anvl_native_sdk))]
std::thread_local! { static TEST_FAULT: std::cell::Cell<TestFault> = const { std::cell::Cell::new(TestFault::None) }; }
#[cfg(all(test, anvl_native_sdk))]
pub(super) fn with_fault<T>(fault: TestFault, run: impl FnOnce() -> T) -> T {
    struct Restore(TestFault);
    impl Drop for Restore {
        fn drop(&mut self) {
            TEST_FAULT.set(self.0);
        }
    }
    let _restore = Restore(TEST_FAULT.replace(fault));
    run()
}

pub(super) fn policy_code(policy: ConversionPolicy) -> u64 {
    match policy {
        ConversionPolicy::Exact => 0,
        ConversionPolicy::Wrapping => 1,
        ConversionPolicy::Saturating => 2,
        ConversionPolicy::Trunc => 3,
        ConversionPolicy::Round => 4,
        ConversionPolicy::Floor => 5,
        ConversionPolicy::Ceil => 6,
        ConversionPolicy::Checked => 7,
    }
}
pub(super) fn binary_code(op: B) -> u64 {
    match op {
        B::Add => 0,
        B::Subtract => 1,
        B::Multiply => 2,
        B::Divide => 3,
        B::Remainder => 4,
        B::BitAnd => 5,
        B::BitOr => 6,
        B::BitXor => 7,
        B::ShiftLeft => 8,
        B::ShiftRight => 9,
        B::Equal => 10,
        B::NotEqual => 11,
        B::Less => 12,
        B::LessEqual => 13,
        B::Greater => 14,
        B::GreaterEqual => 15,
    }
}
struct Metadata {
    layouts: Vec<layout::ValueLayout>,
    signatures: Vec<ir::Signature>,
    site_starts: Vec<u32>,
    literal_starts: Vec<u32>,
    helper_cc: isa::CallConv,
}
pub(super) fn ty(k: ScalarType) -> Result<ir::Type, NativeError> {
    Ok(match k {
        ScalarType::F32 => types::F32,
        ScalarType::F64 => types::F64,
        ScalarType::Bool | ScalarType::Signed(8) | ScalarType::Unsigned(8) => types::I8,
        ScalarType::Signed(16) | ScalarType::Unsigned(16) => types::I16,
        ScalarType::Char | ScalarType::Signed(32) | ScalarType::Unsigned(32) => types::I32,
        ScalarType::Usize | ScalarType::Signed(64) | ScalarType::Unsigned(64) => types::I64,
        _ => return Err(NativeError::Unsupported("scalar instruction width")),
    })
}
fn lanes(repr: Repr, meta: &Metadata) -> Vec<ir::Type> {
    layout::cells(repr, &meta.layouts)
        .iter()
        .map(|c| c.ty)
        .collect()
}
const STACK_LIMIT: usize = 16 * 1024 * 1024;

fn create_slot(
    b: &mut FunctionBuilder<'_>,
    repr: Repr,
    p: &LoweredProgram,
    bytes: &mut usize,
) -> Result<ir::StackSlot, NativeError> {
    let size = repr.size(&p.layouts).max(1);
    *bytes = bytes
        .checked_add(size)
        .filter(|n| *n <= STACK_LIMIT)
        .ok_or(NativeError::Unsupported("native stack storage budget"))?;
    Ok(b.create_sized_stack_slot(StackSlotData::new(
        StackSlotKind::ExplicitSlot,
        size as u32,
        repr.alignment(&p.layouts).trailing_zeros() as u8,
    )))
}
fn wire_types(w: &WireValue) -> Vec<ir::Type> {
    if w.class == WireClass::Address {
        return vec![types::I64];
    }
    w.lanes
        .iter()
        .flatten()
        .map(|(k, _)| match k {
            ScalarType::F32 => types::F32,
            ScalarType::F64 => types::F64,
            _ => types::I64,
        })
        .collect()
}
fn signature(s: &Signature, target: Target) -> ir::Signature {
    // Cranelift's SystemV uses AAPCS64 registers on Linux AArch64.
    // Both x64 targets keep the private SysV convention. Helpers use the platform ABI.
    let cc = match target.register_convention() {
        RegisterConvention::SysV64 => isa::CallConv::SystemV,
        RegisterConvention::Aapcs64 => isa::CallConv::SystemV,
        RegisterConvention::PlatformC => unreachable!("LLVM-only target rejected at ISA selection"),
    };
    let mut out = ir::Signature::new(cc);
    if s.result_wire.class == WireClass::Address {
        out.params.push(AbiParam::new(types::I64));
    }
    for (_, _, wire) in &s.parameters {
        out.params
            .extend(wire_types(wire).into_iter().map(AbiParam::new));
    }
    if s.result_wire.class != WireClass::Address {
        out.returns
            .extend(wire_types(&s.result_wire).into_iter().map(AbiParam::new));
    }
    out
}
pub(super) fn isa(target: Target, options: &Options) -> Result<isa::OwnedTargetIsa, NativeError> {
    if matches!(
        target,
        Target::Freestanding(_) | Target::DarwinX64V2 | Target::DarwinArm64
    ) {
        return Err(NativeError::Unsupported("LLVM-only target"));
    }
    let mut flags = settings::builder();
    for (key, value) in [
        (
            "opt_level",
            if options.optimization == Optimization::Speed {
                "speed"
            } else {
                "none"
            },
        ),
        (
            "enable_verifier",
            if options.verifier || cfg!(debug_assertions) || std::env::var_os("CI").is_some() {
                "true"
            } else {
                "false"
            },
        ),
        ("unwind_info", "true"),
        ("enable_probestack", "true"),
        ("probestack_strategy", "inline"),
        ("is_pic", "false"),
        ("enable_multi_ret_implicit_sret", "false"),
    ] {
        flags
            .set(key, value)
            .map_err(|e| NativeError::Codegen(e.to_string()))?;
    }
    let mut builder = isa::lookup(
        target
            .triple()
            .parse()
            .map_err(|_| NativeError::Invalid("target triple"))?,
    )
    .map_err(|e| NativeError::Codegen(e.to_string()))?;
    if matches!(target, Target::WindowsX64V2 | Target::LinuxX64V2) {
        builder
            .enable(target.cpu())
            .map_err(|e| NativeError::Codegen(e.to_string()))?;
    }
    builder
        .finish(settings::Flags::new(flags))
        .map_err(|e| NativeError::Codegen(e.to_string()))
}
/// Reconstruct the same artifact identity and panic map on source re-admission.
pub(super) fn artifact_identity(p: &LoweredProgram) -> Result<([u8; 32], Vec<u32>), NativeError> {
    let mut starts = Vec::with_capacity(p.functions.len());
    let mut sites = 0u32;
    let mut hash = Sha256::new();
    hash.update(b"anvl-native-artifact/1\0");
    hash.update(p.target.triple());
    hash.update(p.target.cpu());
    hash.update(p.target.abi_version());
    hash.update(p.target.runtime_abi_version());
    match p.target {
        Target::WindowsX64V2 | Target::LinuxX64V2 => hash.update(RUNTIME.unwrap_or_default()),
        // The cross-object has no admitted runtime yet. Its identity must not
        // depend on the presence or bytes of the build host's x64 runtime.
        #[cfg(feature = "native-arm64")]
        Target::LinuxArm64 => hash.update(b"anvl-unlinked-object/1\0"),
        Target::DarwinX64V2 | Target::DarwinArm64 => hash.update(b"anvl-unlinked-object/1\0"),
        Target::Freestanding(_) => return Err(NativeError::Unsupported("LLVM-only target")),
    }
    for f in &p.functions {
        starts.push(sites);
        sites = sites
            .checked_add(
                u32::try_from(f.sites.len()).map_err(|_| NativeError::Invalid("site count"))?,
            )
            .ok_or(NativeError::Invalid("site count"))?;
        hash.update(f.subject.domain());
        hash.update(f.subject.digest());
        for site in &f.sites {
            hash.update(site.origin.to_le_bytes());
            hash.update(site.node.to_le_bytes());
            hash.update([u8::from(site.provenance.is_some())]);
            hash.update(site.provenance.unwrap_or(u32::MAX).to_le_bytes());
            if let Some(payload) = &site.payload {
                let (tag, data) = panic_code(payload);
                hash.update(tag.to_le_bytes());
                hash.update(data.to_le_bytes());
                if let anvl_runtime::PanicPayload::Explicit(s) = payload {
                    hash.update(s.as_bytes());
                }
            }
        }
    }
    Ok((hash.finalize().into(), starts))
}

pub fn compile<'a>(
    program: &'a VerifiedLoweredProgram,
    options: &Options,
) -> Result<Artifact<'a>, NativeError> {
    compile_inner(program, options, false, None)
}

/// Prefer a freestanding Linux worker for release packaging. Decide once,
/// before linking. A link or execution failure never triggers a retry.
pub fn compile_minimal<'a>(
    program: &'a VerifiedLoweredProgram,
    options: &Options,
) -> Result<Artifact<'a>, NativeError> {
    compile_inner(program, options, true, None)
}

fn compile_inner<'a>(
    program: &'a VerifiedLoweredProgram,
    options: &Options,
    prefer_minimal: bool,
    mut session: Option<&mut SessionCodegen>,
) -> Result<Artifact<'a>, NativeError> {
    let started = Instant::now();
    let p = &program.program;
    if p.stream {
        return Err(NativeError::Unsupported("private stream route"));
    }
    let isa = isa(p.target, options)?;
    let (contract, site_starts) = artifact_identity(p)?;
    let mut metadata = Metadata {
        layouts: layout::collect(p)?,
        signatures: p
            .functions
            .iter()
            .map(|f| signature(&f.signature, p.target))
            .collect(),
        site_starts,
        literal_starts: Vec::with_capacity(p.functions.len()),
        helper_cc: isa.default_call_conv(),
    };
    for f in &p.functions {
        let mut count = 0usize;
        for r in f.types.iter().flatten() {
            let n = if r.pointee().is_some() {
                1
            } else if let Some(id) = r.aggregate_id() {
                metadata.layouts[id as usize].cells.len()
            } else {
                r.scalar_kind().unwrap().bytes().div_ceil(8)
            };
            count = count
                .checked_add(n)
                .filter(|n| *n <= 2_000_000)
                .ok_or(NativeError::Unsupported("native flattened function budget"))?;
        }
    }
    let mut literals = 0u32;
    for f in &p.functions {
        metadata.literal_starts.push(literals);
        literals = literals
            .checked_add(
                u32::try_from(f.literals.len())
                    .map_err(|_| NativeError::Invalid("literal count"))?,
            )
            .ok_or(NativeError::Invalid("literal count"))?;
    }
    let hits = session
        .as_deref_mut()
        .map(|s| s.prepare(p, &options.debug, &metadata, &*isa))
        .unwrap_or_default();
    let comparing = session.as_deref().is_some_and(SessionCodegen::comparing);
    struct Worker {
        context: Context,
        frontend: FunctionBuilderContext,
    }
    let init = || Worker {
        context: Context::new(),
        frontend: FunctionBuilderContext::new(),
    };
    let build = |id: usize, w: &mut Worker| {
        if !comparing && let Some(Some(hit)) = hits.get(id) {
            return Ok(hit.clone());
        }
        let result = (|| {
            if id > p.functions.len() {
                build_panic_bridge(
                    &metadata,
                    &mut w.context.func,
                    &mut w.frontend,
                    isa.frontend_config(),
                );
            } else if id == p.functions.len() {
                build_entry(
                    p,
                    &metadata,
                    &mut w.context.func,
                    &mut w.frontend,
                    isa.frontend_config(),
                )?;
            } else {
                build_function(
                    p,
                    id,
                    &metadata,
                    options,
                    &mut w.context.func,
                    &mut w.frontend,
                    isa.frontend_config(),
                )?;
            }
            let names = w
                .context
                .func
                .params
                .user_named_funcs()
                .values()
                .cloned()
                .collect::<Vec<_>>();
            if prefer_minimal
                && id == p.entry as usize
                && names.iter().any(|n| n.namespace == arrays::ENTRY_ARRAY_NS)
            {
                return Err(NativeError::Unsupported("native stack storage budget"));
            }
            let code = w
                .context
                .compile(&*isa, &mut ControlPlane::default())
                .map_err(|e| NativeError::Codegen(format!("function {id}: {:?}", e.inner)))?;
            let relocs = code
                .buffer
                .relocs()
                .iter()
                .map(|r| {
                    let FinalizedRelocTarget::ExternalName(ExternalName::User(n)) = &r.target
                    else {
                        return Err(NativeError::Object("unsupported relocation target".into()));
                    };
                    let name = &names[n.as_u32() as usize];
                    Ok((r.offset, r.kind, name.namespace, name.index, r.addend))
                })
                .collect::<Result<Vec<_>, NativeError>>()?;
            let out = Compiled {
                code: code.code_buffer().to_vec(),
                relocations: relocs,
                unwind: code
                    .create_unwind_info(&*isa)
                    .map_err(|e| NativeError::Codegen(e.to_string()))?
                    .ok_or(NativeError::Invalid("missing unwind information"))?,
                locations: code
                    .buffer
                    .get_srclocs_sorted()
                    .iter()
                    .filter(|l| !l.loc.is_default())
                    .map(|l| (l.start, l.end, l.loc.bits()))
                    .collect(),
            };
            Ok(out)
        })();
        w.context.clear();
        if result.is_err() {
            w.frontend = FunctionBuilderContext::new();
        }
        result
    };
    let mut jobs = (0..p.functions.len() + 2).collect::<Vec<_>>();
    let pending = jobs.len() - session.as_ref().map_or(0, |s| s.counts().1 - s.counts().2);
    let width = if pending < 32 {
        1
    } else {
        options.workers.get().min(pending)
    };
    let compiled = if width == 1 {
        let mut worker = init();
        jobs.iter()
            .map(|id| build(*id, &mut worker))
            .collect::<Result<Vec<_>, _>>()?
    } else {
        if let Some((largest, _)) = p
            .functions
            .iter()
            .enumerate()
            .max_by_key(|(_, f)| f.operations.len())
        {
            jobs.swap(0, largest);
        }
        let next = std::sync::atomic::AtomicUsize::new(0);
        let mut ordered = std::iter::repeat_with(|| None)
            .take(jobs.len())
            .collect::<Vec<_>>();
        // Buffer emitted code so ordered collection cannot stall independent bodies.
        std::thread::scope(|scope| {
            let handles = (0..width)
                .map(|_| {
                    let (build, init, jobs, next) = (&build, &init, &jobs, &next);
                    scope.spawn(move || {
                        let mut worker = init();
                        let mut results = Vec::new();
                        loop {
                            let index = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            let Some(&id) = jobs.get(index) else { break };
                            results.push((id, build(id, &mut worker)));
                        }
                        results
                    })
                })
                .collect::<Vec<_>>();
            for handle in handles {
                for (id, result) in handle.join().expect("codegen worker panicked") {
                    ordered[id] = Some(result);
                }
            }
        });
        ordered
            .into_iter()
            .map(|r| r.expect("missing codegen result"))
            .collect::<Result<Vec<_>, _>>()?
    };
    let cranelift = started.elapsed();
    let started = Instant::now();
    // Check every function, including indirect callees. Numeric primitives
    // lowered directly to machine code need no libm runtime.
    let minimal = MINIMAL.filter(|_| {
        prefer_minimal
            && p.target == Target::LinuxX64V2
            && !p.functions.iter().flat_map(|f| &f.operations).any(|op| {
                matches!(
                    op,
                    Op::Request { .. }
                        | Op::NewBox { .. }
                        | Op::NewText { .. }
                        | Op::NewSlice { .. }
                )
            })
            && !compiled
                .iter()
                .flat_map(|c| &c.relocations)
                .any(|&(_, _, namespace, index, _)| {
                    namespace == 1 && index == Helper::Numeric as u32
                })
    });
    let contract = if let Some(worker) = minimal {
        let mut hash = Sha256::new();
        hash.update(b"anvl-native-minimal/1\0");
        hash.update(contract);
        for object in [worker.runtime, worker.start] {
            hash.update((object.len() as u64).to_le_bytes());
            hash.update(object);
        }
        hash.finalize().into()
    } else {
        contract
    };
    let emit = |bodies: &[Compiled]| {
        object::emit(
            p,
            bodies,
            &metadata.literal_starts,
            &contract,
            &options.debug,
            isa.create_systemv_cie(),
            minimal.is_some(),
        )
    };
    let object = emit(&compiled)?;
    if let Some(session) = session {
        session.finish(compiled, hits, &object, emit)?;
    }
    Ok(Artifact {
        program,
        minimal,
        object,
        contract,
        site_starts: metadata.site_starts,
        times: CompileTimes {
            cranelift,
            llvm: Duration::ZERO,
            llvm_stack: None,
            object: started.elapsed(),
        },
    })
}

struct Builder<'a, 'p> {
    b: FunctionBuilder<'a>,
    p: &'p LoweredProgram,
    f: &'p Function,
    id: usize,
    meta: &'p Metadata,
    values: Vec<Option<Values>>,
    blocks: Vec<ir::Block>,
    locals: Vec<Option<ir::StackSlot>>,
    parameter_addresses: Vec<Value>,
    input_text: Option<text::InputText>,
    return_address: Option<Value>,
    phi_slots: FxHashMap<Reg, ir::StackSlot>,
    shared: arrays::Shared,
    stack_bytes: usize,
    refs: FxHashMap<(u32, u32), ir::FuncRef>,
    signature_refs: FxHashMap<u32, ir::SigRef>,
    check_results: Vec<Option<Values>>,
    tail_returns: Vec<Option<Reg>>,
}
fn tail_returns(f: &Function, p: &LoweredProgram) -> Vec<Option<Reg>> {
    f.blocks
        .iter()
        .map(|block| {
            let End::Return(mut result) = block.end else {
                return None;
            };
            for op in f.operations[block.operations.clone()].iter().rev() {
                match *op {
                    Op::Copy { result: to, source } => {
                        if result == to {
                            result = source;
                        }
                    }
                    Op::Release { .. } => {}
                    Op::Drop { value, .. } if !f.types[value as usize]?.needs_drop(&p.layouts) => {}
                    _ => return None,
                }
            }
            Some(result)
        })
        .collect()
}
impl Builder<'_, '_> {
    fn indirect(&self, repr: Repr) -> bool {
        storage::indirect(repr, &self.meta.layouts)
    }
    fn snapshots(&self, repr: Repr) -> bool {
        repr.aggregate_id().is_some_and(|id| {
            self.meta.layouts[id as usize]
                .cells
                .iter()
                .any(|c| c.indirect.is_some())
        })
    }
    fn copy_bytes(&mut self, to: Value, from: Value, size: usize) {
        if size != 0 {
            let n = self.int(size as u64);
            self.owned(OwnedPrimitive::CopyBytes, &[to, from, n]);
        }
    }
    fn zero_bytes(&mut self, address: Value, size: usize) {
        if size != 0 {
            let n = self.int(size as u64);
            self.owned(OwnedPrimitive::ZeroBytes, &[address, n]);
        }
    }
    fn pack_word(&mut self, repr: Repr, values: &[Value]) -> Option<Value> {
        let cells = layout::cells(repr, &self.meta.layouts);
        if cells.len() != values.len()
            || cells
                .iter()
                .any(|c| c.indirect.is_some() || c.offset + c.bytes > 8)
        {
            return None;
        }
        let mut word = self.int(0);
        for (cell, value) in cells.iter().zip(values) {
            let mut bits = *value;
            if cell.ty.is_float() {
                bits = self.b.ins().bitcast(
                    if cell.ty == types::F32 {
                        types::I32
                    } else {
                        types::I64
                    },
                    MemFlagsData::new(),
                    bits,
                );
            }
            bits = self.extend(bits, Extension::Zero);
            if cell.bytes < 8 {
                bits = self
                    .b
                    .ins()
                    .band_imm_u(bits, ((1_u64 << (cell.bytes * 8)) - 1) as i64);
            }
            if cell.offset != 0 {
                bits = self.b.ins().ishl_imm_u(bits, (cell.offset * 8) as i64);
            }
            word = self.b.ins().bor(word, bits);
        }
        Some(word)
    }
    fn unpack_word(&mut self, repr: Repr, word: Value) -> Option<Values> {
        let cells = layout::cells(repr, &self.meta.layouts);
        if cells
            .iter()
            .any(|c| c.indirect.is_some() || c.offset + c.bytes > 8)
        {
            return None;
        }
        let mut values = Values::new();
        for cell in cells {
            let mut bits = word;
            if cell.offset != 0 {
                bits = self.b.ins().ushr_imm_u(bits, (cell.offset * 8) as i64);
            }
            if cell.ty == types::I64 {
                if cell.bytes < 8 {
                    bits = self
                        .b
                        .ins()
                        .band_imm_u(bits, ((1_u64 << (cell.bytes * 8)) - 1) as i64);
                }
            } else {
                let ty = if cell.ty == types::F32 {
                    types::I32
                } else {
                    cell.ty
                };
                if ty != types::F64 {
                    bits = self.b.ins().ireduce(ty, bits);
                }
                if cell.ty.is_float() {
                    bits = self.b.ins().bitcast(cell.ty, MemFlagsData::new(), bits);
                }
            }
            values.push(bits);
        }
        Some(values)
    }
    fn repr(&self, r: Reg) -> Result<Repr, NativeError> {
        self.f
            .types
            .get(r as usize)
            .copied()
            .flatten()
            .ok_or(NativeError::Invalid("register type"))
    }
    fn kind(&self, r: Reg) -> Result<ScalarType, NativeError> {
        self.repr(r)?
            .scalar_kind()
            .ok_or(NativeError::Unsupported("non-scalar operation"))
    }
    fn values(&self, r: Reg) -> Result<Values, NativeError> {
        self.values
            .get(r as usize)
            .and_then(Option::as_ref)
            .cloned()
            .ok_or(NativeError::Invalid("undefined native value"))
    }
    fn one(&self, r: Reg) -> Result<Value, NativeError> {
        let v = self.values(r)?;
        if v.len() != 1 {
            return Err(NativeError::Unsupported("wide scalar operation"));
        }
        Ok(v[0])
    }
    fn put(&mut self, r: Reg, v: impl IntoIterator<Item = Value>) {
        self.values[r as usize] = Some(v.into_iter().collect());
    }
    fn int(&mut self, n: u64) -> Value {
        self.b.ins().iconst(types::I64, n as i64)
    }
    fn function(&mut self, ns: u32, index: u32) -> ir::FuncRef {
        if let Some(r) = self.refs.get(&(ns, index)) {
            return *r;
        }
        let signature = if ns == 3 {
            Helper::Panic.signature(isa::CallConv::SystemV)
        } else if ns == 0 {
            self.meta.signatures[index as usize].clone()
        } else {
            Helper::ALL[index as usize].signature(self.meta.helper_cc)
        };
        let signature = self.b.import_signature(signature);
        let name = self
            .b
            .func
            .declare_imported_user_function(UserExternalName::new(ns, index));
        let r = self.b.import_function(ExtFuncData {
            name: ExternalName::user(name),
            signature,
            colocated: ns == 0 || ns == 3,
            patchable: false,
        });
        self.refs.insert((ns, index), r);
        r
    }
    fn helper(&mut self, h: Helper, args: &[Value]) -> Values {
        let f = if matches!(h, Helper::Panic) {
            self.function(3, 0)
        } else {
            self.function(1, h as u32)
        };
        let call = self.b.ins().call(f, args);
        self.b.inst_results(call).iter().copied().collect()
    }
    fn owned(&mut self, operation: OwnedPrimitive, args: &[Value]) -> Value {
        let zero = self.int(0);
        let mut values = [zero; 6];
        values[0] = self.int(operation as u64);
        values[1..1 + args.len()].copy_from_slice(args);
        self.helper(Helper::Owned, &values)[0]
    }
    // Text operands already carry a pointer and length. For a scalar, ask
    // for the width first, then encode into four stack bytes on success.
    fn text_source(&mut self, r: Reg, encode: bool) -> Result<(Value, Value), NativeError> {
        let repr = self.repr(r)?;
        if repr.scalar_kind() == Some(ScalarType::Char) {
            let c = self.one(r)?;
            let c = self.extend(c, Extension::Zero);
            let buffer = if encode {
                self.slot(repr)?
            } else {
                self.int(0)
            };
            let len = self.owned(OwnedPrimitive::EncodeChar, &[c, buffer]);
            Ok((buffer, len))
        } else {
            let text = self.values(r)?;
            Ok((text[0], text[1]))
        }
    }
    fn drop_owned(
        &mut self,
        repr: Repr,
        values: Values,
        keep: &[&[anvl_ssa::PatternStep]],
    ) -> Result<(), NativeError> {
        if !repr.needs_drop(&self.p.layouts) || keep.iter().any(|p| p.is_empty()) {
            return Ok(());
        }
        if keep.is_empty() {
            let address = self.materialize(repr, values)?;
            let code = self.int(layout::type_id(repr));
            self.owned(OwnedPrimitive::Drop, &[code, address]);
            return Ok(());
        }
        let id = repr
            .aggregate_id()
            .ok_or(NativeError::Invalid("drop layout"))?;
        let layout = &self.p.layouts[id as usize];
        if let Some(schema) = &layout.enum_schema {
            let retained = keep
                .iter()
                .filter_map(|path| {
                    matches!(path.first(), Some(anvl_ssa::PatternStep::VariantPayload))
                        .then_some(&path[1..])
                })
                .collect::<Vec<_>>();
            let address = self.materialize(repr, values.clone())?;
            let tag = if self.indirect(repr) {
                self.b
                    .ins()
                    .load(types::I32, MemFlagsData::new(), address, 0)
            } else {
                values[0]
            };
            let end = self.b.create_block();
            for (ordinal, variant) in schema.variants.iter().enumerate() {
                let yes = self.b.create_block();
                let no = self.b.create_block();
                let condition = self.b.ins().icmp_imm_u(IntCC::Equal, tag, ordinal as i64);
                self.b.ins().brif(condition, yes, &[], no, &[]);
                self.b.switch_to_block(yes);
                if let Some(child) = variant.payload {
                    let pointer = self
                        .b
                        .ins()
                        .iadd_imm_u(address, schema.payload_offset as i64);
                    let child_values = self.load(child, pointer)?;
                    self.drop_owned(child, child_values, &retained)?;
                }
                self.b.ins().jump(end, &[]);
                self.b.switch_to_block(no);
            }
            self.b.ins().trap(ir::TrapCode::unwrap_user(1));
            self.b.switch_to_block(end);
        } else {
            let mut retained = FxHashMap::<u32, Vec<&[anvl_ssa::PatternStep]>>::default();
            for path in keep {
                if let Some(anvl_ssa::PatternStep::Tuple(n) | anvl_ssa::PatternStep::Field(n)) =
                    path.first()
                {
                    retained.entry(*n).or_default().push(&path[1..]);
                }
            }
            for (i, field) in layout.components().enumerate() {
                let range = if layout.array.is_some() {
                    let n = self.meta.layouts[id as usize].element_lanes;
                    i * n..(i + 1) * n
                } else {
                    self.meta.layouts[id as usize].fields[i].clone()
                };
                self.drop_owned(
                    field.repr,
                    values[range].iter().copied().collect(),
                    retained.get(&(i as u32)).map_or(&[], Vec::as_slice),
                )?;
            }
        }
        Ok(())
    }
    fn global(&mut self, namespace: u32, index: u32) -> Value {
        let name = self
            .b
            .func
            .declare_imported_user_function(UserExternalName::new(namespace, index));
        let gv = self.b.func.create_global_value(GlobalValueData::Symbol {
            name: ExternalName::user(name),
            offset: 0.into(),
            colocated: true,
            tls: false,
        });
        self.b.ins().symbol_value(types::I64, gv)
    }
    fn extend(&mut self, v: Value, e: Extension) -> Value {
        if self.b.func.dfg.value_type(v) == types::I64 {
            return v;
        }
        #[cfg(all(test, anvl_native_sdk))]
        if TEST_FAULT.with(|f| matches!(f.get(), TestFault::ZeroExtend)) {
            return self.b.ins().uextend(types::I64, v);
        }
        match e {
            Extension::Sign => self.b.ins().sextend(types::I64, v),
            _ => self.b.ins().uextend(types::I64, v),
        }
    }
    fn wire(&mut self, repr: Repr, w: &WireValue, v: Values) -> Result<Values, NativeError> {
        if repr.pointee().is_some() {
            return Ok(v);
        }
        if w.class == WireClass::Address {
            return Ok(smallvec::smallvec![self.materialize(repr, v)?]);
        }
        Ok(v.into_iter()
            .zip(w.lanes.iter().flatten())
            .map(|(v, (_, e))| {
                if self.b.func.dfg.value_type(v).is_int() {
                    self.extend(v, *e)
                } else {
                    v
                }
            })
            .collect())
    }
    fn decode_wire(&mut self, repr: Repr, wire: &[Value]) -> Result<Values, NativeError> {
        if repr.wire(&self.p.layouts) == WireClass::Address {
            return self.load(repr, wire[0]);
        }
        let types = lanes(repr, self.meta);
        if types.len() != wire.len() {
            return Err(NativeError::Invalid("wire lane count"));
        }
        Ok(types
            .into_iter()
            .zip(wire)
            .map(|(t, v)| {
                if t == self.b.func.dfg.value_type(*v) {
                    *v
                } else {
                    self.b.ins().ireduce(t, *v)
                }
            })
            .collect())
    }
    fn load(&mut self, repr: Repr, address: Value) -> Result<Values, NativeError> {
        self.load_mode(repr, address, true)
    }
    fn load_mode(
        &mut self,
        repr: Repr,
        address: Value,
        snapshot: bool,
    ) -> Result<Values, NativeError> {
        let mut values = Values::new();
        for c in layout::cells(repr, &self.meta.layouts) {
            let offset =
                i32::try_from(c.offset).map_err(|_| NativeError::Invalid("load offset"))?;
            let v = if let Some(child) = c.indirect {
                let pointer = self.b.ins().iadd_imm_s(address, offset as i64);
                if snapshot {
                    let copy = self.slot(child)?;
                    self.copy_bytes(copy, pointer, child.size(&self.p.layouts));
                    copy
                } else {
                    pointer
                }
            } else if c.bytes == c.ty.bytes() as usize {
                self.b
                    .ins()
                    .load(c.ty, MemFlagsData::new(), address, offset)
            } else {
                let mut v = self.int(0);
                for i in 0..c.bytes {
                    let byte = self.b.ins().load(
                        types::I8,
                        MemFlagsData::new(),
                        address,
                        offset + i as i32,
                    );
                    let byte = self.extend(byte, Extension::Zero);
                    let byte = self.b.ins().ishl_imm_s(byte, (i * 8) as i64);
                    v = self.b.ins().bor(v, byte);
                }
                v
            };
            values.push(v);
        }
        Ok(values)
    }
    fn store(&mut self, repr: Repr, address: Value, values: Values) -> Result<(), NativeError> {
        let cells = layout::cells(repr, &self.meta.layouts);
        if cells.len() != values.len() {
            return Err(NativeError::Invalid("store lane count"));
        }
        for (c, v) in cells.into_iter().zip(values) {
            let offset =
                i32::try_from(c.offset).map_err(|_| NativeError::Invalid("store offset"))?;
            if let Some(child) = c.indirect {
                let pointer = self.b.ins().iadd_imm_s(address, offset as i64);
                self.copy_bytes(pointer, v, child.size(&self.p.layouts));
            } else if c.bytes == c.ty.bytes() as usize {
                self.b.ins().store(MemFlagsData::new(), v, address, offset);
            } else {
                for i in 0..c.bytes {
                    let byte = self.b.ins().ushr_imm_s(v, (i * 8) as i64);
                    let byte = self.b.ins().ireduce(types::I8, byte);
                    self.b
                        .ins()
                        .store(MemFlagsData::new(), byte, address, offset + i as i32);
                }
            }
        }
        Ok(())
    }
    fn slot(&mut self, repr: Repr) -> Result<Value, NativeError> {
        let slot = create_slot(&mut self.b, repr, self.p, &mut self.stack_bytes)?;
        Ok(self.b.ins().stack_addr(types::I64, slot, 0))
    }
    fn materialize(&mut self, repr: Repr, values: Values) -> Result<Value, NativeError> {
        let a = self.slot(repr)?;
        if self.snapshots(repr) && !self.indirect(repr) {
            self.zero_bytes(a, repr.size(&self.p.layouts));
        }
        self.store(repr, a, values)?;
        Ok(a)
    }
    fn args(&mut self, e: &Edge) -> Result<Vec<BlockArg>, NativeError> {
        let mut values = Vec::new();
        let mut copies = Vec::new();
        let parameters = self
            .f
            .operands(self.f.blocks[e.target as usize].parameters)
            .map_err(|_| NativeError::Invalid("edge parameters"))?;
        for (i, (r, param)) in self
            .f
            .operands(e.arguments)
            .map_err(|_| NativeError::Invalid("edge operands"))?
            .iter()
            .zip(parameters)
            .enumerate()
        {
            let repr = self.repr(*r)?;
            let v = self.values(*r)?;
            if let Some(&slot) = self.phi_slots.get(param) {
                let temp = self.materialize(repr, v)?;
                copies.push((i, repr, slot, temp));
                values.push(Values::new());
            } else {
                values.push(v);
            }
        }
        // Snapshot all inputs before overwriting any phi storage (including swaps).
        for (i, repr, slot, temp) in copies {
            let pointer = self.b.ins().stack_addr(types::I64, slot, 0);
            self.copy_bytes(pointer, temp, repr.size(&self.p.layouts));
            values[i] = self.load_mode(repr, pointer, false)?;
        }
        Ok(values.into_iter().flatten().map(BlockArg::Value).collect())
    }
    fn branch(&mut self, condition: Value, yes: &Edge, no: &Edge) -> Result<(), NativeError> {
        let snapshots = [yes, no].iter().any(|edge| {
            self.f
                .operands(self.f.blocks[edge.target as usize].parameters)
                .unwrap()
                .iter()
                .any(|r| self.phi_slots.contains_key(r))
        });
        if !snapshots {
            let y = self.args(yes)?;
            let n = self.args(no)?;
            self.b.ins().brif(
                condition,
                self.blocks[yes.target as usize],
                &y,
                self.blocks[no.target as usize],
                &n,
            );
        } else {
            let targets = [self.b.create_block(), self.b.create_block()];
            self.b
                .ins()
                .brif(condition, targets[0], &[], targets[1], &[]);
            for (edge, block) in [yes, no].into_iter().zip(targets) {
                self.b.switch_to_block(block);
                let args = self.args(edge)?;
                self.b.ins().jump(self.blocks[edge.target as usize], &args);
            }
        }
        Ok(())
    }
    fn bits(&mut self, r: Reg) -> Result<[Value; 2], NativeError> {
        let values = self.values(r)?;
        let mut out = [self.int(0), self.int(0)];
        for (i, v) in values.into_iter().enumerate() {
            if i >= 2 {
                return Err(NativeError::Invalid("numeric lane count"));
            }
            let t = self.b.func.dfg.value_type(v);
            let bits = if t.is_float() {
                self.b.ins().bitcast(
                    if t == types::F32 {
                        types::I32
                    } else {
                        types::I64
                    },
                    MemFlagsData::new(),
                    v,
                )
            } else {
                v
            };
            out[i] = self.extend(bits, Extension::Zero);
        }
        Ok(out)
    }
    fn numeric(
        &mut self,
        operation: u64,
        source: Reg,
        right: Option<Reg>,
        target: ScalarType,
        policy: ConversionPolicy,
    ) -> Result<(Values, Value), NativeError> {
        let source_kind = self.kind(source)?;
        // text::scalar_at uses the same checked conversion, with u32::MAX
        // denoting an absent scalar. Both the guard and payload fit in registers.
        if operation == 64
            && policy == ConversionPolicy::Checked
            && source_kind == ScalarType::Unsigned(32)
            && target == ScalarType::Char
        {
            let value = self.one(source)?;
            let low = self
                .b
                .ins()
                .icmp_imm_u(IntCC::UnsignedLessThan, value, 0xd800);
            let high = self
                .b
                .ins()
                .icmp_imm_u(IntCC::UnsignedGreaterThanOrEqual, value, 0xe000);
            let bounded = self
                .b
                .ins()
                .icmp_imm_u(IntCC::UnsignedLessThan, value, 0x110000);
            let upper = self.b.ins().band(high, bounded);
            let valid = self.b.ins().bor(low, upper);
            let zero = self.b.ins().iconst(types::I32, 0);
            let payload = self.b.ins().select(valid, value, zero);
            return Ok((
                smallvec::smallvec![payload],
                self.extend(valid, Extension::Zero),
            ));
        }
        let integer = |k: ScalarType| {
            matches!(
                k,
                ScalarType::Signed(8 | 16 | 32 | 64)
                    | ScalarType::Unsigned(8 | 16 | 32 | 64)
                    | ScalarType::Usize
            )
        };
        let lossless = source_kind.signed() == target.signed()
            && source_kind.bits() <= target.bits()
            || !source_kind.signed() && target.signed() && source_kind.bits() < target.bits();
        if operation == 64
            && integer(source_kind)
            && integer(target)
            && (policy == ConversionPolicy::Wrapping
                || policy == ConversionPolicy::Exact && lossless)
        {
            let value = self.one(source)?;
            let from = ty(source_kind)?;
            let to = ty(target)?;
            let value = if from == to {
                value
            } else if from.bits() > to.bits() {
                self.b.ins().ireduce(to, value)
            } else if source_kind.signed() {
                self.b.ins().sextend(to, value)
            } else {
                self.b.ins().uextend(to, value)
            };
            let valid = self.int(1);
            return Ok((smallvec::smallvec![value], valid));
        }
        let a = self.bits(source)?;
        let b = if let Some(r) = right {
            self.bits(r)?
        } else {
            [self.int(0), self.int(0)]
        };
        let code = self.int(operation);
        let kind = self.int(u64::from(scalar_code(self.kind(source)?)));
        let target_code = self.int(u64::from(scalar_code(target)));
        let policy = self.int(policy_code(policy));
        let slot =
            self.b
                .create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, 24, 3));
        let address = self.b.ins().stack_addr(types::I64, slot, 0);
        self.helper(
            Helper::Numeric,
            &[
                code,
                kind,
                target_code,
                policy,
                a[0],
                a[1],
                b[0],
                b[1],
                address,
            ],
        );
        let low = self
            .b
            .ins()
            .load(types::I64, MemFlagsData::new(), address, 0);
        let high = self
            .b
            .ins()
            .load(types::I64, MemFlagsData::new(), address, 8);
        let valid = self
            .b
            .ins()
            .load(types::I64, MemFlagsData::new(), address, 16);
        let values = match target {
            ScalarType::Unsigned(128) | ScalarType::Signed(128) => smallvec::smallvec![low, high],
            ScalarType::F32 => {
                let bits = self.b.ins().ireduce(types::I32, low);
                smallvec::smallvec![self.b.ins().bitcast(types::F32, MemFlagsData::new(), bits)]
            }
            ScalarType::F64 => {
                smallvec::smallvec![self.b.ins().bitcast(types::F64, MemFlagsData::new(), low)]
            }
            _ => {
                let t = ty(target)?;
                smallvec::smallvec![if t == types::I64 {
                    low
                } else {
                    self.b.ins().ireduce(t, low)
                }]
            }
        };
        Ok((values, valid))
    }
    fn predicate(&mut self, id: u32) -> Result<Value, NativeError> {
        let predicate = &self.f.checks[id as usize].predicate;
        Ok(match *predicate {
            Predicate::True(r) => self.one(r)?,
            Predicate::Nonzero(r) => {
                let bits = self.bits(r)?;
                let v = self.b.ins().bor(bits[0], bits[1]);
                self.b.ins().icmp_imm_s(IntCC::NotEqual, v, 0)
            }
            Predicate::InBounds { index, length } => {
                let v = self.one(index)?;
                self.b
                    .ins()
                    .icmp_imm_u(IntCC::UnsignedLessThan, v, length as i64)
            }
            Predicate::BinaryFits {
                operation,
                left,
                right,
            } => {
                if self.kind(left)?.bits() == 128 {
                    let (result, valid) = self.numeric(
                        binary_code(operation),
                        left,
                        Some(right),
                        self.kind(left)?,
                        ConversionPolicy::Exact,
                    )?;
                    self.check_results[id as usize] = Some(result);
                    return Ok(valid);
                }
                let (a, b) = (self.one(left)?, self.one(right)?);
                let signed = self.kind(left)?.signed();
                let (result, overflow) = match (operation, signed) {
                    (B::Add, true) => self.b.ins().sadd_overflow(a, b),
                    (B::Add, false) => self.b.ins().uadd_overflow(a, b),
                    (B::Subtract, true) => self.b.ins().ssub_overflow(a, b),
                    (B::Subtract, false) => self.b.ins().usub_overflow(a, b),
                    (B::Multiply, true) => self.b.ins().smul_overflow(a, b),
                    (B::Multiply, false) => self.b.ins().umul_overflow(a, b),
                    _ => return Err(NativeError::Invalid("overflow predicate")),
                };
                self.check_results[id as usize] = Some(smallvec::smallvec![result]);
                self.b.ins().icmp_imm_s(IntCC::Equal, overflow, 0)
            }
            Predicate::DivisionFits { left, right } => {
                if self.kind(left)?.bits() == 128 {
                    return Ok(self
                        .numeric(
                            3,
                            left,
                            Some(right),
                            self.kind(left)?,
                            ConversionPolicy::Exact,
                        )?
                        .1);
                }
                let k = self.kind(left)?;
                let (a, b) = (self.one(left)?, self.one(right)?);
                let x =
                    self.b
                        .ins()
                        .icmp_imm_u(IntCC::NotEqual, a, (1u64 << (k.bits() - 1)) as i64);
                let y = self.b.ins().icmp_imm_s(IntCC::NotEqual, b, -1);
                self.b.ins().bor(x, y)
            }
            Predicate::ShiftFits { value, count } => {
                let n = self.kind(value)?.bits();
                let c = self.bits(count)?;
                let low = self
                    .b
                    .ins()
                    .icmp_imm_u(IntCC::UnsignedLessThan, c[0], i64::from(n));
                let high = self.b.ins().icmp_imm_s(IntCC::Equal, c[1], 0);
                self.b.ins().band(low, high)
            }
            Predicate::NegationFits(r) => {
                let k = self.kind(r)?;
                if k.bits() == 128 {
                    return Ok(self.numeric(32, r, None, k, ConversionPolicy::Exact)?.1);
                }
                let v = self.one(r)?;
                self.b
                    .ins()
                    .icmp_imm_u(IntCC::NotEqual, v, (1u64 << (k.bits() - 1)) as i64)
            }
            Predicate::ConversionFits {
                source,
                target,
                policy,
            } => self.numeric(64, source, None, target, policy)?.1,
        })
    }
    fn binary(
        &mut self,
        op: B,
        kind: ScalarType,
        a: Value,
        b: Value,
    ) -> Result<Value, NativeError> {
        if kind.float() {
            return Ok(match op {
                B::Add => self.b.ins().fadd(a, b),
                B::Subtract => self.b.ins().fsub(a, b),
                B::Multiply => self.b.ins().fmul(a, b),
                B::Divide => self.b.ins().fdiv(a, b),
                B::Equal => self.b.ins().fcmp(FloatCC::Equal, a, b),
                B::NotEqual => self.b.ins().fcmp(FloatCC::NotEqual, a, b),
                B::Less => self.b.ins().fcmp(FloatCC::LessThan, a, b),
                B::LessEqual => self.b.ins().fcmp(FloatCC::LessThanOrEqual, a, b),
                B::Greater => self.b.ins().fcmp(FloatCC::GreaterThan, a, b),
                B::GreaterEqual => self.b.ins().fcmp(FloatCC::GreaterThanOrEqual, a, b),
                _ => return Err(NativeError::Unsupported("float remainder")),
            });
        }
        let signed = kind.signed();
        Ok(match op {
            B::Add => self.b.ins().iadd(a, b),
            B::Subtract => self.b.ins().isub(a, b),
            B::Multiply => self.b.ins().imul(a, b),
            B::Divide if signed => self.b.ins().sdiv(a, b),
            B::Divide => self.b.ins().udiv(a, b),
            B::Remainder if signed => self.b.ins().srem(a, b),
            B::Remainder => self.b.ins().urem(a, b),
            B::BitAnd => self.b.ins().band(a, b),
            B::BitOr => self.b.ins().bor(a, b),
            B::BitXor => self.b.ins().bxor(a, b),
            B::ShiftLeft => self.b.ins().ishl(a, b),
            B::ShiftRight if signed => self.b.ins().sshr(a, b),
            B::ShiftRight => self.b.ins().ushr(a, b),
            B::Equal => self.b.ins().icmp(IntCC::Equal, a, b),
            B::NotEqual => self.b.ins().icmp(IntCC::NotEqual, a, b),
            B::Less => self.b.ins().icmp(
                if signed {
                    IntCC::SignedLessThan
                } else {
                    IntCC::UnsignedLessThan
                },
                a,
                b,
            ),
            B::LessEqual => self.b.ins().icmp(
                if signed {
                    IntCC::SignedLessThanOrEqual
                } else {
                    IntCC::UnsignedLessThanOrEqual
                },
                a,
                b,
            ),
            B::Greater => self.b.ins().icmp(
                if signed {
                    IntCC::SignedGreaterThan
                } else {
                    IntCC::UnsignedGreaterThan
                },
                a,
                b,
            ),
            B::GreaterEqual => self.b.ins().icmp(
                if signed {
                    IntCC::SignedGreaterThanOrEqual
                } else {
                    IntCC::UnsignedGreaterThanOrEqual
                },
                a,
                b,
            ),
        })
    }
    fn element_address(
        &mut self,
        pointer: Value,
        index: Reg,
        stride: usize,
    ) -> Result<Value, NativeError> {
        let offset = self.one(index)?;
        let offset = self.b.ins().imul_imm_u(offset, stride as i64);
        Ok(self.b.ins().iadd(pointer, offset))
    }
    fn operation(&mut self, op: &Op, optimization: Optimization) -> Result<(), NativeError> {
        match op {
            Op::Point { .. } | Op::Stream { .. } => {
                return Err(NativeError::Unsupported("private stream route"));
            }
            Op::Function { result, function } => {
                let function = self.function(0, *function);
                let value = self.b.ins().func_addr(types::I64, function);
                self.put(*result, [value]);
            }
            Op::FunctionView { result, source } => {
                self.put(*result, self.values(*source)?);
            }
            Op::Constant { result, bits } => {
                let k = self.kind(*result)?;
                let bits = constant_bits(bits);
                let v: Values = match k {
                    ScalarType::Unit | ScalarType::Never => Values::new(),
                    ScalarType::F32 => smallvec::smallvec![
                        self.b
                            .ins()
                            .f32const(ir::immediates::Ieee32::with_bits(bits as u32))
                    ],
                    ScalarType::F64 => smallvec::smallvec![
                        self.b
                            .ins()
                            .f64const(ir::immediates::Ieee64::with_bits(bits as u64))
                    ],
                    ScalarType::Signed(128) | ScalarType::Unsigned(128) => {
                        smallvec::smallvec![self.int(bits as u64), self.int((bits >> 64) as u64)]
                    }
                    _ => smallvec::smallvec![self.b.ins().iconst(ty(k)?, bits as i64)],
                };
                self.put(*result, v);
            }
            Op::Copy { result, source } => {
                let v = self.values(*source)?;
                self.put(*result, v);
            }
            Op::Repeat { result, seed } => {
                let repr = self.repr(*result)?;
                let a = self.p.layouts[repr.aggregate_id().unwrap() as usize]
                    .array
                    .unwrap();
                let seed = self.values(*seed)?;
                if self.indirect(repr) {
                    let size = repr.size(&self.p.layouts);
                    let address = if size > STACK_LIMIT
                        && self.id == self.p.entry as usize
                        && self.shared.private.contains(result)
                        && arrays::entry_array(self.p) == Some((*result, size))
                    {
                        self.global(arrays::ENTRY_ARRAY_NS, *result)
                    } else if let Some(&(record, offset)) = self.shared.fields.get(result) {
                        let base = if let Some(&base) = self.shared.bases.get(&record) {
                            base
                        } else {
                            let base = self.slot(self.repr(record)?)?;
                            self.shared.bases.insert(record, base);
                            base
                        };
                        self.b.ins().iadd_imm_u(base, offset as i64)
                    } else {
                        self.slot(repr)?
                    };
                    self.zero_bytes(address, size);
                    if optimization == Optimization::Speed
                        && arrays::flat_element(self.p, a.element)
                        && arrays::zero_seed(&self.b.func.dfg, &seed)
                    {
                        self.put(*result, [address]);
                        return Ok(());
                    }
                    let head = self.b.create_block();
                    let body = self.b.create_block();
                    let end = self.b.create_block();
                    let index = self.b.append_block_param(head, types::I64);
                    let zero = self.int(0);
                    self.b.ins().jump(head, &[BlockArg::Value(zero)]);
                    self.b.switch_to_block(head);
                    let condition =
                        self.b
                            .ins()
                            .icmp_imm_u(IntCC::UnsignedLessThan, index, a.count as i64);
                    self.b.ins().brif(condition, body, &[], end, &[]);
                    self.b.switch_to_block(body);
                    let offset = self.b.ins().imul_imm_u(index, a.stride as i64);
                    let pointer = self.b.ins().iadd(address, offset);
                    self.store(a.element, pointer, seed)?;
                    let next = self.b.ins().iadd_imm_u(index, 1);
                    self.b.ins().jump(head, &[BlockArg::Value(next)]);
                    self.b.switch_to_block(end);
                    self.put(*result, [address]);
                    return Ok(());
                }
                let mut values = Values::new();
                if !seed.is_empty() {
                    for _ in 0..a.count {
                        values.extend(seed.iter().copied());
                    }
                }
                self.put(*result, values);
            }
            Op::Index {
                result,
                base,
                index,
                ..
            }
            | Op::ArraySet {
                result,
                base,
                index,
                ..
            } => {
                let repr = self.repr(*base)?;
                let a = self.p.layouts[repr.aggregate_id().unwrap() as usize]
                    .array
                    .unwrap();
                let pointer = if self.indirect(repr)
                    && (matches!(op, Op::Index { .. }) || self.shared.private.contains(result))
                {
                    self.one(*base)?
                } else {
                    self.materialize(repr, self.values(*base)?)?
                };
                let element = self.element_address(pointer, *index, a.stride)?;
                let values = if let Op::ArraySet { value, .. } = op {
                    self.store(a.element, element, self.values(*value)?)?;
                    self.load_mode(repr, pointer, false)?
                } else {
                    self.load(a.element, element)?
                };
                self.put(*result, values);
            }
            Op::TextEqual {
                result,
                left,
                right,
            } => {
                let a = self.values(*left)?;
                let b = self.values(*right)?;
                let answer = self.owned(OwnedPrimitive::TextEqual, &[a[0], a[1], b[0], b[1]]);
                let answer = self.b.ins().ireduce(types::I8, answer);
                self.put(*result, [answer]);
            }
            Op::TextLength {
                result,
                source,
                scalars,
            } => {
                let value = self.values(*source)?;
                let answer = if *scalars {
                    self.input_scalars(*source).unwrap_or_else(|| {
                        self.owned(OwnedPrimitive::TextScalarCount, &[value[0], value[1]])
                    })
                } else {
                    value[1]
                };
                self.put(*result, [answer]);
            }
            Op::TextScalar {
                result,
                source,
                index,
            } => {
                let value = self.values(*source)?;
                let index = self.one(*index)?;
                let answer = self.text_scalar(*source, value[0], value[1], index);
                self.put(*result, [answer]);
            }
            Op::TextExtent {
                result,
                left,
                right,
            } => {
                let (_, a) = self.text_source(*left, false)?;
                let zero = self.int(0);
                let (low, high) = if let Some(right) = right {
                    let b = self.values(*right)?[1];
                    let (sum, carry) = self.b.ins().uadd_overflow(a, b);
                    (sum, self.extend(carry, Extension::Zero))
                } else {
                    (a, zero)
                };
                self.put(*result, [low, high]);
            }
            Op::SliceExtent {
                result,
                source,
                start,
                end,
            } => {
                let text = self.values(*source)?;
                let (start, end) = (self.one(*start)?, self.one(*end)?);
                // The end first, so that the start is still at hand for the copy.
                let end = self.owned(OwnedPrimitive::TextOffset, &[text[0], text[1], end]);
                let start = self.owned(OwnedPrimitive::TextOffset, &[text[0], text[1], start]);
                let missing = self.b.ins().icmp_imm_s(IntCC::Equal, end, -1);
                let reversed = self.b.ins().icmp(IntCC::UnsignedGreaterThan, start, end);
                let absent = self.b.ins().bor(missing, reversed);
                let bytes = self.b.ins().isub(end, start);
                let all = self.b.ins().iconst(types::I64, -1);
                let zero = self.int(0);
                let low = self.b.ins().select(absent, all, bytes);
                let high = self.b.ins().select(absent, all, zero);
                self.put(*result, [low, high]);
            }
            Op::Request {
                result,
                operation,
                extent,
            } => {
                let code = self.int(match operation {
                    anvl_runtime::AllocationOperation::Box => 0,
                    anvl_runtime::AllocationOperation::TryBox => 1,
                    anvl_runtime::AllocationOperation::TextClone => 2,
                    anvl_runtime::AllocationOperation::TryTextClone => 3,
                    anvl_runtime::AllocationOperation::TextConcat => 4,
                    anvl_runtime::AllocationOperation::TryTextConcat => 5,
                    anvl_runtime::AllocationOperation::TextFromChar => 6,
                    anvl_runtime::AllocationOperation::TextSlice => 8,
                });
                let extent = self.bits(*extent)?;
                self.b.ins().trapnz(extent[1], ir::TrapCode::unwrap_user(1));
                let receipt = self.owned(OwnedPrimitive::Request, &[code, extent[0]]);
                let zero = self.int(0);
                self.put(*result, [receipt, zero]);
            }
            Op::Succeeded { result, receipt } => {
                let receipt = self.values(*receipt)?[0];
                let success = self.b.ins().band_imm_u(receipt, 1);
                let success = self.b.ins().ireduce(types::I8, success);
                self.put(*result, [success]);
            }
            Op::NewBox {
                result,
                initial,
                receipt,
                ..
            } => {
                let code = self.int(layout::type_id(self.repr(*result)?));
                let initial = self.materialize(self.repr(*initial)?, self.values(*initial)?)?;
                let receipt = self.values(*receipt)?[0];
                let pointer = self.owned(OwnedPrimitive::NewBox, &[code, initial, receipt]);
                self.put(*result, [pointer]);
            }
            Op::NewText {
                result,
                left,
                right,
                receipt,
                ..
            } => {
                let (a, len) = self.text_source(*left, true)?;
                let (b, extra) = if let Some(r) = right {
                    let text = self.values(*r)?;
                    (text[0], text[1])
                } else {
                    (self.int(0), self.int(0))
                };
                let receipt = self.values(*receipt)?[0];
                let pointer = self.owned(OwnedPrimitive::NewText, &[a, len, b, extra, receipt]);
                let length = self.b.ins().iadd(len, extra);
                let heap = self.int(1);
                self.put(*result, [pointer, length, heap]);
            }
            Op::NewSlice {
                result,
                source,
                start,
                extent,
                receipt,
                ..
            } => {
                let text = self.values(*source)?;
                let (start, len) = (self.one(*start)?, self.one(*extent)?);
                let offset = self.owned(OwnedPrimitive::TextOffset, &[text[0], text[1], start]);
                let bytes = self.b.ins().iadd(text[0], offset);
                let (none, receipt) = (self.int(0), self.values(*receipt)?[0]);
                let arguments = [bytes, len, none, none, receipt];
                let pointer = self.owned(OwnedPrimitive::NewText, &arguments);
                let heap = self.int(1);
                self.put(*result, [pointer, len, heap]);
            }
            Op::Contents { result, boxed } => {
                let pointer = self.one(*boxed)?;
                let code = self.int(layout::type_id(self.repr(*boxed)?));
                let pointer = self.owned(OwnedPrimitive::BoxAddress, &[pointer, code]);
                let values = self.load(self.repr(*result)?, pointer)?;
                self.put(*result, values);
            }
            Op::Unbox { result, boxed } => {
                let pointer = self.one(*boxed)?;
                let code = self.int(layout::type_id(self.repr(*boxed)?));
                let pointer = self.owned(OwnedPrimitive::BoxAddress, &[pointer, code]);
                let values = self.load(self.repr(*result)?, pointer)?;
                self.owned(OwnedPrimitive::Free, &[pointer, code]);
                self.put(*result, values);
            }
            Op::TextLiteral { result, literal } => {
                let address = self.global(2, self.meta.literal_starts[self.id] + literal);
                let len = self.int(self.f.literals[*literal as usize].len() as u64);
                let kind = self.int(0);
                self.put(*result, [address, len, kind]);
            }
            Op::Drop { value, .. } if !self.repr(*value)?.needs_drop(&self.p.layouts) => {}
            Op::Drop { value, keep } => {
                let mask = self
                    .f
                    .drop_masks
                    .get(*keep as usize)
                    .ok_or(NativeError::Invalid("drop mask"))?;
                let retained = mask.iter().map(|p| p.as_ref()).collect::<Vec<_>>();
                self.drop_owned(self.repr(*value)?, self.values(*value)?, &retained)?;
            }
            Op::Primitive {
                result,
                primitive,
                arguments,
                guards,
            } => {
                let k = self.kind(arguments[0])?;
                if let Primitive::Convert { target, policy, .. } = *primitive {
                    let (values, _) = self.numeric(64, arguments[0], None, target, policy)?;
                    self.put(*result, values);
                    return Ok(());
                }
                if k == ScalarType::Unit {
                    let value = match primitive {
                        Primitive::Binary(B::Equal) => 1,
                        Primitive::Binary(B::NotEqual) => 0,
                        _ => return Err(NativeError::Invalid("unit primitive")),
                    };
                    let value = self.b.ins().iconst(types::I8, value);
                    self.put(*result, [value]);
                    return Ok(());
                }
                if *primitive == Primitive::Next {
                    let old = self.values(arguments[0])?;
                    let low = self.b.ins().iadd_imm_s(old[0], 1);
                    let mut next = smallvec::smallvec![low];
                    if let Some(high) = old.get(1) {
                        let carry = self.b.ins().icmp_imm_s(IntCC::Equal, low, 0);
                        let carry = self.b.ins().uextend(types::I64, carry);
                        next.push(self.b.ins().iadd(*high, carry));
                    }
                    self.values[*result as usize] = Some(next);
                    return Ok(());
                }
                if k.bits() == 128 {
                    let cached = guards
                        .iter()
                        .find_map(|id| self.check_results[*id as usize].clone());
                    let values = if let Some(values) = cached {
                        values
                    } else {
                        let (code, right) = match primitive {
                            Primitive::Binary(op) => (binary_code(*op), Some(arguments[1])),
                            Primitive::Unary(U::Negate) => (32, None),
                            Primitive::Unary(U::BitwiseNot) => (33, None),
                            _ => return Err(NativeError::Invalid("wide primitive")),
                        };
                        self.numeric(
                            code,
                            arguments[0],
                            right,
                            self.kind(*result)?,
                            ConversionPolicy::Exact,
                        )?
                        .0
                    };
                    self.put(*result, values);
                    return Ok(());
                }
                let a = self.one(arguments[0])?;
                let v = match *primitive {
                    Primitive::Binary(op) => {
                        let cached = guards
                            .iter()
                            .find_map(|id| self.check_results[*id as usize].as_ref().map(|v| v[0]));
                        if let Some(v) = cached {
                            v
                        } else {
                            let b = self.one(arguments[1])?;
                            self.binary(op, k, a, b)?
                        }
                    }
                    Primitive::Unary(U::LogicalNot) => self.b.ins().icmp_imm_s(IntCC::Equal, a, 0),
                    Primitive::Unary(U::BitwiseNot) => self.b.ins().bnot(a),
                    Primitive::Unary(U::Negate) if k.float() => self.b.ins().fneg(a),
                    Primitive::Unary(U::Negate) => self.b.ins().ineg(a),
                    Primitive::Convert { .. } | Primitive::Next => {
                        return Err(NativeError::Invalid("primitive dispatch"));
                    }
                };
                self.put(*result, [v]);
            }
            Op::CanonicalNaN { result, source } => {
                #[cfg(all(test, anvl_native_sdk))]
                if TEST_FAULT.with(|f| matches!(f.get(), TestFault::OmitNaN)) {
                    self.put(*result, self.values(*source)?);
                    return Ok(());
                }
                let k = self.kind(*source)?;
                let v = self.one(*source)?;
                let nan = self.b.ins().fcmp(FloatCC::Unordered, v, v);
                let canonical = if k == ScalarType::F32 {
                    self.b
                        .ins()
                        .f32const(ir::immediates::Ieee32::with_bits(0x7fc00000))
                } else {
                    self.b
                        .ins()
                        .f64const(ir::immediates::Ieee64::with_bits(0x7ff8000000000000))
                };
                let v = self.b.ins().select(nan, canonical, v);
                self.put(*result, [v]);
            }
            Op::Call {
                result,
                function,
                arguments,
                return_slot,
                ..
            } => {
                let signature = match function {
                    Callee::Direct(id) => self.p.functions[*id as usize].signature.clone(),
                    Callee::Indirect(r) => self.p.layouts[self
                        .repr(*r)?
                        .aggregate_id()
                        .ok_or(NativeError::Invalid("callee layout"))?
                        as usize]
                        .callable
                        .clone()
                        .ok_or(NativeError::Invalid("callee signature"))?,
                };
                let args = self
                    .f
                    .call_arguments(*arguments)
                    .map_err(|_| NativeError::Invalid("call arguments"))?;
                let mut values = Vec::new();
                let out = if let Some(s) = return_slot {
                    let slot = self.locals[s.get() as usize - 1]
                        .ok_or(NativeError::Invalid("missing call return storage"))?;
                    Some(self.b.ins().stack_addr(types::I64, slot, 0))
                } else {
                    None
                };
                values.extend(out);
                for (argument, (repr, mode, wire)) in args.iter().zip(&signature.parameters) {
                    let v = self.values(argument.value)?;
                    values.extend(
                        if *mode == ParameterMode::Inout || wire.class == WireClass::Address {
                            v
                        } else {
                            self.wire(*repr, wire, v)?
                        },
                    );
                }
                let call = match function {
                    Callee::Direct(id) => {
                        let callee = self.function(0, *id);
                        self.b.ins().call(callee, &values)
                    }
                    Callee::Indirect(r) => {
                        let id = self.repr(*r)?.aggregate_id().unwrap();
                        let sig = if let Some(sig) = self.signature_refs.get(&id) {
                            *sig
                        } else {
                            let sig = self
                                .b
                                .import_signature(self::signature(&signature, self.p.target));
                            self.signature_refs.insert(id, sig);
                            sig
                        };
                        let pointer = self.one(*r)?;
                        self.b.ins().call_indirect(sig, pointer, &values)
                    }
                };
                let result_values = self.b.inst_results(call).to_vec();
                let v = if let Some(out) = out {
                    self.load_mode(signature.result, out, !self.shared.returns.contains(result))?
                } else {
                    self.decode_wire(signature.result, &result_values)?
                };
                self.put(*result, v);
            }
            Op::LocalAddress {
                result,
                slot,
                initial,
            } => {
                let a = if let Some(slot) = self.locals[*slot as usize] {
                    let address = self.b.ins().stack_addr(types::I64, slot, 0);
                    self.store(self.repr(*initial)?, address, self.values(*initial)?)?;
                    address
                } else if self.shared.borrowed.contains(initial)
                    && !self.indirect(self.repr(*initial)?)
                {
                    // A packed record starts at its first array, even through a phi.
                    *self
                        .values(*initial)?
                        .first()
                        .ok_or(NativeError::Invalid("record address"))?
                } else {
                    self.one(*initial)?
                };
                self.put(*result, [a]);
            }
            Op::ParameterAddress { result, ordinal } => {
                let a = self
                    .parameter_addresses
                    .get(*ordinal as usize)
                    .copied()
                    .ok_or(NativeError::Invalid("inout address"))?;
                self.put(*result, [a]);
            }
            Op::IndexAddress {
                result,
                base,
                index,
                ..
            } => {
                // The verified bounds guard dominates this use. Offset the original
                // parameter address so a callee's writes survive even a panic.
                let array = self
                    .repr(*base)?
                    .pointee()
                    .and_then(Repr::aggregate_id)
                    .and_then(|id| self.p.layouts.get(id as usize))
                    .and_then(|layout| layout.array)
                    .ok_or(NativeError::Invalid("indexed parameter layout"))?;
                let pointer = self.one(*base)?;
                let element = self.element_address(pointer, *index, array.stride)?;
                self.put(*result, [element]);
            }
            Op::Load { result, address } => {
                let a = self.one(*address)?;
                let r = self.repr(*result)?;
                let v = self.load_mode(r, a, !self.shared.private.contains(result))?;
                self.put(*result, v);
            }
            Op::Store { address, value } => {
                // A proven inout update is already in the parameter buffer.
                if self.shared.private.contains(value) {
                    return Ok(());
                }
                let a = self.one(*address)?;
                let v = self.values(*value)?;
                self.store(self.repr(*value)?, a, v)?;
            }
            Op::Release { .. } => {}
            Op::FitsConversion {
                result,
                source,
                target,
            } => {
                let (_, valid) =
                    self.numeric(64, *source, None, *target, ConversionPolicy::Checked)?;
                let v = self.b.ins().icmp_imm_s(IntCC::NotEqual, valid, 0);
                self.put(*result, [v]);
            }
            Op::CheckedCast {
                result,
                source,
                target,
                ..
            } => {
                let (v, _) = self.numeric(64, *source, None, *target, ConversionPolicy::Checked)?;
                self.put(*result, v);
            }
            Op::Impossible { result } => {
                let zero = self.int(0);
                self.b.ins().trapz(zero, ir::TrapCode::unwrap_user(1));
                let mut values = Values::new();
                for ty in lanes(self.repr(*result)?, self.meta) {
                    values.push(if ty == types::F32 {
                        self.b.ins().f32const(0.0)
                    } else if ty == types::F64 {
                        self.b.ins().f64const(0.0)
                    } else {
                        self.b.ins().iconst(ty, 0)
                    });
                }
                self.put(*result, values);
            }
            Op::Compose { result, fields } => {
                let repr = self.repr(*result)?;
                if self.indirect(repr) {
                    let address = self.slot(repr)?;
                    self.zero_bytes(address, repr.size(&self.p.layouts));
                    let l = &self.p.layouts[repr.aggregate_id().unwrap() as usize];
                    for (field, r) in l.components().zip(
                        self.f
                            .operands(*fields)
                            .map_err(|_| NativeError::Invalid("compose fields"))?,
                    ) {
                        let pointer = self.b.ins().iadd_imm_u(address, field.offset as i64);
                        self.store(field.repr, pointer, self.values(*r)?)?;
                    }
                    self.put(*result, [address]);
                    return Ok(());
                }
                let mut values = Values::new();
                for field in self
                    .f
                    .operands(*fields)
                    .map_err(|_| NativeError::Invalid("compose fields"))?
                {
                    values.extend(self.values(*field)?);
                }
                self.put(*result, values);
            }
            Op::Project {
                result,
                base,
                field,
            } => {
                let id = self
                    .repr(*base)?
                    .aggregate_id()
                    .ok_or(NativeError::Invalid("project layout"))?;
                if self.indirect(self.repr(*base)?) {
                    let component = self.p.layouts[id as usize]
                        .component(*field as usize)
                        .ok_or(NativeError::Invalid("project field"))?;
                    let base = self.one(*base)?;
                    let pointer = self.b.ins().iadd_imm_u(base, component.offset as i64);
                    let values = self.load(component.repr, pointer)?;
                    self.put(*result, values);
                    return Ok(());
                }
                let range = if let Some(a) = self.p.layouts[id as usize].array {
                    if *field as usize >= a.count {
                        return Err(NativeError::Invalid("project field"));
                    }
                    let n = self.meta.layouts[id as usize].element_lanes;
                    *field as usize * n..(*field as usize + 1) * n
                } else {
                    self.meta.layouts[id as usize]
                        .fields
                        .get(*field as usize)
                        .ok_or(NativeError::Invalid("project field"))?
                        .clone()
                };
                let values = self.values[*base as usize]
                    .as_ref()
                    .ok_or(NativeError::Invalid("project value"))?[range]
                    .to_vec();
                self.put(*result, values);
            }
            Op::Variant {
                result,
                ordinal,
                payload,
            } => {
                let repr = self.repr(*result)?;
                let schema = self.p.layouts[repr.aggregate_id().unwrap() as usize]
                    .enum_schema
                    .as_ref()
                    .unwrap();
                let offset = schema.payload_offset;
                if !self.indirect(repr)
                    && self.meta.layouts[repr.aggregate_id().unwrap() as usize]
                        .cells
                        .len()
                        <= 2
                {
                    let tag = self.b.ins().iconst(types::I32, i64::from(*ordinal));
                    let mut values: Values = smallvec::smallvec![tag];
                    if self.meta.layouts[repr.aggregate_id().unwrap() as usize]
                        .cells
                        .len()
                        == 2
                    {
                        let word = if let Some(r) = payload {
                            self.pack_word(self.repr(*r)?, &self.values(*r)?)
                                .ok_or(NativeError::Invalid("small enum payload"))?
                        } else {
                            self.int(0)
                        };
                        values.push(word);
                    }
                    self.put(*result, values);
                    return Ok(());
                }
                let address = self.slot(repr)?;
                let zero = self.b.ins().iconst(types::I8, 0);
                // Inactive payload and padding are deterministic, never source values.
                if repr.size(&self.p.layouts) > 64 {
                    self.zero_bytes(address, repr.size(&self.p.layouts));
                } else {
                    for i in 0..repr.size(&self.p.layouts) {
                        self.b
                            .ins()
                            .store(MemFlagsData::new(), zero, address, i as i32);
                    }
                }
                let tag = self.b.ins().iconst(types::I32, i64::from(*ordinal));
                self.b.ins().store(MemFlagsData::new(), tag, address, 0);
                if let Some(r) = payload {
                    let ptr = self.b.ins().iadd_imm_s(address, offset as i64);
                    self.store(self.repr(*r)?, ptr, self.values(*r)?)?;
                }
                let values = self.load_mode(repr, address, false)?;
                self.put(*result, values);
            }
            Op::ReadTag { result, base } => {
                let value = self.values(*base)?[0];
                let tag = if self.indirect(self.repr(*base)?) {
                    self.b.ins().load(types::I32, MemFlagsData::new(), value, 0)
                } else {
                    value
                };
                self.put(*result, [tag]);
            }
            Op::Payload { result, base, .. } => {
                let repr = self.repr(*base)?;
                if !self.indirect(repr)
                    && self.meta.layouts[repr.aggregate_id().unwrap() as usize]
                        .cells
                        .len()
                        <= 2
                {
                    let raw = self.values(*base)?;
                    let word = if raw.len() == 2 { raw[1] } else { self.int(0) };
                    let values = self
                        .unpack_word(self.repr(*result)?, word)
                        .ok_or(NativeError::Invalid("small enum payload"))?;
                    self.put(*result, values);
                    return Ok(());
                }
                let offset = self.p.layouts[repr.aggregate_id().unwrap() as usize]
                    .enum_schema
                    .as_ref()
                    .unwrap()
                    .payload_offset;
                let address = if self.indirect(repr) {
                    self.one(*base)?
                } else {
                    self.materialize(repr, self.values(*base)?)?
                };
                let ptr = self.b.ins().iadd_imm_s(address, offset as i64);
                let values = self.load(self.repr(*result)?, ptr)?;
                self.put(*result, values);
            }
        }
        Ok(())
    }
    fn terminator(&mut self, end: &End, incoming: bounds::Incoming) -> Result<(), NativeError> {
        match end {
            End::Return(r) => {
                let values = self.values(*r)?;
                if let Some(address) = self.return_address {
                    self.store(self.f.signature.result, address, values)?;
                    self.b.ins().return_(&[]);
                    return Ok(());
                }
                let out = self.wire(
                    self.f.signature.result,
                    &self.f.signature.result_wire,
                    values,
                )?;
                self.b.ins().return_(&out);
            }
            End::Jump(e) => {
                if let Some(result) = self.tail_returns[e.target as usize] {
                    let params = self
                        .f
                        .operands(self.f.blocks[e.target as usize].parameters)
                        .map_err(|_| NativeError::Invalid("return parameters"))?;
                    let result = if let Some(i) = params.iter().position(|r| *r == result) {
                        self.f
                            .operands(e.arguments)
                            .map_err(|_| NativeError::Invalid("return arguments"))?[i]
                    } else {
                        result
                    };
                    return self.terminator(&End::Return(result), incoming);
                }
                let args = self.args(e)?;
                self.b.ins().jump(self.blocks[e.target as usize], &args);
            }
            End::Branch { condition, yes, no } => {
                let c = self.one(*condition)?;
                self.branch(c, yes, no)?;
            }
            End::Guard { check, yes, no } => {
                if let Predicate::InBounds { index, length } =
                    self.f.checks[*check as usize].predicate
                    && self.kind(index)? == ScalarType::Usize
                    && (incoming.proves(self.one(index)?, length)
                        || bounds::proven(&self.b.func.dfg, self.one(index)?, length))
                {
                    let args = self.args(yes)?;
                    self.b.ins().jump(self.blocks[yes.target as usize], &args);
                } else {
                    let c = self.predicate(*check)?;
                    self.branch(c, yes, no)?;
                }
            }
            End::Panic { site, text } => {
                let s = &self.f.sites[*site as usize];
                let payload = s
                    .payload
                    .as_ref()
                    .ok_or(NativeError::Invalid("panic payload"))?;
                let (tag, data) = panic_code(payload);
                let (pointer, length) = if let Some(r) = text {
                    let v = self.values(*r)?;
                    if v.len() != 3 {
                        return Err(NativeError::Invalid("panic text"));
                    }
                    (v[0], v[1])
                } else {
                    (self.int(0), self.int(0))
                };
                let site = self.int(u64::from(self.meta.site_starts[self.id]) + u64::from(*site));
                let tag = self.int(tag);
                let data = self.int(data);
                self.helper(Helper::Panic, &[site, tag, data, pointer, length]);
                self.b.ins().trap(ir::TrapCode::unwrap_user(1));
            }
            End::Abort => {
                self.helper(Helper::OutOfMemory, &[]);
                self.b.ins().trap(ir::TrapCode::unwrap_user(1));
            }
            End::Unreachable => {
                self.b.ins().trap(ir::TrapCode::unwrap_user(1));
            }
        }
        Ok(())
    }
}
fn build_function(
    p: &LoweredProgram,
    id: usize,
    meta: &Metadata,
    options: &Options,
    func: &mut ir::Function,
    context: &mut FunctionBuilderContext,
    frontend: isa::TargetFrontendConfig,
) -> Result<(), NativeError> {
    let f = &p.functions[id];
    func.signature = meta.signatures[id].clone();
    func.name = UserFuncName::user(0, id as u32);
    let mut b = FunctionBuilder::new(func, context);
    let entry = b.create_block();
    b.append_block_params_for_function_params(entry);
    let mut values = vec![None; f.types.len()];
    let mut stack_bytes = 0usize;
    let mut phi_slots = FxHashMap::default();
    let shared = arrays::Shared::of(p, f, &meta.layouts);
    let mut blocks = Vec::with_capacity(f.blocks.len());
    for block in &f.blocks {
        let clif = b.create_block();
        blocks.push(clif);
        if matches!(block.end, End::Panic { .. } | End::Abort | End::Unreachable) {
            b.set_cold_block(clif);
        }
        for r in f
            .operands(block.parameters)
            .map_err(|_| NativeError::Invalid("block parameters"))?
        {
            let repr = f.types[*r as usize].ok_or(NativeError::Invalid("parameter type"))?;
            if !shared.contains(r)
                && repr.aggregate_id().is_some_and(|id| {
                    meta.layouts[id as usize]
                        .cells
                        .iter()
                        .any(|c| c.indirect.is_some())
                })
            {
                phi_slots.insert(*r, create_slot(&mut b, repr, p, &mut stack_bytes)?);
            }
            values[*r as usize] = Some(
                lanes(repr, meta)
                    .into_iter()
                    .map(|t| b.append_block_param(clif, t))
                    .collect(),
            );
        }
    }
    let locals = storage::allocate(
        &mut b,
        p,
        f,
        &meta.layouts,
        options.optimization,
        &shared,
        &mut stack_bytes,
    )?;
    let mut build = Builder {
        b,
        p,
        f,
        id,
        meta,
        values,
        blocks,
        locals,
        parameter_addresses: Vec::new(),
        input_text: None,
        return_address: None,
        phi_slots,
        shared,
        stack_bytes,
        refs: FxHashMap::default(),
        signature_refs: FxHashMap::default(),
        check_results: vec![None; f.checks.len()],
        tail_returns: tail_returns(f, p),
    };
    build.b.switch_to_block(entry);
    let parameters = build.b.block_params(entry).to_vec();
    let mut offset = 0;
    if f.signature.result_wire.class == WireClass::Address {
        build.return_address = Some(parameters[0]);
        offset = 1;
    }
    let mut inputs = Vec::new();
    let entry_params = f
        .operands(f.blocks[0].parameters)
        .map_err(|_| NativeError::Invalid("entry parameters"))?;
    for (index, (repr, mode, wire)) in f.signature.parameters.iter().enumerate() {
        let count = wire_types(wire).len();
        let incoming = &parameters[offset..offset + count];
        offset += count;
        if *mode == ParameterMode::Inout {
            build.parameter_addresses.push(incoming[0]);
            let snapshot = !build.shared.private.contains(&entry_params[index]);
            inputs.extend(build.load_mode(*repr, incoming[0], snapshot)?);
        } else if build.shared.borrowed.contains(&entry_params[index]) {
            inputs.extend(build.load_mode(*repr, incoming[0], false)?);
        } else {
            inputs.extend(build.decode_wire(*repr, incoming)?);
        }
    }
    let args = inputs.into_iter().map(BlockArg::Value).collect::<Vec<_>>();
    build.b.ins().jump(build.blocks[0], &args);
    let mut seen = vec![false; f.blocks.len()];
    let mut pending = vec![(0usize, false)];
    let mut order = Vec::with_capacity(f.blocks.len());
    while let Some((index, exit)) = pending.pop() {
        if exit {
            order.push(index);
            continue;
        }
        if std::mem::replace(&mut seen[index], true) {
            continue;
        }
        pending.push((index, true));
        match &f.blocks[index].end {
            End::Jump(e) => pending.push((e.target as usize, false)),
            End::Branch { yes, no, .. } | End::Guard { yes, no, .. } => {
                pending.push((no.target as usize, false));
                pending.push((yes.target as usize, false));
            }
            _ => {}
        }
    }
    let mut incoming = bounds::incoming(f);
    let mut scan_budget = 2;
    for index in order.into_iter().rev() {
        let block = &f.blocks[index];
        build.b.switch_to_block(build.blocks[index]);
        // The worker already counted the immutable entry text during START.
        // Fetch its scalar count once, outside any character-scanning loop.
        if index == 0
            && id == p.entry as usize
            && text_entry(p)
            && options.optimization == Optimization::Speed
            && f.operations
                .iter()
                .any(|op| matches!(op, Op::TextScalar { .. }))
        {
            build.prepare_text()?;
        }
        if build.input_text.is_some() && index != 0 && scan_budget > 0 {
            build.try_scan(index, &mut scan_budget)?;
        }
        for i in block.operations.clone() {
            let origin = f.source_origins[f.origins[i] as usize];
            let line = if origin.present == 0 {
                0
            } else if origin.present & 2 != 0 {
                options
                    .debug
                    .by_function
                    .get(f.source_index as usize)
                    .and_then(|lines| lines.get(origin.provenance as usize))
                    .copied()
                    .unwrap_or(0)
            } else {
                0
            };
            build.b.set_srcloc(if line > 0 {
                SourceLoc::new(line)
            } else {
                SourceLoc::default()
            });
            build.operation(&f.operations[i], options.optimization)?;
        }
        if let End::Panic { site, .. } = block.end {
            let line = f.sites[site as usize]
                .provenance
                .and_then(|p| {
                    options
                        .debug
                        .by_function
                        .get(f.source_index as usize)
                        .and_then(|lines| lines.get(p as usize))
                })
                .copied()
                .unwrap_or(0);
            build.b.set_srcloc(if line > 0 {
                SourceLoc::new(line)
            } else {
                SourceLoc::default()
            });
        }
        if let End::Branch { condition, .. } = block.end {
            bounds::Incoming::record(
                &mut incoming,
                &build.b.func.dfg,
                build.one(condition)?,
                &block.end,
            );
        }
        build.terminator(&block.end, incoming[index])?;
    }
    build.b.seal_all_blocks();
    build.b.finalize(frontend);
    Ok(())
}
// Keep the platform C ABI's shadow space off hot private-ABI frames.
fn build_panic_bridge(
    meta: &Metadata,
    func: &mut ir::Function,
    context: &mut FunctionBuilderContext,
    frontend: isa::TargetFrontendConfig,
) {
    func.name = UserFuncName::user(3, 0);
    func.signature = Helper::Panic.signature(isa::CallConv::SystemV);
    let mut b = FunctionBuilder::new(func, context);
    let entry = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    let args = b.block_params(entry).to_vec();
    let signature = b.import_signature(Helper::Panic.signature(meta.helper_cc));
    let name = b
        .func
        .declare_imported_user_function(UserExternalName::new(1, Helper::Panic as u32));
    let target = b.import_function(ExtFuncData {
        name: ExternalName::user(name),
        signature,
        colocated: false,
        patchable: false,
    });
    b.ins().call(target, &args);
    b.ins().trap(ir::TrapCode::unwrap_user(1));
    b.seal_all_blocks();
    b.finalize(frontend);
}
fn build_entry(
    p: &LoweredProgram,
    meta: &Metadata,
    func: &mut ir::Function,
    context: &mut FunctionBuilderContext,
    frontend: isa::TargetFrontendConfig,
) -> Result<(), NativeError> {
    func.name = UserFuncName::user(0, p.functions.len() as u32);
    func.signature = ir::Signature::new(meta.helper_cc);
    let mut b = FunctionBuilder::new(func, context);
    let block = b.create_block();
    b.switch_to_block(block);
    b.seal_block(block);
    let f = &p.functions[p.entry as usize];
    let mut bridge = Builder {
        b,
        p,
        f,
        id: p.entry as usize,
        meta,
        values: vec![],
        blocks: vec![],
        locals: vec![],
        parameter_addresses: vec![],
        input_text: None,
        return_address: None,
        phi_slots: FxHashMap::default(),
        shared: Default::default(),
        stack_bytes: 0,
        refs: FxHashMap::default(),
        signature_refs: FxHashMap::default(),
        check_results: vec![],
        tail_returns: vec![],
    };
    let mut args = Vec::new();
    let return_address = if f.signature.result_wire.class == WireClass::Address {
        Some(bridge.slot(f.signature.result)?)
    } else {
        None
    };
    args.extend(return_address);
    for (i, (repr, mode, wire)) in f.signature.parameters.iter().enumerate() {
        if text_entry(p) {
            args.push(bridge.helper(Helper::ArgumentText, &[])[0]);
            continue;
        }
        if *mode != ParameterMode::Read {
            return Err(NativeError::Unsupported(
                "native entry requires read-only scalars",
            ));
        }
        let k = repr
            .scalar_kind()
            .ok_or(NativeError::Unsupported("native entry scalar"))?;
        let ordinal = bridge.int(i as u64);
        let low = bridge.helper(Helper::ArgumentLow, &[ordinal])[0];
        let v: Values = match k {
            ScalarType::Unit | ScalarType::Never => Values::new(),
            ScalarType::Signed(128) | ScalarType::Unsigned(128) => {
                smallvec::smallvec![low, bridge.helper(Helper::ArgumentHigh, &[ordinal])[0]]
            }
            ScalarType::F32 => {
                let bits = bridge.b.ins().ireduce(types::I32, low);
                smallvec::smallvec![
                    bridge
                        .b
                        .ins()
                        .bitcast(types::F32, MemFlagsData::new(), bits)
                ]
            }
            ScalarType::F64 => {
                smallvec::smallvec![bridge.b.ins().bitcast(types::F64, MemFlagsData::new(), low)]
            }
            _ => {
                let t = ty(k)?;
                smallvec::smallvec![if t == types::I64 {
                    low
                } else {
                    bridge.b.ins().ireduce(t, low)
                }]
            }
        };
        args.extend(bridge.wire(*repr, wire, v)?);
    }
    let callee = bridge.function(0, p.entry);
    let call = bridge.b.ins().call(callee, &args);
    let wire_result = bridge.b.inst_results(call).to_vec();
    let result = if let Some(a) = return_address {
        bridge.load(f.signature.result, a)?
    } else {
        bridge.decode_wire(f.signature.result, &wire_result)?
    };
    if f.signature.result.aggregate_id().is_some() {
        let address = bridge.materialize(f.signature.result, result)?;
        let code = bridge.int(layout::type_id(f.signature.result));
        bridge.helper(Helper::ReturnValue, &[code, address]);
        bridge.b.ins().trap(ir::TrapCode::unwrap_user(1));
        bridge.b.finalize(frontend);
        return Ok(());
    }
    let k = f
        .signature
        .result
        .scalar_kind()
        .ok_or(NativeError::Unsupported("entry aggregate result"))?;
    let mut limbs = [bridge.int(0), bridge.int(0)];
    for (i, v) in result.into_iter().enumerate() {
        let t = bridge.b.func.dfg.value_type(v);
        limbs[i] = if t.is_float() {
            let t = if t == types::F32 {
                types::I32
            } else {
                types::I64
            };
            let bits = bridge.b.ins().bitcast(t, MemFlagsData::new(), v);
            bridge.extend(bits, Extension::Zero)
        } else {
            bridge.extend(v, Extension::Zero)
        };
    }
    let code = bridge.int(u64::from(scalar_code(k)));
    bridge.helper(Helper::ReturnScalar, &[code, limbs[0], limbs[1]]);
    bridge.b.ins().trap(ir::TrapCode::unwrap_user(1));
    bridge.b.finalize(frontend);
    Ok(())
}

// Test-only leaf probe: return result bits and the adapter's validity predicate.
// It is never an ANVL entry and never catches or resumes a source panic.
#[cfg(all(test, anvl_native_sdk))]
pub(super) fn primitive_probe(
    program: &VerifiedLoweredProgram,
    optimization: Optimization,
) -> Vec<u8> {
    named_primitive_probe(program, optimization, "primitive_probe")
}

#[cfg(all(test, anvl_native_sdk))]
pub(super) fn named_primitive_probe(
    program: &VerifiedLoweredProgram,
    optimization: Optimization,
    probe_name: &str,
) -> Vec<u8> {
    use ::object::{
        Architecture, BinaryFormat, Endianness, SymbolFlags, SymbolKind, SymbolScope,
        write::{Object, StandardSection, Symbol, SymbolSection},
    };
    let p = &program.program;
    let f = &p.functions[p.entry as usize];
    let op = f
        .operations
        .iter()
        .find(|o| matches!(o, Op::Primitive { .. }))
        .unwrap();
    let Op::Primitive {
        result,
        arguments,
        guards,
        ..
    } = op
    else {
        unreachable!()
    };
    let meta = Metadata {
        layouts: layout::collect(p).unwrap(),
        signatures: vec![],
        site_starts: vec![0; p.functions.len()],
        literal_starts: vec![0; p.functions.len()],
        helper_cc: if cfg!(windows) {
            isa::CallConv::WindowsFastcall
        } else {
            isa::CallConv::SystemV
        },
    };
    let isa = isa(
        p.target,
        &Options {
            optimization,
            verifier: true,
            ..Options::default()
        },
    )
    .unwrap();
    let mut ctx = Context::new();
    ctx.func.signature = ir::Signature::new(isa::CallConv::SystemV);
    ctx.func
        .signature
        .params
        .extend((0..5).map(|_| AbiParam::new(types::I64)));
    let mut front = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut ctx.func, &mut front);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let args = b.block_params(entry).to_vec();
        let mut builder = Builder {
            b,
            p,
            f,
            id: p.entry as usize,
            meta: &meta,
            values: vec![None; f.types.len()],
            blocks: vec![],
            locals: vec![],
            parameter_addresses: vec![],
            input_text: None,
            return_address: None,
            phi_slots: FxHashMap::default(),
            shared: Default::default(),
            stack_bytes: 0,
            refs: FxHashMap::default(),
            signature_refs: FxHashMap::default(),
            check_results: vec![None; f.checks.len()],
            tail_returns: vec![],
        };
        for (i, &r) in arguments.iter().enumerate() {
            let k = builder.kind(r).unwrap();
            let v = args[i * 2];
            if k.bits() == 128 {
                builder.put(r, [v, args[i * 2 + 1]]);
                continue;
            }
            let t = ty(k).unwrap();
            let value = if t == types::I64 {
                v
            } else {
                builder.b.ins().ireduce(t, v)
            };
            builder.put(r, [value]);
        }
        let mut valid = builder.b.ins().iconst(types::I8, 1);
        for id in guards {
            let yes = builder.predicate(*id).unwrap();
            let yes = if builder.b.func.dfg.value_type(yes) == types::I8 {
                yes
            } else {
                builder.b.ins().ireduce(types::I8, yes)
            };
            valid = builder.b.ins().band(valid, yes);
        }
        let yes = builder.b.create_block();
        let no = builder.b.create_block();
        builder.b.ins().brif(valid, yes, &[], no, &[]);
        builder.b.switch_to_block(no);
        let zero = builder.int(0);
        for offset in [0, 8, 16] {
            builder
                .b
                .ins()
                .store(MemFlagsData::new(), zero, args[4], offset);
        }
        builder.b.ins().return_(&[]);
        builder.b.switch_to_block(yes);
        builder.operation(op, optimization).unwrap();
        let bits = builder.bits(*result).unwrap();
        let one = builder.int(1);
        for (offset, value) in [(0, bits[0]), (8, bits[1]), (16, one)] {
            builder
                .b
                .ins()
                .store(MemFlagsData::new(), value, args[4], offset);
        }
        builder.b.ins().return_(&[]);
        builder.b.seal_all_blocks();
        builder.b.finalize(isa.frontend_config());
    }
    let names = ctx
        .func
        .params
        .user_named_funcs()
        .values()
        .cloned()
        .collect::<Vec<_>>();
    let code = ctx.compile(&*isa, &mut ControlPlane::default()).unwrap();
    let mut obj = Object::new(
        if cfg!(windows) {
            BinaryFormat::Coff
        } else {
            BinaryFormat::Elf
        },
        Architecture::X86_64,
        Endianness::Little,
    );
    let section = obj.section_id(StandardSection::Text);
    let symbol = obj.add_symbol(Symbol {
        name: probe_name.as_bytes().to_vec(),
        value: 0,
        size: 0,
        kind: SymbolKind::Text,
        scope: SymbolScope::Linkage,
        weak: false,
        section: SymbolSection::Undefined,
        flags: SymbolFlags::None,
    });
    let offset = obj.add_symbol_data(symbol, section, code.code_buffer(), 16);
    let helpers = Helper::ALL
        .iter()
        .map(|helper| {
            obj.add_symbol(Symbol {
                name: helper.name().as_bytes().to_vec(),
                value: 0,
                size: 0,
                kind: SymbolKind::Text,
                scope: SymbolScope::Unknown,
                weak: false,
                section: SymbolSection::Undefined,
                flags: SymbolFlags::None,
            })
        })
        .collect::<Vec<_>>();
    for r in code.buffer.relocs() {
        let FinalizedRelocTarget::ExternalName(ExternalName::User(n)) = &r.target else {
            panic!("probe relocation")
        };
        let name = &names[n.as_u32() as usize];
        assert_eq!(name.namespace, 1);
        let (kind, encoding, size) = match r.kind {
            Reloc::Abs8 => (
                ::object::RelocationKind::Absolute,
                ::object::RelocationEncoding::Generic,
                64,
            ),
            Reloc::X86CallPCRel4 => (
                if cfg!(windows) {
                    ::object::RelocationKind::Relative
                } else {
                    ::object::RelocationKind::PltRelative
                },
                ::object::RelocationEncoding::X86Branch,
                32,
            ),
            other => panic!("probe relocation: {other:?}"),
        };
        obj.add_relocation(
            section,
            ::object::write::Relocation {
                offset: offset + u64::from(r.offset),
                symbol: helpers[name.index as usize],
                addend: r.addend,
                flags: ::object::RelocationFlags::Generic {
                    kind,
                    encoding,
                    size,
                },
            },
        )
        .unwrap();
    }
    obj.write().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(all(anvl_native_sdk, target_os = "linux", target_arch = "x86_64"))]
    #[test]
    fn minimal_omits_only_unneeded_function_addresses() {
        use ::object::{Object, ObjectSymbol};

        let table_bytes = |artifact: Artifact<'_>| {
            ::object::File::parse(artifact.object_bytes())
                .unwrap()
                .symbol_by_name("anvl_native_functions")
                .unwrap()
                .size()
        };
        let options = Options::default();
        let scalar = test_support::lowered("module main; fn main(n:u64)->u64 {n}");
        assert_eq!(table_bytes(compile(&scalar, &options).unwrap()), 8);
        assert_eq!(table_bytes(compile_minimal(&scalar, &options).unwrap()), 0);

        let callable = test_support::lowered(
            "module main; fn next(x:u8)->u8 !{panic} {x+1_u8}
             fn main()->fn(u8)->u8 !{panic} {next}",
        );
        let artifact = compile_minimal(&callable, &options).unwrap();
        assert!(artifact.minimal.is_some());
        assert_eq!(table_bytes(artifact), 16);
    }

    #[test]
    fn rejected_job_does_not_leave_a_dirty_worker_context() {
        let mut source = String::from("module main;fn head(x:u64)->u64 !{panic}{var n=x;");
        for _ in 0..64 {
            source.push_str("n=n+1_u64;");
        }
        source.push_str("n}");
        for i in 0..40 {
            source.push_str(&format!("fn job{i}()->u64{{0_u64}}"));
        }
        source.push_str("fn main()->u64 !{panic}{var n=head(0_u64);");
        for i in 0..40 {
            source.push_str(&format!("n=n+job{i}();"));
        }
        source.push_str("n}");
        let mut budget = anvl_semantic::AdmissionBudget::new(
            anvl_semantic::AdmissionLimits::new(10_000_000, 1_000_000, 256).unwrap(),
        );
        let source = anvl_elaborate::compile_source_with_admission(
            source.as_bytes(),
            anvl_runtime::TargetPointerWidth::W64,
            &mut budget,
        )
        .unwrap();
        let target = if cfg!(windows) {
            Target::WindowsX64V2
        } else {
            Target::LinuxX64V2
        };
        let mut program = super::super::super::lower_and_verify(
            &source.program,
            target,
            Limits::default(),
            NonZeroUsize::MIN,
        )
        .unwrap();
        // Fault injection tests recovery; this malformed private value is never executed.
        assert!(program.program.functions.len() >= 32);
        let largest = program
            .program
            .functions
            .iter()
            .enumerate()
            .max_by_key(|(_, f)| f.operations.len())
            .unwrap()
            .0;
        assert!(largest > 0, "fixture must have an earlier definition");
        program.program.functions[largest]
            .sites
            .iter_mut()
            .find(|site| site.payload.is_some())
            .unwrap()
            .payload = None;
        assert!(matches!(
            compile(&program, &Options::default()),
            Err(NativeError::Invalid("panic payload"))
        ));
        program.program.functions[0].operations[0] = Op::Copy {
            result: 0,
            source: u32::MAX,
        };
        for workers in [1, 2, 3, 7, 22] {
            let result = compile(
                &program,
                &Options {
                    workers: NonZeroUsize::new(workers).unwrap(),
                    verifier: true,
                    ..Options::default()
                },
            );
            assert!(matches!(
                result,
                Err(NativeError::Invalid("undefined native value"))
            ));
        }
    }
}
