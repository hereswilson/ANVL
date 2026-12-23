# Scanning and parsing ANVL in ANVL

The compiler still uses its Rust front end. These standalone ANVL programs
share a scanner and can run alongside it. The Rust example assembles the
source files and provides independent expected outputs. No Rust parser
or normalizer is called by the ANVL programs.

## Run a program

From the repository root, build the CLI and the comparison tool. Use a shell
with byte-preserving redirection such as Bash or PowerShell 7.4 or newer.

```sh
cargo build --release --locked -p anvl-elaborate --features cli --bin anvl --example bootstrap
target/release/examples/bootstrap values > target/values.anvl
target/release/examples/bootstrap parse > target/parse.anvl
target/release/anvl run examples/bootstrap/lexer.anvl --std --compare-lowered --input examples/quickstart.anvl
target/release/anvl run target/values.anvl --std --compare-lowered --input examples/quickstart.anvl
target/release/anvl run target/parse.anvl --std --compare-lowered --input examples/quickstart.anvl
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

The host validates UTF-8. The programs accept up to 65,536 input bytes.
Recursive descent has a depth budget of 24. Allocation and execution limits
can stop processing earlier. Whole-source tests increase the interpreters'
cumulative budgets locally.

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
but execution must reject it with CLI0001. All five fresh comparisons passed
in the Windows pilot. The parser is an ANVL-written component and Rust remains
the compiler front end and recovery path. For the next parser slice, edit its
implementation against the same independent fixtures and failure controls.

On Linux with the native SDK, compile once and time fresh processes.
Substitute `values` or `scan` and its corresponding source for the other modes.

```sh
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

The Unicode 17 lookup tables come from the pinned bootstrap dependencies.
Run `cargo run --locked -p anvl-syntax --example lexer_xid` for the two
identifier data lines and `cargo run --locked -p anvl-syntax --example lexer_nfc`
for the four normalization tables. See [LICENSE-UNICODE](LICENSE-UNICODE).
