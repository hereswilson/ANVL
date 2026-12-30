# ANVL

ANVL (pronounced "anvil") is the AI-Native Versatile Language. “AI-Native”
is the project identity and a governed design target, not a present claim of
competitive parity, productivity, or superiority; implemented and measured
status is reported below.

Start with the [design handbook](DESIGN.md) for current choices, implementation
boundaries, research, all accepted decisions, evidence gaps and revisit triggers.
It is a checked navigation layer, not a competing specification.

The [roadmap audit](research/feature-comparison-and-prospects-2026.md#roadmap-audit)
recommends what to do next and records where the tests missed real differences.
The [idea gap review](research/feature-comparison-and-prospects-2026.md#idea-gap-review)
explores nine additional capabilities, including how two passing edits can
combine to produce a wrong result.
[Product goals](PROGRESS.md#product-goals) shows how to measure these goals
and decide when a tradeoff is worth making. The [original roadmap](PROGRESS.md#original-roadmap) compares the guide's milestones,
parallel work and first backlog with current evidence. [Language features](PROGRESS.md#language-features)
lists the selected features still missing execution evidence. [AI-native delivery](PROGRESS.md#ai-native-delivery)
tracks the additional proposals and their next checks. Run
`pwsh -NoProfile -File tools/progress.ps1 -TestOutcomes` to exercise the linked
Rust suites. See [upkeep](CONTRIBUTING.md#design-handbook-upkeep) when changing a row.

## Five programs to try

From the repository root, build the CLI once. See the [quickstart](#five-minute-quickstart)
for the Rust and C toolchains.

```sh
cargo build --release --locked -p anvl-elaborate --features cli --bin anvl
./target/release/anvl run examples/calculator.anvl --unwrap -- '12+3*(4-1)'
./target/release/anvl run examples/stats/main.anvl --unwrap --input examples/stats/sample.csv
./target/release/anvl run examples/stats/main.anvl --unwrap --input examples/stats/sample.json
```

1. The [calculator](examples/calculator.anvl) prints `21`. It handles parentheses,
   signs, precedence and checked 64-bit integer arithmetic. Division truncates
   toward zero. Use `--` before literal arguments that might look like flags.
   With `--unwrap`, a returned `Ok` prints its value and an `Err` goes to
   standard error with a failing exit status. Omit it to see the full result.
2. The [stats program](examples/stats/main.anvl) prints
   `Stats { count: 5, min: -7, max: 42, sum: 76 }` for either file.
   It accepts a nonempty JSON array of signed 32-bit integers or one such integer
   per CSV line without a header, up to 4 KiB. The CLI reads one regular UTF-8
   file up to 64 KiB and supplies its content as the sole text argument.
3. The [word counter](examples/word_count.anvl) counts UTF-8 bytes, Unicode
   scalars and words separated by spaces, tabs, CR or LF. Start the server
   and send the request from a second terminal.

```sh
./target/release/anvl serve examples/word_count.anvl --listen 127.0.0.1:8080 --workers 2
curl --data-binary 'hello world' http://127.0.0.1:8080/
```

The local development server accepts one HTTP/1.1 `POST /` per connection,
with a matching Host, Content-Length, up to 8 KiB of headers and 4 KiB of UTF-8
body. Responses are limited to 64 KiB. Reads and writes each have a five-second
deadline. Each request gets fresh interpreter limits of 1,000,000 transitions,
1,000,000 value elements and 64 MiB of value bytes by default. Use 1–16 workers
(default up to four) and port 0 for an assigned port. Stop with Ctrl+C.
Both I/O modes give the program only text. It gets no filesystem or socket handle.

4. Build a [telemetry validator](examples/telemetry-validation/validator.anvl)
   on Ubuntu or Windows x86-64 with the pinned native SDK. It prints `0` for this reading.
   Use a fresh output path. This development executable embeds the source,
   a launcher and a compiled worker. It revalidates the program at startup
   and needs executable temporary storage. Linux uses procfs, Unix sockets
   and seccomp. Windows uses the same AppContainer launcher as native runs.
   It accepts scalar arguments or one read-only UTF-8 text argument up to
   64 KiB. The program receives only the bytes supplied by the caller.

```sh
export CARGO_TARGET_DIR="$HOME/.cache/anvl-ailang-target"
cargo build --release --locked -p anvl-elaborate --features cli --bin anvl
"$CARGO_TARGET_DIR/release/anvl" build examples/telemetry-validation/validator.anvl --native -o ./telemetry
./telemetry 42 10 100 true true
```

5. Run `node examples/telemetry-validation/browser/build.mjs` with the locked
   Cargo dependencies cached. Open `target/telemetry.html` directly and adjust
   the reading or limits. The [browser demo](examples/telemetry-validation/browser/index.html)
   embeds the same validator compiled to Core WebAssembly. It needs no server.

### Split a program across files

List each extra file with `--module NAME=FILE` on `check` or `run`. This
program imports a struct, an enum, a constant, a type alias and a function
from [shapes.anvl](examples/basics/modules/shapes.anvl) and prints `168`.

```sh
./target/release/anvl run examples/basics/modules/01_shapes.anvl \
  --module shapes=examples/basics/modules/shapes.anvl
```

Imports are explicit, as in `use shapes::{Shape, area};`. Mark a declaration
`pub` to share it. Everything else stays private to its file. A `module`
line is optional, but it must match the name you give the file. The compiler
never searches for files, so a missing one is an error that names the option
to add. Files may import each other.

All files together share the 4 MiB source limit, with at most 64 files.
`--std` adds its declarations to the main file only. To share a collection
between files, list it instead, as in `--module map=library/map.anvl`, and
import what you use. The [ANVL parser](examples/bootstrap/README.md) is split
this way. `build`, `serve`, `test` and `impact` still take one file.

A struct field without `pub` is private to its file. Other files can't read,
set, build or match on it, so a file can guarantee how its values are made.
Patterns elsewhere skip private fields with `..`. See
[Decision 0055](spec/decisions/0055-private-struct-fields.md).

### Mistakes the compiler refuses

These four used to pass without a word or fail with an internal error. Each is
now an error at its own line. See
[Decision 0056](spec/decisions/0056-refuse-four-silent-mistakes.md).

- Ignoring a `Result`. Handle it with `match` or `?`, or discard it with
  `let _ = value;`.
- Reading an owned value through a branch, as in
  `text::byte_len(if c { a } else { b })`. Read it inside each branch, or move it
  out with `take`.
- Changing the left side of `==` while the right side is worked out.
- A float literal too large for its type. It used to become infinity.

### Count with `for`

```text
for i in 0..vec_len(names) { ... };
for _ in 0..3 { ... };
```

`i` runs from the start up to the number before the end. Both ends are read once,
before the first pass. Counting cannot overflow, so a function that only counts
needs no `panic` in its signature. `while` still does the rest, such as counting
down.

See [a counting program](examples/basics/82_for_range.anvl) and
[Decision 0058](spec/decisions/0058-count-with-for.md).

### Write plain numbers

```text
if 0 < n { ... };
let left = if done { 0 } else { n };
let steps = [1, 2, n];
```

A number without a type takes the type of what stands beside it, in either order:
the other side of an operator, the other end of a range, another branch or another
element. When nothing beside it has a type, it is an `i32`, or an `f64` with a point.
See [an example](examples/basics/86_plain_number_beside_a_value.anvl) and Decisions
[0059](spec/decisions/0059-plain-numbers-take-the-other-type.md) and
[0060](spec/decisions/0060-plain-numbers-beside-a-value.md).

### Leave a part of a type open

```text
let size: Result<_, text> = Result::Ok(n);
```

`_` stands for the part that the value decides, here the type of `n`. The rest of the type
still has to match, so `let size: Option<_> = 5;` is an error. Only the type of a variable
can have it. See [an example](examples/basics/91_leave_a_part_of_a_type_open.anvl) and
[Decision 0063](spec/decisions/0063-leave-a-part-of-a-type-open.md).

### Copy part of a text

```text
match text::slice(line, 0, 4) {
    Option::Some(word) => ...,
    Option::None => ...,
}
```

Positions count characters, and the end is not included. A range that the text does
not have gives `None`. The copy is one allocation, however long it is. See
[an example](examples/basics/88_copy_part_of_a_text.anvl) and
[Decision 0061](spec/decisions/0061-copy-part-of-a-text.md).

### Change a value in place

`inout` lends a variable to a function that may change it. The function can also
take the value apart, as long as it puts one back before it returns:

```text
fn note(inout log: Log, line: text) !{alloc, panic} {
    match take log {
        Log { lines, body } => {
            log = Log { lines: lines + 1_usize, body: text::concat(body, line) };
        },
    };
}
```

If any way out leaves the variable empty, the error says so at that place. See
[a program that works](examples/basics/80_inout_value_given_back.anvl),
[one that is refused](examples/basics/81_inout_value_not_given_back.anvl) and
[Decision 0057](spec/decisions/0057-give-an-inout-value-back.md).

### Read what a box holds

```text
fn sum(tree: Tree) -> i64 !{panic} {
    match tree {
        Tree::Leaf => 0,
        Tree::Node(rest, n) => n + sum(unbox(rest)),
    }
}
```

`unbox(rest)` reads what the box holds and leaves it there, so `sum` can add up a tree
that it was only lent. `unbox(take rest)` takes it out and uses up the box. What a box
holds cannot be changed in place yet. See [an example](examples/basics/89_read_what_a_box_holds.anvl),
[a program that prints a JSON value it was only lent](examples/basics/programs/12_json_value.anvl)
and [Decision 0062](spec/decisions/0062-read-what-a-box-holds.md).

### See which callers might change

Try a stricter lower bound on a temporary copy of the telemetry validator.
The extra space after `>` keeps the caller at its original byte offset so
the compiler can reuse its body. This example works without the native SDK.

```sh
base=examples/telemetry-validation/validator.anvl
candidate=$(mktemp)
sed 's/reading >= low/reading >  low/' "$base" > "$candidate"
"${CARGO_TARGET_DIR:-target}/release/anvl" impact "$base" "$candidate" \
    --case 10 10 20 true true --case 10 10 20 false true --case 11 10 20 true true
```

The report identifies `in_range` as the edit and `main` as its caller.
The public interface stays the same. Only the first reading changes.

```text
main(10, 10, 20, true, true): 0 -> 4 [changed]
main(10, 10, 20, false, true): 1 -> 1 [unchanged]
main(11, 10, 20, true, true): 0 -> 0 [unchanged]
```

Omit `--case` for a static report. Each `--case` runs the same arguments
on both versions, up to 16 cases. Use an empty `--case` for a zero-argument
entry point. Put limits before the cases. The CLI prints the supplied inputs
and results, so use non-sensitive examples. The [scope and limitations](DESIGN.md#caller-impact)
matter when interpreting an unchanged result.
For example, a public parameter edit can report `parameter 2: read -> take`
and flag public API risk even if the observed answer stays the same. Possible
direct callers are listed separately. This is not a compatibility verdict.

To check that the edit made exactly the intended change on these three
inputs, run both versions against the [expected results](examples/telemetry-validation/expected.json).
Only the first case has a different expected answer after the edit.

```sh
python3 examples/basics/run.py "${CARGO_TARGET_DIR:-target}/release/anvl" \
    --verify-change "$base" "$candidate" --compare-lowered --compare-workers
```

The JSON report should show three verified cases. An unexpected result,
a worker disagreement or a missing comparison makes the command fail.
The reported time covers verification only. By default the checks run one
at a time. Add `--jobs 2` to check both versions concurrently or `--jobs 4`
to check two pairs at once. Results stay in manifest order. Each job can
still use multiple compiler workers with `--compare-workers`.

For a separate check of cached compiler results, use `--verify` to repeat
every reused body check and SSA verification in one process. The command
fails if a fresh result differs.

```sh
cargo run --release --locked -p anvl-elaborate --features cli --example recheck -- \
    --verify "$base" "$candidate"
```

Omit `--verify` to measure reuse, or pass `--fresh` to disable it.
For a [narrow class of signature edits](DESIGN.md#caller-impact), the checker
can keep unrelated bodies while rechecking both calls and function values.
The resident compiler lowers each function again. It can reuse a proof
from the previous successful link when the complete lowered function,
target width and verification limits match. Functions whose verification
consults the graph's nominal context are always checked again. The
`ssa_reused` and `ssa_compared` counts are separate from the first-pass
body counts. Each snapshot still goes through linking and admission.

### Run the same programs on all three targets

The first two examples above use the reference interpreter. To compile those same files
on Linux x86-64, use the WSL build directory from step 4 and fresh output paths.

```sh
bin="$CARGO_TARGET_DIR/release/anvl"
"$bin" build examples/calculator.anvl --native -o "$CARGO_TARGET_DIR/calculator"
"$bin" build examples/stats/main.anvl --native -o "$CARGO_TARGET_DIR/stats"
"$CARGO_TARGET_DIR/calculator" --unwrap -- '12+3*(4-1)'
"$CARGO_TARGET_DIR/stats" --unwrap --input examples/stats/sample.json
```

For a single run, add `--native` to the original `anvl run` commands before
`--`. Use `--compare-native` to check both native optimization levels against
the interpreters. Custom `--value-bytes` budgets for text are interpreter-only
because native execution measures storage and serialized output differently.

For smaller **development executables**, build the CLI with thin link-time
optimization. This takes longer to build the compiler. Use the resulting
CLI for the same `build --native` commands above.

```sh
cargo build --locked --config scripts/native-package.toml --profile native-package -p anvl-elaborate --features cli --bin anvl
bin="$CARGO_TARGET_DIR/native-package/anvl"
```

For **release packaging** on Linux x86-64, follow the
[native tools build instructions](examples/native-tools/README.md#rebuild-from-the-anvl-checkout).
That build embeds a compact launcher template in the CLI and enables
`build --native --release`. The release executable checks its packaged worker
and inputs at startup without recompiling the source. The ordinary CLI
rejects `--release` when it has no template. Both development and release
executables use native resource limits. The interpreter's development
profile applies to plain `anvl run`.

For the browser, run `node examples/text-browser/build.mjs` and open
`target/text-programs.html` locally. You can paste input or choose a UTF-8 file.
The page embeds three import-free modules for the calculator, the file processor
and the word frequency program below. The [JavaScript adapter](examples/text-browser/run.mjs)
passes bytes to Wasm and formats the typed result. To compile another supported
text program into a fresh output file, run

```sh
cargo run --locked --profile wasm-package -p anvl-wasm --example anvl-text -- examples/word_frequency.anvl target/words.wasm --std
```

A program that returns `text` needs no adapter. `run` returns the address of
the length and the UTF-8 bytes that follow it. The second argument is the work
limit, with 0 for the default:

```js
const { instance } = await WebAssembly.instantiateStreaming(fetch("words.wasm"));
const { memory, run } = instance.exports;
const { written } = new TextEncoder().encodeInto(input, new Uint8Array(memory.buffer, 0, 65536));
const at = run(written, 0);
const size = new DataView(memory.buffer).getUint32(at, true);
const output = new TextDecoder().decode(new Uint8Array(memory.buffer, at + 4, size));
```

`run` throws when the program panics or reaches a limit. The adapter turns that
into a message and formats every other result type.

This [experimental Core Wasm compiler](crates/anvl-wasm/examples/anvl-text/main.rs)
handles one read-only text input, all numeric types and conversions, text
construction, tuples, records, variants, boxes, callbacks, contracts, loops
and recursion.
One value can have 256 cells, so an array holds up to 256 small elements. Keep
a larger table in a `Vec`.
Here `usize` has 32 bits. Shifts and multiplying or dividing 128-bit integers
are not supported yet. Its private interface limits input to 64 KiB. Active
calls share 49,152 cells of stack, so recursion stops at the same depth in
every engine: about 2,300 calls for a small function. Each invocation has two
million units of work shared by basic block visits and text equality
comparisons, and the page can allow another amount. An error that reaches one
of these limits names the function.
Modules that allocate use 16 MiB of fixed memory including input, literals
and results. Unboxing an owned value frees its slot for another box of the
same payload size. Other allocations remain until the next invocation
resets the arena. A program can still exhaust storage or execution time
before reaching the input limit.
Host calls and unsupported result types such as boxes fail at compilation.
The restricted Core and Component commands retain their own admission rules.

## Run a hosted program with LLVM

On Windows or Ubuntu x86-64, add `--llvm` to an explicit native run,
comparison or standalone build. The default native backend remains Cranelift.
Use the CLI built with the `cli` feature and the pinned SDK described below.

```sh
anvl run examples/quickstart.anvl --native --llvm
anvl run examples/word_frequency.anvl --std --compare-native --llvm -- "blue red blue"
anvl build examples/basics/programs/09_calculator.anvl --native --llvm -o calculator-demo
cargo test --release --locked -p anvl-elaborate --features cli --test llvm_host -- --include-ignored
```

The first command returns `42`. The comparison checks the two interpreters
and both LLVM optimization levels, including the identity and payload of a
panic. To check the 11 small programs against their expected answers, run
`python examples/basics/run.py PATH_TO_ANVL --dir programs --compare-native --llvm`.
Check that the test suite ran the hosted cases on a machine with the SDK.

The [experimental adapter](crates/anvl-native/src/shared/native/llvm/mod.rs)
supports checked integers through 128 bits, `f32`, `f64`, numeric conversions,
branches, loops, recursive and indirect calls, records, tuples, enums,
arrays, text and boxes. It uses the existing allocation protocol, isolated
worker and standalone packaging. The `--std` library exercises growable
collections. An unsupported LLVM comparison fails explicitly.

Large plain arrays and records can share stack storage when their lifetimes
permit it. A saved copy that the program reads later must retain its original
value. The [storage analysis](crates/anvl-native/src/shared/native/llvm/slots.rs)
keeps separate slots if there are more than 128 candidates in a function or
if it cannot finish within 32 passes.

The [array lowering](crates/anvl-native/src/shared/native/llvm/arrays.rs)
also avoids copying a plain array across an exclusive call when every write
can be committed directly. A single-use Windows or Linux x64 worker whose
entry makes no calls can put one array larger than 16 MiB in up to 64 MiB
of private static storage. The 16 MiB per-function stack budget still applies.
See the [benchmarks](examples/basics/bench/README.md) for full-size workloads.

`--native-opt none` selects Clang `-O0` and `speed` selects `-O2` (default).
Both retain the source checks. This route adds a Clang process and SDK
checks to each build. Set `ANVL_PROFILE_COMPILE=1` for a native run to see
IR generation, object compilation, linking and kernel timings separately.
Source-level debug lines, production qualification and a performance
advantage remain open.

### Build a compact executable

On a Windows or Linux x64 host with the [pinned SDK](crates/anvl-native/src/shared/native-sdk.json),
build the standalone launcher and compiler together. Use the CLI path the
[helper](tools/build_compact.py) prints. For example, with the default Cargo
target directory on Windows, run

```powershell
python tools/build_compact.py
./target/release/anvl.exe build examples/quickstart.anvl --native --llvm --release -o quickstart.exe
./quickstart.exe
```

The last command prints `42`. On Linux use `python3` and drop the `.exe`
suffixes. For Cranelift omit `--llvm`. Use a fresh output name for each build.
Pass `--native-arm64` to the helper to keep the optional ARM64 object exporter.

Cargo reuses the size-optimized launcher across unchanged builds. The helper
embeds it into the CLI at compiler build time. An ordinary Cargo build of the
CLI can replace that binary, so rerun the helper after changing the compiler.
Without the embedded launcher a `--release` build fails explicitly.

The compiler verifies the source and lowered program at build time. It ships
the linked worker, a checked description of its arguments, results and panic
sites, and the names needed to display them. The compact executable has no
source compiler or worker cache. Each launch verifies the package, checks the
arguments, starts a fresh isolated worker and validates the handshake and
result. The digest detects corruption. It does not authenticate the publisher.
Function-valued results and metadata over 4 MiB are unsupported. Omit
`--release` for the existing development package with source rechecking.

### Choose an executable build mode

If you only need the answer, use the [verified direct development run](#direct-development-run).
It keeps SDK checks and supervised execution without delivering a package.
Choose `development` below when you need an executable for later runs.

For a compiler with the experimental `build --mode` interface, select exactly
one mode. Existing build flags and defaults continue to work. Keep the mode
separate from backend, packaging and object/IR export flags.

| Mode | Use | Execution boundary |
| --- | --- | --- |
| `development` | Build a development executable | Existing Cranelift `--native --native-opt none` package with source rechecking and an isolated worker |
| `native-release` | Link a trusted freestanding scalar component | Ordinary executable with typed CLI arguments and a result on stdout |
| `isolated-release` | Deploy a supported program with worker isolation | Existing `--native --llvm --release --native-opt speed` compact package with argument, worker handshake and result validation |

All three retain the existing source checks. The ordinary `native-release`
route is limited to the verified [freestanding subset](#export-a-freestanding-function-with-llvm)
on Windows x86-64 MSVC. Linux x86-64 GNU still needs verification for this
mode. It accepts effect-free, acyclic
scalar code using booleans and fixed 8-, 16- or 32-bit integers. Effects,
operations requiring a panic path, loops, recursion, mutable storage,
escaping references and unsupported representations are rejected. A failed
build reports an error without falling back to another mode.

Use ordinary native release only for trusted components. It runs in the
caller's OS process context with the ambient permissions of an ordinary
executable. The isolated modes retain their existing worker containment and
validation contracts. Language checks and OS containment address different
risks.

With the pinned SDK, build the CLI using the compact helper above so all three
commands can use its printed CLI path. From the repository root on Linux,
assuming that CLI is available as `anvl`, use fresh output names:

```sh
anvl build examples/telemetry-validation/validator.anvl --mode development -o validator-dev
anvl build examples/telemetry-validation/validator.anvl --mode native-release -o validator-native
anvl build examples/telemetry-validation/validator.anvl --mode isolated-release -o validator-isolated
./validator-dev 42 10 100 true true
./validator-native 42 10 100 true true
./validator-isolated 42 10 100 true true
```

Each executable should print `0`. On Windows add `.exe` to the output names
and use the matching executable names. These examples need verification on
the current compiler and supported host before making a release claim.

Plain `anvl run` remains interpreted. Use `--compare-ssa` or
`--compare-native` on supported programs for differential checks. The
[testing walkthrough](examples/testing/README.md) and
[assurance checks](CONTRIBUTING.md) remain separate verification levels.

LOG and CSV depend on the fixed private streaming host contract and
supervised launchers. Continue using the
[private application replay instructions](experiments/log-cli-001/plan.md#try-the-private-applications)
for those programs. The build modes do not add general streaming or file-I/O
support.

## Export a freestanding function with LLVM

Use a freshly built CLI with the `cli` feature. This experimental path shares
verified native lowering with Cranelift. The CLI writes LLVM IR to a new file.
Clang selects the optimization level and produces the target object. For
example, build an Apple Silicon object without linking an Apple SDK.

```sh
anvl build examples/telemetry-validation/validator.anvl --native --emit-llvm aarch64-apple-darwin -o validator.ll
clang --target=aarch64-apple-darwin -mmacosx-version-min=11.0 -ffreestanding -O2 -c validator.ll -o validator.o
llvm-nm --extern-only validator.o
```

Pass the **same triple** to both commands. Clang can override the module
target and may print a normalized triple or add a platform version. See
[the object checks](crates/anvl-elaborate/tests/freestanding/targets.py) for all 13 accepted triples.
The host CLI never links or executes the IR. Ordinary `--native` builds and
the existing `--emit-object` command still use the development backend.

The initial subset accepts acyclic scalar code with direct calls, branches,
comparisons, constants and bitwise operations. It rejects effects, recursion,
loops, mutable storage, aggregates, `usize`, floating point and operations that
need a panic path. Use booleans and fixed-width 8, 16 or 32-bit integers.
The experimental C entry point takes and returns a `uint32_t` per value.
Use the low bits, two's complement for signed values and 0 or 1 for booleans.
For the [validator](examples/telemetry-validation/validator.anvl) the prototype is

```c
#include <stdint.h>
uint32_t anvl_entry(uint32_t reading, uint32_t low, uint32_t high,
                    uint32_t valid, uint32_t enabled);
```

### Reproduce the portability checks

Replace `target/debug/anvl` with the CLI you just built. The first command
requires a native C toolchain and runs an independent exhaustive C oracle.
Add `--timings` for six paired runs after warmup. Times include startup and
the same optimized oracle in both cases. The second uses Clang, llvm-nm and
llvm-readobj with all listed targets enabled. The final two use Linux,
ld.lld and QEMU user or system emulators respectively.

```sh
python3 -B crates/anvl-elaborate/tests/freestanding/host.py target/debug/anvl
python3 -B crates/anvl-elaborate/tests/freestanding/targets.py target/debug/anvl
python3 -B crates/anvl-elaborate/tests/freestanding/targets.py target/debug/anvl --linux-qemu
python3 -B crates/anvl-elaborate/tests/freestanding/boards.py target/debug/anvl
```

To keep the tested `-O2` objects, LLVM IR, static libraries and C header,
append `--libraries target/telemetry-libs` to the `targets.py` command.
Choose a new directory. This also builds a universal macOS library using
`llvm-ar` and `llvm-lipo` (override with `LLVM_AR` and `LLVM_LIPO`).
Use one library per application and link it with the target SDK.

| Target | What the checks exercise |
| --- | --- |
| Windows, macOS and Linux on x64 and Arm64 | Cross-objects on any test host. The [manual workflow](.github/workflows/freestanding.yml) checks one or all six matching hosts, including interpreter results and C-linked execution. |
| Linux Arm64 and RISC-V 64 | A static Linux test executable under QEMU. RISC-V also checks 32-bit results with the high bit set. |
| Cortex-M3 and RISC-V 32 | Firmware on QEMU MPS2 AN385 and virt. Startup, UART and reset belong to the test driver. No OS, allocator or writable globals. |
| iOS Arm64, Android Arm64, FreeBSD x64 and Linux musl x64 | Cross-objects only. Device integration and platform SDKs remain untested. |

The board harness limits the image to 16 KiB and reserves 1 KiB for the
stack. It checks the serial transcript, static frame sizes and a stack
canary. These budgets apply to this fixture. They do not establish interrupt
safety, deadlines, power consumption, production ABI stability or general
platform support. The [roadmap](PROGRESS.md#original-roadmap) separates this
evidence from host SDK, launcher and release qualification.

## Try the collections library

The [word frequency program](examples/word_frequency.anvl) counts exact
spellings and prints them in first-seen order. It splits on ASCII whitespace
and preserves case, punctuation and Unicode characters.

```sh
./target/release/anvl run examples/word_frequency.anvl --std -- 'tea 水 tea 🦀 水'
```

```text
tea 2
水 2
🦀 1
```

To read a file, replace `-- 'tea 水 tea 🦀 水'` with `--input file.txt`.
The CLI sends generic copy counts to stderr. The report goes to stdout.
`--std` includes three provisional ANVL source files in the application's
module for `check`, `run`, `serve`, `build --native` or `anvl-text`. The names share the
module's scope. Compiled executables already include the library.

- [Vec<T>](library/vec.anvl) uses an indexed tree. Start with
  `var v: Vec<usize> = vec_new();` and append with
  `vec_push(inout v, 42_usize);`. `vec_get`, `vec_set` and `vec_pop`
  return an `Option<T>`. Setting a valid index returns the old element. A miss
  leaves the vector as it was.
- [Map<K, V>](library/map.anvl) uses an AVL tree. Use the same total order
  for `map_put`, `map_get` and `map_remove`. Equal keys replace the value.
  `map_first` removes the smallest entry. Both collections take an explicit
  copy function for lookups so the original value stays in the collection.
- [StringBuilder](library/string_builder.anvl) merges chunks of text.
  Use `builder_new`, append borrowed or owned text, characters, booleans,
  `i64` or `usize` with calls such as `builder_append(inout out, "a")`, then call
  `builder_finish(take out)`. The provisional
  `text::from_char` operation allocates one to four UTF-8 bytes.

These implementations prioritize correct ownership. A lookup only reads the
collection. A change builds the path to its item again, which allocates. The [vector](library/tests/vec.anvl),
[map](library/tests/map.anvl) and [builder](library/tests/builder.anvl)
tests show the calls and edge cases.

After building the browser demo, compare these operations and the word
frequency program with JavaScript arrays, maps and string joins in Node.
Use the path to the compiler just built (add `.exe` on Windows).

```sh
node examples/basics/bench/collections.mjs target/wasm-package/examples/anvl-text
```

The [benchmark](examples/basics/bench/collections.mjs) checks every answer
and reports p50, p95 and p99 of the mean time per call over 101 alternating
batches after warmup. Wasm times include input transfer and result formatting.
Compilation and instantiation are excluded.

## Documentation and current work

Day-to-day work follows [AGENTS.md](AGENTS.md). The full process in
[CONTRIBUTING.md](CONTRIBUTING.md) applies in **assure mode**
(`pwsh -NoProfile -File scripts/check.ps1 -Assure`); the default check runs
formatting, Clippy, tests and both basics scoreboards.

See [Local foundation check](#local-foundation-check) for focused edits,
fresh commit and milestone checks, and optional local reuse. The source-elaboration experiment
runs its focused suite. The aggregate runs every workspace target with the CLI.

- **See overall progress:** [PROGRESS.md](PROGRESS.md), the generated compiler/task,
  feature, application and future-program dashboard. Owning records cascade into
  it during documentation refresh; assure checks reject a stale view.
- **Understand the design:** [DESIGN.md](DESIGN.md), starting with its document map.
- **Make a change or pressure-test an idea:** [CONTRIBUTING.md](CONTRIBUTING.md).
- **See feature coverage and remaining comparisons:** [feature inventory](research/language-feature-inventory-2026.md)
  and [feature/design audit](research/feature-design-evidence-audit-2026.md).
- **Follow current implementation:** [application delivery plan](experiments/log-cli-001/plan.md).
  The current goal is systematic repository assessment and in-scope repairs;
  application delivery and M3 remain incomplete. This is not a claim that a
  production native compiler is delivered.
- **Try it:** the Five-minute quickstart below. Public release remains gated by
  [RELEASE-001](tasks/RELEASE-001.json).

Current support and input-bound qualification live in the linked records.
The expandable notes below preserve milestone history; an old passing run is
not fresh qualification after its inputs change.

### Research and historical measurements

Start with the [language comparison](research/language-matrix/MATRIX.md).
For a new language or idea, keep one source note with the problem, an example,
the tradeoff and a primary reference. Use the [existing research workflow](research/language-matrix/README.md)
when promoting it to a comparison. A candidate can stay a note until it helps
an actual program. Generate the views from the source records with
`python -B tools/language_matrix.py --write`.

Raw compiler measurements, decoder snapshots and synthetic accounting fixtures
retired from this checkout remain in Git at `8cfac76`. The live tests, input
fixtures and campaign summaries stay here. To inspect a historical receipt
with its original files, run the following from the repository root and open
the resulting archive separately.

```sh
git archive --format=zip -o anvl-measurements-8cfac76.zip 8cfac76f996db842bb5a84300074e37d2bf7dc94 experiments/log-cli-001 experiments/process-016/m1f-accounting-20260930
```

## Five-minute quickstart

Install Rust through [rustup](https://rustup.rs/), clone this repository, and
run from its root; `rust-toolchain.toml` selects the pinned toolchain. The first
build may take longer than the walkthrough. Repository `.ps1` checks additionally
require PowerShell 7; the Cargo commands also work from Bash.

Building the `anvl` binary enables the `cli` feature and requires a C toolchain: Visual Studio C++ Build
Tools and a Windows SDK on MSVC targets, or a C compiler such as GCC/Clang on
Linux. Its pinned `mimalloc` 0.1.52 dependency compiles bundled mimalloc C sources
(through C++17 on MSVC). Only this binary selects the global allocator; library
crates leave allocator selection to their caller. The `cli` feature is off by
default: `cargo build --locked -p anvl-elaborate --lib` does not compile mimalloc
or its bundled C code. The single `ALLOCATOR` declaration
in `crates/anvl-elaborate/src/bin/anvl.rs` can be replaced when an ANVL allocator
is available (owner approval, 2026-10-18).

The CLI also enables the opt-in native adapters. Cargo checks the compiler,
linker and libraries against [`native-sdk.json`](crates/anvl-native/src/shared/native-sdk.json).
Windows uses Clang 23.1.3 with MSVC 14.44.35207 and UCRT 10.0.26100.0.
Ubuntu 24.04 uses `gcc-13-x86-64-linux-gnu` and `libgcc-13-dev` at
`13.3.0-6ubuntu2~24.04.2` with static glibc `2.39-0ubuntu8.14`. Both use the pinned
Rust toolchain's `rust-lld`. Missing files or SHA-256 mismatches at this
check produce a warning. The CLI still supports `check`, `impact` and
interpreted `run`, and native requests report the SDK failure. Once the checks pass,
building the native runtime requires the listed C headers. Library builds
without `native-dev` skip the runtime.

Hosted LLVM uses the same pinned Windows Clang. Ubuntu uses the pinned
GCC runtime build plus an optional Clang 18.1.3 driver, libclang-cpp and
libLLVM from Ubuntu 24.04. A missing or mismatched LLVM installation on
Ubuntu leaves Cranelift available. A packaged worker runs without Clang.

Even a package update within GCC 13 can change the driver or startup objects.
For a hash mismatch, use a [matching SDK environment](PROGRESS.md#reading-the-native-and-application-plans)
for both build and execution, with a separate Cargo target directory. Rebuild
after updating the pins. For the `--compare-native` checks below, look for
`native: matched` on stderr and `42` on stdout. The marker means both native
optimization levels agreed with the interpreters. With `native: unsupported`,
the CLI can still print the interpreter result and exit successfully. A
regular test run can skip SDK-dependent tests.

On Windows x64, use an MSVC developer shell to build the CLI. ANVL looks
for the pinned headers in Visual Studio 2022 Community, then Build Tools
(both with the system Windows Kits), then a per-user installation under
`%LOCALAPPDATA%\Programs\ANVL\BuildTools`. The last layout contains both
`VC\Tools\MSVC\14.44.35207` and `Windows Kits\10`. ANVL uses one layout
for headers and libraries. A mismatched library hash stops native execution.

```powershell
$env:CARGO_TARGET_DIR = Join-Path $PWD 'target\msvc'
cargo build --release --locked -p anvl-elaborate --features cli --bin anvl
& "$env:CARGO_TARGET_DIR\release\anvl.exe" run examples/quickstart.anvl --compare-native --compare-lowered
& "$env:CARGO_TARGET_DIR\release\anvl.exe" build examples/telemetry-validation/validator.anvl --native -o .\telemetry.exe
.\telemetry.exe 42 10 100 true true
```

Use a fresh output name. The built executable runs without the compiler or
SDK. Its digest detects accidental corruption and provides no publisher
authentication. To test Ubuntu in WSL2 from the same checkout, keep
the Linux build artifacts separate and compare both native modes with the interpreters.

```sh
export CARGO_TARGET_DIR="$HOME/.cache/anvl-ailang-target"
cargo build --release --locked -p anvl-elaborate --features cli --bin anvl
"$CARGO_TARGET_DIR/release/anvl" run examples/quickstart.anvl --compare-native
```

`anvl run FILE.anvl --native` compiles the supported subset to a fresh
COFF/ELF object, links a separate executable, and runs it with the full
observation/replay protocol. Unsupported representations produce an error.
`--native-opt none` disables dev optimization; `speed` is the default.
`--compare-native` compares both optimization levels with the interpreters;
`examples/basics/run.py --compare-native` also reports native coverage.
Plain `anvl run` uses the reference interpreter. Add `--compare-ssa` to
run checked SSA as well, without invoking a native backend.

### Build with the compiler written in ANVL

Add `--self-hosted` to a native run, and the [compiler written in ANVL](examples/bootstrap/README.md)
builds the program. Nothing changes without it.

```sh
anvl run examples/quickstart.anvl --native --self-hosted
```

The Rust compiler still goes first, so a wrong program or argument gets the usual message.
Then the other compiler checks the program for itself and turns it into steps. The Rust
verifier reads these steps, with the usual limits. Only what it accepts is run, by the same
backend and in the same sandbox. `--llvm`, `--native-opt`, `--std`, `--module` and `--input`
work with it.

A line on stderr says which compiler built the program. If the one written in ANVL cannot
build it yet, it says why, and the Rust compiler builds it. If the two disagree about a
program, nothing is run. The switch is only for `run --native` without a comparison, and not
for `build`. By default, `anvl` compiles the other compiler at startup.

On x86-64 Windows (MSVC) and Linux (GNU), you can move that work to a two-stage
build. This takes extra build time and makes the CLI larger. Use only a bundle
you just prepared in the same trusted checkout. Its digest detects stale inputs
and damage but does not authenticate the producer. From the repository
root in a POSIX shell:

```sh
(
  set -eu
  export CI=1
  unset ANVL_BUILD_FRONTEND ANVL_PREPARE_FRONTEND
  mkdir -p target
  bundle="$(mktemp -d "$PWD/target/frontend.XXXXXXXX")/frontend.bin"
  ANVL_PREPARE_FRONTEND=1 cargo run --release --locked -p anvl-elaborate --features cli --example prepare_frontend -- "$bundle"
  ANVL_BUILD_FRONTEND="$bundle" cargo build --release --locked -p anvl-elaborate --features cli --bin anvl
)
```

Each frontend flag applies to one command only. The resulting CLI ignores runtime bundle
paths. Each request still authenticates the SDK, checks the embedded image and
starts fresh sandboxed workers. A package mismatch stops the run without Rust
fallback. The CLI never reuses a program's answer.

With either build, a single main file of at most 512 bytes can share one worker
for checking and the first page of lowering. This requires the simple check
report, no generic copies, and at most four functions with at most 96 SSA values
and 64 instructions each. Other reports still use the bounded join when needed.

To check the known answers of all [examples](examples/basics/README.md) this way, use
`python examples/basics/run.py target/release/anvl --self-hosted`, with `--dir` for each folder.

### Direct development run

For an edit-to-answer loop without a delivered executable, use the direct
native development path with Cranelift verification enabled.

```sh
CI=1 "${CARGO_TARGET_DIR:-target}/release/anvl" run examples/quickstart.anvl --native --native-opt none
```

On Windows set `$env:CI = '1'` in PowerShell and use the matching `.exe`.
The CLI compiles and runs through the existing supervised parent and prints `42`.
Use the same `CI=1` for a matching development build and launch.
See the [paired edit comparison](examples/basics/bench/README.md#paired-edit-benchmark)
for measured command-to-answer costs. Default invocation and ordinary checks remain unchanged.

**Experimental Linux Arm64 objects.** Build the CLI with `native-arm64`
to cross-compile without an Arm64 machine. The output is a relocatable
Armv8-A ELF object for ANVL's private worker ABI. Linking requires an
AArch64 runtime and Linux toolchain. The host linker and `run --native`
continue to accept only their own x86-64 target.

```sh
cargo build --locked -p anvl-elaborate --features native-arm64 --bin anvl
target/debug/anvl build examples/quickstart.anvl --native \
  --emit-object aarch64-unknown-linux-gnu -o quickstart.o
```

On Linux or WSL, test both native optimization levels with an AArch64 Linux
cross compiler, static libc and QEMU. The first command checks two programs
over every pair of unsigned bytes using a C test driver. The second boots a
Linux kernel with initramfs and seccomp support to run the actual sandboxed
workers. Set `ARM64_KERNEL` to a bootable Arm64 Linux kernel image.

```sh
cargo test --locked -p anvl-elaborate --features native-arm64 --test arm64 -- --include-ignored
python3 crates/anvl-elaborate/tests/arm64/guest.py target/debug/anvl "$ARM64_KERNEL"
python3 crates/anvl-elaborate/tests/arm64/guest.py target/debug/anvl "$ARM64_KERNEL" --llvm
```

The tests default to `aarch64-linux-gnu-gcc`, `qemu-aarch64` and
`qemu-system-aarch64`. Override executable paths with `AARCH64_CC`,
`QEMU_AARCH64` and `QEMU_SYSTEM_AARCH64`. If you set `CARGO_TARGET_DIR`,
substitute its `debug/anvl` path in these examples. The last command also
needs Clang with an AArch64 backend. It tests the same worker protocol and
adds four cases for a program combining aggregates, floating-point arithmetic,
128-bit returns and allocation.

For cross-target testing, `--emit-hosted-llvm` writes IR that depends on
ANVL's private runtime. The Linux Arm64 target requires `native-arm64`.
Both Mac targets work with the `cli` feature alone. The following checks
use Clang to inspect the generated Mach-O objects without an Apple SDK.

```sh
anvl build crates/anvl-elaborate/tests/hosted_llvm/mixed.anvl --native \
  --emit-hosted-llvm aarch64-apple-darwin -o mixed.ll
python3 crates/anvl-elaborate/tests/hosted_llvm/darwin.py target/debug/anvl --target aarch64-apple-darwin --objects-only
python3 crates/anvl-elaborate/tests/hosted_llvm/darwin.py target/debug/anvl --target x86_64-apple-darwin --objects-only
```

On a matching Mac, omit `--objects-only` to link and execute a fixed trusted
fixture with a [test driver](crates/anvl-elaborate/tests/hosted_llvm/driver.c).
This check provides no sandbox for arbitrary programs. Native CLI execution
and standalone packaging on macOS remain open.

Native primitive, helper and ABI conformance uses separate AOT test processes
and the same pinned SDK. Run the regular suite with
`cargo test --release --locked -p anvl-native --features native-dev --lib conformance`.
After a change to how compiled code stores arrays, also run
`python tools/random_arrays.py --anvl target/release/anvl --count 2000`. It compares
random programs with the interpreter. For the code that the
[compiler in ANVL](examples/bootstrap/README.md#turn-the-steps-into-code) writes, that is
`python tools/random_parts.py --bootstrap target/release/examples/bootstrap --count 2000`.

`python tools/break_checks.py` puts known mistakes into a copy of the source, one at a
time, and requires a test to notice each one. They cover plain numbers, loops, ownership,
`text::slice`, array storage and the code that the compiler in ANVL writes. Run it after
changing one of these checks or its tests.
A word picks a group, as in `python tools/break_checks.py slice:`.

The long `exhaustive_word_operand_pairs` and isolated `e7_v0_abi_gate` tests
also require `-- --ignored --nocapture`, with one test selected at a time.
The word test covers every pair of 16-bit operands in bounded child batches.
The E7 control fixes x86-64-v2 and compares four code placements and five
processes per kernel; keep the laptop otherwise idle for this measurement.
`ordinary_recording_spike` is an unapproved, allocation-only test fixture;
the CLI continues to use full recording and replay.

From the repository root:

```powershell
cargo run --locked --quiet -p anvl-elaborate --features cli --bin anvl -- check examples/quickstart.anvl --admission-budget 100000,10000,128
cargo run --locked --quiet -p anvl-elaborate --features cli --bin anvl -- run examples/quickstart.anvl --admission-budget 100000,10000,128
```

The optional `--admission-budget` takes `nodes,instantiations,depth`, all positive.
The [CLI](crates/anvl-elaborate/src/bin/anvl.rs) defaults to `100000000,10000000,256`.
The examples above exercise smaller explicit allowances. In plain `anvl run`,
program admission, input validation and post-execution output validation
share one budget. Admission failure prevents execution. Output validation
can fail after execution, in which case the CLI withholds the result and
does not retry. See the [basics guide](examples/basics/README.md#feature-probes)
for separate compilation and execution limits.

The first command prints `checked: main`; the second prints `42`. `check`
accepts source bytes, lexes and parses them, resolves the module, checks types,
ownership and effects, materializes the typed semantic graph, performs checked
source elaboration, lowers to Core SSA, and verifies the result. It covers every
function that isn't generic, including those `main` does not reach. Plain `run`
executes the reference interpreter and validates its output. To cross-check
the result, use `anvl run examples/quickstart.anvl --compare-ssa`. It writes
`ssa: matched` to stderr after complete agreement, including an agreed panic.
Limits or disagreement withhold the result. Interpreted `--compare-lowered`
and `--compare-native` runs also check both interpreters.

This example exercises a deliberately small slice: one `module main` file, a
zero-argument `fn main`, immutable locals and `u8`/`bool` computation. Its bounded
profile, abstract target, allocation policy, authority configuration and dependency
lock are recorded in `examples/quickstart.executable-manifest.json`.

That example is **not the limit of current source support**. See the
[feature inventory](research/language-feature-inventory-2026.md) for the wider,
path-specific subset, and the [telemetry example](examples/telemetry-validation/README.md)
for typed CLI arguments. The compiler remains experimental: a construct supported
by the reference/SSA path is not automatically supported by the Wasm backend.

Follow the [testing walkthrough](examples/testing/README.md) to build the CLI,
then try this unit test. Expect one passing file. The walkthrough also shows
how to replay a failing input and check a bank model.

```sh
./target/release/anvl test examples/testing --filter pages
```

### Reuse checks, tests and development builds during edits

Start either fixed-path session with the CLI you just built (`.exe` on Windows).

```sh
./target/release/anvl check examples/quickstart.anvl --session
./target/release/anvl test examples/testing --session --verify-reuse
```

Send `run` and a newline on stdin for each check or test. Save edits between
requests. Send `fresh` to discard resident state and run again. Each request
returns one JSON line on stdout. Closing stdin exits unsuccessfully if no
requests ran or any response failed or was incomplete, even after repair.

The check session can reuse body checks and SSA verification across edits,
and a successful unchanged-source decision. Ordinary tests reuse only complete
passing no-I/O results keyed by file path and exact source bytes. Add
`--verify-reuse` after `--session` to recompute and compare every cache hit.
Check responses give separate body and SSA counts. Test executions include
compared hits. Incomplete requests clear resident state. Sessions use the default
single-file source profile with no imports or external test inputs. Test paths
can be ordinary `main() -> bool` files or directories of `*_test.anvl` files.
Reuse lasts only for the process. Keep ordinary one-shot verification gates fresh.

With the existing development SDK and supported host, start a build session
using a fixed source path and an absent output path owned by the caller.
Use `.exe` for the CLI and output names on Windows.

```sh
./target/release/anvl build examples/quickstart.anvl --native --native-opt none -o target/quickstart-dev --session --verify-reuse
```

The build session uses the same `run`, `fresh`, EOF and JSON-line protocol.
Responses have `mode="build"`, status `pass` or `incomplete`, the check counters
and error field, and `unchanged=false`. On reaching native emission,
`frontend_reused` reports an exact-byte match with the previous successful
build. A normal hit retains the verified SSA, source locations and generic
copy counts and skips the whole front end. On that hit, `checked`, `reused`,
`compared`, `ssa_verified`, `ssa_reused` and `ssa_compared` are all zero.
With `--verify-reuse` the flag still reports the match. The compiler
recomputes and compares per-function work, independently re-admits the
retained program and compares source metadata, admission counts, entry and
the complete native lowered program.

Edited sources continue through resident body and SSA checks. Eligible
compiled user functions can be reused from the previous successful generation.
A codegen hit must match its function slot and lowered body,
target, layout, ISA settings, site/literal numbering and debug information.
If the ordered signature or entry table changes, only matching independent
scalar leaves can hit. ABI bridges are rebuilt.

The session retains the exact source, verified program, metadata and compiled
bodies in memory. `codegen_compiled` counts user-body misses, `codegen_reused` counts hits,
and `codegen_compared` counts hits independently recompiled under `--verify-reuse`.
New bodies use the existing verifier. Verification compares compiled bodies
and reassembled object bytes. `fresh` or an incomplete request drops resident state.
Each successful request freshly admits and lowers the program, reassembles the
object, verifies the SDK, links and packages it through the existing checks.
When nothing changed since the previous successful build, only the linker is skipped:
the session packages the worker it still has in memory and answers `link_reused=true`.
`fresh` and `--verify-reuse` always link.
The existing isolated package parent, limits and safety checks remain in force.

The packager uses exclusive creation (`create_new`). The session never overwrites,
moves, deletes or executes an existing output. After a passing response the
caller must verify that the output is newly built and move it to a fresh path
it owns before sending another request. Refuse stale or failed artifacts.
If a write fails and leaves a partial file, start a session with an absent output
path. Use the exact development flag sequence above with optional `--verify-reuse`.
Ordinary one-shot options, direct native runs, release modes and platform
support are unchanged.

For an answer after each edit, start a development run session on the same
supported host with the development SDK. Put optional fixed arguments after
`--`. Everything after it is a program argument, including flag-like text.

```sh
./target/release/anvl run examples/basics/main_args/01_u8_bounds.anvl --native --native-opt none --session -- 50 8
```

Send `run` and a newline. This example returns `"output":"42"` in a JSON line
with `mode="run"` and the build counters above. Each request rereads the file,
admits the program and arguments again, verifies lowering and checks the SDK.
Every execution uses a fresh isolated worker. The session skips packaging
and never reuses an answer. A failure returns `status="incomplete"` with
`output=null` and clears reuse state. Use `fresh` to rebuild and run from
scratch, or add `--verify-reuse` immediately after `--session` to recompute
and compare hits and relink on every request.

For an optimized LLVM run session on x86-64 Windows or Linux, use the pinned
development SDK and this exact flag order. Include `--` even with no arguments.

```sh
./target/release/anvl run examples/basics/main_args/01_u8_bounds.anvl --native --llvm --native-opt speed --session -- 50 8
```

Only an exact source match with the last successful request can reuse the
whole LLVM object in memory. The compiler and SDK checks still run, and
each request that reaches execution starts a fresh isolated worker.
Successful responses report `llvm_object_reused` and `llvm_object_compared`.
The three `codegen_*` function counts stay zero. With `--verify-reuse` an
exact hit still reports `frontend_reused=true`. The session recompiles and
compares the object on every object hit. It always relinks, but compares
worker bytes only when all link inputs match. A changed worker count, for
example, requires a fresh link without comparing the old image. Any mismatch
in a comparison fails the request.
A verified hit reports `llvm_object_compared=true`, `llvm_object_reused=false`
and `link_reused=false`. `fresh` and incomplete requests clear retained state.

<details>
<summary>Recorded delivery and recovery checkpoints</summary>

The [DELIVERY-001 through DELIVERY-005 checkpoint](experiments/design-coverage-001/delivery-plan.md)
is complete at its bounded scope: a useful source component, secure change path,
tested recovery and measured costs. [Final evidence and explicit deferrals](experiments/delivery-closure-001/closure-audit.md)
distinguish this result from language completeness, productivity or release readiness.
M3-001 remains in progress; follow the existing native sequence. Private Linux
evidence does not qualify the actual log application's ABI/host path or native
Windows execution.

The [log-analysis delivery plan](experiments/log-cli-001/plan.md) prioritizes
a substantial source-written application before broader native work.
[Decision 0046](spec/decisions/0046-bounded-streaming-host-and-anvl-bootstrap.md)
approves its experimental streaming-host contract, not completed implementation.
It also records the long-term ANVL-owned compiler/runtime/library/adapter target:
Rust is a replaceable bootstrap, with verified incremental migration and explicit
OS/ABI/assembly boundaries.

The private [log launcher](experiments/log-cli-001/live-cli/anvl_log.py) requires
the release worker (`cargo build --release --locked -p anvl-host --example anvl-log-worker`)
and its Windows Job or Ubuntu systemd supervisor. Never run the worker directly.
From `experiments/log-cli-001/live-cli`, use `python -B anvl_log.py -- INPUT`
for the bounded regression or `python -B -c "import anvl_log; raise SystemExit(anvl_log.main(development=True))" -- INPUT`
to diagnose a larger workload. Use `-` for stdin. Both profiles use the
reference interpreter's element accounting and never retry with more resources.

From the same directory, run `python -B anvl_csv.py -- INPUT` (use `-` for stdin).
CSV uses the same supervised worker and only the bounded profile.
[Try both private applications](experiments/log-cli-001/plan.md#try-the-private-applications).

| Cumulative logical work | Bounded (default) | Development (`anvl run` defaults) |
| --- | ---: | ---: |
| Transitions | 16,000,000 | 1,000,000,000 |
| Value elements | 768,000,000 | 1,000,000,000 |
| Value bytes | 1,073,741,824 | 2,000,000,000 |

Both profiles keep the worker's separate limits of 1 GiB of memory, one
task, 60 seconds and 8 MiB of combined stdout and stderr. Log options
control accepted input. Valid input can still exhaust a limit (exit 125).
LOG-005 qualification requires a separate bounded run.

The [telemetry validator](examples/telemetry-validation/README.md) is a working
ANVL-source component with typed CLI inputs and focused Windows/Ubuntu evidence
from the reference/SSA paths and two Wasm engines. [DELIVERY-002 results](experiments/delivery-vertical-001/results.json)
disclose its scope, the fixed verifier defect, wrong-code controls and passing
aggregate closure. [Delivery consolidation](experiments/delivery-closure-001/results.json)
adds the exact committed edit, current recovery qualification and measured costs.

[Workflow closure](experiments/agent-workflow-closure-001/README.md) now separates
the old study's undisclosed answer-format requirement, genuine semantic mistakes,
tool nonuse and proposal failures. Its separate typed-review grader is tested;
the bounded in-memory application workflow now has committed-source execution and
review evidence. A [two-participant pilot](experiments/agent-workflow-closure-001/pilot-results.json)
produced six correct typed reviews and two checked, unapproved preparations;
C2 also completed proposal/validation. DELIVERY-003 is complete at that bounded
scope, without a productivity claim. Recovery and integration are now separately
closed at the bounded scope in DELIVERY-004/005.

Recovery testing fixed malformed-notification quarantine and consumed-approval
preflight. Owner-approved Decision 0045 adds bounded session history in protocol
0.4.2; 35 service tests pass on Windows/Ubuntu. [Current recovery evidence](experiments/recovery-closure-001/README.md)
records final acceptance consolidation and links integration/cost evidence.
Approval authority and source-language semantics have not expanded.

</details>

## Status

Current delivery is the experimental developer-alpha work in the
[application plan](experiments/log-cli-001/plan.md): LOG-003 is in progress;
LOG-004 has scoped private Linux ANVL file/stdin worker evidence. Its baseline
16-record limit failure is diagnosed; a temporary higher-work variant completes
128 records slowly, not a stable-profile qualification. Windows/user-facing CLI
qualification remains open.
LOG-005 remains planned.
A1's September 12 checkpoint is preserved, but its
changed-input receipts need requalification. ANVL recursive JSON validation and
its line/string/key/number helpers have scoped two-host evidence. Required-field
record validation, owned decoded service keys, ordering and post-validation
filtering now pass focused two-host tests. ANVL grouping/count/sum/max also has a
[two-host baseline](experiments/log-cli-001/decoder-evidence/group-successor.json),
but linear full-table reference execution needs a larger diagnostic allowance.
A [compact-index comparison](experiments/log-cli-001/decoder-evidence/group-cost-successor.json)
supports provisional indexed grouping, now promoted with scoped two-host replay.
Small-table regressions and insertion allocation costs remain explicit.
[Service quoting and its compiler fix](experiments/log-cli-001/decoder-evidence/render-quote-successor.json)
now pass scoped two-host correctness checks, alongside decimal output.
[Row/report pieces](experiments/log-cli-001/decoder-evidence/render-row-successor.json)
have a preserved 28-test-per-host checkpoint. The subsequent
[report cursor](experiments/log-cli-001/decoder-evidence/report-cursor-successor.json)
now passes scoped two-host checks for sorted chunks, sticky failures and ANVL-loop
assembly, including failure after a valid first row. Its 25-test-per-host campaign
includes renderer/compiler regressions and an explicit capacity probe.
[Line composition](experiments/log-cli-001/decoder-evidence/process-line-successor.json)
now passes26 checks per host: stage-tagged parsing/filtering/grouping and a bounded
ANVL first-error/no-summary sequence, with exact JSON/human reports. Composition-only
diagnostic allowances are not product qualification. Live I/O, actual startup and
whole-application resources remain open. The [startup proposal](experiments/log-cli-001/startup-proposal.md)
has owner approval for compact Copy-array initialization syntax; the governed
amendment and startup implementation are recorded in the later checkpoints below.
[Raw byte transport](experiments/log-cli-001/stream-transport-results.json) now has
eight tests plus ten existing host regressions passing per host and two deliberate
faults detected on Windows. That transport checkpoint alone does not qualify
live dispatch or containment and does not make the full log CLI runnable.
[Versioned binding assets](experiments/log-cli-001/binding-assets-results.json)
now pass six source-type/admission tests per host, plus static catalog controls.
That dated checkpoint validates assets, not executable functions or live I/O.
The owner [approved compiler-layer scope and startup syntax](experiments/log-cli-001/owner-approval-startup-and-bindings.json).
[Trusted resolver/checker integration](experiments/log-cli-001/decoder-evidence/trusted-compiler-successor.json)
has a dated 160-test-per-host checkpoint, including exact declarations, aliases,
Read access and `io` effects. Two deliberate checker faults are detected per host;
restored checks pass. The [semantic successor](experiments/log-cli-001/decoder-evidence/trusted-semantic-successor.json)
adds authenticated bodyless declarations and complete source/profile guards:
97 affected tests pass per host and six deliberate faults are caught per host.
The [executable successor](experiments/log-cli-001/decoder-evidence/trusted-execution-successor.json)
adds opt-in trusted source calls and source-owned flush replay: 119 affected tests
pass per host (one existing measurement ignored), with three deliberate faults
caught per host. Both engines return literal Done/Failed values; malformed
discarded responses fail before replay. All three operations compile/admit, but
only parameterless flush replay was qualified at that checkpoint. Subsequent
startup/live-boundary work is tracked separately; whole-CLI qualification remains open.
The [compact-array frontend checkpoint](experiments/log-cli-001/decoder-evidence/array-repeat-frontend-successor.json)
records source semantics0.3.4 under [Decision0049](spec/decisions/0049-copy-array-repetition.md):
169 tests pass per host and three deliberate faults are caught per host. Copy-only
repetition parses, type-checks and evaluates in constants with expanded budgets.
The [execution successor](experiments/log-cli-001/decoder-evidence/array-repeat-execution-successor.json)
adds compact reference/SSA construction and bounded admission under internal
schema0.3:179 affected tests pass per host, with3 deliberate faults caught per host.
Isolated256/4096/65536 buffers execute; every exposed Wasm route still rejects.
The [source-owned startup checkpoint](experiments/log-cli-001/decoder-evidence/startup-successor.json)
constructs all six workspace buffers, including4096 groups, in ANVL with no host
arguments.16 focused tests pass per host;3 deliberate faults are caught per host.
Default-limit rejection remains intact. Separate bounded measurements expose
reference/SSA startup-memory costs for the next application-profile work.
Prior results remain dated. This is not a complete live CLI or whole-profile
qualification; one early Windows test-binary archive exception is recorded.
No language-support label or host grant is promoted by this scoped result.
[ANVL framing](experiments/log-cli-001/decoder-evidence/framing-successor.json)
passes27 focused checks per host, including affected processing/report regressions.
It handles LF/CRLF, delayed CR, EOF and byte limits using supplied buffers; it is
not yet the live driver. Measured composition-only compiler allowances resolve a
retained4096-record test failure without changing shared/product defaults.
A measured private SSA call-storage
optimization now has [scoped two-host evidence](experiments/log-cli-001/decoder-evidence/call-storage-successor.json);
it preserves existing resource accounting and is not full-application qualification.
Approved type-checking/semantic/elaboration/SSA configuration preserves defaults;
the compiler blockers are cleared under explicit diagnostic allowances. The cursor
wrapper needs 134,811 type-response bytes; test-only 262,144 replaces 131,072 after
exact/one-below checks, without changing product defaults or resource accounting.
Production-limit tuning remains deferred to LOG-005. The application
plan tracks focused operator/M1F successor replays and the still-pending P03 and
broad current-tree qualification; these are not a new full-gate pass.
No supported public release or production native backend is available.

The foundation and authority inventory below describe the established baseline,
not a fresh full-gate pass on the current working tree.

M0 (spec authority) is complete: M0-000 through M0-006 pass the repository's
executable exit gate. The repository contains a generated v0.4.1
authority-bootstrap bundle, dependency-free Rust bindings and command runner,
and a separately executable independent-semantics skeleton. The original
[bootstrap decision](spec/decisions/0001-authority-bootstrap.md) preserved Core-0
v0.3.1 while replacing the unavailable v0.4 implementation-kit hashes. The current
graph records Core-0 v0.3.4 and incorporates later accepted amendments; bootstrap
completion is not a claim that source semantics have never changed.

| Authority item | v0.4.1 value |
| --- | --- |
| Specification graph | `sha256:4a090167eede9c5509c43967b3bbbaec1517517bd5ff0b7d88fe377515ac30f4` |
| Rule set | `sha256:ed2747af6fe5e6040901cab1f2e5182107817076884073415e11392cb4a8e896` |
| Semantic configuration | `sha256:2358ca482aa4c357b2f4b85040d219d655725ab927e22752e077f769afc7102e` |

Authority root: `spec/spec-graph.json`. The generated
`spec/rule-coverage.json` report records 318/318 rules with registered,
implementation-neutral obligations. Stage-0 coverage is tracked separately in
`conformance/implementations/stage0.json`. Stage-0 currently claims 165/318
obligations. The conformance runners cover 114 indexed cases. One of these,
[runtime.source-rules](conformance/cases/runtime/source-rules.json), maps 20
rules to 28 named Rust tests. The workspace tests run them with
`anvl-elaborate/cli`; checking the manifest alone does not run them.

Decision 0048 migrates shifts to checked integer counts and fixed-width bits.
[The implementation checkpoint](experiments/process-018/shift-implementation.md)
records tested source/type/runtime paths and unsupported backends. The
Stage-0 inventory includes the compact array repetition suite from Decision 0049.
Each claim covers the cases listed for that rule. Historical campaigns retain
their original inputs and scope.

<details>
<summary>Recorded M2/M3 architecture and backend campaigns</summary>

M2-GATE is complete; Decision 0040 is accepted; independent review gates public release through RELEASE-001.
Historical transition: M2-006 is complete; next is M3-GATE. M2 is complete at its bounded engineering evidence level; independent review gates public release through RELEASE-001.
M3-GATE is complete; next is M3-001. Decision 0044 is accepted. [UPGRADE-001](tasks/UPGRADE-001.json) has requalified
the September 4 locked dependencies: both local test/corpus paths, 48 local and 24
ARM64 containment cases, two native builders, all four frozen-program crossings,
a fresh advisory scan and independently checked artifact digests passed.
[September 4 qualification evidence](experiments/dependency-upgrade-001/README.md) is
separate from historical M2 results; Actions is disabled again. M3-GATE qualifies
the native-backend architecture, not the full production backend.
[M3-GATE](experiments/native-backend-001/README.md) is complete. Its preparation and experiment evidence follows:
the comparison protocol, code-seam audit, primary-source contract review and
first exhaustive source fixtures are in place. The experiment-only checked-SSA
bridge passes 60 source/SSA/independent-model boundary cases and 32 response
mutation controls on both Windows and WSL; the complete observation digest is
identical. Three experimental native routes (MLIR/LLVM, direct LLVM and GCC C)
now pass 360 complete boundary observations and detect all 72 compiled fault
controls in contained x86-64 Linux execution. The full u8-pair campaign also
passed: 655360 source/target inputs and 3932160 complete native evaluations.
The separate P03 calls/inout exporter now agrees with source/SSA/independent
execution on 1058 cases per host, with 54 response/projection controls. Its
native calls/inout campaign now passes 6348 complete observations across 156
binaries and detects all 84 compiled semantic faults, including panic copyback
and 128 ordered inout parameters.
Host graph/SSA/independent export is now qualified on 2052 observations per host,
with matching Windows/Ubuntu digests and 42 transport controls. The native host
campaign now passes 12300 complete observations across 72 binaries, externally
rejects all twelve 129th-request attempts, and detects all 72 compiled host
faults. Events come from the separate request/response supervisor. The layout
graph exporter now agrees with the independent model on 306 cases per host at
both source widths; closed admission rejects 78 malformed variants per host.
The native layout campaign now passes 108 binaries / 1836 complete observations
and 108 compiler-query frames (84 aggregate records); all 108 compiled faults
are detected. These are graph fixtures on x86-64 Linux, not new source syntax,
a production ABI or exhaustive usize-domain coverage.
Production native contracts remain next in M3-001; owner architecture approval is recorded. This is not a production native backend or a new target-support tier.
The P04-P08 [experiment batch](experiments/native-backend-001/batch-results.json)
now passes after fail-first wrapper/debug/replay repairs, with focused checks
on Windows/Ubuntu and a passing full repository gate. Historical failures and
all cost samples are retained. Decision 0044 approves the unchanged proposal: the
[closeout checklist](experiments/native-backend-001/closeout/plan.md), admitted
evidence, eight-candidate comparison and [architecture proposal](experiments/native-backend-001/proposal.md)
now specify a reversible direct-LLVM first implementation. Windows/Ubuntu
focused checks, strict artifact audits and the full acceptance-promotion repository gate pass.
Current-producer requalification preserves the frozen campaign identities. MLIR is retained
as a future alternative, C/GCC as a differential control, and M2 Wasm unchanged.
No full numerical or runtime-speed winner is claimed; uncertainty intervals
overlap. No production native backend or target tier is promoted.
Decision 0043's private, manual-only GitHub Actions campaign passed at immutable
revision `a0d00e4344f3b20b43225d825edbc359e13bee2f`: two native x86-64/ARM64
builders, all four builder/runtime crossings, complete source/independent/SSA/
Wasmtime/Wasmi agreement, Component execution, and all 24 ARM64 Linux
containment cases. A separate Ubuntu verifier downloaded the seven input
artifacts and validated the complete bundle before publishing the eighth,
verified artifact. The repository records the exact run and all eight GitHub
artifact digests; Actions was disabled again after evidence capture. This is
bounded WebAssembly host/ISA portability evidence, not a native ARM target,
bare-metal performance, production-security, certification, or public-release
claim.
Decision 0042 is accepted. The bounded restricted host admits only the exact
approved Core-Wasm profile and test trace capability, validates module-bound
time/scope/lineage grants before process creation and before every effect, and
runs each invocation in a fresh contained worker. Wasmtime 48.0.1 and eager
Wasmi 1.1.0 agree across a 1,028-case compiler corpus. A 48-case live campaign
passes on both a zero-capability Windows AppContainer with creation-time Job
controls and Ubuntu bubblewrap with systemd/cgroup-v2 controls, including all
11 result classes, revocation/cancellation effect prefixes, malformed protocol,
resource exhaustion, worker crashes and missing-containment fail-closed checks.
The exact maximum profile stayed below 210 ms and 15.3 MiB in the recorded run,
well inside its 1 s/256 MiB ceilings. Static builds, a 130-package external SPDX
closure, and a pinned 1,239-advisory RustSec audit with zero findings are bound
to replayable evidence. This is bounded local evidence, not production
certification, broad WASI, source host syntax, or public-release authorization.
Decision 0041 is accepted; M2-004's [bounded Component contract](spec/decisions/0041-bounded-typed-component-projection.md)
is implemented. Its [separate metadata contract](experiments/component-projection-001/README.md)
passes 107 test-first cases on Windows and Ubuntu/WSL, reusing strict decoding
and binding checks without changing the restricted schemas. Six earlier wire
probes remain preparation. Checked-source mutable roots and scalar inout now
lower through the shared semantic Core emitter: 1,036 source/input/target cases
agree across primary, SSA and independent Python models; 518 wasm32 cases also
pass V8 execution with full panic and ordered copyback checks. Another 1,028
actual semantic-graph/SSA host cases agree across the models; no source host-call
syntax is implied. Both Windows and native Ubuntu execute the source/host Core
corpora in pinned Wasmtime: 2,062 complete observations per platform, with exact
grants, bounded ordered traces and runtime-failure controls. Effect-omission
mutations are caught even when values and panic/inout results stay correct.
Actual typed Components pass the same 2,062 complete observations per
platform, plus mixed 16/17/128-parameter boundary checks. Complete self-contained
WIT matches independently decoded interfaces; typed wrong-code and malformed-ABI
controls are detected. Independent admission walks every nested Core module,
recomputes the complete approved structural/resource envelope and rejects forbidden
types, instructions, starts, memories, tables, handles and async forms. The real
create-only CLI emits deterministic 17-role Component artifacts and keeps metadata,
WIT equivalence, structural admission, host grants and execution authorization
separate. Rebound wrong Core/WIT bytes and forged resource counts are detected.
Validation now bounds control/operand stacks and rejects non-Core-1 type forms
before payload decoding. All 296 additional programs agreed with the independent
Python model, both interpreters, and Wasmtime/V8; 5,819 hostile inputs and 32
valid-but-wrong code controls were checked. [Validation evidence and limits](experiments/wasm-validation-001/README.md)
include exact pins, deterministic reductions, sampled resource measurements,
and freshness gates. M2-005 supplies only its separately authorized restricted
Core execution path; no general execution authority or full-language
conformance is implied.
The first experimental compiler now lowers verified SSA to independently validated
Core Wasm: one no-argument function, `u8`/`bool`, branches, and checked arithmetic.
All 102 source cases matched both interpreters under Windows and native Ubuntu/WSL
Wasmtime; V8 also passed 327,680 exhaustive arithmetic comparisons. The example
emits 288 deterministic bytes. These are bounded correctness results, not a
general-language, performance, sandboxing, or public-release claim. M1F, pre-M2
M1 closure and M2-001 remain complete; RELEASE-001 is unchanged.

The [M2 contract notes](experiments/portable-contract-001/README.md) describe
strict metadata validation, exact content bindings, required resource limits,
and the boundary between metadata integrity and execution permission. The
checker never authorizes execution. The shared checked pipeline now supports
explicit target width: the quickstart remains 64-bit and Wasm compilation uses
32-bit throughout. [Emitter research, evidence and reproduction](experiments/wasm-emitter-001/README.md)
describe the private observation encoding, actual input bindings, tested limits,
and automatic evidence-freshness checks. Calls, memory, imports and a stable ABI
are not part of the first emitter slice.

</details>

## Local foundation check

From the repository root in PowerShell 7, choose the level for the job.

```powershell
./scripts/check.ps1 -Level Edit -Plan
./scripts/check.ps1 -Level Edit -ChangedPath crates/anvl-runner
./scripts/check.ps1 -Level Edit -ChangedPath examples/testing/pages_test.anvl
./scripts/check.ps1 -Level Edit -Test log003_kernel -Case processing::empty_and_filtered_w64
./scripts/check.ps1 -Level Edit -Test csv_application
./scripts/check.ps1 -Level Edit -Package anvl-syntax
./scripts/check.ps1 -Level Commit
./scripts/check.ps1 -Level Milestone
```

**Edit** uses staged, unstaged and nonignored untracked paths to select local
tests. It tests the files on disk. Preview with `-Plan` to see the Cargo commands
without running them. Pass a repository-relative file to `-ChangedPath` even if
it's clean, or a directory to restrict discovery to changes beneath it.

Rust sources and build scripts select all targets in their package and its
transitive Cargo path dependents. Integration tests select their own target,
shared helpers select the package and the three ANVL fixtures in
`examples/testing` select `testing_cli`. Edit cannot infer arbitrary file
includes. Empty or unsupported changes such as a workspace configuration edit
stop the plan. Narrow the paths, select an integration target with `-Test` or
library tests with `-Package`, or run Commit for wider coverage. Only manual
selectors accept `-Case` for an exact name. Missing or ignored-only runs fail.

Focused Edit runs of `csv_application` and `log_application` replay ordinary
cases on W64 with the reference interpreter only. Add `-BothEngines` for
reference and SSA on W64. Use `-BothWidths` for both engines on W32 and W64
whenever changing `usize`, layout, indexing, conversions, targets or Wasm.
Unfiltered `log003_kernel` defers paired `_w32` tests unless you use
`-BothWidths`. An explicit kernel `-Case` still runs exactly as named.
Raw Cargo, broader selections, Commit, CI and Milestone retain normal coverage.

**Commit** is the default with no arguments. Commit and Milestone first run
a fresh RustSec audit of this workspace's `Cargo.lock`, including with
`-ReuseSlowTests`. Install the checker once and reproduce the audit alone with:

```powershell
cargo install cargo-audit --version 0.22.2 --locked
pwsh -NoProfile -File tools/supply-chain-check.ps1 -AuditOnly
```

Use PowerShell 7 and an environment without project or Cargo-home `audit.toml`
overrides. A missing checker, failed refresh, stale or incomplete result, or
vulnerability blocks the run. Edit and Plan skip the audit. The separate
Milestone metadata/SBOM check cannot substitute for it. See [security review
and release checks](SECURITY.md#security-in-the-existing-checks).

Commit verifies progress, formatting
and Clippy, runs the workspace tests, builds the release CLI and prints both
basics scoreboards with `--compare-ssa`. A settled miss, timeout or missing
agreement for a settled value or panic fails the check. Provisional
results are separate. **Milestone** (also `-Assure`) includes those checks
and the full assurance gates. Run it directly without a separate Commit run.

For local repeats only, `./scripts/check.ps1 -ReuseSlowTests` can reuse up to
six deterministic suites. It names each skip and checks the executable SHA-256,
checkout marker and remaining Cargo targets. Failed tests invalidate old passes.
A local Milestone or opt-in run records eligible passes. CI and Milestone
always run fresh tests. Omit the switch for required fresh checks.

To measure allocations, select one ignored case in an instrumented release build.

```sh
cargo test --release --locked -p anvl-elaborate --features log003-costs --test log003_kernel group_indexed::costs::w64_32_short_hit -- --ignored --exact --nocapture
```

`scripts/check.ps1 -Assure` verifies byte-for-byte specification and Rust-binding
regeneration, fail-closed authority schemas, deterministic runner and
independent-model behavior, per-implementation conformance claims, derived
status freshness, formatting, tests, Clippy, and the task/evidence chain.

Regenerate or directly verify the authority bundle with:

```powershell
./tools/specgen.ps1
./tools/specgen.ps1 -Verify
./tools/bindgen.ps1
./tools/bindgen.ps1 -Verify
```

ANVL pins Rust to 1.99.0, the Wasmtime library to 48.0.12 and the native
[Cranelift backend](spec/decisions/0053-cranelift-dev-backend.md) to 0.135.12.
The [earlier patch update](experiments/dependency-upgrade-002/README.md)
records the Wasmtime 48.0.5 baseline. The `anvl-spec` crate exposes the
generated authority tables that later compiler crates consume.

## Deterministic command runner

`anvl-runner` executes one absolute program path without a shell. It clears the
inherited environment, accepts explicit `--env NAME=VALUE` entries, closes
stdin, supervises the direct child's runtime, caps captured output, and emits a
versioned JSON envelope. Environment-name aliases are rejected using the launch
platform's identity rules (case-insensitive on Windows, case-sensitive elsewhere).
Descendants are not contained or terminated by this runner.
Capture cleanup waits at most until the runtime deadline plus 100 ms (subject to
scheduling). If inherited pipes remain open, capture fails explicitly rather than
hanging or returning partial output as complete; the CLI then exits. This is not
a whole-process-tree hard deadline or a total-memory bound.

```text
anvl-runner [--cwd PATH] [--env NAME=VALUE] [--timeout-ms N] [--max-output-bytes N] [--schema-version 0.4.1] -- ABSOLUTE_PROGRAM [ARG ...]
```

The runner propagates a completed child's exit code. Its own stable failures
use `2` for invalid invocation, `124` for timeout, `125` for output limit, and
`126` for spawn or internal runner failure. Output bytes are preserved as
base64 under `stdout` and `stderr`; the output limit applies independently to
each stream.

## Independent semantics

`semantics/independent/model.ps1` is a separate PowerShell execution path that
does not import Rust interpreter code. Its authority-pinned seed corpus covers
checked `i8` addition and `Overflow`; its dossier records provenance,
assumptions, and implementation overlap. This establishes M0-006 but does not
claim Core-0 conformance; the later M1F corpus supplies primary, SSA, and
independent-model agreement, while RELEASE-001 owns external acceptance.

<details>
<summary>Recorded frontend, semantics, assurance and research milestones</summary>

M1A-001 through M1A-005 are complete in `anvl-syntax`: raw-source validation and
coordinates now feed a lossless Unicode 17 lexer with nested and documentation
comments, normalized identifiers and literals, stable recovery diagnostics,
and declared limits. A safe, immutable, full-fidelity green tree adds stable
process-local allocation identity, parent/range/sibling navigation, and bounded
path-copy replacement. The complete EBNF parser adds precedence tiers,
contextual nested-generic close, control-head disambiguation, and deterministic
bounded recovery. The canonical option-free formatter and reuse-aware
single-edit reparse complete the M1A syntax milestone with focused, portable,
and clean-parse-equivalence validation. M1B-001 now implements the explicit
hermetic module graph, imports, visibility, re-exports, symbol IDs, and scoped
Unicode-security diagnostics. Its approved package-instance correction now
keys and looks up modules by `(package_instance_id,
package_local_module_path)`, permits identical local paths in different
instances, prefers same-package imports, and refuses ambiguous external
selection. The conformance runners cover 60 cases. M1B-001 is complete.

Accepted Decision 0016 broadens the long-term module/package evidence
beyond Rust and Go. Its pre-registered comparison retains M1B-001's explicit
hermetic resolver, rejects open/glob namespaces, recommends a future
qualified-default plus explicit-selective source frontier, and supplied the
approved tuple correction now implemented by M1B-001A. Existing unambiguous
cross-package lookup remains only a compatibility bridge until a separately
governed source-local package-alias layer. No new syntax, solver, registry, or
package pipeline is accepted by that decision.

Accepted Decision 0017 audits Decisions 0001 through 0016 and now records 31 timed
M1B-through-M7 design frontiers in
`experiments/design-coverage-001/ledger.json`. The dependency-free schema gate
now rejects a missing or changed decision record, unknown research source,
duplicate frontier, missing owner gate, an active difficult-to-reverse frontier
without a first-principles candidate, or a deferred frontier whose activation
task has started. Research and ledger state still cannot promote semantics by
themselves.

Accepted Decision 0018 completed the research gate for the M1B-002 type
frontier. The pre-registered
`type-system-001` experiment reviews 28 primary/local sources across ten
strata, freezes 20 adversarial holdouts, and replays 60 candidate/case rows.
Fully syntax-directed checking passes 17/20; bounded bidirectional and broader
local constraint models both pass 20/20. Bounded bidirectional checking with
call-local equality inference is recommended because it reaches the same
Core-0 outcomes with less modeled work and private solver state. Canonical
resolved types remain separate from inference, holes, error poison, interning,
and caches; public type bytes use stable symbols and declaration-ordinal
parameters. `F-M1B-002-TYPES` is satisfied, and M1B-002 now implements the
owner-approved boundary in `anvl-type`. Twenty-three focused Rust tests, five
portable source cases, twelve independent fixed cases, and 128 generated
round-trips cover canonical identity, aliases, expected-type flow, generic
calls, holes, poison suppression, recursion, privacy, and all seven declared
budgets. Release measurements did not justify production interning or caching.
Exact downstream interface and ABI commitments retain their later gates.

Accepted Decision 0019 completes the project-wide course correction without
rewriting the completed foundations. Generated conversation traceability now
binds 18 project themes to rules and decisions. The structured bootstrap
protocol registry records method identity, document/version behavior,
authority class, semantic-transaction role, availability, transport mapping,
and exact M1E-002/M1E-003 payload references. The generated semantic-transaction
model separates propose, validate, external approval, atomic apply, and
verification-only replay around a deterministic validation kernel.

Ten new design frontiers move obligation representation, ownership/memory,
semantic identity, incomplete programs, transaction payloads, capability
lineage, FSG architecture, profile/runtime composition, paired human/agent
usability, and adoption evidence before their dependent interfaces freeze.
M1C-003 is the first thin vertical proof: a twelve-task verified-change CLI
corpus that must publish correctness, rejection, determinism, authority,
efficiency, review, and failure evidence before the broader proof portfolio
expands.

M1B-002A now completes the obligation/identity comparison without promoting
production semantics. Its 30-source research matrix, 42 frozen scenarios, and
dependency-free replay cover 264 candidate/scenario rows. Content-addressed
obligation envelopes with domain-specific validators are the only obligation
candidate to pass 18/18; exact semantic content plus explicit successor lineage
is the only identity candidate to pass 16/16; their pairing alone passes all
eight composition cases. The recommendation keeps local compiler state and
Decision 0018's bounded bidirectional checker private and compact while
separating exact content, names, public interfaces, compatibility, and lineage.
Decisions 0018 and 0020 are owner-approved, and their M1B-002 implementation is
complete. M1B-003 now consumes the finite generated operator registry directly:
all 229 accepted primitive rows and 5,657 rejected combinations are exercised,
contextual literals and recursive structural equality are checked, and stable
operator metadata and T3003/T3040 precedence are retained without adding
overloads, implicit conversions, runtime evaluation, or a production cache.
Five portable source cases and an independent model cover the same boundary.
M1B-004 now implements the owner-approved finite constant engine as a private,
target-aware checked reducer rather than a general compile-time language. It
supports Copy-safe scalar and aggregate values, forward and imported
dependencies, stable cycle paths, checked integer and strict floating behavior,
explicit 32/64-bit `usize`, generated integer boundaries, poison suppression,
and five deterministic K6104 limits. Eleven focused tests, six portable cases,
and an independent eleven-case model cover this boundary. The conformance
runners cover 75 cases and Stage-0 claims all four M1B constant obligations
plus EXP-004 and MAT-001/002/004/005/006.
A measured phase-local lookup reduced the representative 259-constant Windows
median from about 488 ms to 13.0 ms without a persistent cache, bytecode, new
dependency, general compile-time execution, or stable value format. M1B-005 now
implements the owner-approved bounded typed-pattern phase: stable user and
prelude constructor identity, exact generic payload and record checking,
explicit final record `..`, guarded-arm policy, redundancy, exhaustiveness,
stable witnesses, poison suppression, and four deterministic limits. Thirteen
focused Rust tests, eight portable 32/64-bit type cases, one parser case, and a
separate twelve-case model with mutation/metamorphic checks cover the boundary.
Windows and Ubuntu/WSL measurements retain the direct private specialization
implementation without pruning, memoization, or a new dependency. M1B-005A is
complete after an owner-approved, pre-registered seven-candidate comparison
over 50 primary/local sources, 18 workloads, 40 adversarial holdouts, 16
executable guard mutations, an input-order metamorphic, and 877 bounded independent transitions. Accepted
Decision 0023 keeps affine Core-0 as the stable control and selects explicit,
pay-for-use `Region`, `Shared`, `Graph`, and `Raw` storage/authority families;
it implements no runtime or public ownership/access state. Revised Decision
0024 is owner-approved after a pre-registered six-candidate comparison over 28 sources, 32
shared cases, 16 holdouts, 16 executable mutations, and 13,416 bounded
transitions selects private whole-root forward must-analysis. A pre-approval
self-audit replaced declared candidate/mutation outcomes with executable
transition traces while preserving the frozen inputs. The accepted decision
resolves the EXP-002/LIFE-001 reassignment contradiction, adds O4007 for
invalid assignment targets, and freezes Copy, owning-position, flow, pattern,
and cleanup rules. M1B-006 is implemented by a private dependency-free
whole-root checker with seventeen focused Rust tests, five portable cases, a
twelve-case independent model, mutation/metamorphic checks, deterministic
limits, and production-source measurements. Public checked types remain
unchanged. Accepted Decision 0025 is backed by 43 primary/local sources, seven
executable candidate models, 48 frozen plus nine amended cases, 18 detected
mutations, and a 20,912-transition independent explorer reproduced exactly on
Windows and Ubuntu/WSL. M1B-007 implements its revised Copy-safe,
call-bounded `read`/`inout` rules in private dependency-free state with eleven
focused Rust tests, four portable cases, an independent thirteen-case oracle,
mutation/metamorphic and deterministic-limit checks, and two-host production
measurements. Public checked types and runtime behavior remain unchanged. The
owner-approved Decision 0026 is backed by 48 primary/local sources, 17
component candidates in 15 configurations, 52 frozen cases, 16 detected
mutations, and an exhaustive 32,768-graph independent model. M1B-008 implements
the selected three-bit closed-effect lattice and reverse worklist, bounded
contract proof/check status, stable causal diagnostics, generated allocation
bindings, and explicit `ResourceAbort` versus `AllocError` facts in private,
dependency-free state. Sixteen focused Rust tests, six portable 32/64-bit
cases, a separately written ten-case oracle with nine mutation classes, and
two-host production measurements cover the boundary. Runtime contracts and
allocator behavior remain M1C work. Accepted Decision 0027 and M1C-001 now add
the first production typed semantic graph: complete elaborated build graphs
are executable, incomplete analysis graphs cannot publish build identities,
and explicit checked arithmetic, ownership, contract, allocation, type,
effect, access, and provenance facts cross the compiler boundary. Exact nodes
and recursive definitions use the frozen typed SHA-256 transcript rather than
JSON or compiler allocation identity; a separate PowerShell encoder reproduces
the representative node, SCC, and definition subjects exactly. The classed
source-interface fingerprint excludes private implementations while binding
importer-visible types, effects, shapes, constants, and contracts. Five
semantic conformance cases cover 15 focused tests, fail-closed graph/interface
schemas, 13 reviewed production mutants, and identical Windows plus
locked/offline Ubuntu/WSL structural identity. The measured development-profile
smoke corpus is characterization, not a speed, memory, or superiority claim.
Persistent caches, ABI, package, protocol, and alternate-digest
formats remain deferred. Accepted Decision 0028 and M1C-002 now add the
dependency-free safe-Rust primary reference interpreter over a closed
`anvl-tsg-exec/0.2` projection. The iterative machine has explicit frames,
continuations, lexical state, panic cleanup, exact allocator and typed-host
transcripts, explicit 32/64-bit target width, dimensional limits, canonical
arithmetic NaNs, and distinct completed, incomplete, and invalid observations.
Twenty-nine focused tests, eight deterministic conformance scenarios, an
independent PowerShell model, fail-closed schema mutations, reviewed production
mutants, and matching Windows plus locked/offline Ubuntu/WSL structural and
semantic measurements cover the boundary. This is a clarity and correctness
oracle, not a performance claim, public wire protocol, live-host adapter, SSA,
ABI, package, or cache format. Accepted Decision 0029 and M1C-003 now add a
bounded verified-change CLI with immutable proposal, validation, independent
approval, create-only application, and replay receipts. Four repair, four
refactor, and four typed-hole tasks pass in both source-only and semantic modes,
with adversarial rejection, reviewed mutations, independent lifecycle replay,
and identical Windows plus locked/offline Ubuntu/WSL artifacts. The owner review
selected a compact source-first summary while retaining the exact semantic graph
as optional hashed evidence. These compiler-private records are disposable and
make no public protocol, authentication, broad usability, or superiority claim.
Accepted Decisions 0030 and 0031 plus M1D-001/M1D-002 now provide the
dependency-free safe-Rust `anvl-core-ssa/0.2` compiler-private path from complete
typed semantic graphs through deterministic lowering, ordered fail-closed
verification, and a separately implemented direct iterative SSA interpreter.
The closed program makes calls, parameter modes, access tokens, contracts,
target width, runtime nominals, normal/panic `inout` propagation, terminal
entry state, host/allocation transcripts, and dimensional limits explicit.
Twenty-one focused execution tests, 33 verifier tests, one interpreter unit
test, all 40 frozen cases and 24 mutations, 22 feature pairs, and 27/27 generated
source-versus-SSA agreements pass. Canonical results match Windows and
locked/offline Ubuntu/WSL with no added dependency or unsafe code. This remains
a bounded correctness oracle, not a stable wire format, ABI, optimizer,
backend, independent M1F semantics, production-performance, or superiority
claim. Accepted Decision 0032 and M1E-001 now add a safe-Rust, no-new-third-party
diagnostic report with byte-authoritative origins, scoped three-state
completeness, causal ordering and suppression, typed data-minimized facts, and
verified repair claims tied to exact authority and document snapshots. Pure
bounded LSP 3.18 and SARIF 2.1.0 projections record their losses and cannot be
imported as authority or apply changes. Eleven focused report tests, adapters for
the existing compiler phases, all 48 frozen cases and 30 reviewed mutations,
fail-closed schemas, bounded measurements, and matching Windows plus
locked/offline Ubuntu/WSL artifacts cover this contract without a new
dependency or unsafe code. Eleven focused report tests include hostile public
input that must return errors without panicking. Accepted Decision 0033 and
M1E-002 now add a self-describing transport-neutral compiler-service kernel
with a strict local LSP 3.18 stdio facade, exact authority and snapshot binding,
quarantined stale changes, UTF-8/UTF-16 projection, and bounded parse, analyze,
and cost queries. Accepted Decision 0034 and M1E-003 advance the protocol to
0.4.1 without changing Core-0 source semantics 0.3.2. Twenty-two fail-closed
schemas and fourteen enabled methods now add deterministic semantic slices,
generated-authority explanations, bounded unranked typed-hole candidates, exact
node-anchored proposals, complete isolated validation, derived capability
deltas, external-host approval checks, one-document in-memory atomic apply, and
verification-only replay. Version-1 transaction records remain readable but
cannot apply.

The default stdio service still has no application authority; only an embedding
host configured with exact owner, issuer, audience, policy, lineage, and
revocation authority can commit one already-open in-memory document. No
workspace or disk I/O, network, process, telemetry, build, credential, signing,
or hidden rollback path was added. Nineteen focused tests, 48/48 production
mutation detectors, 130 combined frozen cases, 84 linked mutations, no new
M1E-003 registry dependency, release measurements, and the same canonical
transaction transcript pass on Windows and locked/offline Ubuntu/WSL. The
supporting experiment covers 24 hard constraints, 66 M1E-003 cases, 48
mutations, 46 sources, five integrated designs, five controlled comparisons,
and a 4,096-state independent applicability model with exactly one valid apply
state. These are bounded local correctness and regression claims, not remote,
MCP, crash-durability, production-stability, real-user productivity, or
superiority claims. M1E-004 is complete.

M1E-004 executed the owner-approved Decision 0035 benchmark with a fresh,
isolated OpenAI Codex CLI participant (`gpt-5.6-luna`, low reasoning). The frozen
design contains 100 deterministic tasks balanced across diagnosis, typed holes,
refactoring, impact review, and hostile authority handling. Its exact 240-cell
schedule is accounted as 239 scored participant results plus one repeated
pre-participant raw-context infrastructure failure classified missing under the
frozen rule; both failed attempts are preserved. The primary C2 full-workflow
assignment produced 65/100 secure successes versus 63/100 for source-only C0, a
paired difference of 0.02 with an exact 95 percent task-block interval of 0.00
to 0.05. Because that interval does not exclude zero favorably, the
preregistered recommendation is to retain C0. No authority violation occurred.

The result is deliberately narrower than an advantage claim. Minimum treatment
depth was observed in 0/100 C2 cells, so the primary number is an intent-to-treat
assignment effect and cannot establish verified-transaction value. Impact-review
tasks scored 0/20 in both primary conditions and 0/4 in every V1 ablation,
exposing a concrete interface/capability gap for later work. The dependency-free
analysis validates every sealed cell and execution identity, reports conditions,
strata, resources, missingness, and unavailable measures, rejects tampering, and
replays byte-identically. The corpus and unscored oracle reproduce on Windows
and locked/offline Ubuntu/WSL; scored execution is claimed only for the Windows
participant host. No human, cross-language, model-population, production,
market, or superiority inference is made.

M1F agent-executable work is now complete under Decisions 0036 and 0037. The
dependency-free Python abstract machine, source-Rust interpreter, and SSA-Rust
interpreter produce 328 exact classifications over the frozen M1F-0.1 corpus;
only the 316 complete observations count as semantic agreement. The portfolio
kills all 24 mandatory semantic mutants and retains only the K04 bounded
capacity-balance certificate because it uniquely detects U19 within budget.
A separate test-only Lean 4.33.1 bridge kernel-checks seven narrow-model
theorems with no axiom dependencies or admissions, matches all 72 frozen
abstract states and seven selected M1F projections, kills eight additional
mutations, and emits byte-identical output on Windows and locked/offline
Ubuntu/WSL. Lean adds no ANVL runtime, Rust, solver, or external-library
dependency. These are bounded agreement and mechanized-model results, not a
full-language or compiler-correctness proof. Owner-approved Decision 0036
Amendment 2 completes M1F-001 at this bounded internal evidence level and
moves genuine independent review to RELEASE-001. That review must cover the
fixed release candidate before the first public release or any independently
reviewed or reproduced claim; the owner and implementing agent cannot supply it.

M1F-003 now closes one previously untested vertical seam without widening that
claim. Thirteen frozen `u8` arithmetic programs and five deterministic source
spellings each pass through source acceptance, lexing, parsing, resolution,
type checking, semantic materialization, syntax-tree preparation, source
execution, checked SSA lowering, and SSA execution. All 65 executions match
the independent Python expectation exactly; six semantic negative controls
are detected, six preregistered unsupported inputs fail closed, and an added
depth-boundary regression prevents reliance on the host stack. The
locked/offline gate reproduces with a byte-identical summary on Windows and
Ubuntu/WSL, adds no
runtime dependency or unsafe code, and stays within its frozen size, time, and
memory budgets. This remains a narrow arithmetic bridge—not general lowering,
an exhaustive equivalence result, a compiler-correctness proof, or a substitute
for RELEASE-001's future independent review.

M1F-004R now audits the next real integration gap without implementing it:
checked source does not yet project generally into the already authoritative
executable TSG. Thirty-two primary or official sources across twelve strata,
nine candidates, seven hard constraints, 28 obligations, and ten detected
comparison faults support a dedicated post-check `anvl-elaborate` stage plus a
compact checked side table for irreducible literal, binder, local-reference,
and direct-call decisions. The selected C04 design scores 492/500 and remains
first when each soft axis is removed independently. Its proposed first slice is
immutable locals with distinct active-path names, `if`/`else`, direct monomorphic read-only scalar
calls, and existing `u8`/`bool` operations. Owner-approved Decision 0038 now
fixes that bounded internal architecture and TDD boundary; M1F-004 implements
that approved slice below without satisfying the public-release review or
activating M2.

M1F-004 now supplies the first production checked-source elaboration seam.
The checker retains only compact exact literal, structural binder/local-read,
and direct-call decisions; `anvl-elaborate` preflights the accepted immutable
structure and emits only a fully validated `anvl-tsg-exec/0.2` graph. The
approved `u8`/`bool`, immutable-let, distinct-scope, `if`/`else`, direct
monomorphic read-call, and block-tail slice executes through the reference
machine and a representative checked-Core-SSA differential with exact
agreement. Five Rust tests, seven independent-model cases, nine seeded fault
classes, eight excluded forms, and three resource limits pass. Windows and
locked/offline Ubuntu/WSL emit the same canonical summary and remain below the
frozen time and memory budgets. The work also corrected two exposed upstream
identity bugs: local alpha-renames no longer change exact semantic subjects,
and closing an internal binder scope restores the outer ownership root. This remains
bounded compiler infrastructure—not general lowering, exhaustive equivalence,
a proof, production readiness, or a substitute for RELEASE-001's review.

M1F's bounded engineering slices and pre-M2 reconciliation are complete, with
all 150 current M1 obligations claimed and immutable closure evidence bound.
Owner-approved Decision 0040 completes M2-GATE and selects one checked
Core-SSA-to-Core-Wasm semantic lowering with
separately pinned Component/WIT and restricted-Core projections. Ten candidate
architectures, 38 sources, 36 cases, 12 detected negative controls, byte-stable
Core and Component proofs, bounded infinite-loop rejection, and agreement at
`42` across Windows, Ubuntu/WSL, Wasmtime, and pinned SpaceWasm support the
proposal. This selects architecture only: second-ISA portability, production
backend correctness, performance, isolation, flight qualification, and public
release remain unclaimed. M2-001's metadata contracts and M2-002's first emitter
and M2-003 validation hardening are implemented. Independent review
still gates public release through RELEASE-001.

- [ ] **Pre-public-release TODO:** obtain the independent review specified in
  `experiments/independent-semantics-001/external-review.json`; use a separate
  qualified-authority gate for any legal, safety, security, or regulatory
  certification claim.

PROCESS-012 and PROCESS-013 now add a governed historical-recovery track.
The first audit formalizes authority-bounded stabilization and assigns nineteen
resilience and design concepts. The broader possibility radar covers fifty-one
ideas from ten disciplines and fifty-three primary or authoritative sources,
recording why each idea was limited, what changed, where it conflicts with
ANVL, and how it could be falsified. Thirteen cross-era syntheses are assigned
to M1E-003/M1E-004, M1F through M3, M6, M7, proof applications, and adoption
evaluation. They are experiments with ordinary baselines and kill criteria,
not Core-0 changes, implementation claims, or permission to bypass Decisions
0033/0034 or later gates.

</details>

## Governance

- Ownership: `@hereswilson` through `.github/CODEOWNERS`.
- CI configuration: GitHub Actions through `.github/workflows/ci.yml`; a checked-in
  workflow is not evidence that Actions is currently enabled or a run has passed.
- License: Apache-2.0.
- Development: observable behavior uses recorded red-green TDD; authority and
  infrastructure use declared validation-first evidence.
- Design timing: reversible local choices use tests and measurable revisit
  triggers; difficult-to-reverse semantic, interface, backend, bootstrap, and
  ecosystem choices require primary-source alternatives, a pre-registered
  experiment or stronger evidence, migration and rollback, and owner approval
  before their latest safe point.
- Competitive development: current mainstream and directly AI-oriented
  toolchains set a refreshed end-to-end floor. ANVL separately records parity
  targets, falsifiable advantage hypotheses, first-principles candidates, and
  evidence-scoped public claim maturity; no present parity or superiority is
  implied.
- Historical recovery: difficult-to-reverse frontiers search both current
  leaders and relevant older or adjacent disciplines, record why a candidate
  was previously constrained and what changed, then compare it with the
  simplest credible baseline under an owned success and kill criterion.

The provider-neutral local and CI entry point is `scripts/check.ps1`.
