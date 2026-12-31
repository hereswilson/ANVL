//! Compiler-private W64 stream controllers. No file, source or IR inputs here.
use super::*;
use crate::shared::{stream, stream_meter};
use sha2::{Digest, Sha256};

/// The private seal is checked again by the worker linker before staging.
#[doc(hidden)]
pub struct StreamObject {
    pub object: Vec<u8>,
    pub contract: [u8; 32],
    pub meter: String,
    pub sites: Vec<(u64, u32)>,
    pub ir: String,
    pub(in crate::shared::native) seal: [u8; 32],
}

pub(super) const DECLARATIONS: &str = "\
declare void @anvl_stream(i64, i64, i64, ptr, i64, ptr)
declare void @anvl_tick(i64)
declare void @anvl_shape(i64, i64)
@stream_depth = private global i32 0, align 4
@csv_left = external global <4 x i32>, align 16
@csv_active = external global <4 x i32>, align 16
@csv_high = external global <4 x i32>, align 16
declare <4 x i32> @llvm.smax.v4i32(<4 x i32>, <4 x i32>)
declare i1 @llvm.expect.i1(i1, i1)

; stream_meter::accumulate bounds debit differences to +/-2^30 and
; CSV_STACK minus (active + delta) to +/-65536. Check before either store.
define internal i1 @try_tick(<4 x i32> %debit, <4 x i32> %delta) alwaysinline {
entry:
  %left = load <4 x i32>, ptr @csv_left, align 16
  %base = load <4 x i32>, ptr @csv_active, align 16
  %next = sub <4 x i32> %left, %debit
  %peak = add <4 x i32> %base, %delta
  %room = sub <4 x i32> <i32 65536, i32 65536, i32 65536, i32 65536>, %peak
  %combined = or <4 x i32> %next, %room
  %negative = icmp slt <4 x i32> %combined, zeroinitializer
  %mask = bitcast <4 x i1> %negative to i4
  %fits = icmp eq i4 %mask, 0
  %depth = load i32, ptr @stream_depth, align 4
  %flat = icmp eq i32 %depth, 0
  %ok = and i1 %flat, %fits
  %fast = call i1 @llvm.expect.i1(i1 %ok, i1 true)
  br i1 %fast, label %commit, label %replay
commit:
  %high = load <4 x i32>, ptr @csv_high, align 16
  %max = call <4 x i32> @llvm.smax.v4i32(<4 x i32> %high, <4 x i32> %peak)
  store <4 x i32> %next, ptr @csv_left, align 16
  store <4 x i32> %max, ptr @csv_high, align 16
  ret i1 true
replay:
  ret i1 false
}
";

const CSV: &str = "080a3ff626a1ed4acb3f72effdf043df4d6b37d34302e6b1358e684d29c74c0f";
const LOG: &str = "2c1082aba5409166c21965f1d19278ceb1db385ab92249927b17c5c63b3a3ab4";
const SCAN: &str = "bf0320958817dff98a391a2049d0f05da7e34e0621d40a80c02cfc3d6036740c";

