# Decision 0038: Dedicated checked-source elaboration

- Status: accepted
- Date: 2026-09-02
- Owner: hereswilson
- Milestone: M1F-004

## Decision

ANVL will add one compiler-internal `anvl-elaborate` stage after accepted
parsing, resolution, type and effect checking, and semantic materialization.
The stage consumes the accepted immutable syntax structure, `ResolvedGraph`,
`CheckedGraph`, exact `BuildGraph` subjects and provenance, and a compact
`CheckedLoweringFacts` side table. It emits the existing validated
`anvl-tsg-exec/0.2` `ExecutableGraph` or a closed error.

The side table retains only semantic choices that cannot safely be recovered:
canonical scalar literal payloads, structural binder declarations, the exact
binder selected by each local read, exact direct-call callee symbols, and
parameter/argument associations when canonical function types do not already
make them unambiguous. It is not a second body tree, resolver, or type checker.
Names, source positions, trivia, allocation order, and session state do not
enter semantic binder identity.

Executable TSG remains the sole input to Core SSA. The runtime remains
frontend-independent, and no accepted source-to-SSA bypass is permitted. The
first production task is limited to existing `u8` and `bool` scalar operations,
immutable locals with distinct active-path names, `if`/`else`, direct monomorphic calls,
read-only scalar parameters, and ordinary block-tail return. Everything else
fails closed at this projector boundary.

The exact TDD oracles, differential comparisons, negative controls, budgets,
two-host reproduction, stopping rules, rollback, and claim limits are governed
by `experiments/source-lowering-001/proposal.md` and its hashed owner packet.

## Consequences

The design adds one narrow crate and compact checked-fact plumbing. In return,
checking owns judgments, semantic materialization owns exact subjects,
elaboration owns projection, runtime owns execution, and SSA owns lower
control/data form. The seam is deterministic, independently testable,
inspectable, reversible, and avoids both frontend logic in the runtime and a
second complete checked-body IR.

This decision does not implement the stage, change ANVL source semantics,
stabilize an internal schema, complete M1F-001, substitute for independent
review, activate M2, or authorize excluded language constructs.

## Rollback and reopen triggers

Rollback removes `anvl-elaborate`, its workspace edge, and the compact checked
facts while retaining the M1F-003 arithmetic bridge and all accepted syntax,
semantic, executable-TSG, runtime, and SSA assets.

Reopen if exact bindings or calls require repeated lookup or inference; exact
subjects require coordinate-based identity; a dependency cycle appears; graph
validation cannot reject partial output; semantic observations disagree; a
frozen mutation survives; the compact side table becomes a shadow body tree;
or another hard-pass architecture satisfies the same evidence with materially
less code or coupling.

Repository owner `hereswilson` approved the exact bounded architecture and
later TDD implementation boundary on 2026-09-02.

Decision 0039 supersedes only this decision's accidental inclusion of lexical
shadowing; the authoritative `NAM-005` rejection rule and all other boundaries
remain unchanged.
