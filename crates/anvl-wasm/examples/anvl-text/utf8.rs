use wasm_encoder::{BlockType::Empty, Function, InstructionSink, MemArg, ValType};

const BYTE: MemArg = MemArg {
    offset: 0,
    align: 0,
    memory_index: 0,
};

fn reject_if(code: &mut InstructionSink<'_>) {
    code.if_(Empty)
        .i32_const(3)
        .global_set(0)
        .unreachable()
        .end();
}

/// The caller bounds LEN to the first page. Store each decoded scalar in
/// the next four pages so repeated scalar_at reads take constant time.
pub(super) fn decoder() -> Function {
    const LEN: u32 = 0;
    const POS: u32 = 1;
    const COUNT: u32 = 2;
    const BYTE_VALUE: u32 = 3;
    const SCALAR: u32 = 4;
    const TRAILING: u32 = 5;
    const MINIMUM: u32 = 6;

    let mut body = Function::new([(6, ValType::I32)]);
    let mut code = body.instructions();
    let c = &mut code;
    c.block(Empty).loop_(Empty);
    c.local_get(POS).local_get(LEN).i32_ge_u().br_if(1);
    c.local_get(POS)
        .i32_load8_u(BYTE)
        .local_tee(BYTE_VALUE)
        .local_set(SCALAR);
    c.local_get(POS).i32_const(1).i32_add().local_set(POS);
    c.local_get(BYTE_VALUE)
        .i32_const(0x80)
        .i32_ge_u()
        .if_(Empty);
    // Unsigned subtraction also rejects leading continuation bytes.
    reject_if(
        c.local_get(BYTE_VALUE)
            .i32_const(0xc2)
            .i32_sub()
            .i32_const(0xf4 - 0xc2)
            .i32_gt_u(),
    );
    for (prefix, mask, trailing, minimum) in [
        (0xc2, 0x1f, 1, 0x80),
        (0xe0, 0x0f, 2, 0x800),
        (0xf0, 0x07, 3, 0x10000),
    ] {
        // The highest matching prefix determines the encoding width.
        c.local_get(BYTE_VALUE)
            .i32_const(prefix)
            .i32_ge_u()
            .if_(Empty);
        c.local_get(BYTE_VALUE)
            .i32_const(mask)
            .i32_and()
            .local_set(SCALAR);
        c.i32_const(trailing).local_set(TRAILING);
        c.i32_const(minimum).local_set(MINIMUM).end();
    }
    reject_if(
        c.local_get(LEN)
            .local_get(POS)
            .i32_sub()
            .local_get(TRAILING)
            .i32_lt_u(),
    );
    c.loop_(Empty);
    c.local_get(POS)
        .i32_load8_u(BYTE)
        .i32_const(0x80)
        .i32_sub()
        .local_tee(BYTE_VALUE);
    reject_if(c.i32_const(0x3f).i32_gt_u());
    c.local_get(SCALAR)
        .i32_const(6)
        .i32_shl()
        .local_get(BYTE_VALUE)
        .i32_or()
        .local_set(SCALAR);
    c.local_get(POS).i32_const(1).i32_add().local_set(POS);
    c.local_get(TRAILING)
        .i32_const(1)
        .i32_sub()
        .local_tee(TRAILING)
        .br_if(0)
        .end();

    reject_if(c.local_get(SCALAR).local_get(MINIMUM).i32_lt_u());
    reject_if(
        c.local_get(SCALAR)
            .i32_const(0xd800)
            .i32_sub()
            .i32_const(0x800)
            .i32_lt_u(),
    );
    reject_if(c.local_get(SCALAR).i32_const(0x10ffff).i32_gt_u());
    c.end();

    c.local_get(COUNT)
        .i32_const(2)
        .i32_shl()
        .local_get(SCALAR)
        .i32_store(MemArg {
            offset: u64::from(super::INPUT + 8),
            align: 2,
            memory_index: 0,
        });
    c.local_get(COUNT).i32_const(1).i32_add().local_set(COUNT);
    c.br(0).end().end().local_get(COUNT).end();
    body
}
