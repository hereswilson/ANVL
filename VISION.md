# What would make ANVL useful?

Before deployment, people and AI agents should be able to tell which
correctness properties ANVL has established and what bounds hold on time,
space and other resources. Show what was proved and under which assumptions.
Distinguish estimates from measured growth, and say what remains unknown.
For example, proving a scanner reads each byte once does not prove it will
meet a deadline.

ANVL aims to be a standalone language where people can specify what a
program should do, replace its implementation and verify the result
independently. The
[human-owned contract](experiments/process-018/ai-native-contract.md#a-contract-that-survives-replacement)
should stay useful across those changes.

Make the simplest code express valid states and rule out common mistakes.
Aim to prove invariants when values are created or changed. Enforce unproved
obligations at runtime and remove only work proved redundant.

A useful test is whether a developer can follow a diagnostic, repair a
mistake and predict how the program behaves on its next input. The
[README](README.md) has programs to try. The [design handbook](DESIGN.md)
connects the design to its evidence and open questions.

## A path to a self-hosted toolchain

- **Complete self-hosting first.** Use ANVL to build its own compiler.
  The [development plan](PLAN.md#complete-self-hosting-first) starts with
  the standalone front end and separates adoption from qualification.
  Rust stays available for comparison and recovery under
  [Decision 0046](spec/decisions/0046-bounded-streaming-host-and-anvl-bootstrap.md).
- **Everyday use.** Make small programs practical, including boundary inputs,
  clear failures and useful error locations. A missing operation discovered
  while building a program gives the compiler a concrete test case.
- **Native execution.** Pursue a short edit-to-run cycle and efficient release
  builds while preserving specified behavior. The [performance goals](examples/basics/PERFORMANCE-GOALS.md)
  describe targets. Compare equivalent work on the same machine and report
  failed comparisons too.

## One language, different constraints

A beginner should be able to run a small script and understand a failure.
A kernel component should be able to exclude services it cannot afford.
Keep the meaning of shared code consistent, make costs and unavailable
capabilities explicit and avoid making every program carry every runtime.
These are questions for [proof applications](spec/decisions/0010-staged-proof-application-portfolio.md),
not new language modes or claims of support.

| Where | What would make ANVL worth choosing? |
| --- | --- |
| Scripts, web apps and monoliths | Less time from a clean checkout or small edit to a correct result. Compare diagnostics and repair effort as well as build time and startup. |
| Kernel, embedded and real-time components | Fit a stated code, stack and memory budget. Check imports, allocation failures, C integration and deadlines on the intended hardware. Object files and emulators answer narrower questions. |
| Games and rendering | Meet a frame budget under load. Measure missed frames, stalls, memory layout and CPU/GPU transfers, not just average frame rate. |
| Distributed services and databases | Preserve the expected history through overload, duplication, partitions and restart. Measure tail latency, recovery and cost per correct operation. |
| Accelerators and ML | Compare an existing library through interop before custom lowering. Include transfer, synchronization, device memory, time and energy to the same verified output or training quality. |
| High-integrity systems | State the faults covered and the safe response. Test detection, containment and recovery separately. Neither type safety nor simulation certifies physical reliability. |

Start with one component that someone can replace and roll back. Compare
with the existing implementation and relevant Rust or Go alternatives on
equal inputs, checks and resource limits. A faster inner loop that increases
total cost or loses work is not a win. Keep interoperability useful even
when the rest of the application never moves to ANVL.

The [ecosystem path](experiments/process-018/ecosystem-validation-path.md)
connects three independent projects. ANVL owns program behavior, FORGE
owns reproducible native workflows and Performance Lab measures results.
The long-term direction is to write all three in ANVL, one demonstrated
replacement at a time. Retain independent checks and a known-good fallback
even when the compiler and the measuring tool can build themselves.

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