fn inventory(p: &LoweredProgram) -> Result<Vec<(u64, u32)>, NativeError> {
    let entry = &p.functions[p.entry as usize];
    let log = entry.subject.digest() == LOG;
    let expected: &[(u32, u32, u32)] = match entry.subject.digest() {
        CSV => &[(1, 15, 1), (1, 234, 3), (2, 9, 2), (8, 4, 2), (12, 31, 3)],
        LOG => &[(2, 9, 2), (34, 45, 3), (36, 4, 1), (36, 175, 3)],
        _ => return Err(NativeError::Invalid("unknown stream entry")),
    };
    if entry.signature.parameters.len() != (if log { 9 } else { 0 })
        || entry.signature.result.scalar_kind() != Some(ScalarType::Unsigned(8))
    {
        return Err(NativeError::Invalid("stream entry signature"));
    }
    let mut sites = Vec::new();
    let mut incoming = vec![0usize; p.functions.len()];
    let mut edges = vec![Vec::new(); p.functions.len()];
    let mut recursion = false;
    for (id, f) in p.functions.iter().enumerate() {
        let mut point = None;
        for op in &f.operations {
            match *op {
                Op::Point { block, pos } => point = Some((block, pos)),
                Op::Stream { site, op, .. } => {
                    if site >> 32 != u64::from(f.source_index)
                        || point.map(|(b, _)| b) != Some(site as u32)
                    {
                        return Err(NativeError::Invalid("stream site origin"));
                    }
                    sites.push((site, op));
                }
                Op::Call {
                    function: Callee::Direct(to),
                    ..
                } if to as usize == id => {
                    if !log
                        || recursion
                        || f.source_index != 33
                        || f.subject.digest() != SCAN
                        || point != Some((106, 0))
                    {
                        return Err(NativeError::Invalid("unexpected stream recursion"));
                    }
                    recursion = true;
                }
                Op::Call {
                    function: Callee::Direct(to),
                    ..
                } => {
                    edges[id].push(to as usize);
                    incoming[to as usize] += 1;
                }
                Op::Call { .. } => return Err(NativeError::Invalid("indirect stream call")),
                _ => {}
            }
        }
    }
    sites.sort_unstable();
    if log != recursion
        || !sites.iter().copied().eq(expected
            .iter()
            .map(|&(f, b, op)| ((u64::from(f) << 32) | u64::from(b), op)))
    {
        return Err(NativeError::Invalid("stream inventory"));
    }
    let mut ready: Vec<_> = (0..incoming.len()).filter(|&i| incoming[i] == 0).collect();
    while let Some(i) = ready.pop() {
        for &to in &edges[i] {
            incoming[to] -= 1;
            if incoming[to] == 0 {
                ready.push(to);
            }
        }
    }
    if incoming.iter().any(|&n| n != 0) {
        return Err(NativeError::Invalid("stream call cycle"));
    }
    Ok(sites)
}

