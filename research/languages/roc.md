# Roc

C1 selected-mechanism screening: 2026-09-29. Selected official rolling-main
platform design documentation; no Roc compiler, host or sandbox execution.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Sources, strengths and limits

[Platforms](https://www.roc-lang.org/docs/main/langref/platforms/), application,
scope, security, host and summary sections: one application selects one platform;
the host supplies I/O, entry control and allocation. Platform-using packages must
declare the identical platform version/content hash. Foreign operations also go
through that boundary. This makes required facilities explicit, but gives the
host substantial trust and responsibility.

The page distinguishes new Zig-compiler nightlies from alpha4 platform examples
and marks practical platform-defined concurrent scheduling incomplete. Those
examples cannot be mixed into one stable implementation claim. Its memory/
performance illustrations are design motivation, not matched measurements.

**Boundary/inference:** excluding an operation from the API can prevent its
ordinary source use; a faulty or malicious native host is not thereby contained.
Exact platform identity is not proof of host authenticity, compatibility,
least authority or termination. Different domains may need different profiles.

## ANVL hypothesis and overlap

F22/F24/F30/F33; B7/B9/B10, P07. Reuse
[portable contract](../../experiments/portable-contract-001/README.md),
[shared screening](../../experiments/process-018/actor-host-screening.md),
HC-CAPABILITY-SEMANTICS and RI-SAFE-EXTENSIONS. C ABI, WebAssembly containment
and explicit effects are complementary boundaries, not interchangeable claims.
Accepted Rust/direct-LLVM and versioned ANVL profiles remain the baseline.

**Hypothesis:** a narrow host interface with explicit requirements and exact
artifact binding can provide useful portability while preserving optional
domain-specific adapters. Compare direct calls through a checked narrow adapter,
explicit platform injection and a separately isolated host where actually
supported. Run the same pure computation and permitted effect sequence; seed a
missing API, denied grant, stale adapter identity and post-close callback.
Include a legitimate adapter replacement so an exact-pin check is not mistaken
for a general compatibility rule.

**Disposition/owner:** reuse B7 host/profile and B9 package-evolution work;
B10 audits the full trusted path. Prerequisites: host contract, version/identity
policy, independent effect log and declared lifetime/authority. Accept equal
results and only permitted effects, no lifetime escape; measure adaptation,
startup and deployment costs afterward. ABI/profile changes, downloads and
new runtime dependencies need existing gates. Reopen on a second real host
consumer, denied-operation bypass, incompatible profile or measured deployment cost.

## Remaining evidence

The existing metadata checker proves bounded byte bindings, not execution
authorization or sandboxing. Current host/receipt tests are feasible C3 inputs;
a same-language adapter simulation is not Roc execution or cross-target
qualification. The new compiler/alpha4 interface and scheduling maturity need
a pinned source/build review before a direct Roc comparison.
