# Decision 0026: bounded closed effects, contracts, and resources

- Status: accepted
- Date: 2026-08-16
- Scope: M1B-008 closed effect inference, function-effect inclusion,
  executable contract checking, allocation/resource facts, diagnostics,
  invalidation, and private M1C handoff facts
- Core source semantics changed: yes, by resolving the authority
  conflicts and gaps below
- Experiment: `effect-contract-resource-001`
- Owner authorization: approved by repository owner `hereswilson` on 2026-08-16

## Proposed outcome

Treat Core-0 effects as an eight-element observation lattice: the powerset of
`alloc`, `io`, and `panic`. Infer an omitted private clause with a deterministic
reverse-edge worklist that computes the least fixed point across direct,
recursive, and function-value calls. This is the first-principles semantic
model; one three-bit summary per function and a small worklist are its simplest
execution strategy, not a public graph or solver format.

Use executable contracts from a deliberately total, read-only, no-call subset.
Reuse the existing exact constant engine to prove only bounded obvious safety;
otherwise preserve a runtime check. A proof may classify a contract or checked
operation more precisely but never removes `panic` from a public
contract-bearing function type.

Keep resource failure explicit at the source/runtime boundary. Allocation
contributes the static `alloc` summary. A `try_` allocation returns ordinary
`AllocError`; exhaustion during an infallible allocation remains
`ResourceAbort`, outside ordinary value and `PanicInfo` equivalence and without
a cleanup or unwinding guarantee. M1B records private requirements but does
not publish an allocator, budget, trace, ABI, cache, TSG, or protocol format.

This decision adds no open effect row, algebraic handler, exception/catch,
source assumption, general function subtyping, SMT dependency, first-class
capability, allocator/budget syntax, runtime execution, host I/O primitive,
unsafe code, FFI, async, concurrency, or public semantic format.

## Owner choices

The proposal requires all nine choices as one coherent rule set.

| Variable | Proposed choice | Principal tradeoff |
| --- | --- | --- |
| V01 recursive inference | Start omitted private summaries at empty and compute the least fixed point of reachable local observations plus exact closed callee summaries. Explicit clauses, including private `!{}`, are upper bounds. On limit, publish no partial accepted summary. | Exact and cheaply bounded for three effects; deliberately does not provide open-row polymorphism. |
| V02 effect diagnostics | Add E5003 `invalid_effect_clause` with stable reasons `missing_public_clause`, `unknown_effect`, and `duplicate_effect`. Validate before sorting or deduplication. | One code keeps the registry small; structured reasons retain precise human/agent repair. |
| V03 inclusion and higher-order calls | Permit smaller-to-larger effect inclusion only when directly checking a function value against an otherwise-identical expected function type. Parameters, ownership modes, and result must be identical. Calling a function value contributes the closed effects in its checked type. Do not coerce already-built aggregates or introduce general subtyping. | Supports useful higher-order composition without a subtyping solver, but some nested conversions require an explicit binding. |
| V04 contract totality | Admit bool literals/constants, total boolean/equality/order operators, and read-only field projections. Admit an otherwise partial checked operator only when the existing exact constant proof proves failure impossible; otherwise reject it with E5002. | Dependency-free and sound; dynamic arithmetic and indexing contracts remain narrow until a separately tested guarded-proof extension earns complexity. |
| V05 contract status, order, and precedence | Require all `requires` clauses before all `ensures`; execute source order within each phase. Use only `proved` for bounded exact proof and `checked` otherwise; do not accept `assumed` or `unknown`. Add C6002 `invalid_contract_clause` for result scope and phase order. For contract-added panic, emit C6001 instead of a duplicate E5001; unrelated body excess effects may still emit E5001. | Deterministic and compact, but intentionally less expressive than solver-backed contract languages. |
| V06 prelude and I/O origins | Give text functions `read text` parameters. `clone` and `concat` return `text !{alloc}` with infallible resource semantics; their `try_` pairs return `Result<text, AllocError> !{alloc}`; `byte_len` and `scalar_count` are pure. Until M1C defines host bindings, `io` enters only through an exact declared imported or function-value summary. | Avoids hidden copies and invented I/O primitives while deferring builders and host libraries. |
| V07 resource facts | Record private allocation-request facts with source origin and fallibility `resource_abort` or `alloc_error_result`. `alloc` is a static summary, not an ordered runtime trace. Record no source byte estimate, allocator identity, budget grant, or public representation. | Preserves optimization freedom and portability; M1C/profile work must separately define execution and assurance budgets. |
| V08 panic precision | A checked operation contributes `panic` unless the existing exact constant proof establishes that the concrete operation cannot fail. A known fixed-aggregate in-bounds index may therefore be pure; an unproved index remains `panic`. Every contract-bearing public function retains `panic`, even when all current clauses are proved. | Captures obvious precision without range analysis; many semantically safe nonconstant operations remain conservatively effectful. |
| V09 invalidation and limits | Depend on the function body, clause presence, exact checked signature, resolved callee summaries, prelude/operator facts, and constant-proof results. Revisit reverse callers only when a summary changes; invalidate imported dependents when an explicit interface changes. Charge existing operation, diagnostic, explanation, and response limits and fail closed. | Fine-grained enough for current editing without a persistent query framework; disk caches and public identity remain M1C decisions. |

