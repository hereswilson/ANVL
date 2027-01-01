//! Experimental hosted backend. Only verified operations and numeric IDs
//! become instructions. User strings are byte-escaped constant data.
use super::*;
use std::{cell::Cell, fmt::Write, time::Instant};

mod abi;
mod aggregate;
mod arrays;
mod inout;
mod math;
mod owned;
mod slots;
mod stack;
#[cfg(test)]
mod stream_inout_tests;
pub(super) mod streaming;
use crate::shared::stream_meter::{Hook, Hooks};
pub use streaming::{StreamObject, compile_stream_llvm};

pub fn compile_llvm<'a>(
    program: &'a VerifiedLoweredProgram,
    options: &Options,
) -> Result<Artifact<'a>, NativeError> {
    compile_using(program, |target, ir, proof| {
        if proof {
            process::llvm_object_checked(target, &ir, options.optimization, Some(&program.program))
        } else {
            process::llvm_object(target, &ir, options.optimization)
        }
    })
}

pub(super) fn compile_using<'a>(
    program: &'a VerifiedLoweredProgram,
    build: impl FnOnce(Target, String, bool) -> Result<Vec<u8>, NativeError>,
) -> Result<Artifact<'a>, NativeError> {
    let started = Instant::now();
    let p = &program.program;
    if p.stream {
        return Err(NativeError::Unsupported("private stream route"));
    }
    if p.target != process::host_target()? {
        return Err(NativeError::Unsupported("LLVM host target"));
    }
    let (contract, site_starts) = codegen::artifact_identity(p)?;
    let mut frames = Frames {
        sizes: Vec::with_capacity(p.functions.len()),
        first: None,
    };
    let (ir, bridge) = module_frames(p, &contract, &site_starts, None, Some(&mut frames))
        .map_err(|error| frames.first.take().unwrap_or(error))?;
    let proof = frames.first.is_some();
    let llvm_stack = if proof {
        stack::proven_peak(p, &frames.sizes, bridge)
    } else {
        stack::peak(p, &frames.sizes, bridge)
    };
    if llvm_stack.is_none()
        && let Some(error) = frames.first.take()
    {
        return Err(error);
    }
    let llvm = started.elapsed();
    let started = Instant::now();
    // The exceptional path requires independent evidence for this exact
    // machine object. Without it the original frame refusal still wins.
    let object = build(p.target, ir, proof).map_err(|error| frames.first.unwrap_or(error))?;
    Ok(Artifact {
        program,
        object,
        contract,
        minimal: None,
        site_starts,
        times: CompileTimes {
            llvm,
            llvm_stack,
            object: started.elapsed(),
            ..CompileTimes::default()
        },
    })
}

/// Export an unlinked worker module for cross-target conformance testing.
/// Target selection never picks an executable, a runtime or a launcher.
pub fn emit_hosted_llvm(program: &VerifiedLoweredProgram) -> Result<String, NativeError> {
    let p = &program.program;
    if p.stream {
        return Err(NativeError::Unsupported("private stream route"));
    }
    match p.target {
        Target::DarwinX64V2 | Target::DarwinArm64 => {}
        #[cfg(feature = "native-arm64")]
        Target::LinuxArm64 => {}
        _ => return Err(NativeError::Unsupported("hosted LLVM export target")),
    }
    let (contract, site_starts) = codegen::artifact_identity(p)?;
    module(p, &contract, &site_starts, None)
}

fn module(
    p: &LoweredProgram,
    contract: &[u8; 32],
    site_starts: &[u32],
    hooks: Option<&Hooks>,
) -> Result<String, NativeError> {
    module_frames(p, contract, site_starts, hooks, None).map(|(ir, _)| ir)
}

// Only the hosted object path can defer a frame refusal.
struct Frames {
    sizes: Vec<usize>,
    first: Option<NativeError>,
}

