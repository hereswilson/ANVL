# Compact byte storage: allocation target met

Date: 2026-09-06. Owner requested another improvement attempt against concrete
numbers. LOG-002 remains in progress; this is not application qualification.

## Targets and comparison

Before implementation: halve allocation traffic relative to the previous
immutable-storage candidate in the 4096-element, 64-write cases; permit no more
than 10% regression in any other frozen matrix cell. Stretch target: those large
SSA cases stay within twice the corresponding reference interpreter's traffic.
These are experiment acceptance thresholds, not language or production limits.

The new 50% gate failed against the previous baseline (receipt `ade30e`). First,
sharing immutable entry-inout snapshots and borrowing array reads reduced traffic
to 36,043,860 / 36,106,356 bytes for zero/four snapshots. That candidate still
failed the target (`b929b9`). Its [Windows matrix](index-borrow-windows.csv) is
retained as exploratory allocation evidence; it overlapped validation work and
is not a clean timing comparison. No intermediate Ubuntu qualification is claimed.

Second, compact private byte storage met both thresholds on Windows and Ubuntu
(`5b92d0`). The final runs were sequential, after tests and release builds ended.
The original benchmark source, matrix, expected observations and seven samples
per cell are unchanged; see [qualification methodology](index-qualification.md).

| 4096 elements, 64 writes | Previous SSA bytes | Final SSA bytes | Reference bytes | Final/reference |
| --- | ---: | ---: | ---: | ---: |
| No snapshots | 61,603,228 | 2,626,612 | 2,162,260 | 1.21x |
| Four snapshots | 63,238,588 | 2,689,108 | 6,101,908 | 0.44x |

That is about 95.7% less requested heap traffic in both cases: 58.75/60.31 MiB
becomes 2.50/2.56 MiB. Counts agree across both operating systems. Final SSA
allocation calls are 8,476/8,636, still more than the reference's 3,391/3,528;
smaller traffic does not mean fewer allocations. Peak extra requested heap is
1,577,528 bytes in both SSA cases; retained result heap remains 393,312 bytes.
The no-snapshot reference peak is lower at 857,080 bytes.

Instrumented SSA medians are 2.935/2.421 ms on Windows and 2.170/1.151 ms on Ubuntu.
Reference medians are 1.615/4.064 ms and 0.848/1.267 ms respectively. These noisy
desktop measurements do not establish a universal runtime winner or speed ratio.
All ranges, raw hashes and 504 observations (168 exploratory plus 336 final) are
in the [summary](index-compact-measurements.json), with final raw data for
[Windows](index-compact-windows.csv) and [Ubuntu](index-compact-ubuntu.csv).

## Mechanism, safety and tradeoffs

Only the private SSA interpreter representation changes. Stored data is either
the existing RuntimeValue or an immutable boxed byte slice behind Rc. Only flat
arrays whose elements are valid W8 unsigned values use compact storage. Other
arrays retain the general representation; no coercion, truncation or source type
change is introduced. Empty arrays preserve their original empty value and shape.
Reads borrow storage and materialize only the selected element. Writes check
bounds, copy the byte slice and update one byte. Entry-inout commits share an
immutable version; public runtime observations and ordinary call/owned-operation
boundaries still materialize RuntimeValues when required.

The [Rust Rc documentation](https://doc.rust-lang.org/std/rc/struct.Rc.html),
reviewed 2026-09-06, provides shared ownership of immutable data. No interior
mutability, unsafe code, new dependency, public schema, source memory policy or
host grant was added. Logical bytes/elements/depth and target-width checks remain
equivalent to the expanded representation, independently of physical sharing.

This adds one concrete storage case instead of address/store IR or liveness-based
destructive reuse. It preserves all snapshots without an alias proof. It is still
O(array length) per update, not zero-copy or constant-time. Large non-byte arrays
still copy tagged values. Packed scalar arrays beyond u8 and call-boundary reuse
are deliberately deferred until application evidence requires them.

## Validation and reproduction

- 274 tests pass on each OS across type, elaboration, runtime, SSA and Wasm.
  New tests exhaust every byte value, compare expanded/cached shapes, preserve
  snapshots, check bounds failures and empty arrays, and retain general storage
  for wider, nested and malformed-byte values. Existing source evaluation-order,
  inout, panic, limit and forged-SSA controls pass.
- Strict clippy passes. An intermediate u64/u128 compilation mistake and a
  collapsible-if lint failure are retained in target logs, not called TDD reds.
  The actual performance reds above preceded their optimization candidates.
- All 336 final benchmark observations match expected/reference outcomes.
  Run the gate for each OS, substituting `ubuntu` for `windows`:

```text
python -B experiments/log-cli-001/check_index_budget.py experiments/log-cli-001/index-storage-windows.csv experiments/log-cli-001/index-compact-windows.csv 0.5 2
```

The original default 75%-reduction gate remains available without extra arguments.
Receipts and source/summary hashes are recorded in results.json. Heap metrics mean
instrumented System requested bytes, not RSS, ANVL semantic allocation events or
native-code performance. No new full repository integration gate was run.
Records/text, the actual log application and production performance remain open.
