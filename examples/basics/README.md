# ANVL basics corpus

Five groups live here:

- this folder: one small probe per feature (the scoreboard)
- `programs/`: small real programs that combine features (`python run.py <path-to-anvl> --dir programs`)
- `modules/`: programs split across files. Each case lists its files under
  `modules` in `expected.json` (`python run.py <path-to-anvl> --dir modules`)
- `self_host_checks/`: eight pairs of small programs, one right and one wrong, that the
  checks written in ANVL have to judge like the Rust compiler
  (`python run.py <path-to-anvl> --dir self_host_checks`)
- `bench/`: benchmarks in ANVL, C, Rust, Zig, Go and Python, plus a compile-time benchmark

Targets and build modes are in [PERFORMANCE-GOALS.md](PERFORMANCE-GOALS.md).
The Windows baseline is in [bench/TOOLCHAINS.md](bench/TOOLCHAINS.md).

## Feature probes

The original 47 small ANVL programs were written October 10, 2026 against the
working tree at that time. Provisional display probes 48–53 were added October 11.
Each carries the answer it should produce once the feature works.

- `expected.json`: per program, the arguments, the expected result
  (`value`, `panic` or `reject`), notes, and what happened on October 10.
- `run.py`: runs every program and compares it with the expected answer.

```
cargo build --release --locked -p anvl-elaborate --features cli --bin anvl  # in the repo
python examples/basics/run.py target/release/anvl.exe
python examples/basics/run.py target/release/anvl.exe --dir programs
python examples/basics/run.py target/release/anvl.exe --compare-ssa
python examples/basics/run.py target/release/anvl.exe --self-hosted
# On Unix, use target/release/anvl.
```

With `--self-hosted`, the [compiler written in ANVL](../bootstrap/README.md) builds each
program, and the runner also says how many it built. Rust builds what it cannot build yet.

Plain `anvl run` still lowers and verifies SSA but executes only the reference
interpreter. Add `--compare-ssa` to run both. The scoreboard then requires
`ssa: matched` on stderr for values and panics in addition to the expected
answer. Early rejections still need their expected diagnostic. Commit, CI,
Milestone, `--verify-change` and `--compare-workers` use this comparison.

`anvl run FILE.anvl` and `anvl check FILE.anvl` default to an admission budget
of `100000000,10000000,256` (nodes, instantiations, depth). Override it with
`--admission-budget N,I,D`. To reproduce a probe, use the smaller budget
that `run.py` passes explicitly, `--admission-budget 1000000,100000,256`.

Plain `anvl run` and `impact` cases use development limits of 1 billion
transitions, 1 billion value elements and 2 billion value bytes per
interpreter, and 1 million heap objects, allocator requests and trace events.
Other dimensions retain the [runtime defaults](../../crates/anvl-runtime/src/lib.rs)
from `MachineLimits::generous()`. These limits count work, not memory. `check`,
`run` and `serve` stop on their own before they take more than 4 GiB, and
`--memory GIB` changes that. The interpreter accepts positive integer
overrides for `--transitions`, `--frames`,
`--continuations`, `--locals`, `--heap-objects`, `--value-bytes`,
`--value-elements`, `--value-depth`, `--trace-events`, `--allocator-requests`,
`--host-requests` and `--report-frames`.

```
anvl run FILE.anvl --transitions 2000000000 --value-elements 2000000000
```

`check` rejects execution overrides. `run --native` rejects `--transitions`,
`--frames`, `--continuations`, `--locals` and `--report-frames`. With
`run --compare-native` those five flags apply only to the interpreters.
For text input, use plain `run` to override `--value-bytes`.

The CLI compilation profile allows up to 4 MiB of source, 16,384 declarations
and 1,048,576 executable nodes, with finite stage budgets. Long statement sequences
are lowered iteratively. The library's small default compilation profile remains
available for explicit resource-boundary tests.

The CLI uses `ReferenceCostPolicy::LentOnceV3`: an element read or write
charges one element regardless of the index expression or array size. So does an
argument that is only read, a text in a variable that is asked for its length or
for one character, and a box, whose content was charged when it was made. Whole
value copies charge the full value, and so do comparing texts and counting their
characters; forwarding out of a scope is a move and charges nothing. Arrays stay
flat, with copy-on-write storage and cached shape facts. A write with a live source
copy or an index-evaluation snapshot can copy the storage once. `Legacy`,
`BorrowedIndexV1` and `ElementChargeV2` remain available with their recorded
accounting unchanged. Reference value counters accumulate over a run;
SSA value counters measure values live at each step. These remain different.

Result display is an **owner-approved provisional CLI format**, not a change to
the specification. Arrays print in full as `[1, 2]`, records as
`Point { x: 1, y: 2 }` with fields in declaration order, and nested values stay on
one line. Unit is `()`, an empty array is `[]`, and numbers have no type suffixes;
negative numbers print as `-3`. Floats use the shortest round-tripping decimal
form with a fractional part or exponent, including at the top level (`3.0`).
Text and chars inside aggregates are quoted (`"text"`, `'a'`) and use ANVL literal
escapes (`\\`, `\"`, `\'`, `\n`, `\r`, `\t`, `\0`, `\u{hex}`). Top-level text and
chars keep their existing unquoted output. A box prints only its contents.
Tuples use `(1, 2)` and singleton tuples `(1,)` when source execution supports
them. Enum variants use qualified source names such as `Option::Some(3)`,
`Option::None` and `Shape::Square(4)` when they run. Identifier spellings are
preserved for display. Non-finite floating-point display is pending owner choice,
because the spec has no NaN or infinity literals.

