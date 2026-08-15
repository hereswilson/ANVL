# Decision 0021: finite target-aware constant engine

- Status: accepted
- Date: 2026-08-15
- Scope: M1B-004 constant validation, dependency evaluation, checked failures,
  deterministic limits, and provisional checked constant facts
- Core source semantics changed: no; this fills authority needed to implement
  CST-001 through CST-004
- Experiment: `constant-engine-001`
- Owner authorization: the repository owner approved the proposed design and
  authority repairs on 2026-08-15

## Outcome

Implement Core-0 constants with an authority-derived, crate-private checked
expression form and a finite evaluator. It accepts exactly the forms named by
`spec/const-eval.json`; it is not a general interpreter or a second compile-time
language.

The evaluator consumes resolved stable constant symbols, canonical checked
types, generated operator metadata, generated primitive integer constants, and
an explicit target pointer width. It publishes provisional checked constant
facts through `CheckedGraph`, but no evaluator node, value encoding, cache key,
TSG node, public-interface envelope, ABI representation, package artifact, or
protocol payload becomes stable in M1B-004.

## Authority repair

Add three missing machine-readable contracts:

1. `K6104 constant_evaluation_limit`, with the exhausted resource, configured
   limit, and attempted count available as in-memory diagnostic facts;
2. deterministic Core-0 defaults for operation steps, dependency edges,
   expression depth, materialized value nodes, and causal-path entries; and
3. `MIN` and `MAX` prelude constants for every signed and unsigned integer
   primitive, including target-derived `usize::MAX` for 32- and 64-bit targets.

`K6101` remains the invalid-construct or non-Copy-storage diagnostic, `K6102`
remains the dependency-cycle diagnostic, and `K6103` remains a checked language
operation failure. Resource exhaustion is none of those conditions and
therefore receives its own code.

The Core-0 defaults are:

| Resource | Limit |
| --- | ---: |
| Evaluated expression/operator steps | 1,000,000 |
| Constant dependency edges | 65,536 |
| Expression depth | 256 |
| Materialized value nodes | 262,144 |
| Reported causal-path entries | 64 |

Counters saturate and are checked before a unit is consumed. The first limit
failure in stable evaluation order emits one K6104 and poisons affected
dependents without cascades. Core-0 exposes no unlimited mode. These are
implementation limits rather than promises that every valid program below a
particular size is portable; increasing them is compatible, while decreasing
them requires recorded authority review.

## Dependency and recursion policy

Collect every syntactic constant-reference edge after resolution, including
edges in a short-circuited branch. Sort declarations and outgoing edges by
stable symbol. Use explicit traversal state rather than host recursion for the
cross-module graph, identify cyclic strongly connected components, and emit
one K6102 primary diagnostic per component with a deterministic bounded causal
path. Self-cycles, mutual cycles, longer cycles, and imported cycles follow the
same rule.

Poisoned declarations do not produce a value. Their dependents become poisoned
without repeating the primary K6101, K6102, K6103, or K6104. Evaluate the
remaining directed acyclic graph once in stable topological order; storing one
result per declaration is required result state, not an optional cache.

Expression-tree descent is permitted only behind the explicit depth bound.
That private walk is deliberately smaller than a call-frame interpreter and
has a mechanical adapter/replacement seam for M1C.

## Numeric and value policy

Fixed-width integers use the runtime checked, two's-complement, division,
remainder, bitwise, and shift rules. `usize` uses the explicit compilation
target width, never the host width. Stage 0 accepts 32- and 64-bit pointer
widths at this boundary; missing or unsupported target configuration is a
compiler invocation error rather than a source diagnostic.

`f32` and `f64` use strict IEEE basic operations without reassociation,
contraction, hidden widening, fast math, or subnormal flushing. Signed zero is
preserved. Private NaN results are canonicalized so payload choice cannot leak
into a stable source or interface promise. Differential edge vectors remain a
required gate; a portable software-float implementation is a replacement
trigger if supported platforms diverge.

Tuples, fixed arrays, records, and variants are evaluated structurally. A
constant type is accepted only when it is recursively Copy under the declared
storage definitions. `text`, `Box`, functions, access values, affine values,
runtime-managed storage, and aggregates containing them remain forbidden.

## Alternatives

`constant-engine-001` compared three candidates across 28 frozen scenarios and
12 primary/local sources.

- The dedicated checked constant form passed all 28 cases and every hard
  constraint with no new dependency or runtime layer.
- A shared typed-interpreter subset passed 27 cases but requires an executable
  typed representation that M1C has not selected; adopting it now would
  preempt that later gate.
- General compile-time execution passed 19 cases and violated the finite
  syntax, host-effect, resource, diagnostic, and M1C-boundary constraints.

Rust supplies precedent for a documented target-aware constant subset and a
larger shared interpreter once the language needs one. Clang supplies precedent
for direct evaluation when reuse cannot repay bytecode machinery. Zig and C++
compiler limits show why broad compile-time execution needs additional quotas,
but their larger languages are not imported into Core-0. Go's arbitrary-
precision constants were considered and rejected because ANVL already fixes
runtime-typed overflow behavior.

## Verification and optimization policy

M1B-004 must retain the frozen holdouts, capture a clean fail-first Rust test,
cover the registry-derived operator/value matrix and adversarial graph cases,
add portable source conformance, and agree with a separately implemented
standard-library-only model. Mutation and metamorphic checks must cover source
order, edge order, short-circuiting, poison cascades, target width, numeric
boundaries, and limit accounting.

Representative Windows and Linux/WSL release measurements must report time,
memory or retained-state pressure, deterministic diagnostic signatures, value
nodes, and bounded agent-context bytes. Add no bytecode, cache, interning,
indexed dispatch, numeric dependency, or general interpreter unless a
pre-registered measurement demonstrates the need and the replacement preserves
the frozen semantics.

## Migration, rollback, and revisit triggers

Rollback removes the private evaluator and provisional constant facts while
retaining the registries, diagnostics, generated integer boundaries, corpus,
and M1B-003 operator typing.

When M1C defines an executable typed representation, run the same corpus
through a shared-interpreter adapter. Replace the private expression walk only
if every value, diagnostic, budget, ordering, platform, and agent-context check
continues to pass without widening constant syntax.

Reopen this decision when:

- Core-0 admits const functions, compile-time control flow, reflection, macros,
  allocation, or effects;
- M1C supplies a smaller shared representation that passes the frozen corpus;
- cross-platform float differential testing finds a material divergence;
- representative programs hit the limits or need materially more expressive
  constants;
- measurements justify bytecode or another retained optimization; or
- independent implementation, fuzzing, security review, or user evaluation
  finds a semantic, diagnostic, resource, or usability failure.
