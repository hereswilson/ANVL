# What would make ANVL useful?

ANVL aims to be a standalone language in which people and coding agents can
write, check, change and run ordinary programs. A useful test is whether a
developer can follow a diagnostic, repair a mistake and predict how the
program behaves on its next input. The [README](README.md) has programs to
try. The [design handbook](DESIGN.md) connects the design to its evidence
and open questions.

## A path from programs to a toolchain

- **Everyday use.** Make small programs practical, including boundary inputs,
  clear failures and useful error locations. A missing operation discovered
  while building a program gives the compiler a concrete test case.
- **Native execution.** Pursue a short edit-to-run cycle and efficient release
  builds while preserving specified behavior. The [performance goals](examples/basics/PERFORMANCE-GOALS.md)
  describe targets. Compare equivalent work on the same machine and report
  failed comparisons too.
- **Self-hosting.** Rust bootstraps the current implementation. The longer
  goal is an ANVL toolchain written in ANVL, with the transition described in
  [Decision 0046](spec/decisions/0046-bounded-streaming-host-and-anvl-bootstrap.md).

## A database as a test of the language

[Decision 0010](spec/decisions/0010-staged-proof-application-portfolio.md)
includes an embedded transactional database among the intended applications.
One earlier question is how clearly an ordinary ANVL program can express a
query. Given a group of offers, discard ineligible rows, select the cheapest
remaining offer per group, break ties consistently and report groups with
no match. Check the result against hand-worked examples and a separate SQL
implementation.

That test could expose limits in types, collections, diagnostics or execution.
It leaves query syntax open. Transaction isolation, durability and recovery
would need separate demonstrations before making database claims.

See [PLAN.md](PLAN.md) for the next program to investigate and how to check it.