Probes 48–53 cover aggregate results, including a record inside an array, a quote
and newline inside a record, an empty array and negative numbers. They are
provisional; the text-in-record probe also needs affine-record source execution.
Probe 17's `3.0` expectation uses this owner-approved provisional format.

Starting baseline on October 10: 12 of 43 settled cases pass (10 values, 1 panic, 1 rejection);
2 cases are provisional. Programs 01–12 cover what already runs; 13–45 are
feature probes or design questions that did not run at the baseline.

Feature-delivery batch result (original 45 probes): **21 of 43 settled cases pass** (19 values, 1 panic,
1 rejection); 22 fail, with 2 provisional reported separately. Original cases
01–16, 31–34 and 36 pass. This is a bounded feature-delivery score, not an overall
language-completeness percentage.

With probes 46 and 47 added, the expanded October 10 corpus started at 12 of
45 settled cases (18:00). At commit 7056dd8 (20:10), **22 of 45 settled cases
pass** (20 values, 1 panic, 1 rejection); 23 fail, with 2 provisional.
`expected.json` retains the initial observations and adds `observed_at_7056dd8`
for each case. The older 43-case scores above and in the delivery notes describe
the original corpus.

The runner requires a nonzero exit code for expected panics and rejections,
reports per-case timeouts (`--timeout`, default 120 s) and keeps going, and
reports provisional cases separately from the score.

Notes:
- Programs 21–26 use the guide's qualified spellings (`Option::Some`,
  `Result::Ok`, `Shape::Square`). At baseline they failed with N2001 at the
  constructor inside a function body; `Item::Some(7)` resolved inside a `const`.
- 45 pairs with 22: `Item::Some(7_u8)` resolves inside a `const` (it fails later,
  at the `module_shape` check). The batch repairs function-body lookup too;
  runnable enums/Option/Result remain outside this batch.
- 46 and 47 are type-checker bugs found while writing the benchmarks: assignment
  after a `loop` (fixed by 7056dd8), and a `break` arm listed first in a `match`
  (still T3001 at 7056dd8).
- 44 now uses `u32(n)` under [Decision 0051](../../spec/decisions/0051-numeric-conversions.md).
  The old `as` spelling was a placeholder. The expected answer remains 7.
  The [conversion probes](conversions/README.md) cover overflow and effect checks.
- 17 remains provisional: its `3.0` expectation uses the owner-approved
  provisional display format described above.
- These are probes, not a specification. If a program is wrong by the spec,
  fix the program and keep its intent.

Delivery notes:
- Baseline: 12/43 settled cases, 2 provisional; original dated observations retained.
- Readable-error slice: type, parse and unsupported-source errors now show file,
  line/column, code and a plain-language message; CLI0001 is a CLI-only unsupported
  execution label, not a new Core diagnostic. Focused CLI tests cover the format.
- Windows: 24 CLI/source-compilation tests and strict changed-path Clippy pass;
  corpus remains 12/43. The broader run was stopped in unchanged log kernels,
  not counted as a pass. Runner failure-status and timeout-continuation checks pass.
- Signed/u16 slice: original cases 13–16 run, but the corpus initially caught a
  Windows CLI stack regression in case 08 (actual score 15/43). Its CLI regression
  was repaired by isolating new literal/unary temporaries from recursive expression
  frames, without increasing stack limits. Case 08 and all original 12 pass again;
  the verified current score is 16/43. A CLI test checks both compilation and run.
  Five signed widths have literal boundary, overflow, MIN-negation, division and
  remainder oracles on logical W32/W64 targets; unsigned u16 has boundary checks.
  Focused type/source/CLI tests and strict changed-path Clippy pass on Windows.
- Control-flow slice: cases 31–33 run; current score 19/43 with all prior passes
  retained. Focused checks cover nested exits, valued/unit break, return/copyback,
  skipped work, incompatible exit types and missing loop targets on W32/W64.
- Bitwise/field slice: cases 34 and 36 run; verified score 21/43, with all prior
  passes retained. Field paths come from checked facts; RHS evaluation happens
  once, before reconstruction. Tests cover nested/single-field records, preserved
  snapshots and siblings, RHS mutation, panic copyback and invalid writes on
  W32/W64. Focused source/type tests and strict changed-path Clippy pass on Windows.
  Large-record update performance has not been measured.
- Constructor slice: fail-first compiler regression reproduced N2001 in a body
  alongside an accepted const constructor. Unit/tuple variants now use existing
  nominal definitions and inference, not synthetic function declarations. Checks
  cover prelude/user/imported names, payload arity/types, missing variants,
  underconstrained generics and affine ownership, including same-named functions.
  Unsupported constructor execution gets a readable CLI0001 location/message.
  All type tests, affected source/CLI tests and strict changed-path Clippy pass
  on Windows; the settled corpus remains 21/43.
- Final Ubuntu check: all type tests and the batch's affected CLI/source/admission
  tests pass; corpus is also 21/43, with no timeouts and 2 provisional. W32/W64
  checks are logical interpreter targets, not a claim of native 32-bit coverage.
  No full-workspace, native-backend or Component qualification was performed.
