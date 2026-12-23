# M2-004 bounded Component implementation

Decision [0041](../../spec/decisions/0041-bounded-typed-component-projection.md)
is accepted. This directory contains the completed bounded M2-004 production
slice; the earlier handwritten preparation fixture remains only feasibility work.

## Experimental signed Component (/0.2)

With the existing pinned Wasmtime test cache and wasm-tools 1.258.0,
run from the repository root (use the platform executable paths):

```text
cargo test --locked --profile wasm-package -p anvl-wasm --test signed_cli -- --include-ignored
python -I -B experiments/component-projection-001/check-signed.py --anvl target/wasm-package/anvl-wasm.exe --wit-tool <pinned-wasm-tools>
```

An entry with an `i64` argument or result selects /0.2. Functions accept at
most 16 read-only `i64` or `bool` parameters and return one of those types.
No mixed `u8`, source loops, recursion, `inout`, imports or grants. The private
Core keeps panic status at memory offset zero, separate from full-width values.
The existing /0.1 scalar profile and official restricted host are unchanged.

The signed CLI checks all 17 bound roles, configuration, provenance, nested
structure, resource counts and canonical WIT. This checks consistency, not
source equivalence or producer authenticity, and grants no execution authority.
The test independently compares WIT with the emitted interface via wasm-tools
and runs generated fixtures in Wasmtime, including recovery after panic.

## Implemented slice: metadata contract

`test-contract.ps1` tests four separately versioned generated schemas and
`tools/component-contract.ps1`. It passed 107 cases on Windows PowerShell and
native Ubuntu/WSL PowerShell after the fail-first run. The fixtures are synthetic,
including deliberately non-executable payloads: successful metadata checking
means only that the supplied bytes and declarations agree. It returns
`execution_authorized = false` and `resource_counts_verified = false`.

The Component envelope binds source, semantic graph, private SSA, target,
profile, ANVL interface, dependency lock, compiler configuration, environment,
debug information, provenance, producer, semantic Core module, WIT, adapter
bytes/configuration and Component bytes. Metadata does not authenticate a
producer, independently validate bytecode or grant a capability. The common
strict UTF-8/JSON decoder, hash checks and bounded input handling are reused
from the existing portable contract; its original 49 tests remain unchanged.

The adapter descriptor pins the already-tested encoder/runtime compatibility
baseline and synchronous Canonical ABI subset, not the entire evolving standard.
The native Core test host has its own exact binary/dependency binding and
independent grant/enforcement checks. Typed Component admission is implemented
separately below.

Resource fields `function_locals`, `function_operators`, `control_depth` and
`operand_stack` declare per-function maxima. `core_functions`, `memory_pages`
and `core_instances` charge the complete nested closure, including instantiated
adapter scaffolding. `component_bytes` is the entire delivered Component size.
The metadata checker compares declared counts against the profile and checks the
actual payload byte length. **The independent byte validator must recompute all
other counts**; declarations alone cannot establish bounded execution. Runtime
fuel/deadline and host request/trace budgets are limits, not predicted usage.
Zero host budgets are permitted for the no-host subset; a declared test import
requires nonzero budgets and an exactly matching capability declaration.

The tests cover stale/missing/extra/case-changed bindings, malformed UTF-8/JSON,
versions, identity, lineage, ceiling boundaries, absent maxima, lowered limits,
capability/import closure and immutable deterministic results. Existing
restricted `/0.1` schemas are unchanged and still reject Component metadata.
Synthetic declared-count tests are not nested-byte validation or real host tests.

## Implemented slice: checked source and shared semantic Core

`check.ps1` runs 17 elaboration regressions, two Core-mode/codec regressions and
a 1,036-case source/input/target corpus. The primary and SSA interpreters agree
with the unchanged independent Python model. Nine elaboration tests cover
assignment order, mutable locals, nested calls, branch joins, every nested u8
overflow boundary, panic copyback, alpha/trivia identity and rejected aliases.

The **same** function emitter now has a separately selected Component-Core mode:
scalar parameters, bounded nonrecursive calls and fixed-memory inout results.
The old restricted mode stays closed. Its original 296-case corpus and example
payload remain byte-identical after the shared-emitter refactor.

V8 executes 518 wasm32 cases twice in opposite order across seven distinct
modules, poisoning return slots before each invocation. Full panic identity,
ordered inout values, malformed arguments and fixed memory are checked. Three
valid wrong-store artifacts are detected in both orderings; the independent
model's panic-copyback fault is detected on both target widths. This is not 1,036
distinct source programs or a complete fault/feature coverage claim.

Native Ubuntu Rust/Python reproduce the same complete corpus bytes and native
Wasmtime executions using `check.ps1 -NativeOnly`. Windows `check.ps1` also runs
the existing V8 source comparison. `-SourceOnly` explicitly skips both engines;
it cannot establish native execution. Missing pinned tools are failures, not skips.
The historical M2-002/M2-003 replays still cover their old restricted slice.
See [implementation choices](implementation.md) and [exact evidence](results.json).

