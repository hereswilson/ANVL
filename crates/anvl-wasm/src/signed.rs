//! Signed Component arithmetic. Each checked value has a neighbouring i64
//! status local. The fixed memory word at zero is only the call boundary.
use super::*;
use anvl_runtime::UnaryOperator;

pub(super) fn i64_type(ty: &SsaType) -> bool {
    *ty == SsaType::Language(CanonicalType::Primitive(PrimitiveType::I64))
}

pub(super) fn scalar(ty: &SsaType) -> bool {
    i64_type(ty) || *ty == SsaType::Language(CanonicalType::Primitive(PrimitiveType::Bool))
}

pub(super) fn comparison(op: BinaryOperator) -> Result<W<'static>> {
    Ok(match op {
        BinaryOperator::Equal => W::I64Eq,
        BinaryOperator::NotEqual => W::I64Ne,
        BinaryOperator::Less => W::I64LtS,
        BinaryOperator::Greater => W::I64GtS,
        BinaryOperator::LessEqual => W::I64LeS,
        BinaryOperator::GreaterEqual => W::I64GeS,
        _ => return Err("unsupported signed comparison".into()),
    })
}

fn set_status(body: &mut Function, status: u32, word: i64) {
    body.instruction(&W::I64Const(word))
        .instruction(&W::LocalSet(status));
}

fn overflow_if(body: &mut Function, status: u32, word: i64) {
    body.instruction(&W::If(BlockType::Empty));
    set_status(body, status, word);
    body.instruction(&W::End);
}

fn min_over_minus_one(body: &mut Function, left: u32, right: u32) {
    body.instruction(&W::LocalGet(left))
        .instruction(&W::I64Const(i64::MIN))
        .instruction(&W::I64Eq)
        .instruction(&W::LocalGet(right))
        .instruction(&W::I64Const(-1))
        .instruction(&W::I64Eq)
        .instruction(&W::I32And);
}

// The checked predicates follow examples/anvl-text/numeric.rs. Here each
// failure selects the SSA panic edge, never a trap or a host side channel.
pub(super) fn checked(
    body: &mut Function,
    op: &CheckedOperation,
    args: &[u32],
    dest: u32,
    mut site: impl FnMut(PanicPayload) -> i64,
) -> Result<()> {
    use BinaryOperator::{Add, Divide, Multiply, Remainder, Subtract};
    let status = dest + 1;
    set_status(body, status, 0);
    let overflow = site(PanicPayload::Overflow);
    match (op, args) {
        (CheckedOperation::Unary(UnaryOperator::Negate), &[x]) => {
            body.instruction(&W::LocalGet(x))
                .instruction(&W::I64Const(i64::MIN))
                .instruction(&W::I64Eq);
            overflow_if(body, status, overflow);
            body.instruction(&W::I64Const(0))
                .instruction(&W::LocalGet(x))
                .instruction(&W::I64Sub);
        }
        (CheckedOperation::Binary(operator @ (Add | Subtract)), &[x, y]) => {
            let add = *operator == Add;
            // A negative rhs decreases a sum and increases a difference.
            body.instruction(&W::LocalGet(x))
                .instruction(&W::LocalGet(y))
                .instruction(&if add { W::I64Add } else { W::I64Sub })
                .instruction(&W::LocalTee(dest))
                .instruction(&W::LocalGet(x))
                .instruction(&if add { W::I64LtS } else { W::I64GtS })
                .instruction(&W::LocalGet(y))
                .instruction(&W::I64Const(0))
                .instruction(&W::I64LtS)
                .instruction(&W::I32Xor);
            overflow_if(body, status, overflow);
            body.instruction(&W::LocalGet(dest));
        }
        (CheckedOperation::Binary(Multiply), &[x, y]) => {
            body.instruction(&W::LocalGet(x))
                .instruction(&W::LocalGet(y))
                .instruction(&W::I64Mul)
                .instruction(&W::LocalSet(dest));
            // Check the inverse only when that division itself is safe.
            body.instruction(&W::LocalGet(y))
                .instruction(&W::I64Const(0))
                .instruction(&W::I64Ne)
                .instruction(&W::If(BlockType::Empty));
            min_over_minus_one(body, dest, y);
            body.instruction(&W::If(BlockType::Empty));
            set_status(body, status, overflow);
            body.instruction(&W::Else)
                .instruction(&W::LocalGet(dest))
                .instruction(&W::LocalGet(y))
                .instruction(&W::I64DivS)
                .instruction(&W::LocalGet(x))
                .instruction(&W::I64Ne);
            overflow_if(body, status, overflow);
            body.instruction(&W::End)
                .instruction(&W::End)
                .instruction(&W::LocalGet(dest));
        }
        (CheckedOperation::Binary(operator @ (Divide | Remainder)), &[x, y]) => {
            let zero = site(PanicPayload::DivideByZero);
            body.instruction(&W::LocalGet(y))
                .instruction(&W::I64Eqz)
                .instruction(&W::If(BlockType::Result(ValType::I64)));
            set_status(body, status, zero);
            body.instruction(&W::I64Const(0)).instruction(&W::Else);
            min_over_minus_one(body, x, y);
            body.instruction(&W::If(BlockType::Result(ValType::I64)));
            set_status(body, status, overflow);
            body.instruction(&W::I64Const(0))
                .instruction(&W::Else)
                .instruction(&W::LocalGet(x))
                .instruction(&W::LocalGet(y))
                .instruction(&if *operator == Divide {
                    W::I64DivS
                } else {
                    W::I64RemS
                })
                .instruction(&W::End)
                .instruction(&W::End);
        }
        _ => return Err("unsupported signed checked operator".into()),
    }
    Ok(())
}

pub(super) fn exit(body: &mut Function, local: u32, panic: bool) {
    let value = W::LocalGet(local);
    let zero = W::I64Const(0);
    body.instruction(&W::I32Const(0))
        .instruction(if panic { &value } else { &zero })
        .instruction(&W::I64Store(component_core::MEMARG))
        .instruction(if panic { &zero } else { &value })
        .instruction(&W::Return);
}