// For hosted slot credit the pinned compiler must account for exactly the
// program bodies and entry bridge. Do not accept specialized or extra helpers.
fn hosted_stack(p: &LoweredProgram, usage: &str, object: &[u8]) -> Result<(), NativeError> {
    use ::object::{Architecture, BinaryFormat, Object, ObjectKind, ObjectSymbol, SymbolKind};
    const BAD: NativeError = NativeError::Invalid("LLVM stack evidence");
    let file = ::object::File::parse(object).map_err(|_| BAD)?;
    let format = match p.target {
        Target::WindowsX64V2 => BinaryFormat::Coff,
        Target::LinuxX64V2 => BinaryFormat::Elf,
        _ => return Err(BAD),
    };
    if file.format() != format
        || file.kind() != ObjectKind::Relocatable
        || file.architecture() != Architecture::X86_64
        || !usage.ends_with('\n')
    {
        return Err(BAD);
    }

    let mut names = std::collections::BTreeSet::new();
    for symbol in file.symbols() {
        if symbol.is_undefined() {
            let name = symbol.name().map_err(|_| BAD)?;
            // Only the existing worker ABI and known compiler runtime imports.
            let platform = format == BinaryFormat::Coff && matches!(name, "__chkstk" | "_fltused");
            if !platform
                && !matches!(name, "memcpy" | "memmove" | "memset")
                && !Helper::ALL.iter().any(|h| h.name() == name)
            {
                return Err(BAD);
            }
        } else if symbol.is_definition()
            && symbol.kind() == SymbolKind::Text
            && !names.insert(symbol.name().map_err(|_| BAD)?)
        {
            return Err(BAD);
        }
    }
    if names.len() != p.functions.len() + 1 {
        return Err(BAD);
    }
    let mut frames = vec![0usize; p.functions.len()];
    let mut bridge = 0;
    for row in usage.lines() {
        let (name, bytes) = row
            .strip_prefix("module.ll:")
            .and_then(|s| s.strip_suffix("\tstatic"))
            .and_then(|s| s.split_once('\t'))
            .ok_or(BAD)?;
        if !names.remove(name) || !bytes.bytes().all(|b| b.is_ascii_digit()) {
            return Err(BAD);
        }
        // Allow 64 bytes for return address, alignment and Win64 shadow space,
        // plus the entire 128-byte SysV red zone even with -mno-red-zone.
        let size = bytes
            .parse::<usize>()
            .map_err(|_| BAD)?
            .checked_add(192)
            .ok_or(BAD)?;
        if name == "anvl_entry" {
            bridge = size;
        } else {
            let id = name
                .strip_prefix('f')
                .and_then(|s| s.parse::<usize>().ok())
                .ok_or(BAD)?;
            if name != format!("f{id}") {
                return Err(BAD);
            }
            *frames.get_mut(id).ok_or(BAD)? = size;
        }
    }
    // Private calls use SysV on both x64 hosts. Charge any stack arguments
    // to the callee once, including the bridge's call to the entry function.
    // Count even float lanes against just six registers and do not rely on
    // the caller's .su record including outgoing arguments.
    for (frame, f) in frames.iter_mut().zip(&p.functions) {
        let sig = &f.signature;
        let mut lanes = usize::from(sig.result_wire.class == WireClass::Address);
        for (_, _, wire) in &sig.parameters {
            let words = if wire.class == WireClass::Address {
                1
            } else {
                wire.lanes.iter().flatten().count()
            };
            lanes = lanes.checked_add(words).ok_or(BAD)?;
        }
        let extra = lanes
            .saturating_sub(6)
            .checked_mul(8)
            .and_then(|n| n.checked_next_multiple_of(16))
            .ok_or(BAD)?;
        *frame = frame.checked_add(extra).ok_or(BAD)?;
    }
    if !names.is_empty() || stack::peak(p, &frames, bridge).is_none() {
        return Err(BAD);
    }
    // Acyclic direct calls permit at most one live activation of each body.
    // Charge all of them, even siblings, without assuming LLVM kept each edge.
    let total = frames
        .into_iter()
        .try_fold(bridge, usize::checked_add)
        .ok_or(BAD)?;
    if total > arrays::STACK_LIMIT {
        return Err(NativeError::Unsupported("native stack storage budget"));
    }
    Ok(())
}

// All emitted program functions are noinline and address-taken. Every static
// frame is charged once, except scan_value which can have its initial frame
// plus 32 nested activations. Keep 16 MiB of the pinned 64 MiB for runtime,
// startup and ABI overhead beyond the per-frame allowance.
pub(in crate::shared::native) fn check_stack(
    p: &LoweredProgram,
    usage: &str,
    object: &[u8],
) -> Result<(), NativeError> {
    if !p.stream {
        return hosted_stack(p, usage, object);
    }
    use ::object::{Object, ObjectSymbol, SymbolKind};
    let bad = NativeError::Invalid("stream stack evidence");
    let mut frames = std::collections::BTreeMap::new();
    for line in usage.lines() {
        let mut fields = line.rsplitn(3, '\t');
        if fields.next() != Some("static") {
            return Err(bad);
        }
        let size = fields
            .next()
            .and_then(|s| s.parse::<usize>().ok())
            .ok_or_else(|| bad.clone())?;
        let name = fields
            .next()
            .and_then(|s| s.rsplit(':').next())
            .filter(|s| !s.is_empty())
            .ok_or_else(|| bad.clone())?;
        if frames.insert(name, size.saturating_add(64)).is_some() {
            return Err(bad);
        }
    }
    let file = ::object::File::parse(object).map_err(|e| NativeError::Object(e.to_string()))?;
    if !frames.contains_key("anvl_entry")
        || file.symbols().any(|s| {
            s.is_definition()
                && s.kind() == SymbolKind::Text
                && s.name().map_or(true, |name| !frames.contains_key(name))
        })
    {
        return Err(bad);
    }
    for (id, f) in p.functions.iter().enumerate() {
        let bytes = frames
            .get_mut(format!("f{id}").as_str())
            .ok_or_else(|| bad.clone())?;
        if f.subject.digest() == SCAN {
            *bytes = bytes.saturating_mul(33);
        }
    }
    // Reject extra specialized function bodies with unproven recursion depth.
    if frames.keys().any(|name| {
        *name != "anvl_entry"
            && !name.starts_with("copy")
            && !name
                .strip_prefix('f')
                .and_then(|s| s.parse::<usize>().ok())
                .is_some_and(|id| id < p.functions.len())
    }) {
        return Err(bad);
    }
    let total = frames.values().copied().fold(0usize, usize::saturating_add);
    if total > 48 * 1024 * 1024 {
        return Err(NativeError::Unsupported(
            "native stream stack storage budget",
        ));
    }
    Ok(())
}

