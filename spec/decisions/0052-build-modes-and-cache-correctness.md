# Decision 0052: Build modes, checked overflow and cache correctness

- Status: accepted
- Date: 2026-10-14
- Owner: Wilson (hereswilson)

Owner sign-off: `C:\Users\Wilson\dev\anvl-basics\decisions\OWNER-DECISIONS-2026-10-14.md`, approved in full on 2026-10-14.
The approved contract below is transcribed from that file. Acceptance records
the design; it does not claim implementation or qualification.

G4's dev/release contract is recorded in [Decision 0050](0050-generic-compilation.md):
backends and code-generation policies may differ; acceptance, diagnostics,
results, panic kinds, effects, failing checks and checked contracts must agree.
Only stack depth, memory use and timing are excepted. CI compares touched tests
on every change and the entire corpus nightly (TST-005, LLVM-001).

## Overflow and display


**O1.** Arithmetic overflow stays checked in release builds unless the
compiler proves it cannot happen. Release builds list the checks the
optimizer kept, mapped to source lines.

**O2.** NaN and infinity print as `NaN`, `inf` and `-inf`. This settles the
non-finite part of the provisional CLI display format.

## Build pipeline and AI features

**P1. Cache correctness.**

- Every cache (query results, compiled copies, test results) gets a
  recompute-and-compare mode from the day it exists, sampled in CI.
- Amend guide section 45: "invalidates the minimal dependent query set"
  becomes "invalidates a sound superset of the dependent queries, with
  over-invalidation measured and reported".

**P2. Fast-iteration pipeline**, built in this order once the language work
above is done:

1. A resident checker that re-checks edited definitions at once, and
   dependents only when an interface fingerprint changes.
2. Check everything eagerly, but generate code lazily: only for what the run
   or the selected tests reach.
3. A per-definition content cache keyed by the semantic graph's definition
   hashes plus layout keys, shared with CI and written only by CI.
4. A fast linker.
5. Cached results for tests that have no I/O effect.
6. A change report on every pull request: interfaces, effects, contracts,
   new generic copies, and checks that can still panic.

**P3. AI claims.** Every claim that an AI-native feature helps must report
tokens per verified change (guide section 17.3) and review time (section
69.1). The first target is the 0/20 impact-review score in the M1E-004
benchmark.
