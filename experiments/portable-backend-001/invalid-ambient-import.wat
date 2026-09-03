(module
  (import "env" "clock" (func $clock (result i64)))
  (func (export "run") (result i32)
    i32.const 42))
