# ANVL basics corpus

Forty-five small ANVL programs, each with the answer it should produce once the
feature works. Written October 10, 2026 against the working tree at that time.

- `expected.json`: per program, the arguments, the expected result
  (`value`, `panic` or `reject`), notes, and what happened on October 10.
- `run.py`: runs every program and compares it with the expected answer.

```
cargo build -p anvl-elaborate --bin anvl      # in the AILang repo
python examples/basics/run.py                 # or pass the binary path
```

Starting baseline on October 10: 12 of 43 settled cases pass (10 values, 1 panic, 1 rejection);
2 cases are provisional. Programs 01–12 cover what already runs; 13–45 are
features that are specified but don't yet run from source.

The runner requires a nonzero exit code for expected panics and rejections,
reports per-case timeouts (`--timeout`, default 120 s) and keeps going, and
reports provisional cases separately from the score.

Notes:
- Programs 21–26 use the guide's qualified spellings (`Option::Some`,
  `Result::Ok`, `Shape::Square`). All fail with N2001 at the constructor inside a
  function body; `Item::Some(7)` does resolve inside a `const`.
- 45 pairs with 22: `Item::Some(7_u8)` resolves inside a `const` (it fails later,
  at the `module_shape` check), while constructors in function bodies fail N2001.
- 44 is provisional: there is no conversion API yet, so its syntax should be
  replaced once one is designed. The expected answer stays the same.
- 17 is provisional: the float display format (`3`) is unsettled.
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
