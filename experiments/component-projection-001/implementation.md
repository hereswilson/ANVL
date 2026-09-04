# Bounded implementation notes (M2-004, in progress)

## Checked source

Decision 0041 widens elaboration of existing checked syntax, not source semantics.
Reuse the checked binder identity for root assignments; do not resolve names again.
Read parameters have no runtime copyback place. Whole-call source access checks
remain authoritative, including read/inout and inout/inout alias rejection.
The existing primary, SSA and independent models already define normal and panic
copyback; their execution rules are not changed to accommodate this implementation.

The independent test bridge now projects the actual checked graph, including each
definition's parameters, calls and ordinal map. It shares the older campaign's
input projection. The original 296-case output must remain byte-identical.

Swift's [official inout description](https://github.com/swiftlang/swift-book/blob/main/TSPL.docc/ReferenceManual/Declarations.md#in-out-parameters)
provides adjacent copy-in/copy-out and exclusivity context. It is not the authority
for ANVL's panic behavior; Decisions 0025/0041 and the existing ANVL models are.

## Compiler-private Core call convention

The separately versioned Component path uses the **same function emitter**
as the old restricted path. Compiler-private implementation (not a public ABI):

- Scalar arguments and one packed outcome use i64; complete panic identities are
  indexed in the emitter's exact sidecar, never replaced with just a payload code.
- Ordered inout values use disjoint, statically assigned per-function return slots
  in one fixed 64 KiB memory. The caller immediately copies them to its SSA locals
  on both success and ANVL-panic edges. There is no memory growth or allocator.
- Reject recursive call graphs, loops and unsupported operations. This avoids
  reusing a live function's slots. Repeated sequential calls remain supported;
  the eventual host must forbid reentry. These restrictions are implementation
  limits of this bounded delivery slice, not language restrictions.
- Only verified access tokens are erased. Erasure does not grant alias permission,
  allow affine copying or bypass the source/SSA verifiers.

Alternatives considered: Core multi-value is simpler but outside the pinned Core
1.0 feature baseline; a dynamic output-pointer stack adds allocation/overflow
machinery not needed for the approved non-reentrant bounded calls. Fixed slots
cost static memory proportional to the total inout parameters and reject cycles.
Keep that tradeoff visible and revisit only with measured needs, not a speed claim.
The typed Canonical ABI adapter remains separate and consumes the second allowed
page only if needed. Its closure still must meet the two-page aggregate ceiling.

Core validation alone is not Component admission. Nested closure accounting,
artifact admission and concrete runtime containment remain separate requirements.

The real SSA HostCall extension is now implemented for exactly the approved echo
interface. A native, independently granted Core test host preserves ordered
request/response traces. See [host choices and validation](host-research.md).
This closes a prerequisite; it does not complete Component artifact admission.

## Typed packaging and Canonical ABI

The [preregistered packaging comparison](packaging-protocol.json) preferred the
upstream packaging command if it preserved the exact semantic module. Two bounded
`component new --adapt semantic=...` trials rejected the real module's locally
defined memory. A supplemental `component link` trial rejected its non-dynamic-
linking memory export. Neither produced a candidate to execute. The matching
[pinned adapter reducer](https://github.com/bytecodealliance/wasm-tools/blob/v1.258.0/crates/wit-component/src/gc.rs)
and [CLI implementation](https://github.com/bytecodealliance/wasm-tools/blob/v1.258.0/src/bin/wasm-tools/component.rs)
confirm these are different input conventions, not proof those tools are generally
inferior. Candidate B uses the existing encoder's ordinary module composition
API. Exact semantic bytes are preserved; no second language lowering is added.

The [pinned Canonical ABI](https://github.com/WebAssembly/component-model/blob/7c676115e93cd7d54c1732d95c54c6a3de7c5ae0/design/mvp/CanonicalABI.md)
was re-fetched and matched SHA-256
`ac16804c881cf7a29d23d37ff1dc599e2a2a254caab254c89d0f54f3c57fe2a2`.
It specifies 16 flat synchronous parameters and one flat result; larger records
use memory. Scalar u8/bool argument records have alignment one. The adapter
reserves result scratch at 65024 and indirect arguments at 65280 in the semantic
module's fixed page, rejects overlapping semantic slots, and supports at most
128 parameters. Its fixed reallocator rejects nonzero old allocations, alignment
other than one and excessive size; this is not a general allocator. Native
16/17/128-parameter tests exercise both paths, including full panic updates.

Generated WIT contains the standard nested `anvl:test@0.1.0` package when needed,
so the single approved WIT binding includes its dependency closure. The pinned
CLI independently parses this text and decodes actual Component interfaces.
Only parser arena IDs and the synthetic root-world name are normalized; nominal
owners, qualified identities, order, functions and import/export closure remain.

Three executed corrupt-inout regressions exposed silent narrowing before scalar
validation. An unsigned full-width range guard now runs before each byte store.
The first test draft targeted an untaken early-panic store; inspection corrected
it to the actual normal-return stores and the fail-first run was repeated before
the fix. That discarded draft is not credited as executed boundary coverage.
Failed native Component calls poison the test-host instance; explicit language
panic results do not. Prior host effects remain observable after runtime failure.

These are correctness and bounded local timing results, not process-RSS bounds,
representative performance, production isolation, certification or M2-004
completion by themselves.

## Independent admission and real artifacts

`component_admission.rs` is separate from both emitters. It validates the outer
Component and every nested module with pinned wasmparser features, binds the first
two nested byte ranges exactly to the semantic Core and adapter, and rejects any
extra or reordered nested module. It walks every function body to recompute total
defined functions plus per-function locals, operators, control depth and operand
stack. It also recomputes fixed pages and instantiated Core modules, requires the
exact import/export/canonical topology, and rejects arbitrary starts, tables,
handles, async types, memory growth and all instructions outside the closed slice.
The current encoder needs no initializer fixup, so the narrower admissible subset
contains no start function; a future exact effect-free fixup would require another
tested allowlist entry, not a global exception.

`anvl-wasm component SOURCE NEW_DIRECTORY` reuses the existing create-only release
producer. It emits source, semantic graph, SSA inspection, target, profile,
interface, dependency lock, compiler configuration, environment, debug,
provenance, producer, semantic Core, WIT, adapter, adapter configuration and final
payload, then writes the manifest last as the completion marker. The paired
`admit-component DIRECTORY` command rereads the stored bytes and requires declared
resources to equal a fresh admission result. Strict metadata binding and the
independent wasm-tools WIT comparison are deliberately separate, and none grants
execution. Validly rebound wrong Core/WIT inputs and forged resource declarations
prove that one layer cannot substitute for another.

Native Ubuntu exposed that an unstripped release executable exceeded the already
approved 8 MiB producer-role cap. Cargo's standard release symbol stripping makes
the Linux producer 7,153,504 bytes without weakening that cap or changing payload
semantics. M2-002 and M2-003 were replayed afterward; restricted Core payloads and
their semantic/differential campaigns remain intact. Total native process-memory
containment, production sandboxing and the independent second engine remain
explicit M2-005 work.
