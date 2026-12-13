# ANVL native tools for Linux x86-64

These programs use ANVL's opt-in release packaging with the existing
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
storage and Unix sockets. Ubuntu 24.04 under WSL is the test environment.
No ANVL installation, Rust toolchain or Python is needed to run the binaries.
This unsigned preview is for local evaluation. SHA-256 detects changed bytes
and does not authenticate the publisher.

## Measure end-to-end time

```sh
python3 compare.py --samples 42
python3 compare.py --samples 42 --baseline ../dev --bawk /path/to/bawk
python3 compare.py --samples 42 --bawk /path/to/bawk --require-bawk-lead
```

Both comparison flags are optional. Supply a directory with the three
development or previous release executables for `--baseline`. Supply a trusted local executable
for `--bawk`. The script performs no downloads. Each case gets one warmup
per tool. It rotates launch order, measures the entire command including
startup and I/O, and requires exact stdout, exit status zero and empty stderr
on every run before reporting the median and 95th percentile.

Only the word-count cases include [Blood bawk](https://blood-lang.org/bawk).
Every generated record ends with LF and uses ASCII data. Under these
conditions record length plus one gives both bytes and scalars, and NF counts
the words. This comparison tests the two utilities on those files. It does
not measure general compiler performance or Unicode equivalence.

The target is an ANVL median at least **0.100 ms faster on every shared
case**. With `--bawk`, the report shows each lead as the bawk median minus
the ANVL median. A negative number means ANVL took longer. The optional
`--require-bawk-lead` flag exits 1 after the run if any case misses the
target. It compares unrounded nanosecond measurements. The statistics and
calculator cases have no matching Blood command here and earn no wins.
Repeat the comparison on a quiet machine to check for scheduling noise.

## Count matching lines

```sh
python3 search.py --samples 42 --bgrep /path/to/bgrep --require-bgrep-lead
```

`anvl-search` counts LF-delimited lines containing the case-sensitive literal
`fn ` (including the space). The optional [Blood bgrep](https://blood-lang.org/bgrep)
command uses `-c -F` on the same four UTF-8 files. Every fixture has a match.
Repeated hits on a line count once. Cases include an overlapping prefix, a
literal across a buffer boundary and a final line without LF. This compares
one compiled literal against a general search tool with a runtime pattern.
No regex or directory traversal performance is implied. The separate search
gate requires the same unrounded 0.100 ms lead on every shared case.

## Measure computation

```sh
python3 compute.py --samples 12
python3 compute.py --baseline ../previous --words /path/to/levenshtein-words.txt
```

The archive also includes recursive Fibonacci (30), a sieve of Eratosthenes
below 10,000, and two-row Levenshtein distance over all unordered word pairs.
The last workload uses 16 generated words and a separate Unicode case. The
optional [original word list](https://github.com/bddicken/languages/blob/main/levenshtein/levenshtein-words.txt)
must match the pinned SHA-256. Its 72 words yield 2,556 distances summing
to 554324. Use the original LF bytes. The example accepts up to 128 words,
1,024 Unicode scalars per word and 16,384 scalars including LF delimiters.

The runner measures complete commands including input and checksums, rotating
build order and checking every result. Compare these times only with other
whole-command runs. The upstream in-process timer has different boundaries.
No compute result contributes to the bawk score.

## Install for a Linux session

For repeated invocations, a trusted installer can authenticate the tools once
and keep them in kernel-sealed memory. This opt-in preview requires Python 3.10+,
executable Linux memfds, and permission to read the installer's procfs handles.
Use a trusted copy of the scripts. Obtain the SHA-256 of `SHA256SUMS` from
your own trusted build or an independent authenticated channel. A checksum
supplied alongside an untrusted download cannot establish authenticity.

```sh
# On the trusted build host, save this pin with that specific build.
pin=$(sha256sum SHA256SUMS | cut -d' ' -f1)
python3 compare.py --session-pin "$pin" --baseline . --bawk /path/to/bawk
python3 search.py --session-pin "$pin" --baseline . --bgrep /path/to/bgrep
python3 compute.py --session-pin "$pin" --baseline .
python3 profile_launch.py --session-pin "$pin" --baseline ./anvl-wc --bawk /path/to/bawk
python3 -I session.py --pin "$pin" anvl-wc sh -c '"$ANVL_EXE" -- one && "$ANVL_EXE" -- "two words"'
```

The installer checks the pinned manifest, launcher template and each selected
portable image, verifies the complete v3 transcript and separates its linked
worker. It seals the worker and a dedicated launcher containing the original
metadata, contract, and both file identities. It reads both back before
publishing their handles. The launcher checks the seals, identities and lengths,
then spawns the already opened worker with the usual private working directory,
input checks, protocol, OS boundary and outcome validation. Ordinary portable
launchers retain their full checks. Neither mode accepts a worker path argument.

Installation runs before warmup and outside the timer. Each sample still starts
a new launcher and child. Keep the session command in the foreground. Handles
expire on exit, and the next session verifies the images again. This does not
install a daemon, distribute signing keys or enforce a persistent update policy.
Use the portable commands without `--session-pin` on unsupported hosts.

## Investigate launch costs

Use trusted local executables. From the extracted directory, run

```sh
python3 profile_launch.py --bawk /path/to/bawk --samples 60 --strace /usr/bin/strace > profile.json
```

From the checkout, also pass `--anvl /path/to/anvl-wc`. Omit `--strace` for
timings and Linux child resource counters alone. The script uses a temporary
directory, never downloads binaries and checks every command's output.
It records each executable's hash. Use a quiet host, check both Windows and
Linux load under WSL, and repeat the run to assess variation.

To compare a candidate against an earlier release and Blood in one run,
pass the previous executable to the profiler. Choose a multiple of six
samples to give every order of the three commands equal weight.

```sh
python3 profile_launch.py --baseline ../previous/anvl-wc --bawk /path/to/bawk \
  --before-worker --samples 60 --strace /usr/bin/strace > comparison.json
```

* `before_worker` is an optional ANVL release diagnostic. The launcher checks
  its image and metadata before rejecting an unknown option. Only the exact
  usage error with exit status 1 and empty stdout counts. This includes
  process startup, error reporting and exit. A trace should show one exec,
  zero worker bytes written and no socket sends. Compare this row across
  versions to investigate admission costs. Subtracting it from a successful
  launch cannot isolate worker time because the two exit paths differ.
* `empty` includes process launch, opening an empty file and printing the
  answer. It approximates fixed costs. It is not pure startup time.
* `short` and `long` each contain 65,536 ASCII bytes and 16,384 words.
  Changing only spaces and line feeds gives 8,192 records versus one.
  Compare these cases to test sensitivity to record count.
* `untraced` rotates case and command order after one warmup per command
  per case. Wall time includes the whole command. Mean user and system CPU
  times include waited-for children and can overlap across threads. Minor
  faults are per-launch medians and major faults are totals across samples.
* `traced` comes from additional launches after timing. Each successful
  exec counts once, including the original tool. Threads count successful
  thread clones. File byte totals count completed reads and writes on
  matching descriptors, including ANVL's temporary `program.exe`. Socket
  bytes count sends once. These counters exclude memory-mapped loads and
  say nothing about physical disk traffic. Raw traces are discarded.
* `seccomp_install_us` lists elapsed microseconds for successful filter
  installations in each traced launch. Tracing and scheduling can inflate
  those times. Use them to investigate stalls, and use only untraced runs
  to compare performance. The ordinary worker always installs its filter.

Use `compare.py` for the performance target. The profiler diagnoses which
work changes with input and which work recurs on every launch.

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
The packager records the checksum field's offset and strips unused sections
and symbols from the release worker. Each launch verifies the entire file
before staging the worker directly from the verified bytes. The release launcher checks the
worker contract, inputs, sandbox handshake and outcome. The program runs in the
same isolated child process with the same checked arithmetic and resources.
Release packaging accepts the existing read-only integer or boolean inputs
or a single read-only text input. Function-valued output is unsupported.
The private package metadata is versioned with the launcher and is not a
stable interchange format.

The v3 image checksum combines three SHA-256 hashes in order. The first
covers the launcher up to the digest. The other two cover the halves of the
remaining bytes with only the digest field zeroed. The root also binds the
file length and digest offset. The launcher checks the regions in parallel,
with a serial fallback. The archive and `SHA256SUMS` use ordinary SHA-256.

The Linux parent passes one end of a private Unix socket pair to the worker.
It checks the handshake, deadline, exit status and silence on both output
streams. Short messages use inline storage. The child validates the entire
UTF-8 input once and retains that immutable buffer. If the byte and scalar
counts match, it can index ASCII directly after checking the bounds.
The worker checks up to four 16-byte ASCII blocks per SSE2 mask and resumes
strict UTF-8 decoding at the first high byte. A 2 KiB index records offsets
every 64 scalars on demand for repeated Unicode seeks. The optimizing compiler follows the original
input through copies and loops. When all paths supply that input, it can
check an index and load the ASCII byte without a runtime call.

Native code generation can prove fixed-array indices safe from constants,
bit masks, unsigned remainders and direct unsigned comparisons on a unique
incoming branch. Other indices keep their runtime checks. Speed mode reuses
a scalar array buffer across updates and loop edges when every reachable read
observes the current version. Escapes, retained snapshots and swaps keep copies.
In speed mode, direct calls can share stack slots with disjoint lifetimes
and read existing immutable array snapshots. The worker can also reuse
eight 32-byte slots for small text and box payloads. Larger or simultaneous
overflow allocations use the heap. Both paths keep the same allocation
events, resource limits, failure results and ownership checks.

Run the integration tests with the same launch template to exercise both
packaging modes.

```sh
ANVL_RELEASE_LAUNCHER="$out/build/launcher" cargo test --locked \
  -p anvl-elaborate --features cli --test standalone
ANVL_NATIVE_TOOLS="$out/anvl-tools-linux-x86_64" \
  python3 -B -m unittest discover -s examples/native-tools -p 'test_*.py'
```
