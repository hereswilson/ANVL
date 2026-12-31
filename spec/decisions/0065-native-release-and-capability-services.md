# Decision 0065: ordinary `native-release` binaries and capability services as values

- Status: accepted; awaiting implementation
- Date: 2026-12-30
- Owner: Wilson (hereswilson)
- Changes: MODE-001, MODE-003, LEAN-010, PORT-005, and amends [Decision 0042](0042-capability-sealed-restricted-host.md), [Decision 0046](0046-bounded-streaming-host-and-anvl-bootstrap.md), [Decision 0052](0052-build-modes-and-cache-correctness.md), and [Decision 0054](0054-shared-native-lowering.md).
- Scope: standalone `native-release` executables for ordinary ANVL programs, opt-in `isolated-release` OS containment, and explicit value-passed capability services (`inout files: Files`) under `!{io}`.

Owner approval: on 2026-12-30, reviewing ANVL's native build modes and host I/O ceiling, Wilson approved (1) expanding `--mode native-release` to ordinary verified programs while keeping OS sandboxing opt-in via `--mode isolated-release`, and (2) exposing host capabilities as explicit values (starting with `inout files: Files`) under ANVL's existing closed `!{io}` effect.

## Contract

### Part A: Ordinary `--mode native-release` and opt-in `--mode isolated-release`

1. **Ordinary-program coverage:** `anvl build --mode native-release -o <out>` is expanded beyond the current freestanding scalar subset to compile ordinary verified ANVL programs — including loops, recursion, `alloc`, `panic`, `text`, `Box<T>`, `Vec<T>`, structs, enums, generics, and `!{io}` capability services — through verified shared lowering ([Decision 0054](0054-shared-native-lowering.md)) and LLVM release optimization directly into a standalone native executable.
2. **Standalone process without mandatory sandbox overhead:** A `native-release` binary embeds neither the compiler nor an interpreter and runs directly in its own OS process without spawning an AppContainer/Job or bubblewrap/seccomp launcher child on every run. It links only the minimal pinned runtime helpers required by the compiled program (LEAN-010).
3. **Unchanged language safety (MODE-001, MODE-003, Decision 0052):** Expanding `native-release` does not weaken checks or semantics. Checked integer arithmetic, shifts, array and `Vec<T>` bounds, numeric conversions, contracts, NaN canonicalization, and `PanicInfo` remain checked unless statically proved safe. `native-release` agrees with Reference, Core SSA, and Lowered interpreters on values, panic kinds, and ordered effects (BACKEND-001), and reports retained checks mapped to source lines ([Decision 0052](0052-build-modes-and-cache-correctness.md) O1).
4. **Opt-in OS isolation:** Process-level OS containment (Windows AppContainer/Job and Linux seccomp/namespace/cgroup isolation per [Decision 0042](0042-capability-sealed-restricted-host.md) and the compact release launcher) remains explicitly available as `--mode isolated-release` for deployments that handle untrusted inputs or require hard OS containment. `--mode development` retains fast Cranelift compilation and full diagnostic/recheck workflows.

### Part B: Capability services as values under `!{io}`

5. **Single closed `!{io}` effect preserved:** Core-0 retains its eight-element effect lattice over `{alloc, io, panic}` ([Decision 0026](0026-bounded-closed-effects-contracts-resources.md)). Capability services introduce no effect polymorphism, per-path effect kinds, or algebraic handlers. Every host service operation contributes `!{io}`, plus `!{alloc}` when it allocates ANVL values and `!{panic}` only where a precondition or bounds check can panic.
6. **Explicit capability values, no ambient globals:** ANVL adds no ambient global file, stdio, environment, clock, or network functions. Host services enter `main` as explicit `inout` parameters — starting with `inout files: Files` — and are passed explicitly to helpers that need them:

```text
fn read_header(inout files: Files, path: text) -> Result<Vec<u8>, IoError> !{alloc, io}
fn main(inout files: Files) -> Result<unit, IoError> !{alloc, io}
```

