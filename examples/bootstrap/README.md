# Scanning, parsing and resolving ANVL in ANVL

The compiler still uses its Rust front end. These standalone ANVL programs
share a scanner and can run alongside it. Each file is a
[module](../../README.md#split-a-program-across-files) that imports what it
needs. No Rust parser, normalizer or resolver is called by the ANVL programs.
For scanning, values, parsing and recovery, the Rust example provides
independent expected outputs. It also joins their files into one source for
`anvl build`, which takes a single file. The resolver is compared with Rust in
its tests.

## Run a program

From the repository root, build the CLI and the comparison tool. The four
commands scan, decode values, parse and recover.

```sh
cargo build --release --locked -p anvl-elaborate --features cli --bin anvl --example bootstrap
target/release/anvl run examples/bootstrap/lexer.anvl --module string_builder=library/string_builder.anvl --compare-lowered --input examples/quickstart.anvl
target/release/anvl run examples/bootstrap/values.anvl --module lexer=examples/bootstrap/lexer.anvl --module literals=examples/bootstrap/literals.anvl --module nfc=examples/bootstrap/nfc.anvl --module string_builder=library/string_builder.anvl --compare-lowered --input examples/quickstart.anvl
target/release/anvl run examples/bootstrap/parser.anvl --module lexer=examples/bootstrap/lexer.anvl --module string_builder=library/string_builder.anvl --compare-lowered --input examples/quickstart.anvl
target/release/anvl run examples/bootstrap/recover.anvl --module parser=examples/bootstrap/parser.anvl --module lexer=examples/bootstrap/lexer.anvl --module string_builder=library/string_builder.anvl --compare-lowered --input examples/quickstart.anvl
```

With a second argument, `bootstrap parse examples/quickstart.anvl` prints
the Rust result for that file. The native launcher adds a final newline
when printing an ANVL text result. The Rust helper writes the raw result.

## What to compare

- **Scan** returns token and trivia kinds and widths in original UTF-8 bytes.
  Starting at zero, add each width to recover the next byte boundary.
  For `let x`, [lexer.anvl](lexer.anvl) returns

  ```text
  token kw_let 3
  trivia horizontal_whitespace 1
  token identifier 1
  token eof 0
  ```

  Diagnostics such as `warning L1004 3 4` carry independent half-open byte
  ranges and leave the cursor unchanged. Diagnostic order can differ from
  Rust. A leading BOM rejects the input. Exceeding the scanner byte limit
  produces L1013, one error token covering the source, and EOF.
- **Values** joins [values.anvl](values.anvl), [literals.anvl](literals.anvl)
  and [nfc.anvl](nfc.anvl) with the scanner. Only valid, value-bearing
  tokens produce records. Read two decimal fields, the token's original
  byte offset and the payload byte count. A colon means that many raw
  bytes follow immediately. A semicolon references the source instead.
  Read from the offset for an ASCII identifier or one byte past the opening
  quote for plain text. For example, `let x = 42` gives `4 1;8 7:10 42 -`.
  Text and character payloads preserve embedded newlines and NUL. Only
  identifiers undergo NFC normalization. Integer payloads contain radix,
  digits and suffix separated by spaces. Floats contain spelling and suffix.
  A dash denotes an absent suffix. Use scan mode for lexical diagnostics.
- **Parse** runs [parser.anvl](parser.anvl) directly over scanner tokens.
  Each line names a syntax node in postorder, ending with `source_file`.
  On the first error it returns `error N` for the exclusive byte end of
  the current token. This projection checks grammar and node order.
  Rust still builds the lossless tree, recovers from errors and supports
  incremental edits. Parsing does not require materializing literal values.
- **Recover** is opt-in. Run [recover.anvl](recover.anvl), which imports the
  parser.
  Clean input gives the same nodes as Parse. For one missing pattern between
  `let` or `var` and `=`, the parser inserts a pattern node and continues.
  The edit pilot's first line is `P1101 47 47 expected underscore found assign 47 48`:
  insert at UTF-8 byte 47, before the token spanning [47,48). The complete
  postorder follows, including the caller. A second supported insertion is
  a missing final `const` semicolon, only at EOF after a complete initializer.
  For example, `P1101 69 69 expected semicolon found eof 69 69` places both
  spans after trailing UTF-8 trivia. Neither a following declaration nor
  a different semicolon context qualifies. Only one insertion is allowed;
  another fault discards the tree. Recovery never admits a program for execution.

The host validates UTF-8. The programs accept up to 65,536 input bytes.
Recursive descent has a depth budget of 24. Allocation and execution limits
can stop processing earlier. Whole-source tests increase the interpreters'
cumulative budgets locally.

The [self-parsing test](../../crates/anvl-elaborate/tests/bootstrap_lexer.rs)
compiles the parser from its separate files, then parses each one, the string
builder included. Both interpreters must agree with Rust's complete postorder
node sequence. The byte limit applies to each file, so the program can grow
past it. As one joined source the parser had reached 64,368 bytes, 1,168 under
the limit. This is self-parsing, not a self-hosted compiler.

## Resolve imports across files

Two programs connect a program's files. [declare.anvl](declare.anvl) lists what
one file declares and imports. That list depends on no other file, so editing
a file means redoing only its own list. [resolve.anvl](resolve.anvl) takes
every list and finds the declaration behind each imported name.

```sh
run="target/release/anvl run"
shared="--module lexer=examples/bootstrap/lexer.anvl --module string_builder=library/string_builder.anvl"
declare="$run examples/bootstrap/declare.anvl $shared --module parser=examples/bootstrap/parser.anvl --module nfc=examples/bootstrap/nfc.anvl --input"
resolve="$run examples/bootstrap/resolve.anvl $shared --module map=library/map.anvl --module vec=library/vec.anvl --input"
{
  echo "file app main"; $declare examples/basics/modules/01_shapes.anvl
  echo "file app shapes"; $declare examples/basics/modules/shapes.anvl
} > target/facts.txt
$resolve target/facts.txt
```

`file app main` names the package and the module path. For the import
`Area as Size`, the first program prints `use shapes Area Size priv 46 59`. The
numbers are the byte range a diagnostic about it covers, which starts where the
previous token ended. The second prints `name app main Size priv app shapes Area`:
in module `main`, `Size` is private and means `Area` from `shapes`. The comments
at the top of each program describe every line.

Diagnostics come first and use the compiler's codes. Importing the private
`secret` in [05_private_rejected.anvl](../basics/modules/05_private_rejected.anvl)
gives `N2005 app main 33 40`. The programs follow
[NAM-001 to NAM-004 and NAM-006 to NAM-008](../../anvl_unified_development_guide_v0_4.md),
with these limits:

- Names used inside types and function bodies are not resolved yet.
- Names that only look alike get no warning (N2006). That needs the Unicode
  confusables table.
- The parser's depth budget applies, so a valid file with deeper nesting is
  rejected.
- The caller checks package names and module paths, and sets any limit on the
  size of the graph. A package name cannot contain spaces here.

Results must equal hand-worked answers, five frozen resolver cases such as
[imports.json](../../conformance/cases/resolver/imports.json), and the Rust
resolver on generated graphs with conflicts, private names, cycles and chains
of re-exports. The programs also resolve all eleven files of the bootstrap itself.
Larger files need higher interpreter limits, which
[the tests](../../crates/anvl-elaborate/tests/support/bootstrap_resolve.rs) set.

## Verify correctness and measure performance

```sh
cargo test --release --locked -p anvl-elaborate --features cli --test bootstrap_lexer -- --include-ignored
cargo test --locked -p anvl-syntax --example lexer_xid --example lexer_nfc
```

After building the CLI and Rust comparison executable above, run the parser
edit pilot from the repository root (add `.exe` on Windows).

```sh
python3 -I -B examples/bootstrap/parse_edit.py --anvl target/release/anvl --rust target/release/examples/bootstrap
```

The pilot checks exact hand-derived postorder nodes against the ANVL parser and
fresh Rust results on a disposable same-path edit. Expected unchanged-caller
answers are `41`, `42` after the edit and `43` after repair. Malformed input
must produce `error 48` and a P1101 execution rejection. The `io` effect parses
but execution must reject it with CLI0001. Alongside these five cases, the
pilot checks recovery for `let`, CRLF, a multibyte comment and `var`, rejection
at EOF and after a malformed suffix, then a clean repair returning `43`.
It also omits and restores the final semicolon with and without a trailing
multibyte comment and CRLF. Both omissions fail strict parsing and execution;
both repairs return `43` through a caller declared before the constant.
Each comparison parses fresh. Rust remains the compiler front end and
recovery path throughout the [self-hosting work](../../PLAN.md#complete-self-hosting-first).

On Linux with the native SDK, compile once and time fresh processes.
Substitute `values` or `scan` and its corresponding source for the other modes.

```sh
target/release/examples/bootstrap parse > target/parse.anvl
target/release/anvl build target/parse.anvl --std --native -o target/native-parser
python3 examples/bootstrap/bench.py parse examples/quickstart.anvl examples/calculator.anvl --rust target/release/examples/bootstrap --native target/native-parser
```

The benchmark checks every output against Rust and rotates launch order.
It reports median and 95th-percentile elapsed time. Three separate warmup
launches under GNU time measure peak RSS. Timings include
process startup, the native launcher, reading input and writing output.
The Rust reference constructs its normal syntax tree. ANVL emits only the
node sequence. These are end-to-end measurements, so they cannot isolate
in-memory parsing cost. Use `--baseline` with a previous executable for
the same mode and input. Keep the machine idle for performance comparisons.

## Parser cost pilot

```sh
cargo test --release --locked -p anvl-elaborate --features cli --test bootstrap_lexer parser_cost_growth -- --ignored --exact --nocapture
cargo test --release --locked -p anvl-elaborate --features cli --test bootstrap_lexer const_edit_cost_growth -- --ignored --exact --nocapture
```

The [test](../../crates/anvl-elaborate/tests/bootstrap_lexer.rs) parses each
complete function prefix once. Hand-derived nodes, fresh Rust and both ANVL
interpreters must agree. Compare the last run with the sum of all runs up to
that point, modeling a caller that unnecessarily reparses every prefix.
At commit `1ec5481`, Windows and Ubuntu WSL gave identical reference-interpreter
transitions:

| Input and work | 8 functions | 16 | 32 |
|---|---:|---:|---:|
| Plain, once | 46,312 | 92,518 | 184,940 |
| Plain, all prefixes | 208,788 | 787,164 | 3,052,950 |
| With `// π` per function, once | 49,904 | 99,702 | 199,308 |
| With comments, all prefixes | 224,952 | 848,228 | 3,290,022 |

Only the redundant prefix runs exceeded 3× on both doublings. This is a
fixture warning, not a proven bound, a production analyzer or a timing claim.

For equal-width clean and missing patterns, recovery formerly joined the
newline to the entire tree before adding the header. Joining it to the header
first reduced missing-pattern logical text bytes from 17,723 to 15,749,
37,028 to 33,270 and 79,158 to 71,832 respectively. A 23-function `var`
holdout fell from 53,778 to 48,459. Both input families kept the same answers,
transitions, request counts and boxes. At 32, clean still uses 64,206 bytes;
the test allows one extra postorder plus 512 bytes for header construction.
These are cumulative logical charges, not peak space or physical bytes copied.

The declaration pilot scans and parses `const x001: u8 = 1_u8;` through
`x512`, omitting and restoring the last semicolon. A second family changes
only the first scalar of each name to `π`. Hand-derived token widths,
diagnostics and postorder must match Rust and both ANVL engines. With the
semicolon missing, reference-interpreter transitions at commit `1ec5481` were:

| Name and operation | 128 declarations | 256 | 512 |
|---|---:|---:|---:|
| ASCII scan | 737,686 | 1,475,734 | 2,951,830 |
| ASCII recovery | 650,806 | 1,301,612 | 2,603,298 |
| Greek initial scan | 901,398 | 1,803,158 | 3,606,678 |
| Greek initial recovery | 813,750 | 1,627,500 | 3,255,074 |

For both edits, each doubling must stay within 3× for transitions, requests,
boxes and logical text bytes. At 512, recovery with the missing terminator
used 5,787 requests and 1,509,933 logical text bytes versus 5,760 and
1,400,032 after repair. These counts do not measure UTF-8 decoding work.

A separate Windows test replayed `const ` 128/256/512 times on one fresh
[`TextSnapshot`](../../crates/anvl-runtime/src/text.rs) per case. Reading
each six-scalar group forward decoded 1,535/3,071/6,143 scalars. Also
rereading the five keyword letters after each space decoded
51,582/201,470/796,158 when a backward index restarted decoding at zero.

Keyword checks made the actual scanner do the same. On the ASCII declarations
above it decoded 581,435/2,293,371/9,108,731 source scalars, about 4x per
doubling. Lookup now walks back from the last position when that is shorter,
decoding 16,887/33,783/67,575. For the assembled parser reading its own 64,368
scalars, this fell from 89,816,002 to 172,921. In two alternating Windows runs
the reference interpreter averaged 2.53 s before and 2.07 s after, SSA 8.04 s
and 7.26 s. These counts came from a temporary counter in a separate copy.
The [lookup test](../../crates/anvl-runtime/src/text.rs) keeps the bound for
this access pattern. Decoding within the Unicode table is almost unchanged.

## Unicode tables

The Unicode 17 lookup tables come from the pinned bootstrap dependencies.
Each identifier transition uses four six-bit ASCII digits for the first
scalar and its class. The smaller source costs more decoding work: on one
432-byte Unicode probe, two Windows runs of both interpreters took 95–147 ms
before and 182–211 ms after, with 794 allocation requests and 51,469 logical
text bytes in both versions. These are sample times, not a throughput bound.
Run `cargo run --locked -p anvl-syntax --example lexer_xid` for the identifier
data line and `cargo run --locked -p anvl-syntax --example lexer_nfc`
for the four normalization tables. See [LICENSE-UNICODE](LICENSE-UNICODE).
