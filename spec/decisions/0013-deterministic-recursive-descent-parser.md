# Decision 0013: deterministic recursive-descent parser and recovery

- Status: accepted
- Date: 2026-07-31
- Scope: M1A-004 parser implementation and conformance behavior
- Core source semantics changed: no; this closes lexer/grammar and determinism gaps

## Context

M1A-004 must implement the normative EBNF as a lossless parser for valid,
invalid, and incomplete input. Two details were not executable as written.
First, a wall-clock timeout can vary across machines and therefore cannot also
select an authoritative deterministic recovered tree. Second, maximal-munch
lexing produces one `>>` token, while nested type arguments require two `>`
terminals.

The implementation choice also needs a bounded, documented recovery policy;
otherwise different local choices could silently become Stage-0 behavior.

## Evidence and alternatives

- The official rust-analyzer syntax guide describes a lossless, resilient
  hand-written recursive-descent plus Pratt parser and notes that reparsing
  from scratch is often fast enough. Its architecture requires parsing to
  return a tree plus errors rather than fail on malformed source:
  https://rust-analyzer.github.io/book/contributing/syntax.html and
  https://rust-analyzer.github.io/book/contributing/architecture.html
- Roslyn's official syntax model preserves every source detail, represents
  skipped and missing tokens, and exposes immutable trees:
  https://learn.microsoft.com/en-us/dotnet/csharp/roslyn-sdk/work-with-syntax
- Tree-sitter's official grammar documentation provides generated incremental
  parsing and error nodes, but would introduce a second grammar authority and
  runtime at this trust boundary:
  https://tree-sitter.github.io/tree-sitter/creating-parsers/3-writing-the-grammar.html
- CPCT+ substantially improves LR recovery, but searches minimum-cost repair
  sets and relies on a timeout. Core-0 explicitly rejects a global-minimum
  claim and requires deterministic structural budgets:
  https://doi.org/10.4230/LIPIcs.ECOOP.2020.6

| Approach | Result | Reason |
| --- | --- | --- |
| Parser generator or Tree-sitter | Rejected for Stage-0 | Adds a grammar/runtime authority and dependency before the small Core-0 grammar demonstrates need. |
| LR minimum-cost repair search | Deferred | Better cascade behavior is plausible, but search and timeout behavior exceed the frozen deterministic requirement. |
| Hand-written recursive descent over the EBNF | Selected | Direct production-to-kind mapping, explicit control-head context, bounded work, and no new dependency. |

## Stage-0 parsing contract

1. Every EBNF production creates its generated syntax-kind node. Repetition
   tiers retain operands and operators in source order. Ordinary binary tiers
   are folded left by semantic consumers, prefix operators are folded from
   right to left, and postfix suffixes are folded left.
2. Trivia is attached to the following consumed token; trivia before EOF stays
   before EOF. This ownership rule is observable but has no source semantics.
3. Parentheses restore record-initializer parsing inside `if`, `while`, and
   `match` heads. Otherwise a `{` after a path starts the control body.
4. While a type-argument production expects `>`, one lexical `>>` may be
   consumed as two exact-text `greater` leaves. No other compound token splits.
5. A missing required token at a grammar follower or EOF inserts one missing
   leaf and emits P1101. Otherwise unexpected tokens are grouped in one error
   node with skipped leaves until the expected token or the production's
   synchronization set, and P1102 is emitted. Closing delimiters, separators,
   semicolons, declaration/statement starters, and EOF are the synchronization
   classes appropriate to their productions. Ties always prefer consuming an
   expected token, then synchronization/insertion, then left-to-right skipping.
6. Each consumed token, constructed grammar/error node, and inserted missing
   leaf charges the caller's deterministic operation budget. Every constructed
   node charges the node budget. Recursive grammar entry charges the declared
   depth budget. Exhaustion replaces the attempted partial parse with a source-
   preserving source-file/error fallback, reports `complete: false`, and emits
   P1103 at the first unprocessed byte.
7. A caller deadline or cancellation aborts without returning a conformance
   tree. Completed trees depend only on source, authority version, and declared
   deterministic limits.
8. Analysis returns the recovered tree. Build acceptance requires a complete
   lexical and parse result with no missing, skipped, or error elements.

## Consequences

The parser stays small, safe, reproducible, and independently testable. More
advanced recovery or incremental region reparsing remains eligible only after
the baseline corpus shows a measured cascade or latency problem.
