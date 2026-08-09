# Decision 0014: canonical formatting and reuse-aware incremental reparse

- Status: accepted
- Date: 2026-08-09
- Scope: M1A-005 formatting, round-trip properties, and the M1A incremental-parser exit gate
- Core source semantics changed: no; this makes syntax normalization and incremental behavior executable

## Context

M1A-005 named a formatter and round-trip/idempotence properties but did not
define a canonical layout, accepted-input policy, formatter limits, or the
equivalence relation being tested. The M1A exit gate also required an
incremental lossless parser while M1A-001 through M1A-004 intentionally
deferred incremental lexing and parsing. No syntax obligation exposed either
gap, so the milestone could appear covered without meeting its stated exit.

Stage-0 needs an implementable contract without pretending that formatting
already preserves semantics that do not yet exist or that allocation reuse is
the same as sublinear parsing latency.

## Evidence and alternatives

- Go's official formatter establishes the value of one canonical style, while
  the `go/format` documentation makes formatter version pinning explicit:
  https://go.dev/blog/gofmt and https://pkg.go.dev/go/format
- Rust's official style-guide RFC separates a reviewable style contract from
  a particular formatter implementation:
  https://rust-lang.github.io/rfcs/2436-style-guide.html
- Prettier documents AST reprinting, comment preservation difficulty, and why
  minimizing style options matters. Its Wadler-style document algebra is a
  sound future option if measured programs justify wrapping:
  https://prettier.io/docs/rationale and
  https://prettier.io/docs/option-philosophy and
  https://prettier.io/docs/technical-details
- Roslyn's official syntax model is immutable and full fidelity;
  `WithChangedText` incrementally parses minor changes and reuses internal
  structure:
  https://learn.microsoft.com/en-us/dotnet/csharp/roslyn-sdk/get-started/syntax-analysis
  and
  https://learn.microsoft.com/en-us/dotnet/api/microsoft.codeanalysis.syntaxtree.withchangedtext
- Tree-sitter edits an old tree and reparses with it, demonstrating the useful
  public contract of clean-parse equivalence plus observable reuse:
  https://tree-sitter.github.io/tree-sitter/using-parsers/3-advanced-parsing.html

| Approach | Result | Reason |
| --- | --- | --- |
| Configurable formatter with width-sensitive document algebra | Deferred | No programs or user evidence yet justify options, wrapping complexity, or another internal representation. |
| One small token/tree formatter with no wrapping | Selected | Gives stable diffs, exact portable tests, bounded work, and no dependency. |
| Claim semantic equivalence now | Rejected | Types, effects, TSGs, and execution are not implemented; syntax-structure equivalence is the strongest honest current oracle. |
| Region-incremental lexer and parser | Deferred pending measurement | It adds edit-boundary, recovery, cache, and invalidation complexity before a representative editor workload exists. |
| Clean parse followed by exact subtree grafting | Selected for Stage-0 | It closes the observable reuse contract and validates the tree architecture without making an unsupported latency claim. |

## Stage-0 formatting contract

1. The guide's canonical-formatting table is normative. There are no style
   options and no host-dependent defaults.
2. Formatting accepts only complete build-accepted whole-file parses. Invalid
   analysis trees and deterministic limit exhaustion return stable library
   errors (`syntax_rejected` and `limit_exceeded`) with no partial text.
3. Nontrivia leaf kinds and exact token text remain ordered and unchanged.
   Comments retain order and spelling except that logical line endings become
   LF. Other trivia is regenerated.
4. Output is byte-idempotent. A clean parse of it must be build accepted and
   reproduce the input grammar-node kinds and nontrivia leaf kinds/text.
5. That oracle is syntax equivalence, not a premature semantic proof. Once M1C
   provides typed semantic graphs and executable semantics, the property suite
   must additionally compare those authoritative observations.
6. Operations and output bytes are deterministically bounded. Failure does not
   expose partial output.

## Stage-0 incremental contract

1. One edit replaces a UTF-8 scalar-boundary byte range in a source that has a
   complete lossless prior parse. The result is observably equal to a clean
   lex/parse under the same authority and deterministic limits.
2. After the clean parse, the implementation grafts every maximal old green
   subtree wholly outside the edited range when its mapped new range has the
   same kind, exact full text, and identical child structure. Reused node and
   non-overlapping byte counts are returned as evidence.
3. The implementation is incremental in immutable-tree identity and downstream
   cache preservation, not yet in asymptotic lex/parse work. Documentation and
   benchmarks must say this plainly.
4. Region-incremental lexing/parsing becomes a candidate only after recorded
   editor workloads identify a latency target the clean-parse baseline misses.
   The optimized path must retain clean-parse differential testing and a safe
   fallback.

## Consequences

M1A obtains testable obligations for everything in its exit gate. The initial
implementation stays dependency-free and deliberately small. Canonical output
can evolve only through authority governance, and later optimization must earn
its complexity through measurements without changing observable syntax.
