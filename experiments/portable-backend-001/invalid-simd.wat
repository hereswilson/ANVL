(module
  (func (export "run") (result i32)
    v128.const i32x4 42 42 42 42
    i32x4.extract_lane 0))
