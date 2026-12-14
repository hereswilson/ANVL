# Dada

**Documentary review complete for the [February 21, 2026 source snapshot](https://github.com/dada-lang/dada/tree/3b6b734230898ba4f8c0ecb4af98df4f9d2179a1); reviewed December 14 UTC.**
[Source map](../language-matrix/profiles/dada.md) · [Individual questions](../language-matrix/detail-profiles/dada.md).
No Dada execution or permission-safety qualification. The
[project site](https://dada-lang.org/) describes a Wasm component goal during a redesign.
Read the [pinned grammar](https://github.com/dada-lang/dada/blob/3b6b734230898ba4f8c0ecb4af98df4f9d2179a1/spec/src/syntax/items.md) and implementation separately from
the author's later ownership proposals. A release or changed source reopens
the affected questions without invalidating the historical snapshot.

## A useful disagreement

The [grammar](https://github.com/dada-lang/dada/blob/3b6b734230898ba4f8c0ecb4af98df4f9d2179a1/spec/src/syntax/expressions.md) puts AND inside OR. The
[parser](https://github.com/dada-lang/dada/blob/3b6b734230898ba4f8c0ecb4af98df4f9d2179a1/components/dada-parser/src/expr.rs) and [fixture](https://github.com/dada-lang/dada/blob/3b6b734230898ba4f8c0ecb4af98df4f9d2179a1/tests/syntax/expressions/operator_precedence/logical.dada) put OR inside AND.
The fixture's mixed expression ends in true, so either grouping would give
the same value. Its AST assertion distinguishes the trees but endorses the
parser choice, and it skips generation. A small input change exposes the
difference without running Dada:

| Expression | Grammar prediction | Parser grouping prediction |
| --- | --- | --- |
| `true \|\| false && false` | true | false |
| `(true \|\| false) && false` | false | false |

ANVL's [grammar](../../spec/grammar/core0.ebnf) and
[short-circuit test](../../crates/anvl-wasm/tests/delivery_vertical.rs)
already cover these distinct results and skipped versus executed traps.
That test observes the interpreters and checks emission and admission, not
engine execution. **B9/B10:** at the next backend change, reuse the pair
against the actual target if not already covered there. Force the wrong
grouping in a control and require the first case to fail. No second syntax
suite or new language rule is needed.

## A phase matters more than a green label

The [compile command](https://github.com/dada-lang/dada/blob/3b6b734230898ba4f8c0ecb4af98df4f9d2179a1/components/dada-lang/src/main_lib/compile.rs) checks diagnostics. The
[run command](https://github.com/dada-lang/dada/blob/3b6b734230898ba4f8c0ecb4af98df4f9d2179a1/components/dada-lang/src/main_lib/run.rs) requests bytes but discards them. The
[emitter](https://github.com/dada-lang/dada/blob/3b6b734230898ba4f8c0ecb4af98df4f9d2179a1/components/dada-codegen/src/cx.rs) builds a Core module, not a component wrapper.
The [signature checker](https://github.com/dada-lang/dada/blob/3b6b734230898ba4f8c0ecb4af98df4f9d2179a1/components/dada-ir-sym/src/check/signature.rs) models futures while
[lowering](https://github.com/dada-lang/dada/blob/3b6b734230898ba4f8c0ecb4af98df4f9d2179a1/components/dada-codegen/src/cx/generate_expr.rs) handles await synchronously. Don't infer scheduling,
host access or a working export from those earlier phases.

For **B8**, borrow [span-specific probes](https://github.com/dada-lang/dada/blob/3b6b734230898ba4f8c0ecb4af98df4f9d2179a1/components/dada-lang/src/main_lib/test/expected.rs), not an aggregate
success flag. The [constructor fixture](https://github.com/dada-lang/dada/blob/3b6b734230898ba4f8c0ecb4af98df4f9d2179a1/tests/syntax/expressions/primary/constructor.dada) marks an expected
internal failure. The [test formatter](https://github.com/dada-lang/dada/blob/3b6b734230898ba4f8c0ecb4af98df4f9d2179a1/components/dada-lang/src/main_lib/test.rs) can report it as a
pass with annotations; the expected-unwind path does not require the same
fault. Compare a plain diagnostic to a revision-bound span plus phase on
the same repairs. Include an unrelated crash, skipped backend and stale
span. Stop on any false success; otherwise compare correct first fixes,
elapsed time and total tokens. No agent advantage has been demonstrated.

## The ownership idea to retain

The author proposes [sharing flat field values](https://smallcultfollowing.com/babysteps/blog/2026/02/14/sharing-in-dada/) and
[packaging an owner with dependent views](https://smallcultfollowing.com/babysteps/blog/2026/02/27/dada-internal-references/). Shallow copies
can retain heap storage at the cost of larger stack values. The
[liveness predicate](https://github.com/dada-lang/dada/blob/3b6b734230898ba4f8c0ecb4af98df4f9d2179a1/components/dada-ir-sym/src/check/live_places.rs) in this pin is a placeholder and the
share operation is unfinished in code generation. This isn't evidence
to relax ANVL's non-escaping access rules.

**B3/B6:** when a text consumer needs to retain selections after moving
a buffer, first compare copied fields with checked offsets into immutable
storage. For `aéz`, the UTF-8 byte interval [1, 3) must select `é`;
[2, 3) splits the character. Reject a stale view after replacement even
when the new buffer has the same size. Check retention, peak live bytes,
stack growth and latency before considering a new type mechanism. Keep
copies if correctness or memory retention regresses. Revisit Dada on
implemented liveness and destruction, or real component exports and a
runnable host example.
