//! One fixed arena per invocation. Text stores its UTF-8 byte length,
//! its scalar count, then one i32 per scalar for constant-time indexing.
use super::{ALLOC, BUMP, FUEL, MEMORY_END, STATUS};
use wasm_encoder::{BlockType::Empty, Function, InstructionSink, MemArg, ValType::I32};

const BYTES: MemArg = MemArg {
    offset: 0,
    align: 2,
    memory_index: 0,
};
const COUNT: MemArg = MemArg { offset: 4, ..BYTES };
const DATA: MemArg = MemArg { offset: 8, ..BYTES };

fn trap_if(c: &mut InstructionSink<'_>, status: i32) {
    c.if_(Empty)
        .i32_const(status)
        .global_set(STATUS)
        .unreachable()
        .end();
}

/// (bytes: i32) -> i32. Check before addition so even a wrapped size
/// cannot pass. Both the initial cursor and the memory end are aligned.
pub(super) fn allocator() -> Function {
    const _: () = assert!(MEMORY_END.is_multiple_of(8) && MEMORY_END < 1 << 30);
    let mut body = Function::new([]);
    let mut c = body.instructions();
    c.local_get(0)
        .i32_const(MEMORY_END as i32)
        .global_get(BUMP)
        .i32_sub()
        .i32_gt_u();
    trap_if(&mut c, 5);
    c.global_get(BUMP)
        .global_get(BUMP)
        .local_get(0)
        .i32_add()
        .i32_const(7)
        .i32_add()
        .i32_const(-8)
        .i32_and()
        .global_set(BUMP)
        .end();
    body
}

/// (scalar: i64) -> text. ANVL chars are validated Unicode scalars.
pub(super) fn from_char() -> Function {
    const OUT: u32 = 1;
    let mut body = Function::new([(1, I32)]);
    let mut c = body.instructions();
    c.i32_const(12).call(ALLOC).local_tee(OUT).i32_const(1);
    for threshold in [0x80, 0x800, 0x10000] {
        c.local_get(0).i64_const(threshold).i64_ge_u().i32_add();
    }
    c.i32_store(BYTES)
        .local_get(OUT)
        .i32_const(1)
        .i32_store(COUNT)
        .local_get(OUT)
        .local_get(0)
        .i32_wrap_i64()
        .i32_store(DATA)
        .local_get(OUT)
        .i64_extend_i32_u()
        .end();
    body
}

fn advance(c: &mut InstructionSink<'_>, local: u32) {
    c.local_get(local).i32_const(4).i32_add().local_set(local);
}

/// (left: text, right: text) -> text. Each copy iteration writes a fresh
/// word in the arena. The allocation bound also bounds total copy work.
pub(super) fn concat() -> Function {
    const LEFT: u32 = 2;
    const RIGHT: u32 = 3;
    const OUT: u32 = 4;
    const SRC: u32 = 5;
    const DST: u32 = 6;
    let mut body = Function::new([(5, I32)]);
    let mut c = body.instructions();
    for (arg, count) in [(0, LEFT), (1, RIGHT)] {
        // Bound each count before summing and scaling the two lengths.
        c.local_get(arg)
            .i32_wrap_i64()
            .i32_load(COUNT)
            .local_tee(count)
            .i32_const((MEMORY_END / 4) as i32)
            .i32_gt_u();
        trap_if(&mut c, 5);
    }
    c.local_get(LEFT)
        .local_get(RIGHT)
        .i32_add()
        .i32_const(2)
        .i32_shl()
        .i32_const(8)
        .i32_add()
        .call(ALLOC)
        .local_tee(OUT)
        .local_set(DST)
        .local_get(OUT)
        .local_get(0)
        .i32_wrap_i64()
        .i32_load(BYTES)
        .local_get(1)
        .i32_wrap_i64()
        .i32_load(BYTES)
        .i32_add()
        .i32_store(BYTES)
        .local_get(OUT)
        .local_get(LEFT)
        .local_get(RIGHT)
        .i32_add()
        .i32_store(COUNT);
    for (arg, count) in [(0, LEFT), (1, RIGHT)] {
        c.local_get(arg)
            .i32_wrap_i64()
            .local_set(SRC)
            .local_get(count)
            .if_(Empty)
            .loop_(Empty)
            .local_get(DST)
            .local_get(SRC)
            .i32_load(DATA)
            .i32_store(DATA);
        advance(&mut c, SRC);
        advance(&mut c, DST);
        c.local_get(count)
            .i32_const(1)
            .i32_sub()
            .local_tee(count)
            .br_if(0)
            .end()
            .end();
    }
    c.local_get(OUT).i64_extend_i32_u().end();
    body
}