## Exact authority repair

1. Amend EFF-001 so “possibly evaluated” includes all control-flow alternatives
   and short-circuit right operands even when a current value is constant, but
   excludes source after a guaranteed terminating expression. A local
   observation is one generated prelude/operator fact, explicit `panic` or
   `assert`, contract presence, or exact imported/function-value summary.
2. Amend TYP-005 and source-function authority so omitted, explicit empty, and
   explicit nonempty effect clauses are distinct. Public omission is E5003.
   Unknown or duplicate names are E5003 before canonical closed-set creation.
3. Amend EFF-002 so an explicit clause is an upper bound checked after body and
   call closure. E5001 reports the excess set and one bounded causal chain.
   Contract-added `panic` is checked by C6001 and suppressed from the same
   declaration's E5001 excess calculation to avoid a duplicate root cause.
4. Amend EFF-003 with V03's contextual function-only inclusion. This is not
   general value subtyping and cannot change parameter type, parameter mode,
   result type, generic identity, or ownership behavior.
5. Amend CON-001 so “pure operators” means operations whose concrete contract
   use has no possible checked failure under V04. Calls remain forbidden even
   when their function type is `!{}`. Read-only field projection designates no
   mutable access and transfers no affine value.
6. Amend CON-002 to require source-phase order and to execute `requires` after
   arguments, designation, and caller access establishment but before the body;
   execute `ensures` after a normal result and before returning to the caller.
   M1B records this order; M1C implements it.
7. Amend CON-003 to define only `proved` and `checked` as accepted Core-0
   statuses. Static proof may remove a redundant runtime evaluation only when
   later M1C evidence validates that optimization, but cannot change the public
   `panic` type. No source construct creates `assumed` status.
8. Add C6002 for invalid contract result scope or phase order. Non-bool remains
   T3030; forbidden or unproved-partial operations remain E5002; primary syntax,
   name, type, incomplete-program, and resource failures suppress derivative
   contract/effect diagnostics.
9. Resolve the six pending text signatures exactly as V06 states and generate
   private stable prelude bindings. `box(take T)`, `try_box(take T)`, and
   `unbox(take Box<T>)` retain their existing ownership behavior and exact
   `alloc`/fallibility facts.
10. Define a crate-private function analysis result containing clause presence,
    a canonical three-bit declared/inferred summary, bounded causal origins,
    contract phase/status facts, and allocation/fallibility facts. It is an
    implementation seam for M1C validation only, not a public TSG or cache.
11. Reuse existing deterministic budgets. Charge visited expressions, call
    edges, successful bit insertions, contract operations/proofs, generated
    facts, diagnostics, and explanations. T3007 and byte-limit failure discard
    the whole affected checked result; no partial summary can authorize a build.
12. Treat source effects as requirements and observations, never grants.
    M1B-008 may feed the later capability-lineage frontier, but cannot authorize
    host I/O, allocation budgets, credentials, deployment, or external state.

## Evidence and selection

The experiment froze fifteen hard constraints, seventeen component candidates
across three axes, 52 common cases, 16 adversarial holdouts, 16 one-to-one
mutations, nine owner variables, twelve research strata, cost proxies, validity
limits, and the owner gate before expanded synthesis. A transparent correction
preserves the original manifest hash and records the strict-schema restatement
before any candidate result.

The research matrix contains 48 primary, official, archival, or local sources,
at least five sources in every stratum, and 24 contrary findings. It covers
formal and production effect systems, checked exceptions, higher-order
variance, SCC and monotone analysis, contract standards and verification,
checked operations, OOM/abort/fallible allocation, capabilities, incremental
queries, and diagnostic studies. The negative evidence matters: open rows and
handlers bring unification and runtime-control obligations; verifier-style
contracts bring solver and proof-maintenance costs; configurable contracts can
produce cross-component inconsistency; code-contract tooling has suffered
adoption discontinuity; recoverable OOM differs materially across hosts; and
more verbose diagnostics have not consistently improved repair outcomes.

