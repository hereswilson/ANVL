# Decision 0023: profile-explicit memory architecture

- Status: accepted
- Date: 2026-08-15
- Scope: M1B-005A ownership, access, storage, reclamation, provenance, and
  cross-profile architecture
- Core source semantics changed: no
- Experiment: `memory-model-001`
- Owner authorization: repository owner `hereswilson` approved as proposed on
  2026-08-15

## Proposed outcome

Keep one profile-neutral meaning for ordinary owned values and select storage
and authority through explicit, pay-for-use families. Core-0's affine owner,
explicit `take`, nonescaping `read`/`inout`, `Box`, and deterministic drop stay
the conservative universal control. A profile may make a storage family
available or unavailable; it cannot silently reinterpret an ordinary value or
pull an undeclared allocator, collector, atomic protocol, finalizer, or host
service into an artifact.

This is a compositional architecture decision, not a decision to implement all
mechanisms. Each non-Core family retains a separate activation, proof,
measurement, target-closure, syntax/API, and repository-owner gate.

| Family | Proposed contract | Profiles and restrictions |
| --- | --- | --- |
| Inline / `Box` owned | Unique affine owner, explicit transfer, exclusive mutation, deterministic exactly-once drop | Universal baseline; `Box` allocation remains fallible and attributable |
| `Region` | Explicit grouped lifetime, escape rules, allocator identity, bulk reclamation, and separate external-resource cleanup | Candidate for Application request/query lifetimes and Systems arenas; not admitted to Critical without mechanized bounds and cleanup |
| `Shared` | Explicit shared immutable or synchronized authority with a declared representation | Deterministic RC/reuse is a candidate representation; cycles, weak links, uniqueness, atomics, isolation, and reclamation guarantees must be visible |
| `Graph` | Explicit isolated managed graph with declared roots, tracing/barriers, safepoints, quotas, pauses, pinning, weak links, and finalization policy | Candidate for Script and Application cyclic data; pay-for-use and unavailable to no-runtime Systems or Critical configurations by default |
| `Raw` | Capability-scoped, provenance-bearing machine access | Systems-only direction until its own gate; an integer `Address` never grants dereference authority, and FFI/allocator/layout/thread/unwind obligations remain explicit |

The selected family names describe semantic seams, not approved spelling,
layout, runtime APIs, ABI, TSG, SSA, package, component, cache, or protocol
formats.

## Profile recommendation

- Script: ordinary owned values plus explicit `Graph` and `Shared` facilities.
  Managed storage is selected by the program and remains absent when unused.
- Application: ordinary owned values plus isolated `Graph`/`Region` storage and
  shared immutable values. Later concurrency should compose by transfer,
  isolation, or explicit synchronization rather than ambient shared mutation.
- Systems: affine owned values, `Box`, explicit regions/allocators, and a later
  provenance-bearing raw boundary. No tracing runtime is required. Non-atomic
  sharing may cross no isolation domain.
- Critical: retain the current affine Core-0 subset. Admit another family only
  after mechanized soundness, hard resource bounds, deterministic cleanup,
  complete target/runtime closure, and another owner decision.

Restricted first-class borrowing is deferred. It should be reconsidered only
when retained views, callbacks, self-reference, or zero-copy FFI workloads
cannot be expressed safely and efficiently by second-class access, owned
handles, projections, or explicit storage boundaries. That evidence must
justify putting lifetime and invalidation state into public interfaces and
diagnostics.

## M1B-006 and M1B-007 implementation seam

M1B-006 may encode crate-private Core-0 place identity, initialization state,
unique ownership, explicit transfer, and exactly-once cleanup facts. M1B-007
may encode crate-private nonescaping shared/exclusive access over roots and
projections. Both must preserve stable source observations and structured
causal diagnostics while keeping their representations out of public checked
nodes and formats.

Neither task is authorized to add first-class lifetime syntax, managed graphs,
reference counting, regions, raw pointers, FFI, concurrency, partial moves, or
public representation state. A demonstrated expressiveness failure reopens
this decision instead of being repaired by an implicit feature.

## Evidence and frontier

