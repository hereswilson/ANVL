# Forth

Screened 2026-09-29: stack composition, staging, recovery and portability.
F07/F19/F20/F22/F23/F28/F32/F33; P09; B3/B5/B6/B7/B8/B10.
[Index](README.md) · [Shared comparison](../../experiments/process-018/representation-contract-screening.md)

## Primary evidence and limits

The committee's [usage requirements](https://forth-standard.org/standard/usage)
were inspected at 3.1 and 3.4: types describe objects, type checking is not
required, and incorrect types create an ambiguous condition. Interpretation,
execution and compilation semantics are distinct; an implementation may represent
definitions in several ways. A stack count or short definition is not type,
lifetime or authority evidence. These are the online standard's selected sections,
not every Forth dialect; user comments/proposals below them are not normative text.

The optional exception word set's [CATCH](https://forth-standard.org/standard/exception/CATCH)
and [THROW](https://forth-standard.org/standard/exception/THROW) specify control
transfer and restored stack depths. THROW's rationale explicitly warns that
restored-depth slots need not retain their original values. This is not general
memory, resource or external-effect rollback. Its sample implementation is not a
portable implementation recipe for every system's hidden stacks and resources.

Gforth's rolling [stack-effect tutorial](https://gforth.org/manual/Stack_002dEffect-Comments-Tutorial.html)
uses before/after stack comments and recommends factoring for readability.
These comments explain an interface; they are not automatically enforced static
types. The implementation tutorial's cell-size examples are not a universal ABI.
The [documentation requirements](https://forth-standard.org/standard/doc) are a
route for a later target/environment inventory, not a completed embedded audit.

Contrary review covered weak checking, ambiguous conditions, staging distinctions,
recovery state and readability obligations. No gforth or pforth command was found
on this Windows PATH; no system was installed or executed. Hardware footprint,
real-time behavior and compiler speed are unmeasured. Standardized environmental
dependencies show portability constraints; they do not establish why Forth was
more or less successful historically. A historical implementation study remains
required before using small-system claims to select an ANVL execution model.

## Overlap, hypothesis and development route

[Scheme](scheme.md)/[Racket](racket.md)/[Zig](zig.md) already route staging through
B6; [Common Lisp](common-lisp.md) routes recovery policy there too. Forth is a
useful contrasting composition model, not a reason for another backend or DSL.

Our hypothesis: typed, effect-labelled pipeline summaries can retain compact
composition while reducing hidden stack reasoning. Compare current named-value
calls, library composition and a generated semantic view on the same transform.
The simplest named-value program remains the baseline. A proposal loses if total
diagnosis/repair work grows even when source tokens shrink. AI-generated stack
comments require checker correspondence and stale-summary controls; concise prose
must not become trusted type evidence.

**Reuse explicit composition/staging contracts; decline an unchecked public stack
model for the current typed baseline; defer new notation.** PROCESS-018 owns the
screening. B3/B5 checks lifetime/callable/resource composition; B6 checks expansion
authority and recovery; B8/P09 owns equal-budget repair tasks; B7/B10 requires a
real target, ABI and measurements before small-system claims. Shared falsifiers
cover mismatched cell meanings, compile-time host effects and non-rollback.
Pin dialect, word sets, cell width, environment and implementation before a runtime
trial. New notation/runtime/dependencies retain approval gates. Reopen for a real
composition or footprint bottleneck; no density or performance advantage is proved.

## 2026-10-12 check

- Version context: forth-standard.org presents itself as the official site of the
  Forth 2012 Standard and the Forth200x committee; later Forth200x drafts are
  drafts, not a newer published standard. Gforth's latest numbered release is
  0.7.3 ([gforth.org](https://gforth.org/)); the online manual cited above states
  it documents version 0.7.9_20180815, so "rolling" here means that snapshot.
- No corrections to the prose above. The matrix details add :NONAME, Gforth
  closures/quotations (Gforth-only), THROW/ABORT propagation and the absence of
  static generics in the standard.
