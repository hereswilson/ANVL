//! Experimental direct LLVM export for freestanding, effect-free scalar routines.
//! The only external symbol is a C entry point. The compiler never invokes a
//! linker or loads the result. No user-provided string is interpolated into IR.
use super::*;
use anvl_runtime::{BinaryOperator as B, TargetPointerWidth as Width, UnaryOperator as U};
use std::fmt::Write;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Platform(&'static str, Width);

impl Platform {
    pub(super) const fn triple(self) -> &'static str {
        self.0
    }
    pub(super) const fn width(self) -> Width {
        self.1
    }
}

pub fn target(triple: &str) -> Result<Target, Error> {
    const TARGETS: &[Platform] = &[
        Platform("x86_64-unknown-linux-gnu", Width::W64),
        Platform("aarch64-unknown-linux-gnu", Width::W64),
        Platform("x86_64-pc-windows-msvc", Width::W64),
        Platform("aarch64-pc-windows-msvc", Width::W64),
        Platform("x86_64-apple-darwin", Width::W64),
        Platform("aarch64-apple-darwin", Width::W64),
        Platform("riscv64-unknown-linux-gnu", Width::W64),
        Platform("thumbv7m-none-eabi", Width::W32),
        Platform("riscv32-unknown-elf", Width::W32),
        Platform("aarch64-linux-android24", Width::W64),
        Platform("arm64-apple-ios15.0", Width::W64),
        Platform("x86_64-unknown-freebsd", Width::W64),
        Platform("x86_64-unknown-linux-musl", Width::W64),
    ];
    TARGETS
        .iter()
        .copied()
        .find(|t| t.triple() == triple)
        .map(Target::Freestanding)
        .ok_or(Error::Unsupported("LLVM target triple"))
}

fn bits(ty: Ty) -> Result<u8, Error> {
    match ty.scalar_kind() {
        Some(ScalarType::Bool) => Ok(1),
        Some(ScalarType::Unsigned(n @ (8 | 16 | 32)) | ScalarType::Signed(n @ (8 | 16 | 32))) => {
            Ok(n)
        }
        _ => Err(Error::Unsupported(
            "freestanding requires bool or fixed 8/16/32-bit integers",
        )),
    }
}

// No recursion or loops. A linear-time work list avoids using the compiler's
// own call stack to check deep or adversarial programs.
fn acyclic(edges: &[Vec<usize>]) -> bool {
    let mut incoming = vec![0usize; edges.len()];
    for &to in edges.iter().flatten() {
        incoming[to] += 1;
    }
    let mut ready: Vec<_> = (0..edges.len()).filter(|&i| incoming[i] == 0).collect();
    let mut visited = 0;
    while let Some(i) = ready.pop() {
        visited += 1;
        for &to in &edges[i] {
            incoming[to] -= 1;
            if incoming[to] == 0 {
                ready.push(to);
            }
        }
    }
    visited == edges.len()
}

pub(super) fn check_profile(p: &LoweredProgram) -> Result<(), Error> {
    let mut calls = vec![Vec::new(); p.functions.len()];
    for (id, f) in p.functions.iter().enumerate() {
        if f.effects != 0 {
            return Err(Error::Unsupported(
                "freestanding requires no effects (alloc, io or panic)",
            ));
        }
        if !f.locals.is_empty()
            || f.signature
                .parameters
                .iter()
                .any(|(_, mode, _)| *mode == ParameterMode::Inout)
        {
            return Err(Error::Unsupported("freestanding mutable storage"));
        }
        // No pointer/address, usize, aggregate or runtime-dependent layout may
        // pass through the shared verifier's 32-bit target path.
        bits(f.signature.result)?;
        for ty in f.types.iter().flatten() {
            bits(*ty)?;
        }
        let mut edges = vec![Vec::new(); f.blocks.len()];
        for (i, b) in f.blocks.iter().enumerate() {
            if !matches!(b.end, End::Branch { .. } | End::Jump(_) | End::Return(_)) {
                return Err(Error::Unsupported("freestanding control flow"));
            }
            edges[i].extend(verify::edges(&b.end).map(|e| e.target as usize));
        }
        if !acyclic(&edges) {
            return Err(Error::Unsupported("freestanding loop"));
        }
        for op in &f.operations {
            match op {
                Op::Call {
                    function: Callee::Direct(to),
                    return_slot: None,
                    ..
                } => calls[id].push(*to as usize),
                Op::Constant { .. } | Op::Copy { .. } | Op::Primitive { .. } => {}
                _ => return Err(Error::Unsupported("freestanding operation")),
            }
        }
    }
    if !acyclic(&calls) {
        return Err(Error::Unsupported("freestanding recursion"));
    }
    Ok(())
}