Fifteen one-axis-at-a-time configurations execute every frozen case. Seven
survive hard constraints. Single-pass recursive DFS underapproximates one
member of a three-function cycle. Explicit-only effects violate TYP-005.
Pure-call and documentation-only contracts violate CON-001/CON-002. Treating
OOM as panic, requiring all allocation to be fallible, mandatory budget
capabilities, and hidden recovery contradict the frozen allocation boundary.

Finite worklist, SCC condensation, generic bitset constraints, private row
unification, and the first-principles observation lattice can all compute the
closed cases. The observation lattice plus finite worklist is selected because
it gives the same closed result with one byte of summary state, at most three
successful bit insertions per function, exact causal origins, no solver, no
dependency, and no public representation. SCCs remain a replaceable
optimization if production measurements justify them. Bounded exact discharge
beats runtime-only contracts on obvious constants while retaining checks for
everything else; SMT discharge wins no frozen behavior. Explicit fallibility
plus ResourceAbort separation is the only resource candidate that preserves
all existing source forms and observations.

All sixteen seeded defects change their matched holdout trace. Metamorphics
confirm label/declaration permutation, local-mutation purity, fallible-error
preservation, and public contract panic. A separately implemented explorer
checks 32,768 three-node graph/effect assignments with 191,628 fixed-point
steps against a transitive-reachability oracle; ascending and descending replay
agree, the maximum is three passes, and no mismatch occurs. Exhaustive 256
abstract contract states and 32 resource states report no proposed-invariant
violation.

These are bounded abstract models, not production compilers, mechanized proofs,
runtime benchmarks, host OOM tests, or usability studies. Production promotion
still requires fail-first Rust tests, portable conformance, a separately written
standard-library-only oracle, mutation/metamorphic checks, deterministic-limit
tests, representative measurements, and Windows plus locked/offline Ubuntu/WSL
gates after owner approval.

## Alternatives not selected

- SCC condensation can reduce revisits on large recursive graphs, but adds an
  algorithm and component map before measurements show the three-bit worklist
  is inadequate.
- A generic bitset-constraint solver is sound for the closed cases, but its
  abstraction and diagnostics cost buys no additional Core-0 behavior.
- Row unification is the strongest route to effect polymorphism and handlers,
  but duplicate labels, variables, unification, elimination, and API evolution
  are Core-1 questions. Keeping it private now would still be unused machinery.
- Explicit-only declarations simplify implementation but contradict private
  inference and burden local refactoring.
- Runtime-only total contracts are smaller, but fail to reuse the existing
  exact constant engine for obvious safety and truth.
- SMT discharge is more expressive, but adds solver trust, nondeterminism,
  proof invalidation, supply-chain cost, and difficult diagnostics without a
  frozen case that requires it.
- Pure function calls make contracts reusable, but hidden divergence, versioned
  bodies, access, and proof dependencies weaken the small auditable subset.
- Documentation-only or build-disabled contracts erase the semantic guarantee
  and can produce cross-component inconsistency.
- Making OOM `panic` offers one familiar failure channel, but promises ordinary
  identity and cleanup that hosts and optimizers cannot portably guarantee.
- Making every allocation fallible is explicit and suitable for some systems
  profiles, but changes all existing ergonomic APIs when paired `try_` forms
  already preserve recovery where required.
- Mandatory budget capabilities offer stronger assurance, but source authority,
  host grants, budget units, composition, and revocation need a later profile
  experiment rather than hidden M1B policy.

## Migration, rollback, and revisit triggers

All analysis state is crate-private and reconstructible. Another worklist, SCC
engine, query framework, proof engine, or fact container may replace it behind
identical source acceptance, summaries, diagnostics, causal bounds, contract
status/order, resource separation, and stable M1C observations. Rollback
disables M1B-008 promotion and returns to M1B-007 checked access without a
serialized format migration.

Reopen this decision when representative higher-order code needs effect
variables rather than closed bounds; proof programs require guarded dynamic
arithmetic contracts or pure specification calls; a real host/profile needs
explicit allocator or budget capabilities; measurements justify SCC or query
infrastructure; M1C cannot execute the private facts without freezing the wrong
interface; independent semantics, mechanization, fuzzing, backend validation,
or production tests find a counterexample; human or multi-agent studies reject
the causal diagnostic model; or a simpler hard-passing design preserves every
approved observation.

Repository-owner approval authorizes only the exact repairs and private
M1B-008 implementation seam above. It would not authorize open rows, handlers,
solver dependence, contract calls/assumptions, runtime profiles, host grants,
public effect/resource traces, allocator APIs, budgets, TSG/cache/ABI/protocol
formats, or any later M1C execution behavior.
