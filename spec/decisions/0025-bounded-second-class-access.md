# Decision 0025: bounded second-class access

- Status: accepted
- Date: 2026-08-15
- Scope: M1B-007 `read`/`inout` calls, projection overlap, subordinate
  reborrowing, non-consuming match bindings, access diagnostics, and private
  access facts
- Core source semantics changed: yes, by resolving the access and fixed-array
  gaps listed below
- Experiment: `access-model-001`
- Owner authorization: repository owner `hereswilson` approved the revised
  decision on 2026-08-15

## Proposed outcome

Use a function-local stack of short-lived access frames over normalized places.
Each frame contains only a shared or exclusive mode, a root-plus-projection
place, source cause, optional parent capability, and release action. Accesses
exist for the exact call or selected match-arm boundary and never become Core-0
values, checked types, lifetime parameters, stored references, or public graph
nodes.

The production implementation should start with a compact active-access vector
and structural segment comparison. The experiment's
`call_frame_place_trie` name describes the logical candidate family, not a
requirement to allocate a trie. A trie or other index is justified only if
production measurements show the simple representation is inadequate behind
identical source behavior.

This decision adds no runtime exclusivity fallback, reference syntax, lifetime
inference, partial move, closure capture, concurrency, unsafe code, FFI,
public access format, or M1B-008 effect behavior.

## Owner choices

The approved revision accepts all six choices as one coherent rule set.

| Variable | Proposed choice | Principal tradeoff |
| --- | --- | --- |
| V01 fixed indices | Unequal known in-bounds fixed-array indices are disjoint; an unknown index never proves disjointness by itself. | Accepts common split-element calls without symbolic arithmetic, while runtime indices remain conservatively rejected when no later segment proves separation. |
| V02 indexed reservation | Evaluate the base/place and index exactly once, perform the bounds check, then reserve the successfully resolved place. | Matches ARR-001 and avoids speculative root locking; earlier argument reservations remain active during designation, so their conflicts are still caught. |
| V03 Copy `read` | Every parameter-mode `read`, including one over a Copy value, remains a shared access for the full call. Ordinary reads inside the callee may copy Copy values. | Uniform access behavior avoids hidden large snapshots and generic-instantiation differences, but conservatively rejects simultaneous `read`/`inout` aliasing unless the caller first makes an explicit owned copy. |
| V04 mutation code | O4003 diagnoses every mutation or exclusive reborrow through a well-typed `read` capability; O4007 covers other invalid assignment or `inout` targets. | Gives both existing codes one causal repair instead of a root-versus-projection special case. |
| V05 affine consume/escape code | O4005 diagnoses taking, returning, storing, widening, or passing to a `take` position an affine value derived through `read` or `inout`. | One access-boundary code replaces several context-specific codes; ordinary O4002/O4006 still apply when no access capability is involved. |
| V06 index typing/static key | A fixed-array index is contextually checked as `usize`; only successful evaluation by the existing bounded const-safe expression rules creates a known canonical index key. | Reuses one target-aware evaluator and rejects negative/lossy implicit conversions, at the cost of conservatively overlapping runtime-dependent indices. |

## Exact authority repair

If accepted, this decision authorizes the following changes and no broader
ones.

### Normalized places and fixed-array indices

1. A private place is one stable local or parameter root followed by zero or
   more existing field or fixed-array index projections. Type aliases do not
   change place identity. Tuple, record, or variant substructure participates
   only where existing Core-0 syntax or pattern binding already denotes it;
   this decision adds no projection syntax.
2. A fixed-array index expression is expected to have type `usize`.
   Unsuffixed integer literals may therefore infer `usize`; another explicit
   integer type is T3001 and is not implicitly widened, narrowed, or
   sign-checked into an index.
3. Static-key derivation uses the same CST-002 const-safe expression subset,
   target model, canonical unsigned value, and deterministic checking limits
   as the existing constant engine. A successful in-bounds result produces
   `known(value)`. A well-typed runtime-dependent expression produces
   `unknown`. Failure or ineligibility during this optional classification adds
   no const-only K610x diagnostic; the expression remains an ordinary runtime
   expression and the key is `unknown`. A known out-of-bounds result follows
   ARR-001 and panics `Bounds`
   before an access is established. Static-key work is charged to existing
   checking-operation limits; exhaustion is T3007 with no partial accepted
   result.
4. Place overlap is symmetric and independent of host addresses. Different
   roots are disjoint. Equal paths and ancestor/descendant paths overlap. At
   aligned depths, unequal field identities or unequal known index values
   prove disjointness. An unknown index does not itself prove equality or
   inequality, so comparison continues: a later unequal field or known index
   may still prove `a[i].left` disjoint from `a[j].right`. If no segment proves
   separation, the places overlap.

### Calls, access duration, and failure

5. Evaluate the callee and then every argument left-to-right exactly once.
   Earlier established access reservations remain active while later ordinary
   values, bases, indices, and bounds checks evaluate.