fn reg_type(f: &Function, r: Reg) -> Result<Ty, Error> {
    f.types[r as usize].ok_or(Error::Invalid("LLVM register"))
}
fn typed(f: &Function, r: Reg) -> Result<String, Error> {
    Ok(format!("i{} %r{r}", bits(reg_type(f, r)?)?))
}

fn binary(op: B, signed: bool) -> Result<&'static str, Error> {
    Ok(match op {
        B::Equal => "icmp eq",
        B::NotEqual => "icmp ne",
        B::Less => {
            if signed {
                "icmp slt"
            } else {
                "icmp ult"
            }
        }
        B::LessEqual => {
            if signed {
                "icmp sle"
            } else {
                "icmp ule"
            }
        }
        B::Greater => {
            if signed {
                "icmp sgt"
            } else {
                "icmp ugt"
            }
        }
        B::GreaterEqual => {
            if signed {
                "icmp sge"
            } else {
                "icmp uge"
            }
        }
        B::BitAnd => "and",
        B::BitOr => "or",
        B::BitXor => "xor",
        _ => return Err(Error::Unsupported("freestanding arithmetic")),
    })
}

fn instruction(out: &mut String, f: &Function, op: &Op) -> Result<(), Error> {
    let width = |r| bits(reg_type(f, r)?);
    match op {
        Op::Constant {
            result,
            bits: words,
        } => {
            writeln!(
                out,
                "  %r{result} = or i{} 0, {}",
                width(*result)?,
                constant_bits(words)
            )
            .unwrap();
        }
        Op::Copy { result, source } => {
            writeln!(out, "  %r{result} = or {}, 0", typed(f, *source)?).unwrap();
        }
        Op::Primitive {
            result,
            primitive,
            arguments,
            guards,
        } if guards.is_empty() => {
            let a = arguments[0];
            let lhs = typed(f, a)?;
            match primitive {
                Primitive::Unary(U::LogicalNot | U::BitwiseNot) => {
                    writeln!(out, "  %r{result} = xor {lhs}, -1").unwrap();
                }
                Primitive::Next => {
                    writeln!(out, "  %r{result} = add {lhs}, 1").unwrap();
                }
                Primitive::Binary(b) => {
                    let signed = reg_type(f, a)?
                        .scalar_kind()
                        .is_some_and(ScalarType::signed);
                    writeln!(
                        out,
                        "  %r{result} = {} {lhs}, %r{}",
                        binary(*b, signed)?,
                        arguments[1]
                    )
                    .unwrap();
                }
                _ => return Err(Error::Unsupported("freestanding primitive")),
            }
        }
        Op::Call {
            result,
            function: Callee::Direct(to),
            arguments,
            ..
        } => {
            let args = f
                .call_arguments(*arguments)?
                .iter()
                .map(|a| typed(f, a.value))
                .collect::<Result<Vec<_>, _>>()?;
            writeln!(
                out,
                "  %r{result} = call i{} @f{to}({})",
                width(*result)?,
                args.join(", ")
            )
            .unwrap();
        }
        _ => return Err(Error::Unsupported("freestanding operation")),
    }
    Ok(())
}

