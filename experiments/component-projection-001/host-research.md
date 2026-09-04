# Host prerequisite research and experiment (2026-09-03)

This implements Decision 0041's existing test capability, not another source
intrinsic or a general embedding API. The compiler remains Rust. Execution
semantics in the primary, SSA and independent Python models are unchanged.

## Primary evidence and credible alternatives

1. Wasmtime's [pinned 48.0.1 host example](https://github.com/bytecodealliance/wasmtime/blob/v48.0.1/examples/hello.rs)
   demonstrates the intended native host-function boundary. Direct Rust embedding
   is a credible eventual production choice but brings an additional dependency
   closure/build for this test harness. Existing CLI `--preload` modules are
   guest implementations, not independent host-owned effect collection.
2. The official [Python source release](https://pypi.org/project/wasmtime/48.0.0/)
   has no mandatory Python dependencies. Its
   [library preparation script](https://github.com/bytecodealliance/wasmtime-py/blob/2ed8d1004d954c86cd722f065eacf595de2a0aa4/ci/download-wasmtime.py)
   installs the official native C API library under the wrapper. We use that
   layout without modifying wrapper source, but bind the accepted 48.0.1 SDK.
   No 48.0.1 Python package was published at inspection time (PyPI returned 404).
   This exact pair must pass both-platform tests; patch-version similarity alone
   is not compatibility evidence. Component API compatibility is still untested.
3. The pinned [Store implementation](https://github.com/bytecodealliance/wasmtime-py/blob/2ed8d1004d954c86cd722f065eacf595de2a0aa4/wasmtime/_store.py)
   supplies fuel, epoch deadlines and Store resource limits. The pinned
   [configuration](https://github.com/bytecodealliance/wasmtime-py/blob/2ed8d1004d954c86cd722f065eacf595de2a0aa4/wasmtime/_config.py)
   supplies feature and memory-reservation controls. Limit memory per Core
   instance to one fixed page; future Component admission must independently
   sum the complete nested closure. A per-memory limiter is not that sum.
4. Writing a custom ctypes/C ABI wrapper would avoid a Python package but own
   unsafe foreign-memory/callback lifetime rules. Reuse the upstream wrapper
   instead. Existing V8 is retained for source comparisons but does not implement
   the required typed Component host. Neither wrapper reuse nor two operating
   systems is evidence of an independent second engine.

## Chosen experiment and findings

`prepare-host.ps1` downloads only hash-pinned official distributions into ignored
`target/m2-component-host-tools`; no global installation, repository vendoring,
source patches, new Cargo dependency or Cargo-SBOM change. `host-tools.json`
records this separate test-tool supply chain. Before loading native code the
runner checks the source archive, every wrapper `.py` file against that archive,
and the exact platform library digest. The source loader itself is also bound
by the repository's evidence freshness check.

The shared semantic emitter uses one exact `(i32)->i32` Core import, with checked
u8 conversion around its existing i64 locals. Imported function indices are
accounted for in all direct calls and entry exports. Unknown capability/version,
operation or type shape rejects. The old restricted profile remains closed.

The native host records fixed-size request/response records in a preallocated
bounded byte buffer. Grants are supplied independently before instantiation.
Every callback checks active invocation, revocation, cancellation, deadline,
argument type, request capacity and trace capacity before appending. No rollback
is claimed for effects completed before ANVL panic or host/runtime failure.
No WASI is linked. Runtime monotonic time is used only to enforce the deadline;
the guest is not given a clock capability.

Fuel is 1,000,000, the invocation timer is 1,000 ms, the native Wasm stack is
512 KiB, and Core memory is fixed at 64 KiB. Timer scheduling is best effort,
not hard real time; host callbacks do only bounded synchronous work. Epoch/fuel
traps, cancellation, malformed ABI and denied/revoked capabilities are runtime
failures, not ANVL PanicInfo. Native resources are explicitly closed between
discarded instances. These are local test-host bounds, not an OS sandbox or RSS
guarantee. Concrete containment is still M2-005 work.

Both native platforms execute the same 1,032 source/SSA Core cases twice:
2,062 complete full observations and two request-budget rejections. Values,
full panic identity, ordered inout and host events are compared with the existing
models. Two independently type-valid omitted-host-call artifacts preserve all
non-host results and are caught by trace comparison in both orders. Wrong stores
are caught as wrong values or invalid ABI scalars. The latter are classified
separately rather than decoded as language panics. See results.json for exact
versions, hashes, fail-first evidence, measurements and refreshed counts.

Earlier authority research already covers value-result/exclusivity and explicit
failure domains. This prerequisite adds no new historical semantic theory. It
tests that the approved distinctions survive the concrete native boundary.
