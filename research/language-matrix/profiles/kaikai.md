# Kaikai research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/kaikai.md) · [Research method](../README.md)

State: **partial_review**. Reviewed: 2026-10-05 UTC. Scope: Official site and rolling repository read 2026-10-05; GitHub browser pages displayed release commit f7f69c01b01c00defdc4dac1410eda0531316603 (v0.130.0). The authoring study itself is dated April 26 and May 2, 2026; not a current-version rerun.

[Source record](../records/kaikai.json)

## Design

Combines effects, isolated tasks and optimized counting with human/agent tooling. These are shared prior-art mechanisms, not automatically unique inventions [S1](#source-s1), [S5](#source-s5).

## Implementation

Repository describes self-hosting with C bootstrap and LLVM/native plus C paths. A shared frontend can give both backends the same wrong answer; parity is not an independent semantic proof [S1](#source-s1).

## Strengths

The hole protocol limits candidate depth and exposes additional context on demand. Concurrency documents concrete cross-scope and effect-boundary restrictions and limitations [S2](#source-s2), [S3](#source-s3).

## Tradeoffs

Counting can add churn/retention, isolation can copy payloads, cooperative cancellation depends on yield points, and effect composition adds checker/diagnostic cost. None is a cost-free substitute for ownership or tracing [S1](#source-s1), [S3](#source-s3).

## Worked boundary

Proposed checks: hole candidate fits the type but not the task; private name leaks; cancellation meets a non-yielding worker; a handle crosses a sibling nursery through an opaque helper. Distinguish warnings from rejected programs and stop requests from joined completion [S2](#source-s2), [S3](#source-s3).

## Alternatives

Reuse Koka/Perceus, actor and structured-concurrency evidence before new trials. Compare plain-text diagnostics and established ANVL context with a local-first expandable view; retain mandatory build rejection of unfinished holes [S2](#source-s2), [S3](#source-s3), [S4](#source-s4).

## ANVL implications

research/languages/kaikai.md routes F20/F21/F24/F25/F26 to B5/B6, F32/F34 to B3/B8/P01 and bootstrap parity to B9/B10. No new semantics or LOG005 blocker [S1](#source-s1), [S2](#source-s2), [S3](#source-s3), [S4](#source-s4).

## Experiment

At an authorized consumer, compare equivalent correct-change tasks with independently graded tests, matched model/docs/budgets and recorded tool use; measure all tokens/time/repairs. For concurrency compare event/cleanup traces, copy/RC costs and latency tails, not just success counts [S2](#source-s2), [S3](#source-s3), [S4](#source-s4).

## AI native considerations

The two historical comparisons did not support a JSON-tooling productivity advantage on their tested slices. Runtime diagnostic tools and source inspection confounded outcomes. Preserve that contrary evidence; an untested slice remains untested [S4](#source-s4).

## Open questions

No compiler installed/run, no comprehensive memory/effect/stdlib audit and no current-version agent trial. Units/regions/refinements and pipe efficiency remain review candidates, not selected ANVL additions [S1](#source-s1), [S3](#source-s3), [S4](#source-s4), [S5](#source-s5).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F02](../features/f02.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F03](../features/f03.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F04](../features/f04.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F05](../features/f05.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F06](../features/f06.md) | partial | Units/kinds are advertised, but arithmetic equivalence and checking completeness were not reviewed. | [S5](#source-s5) |
| [F07](../features/f07.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F08](../features/f08.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F09](../features/f09.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F10](../features/f10.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F11](../features/f11.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F12](../features/f12.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F13](../features/f13.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F14](../features/f14.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F15](../features/f15.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F16](../features/f16.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F17](../features/f17.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F18](../features/f18.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F19](../features/f19.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F20](../features/f20.md) | partial | Nursery joining/cancellation cleanup described; panic is process-terminating and full resource guarantees unreviewed. | [S3](#source-s3) |
| [F21](../features/f21.md) | partial | Optimized reference counting and per-fiber isolation documented at overview level; cycles and actual retention unreviewed. | [S1](#source-s1), [S5](#source-s5) |
| [F22](../features/f22.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F23](../features/f23.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F24](../features/f24.md) | partial | Effect rows and handlers documented, including spawn-boundary restrictions; no full effect-system proof or contract audit. | [S1](#source-s1), [S3](#source-s3) |
| [F25](../features/f25.md) | partial | Scoped tasks, cooperative cancellation and joining described; wrapper and brand-flow limits are explicit. | [S3](#source-s3) |
| [F26](../features/f26.md) | partial | M:N scheduling and cross-thread copying described; not a demonstrated race-free or zero-copy implementation. | [S3](#source-s3) |
| [F27](../features/f27.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F28](../features/f28.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F29](../features/f29.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F30](../features/f30.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F31](../features/f31.md) | unknown | Outside this focused screening; unknown is not absence or an investigated negative. | unverified |
| [F32](../features/f32.md) | partial | Integrated tool commands and typed-hole JSON documented; no toolchain run or overall quality qualification. | [S1](#source-s1), [S2](#source-s2) |
| [F33](../features/f33.md) | partial | Native LLVM and C bootstrap/comparison paths described; backend independence and portability unverified. | [S1](#source-s1) |
| [F34](../features/f34.md) | partial | Local-first context and bounded candidates plus small historical authoring comparisons. No demonstrated general AI advantage. | [S2](#source-s2), [S4](#source-s4) |

## Source S1

[Kaikai project overview](https://github.com/kaikailang-org/kaikai)

Inspected: README design, self-host/bootstrap and native/C backend claims, toolchain and instability statement.

Limits: Author-reported landed state, not independently built or qualified. Some lower README sections retain older status; no full consistency audit.

## Source S2

[Kaikai typed holes](https://github.com/kaikailang-org/kaikai/blob/main/docs/typed-holes.md)

Inspected: Full document: expected types, reachable local context, optional full scope, bounded candidates, JSON schema, pattern holes and strict-holes behavior.

Limits: No compiler run. Local-first context is not a hard byte/token bound or proof of candidate intent. Build-default runtime panic differs from ANVL's build rejection.

## Source S3

[Kaikai structured concurrency](https://github.com/kaikailang-org/kaikai/blob/main/docs/structured-concurrency.md)

Inspected: Full document: nurseries, effect crossing, joining, cancellation, handle-brand checking limits, scheduler and copying, non-goals and non-typechecking sketches.

Limits: Author-described runtime/compiler behavior only. Opaque brand flows may warn; some race/timeout wrappers are documented as non-typechecking. No full isolation proof or scheduler/cancellation measurements.

## Source S4

[Kaikai LLM authorship baseline and experiments](https://github.com/kaikailang-org/kaikai/blob/main/docs/llm-authorship-baseline.md)

Inspected: Full baseline and May 2 addendum: two small JSON-versus-text comparisons, instrumentation gaps and negative/null direction.

Limits: Historical author-reported, small/confounded comparisons; not independently reproduced or a general verdict against JSON. Git timestamps and lines/min are not reliable task productivity.

## Source S5

[Kaikai official introduction](https://kaikai-lang.org/)

Inspected: Effects, Perceus/isolated-fiber positioning, units/regions/contracts and pipe-family overview.

Limits: Homepage claims only. No unit/refinement solver, region implementation or pipeline allocation audit.