6. For a `read`/`inout` place argument, first evaluate and validate the place.
   Designating a local root or projection identifies storage but does not read
   its stored value; value-producing base or index subexpressions retain their
   ordinary reads and effects.
   `inout` requires an initialized mutable owned place or a valid subordinate
   exclusive capability. After successful designation, reserve the resolved
   place and compare it with active independent accesses. The reservation
   remains through all later arguments and the call, then releases in reverse
   establishment order.
7. If designation, bounds checking, a later argument, or the call fails or
   panics, no not-yet-established reservation exists, all established
   reservations release, owned temporaries clean up under Decision 0024, and
   the failed call does not execute. This is private operational ordering, not
   a runtime access object.
8. Every parameter-mode `read` place establishes a shared caller access for the
   full call, whether its concrete value is Copy or affine. Inside the callee,
   an ordinary read of a Copy parameter may produce an owned copy under
   OWN-002. Physical copying, borrowing, or register passing is permitted only
   when it preserves this source-level access behavior. A caller that needs an
   old Copy value while mutating the original must first create an explicit
   owned copy and pass that disjoint root.
9. Copy classification does not change call-site access duration. An
   unconstrained generic parameter therefore has the same overlap behavior at
   every instantiation. This decision adds no Copy constraint syntax or
   specialization rule. A fresh affine read temporary remains owned and live
   through the call, then is cleaned up.

### Subordinate access and permissions

10. A nested access derived from a `read` or `inout` parameter carries private
    parent provenance. A shared parent can derive only shared accesses inside
    its footprint. An exclusive parent can derive shared or exclusive child
    accesses inside its footprint; its overlapping portion is suspended until
    all children release. Children from one parent are compared with one
    another under the ordinary overlap relation. Independent accesses must
    also respect suspended ancestors, and restoration occurs only when it
    cannot conflict.
11. A child cannot widen from `p.left` to `p`, outlive the nested operation,
    be stored or returned as an access, or transfer an affine referent. These
    rules permit nested calls and split sibling projections without creating
    first-class references or lifetime syntax.
12. `read` permits observation and Copy production but not assignment,
    exclusive reborrow, or affine transfer. `inout` permits observation,
    assignment, and subordinate access within its footprint but not taking or
    escaping an affine referent. Assignment through `inout` uses EXP-002's
    right-side-first replacement and directly changes the caller's value.

### Match bindings

13. Pattern tests are instantaneous reads. After a non-consuming pattern
    succeeds, each by-read binding establishes a shared access to its exact
    source projection for the attempted guard. A false or failed guard
    releases those bindings before the next arm. For the selected arm, the
    same bindings remain active through its body and release on every normal,
    return, break, failure, or panic exit.
14. Unselected arms establish no access. A wildcard without a binding creates
    no persistent access. Sibling projections follow the ordinary overlap
    relation, and a fresh scrutinee temporary remains alive until its selected
    arm releases. Consuming match remains Decision 0024 ownership behavior and
    is not reinterpreted as access.

### Diagnostics, limits, and public boundary

15. Primary syntax, resolution, type, pattern, initialization, and invalid-mode
    failures suppress dependent access diagnostics. For access-capability
    errors, O4003 and O4005 precede general O4002, O4006, and O4007. A valid
    later access conflicting with an earlier active access emits one O4004 at
    the earliest later source position, with the prior and later modes, spans,
    and source-shaped normalized places as causal facts. Candidate-private
    frame or trie structure is not exposed.
16. Place normalization, overlap comparisons, begin/release, reborrow,
    restoration, diagnostics, and explanations consume existing deterministic
    operation, depth, count, and byte budgets. T3007 rejects the build and
    discards partial access facts on exhaustion. Body edits invalidate only
    the function; a callee mode or relevant concrete-type change also
    invalidates callers that depend on it.
17. M1B-007 may retain crate-private begin, release, mutation, source-place,
    and parent-capability facts for M1C validation. ACC-004's later semantic
    graph must represent the stable fact that mutation or `inout` occurred,
    not this checker's container shape. No access/lifetime state is added to a
    public checked type, interface, cache, package, protocol, or ABI.

## Evidence and selection

The experiment froze twelve hard constraints, seven candidates, 48 shared
cases, 18 adversarial holdouts, 18 one-to-one mutations, nine research strata,
cost proxies, validity limits, and the owner gate before expanded synthesis.
Its research matrix now records 43 primary, official, archival, or local
sources and twelve contrary findings. A post-freeze production-seam inspection
found the missing index type/static-key question. Amendment A01 preserves all
six frozen input hashes and reports nine supplemental cases separately rather
than rewriting the preregistration.

A post-proposal owner review then challenged all six choices against cost
transparency, generic uniformity, and the normative ACC-002/ACC-003 access
rules. Amendment A02 records why the abstract model underrepresented the cost
of physically snapshotting large structural Copy aggregates. The owner
approved the stricter V03 full-call shared-access rule above; frozen model
outputs remain historical comparison evidence rather than being silently
rewritten.

