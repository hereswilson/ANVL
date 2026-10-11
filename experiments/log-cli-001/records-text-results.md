# Records and text: first source-execution slice

Date: 2026-09-06. Owner requested proceeding to records/text after the allocation
optimization. LOG-002 remains in progress; the log analyzer is not implemented.

## Implemented

- Private, unqualified, nongeneric struct construction with supported Copy scalar
  and fixed-array fields. Every field must appear exactly once. Explicit field
  expressions execute in written order; values are stored in declaration order.
  Shorthand fields use checked local binder identities, not a second name resolver.
- Single field projection from a local record, with a checked declaration ordinal.
  Unknown fields, duplicates, missing fields, scalar-field access and mismatched
  initializer types are rejected by the checker.
- Decoded text literals, text-valued results, affine text locals, explicit root
  `take`, and the tested non-consuming equality comparison. Existing lexer
  normalization supplies UTF-8/escape decoding; no second literal decoder exists.
- Function indexing ignores struct declarations, and interface entries use the
  correct declaration kind. Public structs are explicitly rejected pending full
  public-shape export support rather than fingerprinted with missing field metadata.

The implementation reuses existing record construction/projection, text literal,
move and affine-local runtime operations. New checked-fact accessors are additive
Rust APIs; no runtime operation, serialized schema, source rule, allocator contract
or host permission was introduced. No new dependency was needed.

## Authority and reasoning

The existing [grammar](../../spec/grammar/core0.ebnf) supplies record initializers,
field shorthand and text literals. [Rules](../../spec/rules.json) DYN-001 requires
left-to-right, exactly-once field evaluation; OWN-001 makes text affine and permits
Copy records only when all stored components are Copy; TXT-001 requires valid
UTF-8 text; LIT-004 supplies normalized literal values. Decision 0026 V06 separately
defines text prelude effects. Those accepted rules, not another language's syntax
or ownership model, determine this implementation.

Experiments distinguish evaluation order from storage order: two state-changing
calls initializing `second` then `first` must produce 21 when reading
`first * 10 + second`. A failing first initializer must leave its earlier update
visible and never execute the later initializer. Full reference/SSA observations
are compared on W32 and W64, with hand-calculated return/copyback expectations.

This uses existing operations rather than inventing another aggregate runtime.
It intentionally does not relabel affine text as Copy to bypass missing support.
It is an incremental implementation of accepted behavior, not new language design
or an optimality claim requiring another comparative language research round.

## Fail-first findings and validation

The initial three-test run had two real failures: records were treated as unknown
names and text result signatures were unsupported. See `records-text-red.log`.
Subsequent tests found:

1. Repeated calls to the same callee retained its effect summary only at the last
   call site. The inference graph's callee deduplication remains useful, but every
   checked direct call now receives the final effect summary. This shared-layer
   fix applies outside records too. The scoped trace is retained; temporary
   diagnostic printing was removed.
2. Shorthand record fields bypassed affine ownership checks. The ownership walker
   now checks shorthand roots in the same owning context as explicit fields.
   `records-shorthand-red.log` records the genuine pre-fix failure.
3. The source pipeline's public interface entries did not populate record field
   shapes. `records-public-shape-red.log` records the failing boundary control;
   the bounded elaborator now refuses public record exports.

Ten source tests cover positive execution and failure/ownership/scope controls.
The old records/text rejection baselines were converted into actual execution
witnesses. Broad affected-crate suites run on Windows and Ubuntu; semantic
materialization tests and strict lint also run on Windows. Exact final counts,
hashes and logs are in [results](results.json). Intermediate compile/lint errors
and the obsolete-baseline failure are retained, not disguised as TDD discoveries.
No full repository integration gate or application performance qualification is
claimed by this slice.

## Next prerequisites, in order

1. Reconcile nominal shape/identity validation before record parameters, returns,
   arbitrary external record inputs or public exports are exposed by this source
   pipeline. Current SSA nominal-input matching is permissive, and record operation
   verification lacks a complete authoritative layout table. Add adversarial
   wrong-definition, wrong-field-count/type, invalid-ordinal and interface-drift
   controls before widening the boundary. Any required public metadata/schema
   extension must follow the approval process; this slice does not approve one.
2. Extend checked aggregate operations: nested records/projections, record-valued
   function boundaries, whole-record and field mutation. The present implementation
   deliberately rejects nested/affine record fields, record signatures and projected
   writes instead of treating successful parsing as execution support.
3. Connect needed text prelude operations through approved runtime support. Text
   parameters, byte/scalar length functions, cloning/concatenation, fallible allocation
   and byte-to-text validation are not implemented here. Primitive/fixed-array
   parser storage can still avoid unnecessary owned-text allocation.
4. Build an application-sized parsing witness, run full integration, then implement
   LOG-003/004 and qualify the actual bounded streaming workload in LOG-005.

The prior compact-byte allocation results remain historical evidence for that
frozen interpreter benchmark; they do not measure this new record/text workload.
No commit, push, release or LOG-002 completion is included.