/// Compile one verified controller for the private isolated Windows worker.
#[doc(hidden)]
pub fn compile_stream_llvm(
    program: &VerifiedLoweredProgram,
    source: &anvl_ssa::VerifiedProgram,
    options: &Options,
) -> Result<StreamObject, NativeError> {
    let p = &program.program;
    if !p.stream
        || p.target != Target::WindowsX64V2
        || process::host_target()? != p.target
        || !options.verifier
        || options.optimization != Optimization::Speed
    {
        return Err(NativeError::Unsupported("private stream route"));
    }
    // A second, independently supplied VerifiedProgram is not evidence of
    // identity. Bind its full lowering before using its program-local charges.
    let bound = stream::lower_and_verify(
        source,
        "log-stream-0.1",
        p.target,
        Limits::default(),
        options.workers,
    )
    .map_err(|_| NativeError::Invalid("stream source verification"))?;
    if &bound != program || source.stream_charges().is_none() {
        return Err(NativeError::Invalid("stream source or charges"));
    }
    let sites = inventory(p)?;
    let (hooks, meter) = stream_meter::hooks(p, source)
        .map_err(|e| NativeError::Codegen(format!("stream meter: {e:?}")))?;
    let count = p
        .functions
        .iter()
        .flat_map(|f| &f.operations)
        .filter(|op| matches!(op, Op::Point { .. }))
        .count();
    if meter.is_empty()
        || hooks.len() != count
        || !hooks
            .values()
            .flatten()
            .any(|h| matches!(h, Hook::Tick(..)))
    {
        return Err(NativeError::Invalid("incomplete stream meter"));
    }
    let (base, starts) = codegen::artifact_identity(p)?;
    let mut hash = Sha256::new();
    hash.update(b"ANVL-private-stream-1\0");
    hash.update(base);
    hash.update((meter.len() as u64).to_le_bytes());
    hash.update(meter.as_bytes());
    for (site, op) in &sites {
        hash.update(site.to_le_bytes());
        hash.update(op.to_le_bytes());
    }
    let contract: [u8; 32] = hash.finalize().into();
    let ir = module(p, &contract, &starts, Some(&hooks))?;
    let object = process::llvm_object_checked(p.target, &ir, options.optimization, Some(p))?;
    let seal =
        crate::shared::native::stream_worker::stream_seal(&object, &contract, &meter, &sites, &ir);
    Ok(StreamObject {
        object,
        contract,
        meter,
        sites,
        ir,
        seal,
    })
}

