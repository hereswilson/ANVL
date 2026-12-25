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
| 3 | Fixed | The browser compiler allows 2 million basic blocks per call. The host could not raise it, and the error did not name the function that ran out. The page now passes its own limit to `run` or `load`, and the error names the function and its line. | [long_loop](reports/long_loop.anvl) |
| 4 | Fixed | `anvl-text` printed source errors as a Rust debug dump. It now prints the line, column and advice that `anvl check` prints, from the same code. | [browser_diagnostic](reports/browser_diagnostic.anvl) |
| 5 | Fixed | A function could use 4,096 storage cells in the browser build, and every intermediate value kept its own cell for the whole function. The page hit this twice, and the error said `function 55`. Values now give their cells back after their last use, and an error names the function and its line. See [Function size](#function-size). | [browser_deep_wide.py](reports/browser_deep_wide.py) |
| 6 | Fixed | `anvl-text` rejected `i64(n)` for a `usize`. It now takes every numeric type and conversion the CLI does. Multiplying or dividing 128-bit integers is still unsupported there. | [67](../67_usize_to_i64.anvl) |
| 7 | Fixed | `anvl-text` rejected fixed arrays, so a small lookup table became a `Vec` or repeated parsing. It now takes arrays of up to 256 cells, also inside records and other arrays. A larger one is refused with its size. | [browser_array](reports/browser_array.anvl) |
| 10 | Fixed | A function with 255 checked additions in a row failed with `Verification(Incomplete(PathWork))`, with no location and no hint that it is a size limit. Statements in a row no longer count as nesting, so 5,000 work. A function that does reach a limit is now named, with its line and the advice to split it. | [many_checks.py](reports/many_checks.py) |
| 11 | Fixed | A page needed a 104-line JavaScript adapter to read a result, because text came back as private cells. A program that returns `text` now returns UTF-8 bytes, which takes [six lines](../../../README.md#run-the-same-programs-on-all-three-targets) to read. Other result types still need the adapter. | `examples/text-browser/run.mjs` |
| 8 | Known | An `inout` value can be replaced, but its old value cannot be moved out first, so `b = f(take b)` fails with O4005 when `b` is `inout`. The page passes its `StringBuilder` through about 250 `x = f(take x, ...)` calls instead. | [inout_move_out](reports/inout_move_out.anvl) |
| 9 | Known | `text` has no slice, so every field is copied one character at a time. | See `PLAN.md` |

## Function size

The browser build used to give every value its own cells for a whole call, with
at most 4,096 cells in a function and 64 active calls. Together those two limits
asked for more stack than V8 gives. The program below then ended in the engine's
`Maximum call stack size exceeded`, at a depth that depended on which V8 compiler
ran it.

Now a value gives its cells back after its last use, and all active calls share
one budget of 49,152 cells. Found December 25, 2026 with Node 26.15.1 and
[browser_deep_wide.py](reports/browser_deep_wide.py). V8 needs at most about 8
bytes of stack for each cell counted, so the budget stays near 400 KB of its
stack of about 1 MB. Each row gives the same result with V8's two compilers
together, with `--liftoff-only` and with `--no-liftoff`:

| Program | Before | Now |
|---|---|---|
| `browser_deep_wide.py 58`, 62 calls | Stack overflow in the engine | Returns |
| `browser_deep_wide.py 58`, 401 calls | Stack overflow in the engine | `Call depth limit exceeded in deep` |
| A function with one argument | Stops after 64 calls | Stops after about 2,300 calls |

The browser checks compile a narrow and a wide recursive program and require the
same depth in all three modes.

## For the owner to decide

A call that returns `Result` can stand alone as a statement and its error is
dropped with no warning. [ignored_result](reports/ignored_result.anvl) prints `7`.
Rust warns here, and this page's safety checklist marks ANVL down for it. A
warning, an error or `let _ =` are all possible. Nothing here assumes one.

## Workarounds to retire

- Avoid common names such as `value` and `index` for functions (2).