The pre-registered comparison froze ten hard constraints, seven candidates,
18 workloads, 40 adversarial holdouts, 16 mutations, twelve research strata,
profile priorities, and non-dominance rules before candidate conclusions. The
research matrix records 50 primary, official, first-party, or local sources,
at least three per stratum, plus twelve findings that weaken attractive
single-mechanism claims.

The affine control, mutable value semantics, deterministic RC/reuse, static
regions, isolated managed graphs, restricted borrowing, and explicit hybrid
all remain inspectable candidates. The profile frontiers deliberately retain
multiple non-dominated mechanisms for Script, Application, and Systems;
Critical retains only the affine control under current evidence. The proposed
hybrid is selected as an architecture seam because it covers the representative
corpus without changing ordinary value meaning and exposes storage/runtime
costs that the individual candidates handle differently. The ordinal vectors
are evidence-qualified judgments, not measured ratios or an aggregate winner
score.

A dependency-free bounded explorer replayed 877 abstract transitions for null
exclusion, affine ownership, static regions, acyclic RC, managed roots, and
transfer/isolation with no invariant violation in that model. Reversing both
candidate and workload input order preserved the normalized result. Each of sixteen
seeded guard removals caused its independently mapped holdout to fail, and the
candidate, mutation, and formal replays were deterministic. Twenty-one local
script samples characterize only model construction (about 126
candidate/workload rows), not compiler or runtime performance.

## Safety and proof obligations

Before production promotion, the applicable activation task must define and
prove or independently validate:

- Core-0 progress/safety, initialization, explicit move, access exclusivity,
  nonescape, projections, panic/cancellation paths, and exactly-once drop;
- every family's validity, alias, lifetime, conversion, destruction,
  allocator, cycle, weak-link, finalization, and resource-exhaustion rules;
- region escape and cross-region edges; RC insertion/reuse and atomic/isolation
  needs; managed roots, barriers, pinning, quotas, pauses, and target closure;
- a cross-architecture happens-before/atomic model before shared-memory
  concurrency; and
- strict provenance, bounds, alignment, initialization, allocator identity,
  lifetime, thread, unwind, and ownership transfer at every raw/FFI boundary.

Proofs of individual imported mechanisms do not prove that their boundaries
compose. Agents, inferred annotations, scores, or generated proof prose may
propose facts but cannot discharge deterministic safety or owner gates.

## Rejected universal defaults

- Affine ownership alone remains too restrictive for convenient cyclic
  application graphs; forcing every graph through raw handles would shift cost
  into user code.
- A universal tracing heap conflicts with freestanding, deterministic, bounded,
  and small-runtime profiles.
- Universal RC hides cycle, weak-link, atomic, and decrement costs and does not
  solve arbitrary mutable graphs by itself.
- Universal implicit regions struggle with dynamic retention and graph escape
  and can make inference state a hidden interface obligation.
- Universal first-class borrowing expands type, diagnostic, proof, and compiler
  state before the current corpus demonstrates that need.
- Profile-specific reinterpretation of the same value would fracture semantics
  and make component, agent, migration, and audit reasoning unreliable.

## Migration, rollback, and revisit triggers

Forward migration keeps Core-0 owned-value observations stable and introduces a
new family only through an explicit versioned type/capability and component
conversion. Rollback removes that family or its elaboration and falls back to
affine `Box`, conservative rejection/copying, serialization, or owned handles;
it never reinterprets already accepted ordinary source.

Reopen this decision when M1B-006 or M1B-007 cannot express a representative
safe program; real Script/Application programs show unacceptable graph-boundary
cost; Systems/Critical programs miss FFI, resource, or performance bounds;
mechanization or independent semantics finds a composition counterexample; a
runtime adds undeclared dependencies or unsupported targets; representative
human or multi-agent studies reverse the diagnostic/repair conclusions; or a
simpler candidate satisfies the hard constraints and dominates a recommended
frontier point.

The experiment is intentionally limited: it contains architecture models and
proxies, not runnable ANVL runtimes, optimized native benchmarks, production
pause/throughput/energy data, secret holdouts, or a human/multi-model usability
study. Repository-owner approval accepts only this architecture and its
implementation seams, not the deferred mechanisms.
