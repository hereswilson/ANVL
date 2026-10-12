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

On 2026-09-29 the page distinguished new Zig-compiler nightlies from alpha4
platform examples and marked practical platform-defined concurrent scheduling
incomplete. (2026-10-12: its markdown source no longer mentions alpha4 or
nightlies; it still says some pieces needed for platform-implemented concurrent
scheduling "haven't been built yet". The alpha4 release notes and the
nightlies repository now carry the old/new compiler split.) Those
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

## 2026-10-12 check

An earlier same-day attempt was blocked by HTTP 429; this check replaced it.
Sources read: the new-compiler mini tutorial and the `docs/langref` markdown on
the roc-lang/roc main branch (platforms, static dispatch, functions, errors,
loops, statements, types, lists, dictionaries and sets, records, tag unions,
tuples, pattern matching, operators, modules, iterators, compile-time,
numbers), the FAQ, the old-compiler abilities page, the roc and nightlies
release pages (newest nightly `nightly-2026-10-11-7d256b9`), and the author's
July 2026 rewrite post. No execution.

- Correction: the platforms paragraph above (alpha4/nightly wording no longer
  in the page source). All other statements here were confirmed: one platform
  per application, host-supplied I/O, entry and allocation, identical platform
  version and content hash, foreign calls only through the platform.
- Status split. (a) Old Rust compiler, last release alpha4-rolling: abilities
  (Eq, Hash, Inspect, Encoding, Decoding; auto-derived for records and tags,
  opt-in for opaque types), `Result` with `?`, effectful `!` functions since
  alpha2. (b) New Zig compiler, reported at feature parity with the old one
  since July 2026 but unreleased; documented (not executed here): static
  dispatch (methods on nominal types, `where` clauses satisfied structurally,
  compiler-derived `is_eq`/`to_hash`/encoders),
  inferred purity with `->`/`=>`, `Try` with `?`, `var`, `for`, `while`,
  `break`, guaranteed tail calls. (c) Marked not implemented yet: `continue`,
  the `[...]` subscript operator, alias modules, `..[]` tag syntax, purity
  warnings (currently errors), practical concurrent scheduling; 0.1.0 is
  planned for later in 2026. Module params are not described in the current
  langref; whether the new compiler keeps them was not established.
- Stale page: `roc-lang.org/tutorial` still teaches Task-era syntax (`!` as
  `Task.await` sugar, basic-cli 0.12.0), older than both compilers' current
  docs; it was not used as evidence.