impl Emitter<'_> {
    pub(super) fn stream_argument(&mut self, i: usize) -> Result<String, NativeError> {
        use ScalarType::{Bool, Unsigned, Usize};
        let (repr, mode, wire) = &self.f.signature.parameters[i];
        let invalid = NativeError::Invalid("stream argument layout");
        if *mode != ParameterMode::Read {
            return Err(invalid);
        }
        if i == 6 {
            let id = repr.aggregate_id().ok_or_else(|| invalid.clone())?;
            let l = &self.p.layouts[id as usize];
            if wire.class != WireClass::Address
                || l.size != 256
                || !l.array.is_some_and(|a| {
                    a.element.scalar_kind() == Some(Unsigned(8)) && a.count == 256 && a.stride == 1
                })
            {
                return Err(invalid);
            }
            let filter = self.slot(256, 1);
            self.zero(&filter, 256);
            return Ok(format!("ptr {filter}"));
        }
        let (ty, value) = match i {
            0 | 8 => (Bool, 0),
            1 => (Usize, 65_536),
            2 => (Usize, 32),
            3 => (Usize, 256),
            4 => (Usize, 4096),
            5 => (Unsigned(8), 0),
            7 => (Usize, 0),
            _ => return Err(invalid),
        };
        if repr.scalar_kind() != Some(ty) || !matches!(wire.lanes, [Some(_), None]) {
            return Err(invalid);
        }
        Ok(format!("i64 {value}"))
    }

    // Look ahead only from a fixed tick, never over an edge, guard, call,
    // or visible write. A deferred constant must target its own private alloca.
    pub(super) fn stream_block(&mut self, mut ops: &[Op]) -> Result<(), NativeError> {
        let hooks = self
            .hooks
            .ok_or(NativeError::Invalid("missing stream hooks"))?;
        while let Some((first, rest)) = ops.split_first() {
            let mut end = 0;
            let [mut t, mut e, mut b, mut c, mut l] = [0_i64; 5];
            for (i, op) in ops.iter().enumerate() {
                let [dt, de, db, dc, dl] = match *op {
                    Op::Point { block, pos } => match hooks
                        .get(&(self.f.source_index, block, pos))
                        .ok_or(NativeError::Invalid("missing stream point"))?
                        .as_slice()
                    {
                        [] if i != 0 => continue,
                        [Hook::Tick(_, Some(cost))] => *cost,
                        _ => break,
                    },
                    Op::Constant { result, .. }
                        if i != 0
                            && self.repr(result).scalar_kind().is_some()
                            && self.slots.root(result) == result
                            && !self.storage.borrows(result)
                            && self.storage.return_offset(result).is_none()
                            && self.arrays.ordinal(result).is_none()
                            && self.arrays.large != Some(result) =>
                    {
                        continue;
                    }
                    _ => break,
                };
                // Each input already passed stream_meter::accumulate. Preserve
                // its bounds before adding. Maxima share the same frame base.
                if !(0..=16_000_000 - t).contains(&dt)
                    || !(0..=768_000_000 - e).contains(&de)
                    || !(0..=1_073_741_824 - b).contains(&db)
                    || !(0..=65_536).contains(&dc)
                    || !(0..=65_536).contains(&dl)
                {
                    break;
                }
                t += dt;
                e += de;
                b += db;
                c = c.max(dc);
                l = l.max(dl);
                end = i + 1;
            }
            // A run must start and end with a tick. Singletons stay on C.
            if end < 2 {
                self.operation(first)?;
                ops = rest;
                continue;
            }
            let paid = self.inst(format_args!(
                "call i1 @try_tick(<4 x i32> <i32 {t}, i32 {e}, i32 {b}, i32 0>, \
                 <4 x i32> <i32 {c}, i32 {l}, i32 0, i32 0>)"
            ));
            let label = &paid[1..];
            writeln!(
                self.out,
                "  br i1 {paid}, label %{label}_done, label %{label}_slow\n{label}_slow:"
            )
            .unwrap();
            let (run, tail) = ops.split_at(end);
            for op in run {
                if let Op::Point { block, pos } = *op {
                    self.stream_point(block, pos)?;
                }
            }
            writeln!(self.out, "  br label %{label}_done\n{label}_done:").unwrap();
            for op in run {
                if matches!(op, Op::Constant { .. }) {
                    self.operation(op)?;
                }
            }
            ops = tail;
        }
        Ok(())
    }

    pub(super) fn stream_point(&mut self, block: u32, pos: u32) -> Result<(), NativeError> {
        let hooks = self
            .hooks
            .and_then(|h| h.get(&(self.f.source_index, block, pos)))
            .ok_or(NativeError::Invalid("missing stream point"))?;
        for hook in hooks {
            match *hook {
                Hook::Tick(id, _) => {
                    writeln!(self.out, "  call void @anvl_tick(i64 {id})").unwrap();
                }
                Hook::Shape(kind, r) => {
                    let id = self
                        .repr(r)
                        .aggregate_id()
                        .ok_or(NativeError::Invalid("shape type"))?;
                    let layout = &self.p.layouts[id as usize];
                    let value = match kind {
                        1 if layout.is_text && layout.size == 24 => {
                            let len = self.offset(&reg(r), 8);
                            self.load("i64", &len)
                        }
                        2 | 3 if layout.enum_schema.is_some() && layout.size == 8 => {
                            let tag = self.load("i32", &reg(r));
                            self.inst(format!("zext i32 {tag} to i64"))
                        }
                        _ => return Err(NativeError::Invalid("stream shape")),
                    };
                    writeln!(self.out, "  call void @anvl_shape(i64 {kind}, i64 {value})").unwrap();
                }
            }
        }
        Ok(())
    }

    pub(super) fn stream_call(
        &mut self,
        site: u64,
        op: u32,
        args: Operands,
        result: Reg,
    ) -> Result<(), NativeError> {
        let args = self
            .f
            .operands(args)
            .map_err(|_| NativeError::Invalid("stream operands"))?;
        let (width, head, data, used) = match (op, args, self.size(self.repr(result))) {
            (1, [n], 4104) => ("i32", *n, "null".to_string(), "0".to_string()),
            (2, [channel, bytes, n], 8) if self.size(self.repr(*bytes)) == 4096 => {
                let len = self.load("i32", &reg(*n));
                (
                    "i8",
                    *channel,
                    reg(*bytes),
                    self.inst(format!("zext i32 {len} to i64")),
                )
            }
            (3, [channel], 8) => ("i8", *channel, "null".to_string(), "0".to_string()),
            _ => return Err(NativeError::Invalid("stream ABI")),
        };
        let raw = self.load(width, &reg(head));
        let a = self.inst(format!("zext {width} {raw} to i64"));
        writeln!(self.out,
            "  call void @anvl_stream(i64 {site}, i64 {op}, i64 {a}, ptr {data}, i64 {used}, ptr {})",
            reg(result)).unwrap();
        Ok(())
    }
}

