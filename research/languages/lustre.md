# Lustre

Screened 2026-09-29: synchronous state, clocks and compilation assurance for
B5/B7/B10 (F24-F27/F33/F34). This is the programming language, not the unrelated
Lustre filesystem. V4, V6 and the Vélus compiler are distinct evidence scopes.

[Index](README.md) · [Comparison and ANVL replay](../../experiments/process-018/declarative-screening.md)

## Primary evidence, versions and contrary cases

Halbwachs/Raymond's [V4 tutorial](https://www-verimag.imag.fr/DIST-TOOLS/SYNCHRONE/lustre-v4/distrib/lustre_tutorial.pdf),
October 2002, revised August 2007: inspected 1.1, counter initialization in 1.2,
2 (clocks), 3.1 and the start of 3.2. Equations describe typed streams, delays and
initialized state; subclocked nodes advance only on their activation events.
The authors give flawed switch/counter examples exposing priority and first-tick
errors. The V4 array/recursive-node facility expands statically, requiring known
sizes/recursion parameters and potentially expensive compilation. This is not a
claim that every later compiler uses the same expansion strategy.

[V6 reference](https://www-verimag.imag.fr/DIST-TOOLS/SYNCHRONE/lustre-v6/doc/lv6-ref-man.pdf),
cover v6.112.1 (01-10-25), inspected 1.1: logical synchrony assumes reactions fit
within the required time granularity. Functional validation can use a development
machine; timing validation concerns the target. A deterministic logical trace is
not evidence that arbitrary hardware, I/O or a distributed clock meets deadlines.
The rest of this manual was not audited.

Bourke et al., [A Formally Verified Compiler for Lustre](https://www.di.ens.fr/~pouzet/bib/pldi2017.pdf),
PLDI 2017: inspected introductory theorem/section 2 architecture, selected memory
representation discussion in 4.2-4.3 and conclusion. It connects normalized,
clocked dataflow to imperative code and CompCert through intermediate semantics;
scheduling is validated and generation must handle layout/padding/aliasing.
The theorem is relative to its semantic premises, not universal application
correctness. Full proofs, benchmarks and contemporary implementation were not
reproduced. An alternate synchronous-language survey PDF failed to open; it is
not counted as reviewed full text.

The current [Vélus compiler map](https://velus.inria.fr/compiler.html) identifies
multiple intermediate languages and trace-preservation passes. Its rolling
[repository README](https://github.com/INRIA/velus) describes remaining `pre`
and diagnostic limitations and explicitly distinguishes an unverified simulation
`main_sync` from `main_proved`. This is a concrete contrary boundary: compiling
with a verified compiler does not put every driver/wrapper under its theorem.
No source commit, local proof replay, runtime or board qualification is claimed.

## Overlap and improvement hypothesis

Reuse RI-SYNCHRONOUS-DATAFLOW and RX-CONCURRENCY-PORTFOLIO with the existing
structured-task/message comparison, not a second concurrency queue. Synchronous
equations, actors and ordinary streaming address different timing/communication
contracts. [Lean](lean.md)/[Bend 2](bend2.md) assurance work shares the need for
explicit theorem-to-production mapping, not identical proof/runtime semantics.

Our hypothesis: a clock-checked domain description or library can compile to a
small deterministic state machine without forcing all ANVL programs into a global
logical clock. Compare explicit state transitions, structured streams/tasks and
clock-checked lowering on identical sampled-edge, initialized counter and reset
tasks. The shared dossier's absent-versus-false and subclock-history cases provide
literal falsifiers. Simulation can test semantics before hardware exists; physical
timing, overload policy and foreign I/O remain separate qualification tasks.

Modern backends/proof tools make cross-layer validation practical candidates;
agents can help derive test traces. They cannot supply missing initial conditions,
make sensors synchronous, or turn a source theorem into a timing certificate.
Historical specialization is a scope choice; this review does not establish why
a language did or did not gain mainstream adoption.

## Disposition and next evidence

**Reuse explicit state/clock/initialization contracts and proof-path accounting;
defer a synchronous domain pack to its real reactive consumer.** PROCESS-018 owns
screening. B5/B7 with M6/proof-applications owns simulation, clock composition and
target timing; B10 owns semantic correspondence and the actual wrapper boundary.
The linked current-analysis replay is not a Lustre/reactive execution experiment.

Before the domain comparison, freeze reset precedence, numeric semantics, clocks,
initialization, host event/deadline policy, implementations and numeric budgets.
The existing two-board historical trial stays unfulfilled by simulation alone.
New reactive syntax/runtime, dependency or formal scope needs approval, including
Decision 0037's gate. Reopen when an embedded/audio/control consumer needs this
contract. No general concurrency winner, physical guarantee or B-batch closure.

## 2026-10-12 check

No corrections. The V6 reference manual cover still reads v6.112.1 (01-10-25).
Re-read sections: static array sizes and slices (2.4), assertions as
environment assumptions that tools may use or ignore (2.9), the rule that a
memoryless node must be declared as a function, merge over Boolean or
enumerated clocks (3.2), structured types (enumerations, structures and arrays
only; 3.5) and parametric packages/models (3.7). The text read does not state
whether merge must cover every enumeration value or what happens on an
out-of-range dynamic index. All statements remain scoped to Verimag Lustre
V4/V6 and Vélus; Scade is not covered by this note.
