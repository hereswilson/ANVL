# Scanning ANVL in ANVL

[lexer.anvl](lexer.anvl) is a standalone scanner. The compiler still uses the
Rust lexer. This first step covers token and trivia kinds, original UTF-8 byte
spans, and lexical diagnostic codes, severities and spans. The host validates
UTF-8. Rust still handles NFC identifier identities and decoded literal values.

From the repository root, build the CLI and scan a file.

```sh
cargo build --release --locked -p anvl-elaborate --features cli --bin anvl
target/release/anvl run examples/bootstrap/lexer.anvl --std --compare-lowered --input examples/quickstart.anvl
```

For the input `let x`, the scanner returns

```text
token kw_let 3
trivia horizontal_whitespace 1
token identifier 1
token eof 0
```

Start at byte zero and advance by the width of each token or trivia record.
Slice the original source at those boundaries to recover the spelling.
Diagnostic records such as `warning L1004 3 4` have absolute, half-open byte
ranges and leave the cursor unchanged. Diagnostic order can differ from Rust.
A leading BOM rejects the input before tokenization. Exceeding the scanner's
byte limit produces L1013, one error token covering the source, and EOF.

The entry point sets a 65,536-byte limit. Resource limits can stop a scan
earlier, especially on inputs with many short tokens. The whole-source test
raises the interpreters' cumulative resource budgets locally. Run it together
with the frozen cases, Rust comparisons and Unicode table check using

```sh
cargo test --release --locked -p anvl-elaborate --features cli --test bootstrap_lexer -- --include-ignored
cargo test --locked -p anvl-syntax --example lexer_xid
```

The scanner embeds Unicode 17 identifier ranges. To regenerate the two data
lines in `unicode_xid` from the pinned Rust dependency, run
`cargo run --locked -p anvl-syntax --example lexer_xid`. The generated data
is covered by [LICENSE-UNICODE](LICENSE-UNICODE).
