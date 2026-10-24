//! E7 V0 control, transcribed from review/0054/E7.tgz, with descriptor ISA and AOT linking.
use super::*;
use ::object::{
    Architecture, BinaryFormat, Endianness, RelocationEncoding, RelocationFlags, RelocationKind,
    SymbolFlags, SymbolKind, SymbolScope,
    write::{Object, Relocation, StandardSection, Symbol, SymbolSection},
};
use cranelift_codegen::{
    Context,
    control::ControlPlane,
    ir::condcodes::IntCC,
    ir::{
        self, AbiParam, BlockArg, ExtFuncData, ExternalName, InstBuilder, UserExternalName,
        UserFuncName, Value, types,
    },
    isa::CallConv,
};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
fn sig(n: usize, r: usize) -> ir::Signature {
    let mut s = ir::Signature::new(CallConv::SystemV);
    s.params.extend((0..n).map(|_| AbiParam::new(types::I64)));
    s.returns.extend((0..r).map(|_| AbiParam::new(types::I64)));
    s
}
struct F<'a, 'b> {
    b: FunctionBuilder<'a>,
    signatures: &'b [ir::Signature],
}
impl F<'_, '_> {
    fn c(&mut self, n: u64) -> Value {
        self.b.ins().iconst(types::I64, n as i64)
    }
    fn call(&mut self, id: usize, args: &[Value]) -> Vec<Value> {
        let name = self
            .b
            .func
            .declare_imported_user_function(UserExternalName::new(0, id as u32));
        let signature = self.b.import_signature(self.signatures[id].clone());
        let f = self.b.import_function(ExtFuncData {
            name: ExternalName::user(name),
            signature,
            colocated: true,
            patchable: false,
        });
        let call = self.b.ins().call(f, args);
        self.b.inst_results(call).to_vec()
    }
    fn check(&mut self, op: u8, a: Value, b: Value, site: u64) -> Value {
        let (result, flag) = match op {
            0 => self.b.ins().uadd_overflow(a, b),
            1 => self.b.ins().usub_overflow(a, b),
            2 => self.b.ins().umul_overflow(a, b),
            _ => unreachable!(),
        };
        let ok = self.b.create_block();
        let no = self.b.create_block();
        self.b.set_cold_block(no);
        self.b.ins().brif(flag, no, &[], ok, &[]);
        self.b.switch_to_block(no);
        let mut s = ir::Signature::new(CallConv::SystemV);
        s.params.push(AbiParam::new(types::I64));
        let signature = self.b.import_signature(s);
        let name = self
            .b
            .func
            .declare_imported_user_function(UserExternalName::new(1, 0));
        let f = self.b.import_function(ExtFuncData {
            name: ExternalName::user(name),
            signature,
            colocated: false,
            patchable: false,
        });
        let site = self.c(site);
        self.b.ins().call(f, &[site]);
        self.b.ins().trap(ir::TrapCode::unwrap_user(1));
        self.b.switch_to_block(ok);
        result
    }
    fn ret(&mut self, v: &[Value]) {
        self.b.ins().return_(v);
    }
    fn jump(&mut self, b: ir::Block, a: &[Value]) {
        let a = a.iter().copied().map(BlockArg::Value).collect::<Vec<_>>();
        self.b.ins().jump(b, &a);
    }
    fn loop_body(
        &mut self,
        n: Value,
        init: Value,
        site: u64,
        body: impl FnOnce(&mut Self, Value, Value) -> Value,
    ) -> Value {
        let head = self.b.create_block();
        let work = self.b.create_block();
        let end = self.b.create_block();
        let i = self.b.append_block_param(head, types::I64);
        let acc = self.b.append_block_param(head, types::I64);
        let z = self.c(0);
        self.jump(head, &[z, init]);
        self.b.switch_to_block(head);
        let yes = self.b.ins().icmp(IntCC::UnsignedLessThan, i, n);
        self.b.ins().brif(yes, work, &[], end, &[]);
        self.b.switch_to_block(work);
        let acc = body(self, i, acc);
        let one = self.c(1);
        let next = self.check(0, i, one, site);
        self.jump(head, &[next, acc]);
        self.b.switch_to_block(end);
        self.b.block_params(head)[1]
    }
}
pub(super) fn object(kernel: &str) -> Vec<u8> {
    let signatures = match kernel {
        "fib" => vec![sig(2, 1)],
        "loop2" => vec![sig(2, 1), sig(2, 1), sig(2, 1)],
        "optret" => vec![sig(1, 2), sig(2, 1)],
        "pairarg" => vec![sig(3, 1), sig(2, 1)],
        "inout" => vec![sig(3, 1), sig(2, 1)],
        _ => unreachable!(),
    };
    let target = host_target();
    let isa = super::codegen::isa(
        target,
        &Options {
            verifier: true,
            ..Options::default()
        },
    )
    .unwrap();
    let mut obj = Object::new(
        if cfg!(windows) {
            BinaryFormat::Coff
        } else {
            BinaryFormat::Elf
        },
        Architecture::X86_64,
        Endianness::Little,
    );
    let text = obj.section_id(StandardSection::Text);
    let mut symbols = Vec::new();
    for i in 0..signatures.len() {
        symbols.push(obj.add_symbol(Symbol {
            name: if i + 1 == signatures.len() {
                b"v0_entry".to_vec()
            } else {
                format!("v0_f{i}").into_bytes()
            },
            value: 0,
            size: 0,
            kind: SymbolKind::Text,
            scope: if i + 1 == signatures.len() {
                SymbolScope::Linkage
            } else {
                SymbolScope::Compilation
            },
            weak: false,
            section: SymbolSection::Undefined,
            flags: SymbolFlags::None,
        }));
    }
    let panic = obj.add_symbol(Symbol {
        name: b"v0_panic".to_vec(),
        value: 0,
        size: 0,
        kind: SymbolKind::Text,
        scope: SymbolScope::Unknown,
        weak: false,
        section: SymbolSection::Undefined,
        flags: SymbolFlags::None,
    });
    for (id, signature) in signatures.iter().enumerate() {
        let mut ctx = Context::new();
        ctx.func.name = UserFuncName::user(0, id as u32);
        ctx.func.signature = signature.clone();
        let mut front = FunctionBuilderContext::new();
        {
            let b = FunctionBuilder::new(&mut ctx.func, &mut front);
            let mut f = F {
                b,
                signatures: &signatures,
            };
            let entry = f.b.create_block();
            f.b.append_block_params_for_function_params(entry);
            f.b.switch_to_block(entry);
            let a = f.b.block_params(entry).to_vec();
            match (kernel, id) {
                ("fib", _) => {
                    let leaf = f.b.create_block();
                    let rec = f.b.create_block();
                    let yes = f.b.ins().icmp_imm_u(IntCC::UnsignedLessThan, a[0], 2);
                    f.b.ins().brif(yes, leaf, &[], rec, &[]);
                    f.b.switch_to_block(leaf);
                    let v = f.check(0, a[0], a[1], 11);
                    f.ret(&[v]);
                    f.b.switch_to_block(rec);
                    let one = f.c(1);
                    let two = f.c(2);
                    let x = f.check(1, a[0], one, 12);
                    let x = f.call(0, &[x, a[1]])[0];
                    let y = f.check(1, a[0], two, 13);
                    let y = f.call(0, &[y, a[1]])[0];
                    let v = f.check(0, x, y, 14);
                    f.ret(&[v]);
                }
                ("loop2", 0) | ("loop2", 1) => {
                    let v = f.check(if id == 0 { 2 } else { 0 }, a[0], a[1], 21 + id as u64);
                    f.ret(&[v]);
                }
                ("loop2", _) => {
                    let z = f.c(0);
                    let v = f.loop_body(a[0], z, 23, |f, i, acc| {
                        let mask = f.b.ins().band_imm_u(acc, 0xfffff);
                        let k = f.c(31);
                        let t = f.call(0, &[mask, k])[0];
                        let y = f.b.ins().bxor(i, a[1]);
                        f.call(1, &[t, y])[0]
                    });
                    f.ret(&[v]);
                }
                ("optret", 0) => {
                    let some = f.b.create_block();
                    let none = f.b.create_block();
                    let flag = f.b.ins().band_imm_u(a[0], 7);
                    f.b.ins().brif(flag, some, &[], none, &[]);
                    f.b.switch_to_block(none);
                    let z = f.c(0);
                    f.ret(&[z, z]);
                    f.b.switch_to_block(some);
                    let three = f.c(3);
                    let v = f.check(2, a[0], three, 31);
                    let one = f.c(1);
                    f.ret(&[one, v]);
                }
                ("optret", _) => {
                    let z = f.c(0);
                    let v = f.loop_body(a[0], z, 33, |f, i, acc| {
                        let x = f.b.ins().bxor(i, a[1]);
                        let r = f.call(0, &[x]);
                        let some = f.b.create_block();
                        let none = f.b.create_block();
                        let join = f.b.create_block();
                        let v = f.b.append_block_param(join, types::I64);
                        f.b.ins().brif(r[0], some, &[], none, &[]);
                        f.b.switch_to_block(some);
                        f.jump(join, &[r[1]]);
                        f.b.switch_to_block(none);
                        let one = f.c(1);
                        f.jump(join, &[one]);
                        f.b.switch_to_block(join);
                        f.check(0, acc, v, 32)
                    });
                    f.ret(&[v]);
                }
                ("pairarg", 0) => {
                    let m = f.check(2, a[0], a[2], 41);
                    let v = f.check(0, m, a[1], 42);
                    f.ret(&[v]);
                }
                ("pairarg", _) => {
                    let k = f.b.ins().bor_imm_u(a[1], 3);
                    let z = f.c(0);
                    let v = f.loop_body(a[0], z, 44, |f, i, acc| {
                        let lo = f.b.ins().band_imm_u(i, 0xffffffff);
                        let hi = f.b.ins().ushr_imm_u(i, 1);
                        let hi = f.b.ins().band_imm_u(hi, 0xffffffff);
                        let v = f.call(0, &[lo, hi, k])[0];
                        f.check(0, acc, v, 43)
                    });
                    f.ret(&[v]);
                }
                ("inout", 0) => {
                    let m = f.check(2, a[1], a[2], 51);
                    let v = f.check(0, a[0], m, 52);
                    f.ret(&[v]);
                }
                ("inout", _) => {
                    let k = f.b.ins().bor_imm_u(a[1], 3);
                    let z = f.c(0);
                    let v = f.loop_body(a[0], z, 53, |f, i, acc| f.call(0, &[acc, i, k])[0]);
                    f.ret(&[v]);
                }
                _ => unreachable!(),
            }
            f.b.seal_all_blocks();
            f.b.finalize(isa.frontend_config());
        }
        let names = ctx
            .func
            .params
            .user_named_funcs()
            .values()
            .cloned()
            .collect::<Vec<_>>();
        let compiled = ctx.compile(&*isa, &mut ControlPlane::default()).unwrap();
        let offset = obj.add_symbol_data(symbols[id], text, compiled.code_buffer(), 16);
        for r in compiled.buffer.relocs() {
            let cranelift_codegen::FinalizedRelocTarget::ExternalName(ExternalName::User(name)) =
                &r.target
            else {
                panic!("V0 relocation")
            };
            let name = &names[name.as_u32() as usize];
            let symbol = if name.namespace == 0 {
                symbols[name.index as usize]
            } else {
                panic
            };
            let (kind, encoding, size) = match r.kind {
                cranelift_codegen::binemit::Reloc::Abs8 => {
                    (RelocationKind::Absolute, RelocationEncoding::Generic, 64)
                }
                cranelift_codegen::binemit::Reloc::X86CallPCRel4 => (
                    if cfg!(windows) {
                        RelocationKind::Relative
                    } else {
                        RelocationKind::PltRelative
                    },
                    RelocationEncoding::X86Branch,
                    32,
                ),
                other => panic!("V0 relocation: {other:?}"),
            };
            obj.add_relocation(
                text,
                Relocation {
                    offset: offset + u64::from(r.offset),
                    symbol,
                    addend: r.addend,
                    flags: RelocationFlags::Generic {
                        kind,
                        encoding,
                        size,
                    },
                },
            )
            .unwrap();
        }
    }
    obj.write().unwrap()
}
