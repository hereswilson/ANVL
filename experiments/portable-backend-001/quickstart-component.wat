(component
  (type $run-type (func (result u8)))
  (core module $semantic
    (type $run-type (func (result i32)))
    (func $run (type $run-type) (result i32)
      i32.const 42)
    (export "run" (func $run)))
  (core instance $semantic-instance (instantiate $semantic))
  (func $run (type $run-type)
    (canon lift (core func $semantic-instance "run")))
  (export "run" (func $run)))
