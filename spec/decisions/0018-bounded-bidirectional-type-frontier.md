# Decision 0018: use a bounded bidirectional Core-0 type frontier

- Status: accepted
- Date: 2026-08-10
- Scope: M1B-002 checked type representation, expression typing, generic
  instantiation, holes, diagnostics, resource limits, and public type identity
- Core source semantics changed: no; this dossier selects an implementation of
  existing rules and identifies authority details that M1B-002 must promote
- Owner authorization: the repository owner approved this decision as proposed
  on 2026-08-14
- Experiment: `type-system-001`

## Outcome

Use a syntax-directed bidirectional checker for Core-0, with equality-only
inference variables scoped to one generic call or other explicitly declared
local checking boundary. Keep canonical resolved types separate from inference,
error, hole, cache, and interning state. Do not build a global Hindley-Milner,
overload, subtype, coercion, trait, or whole-body constraint solver.

This is the smallest surviving design, not a rejection of unification. Local
structural matching and an occurs check are still needed to instantiate an
explicit generic declaration. They operate as a bounded implementation tool
inside a bidirectional rule; they do not infer local polymorphism or introduce
new source semantics.

The repository owner accepted this boundary on 2026-08-14. That approval
authorizes M1B-002 to write focused red tests and implement it. It does not approve traits,
overloads, higher-rank types, implicit conversions, general subtyping, local
generalization, first-class references, or a stable binary ABI.

## Pre-registration and measured comparison

The manifest, research protocol, and 20 visible adversarial holdouts were frozen
before expanded research, candidate implementation, or scoring. One
dependency-free model then ran all three candidates against the same abstract
Core-0 corpus and canonical encoder.

| Candidate | Authority holdouts | Required annotations | Modeled operations | Candidate-private state kinds | Disposition |
| --- | ---: | ---: | ---: | ---: | --- |
| Fully syntax-directed | 17 / 20 | 3 | 115 | 1 | Reject: cannot implement contextual literals, expected-result generic inference, or contextual typed holes without adding special annotation behavior |
| Bounded bidirectional | 20 / 20 | 0 | 216 | 2 | Recommend: satisfies the authority with local checking mode and call-local substitutions |
| Local constraint unification | 20 / 20 | 0 | 416 | 5 | Preserve as a later migration candidate; no Core-0 outcome compensates for the larger solver surface |

The broader constraint candidate is viable: it was not forced to fail a
holdout. It loses the current selection only after hard constraints tie. Core-0
has no overload alternatives, subtyping lattice, implicit conversions, trait
obligations, local generalization, or higher-rank variables for its additional
graph, trail, worklist, and provenance state to solve.

- Manifest: `experiments/type-system-001/manifest.json`
- Research protocol: `experiments/type-system-001/research-protocol.json`
- Frozen holdouts: `experiments/type-system-001/holdouts.json`
- 28-source matrix: `experiments/type-system-001/research.json`
- Executable corpus and model: `experiments/type-system-001/cases.json` and
  `experiments/type-system-001/model.ps1`
- Replayed results: `experiments/type-system-001/results.json`

These are design proxies, not production benchmarks. Holdouts are visible, one
agent implemented all candidates, and the models do not measure optimized Rust
throughput, human usability, or multi-model task success.

## Research synthesis

The evidence was deliberately broad across theory, production languages,
compiler internals, diagnostics, interfaces, complexity, and AI-assisted use.
Every source in the matrix records both what transfers and what does not.

