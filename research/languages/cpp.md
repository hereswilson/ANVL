# C++

Catalogued 2026-09-29 from the 2026-09-06 inventory/2026-09-25 routing review.
Deepened 2026-09-29: scoped ownership, partial construction, constraints and staging.
F12/F15/F19/F20/F22/F23/F24/F28; B3/B4/B5/B6/B7/B8/B10. Selected questions only.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Primary evidence and contrary limits

The rolling working draft's [stack unwinding](https://eel.is/c++draft/except.ctor)
specifies reverse completion-order destruction and cleanup of completed subobjects
when non-delegating construction fails. A complete object's destructor does not
stand in for all partial-construction cleanup. The separate
[termination rules](https://eel.is/c++draft/except.terminate) include throwing
during exception-driven destruction; some other terminal paths leave whether/how
much unwinding occurs implementation-defined. Do not promise cleanup on every
process-exit path or let exceptions escape an unqualified foreign boundary.

[Atomic constraints](https://eel.is/c++draft/temp.constr.atomic) use expression
origin and parameter mapping, not general logical-equivalence solving. The draft
contains functionally-equivalent/identity-sensitive and changing-satisfaction
cases that need no diagnostic. This is contrary evidence for assuming constrained
generics automatically produce simple, stable API evolution. No general concept/
overload conformance trial is claimed. The rolling draft includes later proposals;
our executable witness uses established C++20 mechanisms, not its entire surface.

[GCC 13.3 limits](https://gcc.gnu.org/onlinedocs/gcc-13.3.0/gcc/C_002b_002b-Dialect-Options.html)
separately cover constexpr depth, iterations, operations and a cache-depth tradeoff.
[Clang's interpreter design](https://clang.llvm.org/docs/ConstantInterpreter.html),
rolling implementation documentation, distinguishes directly evaluated one-use
expressions from reusable function bytecode. Rechecked as a proportionality lesson,
not a measured ANVL speedup or permission to add general compile-time execution.

[Stroustrup's 2012 overview](https://www.stroustrup.com/ETAPS12-corrected.pdf),
sections 7-8, explains scoped resource handles and ownership transfer through move
operations. Memory is one resource among files/locks/etc. This is historical design
rationale, not a modern benchmark or code template copied into ANVL. Cheap ownership
transfer does not make arbitrary aliases safe or undo prior state changes.

## Executed witness, overlap and route

The [shared registration/results](../../experiments/process-018/systems-screening.md)
records four C++20 cases at O0/O2 under installed Ubuntu G++ 13.3.0: normal and
partial cleanup, unique_ptr ownership transfer, and cleanup without rollback.
The missing-cleanup fault failed its literal oracle; double exception reached the
controlled terminate handler; a five-iteration constexpr failed limit 4 and passed
32. Launcher/diagnostic-matcher failures are retained, not hidden behavioral retries.
This is finite C++ evidence, not an ANVL implementation or cost comparison.

[Rust](rust.md)/[Zig](zig.md) ownership/cleanup, [Eiffel](eiffel.md) behavioral
contracts and [OCaml](ocaml.md) abstraction share consumer questions but differ in
guarantees. Reuse [access research](../../experiments/access-model-001/research.json)
and [constant research](../../experiments/constant-engine-001/research.json),
preserving their dated boundaries. General cancellation, coroutines, full object
lifetimes, concurrency, modules, ABI stability and compile/code growth are untested.

Our hypothesis: acquisition-bound cleanup with explicit transfer can remove
repeated manual release logic while preserving ANVL's observable completion policy.
Compare manual Result/cleanup, scoped owners and a checked cleanup plan on the same
consumer; add partial acquisition, callback escape, release failure and cancellation
only where supported. Independent event traces precede cost/ergonomic measurements.
Compare specialized versus shared implementations before promising zero overhead.

**Reuse resource/limit lessons; compare generic/cleanup ergonomics; defer new
destructors, exceptions and unrestricted staging.** PROCESS-018 owns screening;
B3/B5/B6 before callable/cleanup ABI freeze, B4 before generic/public API commitments,
B7 for foreign unwind containment, B8 for diagnostics and B10 for cost/lowering.
Freeze equal workload, identities and budgets; reject semantic mismatches before
timing. New semantics/dependencies retain approval gates. Reopen on a real consumer,
missed resource trace or measured specialization/diagnostic bottleneck, not popularity.

## 2026-10-12 check

No corrections; the C++20/23 scope above stands. Status added: WG21 completed
C++26 technical work in March 2026 and sent it for its international approval
ballot ([Sutter trip report](https://herbsutter.com/2026/03/29/c26-is-done-trip-report-march-2026-iso-c-standards-meeting-london-croydon-uk/));
ISO publication was not verified. C++26 adds contract assertions (P2900R14),
static reflection (P2996R13), erroneous behaviour for uninitialized reads
(P2795R5), std::execution (P2300R10), a hardened standard library (P3471R4)
and std::inplace_vector (P0843R14) ([cppreference](https://en.cppreference.com/w/cpp/compiler_support/26)).
Pattern matching is not in C++26. [GCC 16.1](https://isocpp.org/blog/2026/04/gcc-16.1)
implements reflection (behind -freflection) and contracts. The draft-text
caution above now applies to these C++26 clauses; matrix support levels remain
C++23-scoped. No C++ was executed in this check.
