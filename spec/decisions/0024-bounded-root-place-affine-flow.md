# Decision 0024: bounded root-place affine flow

- Status: accepted
- Date: 2026-08-15
- Scope: M1B-006 Copy classification, explicit ownership transfer, definite
  initialization, control-flow joins, and private cleanup facts
- Core source semantics changed: yes, by clarifying one contradictory assignment
  rule and filling the diagnostic and flow gaps listed below
- Experiment: `affine-flow-001`
- Owner authorization: repository owner `hereswilson` approved the revised
  decision on 2026-08-15

## Proposed outcome

Use a forward must-analysis over whole local roots for Core-0. Each reachable
program point records only whether a root is initialized, mutable, and Copy,
plus declaration-completion order needed to derive private cleanup facts. A
join considers only reachable predecessors and reports a root initialized only
when every such predecessor reports it initialized.

This deliberately does not introduce projection move paths, SSA ownership
tokens, path predicates, event-sourced state, public ownership state, or a new
dependency. Core-0 forbids partial moves, so those representations add no
accepted behavior in the frozen corpus. They remain replaceable private
implementation options if a recorded trigger supplies contrary evidence.

## Exact authority repair

If accepted, this decision authorizes the following changes and no broader
ones.

1. Amend EXP-002 so a whole mutable local is an assignment target whether it
   is initialized or moved. Evaluate the right-hand side first; if the old
   affine value is initialized, drop it before storing the new value; if it is
   moved, store without an old-value drop. Assignment through a projection
   still requires an initialized mutable root. This resolves EXP-002's current
   conflict with LIFE-001, which already permits reassignment after a move.
2. Add stable error `O4007 invalid_assignment_target` for assignment to `let`,
   a `read` or `take` parameter, or another non-mutable target. O4001 remains
   use-after-take/uninitialized use; O4006 remains a forbidden partial move.
3. In a generic body, treat an unconstrained type parameter as potentially
   affine. At a concrete call site, the instantiated type's exact Copy status
   decides whether `take` preserves or deinitializes the caller's root. Type
   aliases do not alter Copy status, recursive classification fails closed
   under the existing type-depth and checking-operation limits, and only the
   types already listed by OWN-001 derive Copy.
4. Define owning positions as binding initializers, assignment right-hand
   sides, returns, value-carrying `break`, `take`-parameter arguments, stored
   aggregate or variant fields, and by-value affine pattern bindings. A named
   affine root in one of those positions requires explicit `take`; a named
   projection fails O4006 before changing state; a fresh temporary transfers
   without a marker. Read/default-parameter, operator, condition, index,
   projection-test, and non-consuming-pattern contexts do not transfer.
5. Analyze `if`, `match`, short-circuit operators, loops, `break`, `continue`,
   `return`, and `never` with reachability-aware must joins. Terminated paths
   do not join. A short-circuit right operand and a possibly zero-trip loop body
   are optional paths. Iterate loops to a finite fixed point and fail closed
   with existing T3007 checking-operation limits rather than accepting a
   partial result.
6. For an affine named `match` scrutinee, `take` transfers the whole root into
   a private match temporary before tests. Failed patterns and guards do not
   move components. Only the selected arm receives its by-value bindings; the
   temporary retains and later cleans up any unbound remainder. Pattern syntax
   and partial moves are unchanged.
7. Derive crate-private cleanup facts in reverse declaration-completion order.
   Omit transferred roots and insert a replacement drop after successful RHS
   evaluation but before the new store. Runtime cleanup execution remains M1C
   work, and these facts are not a public TSG, interface, cache, or protocol
   format.

Primary errors continue to suppress ownership cascades. All new paths remain
subject to existing diagnostic, explanation, response-byte, type-depth, and
checking-operation limits.

## Evidence and selection

The experiment froze ten hard constraints, six algorithms, 32 shared cases,
16 adversarial holdouts, 16 one-to-one mutations, eight research strata, cost
proxies, validity limits, and the owner gate before writing a result. Its
research matrix contains 28 primary, official, archival, or local sources and
ten contrary findings.

