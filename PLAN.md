# Resume work on an ordinary ANVL program

[AGENTS.md](AGENTS.md) sets the current order of work and the checks for a
compiler change. [VISION.md](VISION.md) explains how these small programs
relate to larger applications. Follow the [design handbook](DESIGN.md) to
the relevant accepted decision when a program's intended behavior is unclear.

## Find the first blocker

On a feature branch, build the CLI from this checkout. Run both corpora
from the repository root with that exact binary. These examples use Windows
paths. On Unix, use `./target/release/anvl` in place of the executable.

```powershell
cargo build --release --locked -p anvl-elaborate --features cli --bin anvl
python examples/basics/run.py target/release/anvl.exe --compare-lowered
python examples/basics/run.py target/release/anvl.exe --dir examples/basics/programs --compare-lowered
```

Start with one failing program in the highest priority area in AGENTS.md.
If the existing cases pass, try the smallest ordinary program that exposes
a missing behavior. For a query experiment, try two eligible rows with the
same price and distinct identifiers, then reverse their input order. A
specified lower-identifier tie break should choose the same row both times.

## Know when to stop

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