#[cfg(test)]
mod hosted_stack_tests {
    use super::*;
    use crate::shared::tests::{compile, draft};
    use ::object::write::{Object, StandardSection, Symbol, SymbolSection};
    use ::object::{Architecture, BinaryFormat, Endianness, SymbolFlags, SymbolKind, SymbolScope};

    // Symbol metadata only. Never link or execute these objects.
    fn image(format: BinaryFormat, names: &[&str], import: Option<&str>) -> Vec<u8> {
        let mut obj = Object::new(format, Architecture::X86_64, Endianness::Little);
        let text = obj.section_id(StandardSection::Text);
        for name in names.iter().copied().chain(import) {
            let id = obj.add_symbol(Symbol {
                name: name.as_bytes().to_vec(),
                value: 0,
                size: 0,
                kind: SymbolKind::Text,
                scope: SymbolScope::Linkage,
                weak: false,
                section: SymbolSection::Undefined,
                flags: SymbolFlags::None,
            });
            if Some(name) != import {
                obj.add_symbol_data(id, text, &[0], 1);
            }
        }
        obj.write().unwrap()
    }

    const NAMES: &[&str] = &["f0", "f1", "anvl_entry"];
    const GOOD: &str =
        "module.ll:f0\t98344\tstatic\nmodule.ll:anvl_entry\t24\tstatic\nmodule.ll:f1\t8\tstatic\n";

    fn program() -> LoweredProgram {
        draft(&compile(
            "module main; fn leaf(x:bool)->bool {x} fn main(x:bool)->bool {leaf(x)}",
        ))
    }

