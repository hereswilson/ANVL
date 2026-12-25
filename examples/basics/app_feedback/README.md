# Feedback from a browser application

Found December 24, 2026 while writing an interactive charting page in ANVL:
about 900 lines, compiled with `anvl-text` and `--std`. It parses text, compares
records and returns HTML. Every observation below is from `102acec` on Windows.

```sh
python examples/basics/run.py target/release/anvl.exe --dir examples/basics/app_feedback
python examples/basics/run.py target/release/anvl.exe --dir examples/basics/app_feedback/twins
```

At `102acec` the first command passes 0 of 3 and the controls pass 3 of 3.

## Backlog

Ordered by how much time each one cost. "Known" means the plan already lists it.

| # | Kind | What happens | Smallest case |
|---|---|---|---|
| 1 | Bug | Matching a `usize` against a literal fails with `Link(Admission(TypeMismatch))` and no location. `u8`, `u16`, `u32`, `u64`, `i8`, `i32` and `i64` work. | [01](01_match_usize_literal.anvl), [02](02_match_usize_literal_nested.anvl), [03](03_match_text_length.anvl) |
| 2 | Diagnostic | With `--std`, a name that clashes with a library local is reported at a line the file does not have (`57:30` in a five-line file). The clash itself also surprises: naming a function `value` or `index` breaks code inside the library. | [std_name_clash](reports/std_name_clash.anvl) |
| 3 | Limit | The browser compiler allows 2 million basic blocks per call. The host cannot raise it, and the error does not name the function that ran out. | None yet. Any long loop shows it |
| 4 | Diagnostic | `anvl-text` prints source errors as a Rust debug dump. `anvl check` prints line, column and advice for the same file. | [browser_diagnostic](reports/browser_diagnostic.anvl) |
| 5 | Diagnostic | Backend errors say `function 55`, with no name or line. This one was a function over the 4,096-cell local budget, found by compiling each part separately. It came up twice. | None yet |
| 6 | Gap | `anvl-text` rejects `i64(n)` for a `usize`. The CLI accepts it. | [browser_usize_to_i64](reports/browser_usize_to_i64.anvl) |
| 7 | Gap | `anvl-text` rejects fixed arrays, so a small lookup table becomes a `Vec` or repeated parsing. | [browser_array](reports/browser_array.anvl) |
| 8 | Known | An owned value cannot be replaced through `inout`. The page threads its `StringBuilder` through about 250 `x = f(take x, ...)` calls. A text template or an owned `inout` would remove most of them. | See `PLAN.md` |
| 9 | Known | `text` has no slice, so every field is copied one character at a time. | See `PLAN.md` |

## For the owner to decide

A call that returns `Result` can stand alone as a statement and its error is
dropped with no warning. [ignored_result](reports/ignored_result.anvl) prints `7`.
Rust warns here, and this page's safety checklist marks ANVL down for it. A
warning, an error or `let _ =` are all possible. Nothing here assumes one.

## Workarounds to retire

- Dispatch on `usize` with `if` instead of `match` (1).
- Avoid common names such as `value` and `index` for functions (2).
- Compute each result once and split large functions (3, 5).
- Keep a separate `i64` counter beside a `usize` index (6).
