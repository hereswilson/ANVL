# Stored-field reachability repair — 2026-09-07

Authority: TYP-004 and OWN-001 in the unified guide. No new language rule.
Recursion is a property of actual inline storage, not arbitrary type arguments.

## Evidence and correction

The first source regression rejected a valid `Phantom<Node>` as T3006. Direct
source cycles without function bodies already reported T3006; the earlier
T3007 observation was not sufficient evidence that source storage checking had
missed them. Later Copy traversal exhausted its budget and cleared the prior
diagnostic. Separately, the public storage walker did ignore canonical types;
direct canonical nominal/tuple/array regressions now cover that path explicitly.

The replacement computes each declaration's inline nominal edges and stored
parameter ordinals. Empty summaries grow to a fixed point. A nominal argument
is followed only when its formal parameter reaches an inline field. Exact
prelude Box stops traversal; Option/Result do not. A subsequent iterative graph
search detects cycles. Canonical and template-derived stored representations
share this analysis. Ownership derivation is skipped after T3006, preserving
the storage diagnostic instead of exhausting Copy classification on invalid
storage.

## Approaches evaluated

- Traverse every type argument: existing failing phantom regression; rejected.
- Expand complete instantiated fields recursively: risks unbounded recursive
  types and unnecessary allocations; not chosen.
- Finite parameter summaries plus graph reachability: chosen. The domain is
  finite sets of input symbols and parameter ordinals. Transfer is monotone:
  more known stored parameters can add edges, never remove them. Iteration
  starts empty. Existing operation/depth limits stop analysis with T3007 rather
  than accepting an incomplete result. This does not instantiate recursive types.

This is an application of established monotone fixed-point analysis, not a
novel algorithm or a formal proof of our implementation. Primary references:
[LLVM dataflow introduction](https://clang.llvm.org/docs/DataFlowAnalysisIntro.html)
and [Cornell iterative analysis notes](https://www.cs.cornell.edu/courses/cs4120/2022sp/notes.html?id=iterative).
Both explain convergence for finite-height domains and monotone transfer.

## Validation and limits

Controls include direct/mutual/alias cycles, tuple/array storage, Option/Result,
Box and indirect wrappers, phantom and selectively stored generic arguments,
multiple propagation rounds in both declaration orders, finite nested wrappers,
function-parameter diagnostic preservation, and direct canonical graphs.
A scalar-only public storage fixture needs five charged operations (four
reject); nested tuple depth two passes and depth one rejects.

This repair does not certify all checker allocations as admission-budgeted.
Existing source/template preparation remains separate. Full-scan fixed-point
iteration is intentionally simple; a dependency worklist is a possible measured
optimization if larger catalogs justify it. Final unchanged performance gates,
whole-value SSA ownership, mandatory checked admission, consumer migration and
LOG-002 remain open. See results.json for actual suite outcomes.
