# C#

Catalogued 2026-09-29 from earlier inventory/routing work. Deepened 2026-09-29:
nullable boundaries, cleanup precedence and AOT deployment constraints.
F10/F11/F12/F15/F16/F20/F23/F25/F29/F33; B2/B4/B5/B6/B7/B10.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Primary evidence and contrary limits

[Nullable reference types](https://learn.microsoft.com/en-us/dotnet/csharp/fundamentals/null-safety/nullable-reference-types),
rolling Microsoft documentation, describes compile-time flow analysis/warnings,
not different runtime reference types or automatic input checks. The selected
pitfalls include default struct reference fields and uninitialized reference-array
elements that can be null without a warning. Useful annotations therefore do not
establish a decoder's trust boundary or definite initialization on every path.

The rolling [statement specification](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/language-specification/statements),
selected 13.10.6, 13.11 and 13.14, connects using to finally-based disposal.
An escaping exception in finally replaces the exception already being propagated.
This differs from Java's resource-suppression policy and C++'s double-exception
termination. Do not equate superficially similar scope cleanup with the same
failure contract. Async disposal is a distinct path, not qualified by synchronous
examples; the rolling spec also includes newer facilities outside this screening.

[Native AOT overview](https://learn.microsoft.com/en-us/dotnet/core/deploying/native-aot/),
page dated 2026-01-08 when inspected, identifies deployment constraints: no dynamic
assembly loading/runtime code generation, trimming restrictions and bundled runtime
libraries. Generic value-type specialization can increase artifact size. A native
binary is not synonymous with no runtime, universal library compatibility or
minimal footprint. No target table, library compatibility or actual .NET AOT
build was qualified here.

Strength: approachable flow diagnostics, scoped cleanup and a managed-to-native
deployment option. Costs: analysis gaps, competing failure policies and a changed
dynamic-feature/deployment contract. These are specific limits, not a rejection of
managed programming or evidence that one memory architecture fits every workload.
Backward-compatibility/historical adoption causes and CLR implementation internals
were not researched; do not invent them from current documentation.

## Overlap, hypothesis and development route

[Kotlin](kotlin.md)/[TypeScript](typescript.md)/[Gleam](gleam.md) inform optional
values and validated boundaries; [Java](java.md)/[C++](cpp.md) inform resource
composition. Our hypothesis: a checked adapter plus clear diagnostics can provide
convenience without trusting annotations as validation. Compare ordinary explicit
variants/decoders, flow-aware notation and a generated checked adapter on identical
missing/null/malformed inputs; preserve required versus optional meaning.

The [shared dossier](../../experiments/process-018/managed-screening.md) owns
worked falsifiers. PowerShell 7.6.6 on .NET 10.0.12 is available and dotnet is on
Windows PATH; this is not an SDK, Roslyn capability or AOT-toolchain qualification.
B6 can evaluate a small installed-host C# cleanup replay after pinning its actual
compiler, source and limits. No C# witness or AOT build ran in this screening.

**Reuse boundary/diagnostic lessons; compare scoped cleanup and deployment
profiles; retain explicit accepted ANVL contracts.** PROCESS-018 owns screening;
B2/B7 before decoder/host claims, B4/B6 before failure/API freeze, B5 for async
lifetime, B10/M3 for emitted-code/runtime closure. Measure total repair work,
resource history and end-to-end startup/size only on equal supported contracts.
New null, exception, async or backend semantics and dependencies need approval.
Reopen on a real foreign consumer, lost primary error or required dynamic feature.
AI can generate code but cannot waive runtime validation or hide stripped features.

## Orleans ecosystem comparison

The October 1 [Orleans comparison](../../experiments/process-018/ecosystem-comparison.md#microsoft-orleans)
adds a library/runtime perspective on actor interleaving, explicit persistence
and recovery, routed to existing B5/B6/B7/B9 gates. It is not C# language-level
durability, source-task support or an executed .NET trial. The shared dossier owns
the sources and unrun history/failure comparisons.

## B7 follow-through — 2026-09-29

[The host-boundary review](../../experiments/process-018/host-boundary-review.md)
adds selected official native-interop guidance on explicit generated declarations,
resource handles, encoding and bool-width mapping. This is source research, not
a C# runtime/AOT experiment. Three Rust owned-decoder forms test the shared
validation hypothesis: reusing a bounded checked plan avoids repeated schema work
without a consistent win over handwritten decoding. Generated source and dynamic
reflection were not executed. Prefer explicit/library boundaries; B6/B7/B9 must
compare actual generated bindings and deployment closure when a foreign consumer
justifies them, with malformed schema, lifetime and denied-authority controls.

## 2026-10-12 check

No corrections. [C# 14](https://learn.microsoft.com/en-us/dotnet/csharp/whats-new/csharp-14)
with .NET 10 is the released baseline (extension members, `field`-backed
properties, null-conditional assignment). [C# 15](https://learn.microsoft.com/en-us/dotnet/csharp/whats-new/csharp-15)
is a preview needing the .NET 11 preview SDK: union types with exhaustive
switches, `closed` hierarchies, labeled `break`/`continue` and memory-safety
changes. The matrix notes these as preview only. The nullable, cleanup and AOT
statements above were not re-fetched in this check.