fn module_frames(
    p: &LoweredProgram,
    contract: &[u8; 32],
    site_starts: &[u32],
    hooks: Option<&Hooks>,
    mut frames: Option<&mut Frames>,
) -> Result<(String, usize), NativeError> {
    if p.stream != hooks.is_some() {
        return Err(NativeError::Unsupported("private stream route"));
    }
    let layouts = layout::collect(p)?;
    let tagged = aggregate::tagged_layouts(p);
    let analysis = storage::Analysis::new(p);
    // stack::proven_peak requires every emitted function to be reached,
    // only direct calls and no cycles. A single counterexample suffices.
    let credit_impossible = !p.stream
        && p.functions.iter().enumerate().any(|(id, f)| {
            f.operations.iter().any(|op| match *op {
                Op::Call {
                    function: Callee::Indirect(_),
                    ..
                } => true,
                Op::Call {
                    function: Callee::Direct(to),
                    ..
                } => to as usize == id,
                _ => false,
            })
        });
    let read_borrows = arrays::read_borrows(p, &tagged, credit_impossible);
    let mut ir = format!("target triple = \"{}\"\n", p.target.triple());
    ir.push_str(
        "declare i64 @anvl_argument_low(i64)
declare i64 @anvl_argument_text()
declare i64 @anvl_argument_high(i64)
declare void @anvl_numeric(i64, i64, i64, i64, i64, i64, i64, i64, ptr)
declare void @anvl_return_scalar(i64, i64, i64) noreturn
declare void @anvl_return_value(i64, ptr) noreturn
declare void @anvl_panic(i64, i64, i64, ptr, i64) noreturn
declare void @anvl_out_of_memory() noreturn
declare i64 @anvl_owned(i64, i64, i64, i64, i64, i64)
declare void @llvm.trap()
declare void @llvm.memmove.p0.p0.i64(ptr, ptr, i64, i1 immarg)
declare void @llvm.memset.p0.i64(ptr, i8, i64, i1 immarg)
",
    );
    if p.stream {
        ir.push_str(streaming::DECLARATIONS);
    }
    math::declarations(&mut ir);
    let (types, fields) = layout::descriptors(p);
    bytes(&mut ir, "anvl_program_contract", contract);
    bytes(&mut ir, "anvl_native_types", &types);
    bytes(&mut ir, "anvl_native_fields", &fields);
    for (name, count) in [
        ("type", p.layouts.len()),
        ("field", fields.len() / 16),
        ("function", p.functions.len()),
    ] {
        writeln!(ir, "@anvl_native_{name}_count = constant i64 {count}").unwrap();
    }
    write!(
        ir,
        "@anvl_native_functions = constant [{} x ptr] [",
        p.functions.len()
    )
    .unwrap();
    for id in 0..p.functions.len() {
        if id != 0 {
            ir.push_str(", ");
        }
        write!(ir, "ptr @f{id}").unwrap();
    }
    ir.push_str("]\n");
    let bulk = Cell::new(false);
    let mut bridge = 0;
    for (id, f) in p.functions.iter().enumerate() {
        for (i, text) in f.literals.iter().enumerate() {
            bytes(&mut ir, &format!("lit{id}_{i}"), text.as_bytes());
        }
        let emitter = || Emitter {
            p,
            bulk: p.stream.then_some(&bulk),
            f,
            id,
            hooks,
            layouts: &layouts,
            tagged: &tagged,
            credit_impossible,
            drop_budget: Limits::default().blocks,
            slots: slots::Slots::default(),
            storage: storage::Plan::default(),
            bounds: loop_bounds::Plan::default(),
            arrays: arrays::Arrays::default(),
            out: String::new(),
            allocas: String::new(),
            next: 0,
            stack: FrameStorage::default(),
        };
        if id == 0 {
            emitter().copy_functions(&mut ir);
        }
        let allocated = emitter().function(
            &mut ir,
            site_starts[id],
            &analysis,
            read_borrows[id],
            frames.as_deref_mut(),
        )?;
        if let Some(frames) = &mut frames {
            frames.sizes.push(allocated);
        }
        if id == p.entry as usize {
            bridge = emitter().entry(&mut ir)?;
        }
    }
    if bulk.get() {
        ir.push_str(BULK_COPY);
    }
    Ok((ir, bridge))
}

// Keep large stream copies opaque to scalar replacement in the caller.
// The dynamic length preserves overlap-safe memmove and a separate stack record.
const BULK_COPY: &str = "define internal void @copy_bulk(ptr %to, ptr %from, i64 %n) noinline {
  call void @llvm.memmove.p0.p0.i64(ptr %to, ptr %from, i64 %n, i1 false)
  ret void
}
";

fn emit_copy_bytes(out: &mut String, bulk: Option<&Cell<bool>>, to: &str, from: &str, size: usize) {
    if size == 0 || to == from {
        return;
    }
    if let Some(used) = bulk
        && size > 4096
    {
        used.set(true);
        writeln!(
            out,
            "  call void @copy_bulk(ptr {to}, ptr {from}, i64 {size})"
        )
        .unwrap();
    } else {
        writeln!(
            out,
            "  call void @llvm.memmove.p0.p0.i64(ptr {to}, ptr {from}, i64 {size}, i1 false)"
        )
        .unwrap();
    }
}