Six richer candidates execute all 38 already-resolved frozen cases. The
root-only falsification control passes 33 of 38 and fails distinct-field and
split-projection behavior. The selected call-frame candidate matches every
richer survivor while using the fewest modeled state kinds, branches, and
private bytes and requiring no CFG loan propagation, symbolic solver, SSA
origin graph, runtime check, or public lifetime representation. Every one of
18 seeded rule changes is detected; candidate order, case order, irrelevant
disjoint accesses, and place renaming preserve normalized outcomes.

A separately implemented bounded explorer first found 57 unsafe restoration
states: an exclusive parent could be restored after an independent access
entered its suspended footprint. The rule was strengthened so independent
accesses respect suspended ancestors and sibling children share and check
their parent provenance. The completed four-transition, three-node exploration
then reached 3,489 states, explored 20,912 transitions, rejected 10,210 unsafe
or invalid transitions, performed 3,743 exact closure checks, and found zero
modeled safety or closure violations. Forward and reverse replay hashes match.

Twenty-one Windows and 21 locked Ubuntu/WSL model samples produce the same
exact output hash. Those timings and process-memory readings characterize only
the dependency-free scripts. They are not compiler, generated-program,
runtime, energy, or hardware-independent performance claims.

## Implementation validation

The approved rules are implemented by one compact private vector integrated
with the existing function-local ownership walk. Eleven focused Rust tests
cover full-call Copy access, fields and fixed indices, conservative dynamic
indices, designation and bounds order, subordinate capabilities, nested calls,
access escape, match-arm lifetimes, diagnostic precedence, and deterministic
operation exhaustion. Four portable target-explicit conformance cases expose
only stable acceptance and causal diagnostics. A separately written
thirteen-case model, two metamorphics, and nine seeded mutation classes check
the same public boundary without importing the Rust implementation.

A release workload parses, resolves, and checks 128 functions containing 512
access arguments over 31 samples. Windows and Ubuntu/WSL runs agree on 46,921
checking operations, an 18,042-byte retained-state proxy, and one stable
diagnostic signature across 64 permutations, with no new dependency. Their
host-local median timings are characterization data, not generated-program,
runtime, energy, hardware-independent, or comparative performance claims.
The implementation remains private analysis only; M1C must still give cleanup
and access observations executable semantic meaning, and later backends must
validate any alias metadata independently.

## Alternatives not selected

- Swift-style `begin_access`/`end_access` is strong implementation precedent,
  but its dynamic-enforcement cases and full SIL machinery exceed Core-0. A
  private event view remains useful for validation.
- Hylo-style projection capabilities closely match mutable value semantics,
  but yielded projections and escapability are broader than this second-class
  boundary.
- Rust NLL/Polonius-style loan dataflow supports stored references and
  non-lexical regions that the frozen corpus does not need. It remains a
  revisit option if accesses escape calls.
- SSA access tokens align with later lowering but would bind source checking
  prematurely to M1C/M1D representation choices.
- Symbolic separation footprints can prove more arithmetic disjointness, but
  add solver behavior and diagnostic complexity before a representative case
  requires them.
- Root-only exclusivity is smaller but rejects already-authorized distinct
  struct fields and split subordinate access.
- Reserving a syntactic root envelope before index evaluation protects the
  future place early, but contradicts ARR-001's designation order, rejects
  useful index computations, and adds unwind state without a demonstrated
  safety gain under active earlier reservations.
- Treating Copy `read` as an implicit argument-time snapshot can accept more
  `read`-then-`inout` calls, but may require a hidden large aggregate copy,
  changes access behavior across generic instantiations, and weakens the
  call-duration rule stated by ACC-002 and ACC-003. OWN-002 still permits an
  ordinary owned copy inside the callee or an explicit caller snapshot.

## Migration, rollback, and revisit triggers

The representation is crate-private and function-local. It may be replaced by
a trie, interval structure, CFG dataflow, SSA tokens, or another checker only
behind identical source acceptance, diagnostics, limits, read-access duration,
release behavior, and stable semantic observations. Rollback disables M1B-007
promotion and returns to the M1B-006 ownership-only checker; no serialized
access format requires migration.

Reopen this decision when representative programs require retained views,
callbacks, self-reference, zero-copy FFI, or access across statements; runtime
indices need material arithmetic disjointness beyond conservative overlap;
production measurements justify indexed access storage; an independent model,
mechanization, fuzzing, sanitizer, or backend validator finds a counterexample;
human or multi-agent evaluation finds the diagnostic/repair model inadequate;
public access state, first-class borrowing, partial moves, closures,
concurrency, unsafe code, or FFI is proposed; or a simpler representation
preserves every approved observation.

The evidence is bounded and one-agent-authored. The candidate rows are
executable abstract capability models, not seven independently optimized
compilers. The finite explorer is not a proof of unbounded programs, heap
aliasing, unsafe code, concurrency, FFI, async, closure capture, optimizer
correctness, or production implementation soundness. Owner approval authorizes
only the revised rules and private implementation seam above; it does not
authorize public access state, first-class references, a runtime fallback, or
M1B-008 effect behavior. The completed finite tests and two-host gates reduce
but do not eliminate the bounded, one-implementation validity limits above.
