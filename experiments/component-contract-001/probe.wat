(module
  ;; Disposable wire fixture, NOT ANVL compiler output.
  (memory (export "cm32p2_memory") 1 1)
  (func (export "cm32p2|anvl:component-contract-probe/observations@0.1|probe")
        (param $mode i32) (result i32)
    local.get $mode i32.const 5 i32.eq
    if unreachable end
    local.get $mode i32.const 3 i32.eq
    if i32.const 65536 return end
    ;; result discriminator at 0; aligned panic payload at 8, size 72;
    ;; updated scalar at 80. No strings, lists, handles or allocator calls.
    i32.const 0 i32.const 1 i32.store8
    i32.const 8 i64.const 1 i64.store
    i32.const 16 i64.const 2 i64.store
    i32.const 24 i64.const 3 i64.store
    i32.const 32 i64.const 4 i64.store
    i32.const 40 i64.const 5 i64.store
    i32.const 48 i64.const 6 i64.store
    i32.const 56 i64.const 7 i64.store
    i32.const 64 i64.const 8 i64.store
    i32.const 72 i32.const 7 i32.store
    i32.const 76 i32.const 0 i32.store8
    i32.const 80 i32.const 43 local.get $mode i32.add i32.store8
    local.get $mode i32.eqz
    if
      i32.const 0 i32.const 0 i32.store8
      i32.const 8 i32.const 42 i32.store8
    end
    local.get $mode i32.const 2 i32.eq
    if
      i32.const 72 i32.const 8 i32.store
      i32.const 76 i32.const 1 i32.store8
    end
    local.get $mode i32.const 4 i32.eq
    if i32.const 76 i32.const 2 i32.store8 end
    i32.const 0)
  (func (export "cm32p2|anvl:component-contract-probe/observations@0.1|probe_post") (param i32))
  (func (export "cm32p2_realloc") (param i32 i32 i32 i32) (result i32) unreachable)
  (func (export "cm32p2_initialize"))
)
