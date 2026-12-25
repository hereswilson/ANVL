# Feedback from a browser application

Found December 24, 2026 while writing an interactive charting page in ANVL:
about 900 lines, compiled with `anvl-text` and `--std`. It parses text, compares
records and returns HTML. Every observation below is from `102acec` on Windows.

The three probes for item 1 failed at `102acec`. They pass now and are cases 64 to 66
in `examples/basics`. Their controls are still here:

```sh
python examples/basics/run.py target/release/anvl.exe --dir examples/basics/app_feedback/twins
```

## Backlog

Ordered by how much time each one cost. "Known" means the plan already lists it.

| # | Kind | What happens | Smallest case |
|---|---|---|---|
| 1 | Fixed | Matching a `usize` against a literal failed with `Link(Admission(TypeMismatch))` and no location. The compiler turned the literal into a `u32` or `u64` of the same width, then rejected it as the wrong type. | [64](../64_match_usize_literal.anvl), [65](../65_match_usize_literal_nested.anvl), [66](../66_match_text_length.anvl) |
| 2 | Fixed | With `--std`, a name that clashes with a library local was reported at a line the file does not have (`57:30` in a five-line file). Both compilers now give the program's own line, the library line it clashes with and a free name. The library still shares one set of names with the program, so `value` and `index` stay taken. | [std_name_clash](reports/std_name_clash.anvl) |
| 3 | Limit | The browser compiler allows 2 million basic blocks per call. The host cannot raise it, and the error does not name the function that ran out. | None yet. Any long loop shows it |
| 4 | Fixed | `anvl-text` printed source errors as a Rust debug dump. It now prints the line, column and advice that `anvl check` prints, from the same code. | [browser_diagnostic](reports/browser_diagnostic.anvl) |
| 5 | Limit | A function may use 4,096 storage cells in the browser build, and every intermediate value keeps its own cell for the whole function. The page hit this twice. The error says `function 55`, with no name, line or size. See [Function size](#function-size). | None yet |
| 6 | Fixed | `anvl-text` rejected `i64(n)` for a `usize`. It now takes every numeric type and conversion the CLI does. Multiplying or dividing 128-bit integers is still unsupported there. | [67](../67_usize_to_i64.anvl) |
| 7 | Gap | `anvl-text` rejects fixed arrays, so a small lookup table becomes a `Vec` or repeated parsing. | [browser_array](reports/browser_array.anvl) |
| 10 | Fixed | A function with 255 checked additions in a row failed with `Verification(Incomplete(PathWork))`, with no location and no hint that it is a size limit. Statements in a row no longer count as nesting, so 5,000 work. A function that does reach a limit is now named, with its line and the advice to split it. | [many_checks.py](reports/many_checks.py) |
| 11 | Gap | A page needs a 104-line JavaScript adapter to read a result, because text comes back as private cells. Returning UTF-8 bytes would cut that to a few lines for programs that return `text`. | `examples/text-browser/run.mjs` |
| 8 | Known | An `inout` value can be replaced, but its old value cannot be moved out first, so `b = f(take b)` fails with O4005 when `b` is `inout`. The page passes its `StringBuilder` through about 250 `x = f(take x, ...)` calls instead. | [inout_move_out](reports/inout_move_out.anvl) |
| 9 | Known | `text` has no slice, so every field is copied one character at a time. | See `PLAN.md` |

## Function size

Raising the 4,096 cap is not a fix. The build also allows 64 active calls, and the
two limits together already ask for more stack than V8 gives. Found December 24, 2026
with Node 26.15.1 and [browser_deep_wide.py](reports/browser_deep_wide.py):

| Copies | Locals in `deep` | 31 calls | 62 calls | 62 calls, `--liftoff-only` |
|---|---|---|---|---|
| 30 | 1,906 | Returns | Returns | Returns |
| 50 | 3,186 | Returns | Returns, but 51 calls overflowed once | Stack overflow |
| 58 | 3,698 | Returns | Stack overflow | Stack overflow |

The overflow reaches the host as the engine's `Maximum call stack size exceeded`, not
as ANVL's `Execution limit exceeded`. The result also depends on which V8 compiler ran.

In `emit.rs`, `function` gives every SSA value new locals and never reuses them. The
page's largest function used 3,956 locals. A suggested order:

1. Name the function, its size and its line in the error.
2. Reuse cells once a value is dead. This should lift most programs well clear of the cap.
3. Replace the two separate limits with one budget for cells times active calls, and
   report it as an ANVL limit. Repeat the table above in both V8 modes to check it.

## For the owner to decide

A call that returns `Result` can stand alone as a statement and its error is
dropped with no warning. [ignored_result](reports/ignored_result.anvl) prints `7`.
Rust warns here, and this page's safety checklist marks ANVL down for it. A
warning, an error or `let _ =` are all possible. Nothing here assumes one.

## Workarounds to retire

- Avoid common names such as `value` and `index` for functions (2).
- Compute each result once and split large functions (3, 5).
- Keep a separate `i64` counter beside a `usize` index (6).
