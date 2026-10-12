# Oberon

Screened 2026-09-29: explicit modules, extensible data and implementation economy
for B4/B7/B9/B10 (F07/F10/F13/F18/F30/F31). Distinguish Oberon-07 from earlier
Oberon, Oberon-2 and the Oberon-0 teaching compiler.

[Index](README.md) · [Shared comparison and replay](../../experiments/process-018/interactive-screening.md)

## Primary evidence and contrary search

Wirth's [Oberon-07 report](https://people.inf.ethz.ch/wirth/Oberon/Oberon07.Report.pdf),
revisions 1.10.2013 / 3.5.2016. Inspected 1, 4, selected 6.3-6.5, 8.1, 10.1 and
11/11.1; not every operator/control rule or a compiler implementation.

The report provides explicit imports/exports, private record fields and record
extension. Exported variables are read-only to importing clients; this is not a
claim of transitive object immutability. Modules initialize on loading. Procedure
values cannot be nested local procedures, and procedure result types exclude
records/arrays; the compact model is not general captured-callable support.
Failed type guards abort. Optional SYSTEM facilities are implementation-dependent,
can bypass typing/corrupt memory, and are intended for low-level modules. Our
inference: an explicit import makes danger visible but is not a sandbox. A concise
report that leaves implementor choices is not a substitute for ANVL's deterministic
authority contracts.

The author's [project retrospective](https://people.inf.ethz.ch/wirth/projects.html)
describes the goal of a comprehensible complete system and the motivation for
type extension. This is a participant's design account, not a controlled compiler
maintainability or adoption study. No Oberon compiler, operating system or target
hardware was executed. No claim that fewer language constructs always lowers
whole-application complexity follows.

## Overlap and improvement hypothesis

[CLU](clu.md), [OCaml](ocaml.md) and [Gleam](gleam.md) provide alternative
representation/module boundaries; [C](c.md)/[Zig](zig.md) provide low-level/interop
comparisons. Reuse one abstraction/trust-boundary study, not separate implementations
of every language's visibility syntax. Record extension and composition overlap
in some ports but have different substitution/evolution costs.

Our hypothesis: explicit narrow modules and adapters improve auditability while
ordinary composition suffices for the first two-provider port. Compare free
functions plus records, type extension, and a narrow checked adapter/interface
using the same application. Change a representation; valid clients still work,
private state does not escape, and importing a module must not silently acquire
new external authority. Include initialization effects and unsupported binary
layout assumptions. The shared dossier owns negative controls and cost axes.

Modern backends and generation can remove platform boilerplate, but must not hide
unsafe imports or move excessive complexity into generated libraries. Measure
compiler, application and adapter effort/cost together rather than compiler size
alone. That is an untested ANVL hypothesis, not a historical performance result.

## Disposition and next evidence

**Reuse explicit modules and isolated low-level boundaries; compare richer type
extension only at a consumer gate; decline importing SYSTEM as authorization.**
PROCESS-018 owns screening; B4 owns representation/substitution before public API
freeze, B7/B9 owns native/module-initialization authority before stable ABI/package
claims, B10 owns actual toolchain economy measurements.

Reopen on a real library port that cannot meet the accepted baseline, with pinned
compiler/target, valid/invalid clients and numeric budgets before measurement.
New typing, module-initialization or low-level access semantics require approval.
No Oberon execution or new ANVL module qualification; the current-service replay
only checks existing change-authority controls. C1 is scoped; batch depth remains open.

## 2026-10-12 check

No corrections. The [report](https://people.inf.ethz.ch/wirth/Oberon/Oberon07.Report.pdf)
still reads revision 1.10.2013 / 3.5.2016. Re-read today: type extension, type
tests/guards and type CASE (the case variable takes the label type in each
arm), procedure types limited to non-local procedures, results that cannot be
records or arrays, ASSERT, and NEW yielding NIL on failure. The report has no
enumeration, tuple, generic, exception or effect declarations; it does not say
what an unmatched CASE or an out-of-range index does, so those stay unknown.
