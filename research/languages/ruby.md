# Ruby

C1 selected-mechanism screening: 2026-09-29. Selected Ruby 3.4 official references
replace the inherited master-documentation basis for these questions.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Sources and findings

- [Proc](https://docs.ruby-lang.org/en/3.4/Proc.html): lambdas use local
  return/break and stricter arity; ordinary procs have different argument handling
  and can target enclosing method/yield control. Escaped non-lambda return/break
  can raise LocalJumpError when its destination no longer exists.
- [Refinements](https://docs.ruby-lang.org/en/3.4/syntax/refinements_rdoc.html):
  local refinements address unintended effects of global monkey-patching.
  Activation is lexical. A helper method defined outside the active region does
  not acquire that region's lookup simply because it is called from there.

Strength: blocks and local extensions make fluent user-defined APIs possible
without a special language construct for every operation. Contrary cases: a
callable's arity/control destination matters, and a visually similar direct call
and earlier-defined wrapper may resolve differently. Lexical stability avoids
global mutation but makes code-definition context part of diagnosis.

## ANVL hypothesis and overlap

F07/F09/F10/F11/F23; B3/B4/B6/B8/B9. Reuse
[access research](../../experiments/access-model-001/research.json) and the
[shared API comparison](../../experiments/process-018/dynamic-api-screening.md).
Rust/Gleam callable work and OCaml/Eiffel/module abstraction are overlapping
questions, not additional closure or extension implementations.

**Hypothesis:** ordinary calls plus explicit callback escape/control rules and
lexically inspectable composition can deliver readable blocks without surprising
nonlocal exits or lookup. Compare with block sugar and scoped extension candidates
on a resource API and two-provider abstraction. Include wrong arity, repeated
invocation, callback escape, an earlier-defined wrapper and conflicting providers.
Freeze valid outcomes before measuring diagnosis, call-site density and repairs.

**Disposition/owner:** candidate library/syntax comparison, B3/B4/B6/B8/B9 before
callable/resource and module-resolution APIs freeze. Prerequisites: explicit
capture/lifetime/control and lookup contracts plus a pinned interpreter for Ruby
replay. New nonlocal control or resolution rules need approval. Reopen for a real
API whose explicit form is materially harder to use or diagnose.

## Historical and execution limits

The refinements reference supplies a specific motivation for limiting global
patch effects; it is not evidence for Ruby's broader adoption trajectory. The
versioned 3.4 baseline is intentional, not a claim to be newest. No interpreter
run, performance result or Rails/framework capability claim. B3 can compare
current-host callable alternatives without waiting for a Ruby installation.

## 2026-10-12 check

No corrections. **Ruby 4.0.0** (released 25 December 2025) is now the current
release line. The 3.4 baseline above is still the intended scope for the
existing claims. The [4.0 NEWS](https://docs.ruby-lang.org/en/4.0/NEWS_md.html)
records these changes:
- `Ractor::Port` replaces `Ractor.yield`/`Ractor#take`; Ractors are described as
  "closer to leaving experimental status".
- `Set` is now a core class.
- ZJIT and Ruby::Box are experimental.
- RBS 3.10.0 is bundled.

New evidence from the 4.0 docs: run-time-exhaustive `case/in` pattern matching
with guards and `deconstruct` hooks, `Data.define` value objects with `#with`,
and `Exception#cause`. No execution.