    #[test]
    fn exact_budget_includes_every_frame_and_bridge() {
        let mut p = program();
        for (format, target) in [
            (BinaryFormat::Coff, Target::WindowsX64V2),
            (BinaryFormat::Elf, Target::LinuxX64V2),
        ] {
            p.target = target;
            let bytes = image(format, NAMES, Some("memcpy"));
            assert_eq!(check_stack(&p, GOOD, &bytes), Ok(()));
            // 16,776,608 + 24 + 8 + three 192-byte margins = 16 MiB.
            let exact = GOOD.replace("98344", "16776608");
            assert_eq!(check_stack(&p, &exact, &bytes), Ok(()));
            for excess in [
                exact.replace("24", "25"),
                exact.replace("16776608", "16776609"),
            ] {
                assert_eq!(
                    check_stack(&p, &excess, &bytes),
                    Err(NativeError::Unsupported("native stack storage budget"))
                );
            }
        }
    }

    #[test]
    fn wide_private_calls_include_stack_arguments_once() {
        // Exactly six lanes on both calls. The u128 result uses registers.
        let six = draft(&compile(
            "module main;
             fn leaf(a:u128,b:u128,c:u128)->u128 {a}
             fn main(a:u128,b:u128,c:u128)->u128 {leaf(a,b,c)}",
        ));
        // From anvl_entry to main: three pairs, one scalar and a hidden
        // result pointer = 8 lanes, 16 stack bytes. The leaf also takes a
        // pointer to the row: 9 lanes, 24 stack bytes rounded to 32.
        let wide = draft(&compile(
            "module main;
             type Row=[u64;3];
             fn leaf(a:u128,b:u128,c:u128,d:u64,row:Row)->Row {row}
             fn main(a:u128,b:u128,c:u128,d:u64)->Row {leaf(a,b,c,d,[d;3])}",
        ));
        for (mut p, frame) in [(six, "16776608"), (wide, "16776560")] {
            for (format, target) in [
                (BinaryFormat::Coff, Target::WindowsX64V2),
                (BinaryFormat::Elf, Target::LinuxX64V2),
            ] {
                p.target = target;
                let bytes = image(format, NAMES, None);
                let exact = GOOD.replace("98344", frame);
                assert_eq!(check_stack(&p, &exact, &bytes), Ok(()));
                assert_eq!(
                    check_stack(&p, &exact.replace("24", "25"), &bytes),
                    Err(NativeError::Unsupported("native stack storage budget"))
                );
            }
        }
    }

    #[test]
    fn incomplete_or_unmodelled_stack_evidence_fails_closed() {
        let p = program();
        let coff = BinaryFormat::Coff;
        let bytes = image(coff, NAMES, None);
        let bad = NativeError::Invalid("LLVM stack evidence");
        for text in [
            GOOD.replace("module.ll:f1\t8\tstatic\n", ""),
            GOOD.replace("module.ll:anvl_entry\t24\tstatic\n", ""),
            GOOD.replace("f1", "f01"),
            GOOD.replace("module.ll:", "other.ll:"),
            GOOD.replace("98344", "+1"),
            GOOD.replace("98344", &usize::MAX.to_string()),
            GOOD.replace("static", "dynamic"),
            format!("{GOOD}module.ll:f1\t8\tstatic\n"),
            format!("{GOOD}module.ll:copy42\t8\tstatic\n"),
        ] {
            assert_eq!(check_stack(&p, &text, &bytes), Err(bad.clone()), "{text}");
        }
        for wrong in [
            image(BinaryFormat::Elf, NAMES, None),
            image(coff, &["f0", "f1"], None),
            image(coff, &["f0", "anvl_entry", "copy1"], None),
            image(coff, NAMES, Some("unknown_helper")),
        ] {
            assert_eq!(check_stack(&p, GOOD, &wrong), Err(bad.clone()));
        }
    }
}
