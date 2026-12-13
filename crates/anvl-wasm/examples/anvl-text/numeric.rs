//! Scalar operations on canonical i64 locals in the W32 text emitter.
use anvl_runtime::{BinaryOperator as B, UnaryOperator as U};
use anvl_type::PrimitiveType as T;
use wasm_encoder::{BlockType, Function, Instruction as W};

const OVERFLOW: i32 = 1;
const DIVIDE_BY_ZERO: i32 = 2;

fn panic_if(f: &mut Function, code: i32) {
    f.instruction(&W::If(BlockType::Empty))
        .instruction(&W::I32Const(code))
        .instruction(&W::GlobalSet(0))
        .instruction(&W::Unreachable)
        .instruction(&W::End);
}

// Wasm div_s traps on MIN / -1 and rem_s returns zero. Both are ANVL overflow.
fn guard_division(f: &mut Function, dividend: u32, divisor: u32) {
    f.instruction(&W::LocalGet(dividend))
        .instruction(&W::I64Const(i64::MIN))
        .instruction(&W::I64Eq)
        .instruction(&W::LocalGet(divisor))
        .instruction(&W::I64Const(-1))
        .instruction(&W::I64Eq)
        .instruction(&W::I32And);
    panic_if(f, OVERFLOW);
}

pub(super) fn unary(f: &mut Function, op: U, ty: &T, operand: u32) -> Result<(), String> {
    match (op, ty) {
        (U::LogicalNot, T::Bool) => {
            f.instruction(&W::LocalGet(operand))
                .instruction(&W::I64Eqz)
                .instruction(&W::I64ExtendI32U);
        }
        (U::Negate, T::I64) => {
            f.instruction(&W::LocalGet(operand))
                .instruction(&W::I64Const(i64::MIN))
                .instruction(&W::I64Eq);
            panic_if(f, OVERFLOW);
            f.instruction(&W::I64Const(0))
                .instruction(&W::LocalGet(operand))
                .instruction(&W::I64Sub);
        }
        _ => return Err(format!("unsupported unary {op:?} on {ty:?}")),
    }
    Ok(())
}

pub(super) fn binary(
    f: &mut Function,
    op: B,
    ty: &T,
    left: u32,
    right: u32,
    scratch: u32,
) -> Result<(), String> {
    let unsupported = || format!("unsupported binary {op:?} on {ty:?}");
    if !matches!(ty, T::I64 | T::U8 | T::Usize | T::Bool | T::Char) {
        return Err(unsupported());
    }
    // All unsigned operands here are zero-extended from at most 32 bits.
    let instruction = match op {
        B::Equal => W::I64Eq,
        B::NotEqual => W::I64Ne,
        _ if *ty == T::Bool => return Err(unsupported()),
        B::Less => W::I64LtS,
        B::LessEqual => W::I64LeS,
        B::Greater => W::I64GtS,
        B::GreaterEqual => W::I64GeS,
        _ if *ty == T::Char => return Err(unsupported()),
        B::Add => W::I64Add,
        B::Subtract => W::I64Sub,
        B::Multiply => W::I64Mul,
        B::Divide | B::Remainder => {
            f.instruction(&W::LocalGet(right)).instruction(&W::I64Eqz);
            panic_if(f, DIVIDE_BY_ZERO);
            if *ty == T::I64 {
                guard_division(f, left, right);
            }
            if op == B::Divide {
                W::I64DivS
            } else {
                W::I64RemS
            }
        }
        _ => return Err(unsupported()),
    };
    f.instruction(&W::LocalGet(left))
        .instruction(&W::LocalGet(right))
        .instruction(&instruction);
    match op {
        B::Divide | B::Remainder => return Ok(()),
        B::Add | B::Subtract | B::Multiply if *ty != T::I64 => {
            // An underflowed subtraction also exceeds this unsigned bound.
            let max = if *ty == T::U8 {
                u8::MAX.into()
            } else {
                u32::MAX.into()
            };
            f.instruction(&W::LocalTee(scratch))
                .instruction(&W::I64Const(max))
                .instruction(&W::I64GtU);
            panic_if(f, OVERFLOW);
        }
        B::Add | B::Subtract => {
            // Adding a negative must decrease the left operand. Subtracting
            // a negative must increase it. A wrap reverses that comparison.
            f.instruction(&W::LocalTee(scratch))
                .instruction(&W::LocalGet(left))
                .instruction(&if op == B::Add { W::I64LtS } else { W::I64GtS })
                .instruction(&W::LocalGet(right))
                .instruction(&W::I64Const(0))
                .instruction(&W::I64LtS)
                .instruction(&W::I32Ne);
            panic_if(f, OVERFLOW);
        }
        B::Multiply => {
            // A nonzero factor must divide the product back to the other
            // factor. Guard the check itself so it cannot trap unclassified.
            f.instruction(&W::LocalSet(scratch))
                .instruction(&W::LocalGet(right))
                .instruction(&W::I64Const(0))
                .instruction(&W::I64Ne)
                .instruction(&W::If(BlockType::Empty));
            guard_division(f, scratch, right);
            f.instruction(&W::LocalGet(scratch))
                .instruction(&W::LocalGet(right))
                .instruction(&W::I64DivS)
                .instruction(&W::LocalGet(left))
                .instruction(&W::I64Ne);
            panic_if(f, OVERFLOW);
            f.instruction(&W::End);
        }
        _ => {
            f.instruction(&W::I64ExtendI32U);
            return Ok(());
        }
    }
    f.instruction(&W::LocalGet(scratch));
    Ok(())
}
