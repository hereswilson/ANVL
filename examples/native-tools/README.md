# ANVL native tools for Linux x86-64

These three programs use ANVL's opt-in release packaging with the existing
Cranelift backend. Each executable contains a small launcher, a compiled
worker and the information needed to check inputs, results and panics.
You can copy any one executable to another compatible Linux machine.
The archive also includes the ANVL examples as separate source files.

## Try the tools

From the extracted directory, verify the files and run these examples.

```sh
sha256sum -c SHA256SUMS
./anvl-wc -- 'hello world'
./anvl-stats --unwrap -- '[12,-7,0,42]'
./anvl-calc --unwrap -- '12+3*(4-1)'
```

Expected output, in order

```
Counts { bytes: 11, scalars: 11, words: 2 }
Stats { count: 4, min: -7, max: 42, sum: 47 }
21
```

Use `--input PATH` in place of `-- TEXT` for a regular UTF-8 file up to
65,536 bytes. For example, `./anvl-wc --input source/word_count.anvl`
counts the program's own source. The shell flag `--unwrap` prints the value
of a successful Result. An Err goes to standard error with exit status 1.

* **anvl-wc** counts bytes, Unicode scalars and runs of text separated by
  spaces, tabs, CR or LF. A combining mark counts as its own scalar.
* **anvl-stats** gives the count, minimum, maximum and sum for a nonempty
  JSON array or one decimal integer per line with LF or CRLF. Integers must
  fit signed 32 bits. No header, quoted fields, leading plus or leading
  zeroes. This example accepts at most 4,096 bytes.
* **anvl-calc** evaluates checked signed 64-bit integer expressions with
  parentheses, addition, subtraction, multiplication and division.
  Division truncates toward zero. For example, `./anvl-calc --unwrap -- '7/0'`
  reports `CalcError::DivideByZero`.

Use Linux x86-64-v2 with glibc 2.39 or newer, procfs, executable temporary
storage and local loopback. Ubuntu 24.04 under WSL is the test environment.
No ANVL installation, Rust toolchain or Python is needed to run the binaries.
This unsigned preview is for local evaluation. SHA-256 detects changed bytes
and does not authenticate the publisher.

## Measure end-to-end time

```sh
python3 compare.py --samples 42
python3 compare.py --samples 42 --baseline ../dev --bawk /path/to/bawk
```

Both comparison flags are optional. Supply a directory with the three
development executables for `--baseline`. Supply a trusted local executable
for `--bawk`. The script performs no downloads. Each case gets one warmup
per tool. It rotates launch order, measures the entire command including
startup and I/O, and requires exact stdout, exit status zero and empty stderr
on every run before reporting the median and 95th percentile.

Only the word-count cases include [Blood bawk](https://blood-lang.org/bawk).
Every generated record ends with LF and uses ASCII data. Under these
conditions record length plus one gives both bytes and scalars, and NF counts
the words. This comparison tests the two utilities on those files. It does
not measure general compiler performance or Unicode equivalence.

## Rebuild from the ANVL checkout

With the project's pinned native SDK installed, run from the repository root.
Choose a fresh output directory on a Linux filesystem.

```sh
out="$HOME/anvl-tools-build"
bash examples/native-tools/build.sh "$out" --baseline
python3 "$out/anvl-tools-linux-x86_64/compare.py" --baseline "$out/dev"
"$out/build/anvl" build examples/calculator.anvl --native --release -o "$out/my-calc"
```

The script builds a launch template with size optimization and link-time
optimization, then embeds it in the compiler. This adds work to a clean
build and reduces how many bytes each invocation must verify. It leaves the
ANVL worker's optimization mode unchanged. A bootstrap CLI without the template
rejects `--release`. Omit `--release` to keep development packaging with
source re-admission on startup. The optional `--baseline` builds the original
development CLI before embedding the template.

Both paths run ANVL's source, SSA and native verification at build time.
The packager locates the checksum field once and records its offset inside
the hashed image. Each launch still verifies the entire file and stages
the worker directly from the verified bytes. The release launcher checks the
worker contract, inputs, sandbox handshake and outcome. The program runs in the
same isolated child process with the same checked arithmetic and resources.
Release packaging accepts the existing read-only integer or boolean inputs
or a single read-only text input. Function-valued output is unsupported.
The private package metadata is versioned with the launcher and is not a
stable interchange format.

On Linux the parent waits for the connection and worker exit using readiness
notifications where available. If the kernel cannot provide these, the parent
rechecks at short intervals. Both paths enforce the same deadline and require
the expected exit status and empty worker output streams.

Run the integration tests with the same launch template to exercise both
packaging modes.

```sh
ANVL_RELEASE_LAUNCHER="$out/build/launcher" cargo test --locked \
  -p anvl-elaborate --features cli --test standalone
```
