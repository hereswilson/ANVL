# M2-002: first checked SSA -> Core Wasm emitter

Authority: accepted Decision 0040. This is a compiler-internal experiment, not
a stable ABI, runtime authorization, release, general portability, or performance claim.

## Frozen validation plan (2026-09-03, before engine trials)

Keep the existing interpreters unchanged as independent oracles. Test target
width first, then the emitter. Freeze constants, true/false, checked u8 arithmetic
edge cases, nested arithmetic, lets, both branch directions, unreachable
panics, and first-panic ordering. Add reproducible seeded arithmetic samples.
Compare complete observations, including panic definition, node and payload.
Repeat emission; rename locals and add whitespace without changing outcomes.
Wrong target, calls, cycles, types, effects and out-of-profile binaries must reject.

Use the existing pinned Wasmtime 48.0.1 on Windows and Ubuntu/WSL, checking
binary hashes. WSL executes the same emitted bytes on native Linux; it is not
a second ISA or independently built Linux compiler. No new Linux Rust install
is needed. A separate test-only module reuses the actual arithmetic instruction
emitter with parameters; Node's V8 engine compares every u8 operand pair for all
five operators against BigInt mathematics (327,680 exact comparisons). This
probe does not extend the production no-argument/single-function boundary.
Always record runtime versions. No automatic dependency downloads in the gate.
Trial correction: the initial corpus erroneously included active-path local
shadowing. Existing N2002 correctly rejected it before emission. Preserve that
as a rejection regression and use two distinct bindings for the positive case;
do not change the language's no-active-path-shadowing rule to fit the test.

## Research and bounded alternatives

The M2-GATE 38-source architecture comparison remains authoritative; this is
an implementation follow-up, not a new architecture vote.

- [Wasm numeric semantics](https://webassembly.github.io/spec/core/exec/numerics.html):
  integer addition/subtraction/multiplication wrap at the Wasm width; zero
  divisors trap. ANVL checked u8 needs explicit guards. Widening operands to
  i64 makes u8 products exact; unsigned >255 detects overflow and subtraction
  underflow. Guard division and remainder before issuing either instruction.
- [Wasm runtime semantics](https://webassembly.github.io/spec/core/exec/runtime.html):
  a trap unwinds execution; it is not ANVL's structured PanicInfo. These live
  pages describe Core 3.0; only longstanding integer/control semantics are used.
  Strict feature authority is the pinned validator's Core 1.0 WASM1 mask.
- [wasm-encoder 0.258.0](https://crates.io/crates/wasm-encoder/0.258.0) and
  [wasmparser 0.258.0](https://crates.io/crates/wasmparser/0.258.0): official
  manifests/checksums and downloaded source examples/APIs inspected. Encoder
  defaults are disabled (std only); parser enables std, validate, features,
  prefer-btree-collections, with Component/SIMD/serde/hash-collections disabled.
  Both are exact pins in Cargo.lock. Cargo tree reports enabled normal dependencies;
  Cargo.lock and its generated SBOM retain the broader resolved package closure,
  including optional packages that are not built for this profile.

Three result approaches: raw scalar/trap (small but loses panic identity and
wraps overflow), memory/host reporting (expressive but violates this no-memory,
no-import first profile), and a private i64 tagged result with a bound site
table (selected for this limited scalar slice). Codes are success 0..255, or
((site+1)<<32)|payload where payload 1 is Overflow and 2 is DivideByZero.
Only valid result type/site/payload combinations decode. The sidecar retains
complete PanicInfo; it must travel with these compiler-private observations.
This is not a new language feature or approved public calling convention.

Three CFG approaches: recursively inline successors (simple but duplicates
shared DAG tails), a general CFG structurer (potentially faster, substantially
more implementation), and bounded PC dispatch over SSA blocks (selected).
Dispatch preserves simultaneous edge transfers and shared blocks without
new IR or evaluator-based code generation. Source cycles are rejected by
topological analysis. This is a correctness/maintenance judgment, not measured
performance superiority. M2 measurements can justify replacing dispatch.
The Ponytail skill influenced this choice and reuse of the checked pipeline,
existing interface inspection, metadata checker and SHA/JSON dependencies.

The arithmetic/branch corpus and executable negative controls test these
choices; do not assign imaginary performance scores to the deferred candidates.

## Artifact and claim boundary

The release binary emits a new directory with all thirteen actual bound byte
inputs and writes manifest.json last. It never overwrites an existing directory.
The existing M2-001 metadata checker verifies the resulting bindings. Release
builds are measured against an 8 MiB producer-only cap; oversized debug producers
fail closed. Default release measured 6,344,704 bytes; a temporary size-focused
profile (opt-level s, thin LTO, one codegen unit, stripped symbols) still measured
4,953,088 bytes. The temporary profile was removed: a measured local producer
budget is preferable to distorting compiler builds around an arbitrary fixture
ceiling. All other inputs retain 4 MiB and aggregate input remains 16 MiB. Four
fail-first budget controls cover this extension without changing the original
49-case corpus or any schema. No fixture producer strings or fake SSA are used.
Semantic/interface records reuse existing inspection formats. SSA and panic
debug records are explicitly versioned, exact-compiler-private Debug snapshots,
not canonical/reloadable/public serialization. Their bytes and producer are bound.
Private main has an empty public source interface; the observation export is
not an invented public ANVL declaration. Provenance is unsigned, not authenticated.

Compilation consumes embedded lock/target/profile/configuration and bounded
source. This does not establish reproducible producer builds, a secure host
filesystem, transitive provenance authenticity, or runtime enforcement.
Imported capabilities, memory, general calls, additional integer widths, loops,
Component/WIT, WASI, cancellation/revocation and production execution remain
outside this slice. M2-003 expands binary validation and hostile-input coverage.

## Reproduction and maintenance

On this Windows development host (using the already installed M2-GATE tools):

```powershell
pwsh -NoProfile -File experiments/wasm-emitter-001/check.ps1
pwsh -NoProfile -File experiments/wasm-emitter-001/check.ps1 -LinuxRuntime
cargo run --release -p anvl-wasm -- build examples/m2-arithmetic.anvl target/my-new-artifact --admission-budget 100000,10000,128
```

The last directory must not exist. It contains payload (raw Wasm) and its
bound inputs/manifest; no execution or publication permission is implied.
The two focused modes require the exact local Wasmtime binary, set explicit
fuel/timeout, fail if tools are missing, and retain outputs under target/.
Node/V8 comparisons use the installed Windows runtime and report its version.
The Linux mode runs Wasmtime through WSL; the compiler/tests remain Windows-built.

The ordinary cross-platform repository gate executes the Rust unit tests and
`check.ps1 -RecordedEvidenceOnly`: it checks live input hashes and recorded
engine evidence, plus the live producer-budget regressions. It does not install
or silently skip external engines, nor claim fresh engine execution on CI.
When a pinned compiler/oracle/test input changes, the evidence check fails and
both focused modes must be rerun before refreshing results.json. Optional
engine tests are explicitly marked ignored outside that dedicated gate.
No Windows runtime path is introduced as a dependency of Ubuntu GitHub Actions.
