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
#[cfg(test)]
mod stream_inout_tests;
pub(super) mod streaming;
use crate::shared::stream_meter::{Hook, Hooks};
pub use streaming::{StreamObject, compile_stream_llvm};

pub fn compile_llvm<'a>(
    program: &'a VerifiedLoweredProgram,
    options: &Options,
) -> Result<Artifact<'a>, NativeError> {
    compile_using(program, |target, ir| {
        process::llvm_object(target, &ir, options.optimization)
    })
}

pub(super) fn compile_using<'a>(
    program: &'a VerifiedLoweredProgram,
    build: impl FnOnce(Target, String) -> Result<Vec<u8>, NativeError>,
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
    let ir = module(p, &contract, &site_starts, None)?;
    let llvm = started.elapsed();
    let started = Instant::now();
    let object = build(p.target, ir)?;
    Ok(Artifact {
        program,
        object,
        contract,
        minimal: None,
        site_starts,
        times: CompileTimes {
            llvm,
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
    if p.stream != hooks.is_some() {
        return Err(NativeError::Unsupported("private stream route"));
    }
    let layouts = layout::collect(p)?;
    let tagged = aggregate::tagged_layouts(p);
    let analysis = storage::Analysis::new(p);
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
            drop_budget: Limits::default().blocks,
            slots: slots::Slots::default(),
            storage: storage::Plan::default(),
            bounds: loop_bounds::Plan::default(),
            arrays: arrays::Arrays::default(),
            out: String::new(),
            allocas: String::new(),
            next: 0,
            stack: 0,
        };
        if id == 0 {
            emitter().copy_functions(&mut ir);
        }
        emitter().function(&mut ir, site_starts[id], &analysis)?;
        if id == p.entry as usize {
            emitter().entry(&mut ir)?;
        }
    }
    if bulk.get() {
        ir.push_str(BULK_COPY);
    }
    Ok(ir)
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

struct Emitter<'a> {
    p: &'a LoweredProgram,
    bulk: Option<&'a Cell<bool>>,
    f: &'a Function,
    id: usize,
    hooks: Option<&'a Hooks>,
    layouts: &'a [layout::ValueLayout],
    tagged: &'a [bool],
    drop_budget: usize,
    slots: slots::Slots,
    storage: storage::Plan,
    bounds: loop_bounds::Plan,
    arrays: arrays::Arrays,
    out: String,
    allocas: String,
    next: usize,
    stack: usize,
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
    // Retain the original admission bound even when storage is forwarded.
    fn account_slot(&mut self, size: usize, alignment: usize) {
        let bytes = size.max(1);
        let align = alignment.max(8);
        self.stack = self
            .stack
            .saturating_add(bytes.saturating_add(align - 1) & !(align - 1));
    }
    // Even a temporary used on a loop backedge is allocated exactly once.
    fn allocate(&mut self, address: &str, size: usize, alignment: usize) {
        self.account_slot(size, alignment);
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
    fn finish(self, ir: &mut String) -> Result<(), NativeError> {
        if self.stack > arrays::STACK_LIMIT {
            return Err(NativeError::Unsupported("native stack storage budget"));
        }
        ir.push_str(&self.allocas);
        ir.push_str(&self.out);
        ir.push_str("}\n");
        Ok(())
    }
    fn function(
        mut self,
        ir: &mut String,
        first_site: u32,
        analysis: &storage::Analysis<'_>,
    ) -> Result<(), NativeError> {
        self.slots = slots::Slots::plan(self.f, self.p, self.tagged, self.hooks)?;
        self.arrays = self.array_storage(ir)?;
        self.bounds = loop_bounds::Plan::new(self.f, self.p.target.pointer_width());
        let no_shared_locals = self.arrays.locals.iter().all(Option::is_none);
        self.storage = storage::Plan::for_function(
            analysis,
            self.id,
            |r| self.slots.root(r),
            |r| {
                self.arrays.ordinal(r).is_none() && self.arrays.large != Some(r) && no_shared_locals
            },
        );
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
                    self.account_slot(self.size(*r), self.alignment(*r));
                } else if let Some(offset) = self.storage.return_offset(slot) {
                    self.account_slot(self.size(*r), self.alignment(*r));
                    writeln!(
                        self.allocas,
                        "  %r{i} = getelementptr i8, ptr %return, i64 {offset}"
                    )
                    .unwrap();
                } else if let Some(ordinal) = self.arrays.ordinal(slot) {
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
                    self.allocate(&reg(i as Reg), self.size(*r), self.alignment(*r));
                }
            }
        }
        for (i, r) in self.f.locals.iter().enumerate() {
            if self.storage.argument(i).is_some() {
                self.account_slot(self.size(*r), self.alignment(*r));
            } else if self.arrays.locals[i].is_none() {
                self.allocate(&format!("%local{i}"), self.size(*r), self.alignment(*r));
            }
        }
        self.parameters(ir)?;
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
            self.terminator(i, &b.end, first_site)?;
        }
        self.finish(ir)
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
                if self.arrays.reloaded.contains(&result) || self.storage.reloaded(result) {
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
    fn terminator(&mut self, i: usize, end: &End, first_site: u32) -> Result<(), NativeError> {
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
                    let tmp = self.slot(self.size(repr), self.alignment(repr));
                    self.copy(&tmp, &reg(src), repr);
                    copies.push((dst, tmp, repr));
                }
            }
            for (dst, tmp, repr) in copies {
                self.copy(&reg(dst), &tmp, repr);
            }
            writeln!(self.out, "  br label %b{}", e.target).unwrap();
        }
        Ok(())
    }
}