#[test]
fn stream_bulk_copy_preserves_small_and_ordinary_moves() {
    let used = Cell::new(false);
    let mut out = String::new();
    emit_copy_bytes(&mut out, Some(&used), "%a", "%b", 0);
    emit_copy_bytes(&mut out, Some(&used), "%a", "%a", 8192);
    assert!(out.is_empty());
    emit_copy_bytes(&mut out, Some(&used), "%a", "%b", 1);
    emit_copy_bytes(&mut out, Some(&used), "%a", "%b", 4096);
    emit_copy_bytes(&mut out, None, "%a", "%b", 4097);
    assert!(!used.get());
    assert_eq!(
        out,
        concat!(
            "  call void @llvm.memmove.p0.p0.i64(ptr %a, ptr %b, i64 1, i1 false)\n",
            "  call void @llvm.memmove.p0.p0.i64(ptr %a, ptr %b, i64 4096, i1 false)\n",
            "  call void @llvm.memmove.p0.p0.i64(ptr %a, ptr %b, i64 4097, i1 false)\n",
        )
    );
    out.clear();
    emit_copy_bytes(&mut out, Some(&used), "%a", "%b", 4097);
    assert!(used.get());
    assert_eq!(out, "  call void @copy_bulk(ptr %a, ptr %b, i64 4097)\n");
    assert!(BULK_COPY.contains("@llvm.memmove.p0.p0.i64(ptr %to, ptr %from, i64 %n, i1 false)"));
    assert!(BULK_COPY.contains("noinline"));
}

fn bytes(out: &mut String, name: &str, data: &[u8]) {
    write!(out, "@{name} = constant [{} x i8] c\"", data.len().max(1)).unwrap();
    if data.is_empty() {
        out.push_str("\\00");
    }
    for byte in data {
        write!(out, "\\{byte:02X}").unwrap();
    }
    out.push_str("\", align 8\n");
}

fn reg(r: Reg) -> String {
    format!("%r{r}")
}

#[derive(Clone, Copy, Default)]
enum Slot {
    Register(usize),
    Local(usize),
    #[default]
    Temporary,
    Borrowed(usize),
    Return(usize),
    Argument(usize),
    Inout,
}

#[derive(Default)]
struct FrameStorage {
    total: usize,
    alloca: usize,
    largest: Slot,
    largest_bytes: usize,
}

impl FrameStorage {
    fn charge(&mut self, size: usize, alignment: usize, slot: Slot) {
        let mask = alignment.max(8) - 1;
        let bytes = size
            .max(1)
            .checked_add(mask)
            .map_or(usize::MAX, |n| n & !mask);
        self.total = self.total.saturating_add(bytes);
        match slot {
            Slot::Register(_) | Slot::Local(_) | Slot::Temporary => {
                self.alloca = self.alloca.saturating_add(bytes);
            }
            Slot::Borrowed(_) | Slot::Return(_) | Slot::Argument(_) | Slot::Inout => {}
        }
        if bytes > self.largest_bytes {
            self.largest = slot;
            self.largest_bytes = bytes;
        }
    }

    fn check(
        &self,
        function: usize,
        source_index: u32,
        entry_bridge: bool,
    ) -> Result<usize, NativeError> {
        if self.total == usize::MAX {
            return Err(NativeError::Unsupported("native stack storage budget"));
        }
        if self.total > arrays::STACK_LIMIT {
            let largest = match self.largest {
                Slot::Register(i) => format!("register %r{i}"),
                Slot::Local(i) => format!("local %local{i}"),
                Slot::Temporary => "temporary".into(),
                Slot::Borrowed(i) => format!("borrowed register %r{i}"),
                Slot::Return(i) => format!("forwarded return register %r{i}"),
                Slot::Argument(i) => format!("forwarded local %local{i}"),
                Slot::Inout => "forwarded inout".into(),
            };
            return Err(NativeError::LlvmFrame(Box::new(LlvmFrame {
                function,
                source_index,
                entry_bridge,
                alloca_bytes: self.alloca,
                virtual_bytes: self.total - self.alloca,
                total_bytes: self.total,
                limit_bytes: arrays::STACK_LIMIT,
                largest_bytes: self.largest_bytes,
                largest,
            })));
        }
        Ok(self.alloca)
    }
}

struct Emitter<'a> {
    p: &'a LoweredProgram,
    bulk: Option<&'a Cell<bool>>,
    f: &'a Function,
    id: usize,
    hooks: Option<&'a Hooks>,
    layouts: &'a [layout::ValueLayout],
    tagged: &'a [bool],
    credit_impossible: bool,
    drop_budget: usize,
    slots: slots::Slots,
    storage: storage::Plan,
    bounds: loop_bounds::Plan,
    arrays: arrays::Arrays,
    out: String,
    allocas: String,
    next: usize,
    stack: FrameStorage,
}

