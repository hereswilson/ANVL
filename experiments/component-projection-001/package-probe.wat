(module
  ;; Packaging-only probe, deliberately not the complete approved observation ABI.
  (import "semantic" "anvl_component_core_v1" (func $entry (param i64) (result i64)))
  (func (export "cm32p2||run") (param i32) (result i32)
    local.get 0 i64.extend_i32_u call $entry i32.wrap_i64)
)