/// (text, start: i64, end: i64) -> text, or zero if there is no such range.
/// No text has that address.
pub(super) fn slice() -> Function {
    const N: u32 = 3;
    const OUT: u32 = 4;
    const SRC: u32 = 5;
    const DST: u32 = 6;
    const SIZE: u32 = 7;
    let mut body = Function::new([(5, I32)]);
    let mut c = body.instructions();
    c.local_get(1)
        .local_get(2)
        .i64_gt_u()
        .local_get(2)
        .local_get(0)
        .i32_wrap_i64()
        .i32_load(COUNT)
        .i64_extend_i32_u()
        .i64_gt_u()
        .i32_or()
        .if_(Empty)
        .i64_const(0)
        .return_()
        .end()
        .local_get(2)
        .local_get(1)
        .i64_sub()
        .i32_wrap_i64()
        .local_tee(N)
        .i32_const(2)
        .i32_shl()
        .i32_const(8)
        .i32_add()
        .call(ALLOC)
        .local_tee(OUT)
        .local_tee(DST)
        .local_get(N)
        .i32_store(COUNT)
        .local_get(0)
        .i32_wrap_i64()
        .local_get(1)
        .i32_wrap_i64()
        .i32_const(2)
        .i32_shl()
        .i32_add()
        .local_set(SRC)
        .local_get(N)
        .if_(Empty)
        .loop_(Empty)
        .local_get(DST)
        .local_get(SRC)
        .i32_load(DATA)
        .i32_store(DATA)
        // Count the bytes that this scalar takes in UTF-8.
        .local_get(SIZE)
        .i32_const(1)
        .i32_add();
    for threshold in [0x80, 0x800, 0x10000] {
        c.local_get(SRC)
            .i32_load(DATA)
            .i32_const(threshold)
            .i32_ge_u()
            .i32_add();
    }
    c.local_set(SIZE);
    advance(&mut c, SRC);
    advance(&mut c, DST);
    c.local_get(N)
        .i32_const(1)
        .i32_sub()
        .local_tee(N)
        .br_if(0)
        .end()
        .end()
        .local_get(OUT)
        .local_get(SIZE)
        .i32_store(BYTES)
        .local_get(OUT)
        .i64_extend_i32_u()
        .end();
    body
}

/// (left: text, right: text) -> i32. Unlike concatenation, comparing a
/// long shared prefix consumes no storage. Charge for each scalar examined.
pub(super) fn equal() -> Function {
    const LEFT: u32 = 2;
    const RIGHT: u32 = 3;
    const N: u32 = 4;
    let mut body = Function::new([(3, I32)]);
    let mut c = body.instructions();
    c.local_get(0)
        .local_get(1)
        .i64_eq()
        .if_(Empty)
        .i32_const(1)
        .return_()
        .end()
        .local_get(0)
        .i32_wrap_i64()
        .local_tee(LEFT)
        .i32_load(COUNT)
        .local_tee(N)
        .local_get(1)
        .i32_wrap_i64()
        .local_tee(RIGHT)
        .i32_load(COUNT)
        .i32_ne()
        .if_(Empty)
        .i32_const(0)
        .return_()
        .end()
        .local_get(N)
        .if_(Empty)
        .loop_(Empty)
        .global_get(FUEL)
        .i32_eqz();
    trap_if(&mut c, 4);
    c.global_get(FUEL)
        .i32_const(1)
        .i32_sub()
        .global_set(FUEL)
        .local_get(LEFT)
        .i32_load(DATA)
        .local_get(RIGHT)
        .i32_load(DATA)
        .i32_ne()
        .if_(Empty)
        .i32_const(0)
        .return_()
        .end();
    advance(&mut c, LEFT);
    advance(&mut c, RIGHT);
    c.local_get(N)
        .i32_const(1)
        .i32_sub()
        .local_tee(N)
        .br_if(0)
        .end()
        .end()
        .i32_const(1)
        .end();
    body
}