impl Emitter<'_> {
    fn repr(&self, r: Reg) -> Repr {
        self.f.types[r as usize].expect("verified register")
    }
    fn size(&self, repr: Repr) -> usize {
        if repr.pointee().is_some() {
            8
        } else {
            repr.size(&self.p.layouts)
        }
    }
    fn alignment(&self, repr: Repr) -> usize {
        repr.value().map_or(8, |r| r.alignment(&self.p.layouts))
    }
    fn fresh(&mut self) -> String {
        self.next += 1;
        format!("%v{}", self.next)
    }
    fn inst(&mut self, rhs: impl std::fmt::Display) -> String {
        let v = self.fresh();
        writeln!(self.out, "  {v} = {rhs}").unwrap();
        v
    }
    fn load(&mut self, ty: &str, address: &str) -> String {
        self.inst(format_args!("load {ty}, ptr {address}, align 1"))
    }
    fn store(&mut self, ty: &str, value: &str, address: &str) {
        writeln!(self.out, "  store {ty} {value}, ptr {address}, align 1").unwrap();
    }
    fn offset(&mut self, base: &str, n: usize) -> String {
        if n == 0 {
            return base.to_owned();
        }
        self.inst(format_args!("getelementptr i8, ptr {base}, i64 {n}"))
    }
    fn copy_bytes(&mut self, to: &str, from: &str, size: usize) {
        emit_copy_bytes(&mut self.out, self.bulk, to, from, size);
    }
    fn zero(&mut self, address: &str, size: usize) {
        if size != 0 {
            writeln!(
                self.out,
                "  call void @llvm.memset.p0.i64(ptr {address}, i8 0, i64 {size}, i1 false)"
            )
            .unwrap();
        }
    }
    // Keep the original charges for forwarded inout storage.
    fn account_slot(&mut self, size: usize, alignment: usize) {
        self.stack.charge(size, alignment, Slot::Inout);
    }
    fn allocate(&mut self, address: &str, size: usize, alignment: usize) {
        self.allocate_slot(address, size, alignment, Slot::Temporary);
    }
    // Even a temporary used on a loop backedge is allocated exactly once.
    fn allocate_slot(&mut self, address: &str, size: usize, alignment: usize, slot: Slot) {
        self.stack.charge(size, alignment, slot);
        let bytes = size.max(1);
        let align = alignment.max(8);
        writeln!(
            self.allocas,
            "  {address} = alloca i8, i64 {bytes}, align {align}"
        )
        .unwrap();
    }
    fn slot(&mut self, size: usize, alignment: usize) -> String {
        let v = self.fresh();
        self.allocate(&v, size, alignment);
        v
    }
    // Only on refusal: LocalAddress uses the register directly for
    // storage.argument. Require every virtual byte in this frame to be
    // such a local, with its matching alloca already in this same frame.
    fn duplicate_arguments(&self) -> bool {
        if self.p.stream || self.stack.alloca > arrays::STACK_LIMIT {
            return false;
        }
        let mut record = false;
        let mut duplicates = FrameStorage::default();
        for (i, &ty) in self.f.locals.iter().enumerate() {
            let Some(value) = self.storage.argument(i) else {
                continue;
            };
            // Shared forwarding already proved a unique direct-call capture
            // and checked the inline fields. No new borrowing or repacking.
            if !self.plain_array(ty) {
                let Some(id) = ty.aggregate_id() else {
                    return false;
                };
                let layout = &self.p.layouts[id as usize];
                if layout.definition.is_none()
                    || layout.fields.is_empty()
                    || layout.wire != WireClass::Address
                    || self.tagged[id as usize]
                    || ty.needs_drop(&self.p.layouts)
                {
                    return false;
                }
                record = true;
            }
            let root = self.slots.root(value);
            if self.repr(value) != ty
                || self.repr(root) != ty
                || self.slots.root(root) != root
                || self.storage.borrows(root)
                || self.storage.return_offset(root).is_some()
                || self.arrays.ordinal(root).is_some()
                || self.arrays.large == Some(root)
            {
                return false;
            }
            duplicates.charge(self.size(ty), self.alignment(ty), Slot::Argument(i));
        }
        // The shared argument map can also contain an array writeback.
        // Never extend the record exception to a frame with one of those.
        if record && (0..self.f.types.len() as Reg).any(|r| self.storage.reloaded(r)) {
            return false;
        }
        duplicates.total == self.stack.total - self.stack.alloca
    }
    fn finish(self, ir: &mut String, entry_bridge: bool) -> Result<usize, NativeError> {
        self.finish_frame(ir, entry_bridge, None)
    }
    fn finish_frame(
        self,
        ir: &mut String,
        entry_bridge: bool,
        frames: Option<&mut Frames>,
    ) -> Result<usize, NativeError> {
        let allocated = self
            .stack
            .check(self.id, self.f.source_index, entry_bridge)
            .map_err(|mut error| {
                if let NativeError::LlvmFrame(frame) = &mut error {
                    let repr = match self.stack.largest {
                        Slot::Register(i) | Slot::Borrowed(i) | Slot::Return(i) => self.f.types[i],
                        Slot::Local(i) | Slot::Argument(i) => Some(self.f.locals[i]),
                        Slot::Temporary | Slot::Inout => None,
                    };
                    if let Some(array) = repr
                        .and_then(Repr::aggregate_id)
                        .and_then(|id| self.p.layouts[id as usize].array.as_ref())
                    {
                        write!(
                            frame.largest,
                            ", {} elements at {}-byte stride",
                            array.count, array.stride
                        )
                        .unwrap();
                    }
                }
                error
            })
            .or_else(|error| {
                if let Some(frames) = frames
                    && matches!(error, NativeError::LlvmFrame(_))
                    && self.duplicate_arguments()
                {
                    frames.first.get_or_insert(error);
                    return Ok(self.stack.alloca);
                }
                Err(error)
            })?;
        ir.push_str(&self.allocas);
        ir.push_str(&self.out);
        ir.push_str("}\n");
        Ok(allocated)
    }
    fn function(
        mut self,
        ir: &mut String,
        first_site: u32,
        analysis: &storage::Analysis<'_>,
        read_borrow: bool,
        frames: Option<&mut Frames>,
    ) -> Result<usize, NativeError> {
        self.slots = slots::Slots::plan(self.f, self.p, self.tagged, self.hooks)?;
        self.arrays = self.array_storage(ir)?;
        self.bounds = loop_bounds::Plan::new(self.f, self.p.target.pointer_width());
        let no_shared_locals = self.arrays.locals.iter().all(Option::is_none);
        let root = |r| self.slots.root(r);
        let private = |r| {
            self.arrays.ordinal(r).is_none() && self.arrays.large != Some(r) && no_shared_locals
        };
        self.storage = storage::Plan::for_function(analysis, self.id, root, private);
        if read_borrow
            && self.f.locals.is_empty()
            && self.f.signature.result_wire.class == WireClass::ScalarPair
        {
            // This leaf can also take an enum array. Lend record tables only.
            self.borrow_forwarded_tables();
        } else if read_borrow && self.f.locals.is_empty() {
            let entry = self
                .f
                .operands(self.f.blocks[0].parameters)
                .expect("verified parameters");
            self.storage.borrow_inputs(self.f, entry, &root, &private);
        }
        // Check the complete call after ordinary forwarding. A borrowed
        // companion blocks redirection only for the call that uses it.
        // Each local belongs to exactly one capture and one direct call.
        if no_shared_locals {
            for (reads, guards) in &self.arrays.read_groups {
                let reads = &self.arrays.read_candidates[reads.clone()];
                if reads
                    .iter()
                    .chain(&self.arrays.read_guards[guards.clone()])
                    .all(|&(slot, root)| {
                        self.storage.argument(slot).is_none()
                            && !self.storage.borrows(root)
                            && self.storage.return_offset(root).is_none()
                            && self.arrays.ordinal(root).is_none()
                            && self.arrays.large != Some(root)
                    })
                {
                    for &(slot, root) in reads {
                        self.arrays.locals[slot] = Some(root);
                    }
                }
            }
        }
        if read_borrow
            && no_shared_locals
            && (!self.arrays.read_candidates.is_empty()
                || (self.credit_impossible && arrays::snapshot_reader(self.p, self.f)))
        {
            self.borrow_forwarded_tables();
        }
        // Only redirect a private local after all read loans are final.
        // The callee still copies its input and commits at the same stores.
        let mut forwarded = Vec::new();
        if no_shared_locals {
            for &(slot, root, result, charged) in &self.arrays.write_candidates {
                if self.arrays.locals[slot].is_none()
                    && self.storage.argument(slot).is_none()
                    && !self.storage.borrows(root)
                    && self.storage.return_offset(root).is_none()
                    && self.arrays.ordinal(root).is_none()
                    && self.arrays.large != Some(root)
                    && !self.storage.reloaded(result)
                {
                    self.arrays.locals[slot] = Some(root);
                    self.arrays.reloaded.push(result);
                    if charged {
                        forwarded.push(slot);
                    }
                }
            }
        }
        self.arrays.nested = self.nested_tables().unwrap_or_default();
        for (i, repr) in self.f.types.iter().enumerate() {
            if let Some(r) = repr {
                let slot = self.slots.root(i as Reg);
                if slot != i as Reg {
                    writeln!(
                        self.allocas,
                        "  %r{i} = getelementptr i8, ptr %r{slot}, i64 0"
                    )
                    .unwrap();
                } else if self.storage.borrows(slot) {
                    self.stack
                        .charge(self.size(*r), self.alignment(*r), Slot::Borrowed(i));
                } else if let Some(offset) = self.storage.return_offset(slot) {
                    self.stack
                        .charge(self.size(*r), self.alignment(*r), Slot::Return(i));
                    writeln!(
                        self.allocas,
                        "  %r{i} = getelementptr i8, ptr %return, i64 {offset}"
                    )
                    .unwrap();
                } else if let Some(ordinal) = self.arrays.ordinal(slot) {
                    if self.arrays.nested.contains_key(&slot) {
                        self.account_slot(self.size(*r), self.alignment(*r));
                    }
                    writeln!(
                        self.allocas,
                        "  %r{i} = getelementptr i8, ptr %inout{ordinal}, i64 0"
                    )
                    .unwrap();
                } else if self.arrays.large == Some(slot) {
                    writeln!(
                        self.allocas,
                        "  %r{i} = getelementptr i8, ptr @entry_array, i64 0"
                    )
                    .unwrap();
                } else {
                    self.allocate_slot(
                        &reg(i as Reg),
                        self.size(*r),
                        self.alignment(*r),
                        Slot::Register(i),
                    );
                }
            }
        }
        // invoke passes the result register as the hidden destination. Only
        // omit its separate return local when no LocalAddress ever uses it.
        let mut unused = Vec::new();
        if !self.p.stream && !self.f.locals.is_empty() {
            for op in &self.f.operations {
                let Op::Call {
                    function: Callee::Direct(id),
                    result,
                    return_slot: Some(slot),
                    ..
                } = *op
                else {
                    continue;
                };
                let i = (slot.get() - 1) as usize;
                let ty = self.f.locals[i];
                let sig = &self.p.functions[id as usize].signature;
                if sig.result_wire.class == WireClass::Address
                    && sig.result == ty
                    && self.repr(result) == ty
                    && let Some(id) = ty.aggregate_id()
                    && let Some(array) = self.p.layouts[id as usize].array
                    && (array.element.scalar_kind().is_some()
                        || array.element.aggregate_id().is_some_and(|row| {
                            let row = &self.p.layouts[row as usize];
                            row.definition.is_some() && !row.fields.is_empty()
                        }))
                    && !ty.needs_drop(&self.p.layouts)
                {
                    unused.resize(self.f.locals.len(), false);
                    unused[i] = true;
                }
            }
            if !unused.is_empty() {
                for op in &self.f.operations {
                    if let Op::LocalAddress { slot, .. } = *op {
                        unused[slot as usize] = false;
                    }
                }
            }
        }
        let mut scratch = rustc_hash::FxHashMap::default();
        for (i, r) in self.f.locals.iter().enumerate() {
            if self.storage.argument(i).is_some() {
                self.stack
                    .charge(self.size(*r), self.alignment(*r), Slot::Argument(i));
            } else if self.arrays.locals[i].is_none() && !unused.get(i).copied().unwrap_or(false) {
                // Only physical locals participate. LocalAddress still
                // copies the current value before every call.
                if self.arrays.call_scratch.get(i) == Some(&true) {
                    let first = *scratch.entry(*r).or_insert(i);
                    if first != i {
                        writeln!(
                            self.allocas,
                            "  %local{i} = getelementptr i8, ptr %local{first}, i64 0"
                        )
                        .unwrap();
                        continue;
                    }
                }
                self.allocate_slot(
                    &format!("%local{i}"),
                    self.size(*r),
                    self.alignment(*r),
                    Slot::Local(i),
                );
            }
        }
        // Keep the original cost even when the physical local disappeared.
        // A shared type is already charged if any call still needs scratch.
        for slot in forwarded {
            let ty = self.f.locals[slot];
            if self.arrays.call_scratch.get(slot) != Some(&true)
                || scratch.insert(ty, slot).is_none()
            {
                self.account_slot(self.size(ty), self.alignment(ty));
            }
        }
        self.parameters(ir)?;
        let mut edge_slots = rustc_hash::FxHashMap::default();
        self.out.push_str("  br label %b0\n");
        for (i, b) in self.f.blocks.iter().enumerate() {
            writeln!(self.out, "b{i}:").unwrap();
            let ops = &self.f.operations[b.operations.clone()];
            if self.p.stream {
                self.stream_block(ops)?;
            } else {
                for op in ops {
                    self.operation(op)?;
                }
            }
            self.terminator(i, &b.end, first_site, &mut edge_slots)?;
        }
        self.finish_frame(ir, false, frames)
    }
    fn operation(&mut self, op: &Op) -> Result<(), NativeError> {
        match *op {
            Op::Point { block, pos } => self.stream_point(block, pos)?,
            Op::Stream {
                site,
                op,
                args,
                result,
            } => self.stream_call(site, op, args, result)?,
            Op::Constant { result, bits } => {
                let k = self
                    .repr(result)
                    .scalar_kind()
                    .ok_or(NativeError::Invalid("constant type"))?;
                if k.bits() != 0 {
                    self.store(
                        &format!("i{}", k.bits()),
                        &constant_bits(&bits).to_string(),
                        &reg(result),
                    );
                }
            }
            Op::Copy { result, source } | Op::FunctionView { result, source } => {
                if self.slots.root(result) != self.slots.root(source) {
                    self.copy(&reg(result), &reg(source), self.repr(result))
                }
            }
            Op::Function { result, function } => {
                self.store("ptr", &format!("@f{function}"), &reg(result))
            }
            Op::Call {
                result,
                function,
                arguments,
                ..
            } => self.call(result, function, arguments)?,
            Op::LocalAddress {
                result,
                slot,
                initial,
            } => {
                let local = if let Some(value) = self.storage.argument(slot as usize) {
                    reg(value)
                } else if let Some(root) = self.arrays.locals[slot as usize] {
                    reg(root)
                } else {
                    let local = format!("%local{slot}");
                    self.copy(&local, &reg(initial), self.repr(initial));
                    local
                };
                self.store("ptr", &local, &reg(result));
            }
            Op::ParameterAddress { result, ordinal } => {
                self.store("ptr", &format!("%inout{ordinal}"), &reg(result))
            }
            Op::Load { result, address } => {
                if self.arrays.nested.contains_key(&self.slots.root(result))
                    || self.arrays.reloaded.contains(&result)
                    || self.storage.reloaded(result)
                {
                    return Ok(());
                }
                let from = self.load("ptr", &reg(address));
                self.copy(&reg(result), &from, self.repr(result));
            }
            Op::Store { address, value } => {
                if self.arrays.ordinal(self.slots.root(value)).is_some() {
                    return Ok(());
                }
                let to = self.load("ptr", &reg(address));
                self.copy(&to, &reg(value), self.repr(value));
            }
            Op::Release { .. } => {}
            Op::Impossible { .. } => self.out.push_str("  call void @llvm.trap()\n"),
            Op::Primitive { .. }
            | Op::CheckedCast { .. }
            | Op::FitsConversion { .. }
            | Op::CanonicalNaN { .. } => self.math(op)?,
            Op::Repeat { .. }
            | Op::Index { .. }
            | Op::IndexAddress { .. }
            | Op::ArraySet { .. }
            | Op::Compose { .. }
            | Op::Variant { .. }
            | Op::ReadTag { .. }
            | Op::Payload { .. }
            | Op::Project { .. } => self.aggregate(op)?,
            Op::TextLiteral { .. }
            | Op::TextEqual { .. }
            | Op::TextLength { .. }
            | Op::TextScalar { .. }
            | Op::TextExtent { .. }
            | Op::SliceExtent { .. }
            | Op::Request { .. }
            | Op::Succeeded { .. }
            | Op::NewBox { .. }
            | Op::NewText { .. }
            | Op::NewSlice { .. }
            | Op::Unbox { .. }
            | Op::Contents { .. }
            | Op::Drop { .. } => self.owned_op(op)?,
        }
        Ok(())
    }
    fn terminator(
        &mut self,
        i: usize,
        end: &End,
        first_site: u32,
        edge_slots: &mut rustc_hash::FxHashMap<Repr, Vec<String>>,
    ) -> Result<(), NativeError> {
        match end {
            End::Unreachable => self
                .out
                .push_str("  call void @llvm.trap()\n  unreachable\n"),
            End::Abort => self
                .out
                .push_str("  call void @anvl_out_of_memory()\n  unreachable\n"),
            End::Return(r) => self.return_value(*r)?,
            End::Panic { site, text } => {
                let payload = self.f.sites[*site as usize]
                    .payload
                    .as_ref()
                    .ok_or(NativeError::Invalid("panic payload"))?;
                let (tag, data) = panic_code(payload);
                let (ptr, len) = if let Some(r) = text {
                    let len = self.offset(&reg(*r), 8);
                    (self.load("ptr", &reg(*r)), self.load("i64", &len))
                } else {
                    ("null".to_owned(), "0".to_owned())
                };
                let id = u64::from(first_site) + u64::from(*site);
                writeln!(self.out,"  call void @anvl_panic(i64 {id}, i64 {tag}, i64 {data}, ptr {ptr}, i64 {len})\n  unreachable").unwrap();
            }
            End::Jump(_) => writeln!(self.out, "  br label %e{i}_0").unwrap(),
            End::Guard { check, .. } if self.bounds.proven(*check) => {
                writeln!(self.out, "  br label %e{i}_0").unwrap();
            }
            End::Branch { .. } | End::Guard { .. } => {
                let c = match end {
                    End::Branch { condition, .. } => {
                        let v = self.load("i8", &reg(*condition));
                        self.inst(format!("icmp ne i8 {v}, 0"))
                    }
                    End::Guard { check, .. } => self.predicate(*check)?,
                    _ => unreachable!(),
                };
                writeln!(self.out, "  br i1 {c}, label %e{i}_0, label %e{i}_1").unwrap();
            }
        }
        for (k, e) in verify::edges(end).enumerate() {
            writeln!(self.out, "e{i}_{k}:").unwrap();
            let args = self
                .f
                .operands(e.arguments)
                .map_err(|_| NativeError::Invalid("edge arguments"))?;
            let target = &self.f.blocks[e.target as usize];
            let params = self
                .f
                .operands(target.parameters)
                .map_err(|_| NativeError::Invalid("block parameters"))?;
            // Snapshot before any destination write. A backedge can permute
            // its block arguments, including aggregates and inout addresses.
            let mut copies = Vec::new();
            for (&src, &dst) in args.iter().zip(params) {
                if self.slots.root(src) != self.slots.root(dst) {
                    let repr = self.repr(src);
                    // Exact representation fixes size, alignment and tag layout.
                    // A slot stays checked out through the entire snapshot pass.
                    let tmp = edge_slots
                        .get_mut(&repr)
                        .and_then(Vec::pop)
                        .unwrap_or_else(|| self.slot(self.size(repr), self.alignment(repr)));
                    self.copy(&tmp, &reg(src), repr);
                    copies.push((dst, tmp, repr));
                }
            }
            for (dst, tmp, repr) in copies {
                self.copy(&reg(dst), &tmp, repr);
                // Only the value reaches the successor. The private address
                // never escapes either copy and is dead even on a backedge.
                if !self.p.stream && repr.aggregate_id().is_some() {
                    edge_slots.entry(repr).or_default().push(tmp);
                }
            }
            writeln!(self.out, "  br label %b{}", e.target).unwrap();
        }
        Ok(())
    }
}

