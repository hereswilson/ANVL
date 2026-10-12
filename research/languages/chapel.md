# Chapel

Screened 2026-09-29: data/task parallelism, explicit locality and measurable hidden
costs. F04/F08/F19/F21/F25/F26/F33; B2/B3/B5/B7/B8/B10.
[Index](README.md) · [Shared comparison](../../experiments/process-018/array-screening.md)

## Primary evidence, versions and contrary cases

Rolling official pages served mixed labels: data-parallel specification and
distribution primer **2.10**, optimization note **2.9**. These are separate
documentation snapshots, not a qualified single-release toolchain. No Chapel
runtime, multiple locales or benchmark was executed.

- [Data-parallel specification](https://chapel-lang.org/docs/language/spec/data-parallelism.html),
  forall execution/intents and promotion examples: forall permits serialization,
  unlike coforall's distinct-task guarantee. Parallel access can race; overlapping
  promoted assignment differs from explicit materialization, and repeated scatter
  indices need a suitable policy. Concise notation does not establish independence.
- [Distributions primer](https://chapel-lang.org/docs/primers/distributions.html),
  local/distributed model and block/alignment introduction: separate logical index
  spaces from placement; typical distributions arrange owner-computes iteration.
  Matching syntax can still entail communication and distributed-object cost.
  We did not audit every distribution or GPU mapping.
- [Optimization note](https://chapel-lang.org/docs/technotes/optimization.html),
  testing, configuration, communication and array sections: test checked small
  configurations before scaling. Simulated locales do not establish network
  speed; instrumentation perturbs timing. `--fast` disables bounds checks and
  numerical options can change accuracy/order. Distributed slices and tiny remote
  accesses can be costly. Treat these as workload-specific observations.
- Chamberlain et al., [2018 project retrospective](https://cug.org/proceedings/cug2018_proceedings/includes/files/pap130s2-file1.pdf),
  introduction and related-work opening: parallelism and placement were separate
  design axes. After research prototypes, performance, everyday features, libraries,
  tools and maturity still obstructed use. This is the team's historical account;
  we did not reproduce its benchmarks or adopt its comparative popularity claims.

The explicit race/overlap and cost cases provide contrary evidence. This is not a
full memory-model, error/cancellation, library, optimizer or adoption study. A
freshly generated website date does not make all underlying design prose current.

## Overlap and falsifiable improvement

Reuse [Futhark](futhark.md)/[Fortran](fortran.md), the existing memory comparison,
RI-DATAFLOW-IR and RX-CONCURRENCY-PORTFOLIO. Shared-memory tasks, distributed
placement and accelerator execution are separate cells, not synonyms for speed.
Do not copy a PGAS runtime merely because array APIs share names.

Our hypothesis: preserve one logical operation contract while exposing a checked
placement/access plan and explaining costly fallback. Compare explicit sequential
and owned-chunk libraries, a task/locality adapter, and synthesized checked plans.
Use overlap/duplicate-write cases, tiny versus large work, skewed partitions,
nonlocal capture and nested work. Independent scalar answers and operation histories
must hold before scoring bytes moved, tasks, retained state and total elapsed cost.
One-machine placement simulation is useful for semantics, not distributed scaling.

**Reuse the separation of operation, scheduling and placement; defer distributed
runtime adoption; compare library/internal plans at a real parallel consumer.**
PROCESS-018 owns screening; B2/B3 owns array/traversal APIs, B5 the execution and
sharing contract, B7 host/locality boundaries, B8 diagnostics, B10 lowering. Before
runtime/interface freeze, specify may-parallel versus concurrency-required behavior,
numeric/error/cancel rules and supported targets. Reopen on a demonstrated locality
or scaling need. New runtime, permissions, dependencies or source semantics require
approval; local witness results are neither Chapel execution nor new ANVL features.

## 2026-10-12 check

Version: Chapel 2.10.0 was released on 24 September 2026
([releases](https://github.com/chapel-lang/chapel/releases)); the download page
still named 2.9 on the day of this check. Corrections: first-class procedures
are documented as a prototype that cannot capture non-module outer variables
([technote](https://chapel-lang.org/docs/technotes/firstClassProcedures.html)),
so the earlier "escaping closures unknown" is now "closures not available".
User-declared interfaces, interface-constrained generics and implementing an
interface for a type declared elsewhere are future work
([interfaces technote](https://chapel-lang.org/docs/technotes/interfaces.html)).
`throws` is a bare marker rather than a list of error types. Records get
compiler-generated `==`, lexicographic ordering and (absent a user `==`) a default
`hash`. No execution.
