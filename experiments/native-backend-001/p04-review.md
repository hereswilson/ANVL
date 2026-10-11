# P04: LLVM UB interpretation and its limits

Status: the full batch replay passed all 44 qualification cells and all 180
source/stage groups: 2,196 complete comparisons and 180 wrong-oracle controls.
The earlier failed source campaign is preserved: 594 comparisons and 90 controls
before a wrapper memory-limit failure. Its 64-case regression and the full
source matrix now pass with reused/reset buffers and the unchanged limit.
See `batch-development.json` for development history and `batch-review.md` for
the batch context. Final gate-wide coverage reconciliation remains separate.
No native architecture is promoted here.

## Why ordinary passing outputs are insufficient

The [LLVM UB manual](https://llvm.org/docs/UndefinedBehavior.html) distinguishes
immediate UB, deferred poison, and undef. An executed division by zero is not
equivalent to a checked ANVL panic. An invalid `nsw`, `nuw`, `exact`, alignment,
or `inbounds` promise can allow transformations that discard observable work.
Poison may be masked by an unchosen `select` operand, but using it as a branch
condition causes immediate UB. Therefore the cases include both harmful uses
and defined controls. We do not classify every appearance of poison as UB.

The [llubi documentation](https://llvm.org/docs/CommandGuide/llubi.html) describes
a UB-aware LLVM interpreter, not a proof of source-to-target equivalence. The
actual executable is the already acquired and hash-pinned LLVM 23.1.0 tool.
The following exact release sources were inspected rather than relying on the
moving documentation to define executable expectations:

- [Command guide](https://github.com/llvm/llvm-project/blob/ea7d852a70e8bdfaf601d6626a760f9771b2c4b4/llvm/docs/CommandGuide/llubi.rst).
- [CLI result/error handling](https://github.com/llvm/llvm-project/blob/ea7d852a70e8bdfaf601d6626a760f9771b2c4b4/llvm/tools/llubi/llubi.cpp).
- [Executed instruction checks and budget diagnostics](https://github.com/llvm/llvm-project/blob/ea7d852a70e8bdfaf601d6626a760f9771b2c4b4/llvm/tools/llubi/lib/Interpreter.cpp).
- [Memory allocation bounds](https://github.com/llvm/llvm-project/blob/ea7d852a70e8bdfaf601d6626a760f9771b2c4b4/llvm/tools/llubi/lib/Context.cpp).

In particular, exit 1 also represents an ordinary integer return, parse failure,
interpreter error, or poison entry return. The controller separately records
LLVM verification, exact interpreter diagnostic classes, and ordinary process
returns. Unknown errors and outer timeouts never mean a passing language result.
Step, frame, and allocation limits are exercised independently. The allocator
rejects when requested usage is greater than or equal to its configured bound;
the memory control deliberately requests the full bound. Default unlimited
steps/memory are not used. Fixed-seed nondeterministic undef handling is retained;
the deterministic mode that forces undef to zero is not enabled.

## Two different evidence layers

1. Eighteen hand-authored IR cases qualify the interpreter/controller across
   44 raw/optimized or verifier/budget cells. They are not ANVL source programs.
   Every unsafe raw case must reach its specified detection. Optimized unsafe
   cases are observations only: an optimizer may legitimately turn UB into an
   apparently normal answer, which supplies no equivalence credit.
2. The actual frozen ANVL source/SSA scalar and layout exports supply 30
   source/target cells, two existing LLVM routes, and three stages. Independent
   complete observations are checked through exact scalar or 129-word layout
   frames. Expected values are not provided to the emitter. The validation-only
   zero-argument entry wrapper is appended after candidate optimization to keep
   the optimizer from reducing the observation check itself. Each of the 180
   candidate/stage groups also gets an intentionally changed oracle word; it
   must produce a normal mismatch, not UB, rejection, or a timeout.

No external guest calls, JIT, additional code-generation route, new package,
remote execution, or wider process authority is introduced. Existing pinned
tool invocation and resource limits are reused; prior native campaigns remain
immutable. Exact requests, SSA, expected observations, emitted/optimized IR,
wrappers, stdout/stderr, commands, and before/after input pins are retained.

## Coverage boundaries to carry into the architecture comparison

- This is executed-path evidence for the frozen scalar/layout programs, not an
  exhaustive LLVM memory-model or attribute proof. Fixed seed does not exhaust
  possible undef values. LLVM tool implementation defects remain possible.
- MLIR-to-LLVM, direct LLVM, LLVM verification, optimization, and llubi share
  infrastructure. The existing independent Python source model is separate but
  trusts the pinned graph projection. This additional interpreter must not be
  counted as a wholly independent compiler pipeline or the P07 receipt checker.
- The existing scalar, calls, host, and layout compiled-mutation campaigns
  already cover valid-but-wrong code, full panic/effect/copyback behavior, and
  O0/O2 outcomes. The source/SSA adapters and record controls cover stale and
  re-signed source/target/input mismatches and closed admission. They complement
  P04; this interpreter does not re-prove those wider program families.
- N03's GCC output is not LLVM IR. It retains the defined-C-subset audit and
  actual native differential evidence; no Clang route is silently substituted.
  Its bounded scalar arithmetic uses unsigned widened operations and explicit
  checks, and its memory lowering uses typed initialized local storage and
  guarded accesses. Those are scoped emitter arguments, not proof of all C UB.
- None of this proves object portability, debug preservation, compile/runtime
  efficiency, or an evidence-carrying lowering benefit. P05-P08, final coverage
  reconciliation, the comparison, and owner approval remain separate obligations.