#[cfg(test)]
mod frame_tests {
    use super::*;

    #[test]
    fn llvm_frame_limit_includes_rounding_and_virtual_storage() {
        let mut frame = FrameStorage::default();
        frame.charge(16_777_192, 8, Slot::Register(7));
        frame.charge(0, 1, Slot::Temporary);
        frame.charge(9, 8, Slot::Borrowed(3));
        // Exactly 16 MiB charged, including 16 virtual bytes.
        assert_eq!(frame.check(2, 5, false), Ok(16_777_200));
        frame.charge(1, 1, Slot::Local(0));
        let Err(NativeError::LlvmFrame(detail)) = frame.check(2, 5, false) else {
            panic!("one more aligned slot must fail");
        };
        assert_eq!((detail.function, detail.source_index), (2, 5));
        assert!(!detail.entry_bridge);
        assert_eq!(detail.alloca_bytes, 16_777_208);
        assert_eq!(detail.virtual_bytes, 16);
        assert_eq!(detail.total_bytes, 16_777_224);
        assert_eq!(detail.limit_bytes, 16_777_216);
        assert_eq!(detail.largest, "register %r7");
        assert_eq!(detail.largest_bytes, 16_777_192);
        assert!(detail.to_string().contains("native stack storage budget"));
    }

    #[test]
    fn llvm_frame_distinguishes_entry_scratch_and_fails_closed_on_overflow() {
        let mut frame = FrameStorage::default();
        frame.charge(16_777_217, 16, Slot::Temporary);
        let Err(NativeError::LlvmFrame(detail)) = frame.check(0, 1, true) else {
            panic!("oversized bridge");
        };
        assert!(detail.entry_bridge);
        assert_eq!(detail.alloca_bytes, 16_777_232);
        assert_eq!(detail.virtual_bytes, 0);
        frame.charge(usize::MAX, 8, Slot::Local(0));
        assert_eq!(
            frame.check(0, 1, false),
            Err(NativeError::Unsupported("native stack storage budget"))
        );
    }
}
