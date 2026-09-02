# Proposed Decision 0038: checked source elaborates through one executable-TSG seam

## Decision requested

Approve **C04, a dedicated post-check elaboration stage**, and authorize a later
`M1F-004` production task for the bounded first slice below. This approval would
not implement the stage, alter ANVL source semantics, stabilize an internal
schema, complete M1F, satisfy M1F-001's independent review, or activate M2.

## Why this is the actual gap

ANVL already has both ends of the missing bridge:

1. accepted syntax, resolution, type/effect facts, implicit ownership
   operations, and exact semantic definition subjects; and
2. a closed `anvl-tsg-exec/0.2` graph that the primary interpreter executes and
   `anvl-ssa::lower_program` lowers to verified Core SSA.

The current `anvl-change` adapter proves that real source can cross that bridge
for one arithmetic expression, but it deliberately reconstructs a tiny subset
of semantic choices and belongs to change analysis. Generalizing it there
would create the wrong compiler owner. Making v1 `BuildGraph` executable would
contradict Decision 0028 and create a dependency cycle. Direct source-to-SSA
would contradict Decision 0031 and erase an important differential oracle.

The missing information is narrower than another IR: lexical binding identity,
the exact binding selected by each local read, direct-call selection, and
canonical scalar literal payloads are known during checking but are not retained.

## Selected architecture

Add a compiler-internal `anvl-elaborate` crate. Its only production operation is
conceptually:

```text
accepted syntax snapshot
+ accepted ResolvedGraph
+ accepted CheckedGraph and compact lowering facts
+ complete elaborated BuildGraph exact subjects/provenance
----------------------------------------------------------
validated anvl-tsg-exec/0.2 ExecutableGraph or closed error
```

The dependency direction is:

```text
syntax -> resolve -> type -> semantic -> runtime -> ssa
                    \____________________/
                         elaborate
```

More precisely, `anvl-elaborate` may depend on syntax, resolve, type, semantic,
and runtime. Nothing below it depends on `anvl-elaborate`; therefore no cycle is
introduced. The runtime continues to accept an executable graph and does not
learn how to parse, resolve, or check source. Core SSA continues to accept only
the executable graph.

The type checker retains a compact, sorted `CheckedLoweringFacts` side table:

- canonical scalar literal payload by checked expression id;
- structural checked binder descriptor for each parameter/local declaration;
- the same descriptor selected by each local read;
- exact resolved symbol id selected by each supported direct call; and
- parameter/argument mode association where it is not already unambiguous in
  the accepted canonical function type.

These are semantic decisions already made by checking. The table is not a
second body tree: it contains no child graph, blocks, statement lists, control
flow, executable node indices, or duplicate expression type/effect records.
The immutable syntax snapshot supplies ordered structure. Existing
`CheckedExpression`, `TypedOperator`, and `CheckedOperation` records supply
types, effects, operators, and ownership operations. `BuildGraph::subject`
supplies exact definition ownership.

Temporary checked binder descriptors use the resolved owning function symbol,
structural scope ordinal, and binder ordinal. The elaborator replaces the owner
symbol with the exact definition subject to construct `BinderId`. Names, byte
positions, trivia, map order, allocation order, sessions, and processes never
enter binder identity. Source expression ids and provenance may locate facts
inside the one accepted snapshot, but they are excluded from semantic hashes.

Definitions are indexed in a deterministic declared order frozen by the later
task, and the full subject-to-`DefinitionIndex` map is created before bodies so
direct and recursive calls do not duplicate definitions. Nodes are emitted in
a deterministic structural traversal. Every output passes
`ExecutableGraphBuilder::finish`; a graph is never returned early or partially.

## Bounded first production slice

The later `M1F-004` task should accept only:

- existing `u8` and `bool` literals and supported scalar arithmetic;
- immutable `let` bindings;
- local reads, nested scopes, and lexical shadowing;
- `if`/`else` expressions;
- direct monomorphic function calls;
- default/read-only `u8` and `bool` parameters; and
- ordinary block-tail/fallthrough return.

It should reject before graph construction any mutable local, `take`, `inout`,
loop or abrupt control, aggregate or pattern, contract, host or allocator
operation, generic or function-value call, or unsupported module/package shape.
The source language may already accept those constructs; this bounded projector
must report an internal unsupported-frontier result and must not assign them new
behavior.

The slice is useful rather than merely arithmetic. For example, its frozen
corpus should include the equivalent of:

```anvl
module main;
fn choose(flag: bool, x: u8, y: u8) -> u8 !{panic} {
    if flag { x + 1_u8 } else { y }
}
fn main() -> u8 !{panic} {
    let base = 40_u8;
    choose(true, base, 1_u8)
}
```

Exact spellings must be taken from accepted parser/type fixtures when the
production corpus is frozen; this example is explanatory, not new authority.

## Test-first implementation contract