Build and re-admit a local no-host Component artifact with:

```powershell
cargo build --locked --offline --release -p anvl-wasm
./target/release/anvl-wasm component examples/m2-arithmetic.anvl target/my-new-component --admission-budget 100000,10000,128
./target/release/anvl-wasm admit-component target/my-new-component
```

Use the platform's executable suffix on Windows. Both commands validate but
explicitly do not authorize execution; the destination must not already exist.

`check.ps1 -RecordedEvidenceOnly` checks live input bindings and nine negative
freshness controls in the aggregate gate; it does not silently claim a new engine
run. The typed projection enables the already-pinned parser/encoder Component
features, adding locked `semver 1.0.28` to the Cargo inventory. Runtime model
rules and source semantics are unchanged.

## Implemented prerequisite: actual host calls

The shared emitter now lowers the one approved `anvl:test/trace@0.1.0#echo`
import. Four Rust tests cover real SSA host calls, full observations, rejection
and a 1,028-case host corpus; these are explicitly **semantic-graph/SSA fixtures,
not source host-call syntax**. Primary/SSA/Python agree on ordered, nonempty
effects, normal and nested-panic inout, every u8 input and request boundaries.

Seven host-policy tests and six native-boundary tests cover independent grants,
exact imports, resource boundaries, fuel, deadline interruption, cancellation,
revocation and fixed memory. Both native platforms execute the 518 source plus
514 host Core cases twice, preserving 2,062 complete observations and rejecting
two over-budget invocations. Host effects already completed are not rolled back.
Two valid wrong-code artifacts omit host effects while preserving all other
results; full trace comparison catches them in both execution orders.

Run `prepare-host.ps1` once to obtain the hash-pinned local native test tools.
The unchanged official Python wrapper 48.0.0 loads exact native Wasmtime 48.0.1,
with no mandatory Python package dependencies or global installation. See
[research and alternatives](host-research.md), [tool pins](host-tools.json) and
the measured Core-only limitations in [results](results.json).

## Completed bounded slice: actual typed Components

The compiler embeds its exact shared semantic Core plus a separate Canonical
ABI adapter as ordinary modules. Both share one fixed memory page; the adapter
defines no memory, start function, allocator or growth. Fixed scratch space
supports synchronous scalar parameters and structured results. This is a
replaceable experimental projection, not a stable ANVL native ABI.

Both native platforms pass 2,062 complete typed observations and two host-request
limit failures. A separate 12-case, two-target source corpus covers 16/17/128
mixed parameters, normal/panic copyback and repeated calls. The six wasm32 cases
execute natively twice each. Host fixtures contain actual skipped-branch and
panic-argument host calls; only their completed prefix reaches the host.

`check-wit.py` independently parses complete generated WIT (including its nested
trace dependency package) and decodes all 17 distinct Component interfaces.
It compares qualified identities, named type owners, field/type order and exact
import/export closure, detecting 68 valid-but-incompatible WIT mutations per
platform. `prepare-wit.ps1` obtains the pinned native Linux tool; Windows reuses
the existing pinned tool. No new WIT parser library is added to the compiler.

The native tests reject foreign scalar coercion, invalid Core inout values before
narrowing, and reuse of failed Component instances. Twenty typed mutation
executions per platform distinguish malformed canonical pointers/discriminants,
invalid panic identity and structurally valid wrong panic/update/host results.
These tests deliberately execute altered bytes to detect miscompilation; they
do not make those altered bytes admissible artifacts.

The independent admission pass now validates the complete Component and each
exactly bound nested Core module. It recomputes total defined functions, per-function
locals/operators/control/operand-stack maxima, fixed memory pages and instantiated
modules; rejects extra/reordered modules, arbitrary starts, tables, handles, async,
growth and unsupported instructions; and checks exact canonical/import/export
topology. Valid hostile cases exercise every approved structural ceiling.

The release CLI's `component` mode creates a new directory containing exactly
17 bound input roles plus `manifest.json`; `admit-component` independently checks
the stored nested bytes and declared resource facts. The PowerShell metadata gate,
Rust admission pass and pinned wasm-tools WIT comparison remain separate and all
return `execution_authorized: false`. Same-producer builds are byte-identical,
existing directories are not overwritten, and four rebound/stale/forged artifact
mutations fail at their responsible layer. Cargo release symbol stripping keeps
both Windows and native Linux producers within the existing 8 MiB input cap.

See [typed implementation/research notes](implementation.md) and the completed
[results](results.json). Historical prerequisite/full-gate
runs are retained as history, not relabeled as current aggregate validation.

## Next milestone boundary

M2-005 must turn the test policies into a concrete restricted host: enforce native
process/resource containment, cancellation and revocation, preserve failure-domain
and no-rollback behavior, and compare semantics in a genuinely independently
implemented second engine. M2-004's two-page guest-memory bound is deliberately
not presented as a bound on JIT, compiler or total native process memory.

No new source intrinsic, source semantics, affine copying, real I/O, ambient
WASI, async/reentry, native ABI, release, certification, commit or push is implied.
