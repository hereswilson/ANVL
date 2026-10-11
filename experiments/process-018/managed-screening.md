# Managed-language and task-lifecycle screening

2026-09-29, PROCESS-018 C1. Source records:
[Go](../../research/languages/go.md), [Java](../../research/languages/java.md),
[C#](../../research/languages/csharp.md), [Kotlin](../../research/languages/kotlin.md),
[Swift](../../research/languages/swift.md).
These are selected mechanisms, not five whole-language deep reviews. No new
ANVL semantics, runtime implementation or foreign execution in this checkpoint.

## Shared worked boundaries

The cases below are source-backed deductions or proposed contract tests, **not
executed results**. A matching host model alone would not validate a foreign
runtime. Preserve each language's real semantics before comparing an ANVL design.

| Boundary | Concrete distinction / independent expected observation | Existing route |
| --- | --- | --- |
| Cleanup failure precedence | Acquire A then B; body raises E; B.close raises EB; A.close raises EA. With ordinary distinct exceptions, Java resource handling retains E and secondary EB/EA; nested C# using/finally propagates EA unless user code records earlier failures. Our earlier actual C++ witness instead reaches termination when destruction throws during unwinding. The common event order does not imply the same final failure. | B5/B6: freeze primary/secondary failure and release-attempt versus successful-release rules. Retain current ANVL completion authority. |
| Optional annotation versus validated input | A newly allocated C# non-nullable-reference array can contain null elements without a diagnostic; Kotlin's Java platform/collection boundary also needs validation. For an ANVL imported required field, missing or malformed data must not become a valid required value merely because generated code says so. | B2/B7/B8: ordinary variants/decoder baseline versus flow notation/generated adapter; same acceptance and diagnosis corpus. |
| Cancellation versus completion | A child performing work without checking cancellation may continue after a request. Java 25 scope closure may wait indefinitely for it; a Kotlin custom suspension or Swift task is not forcibly stopped just by its signature. Separate request, observed cancellation, no-more-effects and completed/joined events. | B5/B6/B7: add bounded uncooperative and delayed-cleanup cases; deadline policy cannot be inferred from a cancel method. |
| Acquire versus deliver | A resource is acquired, then cancellation wins before its value reaches the intended receiver. There must still be one owner responsible for release. Register cleanup at acquisition/transfer, not only after the await returns successfully. | B3/B5/B6: literal owner transitions and exact release observations at each failure point; no duplicate/lost release. |
| Actor isolation versus invariant stability | Start balance 10. Operation A checks that 8 is available, suspends, B withdraws 8, then A resumes and subtracts 8 using its stale check: -6. No simultaneous field access is needed. A valid sequential two-withdrawal contract allows only one success. Conversely A waits for B, which waits for A, can defeat a non-reentrant scheme. | B4/B5: commit before suspension, versioned revalidation or checked phases must preserve the chosen observable contract; no automatic retry of side effects. |
| Memory target versus resource ceiling | A runtime's soft GC target and its accounted bytes differ from a process/host budget. Queues, retained live tasks, foreign allocations and cleanup work remain costs. Our future workload must distinguish allowed live retention from data left after declared completion. | B5/B7/B10: common hard workload bounds plus peak/quiescent observations; do not treat a GC knob as sandbox enforcement. |
| Native output versus deployment equivalence | A .NET AOT build changes dynamic-loading/code-generation availability and carries runtime components. An application that depends on runtime plugins is not the same supported workload after those features are omitted. | B4/B7/B9/B10: bind required capabilities, generic instantiations, dependency/runtime closure and diagnostic artifacts before startup/size comparisons. |

The first row compares exception policies, not language quality. Secondary errors
also consume diagnostic space and need bounds. The actor numbers are our
counterexample derived from suspension semantics, not a bank-system design.
None of the cases shows that one scheduler or memory family wins all workloads.

## Actionable comparisons and gates

| Disposition | Serious alternatives and falsifier | Consumer, prerequisite, acceptance and reopen |
| --- | --- | --- |
| Retain typed boundary checks; compare ergonomics | Explicit variants/handwritten decoder, flow-aware optional notation, generated checked adapter. Missing/null/wrong-kind/oversize input must not bypass the same independent acceptance oracle. | B2/B7/B8 at current data/API consumer; use real log/record fixtures, not a new task per language. Measure total tokens/time to a correct repair after correctness. New optional syntax/interop policy needs approval. Reopen for a boundary bug or measured repair burden. |
| Reuse resource ownership; compare failure reporting | Current ANVL Result/completion baseline, acquisition-scoped cleanup, explicit bounded primary/secondary completion record. Partial construction and both body/cleanup failure traces distinguish them. | B5/B6 before failure/cleanup API freeze. Local Java cleanup and installed-host C# replay are feasibility leads below; choose/register a meaningful probe during B6 deep review. More exception information must not change approved observable results without approval. Reopen on lost failure context or unreleased resources. |
| Defer scheduler selection; strengthen existing task comparison | Sequential owner, bounded messages/structured scope, existing checked-access-phase challenger. Cancellation after acceptance/acquisition, late effects, unresponsive children, re-entry and cycle retention. | Existing B5/M6 consumer and concurrency plan; pin commit/cancel/acknowledgement rules and fair-progress assumptions before prototypes. History/resource checks precede cost. New runtime semantics/formal claims need their gates. Reopen on actual service requirements or protocol failure. |
| Compare complete deployment profiles | Required-capability-preserving baseline versus AOT/specialized and shared implementations. Include dynamic extension requirements and generic code growth; unsupported capability is not a speed result. | B4/B7/B9/B10 before public ABI/deployment claims, using existing native/module work. Freeze toolchain/runtime/SDK closure, corpus and budgets. No backend reversal. Reopen on an actual embedder/plugin consumer or measured distribution cost. |

These are experiment outlines, not frozen preregistrations. B6's current cleanup/
decoder questions must not wait for a future concurrent ANVL runtime merely because
some source examples are concurrent. Conversely a single-thread event simulation
cannot establish scheduler progress, real reclamation or multi-target behavior.

## Feasibility and evidence reuse

Read-only Windows PATH query returned java/javac in
`C:\Program Files\Eclipse Adoptium\jdk-11.0.32.101-hotspot\bin` and dotnet in
`C:\Program Files\dotnet`. Directory spelling is not executable version
verification. Current host reports PowerShell 7.6.6, .NET 10.0.12, X64;
pwsh.exe SHA256
`bfb46af89433268872ddb43d1ca7a3f433452ee91ed356a9786940f90118e285`.
No Go, Kotlin or Swift executable was returned by that PATH query; this is not
a machine-wide absence claim. No compiler, package or runtime was installed.

Before local replay, pin actual javac/java and C# compiler/runtime identities and
source, compile normal/partial/failing-cleanup fixtures, and freeze event and
exception oracles plus an omitted-cleanup fault. Pick numerical compile/runtime/
memory/output budgets before execution; do not retroactively call this outline
preregistered. Java 11 can inform longstanding cleanup semantics, not JDK 25
preview scope behavior. Dotnet presence does not prove an SDK or AOT workload.

Reuse the [C++ witness](systems-screening.md), dated memory/access research and
[concurrency comparison](../memory-model-001/concurrency-comparison-plan.md) at
their actual scopes. No unrelated ANVL test rerun is counted as new lifecycle
evidence. C3 must select and execute the feasible discriminating work after the
common contract/oracle is frozen.

## Source-access and interpretation limits

Java JEP 505/491 retrieval/find attempts supplied no usable body; use the accessible
SE 25 API for the narrower preview/cancellation finding, not search snippets for a
current pinning/performance claim. The old Kotlin cancellation URL was empty and
its old raw topic path failed; an upstream redirect led to the current official
guide. Swift rendered book pages exposed only shells; official raw sources were
read instead. The Go GC guide expressly retains a Go 1.19 implementation scope.

Historical sources, rolling docs, language rules, preview APIs and library/runtime
contracts are different evidence classes. No whole-platform parity, independent
review, universal optimum, new feature qualification or fresh performance result.
The campaign now has 26/50 C1 records; ten deeper batch reviews and full
interaction/development reconciliation remain open.

