(module
  (type $run-type (func (result i32)))
  (func $run (type $run-type) (result i32)
    i32.const 42)
  (export "run" (func $run)))
