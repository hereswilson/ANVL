# ANVL development plan

## Complete self-hosting first

The [ANVL scanner and parser](examples/bootstrap/README.md) are standalone
prototypes. Parsing their assembled source tests the grammar and node order;
it does not make them the compiler front end. The edit pilot now matches fresh
Rust parses for one missing binding pattern or a final `const` semicolon
at EOF, including UTF-8 spans and the caller after repair. Strict execution
still rejects both omissions. The parser now keeps its tree in two tables, and
every node covers the same bytes as in Rust. Broader recovery and incremental
edits remain open before adopting the ANVL front end.

The scanner, parser and library are now [modules](README.md#split-a-program-across-files).
The 65,536-byte input limit applies to each file, so the parser has room to
grow. [Two more programs](examples/bootstrap/README.md#resolve-imports-across-files)
connect imports across files with `Map` and `Vec`. Their bindings and errors
match the Rust resolver on generated graphs and on the bootstrap's own files,
except for the look-alike name warning. A [third program](examples/bootstrap/README.md#find-what-each-name-stands-for)
finds the declaration of every name inside one file, in one pass over the table of
nodes. It agrees with the Rust checker on every file of the bootstrap. A
[fourth](examples/bootstrap/README.md#give-each-expression-its-type) gives each expression
of a file its type and finds the mistakes. It agrees with Rust on every example and on
every file of this compiler, itself included. It also follows who owns each value and what
each function may do, and computes every constant, with the same result. A
[fifth](examples/bootstrap/README.md#check-a-whole-program) checks a whole program, file by
file, and this compiler with it. It shows the same mistake first as Rust, and after an edit
only the files that need what changed are checked again. A
[sixth](examples/bootstrap/README.md#lower-a-program-into-steps) lowers a checked program into
steps that the Rust verifier accepts. A
[seventh](examples/bootstrap/README.md#turn-the-steps-into-code) turns these steps into code for
LLVM. All of them are one program now, and it makes itself: from its own code, it gives the same
steps, the same code and the same executable again. The Rust compiler makes the first one, checks
the steps and stays the reference, and its tools, runtime and sandbox serve both. An ANVL program
cannot open files yet, so a small driver in Rust reads them and starts each step as a process.
With [`--self-hosted`](README.md#build-with-the-compiler-written-in-anvl), `anvl` lets this
compiler build a program for one run. The Rust verifier has to accept its steps, and Rust still
builds what it cannot. A program can have thousands of functions, and a file 65 KB with what it
needs of others. Next make starting a program [cheaper](examples/basics/app_feedback/README.md)
(item 56). The switch does not use the code that this compiler writes for LLVM. Nothing verifies
that code, so running it from `anvl` needs its own agreement with the owner.

These programs also run as compiled code. Scanning, parsing and looking up the names of
42 KB takes about 14 ms. The LLVM route still copies arrays that a function is lent
([item 36](examples/basics/app_feedback/README.md)), so it cannot compile them yet.

Writing the resolver showed two gaps, and both are closed. `text::slice` copies a word
in one step ([Decision 0061](spec/decisions/0061-copy-part-of-a-text.md)), and a
function may take an `inout` value if it gives one back
([Decision 0057](spec/decisions/0057-give-an-inout-value-back.md)), so the parser
and resolver no longer pass their maps and text builders in and out. Reaching any
position in a text is cheap now too.

[Decision 0056](spec/decisions/0056-refuse-four-silent-mistakes.md) settled the
last two kinds of program with owned values that passed the checks and then could
not be built. Both are errors now. If the compiler ever says it cannot build a
function yet, that is a new bug, and the error names the function and its line.

The exact identity of a function ([Decision 0027](spec/decisions/0027-layered-typed-semantic-graph-identities.md))
covers its expressions, but not which variable a statement assigns, `break` or
`continue`, or the constants in a pattern. `var a = 10; a = 3; a` and
`var a = 3; a = 10; a` therefore share one. A comment can also change it. The
caches compare the functions themselves, so a build session follows such edits.
The private [stream worker](crates/anvl-native/src/shared/stream.rs) does
recognize its two fixed programs by identity. Complete the identity before
anything else trusts it. This changes the recorded value of every function.

The [first cost pilot](examples/bootstrap/README.md#parser-cost-pilot) detected
redundant prefix parses and exposed a duplicate copy in recovery. It is not
an [analyzer](research/feature-comparison-and-prospects-2026.md#complexity-regressions-in-the-bootstrap-front-end).
The 128/256/512-declaration omit/repair trial now checks interpreter work
and logical allocation growth with ASCII and Greek initials. Scanner
lookbacks [no longer rescan the source prefix](examples/bootstrap/README.md#parser-cost-pilot).
Next make decoded scalars visible to the pilot. Compare them before and after
a test-only prefix rescan at each token and require the warning to locate the
extra work without changing tokens, node order, error locations or existing
limits. Then reduce repeated decoding in the Unicode identifier table.

Then move dependencies, followed by types, ownership
and effects, lowering and verification, and native backend integration and
tooling. Check each replacement against independent results and failure
cases. Self-hosting means the resulting compiler can compile its own sources.
Keep Rust for bootstrap and recovery until the replacement is qualified,
including reproducible agreement across successive stages and independent
diverse compilation under [Decision 0046](spec/decisions/0046-bounded-streaming-host-and-anvl-bootstrap.md).

## Resume work on an ordinary ANVL program

[AGENTS.md](AGENTS.md) sets the checks for a compiler change.
[VISION.md](VISION.md) explains how these small programs
relate to larger applications. Follow the [design handbook](DESIGN.md) to
the relevant accepted decision when a program's intended behavior is unclear.

### Find the first blocker

On a feature branch, build the CLI from this checkout. Run both corpora
from the repository root with that exact binary. These examples use Windows
paths. On Unix, use `./target/release/anvl` in place of the executable.

```powershell
cargo build --release --locked -p anvl-elaborate --features cli --bin anvl
python examples/basics/run.py target/release/anvl.exe --compare-lowered
python examples/basics/run.py target/release/anvl.exe --dir examples/basics/programs --compare-lowered
```

Start with a failing program that blocks self-hosting or exposes a regression.
If the existing cases pass, try a small ordinary program. For example,
the [offer query](examples/offer-query/main.anvl) selects the cheapest
eligible offer per requested group, breaking price ties by lower offer ID.

```powershell
target/release/anvl.exe run examples/offer-query/main.anvl --std --compare-lowered --unwrap --input examples/offer-query/sample.csv
python -B examples/offer-query/check.py --anvl target/release/anvl.exe
```

Challenge the [contract](experiments/process-018/ai-native-contract.md#a-contract-that-survives-replacement)
before changing the query. The [mixed input](examples/offer-query/sample.csv)
requests `8,2,5,3,8`. Returning one row per distinct group can pick every
cheapest eligible offer and still lose the last request. Require one row per
request in order, with `8,42,99` both first and last. Keep the
[hand answers and SQLite check](examples/offer-query/check.py) fixed when
trying a replacement. They also cover both tie orders and duplicate IDs
on ineligible rows. The example covers a bounded numeric format. General
CSV parsing and database behavior need separate checks.

## Make a change prove itself

Use the smallest relevant check below in the ordinary program already in
progress. These are examples, not a requirement to run every experiment.

- **Human and agent feedback.** Give a person the location, cause and a
  next step in plain language. For tools preserve the same facts, including
  the code, span, input revision, expected and actual behavior, effects or
  permissions and confidence in a proposed edit where known. Distinguish
  unsupported input from a malformed value. A retry must not silently
  change the program's meaning or authority. Compare correct repairs,
  regressions, abstentions, retries, time, context and human corrections
  with the ordinary workflow on the same problems.
- **An edit that still compiles.** In the [validator](examples/telemetry-validation/validator.anvl)
  change `>=` to `>` in a test copy. With bounds 10–20 and both flags true,
  reading 10 changes the result from 0 to 4 without changing the interface
  or effects. The [existing service test](crates/anvl-service/tests/protocol_service.rs)
  checks that distinction. Aim to show the failing input and changed result
  to both clients; don't claim a general counterexample generator.
- **Compiler and runtime.** Start with a hand answer or independent model,
  then vary a valid input or generate malformed neighbors. Compare reference,
  SSA and applicable native/Wasm results, including the reason for failure.
  Preserve a minimized mismatch and seed as a regression. Exercise relevant
  resource limits or allocation failure without relaxing the budget.
- **Optional indexing trial.** Try the [LOG slot or CSV name example](research/feature-comparison-and-prospects-2026.md#from-laws-to-application-checks).
  Can a simpler representation prevent a bad access and preserve the
  checked program's errors, memory footprint and ease of repair?

### When a workload needs fault tolerance

Use the same validator to separate a program error from corrupted input.
With those bounds and flags, one bit can change 10 to 8. Both are valid
`u8` inputs; the correct results are 0 and 3. A type check alone cannot
recover the original reading. Compare plain input with an independently
protected reference or redundant channel in an isolated test. Include an
actually valid 8, a damaged reference and repeated faults. State what is
trusted, when to stop safely and how to verify restored service.

For stateful systems, inject a bounded fault, remove it and check both
convergence to a valid state and continued correct operation. Compare
against cold restart, including duplicate effects, overhead and recovery
time. For a critical invariant, state the assumptions of a small independent
model. For [optional proof trials](research/feature-comparison-and-prospects-2026.md#rattle-research-preview-2026-12-18),
try AnTT first and keep Lean 4 as a backup for independent comparison.
Keep hardware error correction, watchdogs, physical testing and certification
separate from software claims.

## Know when to stop

- For dependency or boundary changes, apply [security review at the current
  check level](SECURITY.md#security-in-the-existing-checks). Keep regression
  cases with their owning layer and report unresolved findings before handoff.
- Establish the expected answer independently. Separate provisional cases
  from defects in specified behavior. Reduce a failure to one feature and
  include a boundary case that would detect a plausible incorrect fix.
- If a library or application change solves the problem, keep it there.
  Bring new language features, syntax, semantics or host access to the
  owner for a decision before implementation.
- After a compiler fix, rerun the focused test and both corpora. Report the
  before and after scores, any disagreement between interpreters and what
  remains blocked. Follow the compiler checks in AGENTS.md before committing.
  The owner decides when changes reach `main`.