Five candidate capability representations execute every frozen observation:
whole-root forward must-analysis, Rust-style projection move paths, SSA
ownership tokens, path-sensitive symbolic ownership, and root event sourcing.
They are abstract representations over common Core-0 transitions, not five
production compiler implementations. Syntax-local last-use inference passes
only 25 of 32 cases and violates explicit `take`, flow-join, cleanup,
diagnostic-precedence, and fail-closed-limit constraints.

Whole-root forward must-analysis is selected because it ties every
hard-passing richer candidate on behavior while using the fewest state kinds,
branches, modeled transfer/join operations, invalidation facts, and phase
dependencies. Rust's production move-path analysis is important precedent,
but its projection forest supports partial moves that Core-0 expressly
forbids. Swift's explicit consuming conventions support visible ownership
transfer; Move's abilities support structural resource constraints; C#,
Java, and Kotlin supply mature definite-assignment and control-flow precedent.
None of those systems alone is authority for ANVL's composition.

A pre-owner-gate adversarial review found that the first candidate and
mutation reports replayed declared outcomes rather than executable
transitions. The readiness conclusion was withdrawn. A recorded amendment
preserved the original manifest, protocol, cases, and holdouts byte for byte,
then replaced those tables with shared root-state operations, computed joins,
executed rule mutations, and per-case trace hashes. The strengthened checker
cannot pass on declared pass/fail rows.

A separately written dependency-free explorer checked two affine roots
through read, take, assignment, drop, and scope-close sequences to depth six:
13,416 transitions and 6,121 reachable states produced no modeled
initialization, double-terminal, replacement-order, or must-join violation.
It also closed 1,677 intermediate states and found every generated affine
value had exactly one terminal move or drop. Reversing candidate and case
input order preserved the normalized result. All sixteen seeded rule changes
were detected by independently mapped holdouts. Twenty-one local timing
samples characterize only the experiment scripts, not compiler performance.

## Implementation seam and validation

M1B-006 may add a crate-private `crates/anvl-type/src/ownership.rs` model keyed
by stable local-root identity. It may expose only existing checked semantic
observations, the stable diagnostics above, acceptance/rejection, and private
cleanup facts to later compiler stages. It must not serialize its map or make
its representation normative.

Production promotion still requires fail-first Rust tests, portable
conformance cases, a separately written standard-library-only semantic oracle,
mutation and metamorphic checks, deterministic limit tests, representative
measurements, and the complete Windows plus locked/offline Ubuntu/WSL gates.
Owner approval selects the rules and private seam; it does not waive those
implementation gates.

## Alternatives not selected

- Rust-style projection move paths retain value if partial moves or detailed
  subplace diagnostics arrive, but add a forest and invalidation logic before
  either is permitted.
- SSA ownership tokens align with later lowering but prematurely bind source
  checking to M1C/M1D representation decisions.
- Path-sensitive symbolic facts can accept more programs, but Core-0's frozen
  conservative joins neither require nor expose that precision.
- Event sourcing preserves an explanation trail but duplicates facts that can
  currently be derived from source spans and root transitions.
- Syntax-local last-use inference is smaller, but changes explicit-transfer
  semantics and is unsound for the frozen control-flow and cleanup cases.

## Migration, rollback, and revisit triggers

The root-state representation is private and function-local. A later checker
may replace it behind identical source acceptance, diagnostics, limits, Copy
classification, and cleanup observations. Rollback disables M1B-006 promotion
and returns to the prior type-only implementation; no serialized ownership
format requires migration.

Reopen this decision when a representative Core-0 program cannot be expressed
or diagnosed with whole-root state; M1B-007 needs persistent projection
identity that cannot remain an adapter over roots; independent semantics,
mechanization, fuzzing, or production tests find a flow or cleanup
counterexample; representative measurements miss declared budgets; human or
multi-agent evaluation shows unacceptable explicit-marker or repair behavior;
partial moves or first-class references are proposed; or a simpler design
preserves every observation.

The evidence is bounded and one-agent-authored. The alternative rows are
executable capability models with disclosed ordinal representation costs, not
six independently optimized compilers. The evidence is not a proof of the
production checker, unbounded programs, runtime destruction, user-destructor
behavior, access aliasing, heap identity, FFI, concurrency, usability, or
optimized performance. Those exclusions cannot be inferred as approved.
