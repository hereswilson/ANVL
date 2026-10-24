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

type Values = SmallVec<[Value; 4]>;

fn binary_code(op: B) -> u64 {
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
    // A private SysV register-pair ABI on both x64 targets; C boundaries use C's ABI.
    let cc = match target.register_convention() {
        RegisterConvention::SysV64 => isa::CallConv::SystemV,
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
fn isa(target: Target, options: &Options) -> Result<isa::OwnedTargetIsa, NativeError> {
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
    builder
        .enable(target.cpu())
        .map_err(|e| NativeError::Codegen(e.to_string()))?;
    builder
        .finish(settings::Flags::new(flags))
        .map_err(|e| NativeError::Codegen(e.to_string()))
}
pub fn compile<'a>(
    program: &'a VerifiedLoweredProgram,
    options: &Options,
) -> Result<Artifact<'a>, NativeError> {
    let started = Instant::now();
    let p = &program.program;
    for f in &p.functions {
        if f.signature.result.needs_drop(&p.layouts)
            || f.signature
                .parameters
                .iter()
                .any(|(r, _, _)| r.needs_drop(&p.layouts))
        {
            return Err(NativeError::Unsupported("owned signature"));
        }
    }
    let isa = isa(p.target, options)?;
    let mut metadata = Metadata {
        layouts: layout::collect(p)?,
        signatures: p
            .functions
            .iter()
            .map(|f| signature(&f.signature, p.target))
            .collect(),
        site_starts: Vec::with_capacity(p.functions.len()),
        literal_starts: Vec::with_capacity(p.functions.len()),
        helper_cc: isa.default_call_conv(),
    };
    let (mut sites, mut literals) = (0u32, 0u32);
    let mut hash = Sha256::new();
    hash.update(b"anvl-native-artifact/1\0");
    hash.update(p.target.triple());
    hash.update(p.target.cpu());
    hash.update(p.target.abi_version());
    hash.update(p.target.runtime_abi_version());
    hash.update(include_bytes!(concat!(
        env!("OUT_DIR"),
        "/anvl-native-runtime.obj"
    )));
    for f in &p.functions {
        metadata.site_starts.push(sites);
        metadata.literal_starts.push(literals);
        sites = sites
            .checked_add(
                u32::try_from(f.sites.len()).map_err(|_| NativeError::Invalid("site count"))?,
            )
            .ok_or(NativeError::Invalid("site count"))?;
        literals = literals
            .checked_add(
                u32::try_from(f.literals.len())
                    .map_err(|_| NativeError::Invalid("literal count"))?,
            )
            .ok_or(NativeError::Invalid("literal count"))?;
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
    let contract: [u8; 32] = hash.finalize().into();
    struct Worker {
        context: Context,
        frontend: FunctionBuilderContext,
    }
    let jobs = (0..=p.functions.len()).collect::<Vec<_>>();
    let mut compiled = Vec::with_capacity(jobs.len());
    anvl_type::parallel::for_each_ordered_with_state(
        &jobs,
        options.workers,
        || Worker {
            context: Context::new(),
            frontend: FunctionBuilderContext::new(),
        },
        |_, id, w| {
            let result = (|| {
                if *id == p.functions.len() {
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
                        *id,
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
                            return Err(NativeError::Object(
                                "unsupported relocation target".into(),
                            ));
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
        },
        |_, out| {
            compiled.push(out?);
            Ok::<_, NativeError>(())
        },
    )?;
    let cranelift = started.elapsed();
    let started = Instant::now();
    let object = object::emit(
        p,
        &compiled,
        &metadata.literal_starts,
        &contract,
        &options.debug,
        isa.create_systemv_cie(),
    )?;
    Ok(Artifact {
        program,
        object,
        contract,
        site_starts: metadata.site_starts,
        times: CompileTimes {
            cranelift,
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
    locals: Vec<ir::StackSlot>,
    parameter_addresses: Vec<Option<Value>>,
    return_address: Option<Value>,
    refs: FxHashMap<(u32, u32), ir::FuncRef>,
    check_results: Vec<Option<Values>>,
}
impl Builder<'_, '_> {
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
        let signature = if ns == 0 {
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
            colocated: ns == 0,
            patchable: false,
        });
        self.refs.insert((ns, index), r);
        r
    }
    fn helper(&mut self, h: Helper, args: &[Value]) -> Values {
        let f = self.function(1, h as u32);
        let call = self.b.ins().call(f, args);
        self.b.inst_results(call).iter().copied().collect()
    }
    fn global(&mut self, literal: u32) -> Value {
        let name = self
            .b
            .func
            .declare_imported_user_function(UserExternalName::new(2, literal));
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
        let mut values = Values::new();
        for c in layout::cells(repr, &self.meta.layouts) {
            let offset =
                i32::try_from(c.offset).map_err(|_| NativeError::Invalid("load offset"))?;
            let v = if c.bytes == c.ty.bytes() as usize {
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
            if c.bytes == c.ty.bytes() as usize {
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
        let size = u32::try_from(repr.size(&self.p.layouts).max(1))
            .map_err(|_| NativeError::Invalid("stack value size"))?;
        let slot = self.b.create_sized_stack_slot(StackSlotData::new(
            StackSlotKind::ExplicitSlot,
            size,
            repr.alignment(&self.p.layouts).trailing_zeros() as u8,
        ));
        Ok(self.b.ins().stack_addr(types::I64, slot, 0))
    }
    fn materialize(&mut self, repr: Repr, values: Values) -> Result<Value, NativeError> {
        let a = self.slot(repr)?;
        self.store(repr, a, values)?;
        Ok(a)
    }
    fn args(&self, e: &Edge) -> Result<Vec<BlockArg>, NativeError> {
        let mut out = Vec::new();
        for r in self
            .f
            .operands(e.arguments)
            .map_err(|_| NativeError::Invalid("edge operands"))?
        {
            out.extend(self.values(*r)?.into_iter().map(BlockArg::Value));
        }
        Ok(out)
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
        let a = self.bits(source)?;
        let b = if let Some(r) = right {
            self.bits(r)?
        } else {
            [self.int(0), self.int(0)]
        };
        let code = self.int(operation);
        let kind = self.int(u64::from(scalar_code(self.kind(source)?)));
        let target_code = self.int(u64::from(scalar_code(target)));
        let policy = self.int(match policy {
            ConversionPolicy::Exact => 0,
            ConversionPolicy::Wrapping => 1,
            ConversionPolicy::Saturating => 2,
            ConversionPolicy::Trunc => 3,
            ConversionPolicy::Round => 4,
            ConversionPolicy::Floor => 5,
            ConversionPolicy::Ceil => 6,
            ConversionPolicy::Checked => 7,
        });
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
    fn operation(&mut self, op: &Op) -> Result<(), NativeError> {
        match op {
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
            Op::TextLiteral { result, literal } => {
                let address = self.global(self.meta.literal_starts[self.id] + literal);
                let len = self.int(self.f.literals[*literal as usize].len() as u64);
                let kind = self.int(0);
                self.put(*result, [address, len, kind]);
            }
            Op::Drop { value, .. } if !self.repr(*value)?.needs_drop(&self.p.layouts) => {}
            Op::Drop { .. } => return Err(NativeError::Unsupported("owned drop")),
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
                    Primitive::Convert { .. } => {
                        return Err(NativeError::Invalid("conversion dispatch"));
                    }
                };
                self.put(*result, [v]);
            }
            Op::CanonicalNaN { result, source } => {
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
                function: Callee::Direct(id),
                arguments,
                return_slot,
                ..
            } => {
                let signature = &self.p.functions[*id as usize].signature;
                let args = self
                    .f
                    .call_arguments(*arguments)
                    .map_err(|_| NativeError::Invalid("call arguments"))?;
                let mut values = Vec::new();
                let out = return_slot.map(|s| {
                    self.b
                        .ins()
                        .stack_addr(types::I64, self.locals[s.get() as usize - 1], 0)
                });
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
                let callee = self.function(0, *id);
                let call = self.b.ins().call(callee, &values);
                let result_values = self.b.inst_results(call).to_vec();
                let v = if let Some(out) = out {
                    self.load(signature.result, out)?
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
                let a = self
                    .b
                    .ins()
                    .stack_addr(types::I64, self.locals[*slot as usize], 0);
                let v = self.values(*initial)?;
                self.store(self.repr(*initial)?, a, v)?;
                self.put(*result, [a]);
            }
            Op::ParameterAddress { result, ordinal } => {
                let a = self.parameter_addresses[*ordinal as usize]
                    .ok_or(NativeError::Invalid("inout address"))?;
                self.put(*result, [a]);
            }
            Op::Load { result, address } => {
                let a = self.one(*address)?;
                let r = self.repr(*result)?;
                let v = self.load(r, a)?;
                self.put(*result, v);
            }
            Op::Store { address, value } => {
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
                let range = self.meta.layouts[id as usize]
                    .fields
                    .get(*field as usize)
                    .ok_or(NativeError::Invalid("project field"))?
                    .clone();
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
                let address = self.slot(repr)?;
                let zero = self.b.ins().iconst(types::I8, 0);
                // Inactive payload and padding are deterministic, never source values.
                for i in 0..repr.size(&self.p.layouts) {
                    self.b
                        .ins()
                        .store(MemFlagsData::new(), zero, address, i as i32);
                }
                let tag = self.b.ins().iconst(types::I32, i64::from(*ordinal));
                self.b.ins().store(MemFlagsData::new(), tag, address, 0);
                if let Some(r) = payload {
                    let ptr = self.b.ins().iadd_imm_s(address, offset as i64);
                    self.store(self.repr(*r)?, ptr, self.values(*r)?)?;
                }
                let values = self.load(repr, address)?;
                self.put(*result, values);
            }
            Op::ReadTag { result, base } => {
                let tag = self.values(*base)?[0];
                self.put(*result, [tag]);
            }
            Op::Payload { result, base, .. } => {
                let repr = self.repr(*base)?;
                let offset = self.p.layouts[repr.aggregate_id().unwrap() as usize]
                    .enum_schema
                    .as_ref()
                    .unwrap()
                    .payload_offset;
                let address = self.materialize(repr, self.values(*base)?)?;
                let ptr = self.b.ins().iadd_imm_s(address, offset as i64);
                let values = self.load(self.repr(*result)?, ptr)?;
                self.put(*result, values);
            }
            _ => return Err(NativeError::Unsupported("representation family")),
        }
        Ok(())
    }
    fn terminator(&mut self, end: &End) -> Result<(), NativeError> {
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
                let args = self.args(e)?;
                self.b.ins().jump(self.blocks[e.target as usize], &args);
            }
            End::Branch { condition, yes, no } => {
                let c = self.one(*condition)?;
                let y = self.args(yes)?;
                let n = self.args(no)?;
                self.b.ins().brif(
                    c,
                    self.blocks[yes.target as usize],
                    &y,
                    self.blocks[no.target as usize],
                    &n,
                );
            }
            End::Guard { check, yes, no } => {
                let c = self.predicate(*check)?;
                let y = self.args(yes)?;
                let n = self.args(no)?;
                self.b.ins().brif(
                    c,
                    self.blocks[yes.target as usize],
                    &y,
                    self.blocks[no.target as usize],
                    &n,
                );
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
            values[*r as usize] = Some(
                lanes(repr, meta)
                    .into_iter()
                    .map(|t| b.append_block_param(clif, t))
                    .collect(),
            );
        }
    }
    let mut locals = Vec::with_capacity(f.locals.len());
    for repr in &f.locals {
        let size = u32::try_from(repr.size(&p.layouts).max(1))
            .map_err(|_| NativeError::Invalid("local size"))?;
        locals.push(b.create_sized_stack_slot(StackSlotData::new(
            StackSlotKind::ExplicitSlot,
            size,
            repr.alignment(&p.layouts).trailing_zeros() as u8,
        )));
    }
    let mut build = Builder {
        b,
        p,
        f,
        id,
        meta,
        values,
        blocks,
        locals,
        parameter_addresses: vec![None; f.signature.parameters.len()],
        return_address: None,
        refs: FxHashMap::default(),
        check_results: vec![None; f.checks.len()],
    };
    build.b.switch_to_block(entry);
    let parameters = build.b.block_params(entry).to_vec();
    let mut offset = 0;
    if f.signature.result_wire.class == WireClass::Address {
        build.return_address = Some(parameters[0]);
        offset = 1;
    }
    let mut inputs = Vec::new();
    for (i, (repr, mode, wire)) in f.signature.parameters.iter().enumerate() {
        let count = wire_types(wire).len();
        let incoming = &parameters[offset..offset + count];
        offset += count;
        if *mode == ParameterMode::Inout {
            build.parameter_addresses[i] = Some(incoming[0]);
            inputs.extend(build.load(*repr, incoming[0])?);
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
    for index in order.into_iter().rev() {
        let block = &f.blocks[index];
        build.b.switch_to_block(build.blocks[index]);
        for i in block.operations.clone() {
            let origin = f.source_origins[f.origins[i] as usize];
            let line = if origin.present == 0 {
                0
            } else if origin.present & 2 != 0 {
                options
                    .debug
                    .by_function
                    .get(id)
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
            build.operation(&f.operations[i])?;
        }
        if let End::Panic { site, .. } = block.end {
            let line = f.sites[site as usize]
                .provenance
                .and_then(|p| {
                    options
                        .debug
                        .by_function
                        .get(id)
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
        build.terminator(&block.end)?;
    }
    build.b.seal_all_blocks();
    build.b.finalize(frontend);
    Ok(())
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
        return_address: None,
        refs: FxHashMap::default(),
        check_results: vec![],
    };
    let mut args = Vec::new();
    let return_address = if f.signature.result_wire.class == WireClass::Address {
        Some(bridge.slot(f.signature.result)?)
    } else {
        None
    };
    args.extend(return_address);
    for (i, (repr, mode, wire)) in f.signature.parameters.iter().enumerate() {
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

#[cfg(test)]
mod tests {
    use super::*;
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
        program.program.functions[1].operations[0] = Op::Copy {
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
