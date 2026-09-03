# M2 portable backend proposal

Status: repository-owner decision required. This is the M2-GATE result, not a production backend claim.

## Proposed Decision 0040

Adopt candidate C09: **one verified Core SSA to strict Core WebAssembly semantic lowering, with separately versioned delivery projections**.

The production pipeline would be:

```text
ANVL source
  -> checked elaboration
  -> verified Core SSA
  -> strict validated Core Wasm semantic module
       -> Component/WIT adapter for general typed interoperability
       -> restricted Core profile for constrained or assured hosts

M3 native lowering remains a separate consumer of verified Core SSA.
OCI remains an optional transport for content-addressed artifacts, not an execution format.
```

ANVL source semantics and public interface identity remain authoritative. WIT, the Canonical ABI, WASI, Wasmtime, SpaceWasm, LLVM/MLIR, and OCI are versioned integrations, never the definition of the language.

## Why this is the preferred design

The frozen comparison evaluated ten architectures. Only C03 (LLVM/MLIR), C08 (independent Component and restricted emitters), and C09 met all ten hard constraints. C09 scored 476/500, compared with 393 for C08 and 363 for C03, and remained first after removing every scoring axis in turn. All twelve malformed or unsafe negative controls were detected.

C09 has the smallest initial trusted and maintenance surface: one lowering, one independent validator, and replaceable adapters. It preserves the option to introduce LLVM/MLIR later if representative measurements show the direct path cannot meet optimization targets. It also preserves a custom VM as a last resort if measured constrained-host requirements cannot be met by the restricted Core ecosystem.

The executable proof agrees at `42` across the ANVL reference/SSA pipeline, pinned Wasmtime on Windows and Ubuntu/WSL, and pinned SpaceWasm. A 1,000-unit budget stops infinite loops in both tested runtimes. The strict Core artifact has no imports or memory and is 64 bytes. A minimal typed Component wrapper is 207 bytes; the pinned WIT/Canonical-ABI tool path produces a 755-byte proof Component. Rebuilds were byte-identical.

These results select an architecture. They do not establish general backend correctness, representative performance, a second ISA, independent hardware portability, production isolation, flight qualification, or certification.

## Required contracts

The Core emitter may accept only verifier-approved Core SSA. It must be deterministic and must validate its own output with an independently maintained parser/validator. Initial implementation should use exactly pinned `wasm-encoder` and `wasmparser` releases from the same audited wasm-tools release line; upgrades require differential conformance and mutation checks.

Every artifact binds source, semantic graph, Core SSA, target, profile, capability set, accepted Wasm features, imports, memory/table/instance limits, work/deadline policy, producer versions, debug/provenance identity, and predecessor/rollback identity by digest. An OCI package may carry these objects later without changing them.

The Component projection generates versioned WIT from ANVL interfaces, validates the Canonical ABI wrapper, and records its exact Component/WASI/tool versions. Generated adapter memory, reallocators, resources, and host calls are charged to the Component profile. No ambient WASI interface is linked merely because a runtime supports it.

The restricted projection starts with Core 1.0 plus an explicit allowlist. Imports are the exact closure of declared ANVL capabilities. Unknown features, imports, missing memory maxima, excessive module structure, unbounded work, unavailable cancellation/revocation, or unrecognized artifact metadata fail closed. SpaceWasm is one experimental oracle; it conveys no flight or safety claim.

## Tradeoffs

The direct emitter means ANVL initially owns simple Core code generation instead of inheriting LLVM's optimizer and broad target work. That is worthwhile now because it keeps semantic drift visible and the first backend small. The stopping rule is explicit: add an LLVM/MLIR experiment only when representative M2 workloads miss an approved performance, compile-time, code-size, or feature threshold after measured local improvements.

Maintaining two projections adds adapter and profile testing. The alternative—two semantic emitters—would be worse: every language feature could diverge twice. Both projections therefore consume one semantic module or one shared lowering result; projection-only scaffolding cannot redefine values, traps, effects, or ownership.

The restricted profile gives up new Wasm features and convenience imports in exchange for more engines, smaller hosts, stable validation, and clearer authority. Profiles may expand only through explicit feature/capability decisions and compatibility evidence.

In-process Wasm is not a complete security boundary. Spectre research, runtime advisories, and Component blast-zone deferrals require defense in depth: process or stronger isolation where the threat model demands it, plus runtime limits and host-API audits everywhere.

## First production slices after approval

1. Define the versioned M2 target/profile descriptors and artifact envelope fields, with schema-first negative tests.
2. Add a tiny deterministic Core emitter for constants, returns, and checked integer operations using fail-first reference/SSA/backend differential cases.
3. Add independent byte validation, accepted-feature inspection, import closure, structural limits, reproducible-byte checks, and minimized miscompilation regressions.
4. Add the Component/WIT projection as a separately pinned adapter and compare value, `PanicInfo`, host effects, and `inout` outputs.
5. Add the restricted Core host contract with fuel/deadline/revocation/trap tests and a second engine; retain SpaceWasm only as an experimental compatibility target.
6. Expand to a second physical host and a second ISA before raising the portability tier; benchmark distributions before considering LLVM/MLIR or a custom VM.

Each slice begins with a failing conformance or mutation case, lands the minimum implementation, and must keep the reference interpreter and SSA interpreter as independent oracles. Any backend mismatch blocks publication and is minimized into the permanent corpus.

## Approval requested

Approve Decision 0040 as proposed, or reject it with the constraint that should change. Approval authorizes the architecture and the first schema/TDD slice; it does not pre-approve stable ABI, broad WASI authority, native M3 behavior, performance claims, or public-release claims.