| Area | Strong evidence | Boundary for ANVL |
| --- | --- | --- |
| Bidirectional theory | The survey and mechanized systems show predictable synthesize/check information flow, local annotations, and improved error locality. [Bidirectional Typing](https://doi.org/10.1145/3450952), [Complete and Easy](https://doi.org/10.1145/2544174.2500582) | Adopt the two modes, not higher-rank machinery. |
| Principal and local inference | Damas-Milner establishes principal inference for its ML system; Local Type Inference demonstrates a useful bounded alternative; OutsideIn explains why local assumptions undermine principal types and argues against local let generalization. [Damas-Milner](https://doi.org/10.1145/582153.582176), [Local Type Inference](https://doi.org/10.1145/345099.345100), [OutsideIn(X)](https://www.microsoft.com/en-us/research/?p=162562) | GEN-002's monomorphic locals remove a difficult and unnecessary solver obligation. |
| Production inference | Swift scopes bidirectional constraints to one expression or statement; Kotlin specifies local expected-result inference; C# fixes generic variables in ordered phases. Rust documents snapshots and causal equality; Scala warns that inferred public APIs can change with compiler algorithms; GHC and OCaml restrict generalization. | Copy the locality and explicit boundaries, not their overload, subtype, trait, region, variance, or value-restriction machinery. |
| Complexity and hostile input | ML typability has an exponential lower bound; Swift documents an exponential solution space; Kotlin constrains inference/overload feedback; GHC bounds hole-fit output; Luau reports a deliberate `CodeTooComplex` outcome. [Mairson](https://doi.org/10.1145/96709.96748), [Swift checker](https://github.com/swiftlang/swift/blob/main/docs/TypeChecker.md), [privacy-respecting telemetry](https://doi.org/10.22152/programming-journal.org/2024/8/12) | Every checking, explanation, and completion path gets deterministic work, state, depth, diagnostic, and output bounds. |
| Holes and diagnostics | Hazelnut, total error localization, and GHC typed holes preserve expected types, relevant bindings, provenance, and incomplete states; rustc's error type is constructible only after a guaranteed diagnostic. | Analysis holes remain meaningful and build-invalid; poison suppresses cascades only when tied to a primary diagnostic token. |
| Canonical identity and interfaces | rustc separates source-shaped and semantic types and treats interning as private; rustc incremental hashing replaces ephemeral IDs; GHC fingerprints interfaces; Swift separates public evolution facts from private implementation. | Public type bytes contain stable semantic identities only. Pointers, allocation order, inference IDs, source aliases, diagnostics, and caches never enter them. |
| Agent use | PLDI 2025 reports fewer compilation failures with type-constrained generation; typed-hole contextualization reports value from static context; July 2026 generative compilation and type-slicing preprints motivate earlier, smaller feedback. | Expose bounded versioned type/hole/error records, but retain ordinary checking, tests, owner authority, and future multi-model measurement. Recent preprints remain provisional. |

The strongest contrary evidence is retained: broader inference is powerful and
widely deployed. It is deferred because those systems solve features Core-0
forbids and document the resulting complexity, performance, diagnostic, and
migration costs—not because Rust or bidirectional typing is fashionable.

## Canonical checked type model

M1B-002 should expose an immutable resolved type algebra with exactly the
present Core-0 families:

1. primitive, including `never`;
2. nominal struct, enum, and prelude type identified by its TSG-005 declaration
   symbol plus invariant arguments;
3. structural tuple;
4. structural fixed array with an exact canonical non-negative decimal length;
5. structural function with ordered parameter access modes and types, result,
   and a closed effect set; and
6. declaration-bound type parameter identified canonically by zero-based
   declaration ordinal, not spelling.

Type aliases resolve to the checked target type and do not create nominal
identity. `Option`, `Result`, and `Box` are nominal prelude declarations.
Nominal equality compares stable declaration symbol and arguments. Tuple,
array, function, parameter, and primitive equality is structural. The only
bottom behavior is `never`; effect inclusion is checked separately and is not
value subtyping.

The production API should make the following categories impossible to confuse:

- `CanonicalType`: complete build-eligible semantic type;
- `InferenceVar` and call-local substitution: compiler-private and invocation
  scoped;
- `HoleObligation`: analysis-only expected type, effect/access obligations,
  provenance, and completeness;
- `ErrorType`: analysis poison carrying a token that proves a primary
  diagnostic was emitted; and
- optional `TypeId` interning handle: process-local cache optimization with no
  serialized meaning.

Do not expose one enum in which an unresolved variable or error can be mistaken
for a build type. Interning is initially unnecessary; add it after representative
memory and equality profiles, behind the same canonical bytes.

## Canonical bytes and hashes selected for M1B-002

Use UTF-8 JSON arrays with no insignificant whitespace, fixed positions, JSON
string escaping, and canonical unsigned decimal strings. Arrays avoid relying
on object-key order. The version-1 type forms are:

```text
["primitive", name]
["nominal", symbol_id, [argument_type...]]
["tuple", [element_type...]]
["array", element_type, length_decimal_string]
["function", [[mode, parameter_type]...], result_type, [effect...]]
["parameter", declaration_ordinal_decimal_string]
```

Modes retain declared order and are one of the Core-0 parameter modes. Effects
are deduplicated and sorted by exact lowercase ASCII spelling, currently
`alloc`, `io`, `panic`. Generic parameter spellings and inference allocation
order therefore cannot change bytes. The type hash is lowercase SHA-256 over:

```text
UTF8("anvl:type:1") || 0x00 || canonical_type_bytes
```

A provisional public-interface probe sorts public declarations by stable
symbol, pairs each symbol with its canonical type, excludes all private
declarations, and hashes a separate domain. M1C must add edition, semantic
schema, rule-set hash, semantic-configuration hash, visibility/export facts,
and other public semantics before an interface format is accepted. M1B-002 may
not use its probe format as a stable interface or ABI promise.

## Checking and inference boundary

The production checker should be directly organized around the existing
judgments rather than generating a whole-expression constraint graph:

1. Synthesis returns a complete canonical type or one causal failure. Literals
   synthesize their specified default only when no checking context consumes
   them.
2. Checking receives a canonical expected type. It handles contextual literals,
   `if`/`match` arms, annotations, returns, constructor fields, call arguments,
   and holes exactly at the authority-listed sites.
3. An ordinary synthesized value checks only by exact type equality, except that
   `never` checks at any expected value type. Expected types never widen,
   convert, or rewrite an incompatible synthesized child.
4. A generic call instantiates only the callee declaration's parameters. It
   gathers equality evidence structurally from declared parameter types and
   argument types, then from the expected result when present. Evidence is
   invariant; conflicting evidence is rejected independent of argument order.
5. A local substitution uses deterministic declaration ordinals, an occurs
   check, an explicit solved/unsolved state, and no default guess. Every variable
   must be solved before the result becomes a canonical build type.
6. Local `let` and `var` bindings are monomorphic. No inference variable escapes
   its checking boundary or becomes a scheme.
7. Argument evaluation/checking remains left-to-right, while diagnostics are
   origin-first and sorted under DIA-001 after causal suppression.

This boundary can later migrate to a constraint engine without changing source
semantics: retain the same synthesize/check API, canonical encoder, cases,
diagnostics, and budgets; replace only the private call-local solver after a new
experiment demonstrates a required feature or a measured advantage.

## Diagnostics, holes, and resource safety

Existing codes cover ordinary mismatch (`T3001`), contextual literal range
(`T3002`), forbidden numeric conversion (`T3003`), and typed holes (`A7001`).
The experiment intentionally uses `probe:*` reasons for gaps rather than
silently inventing production codes. Before implementation, M1B-002 should make
the smallest authority addition needed for:

- an underconstrained generic parameter;
- a recursive inference constraint;
- infinite-size nominal storage recursion; and
- deterministic type-analysis resource exhaustion.

Conflicting concrete generic evidence can remain `T3001` with the minimal
inconsistent evidence and generic parameter as facts; it does not need a new
code merely because a generic call exposed the mismatch.

Each primary type diagnostic records the causal expression identity, stable
code, canonical expected and actual types when known, relevant declaration or
parameter identity, a bounded causal chain, and `complete`. Creating an error
type requires the emitted diagnostic token. Dependent operations propagate the
token and do not emit cascades whose only cause is that error.

The caller declares type depth, checking operations, simultaneous inference
variables, constraints/evidence, diagnostics, explanation work, and response
bytes. Checked arithmetic enforces every counter. Build-mode exhaustion returns
no canonical root or partial accepted module. Analysis may return partial nodes
only with `complete: false` and the stable resource diagnostic. Wall-clock
deadlines and cancellation abort without publishing an authoritative result;
elapsed time never selects a semantic outcome. Exact default numbers require
representative M1B-002 corpus measurements and are not guessed by this dossier.

An agent receives the same versioned facts as any client: expected/actual type,
stable symbols, relevant bindings, effects/access obligations, causal records,
and completeness. It does not receive union-find nodes, solver queues, cache
keys, allocation addresses, raw private declarations, or hidden authority.
Candidate and repair lists are independently bounded and never imply permission
to edit, fetch, execute, or change semantics.

## Authorized implementation and verification sequence

1. Promote the exact canonical type forms, hash domain, missing diagnostics,
   and limit contract through an authority patch; regenerate hashes and rule
   obligations.
2. Add focused positive, negative, permutation, alpha-renaming, privacy,
   adversarial-depth, and diagnostic-cascade tests first and record the red
   result.
3. Implement a narrow Rust type crate over resolver symbols, with no new
   third-party dependency and with inference state private to the checker.
4. Run the same cases through an independently written small semantic model;
   add generated well-typed and ill-typed expressions, mutation tests, and
   occurs/resource adversaries.
5. Measure representative compiler time, peak memory, allocation, cache value,
   interface invalidation, diagnostic stability, context bytes, and agent repair
   success. Add interning only if the profile justifies it.
6. Pass formatting, linting, dependency review, repository checks, Windows, and
   Ubuntu/WSL replay before M1B-002 is complete.

## Promotion, migration, and revisit triggers

Owner approval was recorded on 2026-08-14; M1B-002 may now promote the focused
authority patch and production types through its red-green task. Rollback before
publication is cheap because the experiment is isolated from production crates.
After implementation, the canonical encoder and
conformance corpus remain the compatibility seam even if private representation
or solver strategy changes.

Reopen the solver comparison when any of these occurs:

- a governed feature admits overloads, constraints/traits, subtyping,
  higher-rank types, local generalization, closures requiring additional local
  inference, or open effects;
- representative code needs materially more annotations than the dossier's
  boundary predicts;
- checking or diagnostics cannot meet declared operation, memory, or response
  limits;
- the constraint candidate or another prototype demonstrates a reproducible
  correctness, diagnostic, incremental, agent-task, or whole-system efficiency
  advantage on semantically equal corpora; or
- independent implementation or formal review finds that the proposed local
  algorithm does not conform to the existing judgments.

`F-M1B-002-TYPES` is satisfied by the owner-approved selection. Production
M1B-002 is unblocked but must still complete its focused authority patch,
red-green implementation, independent checks, measurements, and portability
gates. The experiment itself changed no Core-0 behavior.
