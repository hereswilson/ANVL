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
| 12 | Fixed | A comment right before some values broke the build, with no line: a text or character literal, `text::concat`, `text::clone`, `text::from_char`, `box`, and any call of a generic function such as `vec_new`. An error could also point at the comment. A test now puts a comment before every token of more than 280 samples. | [69](../69_comments_anywhere.anvl) |
| 13 | Fixed | One element of an array of characters could not be replaced. The compiler allowed it for numbers, `bool` and records only. It now takes every element that is copied. | [70](../70_replace_copied_elements.anvl) |
| 14 | Fixed | `anvl check` passed a function the compiler cannot build, as long as `main` did not reach it. It now builds every function that isn't generic. A generic function is still built only for the types it is used with. | [unbuilt_function](reports/unbuilt_function.anvl) |
| 15 | Fixed | With `--std`, every command printed 17 `generic copies:` lines, one per generic library function. It now leaves out those the program does not use. | |
| 16 | Fixed | A parameter could have the name of a function or constant in the same file, or of another parameter. The body then used the function without a warning, which could give a wrong result. This is now error N2002, as for a local variable. Found while fixing the items above. | [73](../73_parameter_name_taken.anvl) |
| 8 | Known | An `inout` value can be replaced, but its old value cannot be moved out first, so `b = f(take b)` fails with O4005 when `b` is `inout`. The page passes its `StringBuilder` through about 250 `x = f(take x, ...)` calls instead. | [inout_move_out](reports/inout_move_out.anvl) |
| 9 | Known | `text` has no slice, so every field is copied one character at a time. | See `PLAN.md` |
| 17 | Known | One field of a record cannot be changed if the record also holds text or another owned value, even when the field is a number. The error has no useful position. Found December 25, 2026 while trying `inout` on records. | [set_field_beside_text](reports/set_field_beside_text.anvl) |

Items 12 to 15 come from writing a language guide for an agent benchmark. They were
checked on December 25, 2026 with a Linux build of `01f339c`, as was the list below.

## Everyday work that is out of reach

Added December 25, 2026 at the owner's request. ANVL should be able to take part in every
kind of everyday programming, but today a program takes one text or a few typed
values and returns one result. An agent benchmark that covers features, backends,
systems, frameworks and frontends would have to leave ANVL out of most tasks.

Almost every gap has a row in the [feature table](../../../PROGRESS.md#feature-families),
usually deferred or unassessed. This list adds the work each one blocks and a first
program that would show it works. The order is a proposal: first what helps every
program and needs no new access to the computer, then the access, then what builds on
it. It does not change the [plan](../../../PLAN.md), which puts self-hosting first.

| | Missing today | Work it blocks | First program to aim for | Feature row |
|---|---|---|---|---|
| A | Split, slice and search text. Turn a decimal number into text. | Nearly every script | Read a log and print the average time per page to one decimal | F05 |
| B | Larger input. `run` takes at most 64 KiB, and one pass over 62 KB [hits a default limit](reports/count_lines.anvl). | Logs, exports, data work | Count the lines of a 100 MB file in constant memory | F08, F30 |
| C | JSON, dates, random numbers and hashing | Services, settings, web pages | Read a JSON list, change one field, print it, and give the position of a mistake | F05, F30 |
| D | Programs of several files in `build`, `serve` and `test`. Only `check` and `run` take `--module`. | Any project beyond one file | Build and test [the shapes example](../modules/01_shapes.anvl) | F18, F32 |
| E | `for`, closures, methods, traits and tuples in `let` | Short, familiar code | Rewrite the [word counter](../../word_frequency.anvl) with them and compare | F02, F03, F07, F11, F12 |
| F | Read and write files and folders chosen while running | Command-line tools, build scripts | Copy a folder, skip one pattern, name each file that failed | F30 |
| G | A web service and a web client. `serve` answers only `POST /`, takes up to 4 KiB and returns 200 or 422. | Backends | `GET /items/3`, `POST /items`, a 404 and a 400 | F30 |
| H | Data that outlives a request | Backends | Kill the service during a write, restart it and find every confirmed item | F30 |
| I | Several things at once, with time limits and cancelling | Services, fast file tools | Hash 1,000 files with 8 workers and stop them all when one fails | F25, F26 |
| J | Packages with versions | Frameworks, shared code | An app with two packages and a lock file that builds offline | F31 |
| K | Browser events, requests and page updates without hand-written JavaScript | Frontends | An editable list, tested in a browser | F33 |

What each kind of benchmark task needs first:

- **A feature in an existing project:** A and D. ANVL can try one now, but only with `run`.
- **A web service that saves data:** A, C, G and H.
- **A systems job, such as processing many files:** A, B, F and I.
- **The same service on a framework:** all of those, plus J and a framework to use.
- **An interactive page:** A, C and K.

The [proof programs](../../../PROGRESS.md#proof-program-portfolio) already plan a native backend service,
a database and a web platform for later milestones. Use those as the larger targets.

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

A call that returns `Result` could stand alone as a statement, and its error was
dropped with no warning. [Decision 0056](../../../spec/decisions/0056-refuse-four-silent-mistakes.md)
made that an error on December 25, 2026. `let _ =` discards a result on purpose.
[ignored_result](reports/ignored_result.anvl) used to print `7`.

Reading files, using the network and keeping data (F, G and H) widen what an ANVL
program can do on the computer. Each needs the owner's decision on which files or
addresses a program gets, how that is granted and what the default is. New syntax (E)
needs one too wherever the specification does not settle it. The larger question is
timing: whether any of A to K comes before self-hosting is complete.

## Workarounds to retire

- Avoid common names such as `value` and `index` for functions (2).