fn function(out: &mut String, id: usize, f: &Function) -> Result<(), Error> {
    let args = f
        .operands(f.blocks[0].parameters)?
        .iter()
        .map(|&r| typed(f, r))
        .collect::<Result<Vec<_>, _>>()?;
    // The entire call graph is internal and effect-free. Without nounwind,
    // Thumb at -O0 pulls in __aeabi_unwind_cpp_pr0 despite having no unwinder.
    writeln!(
        out,
        "define internal i{} @f{id}({}) nounwind {{",
        bits(f.signature.result)?,
        args.join(", ")
    )
    .unwrap();
    // Split edges so two branches to the same block can supply distinct phi values.
    let mut incoming = vec![Vec::new(); f.blocks.len()];
    for (i, b) in f.blocks.iter().enumerate() {
        for (k, e) in verify::edges(&b.end).enumerate() {
            incoming[e.target as usize].push((i, k, f.operands(e.arguments)?));
        }
    }
    for (i, b) in f.blocks.iter().enumerate() {
        writeln!(out, "b{i}:").unwrap();
        if i != 0 {
            for (j, &r) in f.operands(b.parameters)?.iter().enumerate() {
                let values = incoming[i]
                    .iter()
                    .map(|(from, k, args)| format!("[ %r{}, %e{from}_{k} ]", args[j]))
                    .collect::<Vec<_>>();
                if values.is_empty() {
                    return Err(Error::Invalid("LLVM block without predecessor"));
                }
                writeln!(
                    out,
                    "  %r{r} = phi i{} {}",
                    bits(reg_type(f, r)?)?,
                    values.join(", ")
                )
                .unwrap();
            }
        }
        for op in &f.operations[b.operations.clone()] {
            instruction(out, f, op)?;
        }
        match b.end {
            End::Return(r) => writeln!(out, "  ret {}", typed(f, r)?).unwrap(),
            End::Jump(_) => writeln!(out, "  br label %e{i}_0").unwrap(),
            End::Branch { condition, .. } => {
                writeln!(out, "  br i1 %r{condition}, label %e{i}_0, label %e{i}_1").unwrap()
            }
            _ => return Err(Error::Unsupported("freestanding terminator")),
        }
        for (k, e) in verify::edges(&b.end).enumerate() {
            writeln!(out, "e{i}_{k}:\n  br label %b{}", e.target).unwrap();
        }
    }
    out.push_str("}\n");
    Ok(())
}

/// Emit a self-contained IR module. C callers pass and receive one uint32_t
/// per value, using low bits for narrow values and two's complement for signed
/// values. Internal calls retain the exact scalar width.
pub fn emit(verified: &VerifiedLoweredProgram) -> Result<String, Error> {
    let p = &verified.program;
    let Target::Freestanding(platform) = p.target else {
        return Err(Error::Unsupported("expected a freestanding LLVM target"));
    };
    let mut out = format!("target triple = \"{}\"\n", platform.triple());
    for (i, f) in p.functions.iter().enumerate() {
        function(&mut out, i, f)?;
    }
    let sig = &p.functions[p.entry as usize].signature;
    // The RV64 C ABI sign-extends even unsigned 32-bit arguments and results.
    let ext = if platform.triple() == "riscv64-unknown-linux-gnu" {
        "signext "
    } else {
        ""
    };
    let params = (0..sig.parameters.len())
        .map(|i| format!("i32 {ext}%a{i}"))
        .collect::<Vec<_>>();
    writeln!(
        out,
        "define {ext}i32 @anvl_entry({}) nounwind {{",
        params.join(", ")
    )
    .unwrap();
    let mut args = Vec::new();
    for (i, (ty, _, _)) in sig.parameters.iter().enumerate() {
        let n = bits(*ty)?;
        if n < 32 {
            writeln!(out, "  %v{i} = trunc i32 %a{i} to i{n}").unwrap();
            args.push(format!("i{n} %v{i}"));
        } else {
            args.push(format!("i32 %a{i}"));
        }
    }
    let n = bits(sig.result)?;
    writeln!(
        out,
        "  %value = call i{n} @f{}({})",
        p.entry,
        args.join(", ")
    )
    .unwrap();
    if n < 32 {
        writeln!(
            out,
            "  %result = zext i{n} %value to i32\n  ret i32 %result"
        )
        .unwrap();
    } else {
        out.push_str("  ret i32 %value\n");
    }
    out.push_str("}\n");
    Ok(out)
}