A function without `!{io}` cannot call service operations, and a function that does not receive a service handle cannot perform host I/O even if other functions in the program declare `!{io}`.
7. **Ownership and access discipline:** Service types (`Files`, and future services such as `Clock` or `Net`) are opaque affine nominal types (`copy: "never"`, non-comparable, disallowed in constants and contracts). Passing them by `inout` under [Decision 0025](0025-bounded-second-class-access.md) prevents hidden aliasing, storage in global state, or escaping references, and preserves a single deterministic sequence of host operations (DYN-003, DYN-007).
8. **Bounded streaming byte I/O (lifting the 64 KiB `--input` limit):**
   - `Files` replaces the 64 KiB single-file UTF-8 `--input` ceiling (`crates/anvl-elaborate/src/bin/anvl/runtime.rs`) with explicit, bounded byte-stream operations over `Vec<u8>` ([Decision 0064](0064-contiguous-growable-vec-and-bytes.md), PORT-005): opening read/write streams, reading/writing bounded byte chunks, flushing, closing, and reading/writing standard input/output/error streams.
   - All host I/O failures (not found, permission denied, invalid path, EOF/short-transfer boundaries, capacity/budget exceeded) return explicit `Result<..., IoError>` values rather than panicking.
   - Resource handles opened through `Files` are affine values (or explicitly closed bounded handles owned within `Files`) whose cleanup is deterministic on normal exit.
9. **Host grant boundary and deterministic testing:**
   - Declaring `inout files: Files` in ANVL source requests a capability; it never grants host access by itself ([Decision 0026](0026-bounded-closed-effects-contracts-resources.md) §12, AGENT-LIFE-003). `anvl run`, `isolated-release`, and `native-release` enforce explicit host-supplied grants (such as pre-opened directory roots or explicit CLI read/write/stdio grant flags; default-deny in restricted hosts, never ambient escalation).
   - Because `Files` is an explicit parameter value, the Reference, Core SSA, and Lowered interpreters — and unit tests — can supply a deterministic in-memory virtual filesystem or exact replay transcript ([Decision 0046](0046-bounded-streaming-host-and-anvl-bootstrap.md), DYN-006), keeping I/O-bearing programs differentially testable across all engines without touching the OS filesystem.
10. **Narrow amendment to Decision 0054 D1:** [Decision 0054](0054-shared-native-lowering.md) D1 restricted native entry functions to `read`-only scalar parameters. This decision amends that boundary strictly to admit host-owned capability service `inout` entry handles (such as `inout files: Files`), whose state lives in the host adapter rather than caller-owned ANVL value writeback. Non-returning native panic behavior under D1 remains unchanged unless catchable panics or user destructors are separately approved.

## Evidence and alternatives

| Choice | Alternative | Reason |
| --- | --- | --- |
| Ordinary `native-release` + opt-in `isolated-release` | Require AppContainer/seccomp launcher on every release executable | Mandatory per-run OS sandboxing adds ~50–70 ms Windows process-creation overhead and launcher weight to ordinary CLI utilities and compilers. Making containment opt-in via `--mode isolated-release` keeps native startup fast for trusted local tools while preserving full containment for untrusted workloads. |
| Capability services passed as `inout` values under `!{io}` | Ambient standard-library I/O (`std::fs::read`) | Ambient globals undermine local reasoning, hide authority requirements inside call graphs, and make deterministic replay and differential interpreter testing fragile. |
| Capability services under closed `!{io}` | Fine-grained effect rows (`!{fs::read, fs::write, net}`) | Fine-grained effect algebras require effect polymorphism and subtyping already declined in [Decision 0026](0026-bounded-closed-effects-contracts-resources.md). Passing `inout files: Files` gives per-function capability scoping using existing second-class `inout` rules with zero effect-system expansion. |
| Streaming `Vec<u8>` operations on `Files` | Raise the single-file UTF-8 `--input` size cap | A larger single-text cap still forces whole-file buffering in memory and cannot represent binary files (PORT-005). Bounded chunked `Vec<u8>` I/O scales to real log files and compiler artifacts and aligns with [Decision 0046](0046-bounded-streaming-host-and-anvl-bootstrap.md). |

## Consequences

Once implemented, ordinary ANVL applications — including multi-megabyte log analyzers and the self-hosted compiler — can compile to direct standalone executables via `anvl build --mode native-release` with explicit, mockable `Files` I/O and without hitting the 64 KiB `--input` wall or paying sandbox launcher startup overhead unless `--mode isolated-release` is requested.

This decision records approved design authority and does not claim implementation, binary-size baselines, startup latency, or host containment qualification. Implementation proceeds in order: (1) complete shared-lowering + LLVM release coverage for ordinary programs, (2) land contiguous `Vec<T>` / `Vec<u8>` ([Decision 0064](0064-contiguous-growable-vec-and-bytes.md)), and (3) implement `Files`, `IoError`, host grant admission, deterministic in-memory/replay test adapters, and differential verification across Reference, Core SSA, Lowered, and Native engines, followed by updating `spec/spec-graph.json`, `DESIGN.md`, and `tools/design-check.ps1 -RecordReview`.
