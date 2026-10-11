# Batch measurement and portability review

Reviewed 2026-09-05 while the frozen first batch was running. This is a
method/limitations note, not a claim that the campaigns passed.

## Object evidence

The [Microsoft COFF specification](https://learn.microsoft.com/en-us/windows/win32/debug/pe-format)
defines the machine field at byte zero, section count at byte two and optional
header size at byte sixteen. The AMD64/ARM64 identifiers match the closed P05
checks. This small header check is paired with actual LLVM object inspection;
it is not a general object-file validator. Producing an object does not supply
a Windows/macOS SDK, prove linking or execution, or establish a supported tier.

[LLVM debug information](https://llvm.org/docs/SourceLevelDebugging.html) is
metadata attached to generated code. Our synthetic function/line mapping points
at the retained SSA projection, not source variables. An embedded provenance
marker and a debug unit serve different purposes: keeping the former cannot
compensate for losing the latter. Repeat hashes test the same pinned local
toolchain, not reproducibility across compiler versions or build directories.

## Cost evidence

The [Google Benchmark guide](https://github.com/google/benchmark/blob/main/docs/user_guide.md)
supports repeated measurements, warmup and randomized interleaving to reduce
order effects. Its optimization discussion also warns that merely consuming
a known result need not preserve the intended computation. P06 therefore uses
runtime inputs and separately compiled calls, with no LTO, and consumes every
output word. The shared unoptimized driver remains part of the measured cost;
its loop, clearing, checksum and containment can mask small backend differences.
This does not establish full-application performance or an optimal code generator.

The GNU website was unavailable during this check. The installed GNU time 1.9
documentation was inspected instead: `/usr/share/doc/time/time.html`, SHA-256
`dc9baf8d70e7dcbbdce20dec17d9ce3763f20487107179012e1dfb782b206708`.
It defines `%e` as elapsed seconds, `%M` as maximum resident set in kilobytes,
and `%x` as command exit status. It warns that unavailable resource values can
be zero and timing is not atomic with command execution. Retain raw values;
zero RSS is not evidence of zero memory use. Outer monotonic time includes
controller startup; contained-command RSS includes the containment processes.
Neither measures guest-only allocations. Tiny timings near the printed timer
floor, overlapping ranges, host interference and a single WSL machine limit
what can be ranked. No system services, CPU policy or host settings are changed.

## Independent checking

P07 checks a closed translation template, not arbitrary LLVM equivalence.
Its receipt cannot make its own premises true. Shared SSA admission, source
projection, canonical encoding and LLVM remain in the trusted base. A seeded
rare-input fault can demonstrate a miss by the five ordinary boundary inputs,
but not a miss by the earlier exhaustive finite-domain campaign. Rejecting
equivalent spelling is deliberately reported as rigidity cost. P08 identities
must bind the actual retained bytes and context; hashes alone prove no semantics.

Final findings, exact campaign coverage and any failure-driven corrections are
recorded separately after execution. Decision 0044 remains unapproved.

## First-batch corrections

The first full batch passed P04, P06 and P07, failed P05 and correctly withheld
P08. All original reports and the original P05/P08/test modules are retained in
`target/native-backend-001/batch-9x61_t1y`; nothing was overwritten to hide a
failure. P05's 32 failed cells reduced to two harness causes:

- The pinned MLIR translator already emits `Debug Info Version`. The wrapper
  duplicated that flag. A direct verifier replay confirmed the unique-key
  violation. The repair handles only that exact known flag, rejects unfamiliar
  preexisting flags and avoids attaching metadata text to label comments.
- COFF repeats had different output filenames. The pinned
  [llc source](https://github.com/llvm/llvm-project/blob/ea7d852a70e8bdfaf601d6626a760f9771b2c4b4/llvm/tools/llc/llc.cpp)
  passes the output name into CodeView debug data. Actual object differences
  included `repeat-0.o` versus `repeat-1.o`. Both builds now use `compiled.o`,
  then retain distinct copies. This controls the input; it does not strip,
  normalize or ignore differing object bytes.

Review also found that P08 read P05 objects without checking their original
per-object hashes. Its reader now rejects changed object/debug bytes, incorrect
lengths and escaped/absolute paths before generating a replay receipt. Two
new regressions first failed, then all eight focused tests passed on Windows
and Ubuntu. P05/P08 are rerun together. P04/P06/P07 implementations and their
transitive execution inputs are unchanged; their first-batch receipts remain
the evidence, not claims of rerunning those groups after these isolated repairs.

## Completed execution checkpoint

[Final receipts](batch-results.json) bind the successful P05/P08 rerun and the
full repository gate. No first-pass failure was discarded. The final figures
are 104 objects/52 repeat pairs/52 debug-loss controls and 104 replay
receipts/1,248 corruption controls. The P04 source replay also closes the earlier
buffer failure without raising limits: 2,196 comparisons and 180 wrong oracles.

P06 retained all 72 groups, including 12 warmups and five measured repetitions
of every configuration. The compiled child samples all report positive peak
RSS. Scalar whole-command medians cluster around 19-20 ms, and the layout
medians around 269 ms; large outliers and shared driver/containment overhead
make a runtime ranking indefensible. Compiler-pipeline time includes controller
work and cumulative log I/O; separate child samples are retained, not silently
treated as the same metric. Object and executable byte counts are exact for
these artifacts but do not measure application size or memory behavior.

P07 caught the seeded rare-input fault while rejecting an equivalent spelling.
The 545-byte receipt and measured checker-process costs accompany that result.
This supports considering the technique and its rigidity tradeoff, not promoting
it automatically. Gate-wide evidence admission/coverage reconciliation, final
candidate comparison, sensitivity and owner recommendation remain next.
