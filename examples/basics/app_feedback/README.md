# Feedback from a browser application

Found December 24, 2026 while writing an interactive charting page in ANVL:
about 900 lines, compiled with `anvl-text` and `--std`. It parses text, compares
records and returns HTML. Every observation below is from `102acec` on Windows.

The three probes for item 1 failed at `102acec`. They pass now and are cases 64 to 66
in `examples/basics`. Their controls are still here:

```sh
python examples/basics/run.py target/release/anvl.exe --dir examples/basics/app_feedback/twins
```

Run the copied-value guard regression for item 54:

```sh
python examples/basics/run.py target/release/anvl.exe --dir examples/basics/app_feedback --compare-workers --compare-lowered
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
| 17 | Known | One field of a record cannot be changed if the record also holds text or another owned value, even when the field is a number. The error names the line and suggests a new record. Found December 25, 2026 while trying `inout` on records. | [set_field_beside_text](reports/set_field_beside_text.anvl) |
| 18 | Known | `let (a, b) = pair;` is in the grammar, but its names stay unknown (N2001). The same pattern works in `match`. | [let_tuple](reports/let_tuple.anvl) |
| 19 | Fixed | The interpreter went over a whole list each time the list was passed or read, even for `vec_len`. A list twice as long took about four times as long to build: 1.7 seconds for 1,280 numbers. A box now remembers the size of what it holds, and copies share it. The same list takes 0.06 seconds, and one four times as long 0.2. | [list_growth](reports/list_growth.anvl) |
| 20 | New | A compiled run stops after 65,536 allocations in total, even if each is freed. The flags do not raise it. The interpreter allows a million by default and follows the flags. | [allocation_count](reports/allocation_count.anvl) |
| 21 | Fixed | Using `Vec` without `--std` gave only "A name does not resolve in active scope". The error now says that `Vec` is in the library and needs `--std`. A name from another module comes with the `use` line to add. | `error_messages.rs` |
| 22 | New | A record field cannot be lent with `inout`: `bump(inout state.count)` stops at that line with "Only a whole variable can be passed as `inout` for now". Decision 0025 allows it. An ignored test (LR12) already covers the same gap for array elements. | [inout_field](reports/inout_field.anvl) |
| 23 | Partly fixed | A compiled program asked its parent process for each allocation and waited for the answer. 65,536 allocations took about 4 seconds compiled and 0.2 with the interpreter. `anvl run --native` now counts them in the program itself, as [the owner approved](../../../spec/decisions/0054-shared-native-lowering.md#allocation-recording-amendment---accepted-2026-10-25), and the same run takes 0.3 seconds, two milliseconds of them in the program. Programs made with `anvl build` still ask. | [allocation_count](reports/allocation_count.anvl) |
| 24 | Fixed | A plain number did not take the type of the value beside it in a branch or an array, so `if c { 0 } else { n }` and `[0, n]` were refused when `n` is a `usize`. They work since [Decision 0060](../../../spec/decisions/0060-plain-numbers-beside-a-value.md), and a `break` value now takes the type that its loop is asked for. | [86](../86_plain_number_beside_a_value.anvl) |
| 8 | Fixed | An `inout` value could be replaced, but its old value could not be moved out first, so `b = f(take b)` failed with O4005 when `b` is `inout`. The page passed its `StringBuilder` through about 250 `x = f(take x, ...)` calls instead. A function may now take the value if it puts one back before it returns, and the library changes its collections in place: `builder_append(inout out, "a")`. | [80](../80_inout_value_given_back.anvl), [inout_move_out](reports/inout_move_out.anvl) |
| 25 | Fixed | `text::scalar_at` reads one character, but the interpreter counted the whole text against its limit on value bytes. So one pass over about 44 KB stopped with `ValueBytes`. A read of a text, a list or an array that is only lent now counts as one element. Work that grows with the value still counts its size: copying it, comparing it and counting its characters. | [count_lines](reports/count_lines.anvl), `lent_once.rs` |
| 26 | Fixed | "Actual type does not equal expected type" covered a misspelt field, a missing field, a wrong number of arguments and a wrong type. Errors now name what is at fault, suggest the nearest name and say what to write instead. A program that cannot be built yet is stopped at its line, no longer at 1:1. | `error_messages.rs` |
| 27 | Fixed | A mistake with `take` inside a loop could be reported as T3007 at the function's name, or at a correct line above it. The check went over the loop until its budget ran out. It now stops at the first mistake. | `affine_flow.rs` |
| 28 | Fixed | Whatever stood in front of a name was ignored: `zebra::count` meant `count`, and `lib::f()` called the `f` of the file itself without a warning. Now only the path of the file, or the one in its `use`, leads to the name. None of 884 programs used another one. | `error_messages.rs` |
| 29 | Fixed | A list soon hit the interpreter's default limits: growing one with `vec_push` stopped between 4,000 and 5,000 items, and a list of 1,000 items could not be read 4,000 times. A list now costs what is built, no longer all it holds, and a run may allocate a million times instead of 65,536. That is enough for 70,000 items or 60,000 reads. `vec_get` used to take the list apart and build it again for each read. Since [Decision 0062](../../../spec/decisions/0062-read-what-a-box-holds.md) it only looks. | [list_growth](reports/list_growth.anvl), [list_reads](reports/list_reads.anvl) |
| 30 | New | A pattern cannot compare texts: `match s { "a" => 1, _ => 2, }` passes the checks and cannot be built. A guard works: `x if x == "a" => 1`. | [text_pattern](reports/text_pattern.anvl) |
| 31 | Fixed | On Linux, a compiled run could fail at random with "Resource temporarily unavailable" when several started at once. The check that a finished worker printed nothing took a pipe that another process still held open for a failure. In a 40-second test with twelve programs side by side it happened 193 times, and no longer. | `process.rs` |
| 32 | Fixed | A name in a pattern could be that of a type parameter or a built-in function, such as `box`. Everywhere else that is N2002, and now here too. | `type_checking.rs` |
| 33 | New | Changing one field of a record copies the whole record in the interpreter. With an array of 16,384 numbers beside the field, 1,000 changes took 0.7 seconds. Changing an element of that array 1,000 times took 0.03. So a counter should stay outside a record that holds a large array. | [field_beside_array](reports/field_beside_array.anvl) |
| 34 | Fixed | `let n = 0;` makes an `i32`. When `n` later met an `i64`, the error stood there and suggested a conversion, although the fix belongs to the `let`. The error now names `n` and says what to write: `let n: i64 = ...`. It does the same for branches with only plain numbers, `for` ranges and arrays. For the result of a generic function such as `vec_len`, it also gave the two types the wrong way round. Reported after moving a site of about 1,500 lines to `for` and the new library. | `error_messages.rs` |
| 35 | Fixed | A run could take up the whole memory of a computer. The limits count work, so endless recursion with an array in each call used more than 6 GB within two seconds and could go on to 30. `check`, `run` and `serve` now stop before they take more than 4 GiB. `--memory GIB` allows more. | `cli.rs` |
| 36 | Partly fixed | Seven `inout` calls on a 2 MB table used to exceed the native stack budget. Cranelift and LLVM can now use the caller's array when the old value is no longer needed and the writes are safe. Saved versions still matter. `--compare-lowered` [shares immutable data](../../../crates/anvl-native/src/shared/interpret.rs#L1762) and can copy on update. | [lent_array](reports/lent_array.anvl), [Cranelift snapshots](../../../crates/anvl-native/src/shared/native/codegen/inout_tests.rs#L157), [LLVM storage](../../../crates/anvl-elaborate/tests/llvm_host.rs#L159) and [results](../../../crates/anvl-elaborate/tests/llvm_host.rs#L220) |
| 37 | Fixed | The [name lookup written in ANVL](../../bootstrap/README.md#find-what-each-name-stands-for) and the Rust checker disagreed on some wrong programs, and Rust was wrong each time. A new value for a field that does not exist passed the check and stopped later, at another line. An accented letter can be one character or two, and these were different names. `<T, T>` was accepted in a type and an internal error in a function. A function used as a type gave "Actual type does not equal expected type". | `error_messages.rs`, `identifier_spelling.rs` |
| 38 | Fixed | A constant could be wrong without an error of its own, such as a record with an unknown name. Then its first use failed with `MissingFact("local_read")`. Constants now report the same mistakes as functions. A constant could not have the name of a built-in function, and a struct of the program called `Box` could not be compared. | `error_messages.rs` |
| 39 | New | A struct can be called `text` or `u32`, but in a type that name still means the built-in one: "Expected `text`, found `text`". Either the struct should win, as one called `Option` does, or the name should be refused. The owner decides. | [type_named_text](reports/type_named_text.anvl) |
| 40 | Fixed | A program that does not parse mostly got "Token cannot occur at this grammar position". Now the message says what is wrong or what to write: a keyword used as a name, a bracket that is still open, a parameter without a type. Habits from other languages get the ANVL way, such as `+=`, `as`, `let mut`, `if let`, closures and `=` in a condition. | `error_messages.rs` |
| 41 | New | Brackets can stand only about 15 deep inside each other: 14 calls, 12 records, or 7 levels of `Tree::Node(box(...))`. Then the compiler says "The code nests too deeply" and asks for a `let`. The parser stops at 256 open nodes, and one nested call takes about 16. Text for a page or a value for a test gets there soon. Raising the limit needs a look at the stack of everything that walks the tree. | [deep_value](reports/deep_value.anvl) |
| 42 | Fixed | A type with `_` in it was not compared with the value at all, so `let count: Option<_> = 5_u32;` compiled and `count` was a `u32`. Now the rest of the type counts, and the value only decides what stands for `_` ([Decision 0063](../../../spec/decisions/0063-leave-a-part-of-a-type-open.md)). | [blank_in_a_type](reports/blank_in_a_type.anvl), [91](../91_leave_a_part_of_a_type_open.anvl) |
| 43 | Fixed | Two programs stopped with a raw internal error and no line: `_` as the type of a parameter, a result, a field or an alias, and `box` given to a function that takes a function. Both errors now have their line and say what to write. | [blank_parameter](reports/blank_parameter.anvl), [box_as_value](reports/box_as_value.anvl), `error_messages.rs` |
| 44 | Partly fixed | Cranelift now uses one caller buffer for the returned table and just the two tables for the record reads in these reports. Both optimization levels must return `7` and `3000` respectively. Keeping an older version of the large returned table across a write still exceeds the 16 MiB stack budget. | [table_from_call](reports/table_from_call.anvl), [table_in_record](reports/table_in_record.anvl), [storage and snapshot checks](../../../crates/anvl-native/src/shared/native/codegen/array_tests.rs#L498), [answers](../../../crates/anvl-native/src/shared/native/codegen/array_tests.rs#L521) |
| 45 | Fixed | A number could not be shifted by the result of some generic calls: `8_u32 >> unbox(held)` was refused with "Expected `Box<usize>`, found `Box<u32>`", although the number of steps can have any integer type. Found while comparing the two checkers on random programs. | [shift_by_unbox](reports/shift_by_unbox.anvl), `shift_policy.rs` |
| 46 | Fixed | When a function did more than its `!{...}` says, the error could point at any of the calls that need it: which one depended on a hash of the function names. It now points at the first place in the function. | `error_messages.rs` |
| 47 | Fixed | The compiler ran out of stack and stopped without a word about it when a constant had about 2,000 operators in a row, such as a long sum, or when about 256 calls stood inside each other on Windows. A chain of operators is now a list, so its length does not matter. The program `anvl` takes 8 MB of stack on Windows, as it has on Linux. Found by giving both checkers very long programs. | `cli.rs` |
| 48 | Fixed | A constant such as `const A: u8 = u32::MAX;` was refused with "Nothing here is named `u32::MAX`". It now says that a `u8` is expected and how to convert the number. And `Option::Some(1_u8) == LIMIT` was refused in a constant, because only a function found the type of a case from its value. | `error_messages.rs`, `bootstrap_types.rs` |
| 49 | Fixed | A function, struct, enum or constant with a type of more than 65,536 parts ended in the raw error `Source("LimitExceeded(TypeParts)")`, without a line. A few lines such as `type B = (A, A);` are enough for that. The error now names the declaration and says what to do, also for a type with more than 128 levels. | `error_messages.rs` |
| 50 | Fixed | When types, aliases or constants need each other in a circle, the error named any one of them: which one depended on a hash of their names, or on the names themselves. Beside other mistakes, it could also be shown out of order. It now names the first of them in the files, and for a circle of ever larger types the one that closes it. In a constant, the parts of a record are checked and computed as they are written, and a wrong case is marked where a function would mark it. | `error_messages.rs`, `bootstrap_program.rs` |
| 51 | Fixed | Concurrent Windows starts of one `LinkedProgram` could race while updating the executable's access list (Windows error 122). One run now keeps the original file and an overlapping run gets a private copy until cleanup. The test repeats both starts after an invalid allocator reply. | [Concurrent starts and recovery](../../../crates/anvl-native/src/shared/native/conformance/launch.rs#L381) |
| 52 | New | `try_box`, `text::try_clone` and `text::try_concat` are in the specification, but a program that calls one stops with the raw error `Source("MissingDependency")`. Their error type has another identity than the `AllocError` that a program can name, and nothing turns the calls into operations. The interpreters and compiled code have had the operations all along. But an ordinary run only answers requests that cannot fail, so the owner has to decide who says whether there is memory for these. | `AllocError` in `crates/anvl-type/src/effects.rs` |
| 53 | Partly fixed | The SSA verifier can accept steps that native code used to run incorrectly. Shared native lowering now refuses an exit missing the required `CommitEntryInout` and a `MakePanic` with explicit text stored in the step. Keep checking both refusals against the interpreter's actual output and message. | [Missing commits](../../../crates/anvl-native/tests/shared_scalar.rs#L437), [panic text](../../../crates/anvl-native/tests/shared_scalar.rs#L486), [consumed values](../../../crates/anvl-native/tests/shared_scalar.rs#L516) |
| 54 | Partly fixed | When a guard matches the same value again, both compilers keep the original parts of a copied value. The small case must return `74`. The owned `Result<u8, text>` case still needs a fix for `Link(Admission(TypeMismatch))`. Require `(7, 4)` without moving the payload during the guard. | [Copied](reports/match_again_in_a_guard.anvl), [owned](reports/match_again_in_a_guard_owned.anvl), [Rust guards](../../../crates/anvl-elaborate/tests/source_guards.rs#L55), [ANVL guards](../../../crates/anvl-elaborate/tests/bootstrap_steps.rs#L451) |
| 55 | Fixed | Two kinds of right programs ended in "The compiler cannot build `main` yet": a block with a `let` that ends by reading a part of a value without a name, as in `size({ let n = 1; make().name })`, and a loop without an end inside another one that waits for its value. Found by comparing Rust with the [lowering written in ANVL](../../bootstrap/README.md#lower-a-program-into-steps) on random programs. | `source_records_text.rs` |
| 56 | Partial | On Windows, each isolated start creates and deletes a sandbox profile. In the original test, a program that ran for 5 microseconds took 0.1 to 0.2 seconds to start, and throughput topped out at about 47 starts per second. That [self-build](../../bootstrap/README.md#turn-the-steps-into-code) used 380 starts and took 14 seconds on Windows and 1.1 on Linux on the same laptop. Within one compiler, [identical step requests](../../../crates/anvl-elaborate/tests/bootstrap_rebuild.rs#L86) can reuse the previous replies. A cold [self-check](../../../crates/anvl-elaborate/tests/bootstrap_rebuild.rs#L390) groups small requests. The CLI can [embed the frontend](../../../README.md#build-with-the-compiler-written-in-anvl) at build time and combine checking with the first page of lowering for eligible small files. Each remaining start still pays the sandbox cost. | [One worker or two](../../../crates/anvl-elaborate/tests/cli_self_hosted.rs#L96), [session checks](../../../crates/anvl-elaborate/tests/cli_self_hosted.rs#L163) |
| 57 | Not adopted | On Windows the worker stack grows a page at a time. In one trial, committing all 64 MiB at startup (`/stack:67108864,67108864`) reduced compiler time from 876 ms to 602 ms. Follow-up self-build timings were mixed, and peak memory per worker rose from about 50 to 269 MiB. | `link_args` in `crates/anvl-native/src/dev_sdk.rs` |
| 58 | Partial | [`run_verified`](../../../crates/anvl-native/src/shared/native/mod.rs#L248) takes verified SSA from either compiler. The CLI uses it for `run --native --self-hosted`. The Rust verifier still checks the steps. The separate [prototype driver](../../../crates/anvl-elaborate/examples/support/bootstrap_native.rs) still handles LLVM text from ANVL and duplicates SDK and worker code. Replacing it while preserving the runtime, sandbox and limits remains open under [Decision 0054](../../../spec/decisions/0054-shared-native-lowering.md). | [Allocation requests before return and panic](../../../crates/anvl-elaborate/tests/bootstrap_steps.rs#L521) |
| 9 | Fixed | `text` had no slice, so a program copied every field one character at a time, with two allocations for each. In two programs that agents wrote for a benchmark, 26% of the lines only turned a character into a text without allocating. [`text::slice`](../../../spec/decisions/0061-copy-part-of-a-text.md) copies a piece in one step. | [88](../88_copy_part_of_a_text.anvl) |

Items 12 to 15 come from writing a language guide for an agent benchmark. They were
checked on December 25, 2026 with a Linux build of `01f339c`, as was the list below.
Items 18 to 23 come from writing library code in ANVL, checked the same day with a
Windows build of `6c524b9`. Item 24 turned up while adding `for`.
Item 25 comes from the agent benchmark and was checked with a build of `66e32e3`.
Items 26, 27, 29 and 30 come from there too. Item 28 turned up while fixing 26. A
file such as `error_messages.rs` in the last column is a test in `crates`. 31 and 32 turned
up while testing the others, and 33 while trying to keep a syntax tree in arrays. Item 41
turned up while writing random programs with boxes, 42 to 50 while writing the checker in
ANVL, and 52 to 55 while writing the lowering.

### Current performance work

This order applies to performance experiments only. Qualification stays unchanged.

1. **Matrix loops.** Prove flat indices are in bounds and products cannot overflow
   in [matmul](../bench/kernels/matmul/matmul.anvl). Try the same proofs on
   [particles](../bench/kernels/particles/particles.anvl) and
   [Levenshtein](../../native-tools/levenshtein.anvl). Keep checks when unsure.
2. **Reduce storage across calls.** All 946 functions still fit the unchanged
   16 MiB limit individually. [Nested calls](#what-reduced-compiler-storage)
   reuse disjoint tables in `llvm.write_each`. Compare contiguous storage
   [at priority 2](#what-to-try-next-in-order) before tuning fixed tables
   further. Measure remaining copies in `llvm.write_step` during emission.
   Check recursion, aliases, saved values, writeback and the first panic.
3. **TODO: Reduce isolated startup** ([item 56](#backlog)). Preserve fresh
   workers, SDK checks, sandboxing and cleanup.

#### What reduced compiler storage

As tables shrank and the compiler reused space after the last read, the
number of original functions that fit rose from 872 to 878, 893, 916,
927, 938 and finally 943 of 943. Two helpers, `flow.cell_type` and
`flow.type_code`, already fit. Adding `types.read_words` and clearing the
last five refusals took the total from 940/945 to 946/946 with no losses.

Four fixes covered `coverage.is_useful`, `llvm.write_each`, `steps.lower_files`
and `storage.share`. Omit unused return buffers but keep live results distinct.
Lend a read-only table only when it cannot overlap a mutable argument.
Reuse scratch after reload, never across simultaneous snapshots. The
planner can retry once when the first plan exceeds the limit. Include
eligible local arrays, but reuse only dead versions.

Moving the parse tree into callers exceeded Cranelift's frame budget.
Instead, [`types.read_file`](../../bootstrap/types.anvl) calls `read_words`
to finish token and name processing before filling the pieces table.
The two planned frames take 14,156,864 and 15,736,720 bytes. Both are
live during the call.

Run the [host tests](../../../crates/anvl-elaborate/tests/llvm_host.rs) and the planner and reader checks.

```sh
cargo test --release --locked -p anvl-elaborate --features cli --test llvm_host -- --include-ignored
cargo test --release --locked -p anvl-native --features native-dev --lib slots_retry_
cargo test --release --locked -p anvl-elaborate --features cli --test bootstrap_lexer type_reader_handles_later_files
```

Two local surveys of 55 files agreed. Nested calls can lend distinct read
tables and forward a disjoint `inout` table when its old value is dead.
Require an immediate commit after a checked update and an exact reload
after a call. Keep saved copies, repeated arguments and scalar scratch
private when in doubt. To repeat the survey, instrument the
[bootstrap driver](../../../crates/anvl-elaborate/examples/support/bootstrap_program.rs)
to record physical and charged LLVM bytes per function. Run `bootstrap itself`
twice, retaining refusals and stopping before linking. Of 946 functions,
368 needed less space and none needed more. All charges stayed the same.

On each x86-64 host, Clang at `-O0` emitted identical objects with and
without `-fstack-usage`. Match call sites to the object and sum machine
frames from entry without repeating a function. On Ubuntu the path to
`check.check_function` fell from 71,408,616 to 18,191,944 bytes and the
path through `storage.share` from 87,999,400 to 54,771,832. The maximum
fell from 237,268,824 to 66,993,592 bytes, only 115,272 below the
[64 MiB worker limit](../../../crates/anvl-native/src/shared/native_sandbox_linux.h).
Windows measured 66,993,816. All 4,953 sites including entry matched.
These sums exclude runtime costs. Only 941 functions were directly reachable.
With 67 recursive groups and ten indirect calls, the peak remains unknown.

Two follow-up surveys found 86 smaller planned frames, none larger and
no charge changes. Lend distinct record tables to proven read-only leaves.
Forward a checked update only when it commits to the same destination.
Keep snapshots for overlapping reads or mismatched reloads. On Ubuntu
the machine frame for `llvm.write_each` fell from 12,069,400 to 6,564,232
bytes. The longest direct path without repeats fell to 55,458,952 bytes
on Ubuntu and 55,459,224 on Windows. This leaves 11,649,912 and 11,649,640
bytes respectively before runtime costs. All 4,953 sites still matched.

The ordinary [self-build](../../bootstrap/README.md#compare-the-compiler-stages)
matched stage 2 and 3 steps, LLVM and executables on both hosts. Median
times went from 8.65 to 8.99 s over five Ubuntu pairs and 26.03 to 25.25 s
over three Windows pairs. Neither showed a consistent gain. The earlier
LLVM seed stopped before `checked`. A later Ubuntu trial was still working
when stopped after three minutes. With only the stage 1 backend switched to LLVM,
`bootstrap run` compiled, linked and ran the nested test below. It returned
`(769, 99461, 3)` in 34.84 s on Ubuntu and 45.29 s on Windows.

On both hosts, the LLVM-seeded and ordinary self-builds produced identical
steps, LLVM and executable bytes. In the bootstrap driver's link step,
change only `shared::native::compile` to `shared::native::compile_llvm`.
Keep `Optimization::None` and run the following command.

```sh
cargo run --release --locked -p anvl-elaborate --features cli --example bootstrap -- itself
```

Excluding Cargo, bootstrap took 1,013 s on Ubuntu with three cores
(`taskset -c 0,2,4` before `cargo`) and 476 s on Windows with normal
scheduling. First-pass emission dominated at 443.5 s and 218.4 s respectively.
An earlier Ubuntu check failed with OS error 11. We stopped another run
after emission workers turned over around 120 s without returning results.
Restricting Windows to three cores still launched eight workers and a check
timed out. The same binary passed without that restriction. These single
runs test reproducibility, not relative speed.

Earlier tests cut 2,048 enum swaps from 51.16 to 32.40 ms and 2,048
reads while growing a log from 99.01 to 86.95 ms. A follow-up reader
test gave mixed results over eight pairs. Wall time rose from 91.77 to
94.26 ms while kernel time fell from 65.11 to 64.12 ms. Self-build rose
from 8.88 to 9.20 s with one more function.

For the nested test, pass two mutable 4,096-row tables and one read table
through two calls. Update the last row 256 times with `--native-opt none`.
Across five alternating pairs, median kernel time fell from 33.21 to
10.65 ms on Ubuntu and 45.55 to 15.93 ms on Windows. Windows wall time
shifted less than its zero-round control. All six [stock kernels](../bench/README.md)
gave correct answers. The geometric mean of compact launch-through-exit time relative to
checked Rust was 0.772× on Ubuntu and 1.545× on Windows.
Windows missed both targets, with particles at 2.536×. Isolation differs.
Ubuntu heapsort rose from 302 to 387 ms across runs, but compiling the
same input with both compilers produced byte-identical packages.

Follow the [plan](../../../PLAN.md#complete-self-hosting-first). Match steps,
LLVM and executables for stages 2 and 3 on both hosts. Test one shared proof
against [checked peers](../PERFORMANCE-GOALS.md#language-and-execution-efficiency)
and retain the first out-of-bounds fault. Detect an injected [scanner rescan](../../bootstrap/README.md#parser-cost-pilot)
on held-out UTF-8 without flagging clean scans. Measure isolated startup
separately. For [LOG-005](../../../tasks/LOG-005.json), reproduce Linux exit
125 and verify output, receipts and cleanup on both hosts.

### What to try next, in order

1. **Self-host first.** Follow the [compiler plan](../../../PLAN.md#complete-self-hosting-first).
   Reconcile Alpha with the Rust changes at `feat/high-level-ergonomics@5d41989e`
   for [items](#backlog) 17 (field updates beside owned values), 18 (tuple
   `let`), 22 (projected `inout`), 30 (text patterns), 52 (fallible allocation)
   and 54 (matching again in a guard). The bootstrap still refuses cases in
   [unready](../../bootstrap/unready.anvl) and [compose](../../bootstrap/compose.anvl).
   Check [`NOT_READY`](../../../crates/anvl-elaborate/tests/bootstrap_steps.rs)
   case by case. For each feature require hand-derived results and specific
   errors through Rust, the self-hosted compiler and native execution. Keep
   adverse cases such as overlapping loans and moves in guards. Repeat the
   [ordinary and LLVM-seeded builds](#what-reduced-compiler-storage) on Windows
   and Ubuntu. Match stage 2 and 3 steps, LLVM and executables per host.

   Keep the [field, payload and enum checks](../../../crates/anvl-elaborate/tests/support/bootstrap_types.rs#L1436)
   (pairs 01, 02 and 06, including unknown fields and wrong payloads) against
   [hand answers](../self_host_checks/expected.json)
   and Rust diagnostics. Check ownership, effects and verified native results too.
   Compare a simple generator with [typed labels on demand](../../../research/feature-comparison-and-prospects-2026.md#typed-bootstrap-labels).
   Keep Rust for recovery. Repeat the [self-build](../../../crates/anvl-elaborate/tests/bootstrap_steps.rs#L1325)
   and require independent diverse compilation before trusting the replacement.
   Compare consecutive compiler binaries byte for byte as in [FTLC's bootstrap](https://github.com/rysana-os/ftlc/blob/master/docs/build.md).
   Investigate nondeterminism separately from incorrect behavior.

   **Cover ordinary programs on the release path.** Decisions 0064 and 0065
   are accepted only on `feat/high-level-ergonomics` and await implementation. Follow 0065's
   order: verified shared lowering and LLVM release coverage, then contiguous
   vectors (2), then files (5). Test trusted `native-release` separately
   from `isolated-release` for untrusted work. Keep language checks in both.

   After integration and self-hosting qualification, follow up [item 58](#backlog) with a
   [matched backend comparison](../bench/README.md#proposed-native-code-generation-comparison).
   Use [Blood’s backend result](../../../research/feature-comparison-and-prospects-2026.md#blood-and-direct-native-code-generation)
   to ask where ANVL spends build time. First measure shared lowering and test
   removing one provably redundant copy or bounds check. Keep [priority 7’s Blood comparison](#what-to-try-next-in-order)
   separate from this ANVL experiment.
2. **Validate in-place arrays (item 36), then try contiguous vectors.** For
   [nested loops](https://github.com/anomalyco/blood/pull/4872) over `0 ≤ i < j < n`,
   advance `i` until it reaches `n`. Require exactly `[(0,1)]` at `n = 2`.
   Raise `n` to 3. Expect `[]` if `i` carries over and `[(0,1),(0,2),(1,2)]`
   if reset. Force a stale `i = 1` and require the check to reject the stray
   `(1,2)`. Check old snapshots after mutation, aliases across calls
   and `take` from enums against hand answers at both optimization levels.
   Keep the copy fallback when unsure. Extend [random_arrays.py](../../../tools/random_arrays.py)
   to replay seeds and shrink failures without changing the reason. Count
   correct values separately from refusals, shared errors and timeouts.
   Require parity on `--llvm` and `--compare-lowered`. Measure copies, stack
   and time on the actual parser.

   For contiguous `Vec<T>` and raw bytes (`Vec<u8>`), check empty creation without
   allocation, growth from 0 to 4 to 8, reverse drops and zero-sized elements.
   Reject overlapping loans and report the first invalid byte on UTF-8 conversion.
   Detect capacity overflow before requesting memory. A failed `try_push`
   must drop the item and leave the vector unchanged. Replay allocation
   failures and match answers, errors and ordered
   allocation records across Reference, Core SSA, Lowered, Wasm, Cranelift
   and LLVM. Before migrating more code, compare one compiler table and the
   [builder](../../../library/string_builder.anvl) with today's fixed array
   and tree on identical inputs. Measure stack, heap, copies and elapsed time.
3. **Reduce allocation waits (item 23).** [Decision 0054](../../../spec/decisions/0054-shared-native-lowering.md#allocation-recording-amendment---accepted-2026-10-25)
   permits local counting for eligible ordinary `anvl run --native` calls.
   Keep limits, isolation, failure order and full recording and replay for tests
   and differential runs. The owner decides whether to extend this to `anvl build`.
   Separate IPC, computation, printing, peak memory and end-to-end time.
4. **Reuse builds and tests by dependency.** Key specializations deterministically.
   Edit a callee, effect or import. Compare with fresh builds and test runs.
   Invalidate affected tests and treat stale or uncertain entries as misses.
   Give [parallel workspace slots](https://github.com/anomalyco/blood/pull/4083)
   separate locks and versioned caches. Cross-worktree sharing is only a proposal.
   In the [worktree benchmark](../bench/README.md#worktree-benchmark), compare
   the first edit and four concurrent edits with independent outputs and the
   [Forge controls](../../../research/feature-comparison-and-prospects-2026.md#forge-and-builds-across-worktrees).
   Check whether [higher build throughput](../../../research/feature-comparison-and-prospects-2026.md#pulse-and-compiler-throughput)
   slows one edit or the resulting program.
   At 1,000 functions, [target](../PERFORMANCE-GOALS.md#compiler-and-development-performance)
   ≤300 ms to rebuild and ≤1 s from edit to correct result.
   - **Measure ten consecutive edits.** Extend the [paired edit benchmark](../bench/README.md#paired-edit-benchmark)
     with a fixed sequence on the [bootstrap scanner](../bench/README.md#compiler-workload),
     then on the compiler written in ANVL. Include an unchanged
     retry, a body edit, a public contract change, a type error and its repair.
     Compare fresh and reused runs on Windows and Ubuntu. Count every attempt
     through the correct result, including failed builds and focused tests.
     Check hand answers and diagnostics. Never launch stale output after an error.
   - **Measure link reuse in development.** Compare a fresh link with
     [verified reuse in one session](../../../crates/anvl-elaborate/tests/build_session.rs#L301)
     on quickstart and 1,000 helpers. Repeat unchanged, then edit one helper and
     require the new answer. Separate SDK verification, linking, packaging and
     isolated startup from time to the correct answer. On Windows,
     [trace package reads and process creation](../../../research/feature-comparison-and-prospects-2026.md#windows-package-launch)
     across fresh builds and repeat launches before changing the launch path.
     The earlier estimate of 200 ms per start needs checking across builds.
     Keep the [Jolt build and launch comparison](../bench/README.md#optional-jolt-comparison)
     separate from ANVL edit times, self-hosting and release qualification.
     Preserve SDK authentication, admission, limits, fresh isolation and cleanup.
     Reject tampered artifacts and occupied outputs. Measure overlap only once.
     [Tobi Lütke](https://x.com/tobi/status/2136152681865691298) and
     [Ravi Daparthi](https://x.com/ravidaparthi/status/2136167409178607948)
     describe the cost of repeated builds during agent repairs.
   - **Try stable LLVM partitions for optimized builds.** Compare today's single
     module with [stable groups of functions](https://x.com/corentinanjuna/status/2136598501865775428)
     and [parallel code generation](https://x.com/steeve/status/2136104209736995281).
     Count functions and objects rebuilt after one edit. Check inlining dependencies.
     Compare cold and incremental builds, peak memory, binary size and runtime
     on held-out programs. Keep development and release results separate.
     The [large mixed-language results](https://x.com/corentinanjuna/status/2135855926619816388)
     are external reports. No build-system or backend switch is implied.
   - **Test verification reuse against a fresh check.** Try [Zerolang's separate
     code and test identities](https://zerolang.ai/docs/catalog) on the
     [byte search contract](../bench/README.md#optional-zerolang-byte-search).
     Bind each result to the exact code, callee assumptions, target, toolchain
     and policy. Change tests alone and rerun them without rebuilding unchanged
     code. Change a callee's effects, layout or contract and invalidate dependent
     results. Reject altered machine code and stale proofs. Count a skipped
     check separately from a pass.
   - **Explain retained work.** Try [FTLC's per-function reports](https://github.com/rysana-os/ftlc/blob/master/docs/command-line.md)
     on demand. Show source locations, IR size before and after optimization,
     emitted bytes and why calls, allocations, checks or scalar loops remain.
     Compare optimized and unoptimized answers, errors, effects and limit
     boundaries against hand answers and deliberately faulty cases.
     Start with one library operation, `vec::try_push` with and without growth.
     Record cost and allocations by input size, ownership, failures and
     required capabilities. Distinguish what the
     [compiler proves](../../../PLAN.md#make-a-change-prove-itself) from what
     [growth checks measure](../../bootstrap/README.md#parser-cost-pilot)
     and what remains unknown.
   - **Measure the remaining link work.** Account for precompiled runtime code,
     object file I/O, process startup and final image assembly. If these costs
     dominate, evaluate [in-process linking](https://rysana.com/ftlc) separately.
     Require identical SDK checks, ABI, hardening and isolation.
5. **Test services and edits safely.** Substitute a mock at compile time.
   Compare its effects and failures with the real service under existing
   grants and checks. Reject any extra access.
   Use compiler explanations and impact to preview opt-in fixes and migrations.
   Recheck and require a second pass to make no edits. Never infer `Copy` or authority.
   - **Try files only after release coverage and vectors.** Pass `inout files: Files`
     under `!{io}`. Neither the parameter nor the effect grants access. Require
     explicit host grants. Replay bounded `Vec<u8>` transfers in memory across
     engines, including partial reads, denied writes and cleanup.
   - **TODO: Try a generated client offline.** From one checked
     [word-count contract](../../word_count.anvl), generate a typed TypeScript
     adapter and compare it with a handwritten client. Expect 4 UTF-8 bytes,
     3 scalars and 2 words for precomposed `é a`. Change a result field's type.
     Require the stale client to fail at build time and invalidate affected
     code and tests. Reject malformed replies and oversized inputs at runtime.
     Preserve authority checks and keep framework policy in libraries.
     Measure edit feedback time and duplicated code removed.
6. **Check trust boundaries.** Reject access to private names across modules.
   Read one bounded snapshot and cap total work. Test corrupt caches and
   dependencies, including Git replacement refs. Keep secrets out of errors.
7. **Compare [Blood v0.0.23](https://github.com/anomalyco/blood/releases/tag/v0.0.23)
   separately** from [v0.0.19](../bench/README.md#optional-blood-release-comparator).
   On Windows and Linux compare ANVL and Blood with checked Rust and Go on
   all six kernels, held-out inputs, LOG and CSV. Record modes, cold and warm
   edit/check/build times, unavailable runs and mismatches.
   Compare FTLC with GCC and Clang on shared C or C++ workloads, adding ANVL
   where behavior matches. Run single-threaded and with equal job budgets.
   Match target, flags, libraries and hardening. Record [differences](https://github.com/rysana-os/ftlc/blob/master/docs/differences.md)
   and unsupported cases. Measure clean, warm, unchanged and edited builds
   through correct output, peak memory, deployed bytes and execution time.
8. **Finish the two-app Developer Alpha** through [LOG-005](../../../tasks/LOG-005.json)
   and the [delivery plan](../../../experiments/log-cli-001/plan.md#current-execution).
   Reproduce Linux exit 125. Require correct output, receipts and cleanup on
   both hosts. Rerun current verification. Release qualification remains separate.

**Later, outside Alpha.** Version and test first-party libraries with the
compiler. Share API naming, diagnostics and documentation conventions.
Start with JSON, then TOML and YAML. Keep web, storage, UI and audio in
optional packs and support interop with outside libraries.

Compare two research perspectives on the same task:
[consistent libraries upgraded together](https://x.com/kitlangton/status/2138741950073422185)
and [competition with independent packages](https://x.com/doug_tarr/status/2138738035349188610).
Try an upgrade, offline rollback and conflicting dependencies. Measure edit
time and agent repair attempts to reach the correct answer. Link only used
code. Compare a tiny app's build time and binary size before and after adding
an unused package. Aim for negligible overhead.

### Checks for the existing priorities

Keep the order above. Use these [research leads](../../../research/feature-comparison-and-prospects-2026.md#common-task-research)
when the corresponding work comes up.

- **4. Dependency checks.** Give two modules a `parse` function. Test only one.
  Add and remove an import cycle. Compare the change report with resolved
  calls and a fresh test run. A clean report cannot justify skipping tests.
  For the relaxed multiply-add example, independently require both allowed
  results to pass and the wrong sign to fail even when no trap occurs.
- **5. Services and edits.** Add a service call in a leaf and remove it. Trace the
  requirement through an unchanged caller to the root. Require refusal
  without a grant and no stale requirement after repair. Separately, script
  a counter edit from a local reassignment to a helper that changes 4 to 5.
  Omit the marker on a plain call, then restore it. Count changed sites,
  unrelated diagnostics and stale errors after repair in each language.
- **7. Workloads.** Start the [common task comparisons](../bench/README.md#common-task-comparisons)
  with decimal overflow, duplicate sort keys and hand-calculated CSV groups.
  Check malformed input and exact output before timing. Defer JSON until
  contracts match and HTTP until the owner approves network access.

Try these together for [priorities 4, 5 and 7](#what-to-try-next-in-order).
Treat the [Blood skill](https://github.com/anomalyco/blood/blob/dev/skills/blood/SKILL.md),
[Emrah’s post](https://x.com/emrahdma/status/2138372632101949579) and
[developer experience report](https://x.com/NathanFlurry/status/2138340690954510644)
as proposals to test. Measure feedback time locally.

- **4. One-line edit.** Time cold and warm edits to the correct verdict.
  Change a callee’s effects. Check invalidation and compare dependency-selected
  tests with a clean full run. Show the affected loop’s time and space costs,
  distinguishing measured growth, proven bounds and unknowns.
- **5. Reproduce a fault.** Pass deterministic fake files and a clock into the
  sandbox as [service values](#language-changes-to-consider-in-order). Run
  seeded property tests. Denied grants must stay denied. Shrink a failure
  and replay the same fault without granting new access.
- **7. Write a held-out app.** Compare the same agent with and without an
  optional, versioned app skill and offline examples. Show familiar syntax by
  example. Find existing signatures, effects, docs and callers before writing
  code. Omit the marker on a valid whole-variable call. Require a
  machine-readable source span and repair (`bump(n)` → `bump(inout n)`),
  then rerun. Extend the
  [earlier pilot](../../../experiments/agent-workflow-closure-001/README.md#fresh-bounded-pilot-completed)
  by counting invented APIs, missed failures and redundant work alongside
  time to the correct result.

## Everyday work that is out of reach

Added December 25, 2026 at the owner's request. ANVL should be able to take part in every
kind of everyday programming, but today a program takes one text or a few typed
values and returns one result. An agent benchmark that covers features, backends,
systems, frameworks and frontends would have to leave ANVL out of most tasks.

Almost every gap has a row in the [feature table](../../../PROGRESS.md#feature-families),
usually deferred or unassessed. This list adds the work each one blocks and a first
program that would show it works. The letters group examples by need. Follow the
[priorities above](#what-to-try-next-in-order) and the [plan](../../../PLAN.md).

| | Missing today | Work it blocks | First program to aim for | Feature row |
|---|---|---|---|---|
| A | Split and search text. Turn a decimal number into text. | Nearly every script | Read a log and print the average time per page to one decimal | F05 |
| B | Larger input. `run` takes at most 64 KiB. | Logs, exports, data work | Count the lines of a 100 MB file in constant memory | F08, F30 |
| C | JSON, dates, random numbers and hashing | Services, settings, web pages | Read a JSON list, change one field, print it, and give the position of a mistake | F05, F30 |
| D | Programs of several files in `build`, `serve` and `test`. Only `check` and `run` take `--module`. | Any project beyond one file | Build and test [the shapes example](../modules/01_shapes.anvl) | F18, F32 |
| E | `for` over a list, closures, methods, traits and tuples in `let` | Short, familiar code | Rewrite the [word counter](../../word_frequency.anvl) with them and compare | F02, F03, F07, F11, F12 |
| F | Read and write files and folders chosen while running | Command-line tools, build scripts | Copy a folder, skip one pattern, name each file that failed | F30 |
| G | A web service and a web client. `serve` answers only `POST /`, takes up to 4 KiB and returns 200 or 422. | Backends | `GET /items/3`, `POST /items`, a 404 and a 400 | F30 |
| H | Data that outlives a request | Backends | Kill the service during a write, restart it and find every confirmed item | F30 |
| I | Several things at once, with time limits and cancelling | Services, fast file tools | Hash 1,000 files with 8 workers and stop them all when one fails | F25, F26 |
| J | Packages with versions | Frameworks, shared code | An app with two packages and a lock file that builds offline | F31 |
| K | Browser events, requests and page updates without hand-written JavaScript | Frontends | An editable list, tested in a browser | F33 |
| L | Print while running, read options by name, choose an exit status and start other programs. Typed arguments work, and `--unwrap` turns an `Err` into a failing status. | Command-line tools, build scripts | A tool with two named options that prints each problem as it finds it and exits with 2 | F30 |

What each kind of benchmark task needs first:

- **A feature in an existing project:** A and D. ANVL can try one now, but only with `run`.
- **A web service that saves data:** A, C, G and H.
- **A systems job, such as processing many files:** A, B, F and I.
- **The same service on a framework:** all of those, plus J and a framework to use.
- **An interactive page:** A, C and K.

The [proof programs](../../../PROGRESS.md#proof-program-portfolio) already plan a native backend service,
a database and a web platform for later milestones. Use those as the larger targets.

## Language, runtime or library

Added December 25, 2026 at the owner's request: for everything in A to L, what should be
part of the language and what should be in the standard library? The test follows
rules ANVL already has. The plan keeps a fix in [a library](../../../PLAN.md#know-when-to-stop)
when a library can solve it. The guide lets the compiler know a built-in only where
[representation, access or basic operations require it](../../../anvl_unified_development_guide_v0_4.md#11-core-prelude-contracts),
and already sketches [the library's layers](../../../anvl_unified_development_guide_v0_4.md#28-standard-library-layering).

- **Language:** the compiler has to understand it, or no library can do it at a usable
  cost. Control flow, ownership, captured values and effects belong here.
- **Runtime:** it needs the machine. Keep these few and small. The signature shows
  each one and the host has to allow it.
- **Library:** ordinary ANVL can do it, and most programs need it.
- **Pack or tool:** only some programs need it, it changes often, or it is about
  files and builds.

| | Language | Runtime | Standard library | Optional pack or tool |
|---|---|---|---|---|
| A. Text | Done: `text::slice` copies part of a text | | Find, split, trim, numbers to text and back | Regular expressions |
| B. Larger input | `Vec<u8>` for raw bytes | Read in bounded chunks | Read by line, bytes to text and back | |
| C. Data | Read and change what a list or tree holds, in place | Clock, secure random bytes | JSON, UTC dates, seeded random numbers, SHA-256 | Time zone tables, big numbers |
| D. Several files | | | | `--module` for `build`, `serve` and `test`. Import the library without listing its files |
| E. Short code | `for` over a list, tuples in `let` (18). Perhaps closures, later traits and methods | | Sort, set, map, filter | |
| F. Files | Later, a close that cannot be forgotten | Open, read, write, list | Paths, folder walks | |
| G. Web | | Connections, encryption | HTTP messages | HTTP client and server, routes, frameworks |
| H. Saved data | | A write that survives a crash | | Key-value store, database drivers |
| I. Parallel work | What tasks may share, and what cancelling does | Tasks, timers | Worker pools, time limits | |
| J. Packages | | | | Fetching, versions, lock file |
| K. Browser | | Events, page updates, requests | HTML building and escaping | Interface frameworks |
| L. Command line | | Output while running, exit status, starting a program | Formatting, logging | Option parsers |

### What works as a library today

These were written in ANVL at `6c524b9` and compared with Python's answers or with
answers worked by hand. None needed a language change to be correct:

- find, slice, split and trim
- decimals to text and back, including the shortest form that reads back exactly
- JSON with the position of a mistake
- SHA-256, seeded random numbers and UTC dates
- stable sort, a set, and map, filter and fold

Cost was the problem, and much of it was not the language. Splitting 20 KB into 2,550
fields took between 5 and 15 seconds with the interpreter on a busy computer. Nearly all
of that was item 19, which is fixed since: copying every field without a list took 0.3
seconds. Compiled, copying is a large part of the cost, and splitting 40 KB stops at
item 20.

### Fix first

Follow [priorities 1 and 2](#what-to-try-next-in-order) for items 17 and 22
and the remaining array checks in 36. Keep [item 20](reports/allocation_count.anvl)
as the allocation-limit control.
For item 23 the owner still decides whether a program made with `anvl build`
may count its own allocations too.

### Language changes to consider, in order

Changes beyond accepted decisions need the owner's approval.
Five from this list were added on December 25 and 26, 2026:
a function can [take an `inout` value and give it back](../../../spec/decisions/0057-give-an-inout-value-back.md),
[`for` counts over a range](../../../spec/decisions/0058-count-with-for.md),
[plain numbers take the type of the value beside them](../../../spec/decisions/0060-plain-numbers-beside-a-value.md),
[`text::slice` copies part of a text](../../../spec/decisions/0061-copy-part-of-a-text.md)
and [`unbox(b)` reads what a box holds](../../../spec/decisions/0062-read-what-a-box-holds.md).

1. **Change what a list or tree holds, in place.** Reading works: a function can
   [walk through a tree](reports/box_read.anvl) or print a JSON value that it was only lent.
   Changing still means taking the content out and putting it back in a new box, so
   `vec_push` and `map_put` build the path to their item again each time. Compare
   the [current tree](../../../library/vec.anvl) with [priority 2's contiguous
   vector](#what-to-try-next-in-order) by adding 10,000 numbers and changing each
   one. Revisit `inout unbox(b)` only if a tree still needs it.
2. **`for` over a list.** Revisit after the vector comparison. A function cannot
   hand back an item for reading only, and without traits there is no agreed
   name for "next".

Leave these until a real program needs them:

- **Closures.** A function and a context argument cover most cases. Two values that were
  only lent [cannot go in one record](reports/lent_pair.anvl), but they can be two arguments.
- **Traits and methods.** A map can store its own compare and copy functions, so a caller
  passes them once. If that is not enough, try "can be compared" and "can be copied" as
  requirements on `T` before a full trait system. Plain functions do the job of methods.
- **When live files arrive:** a close that cannot be forgotten, and effects that follow a
  callback, so that `map` does not need a second version for functions that use `io`.
- **Parallel work, and calling C.** Both need their safety rules before any syntax.

For [priority 5](#what-to-try-next-in-order), use the guide's
[services passed in as values](../../../anvl_unified_development_guide_v0_4.md#32-operating-system-abstraction)
under the existing `io` effect. Host grants remain a separate decision.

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
needs one too wherever the specification does not settle it.

## Workarounds to retire

- Avoid common names such as `value` and `index` for functions (2).
