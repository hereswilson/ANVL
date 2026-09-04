# M3-GATE code-seam audit

Audited at `73d42df` on 2026-09-04. This is an architecture-preparation audit,
not a claim that native lowering, an SDK, or a native ABI already exists.
UPGRADE-001 is complete; no historical M2 evidence is being relabelled native.

## Reuse and obligations

| Boundary | Actual reusable implementation | Native obligation still missing |
| --- | --- | --- |
| Checked source | `crates/anvl-elaborate/src/pipeline.rs::compile_source` bounds source bytes, lexes/parses in build mode, resolves/checks, materializes semantic identities, elaborates the executable graph and calls SSA lowering. `Compilation` exposes graph, verified program and source interface. | Use this entry point for source probes. Do not substitute hand-authored arithmetic for a source-to-native claim. Preserve target width and compile rejection. |
| Verified SSA | `crates/anvl-ssa/src/lib.rs::verify` checks resource bounds, IDs, typed edges, local order, dominance, checked-control shape, ownership/access and effects. `lower_program` covers all definitions; `link_program` checks entry/uniqueness, nominal obligations and call signatures. `VerifiedProgram` cannot be constructed through its private fields. | Only accept `VerifiedProgram` inside a bridge. A serialized experimental export is no longer a Rust proof-bearing value: bind it to the exact bridge/source revision and validate its supported shape. LLVM verification cannot replace this boundary. |
| Source and SSA execution | `anvl-runtime::Interpreter` and `anvl-ssa::SsaInterpreter` expose complete `SemanticObservation`s. Checked arithmetic in `crates/anvl-ssa/src/interpreter.rs::checked_binary` distinguishes overflow, zero divisor and invalid shift. SSA has explicit checked-success/panic edges. | Compare value or complete PanicInfo, ordered host/allocation events, entry inout outputs, invalid/incomplete classes. A matching exit status or numeric answer alone is inadequate. |
| Independent oracle | `semantics/independent/m1f_model.py::observe` is the existing separately implemented Python machine. `crates/anvl-wasm/tests/common/mod.rs` projects graph inputs and observations; it does not execute the Python semantics. | Reuse the supported scalar projection and ordinal mapping. Keep any extension explicit, and independently check projection controls. The source and SSA Rust paths are correlated; three outputs are not automatically three independent oracles. |
| Existing concrete cases | `crates/anvl-wasm/tests/component_source.rs` already compiles nested calls, normal/panic inout copyback, local inout, mixed bool/u8 parameters and branches at widths 32/64. `component_host.rs` supplies semantic-graph/SSA host traces rather than invented source host syntax. | Feed equivalent verified SSA to each candidate. Preserve whether a fixture is real source or graph-only. Probe host calls through a bounded test harness; this is not an implemented native capability runtime. |
| Mechanized assurance | `experiments/mechanized-assurance-001/correspondence.json` explicitly maps selected concrete cases to abstract Lean facts and lists omitted fields. | Retain those boundaries. There is no mechanized ANVL-to-native theorem, and the bridge does not prove concrete native PanicInfo or ABI correctness. |
| Existing certificate | `semantics/independent/m1f_certificate.py` checks one capacity-balance certificate, including arithmetic, cursor and digest binding. | Its hash is not a proof of machine code and its predicate is not a native-lowering validator. Reuse the bounded-checker principle, not the claim. N08 must earn incremental value. |
| Wasm control | `crates/anvl-wasm/src/lib.rs::emit` accepts a restricted width-32, single-function scalar seam. `emit_component_core` covers a wider accepted calls/inout/host seam. Artifact decoding validates private panic-site words, inout scalars and echo trace shape. | This private Wasm encoding is not the native ABI. N05 AOT remains runtime-dependent; its native deserialization admission differs from validated Wasm input. Native candidates need their own explicit observation projection. |
| Identity and diagnostics | SSA instructions expose semantic node subjects and optional report provenance. The checked pipeline exposes a source interface; retained artifact/conformance tooling binds exact input and target identities. | Preserve semantic subjects through lowering and separately map native PC/line/debug locations. Reject stale source, input, SDK or target bindings. A valid object with lost debug provenance must not silently pass P08. |
| Host authority | `crates/anvl-host/src/lib.rs` defines a closed restricted-host profile, grants, revocation, ordinal/trace limits and explicit failure classes; its engines execute Wasm. | Native instructions are not sandboxed by SSA types, a capability manifest, or that Wasm supervisor. Native execution containment and resource enforcement remain separate implementation obligations. |
| Target/SDK | The guide §§29–35 and Decision 0008 separate host/build/target, artifact/interface/transport, compiler-versioned internal ABI, and content-addressed SDK closure. M2 target profiles and remote crossings are Wasm evidence. | No native target SDK is present. Target width alone is not a triple/data layout/calling convention. Cross-object generation is not linking, OS execution, native hardware evidence or a support-tier promotion. |

## Experimental integration boundary

An experiment-local Rust bridge can depend on the existing crates without
changing the production workspace. It must export only its declared supported
SSA shapes and preserve source/node identity. The native experiment may use a
small private observation ABI; it must not enter a public schema or silently
become the compiler's production ABI. Unsupported operations fail closed.

P01/P02 start with actual checked-source u8 arithmetic and branch programs.
P03 adds accepted calls, ordered copyback, effect-prefix and target-width
cases; unsupported source host syntax remains graph-only. The native runner
must collect effects from the host side, not trust a guest-reported transcript.
Shared harness code is held constant across candidates and its footprint is
reported separately from generated code.

## Audit conclusions

No production-source rework is justified by this audit. The existing checked
pipeline and complete observations are suitable seams, but they do not discharge
native code generation, debug information, SDK closure, ABI or containment.
These remain explicit M3 work, not failed M2 promises. This audit identifies the
interfaces to exercise; the experiment still must demonstrate their correct
use with fail-first tests and valid-but-wrong controls before a recommendation.

## Bridge follow-up

The P01/P02 bridge now exercises actual checked source and SSA on Windows/WSL,
with input-only independent-model projection and complete-observation corruption
controls. It adds no production code. During test construction, a `u16` source
signature was found to be rejected by the existing elaborator's scalar preflight
(`crates/anvl-elaborate/src/lib.rs::preflight_function`), before bridge export.
The test now distinguishes that upstream limit from an explicit bridge type
rejection and from accepted-source calls/inout rejected by the narrower bridge.
Contracts are also rejected upstream (`generic_or_contract`). P03 must preserve
these actual source-versus-graph boundaries rather than claim broader checked
source support or silently modify production elaboration.
