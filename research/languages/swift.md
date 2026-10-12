# Swift

Catalogued 2026-09-29 from earlier inventory/routing work. Deepened 2026-09-29:
actor reentrancy, cancellation and closure ownership.
F12/F19/F20/F21/F25/F26; B3/B4/B5/B6/B7/B10. Selected questions only.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Primary evidence and contrary limits

[SE-0306 actors](https://raw.githubusercontent.com/swiftlang/swift-evolution/main/proposals/0306-actors.md)
is marked implemented in Swift 5.5 and retains historical proposal material.
Selected isolation/reentrancy/alternatives sections explain that suspended actor
operations allow other work to run. State assumptions can become false across
await even without concurrent access to the actor. Non-reentrancy instead risks
cyclic-wait deadlock and blocked useful work; actor execution is not a blanket FIFO
promise. The design rationale is useful contrary evidence, not a current compiler
conformance or full Swift concurrency claim.

The rolling book's [concurrency source](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/Concurrency.md)
documents cooperative cancellation: a handler can run while the task still runs.
A cancellation request is not a joined child or an atomic transaction. Selected
[ARC source](https://raw.githubusercontent.com/swiftlang/swift-book/main/TSPL.docc/LanguageGuide/AutomaticReferenceCounting.md)
shows an object/closure reference cycle and weak/unowned capture choices.
Automatic reference counting does not remove every cycle or lifetime decision.
These observations complement, rather than settle, ANVL's memory-family comparison.

Rendered book URLs returned only documentation shells; official raw book sources
were readable. Rolling source includes historical examples and editorial material;
pin a compiler/language mode and actual accepted program before execution. No
Swift command was returned by the checked Windows PATH query; no install/execution.
Protocols, C/Objective-C interop, optimizer behavior and later isolation changes
are not completely reviewed here. Adoption causation is not inferred.

## Overlap, hypothesis and development route

[Pony](pony.md), [Erlang](erlang.md), [Rust](rust.md) and [Kotlin](kotlin.md)
address overlapping isolation/resource goals with different contracts. Our
hypothesis: marking state-validity boundaries and checking short commit phases can
improve repairs without forcing every application into non-reentrant actors.
Compare a simple sequential owner, bounded message ownership and the existing
checked-access-phase challenger; synchronous invariant updates versus versioned
revalidation are candidate techniques, not approved ANVL semantics.

The [shared dossier](../../experiments/process-018/managed-screening.md) supplies
an overspend interleaving and A-to-B-to-A wait-cycle falsifier. The existing
[concurrency plan](../../experiments/memory-model-001/concurrency-comparison-plan.md)
must test histories, completion, queue capacity and capture retention, not only
data races or final values. Measure annotation/repair effort, latency and peak/
quiescent resources after common-contract acceptance; simulations are not a Swift
runtime or portable weak-memory result.

**Reuse isolation/ownership distinctions; compare explicit state phases; defer
a mandatory actor/ARC model.** PROCESS-018 owns screening; B3/B4 before escaping
callable/protocol interfaces, B5/M6 before shared/task publication, B6/B7 before
cancel/foreign callback lifetime claims and B10 before cost/lowering promises.
New source isolation, scheduler, memory semantics or dependencies need approval.
Reopen on a concrete actor/closure consumer, invariant failure, cycle retention
or measured benefit. AI may suggest revalidation but must not invent permission,
retry side effects, or treat data-race freedom as application-level atomicity.

## 2026-10-12 check

No corrections to the statements above. [Swift 6.4](https://www.swift.org/blog/swift-6.4-released/)
(released 2026-09-15) is the current release and the book main declares 6.4.
Relevant later additions not covered by this note's selected questions: async
calls in `defer` (SE-0493), task cancellation shields (SE-0504), noncopyable
`UniqueArray`/`UniqueBox` and noncopyable `Equatable`/`Comparable`/`Hashable`
(SE-0527, SE-0517, SE-0499). They do not change the actor-reentrancy,
cooperative-cancellation or ARC-cycle findings; matrix details record them.
No Swift execution.