Before production code exists, freeze a focused test that fails because the
public compiler-internal elaboration function and checked side facts do not
exist. Keep that test unchanged through green. The test portfolio must cover:

- exact graph structure, node facts, definition subjects, binder descriptors,
  call targets, parameter modes, child roles, and branch order;
- source interpreter, executable-TSG interpreter, Core-SSA interpreter, and an
  independent expectation model agreeing on complete semantic observations;
- alpha-renaming and trivia metamorphics preserving binder/node identity where
  authority says they should, while shadowed bindings remain distinct;
- boundary arithmetic, both `if` branches, nested lets, calls before/after
  declaration if accepted, argument order, call chains, recursion only if the
  existing accepted frontend and limits make it bounded and unambiguous;
- fail-closed missing literal, binder, read, call, type/effect, subject,
  provenance, or unsupported-kind facts; and
- seeded faults for branch swap, argument swap, wrong call target, name-based
  binder reuse, source-coordinate identity, skipped graph validation,
  re-inferred type/effect, direct source-to-SSA, and accepting an excluded form.

No majority vote resolves disagreement. Each disagreement becomes a durable
reduced regression. Tests must distinguish invalid projector input, a bounded
incomplete evaluation, panic, resource abort, and ordinary return.

The focused task adds no third-party dependency or unsafe code. Its initial
budgets are no more than 900 nonblank noncomment production lines across the
new crate and minimal checked-fact support, 1,800 corresponding test/fixture
lines, 120 seconds focused validation, and 1 GiB peak working set on each of
Windows and locked/offline Ubuntu/WSL. Exceeding a budget stops for review; it
does not justify deleting tests or widening claims. Measurements, exact source
hashes, and canonical two-host results are required before completion.

## Tradeoffs

The new crate and side-fact API add a real seam and some plumbing. In return,
each layer has one job: the checker owns judgments, semantic materialization
owns exact subjects, elaboration owns projection, runtime owns execution, and
SSA owns lower control/data form. That separation is easier to test, explain,
cache later, and inspect with an AI agent than a hidden syntax reconstruction.

A complete checked-body IR like rustc THIR or Kotlin FIR would make projection
straightforward and is a credible fallback. It would also duplicate ANVL's
already complete executable TSG, consume more memory, require another evolving
node schema, and add a translation whose only first-slice purpose is to be
translated again. The compact side table keeps the semantic decisions that
cannot safely be recovered and nothing more.

Putting projection in `anvl-runtime` uses fewer crates, but couples the primary
semantic machine to frontend syntax and resolution. Moving executable graph
types below `anvl-semantic` could also work, but it causes a broad migration
before evidence shows that C04 cannot scale. Direct-to-SSA is shortest in small
LLVM or Cranelift frontends, yet it is unacceptable here because it bypasses
the already accepted source-semantics authority.

The first slice intentionally says nothing about the hardest ownership and
cleanup paths. That keeps the initial proof obligation small, but means success
only validates the architecture for scalar locals, structured branching, and
read-only calls. `take`, `inout`, contracts, loops, aggregates, allocation, and
host effects each require later preregistered frontier expansions.

## Stopping, rollback, and reopen triggers

Stop the later task if checked facts cannot identify local references and calls
without repeating lookup or inference; exact subjects cannot be joined without
source-coordinate identity; dependency edges cycle; the full output verifier
cannot reject partial graphs; source/TSG/SSA observations disagree; a seeded
fault survives; or the bounded slice requires an additional complete IR.

Rollback removes `anvl-elaborate`, its workspace edge, and the compact checked
lowering facts, restoring the M1F-003 private arithmetic adapter. Syntax,
resolution, type checking, v1 semantic graphs, executable TSG, interpreters,
Core SSA, decisions, and saved public artifacts remain valid.

Reopen this architecture if measured implementation shows the compact side
table becoming a shadow body tree; C04 exceeds its budgets while C05 stays
smaller or safer; incremental use requires a different ownership boundary; an
independent reviewer finds correlated source/TSG behavior; or another hard-pass
candidate satisfies every frozen test with materially less code and coupling.

## Evidence and confidence

The audit covers seven local code facts and 28 obligations. Research records 32
primary/official sources across Rust, Swift, Kotlin, Go, GCC, LLVM/MLIR, Flang,
Cranelift, Roslyn, CompCert, CakeML, WebAssembly, Salsa, SSA construction, ANF,
and Nanopass design. Eight findings are deliberately contrary. Nine candidates
were scored under frozen weights and seven hard constraints; four passed all
hard constraints. C04 scored 492/500 and remained first in every leave-one-axis-
out sensitivity run. The dependency-free checker passed four focused tests and
detected all ten seeded comparison faults.

Confidence is high in the stage placement, medium in the compact side-fact
shape, medium-high in first-slice feasibility, and intentionally unclaimed for
performance or general-language coverage until the test-first production task
runs. The comparison is structured engineering judgment, not a proof of
optimality.
