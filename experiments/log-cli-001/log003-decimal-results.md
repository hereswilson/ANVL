# LOG-003 first source application slice — 2026-09-12

Status: in progress, not application qualification.

The ANVL kernel now parses a bounded unsigned decimal token with a caller-supplied
maximum. It rejects empty input, leading zeroes, signs, fractions, exponents,
whitespace, non-digits and overflow before arithmetic. Rust supplies padded raw
bytes and hand-calculated expected values, not the parsing algorithm.

## Evidence and findings

- Behavioral red: the ANVL stub rejected valid `0`. Earlier fixture compilation
  and pointer-width representation errors are separately retained, not TDD red.
- 19 cases run on logical W32/W64 through source-owned reference and admitted SSA
  execution. Windows and Ubuntu each pass the single integration test under
  explicitly diagnostic budgets: 76 engine executions per host.
- The unchanged default reference budget stops with ValueElements on the two
  20-digit cases at each width (4 of 38 reference cells per host). Other cells
  complete. The test prints those observations; it does not require future code
  to preserve this inefficiency.
- Code inspection: LocalRead clones the array and charges its shape; Index first
  evaluates that whole base and only then selects one element. This explains the
  buffer-size-dependent cost. The retained evidence is a resource counter result,
  not measured RSS, allocation bytes or a throughput benchmark.
- Diagnostic limits are 16 million cumulative value elements and 1 GiB cumulative
  value bytes. Product defaults are unchanged. These limits are NOT a proposed
  production solution, nor proof that a full line fits.
- Scoped Rust Clippy passes. No production compiler/runtime code changed.

Logs are retained in `log003-evidence/`: setup failures, behavioral red,
default-limit failure, diagnostic green, Windows/Ubuntu observations and Clippy.
The initial stub red hash and final host log hashes are in the agent evidence.

## Next batch

1. Reproduce and measure array-read copying on small and 64 KiB buffers.
2. Compare a narrow checked read fast path with existing generic evaluation.
   Preserve evaluation order, bounds panics, semantic observations and required
   resource-accounting behavior; do not silently weaken budgets or fault controls.
3. Add invalid-span and endpoint controls, UTF-8, JSON structure/string/duplicate
   validation, record filtering, grouping and rendering against the frozen oracle.
4. Requalify changed-input A1 receipts and the full application at stable
   checkpoints. Original A1 receipts remain in `a1-history/`.

Full frozen-corpus agreement, default SSA budget behavior and application-scale
storage/performance remain unproven. LOG-004 live host I/O remains outside this task.
