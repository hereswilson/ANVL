# ANVL: instructions for coding agents

Read this first. For day-to-day work it takes precedence over CONTRIBUTING.md,
except that CONTRIBUTING.md's test-quality rules ("Tests must discriminate
correct behavior from plausible wrong behavior") always apply. The rest of
CONTRIBUTING.md and the full qualification process apply in **assure mode**
only: milestones, releases, or when the owner (Wilson) asks for it.

## What we're doing now

ANVL is a standalone language with Rust as its temporary bootstrap compiler
(Decision 0046). The current stage is making ordinary programs run, then
building the native compiler. Work in this order unless told otherwise:

1. Interpreter and front-end limits that stop ordinary programs
2. Tuples, enums, `Option`/`Result` and `?` (plus checker bugs: corpus 47,
   T3004 inference in `programs/11`)
3. Numeric conversions (design first, see "Ask first"), generics, I/O,
   growable collections
4. Native backend: dev and release modes, as in `examples/basics/PERFORMANCE-GOALS.md`

The finish line is always **programs people can write and run**, not internal
feature counts or passing metadata checks.

## How progress is measured

| What | Where | Command (from the folder) |
|---|---|---|
| Feature probes (the scoreboard) | `examples/basics/` | `python run.py` |
| Small real programs | `examples/basics/programs/` | `python run.py --dir programs` |
| Benchmarks vs C, Rust, Zig, Go, Python | `examples/basics/bench/` | `python bench.py run --size small --toolchains anvl-interp` |

- Always pass the binary you just built (`python run.py <path>\anvl.exe`,
  `python bench.py --anvl <path>\anvl.exe ...`). The automatic search can pick
  up a stale build, or the main checkout's build when you work in a worktree.
- Existing passes must keep passing. Report the score before and after every slice.
- Never change an expected answer to make a case pass. If a probe is wrong by
  the spec, fix the probe, keep its intent, and say so.
- Provisional cases (unsettled syntax or display) are reported separately and
  must not quietly become the specification.
- When a feature lands, add probes for it: boundaries, failure cases,
  interactions.

## Build and test

- The toolchain is pinned in `rust-toolchain.toml`; always pass `--locked`.
- Build the CLI: `cargo build --release --locked -p anvl-elaborate --features cli --bin anvl`
- Run a program: `target\release\anvl.exe run file.anvl --admission-budget 1000000,100000,256`
- Focused tests first: `cargo test --locked -p <crate> --test <feature>`
  (add `<name> -- --exact` for one test).
- Before each commit that touches compiler code, run `cargo fmt --all -- --check`,
  `cargo clippy --workspace --all-targets --locked --features anvl-elaborate/cli -- -D warnings` and
  `cargo test --workspace --all-targets --locked --features anvl-elaborate/cli`.
- Some interpreter-heavy tests (for example `log003_kernel`) take minutes in
  debug builds. Run them when you touch those areas or before a batch ends.
- Windows is the primary machine and needs PowerShell 7 for the `.ps1` tools.
  Run the Ubuntu (WSL) checks at the end of a batch or after
  platform-sensitive changes.
- `scripts/check.ps1` is the full aggregate gate: run it in assure mode, not
  for every change. Never describe a partial or fail-fast run as fully green.

## Test quality (always applies)

- Expected answers must be independent: hand-calculated, from the spec, or from
  a separate model. Never compute them by calling the code under test.
- Include cases that would catch plausible wrong behavior: boundaries,
  overflow, the rejection reason you intend (not an unrelated error).
- The reference and SSA interpreters must agree. Never loosen their comparison
  to make a program pass, and remember that agreement alone doesn't prove the
  shared front end is right.
- Don't weaken an expectation to make a failing test pass; find out why it fails.

## How to work

- One feature family per slice: failing probe or focused test, then the
  implementation, then the scoreboard, then commit and push.
- Commit messages are the record: what changed, score before and after,
  known limits. That replaces separate notes for ordinary changes.
- Work on a feature branch. The owner decides when `main` moves.
- Keep maintenance (toolchain, dependencies) and feature work in separate
  commits.
- When finished, report: score before/after, what is left, and anything you
  could not verify.

## Don't, unless the owner asks

- Create task cards, evidence records, receipts, experiment folders, or update
  `PROGRESS.md`, `design-review.json` or `traceability.json` for ordinary
  changes.
- Add governance documents, dashboards, checkers or approval steps.
- Delete, move or rewrite historical records, experiments or evidence. They
  stay as history.
- Start broad audits or reviews of the repository.

## Ask the owner first

- Any change to specified syntax or semantics (`spec/`, `spec/decisions/`,
  the guide), or a language feature the guide doesn't specify.
- Open design questions: the numeric conversion API, overflow checking in
  release builds, `unchecked` blocks, how generics are compiled, the dev
  backend (Cranelift or another).
- Anything that widens what ANVL programs can do on the host: file, network or
  process access, or new grants in `anvl-host`.
- Major-version dependency bumps or changes to the toolchain pin.
- Deleting files, force-pushing, rewriting history, or anything else that
  can't be undone.

## Language rules to respect

These come from the spec; implementation behavior never redefines them.

- No implicit conversions (TYP-002). Integer arithmetic is checked and panics
  on overflow (INT-001); division truncates toward zero, and `MIN / -1` and
  `MIN % -1` panic (INT-002).
- Value semantics: affine values move with `take`; `read`/`inout` access
  cannot escape. Effects are closed: `io`, `alloc`, `panic`.
- `never` is the bottom type. Contracts are runtime-checked unless proven.
- Authority order: `spec/spec-graph.json` and accepted decisions, then
  generated renderings, then implementation behavior.

## Where things are

- Compiler crates: `crates/anvl-*` (syntax → resolve → type → semantic →
  elaborate → ssa → runtime; plus spec, diagnostic, wasm, native, host,
  runner, change, service).
- Design overview: `DESIGN.md`. Full spec and roadmap:
  `anvl_unified_development_guide_v0_4.md`.
- Performance targets, build modes, known limits and bugs to fix first:
  `examples/basics/PERFORMANCE-GOALS.md`.
- See [VISION.md](VISION.md) for application goals and [PLAN.md](PLAN.md) for a worked example of the program checks above.
