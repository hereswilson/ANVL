# Systems-language screening: representation, cleanup and staging

2026-09-29, PROCESS-018 C1. Shared obligations for [C](../../research/languages/c.md),
[C++](../../research/languages/cpp.md) and [Zig](../../research/languages/zig.md).
Keep source facts in those records; this dossier owns discriminating cases and
local witness registration/results. No accepted ANVL semantics are changed.

## Contract distinctions to preserve

| Boundary | Worked falsifier / evidence | Existing consumer consequence |
| --- | --- | --- |
| Representation versus values | Equal C struct member values need not imply identical padding bytes. ANVL's earlier native P03 layout tests already exercise explicit offsets/private representations. | B2/B7/B10: use explicit serialization and target-bound layout, not raw-object equality or a universal C ABI. Reuse historical native evidence at its actual scope. |
| Overflow reporting versus transactional assignment | The C23 draft's checked addition of 255 and 1 into an unsigned 8-bit result reports overflow and stores 0. ANVL checked-operation failure does not thereby acquire that destination-write policy. | B1/B2/B6/B7: a checked foreign primitive still needs adaptation of output-after-failure. Separate arithmetic value/range checking from commit of an inout destination. |
| Allocation failure versus lost ownership | If nonzero-size realloc fails, the old allocation survives. Directly overwriting its only pointer with the null result loses the owner's handle. | B5/B7: inject each acquisition failure and check both ownership and prior state; use a temporary result before commit. Do not run undefined zero-size/provenance cases as portability tests. |
| Scope cleanup versus whole-object success | If a non-delegating constructor fails, completed members may need cleanup even though the complete object's destructor must not run. | B3/B5/B6: distinguish initialized subresources, transferred resources and uninitialized destinations; exact completion-order traces, not destructor-count totals. |
| Cleanup versus rollback and fatal failure | Releasing a resource does not undo an earlier state write. Throwing during exception-driven destruction invokes termination rather than an ordinary outer catch. | B5/B6/B7: freeze failure precedence, non-throwing cleanup and foreign unwind containment separately; do not transplant an exception policy. |
| Staging versus bounded authority | A backwards-branch/iteration cap is not a bound on straight-line output, memory, recursion or build-script capabilities. | B6/B9/B10: retain ANVL's separate operation/depth/value/dependency limits and no host effects; distinguish compile-time evaluation from an executed build program. |
| Safety mode versus the same contract | Disabling a check cannot count as a faster implementation of ANVL's promised checked behavior. | B1/B5/B10: preserve the same semantics across performance comparisons; bind safety/FP/target options and include the failing boundary. |

The [native closeout](../native-backend-001/closeout/research.md) is inherited,
dated evidence, not rerun here: C/GCC remains a control, direct LLVM remains the
accepted direction, and private x86-64 ABI experiments are not a general FFI.
The current [constant authority](../../spec/const-eval.json) still forbids calls,
loops, allocation and host I/O in constants. Broad comptime is a contrasting
candidate, not permission to expand that allowlist.

## Preregistered bounded C++ witness

Frozen before execution. This tests actual established C++20 cleanup/ownership and
GCC limit behavior, **not** a cross-language benefit comparison or ANVL support.
The ordinary positive path must pass before controls are interpreted.

- Source: [systems-witnesses.cpp](systems-witnesses.cpp); record its SHA256 and this
  preregistration's pre-result SHA256 in the retained command transcript.
- Installed Ubuntu/WSL GCC/G++ 13.3.0, Ubuntu package
  `13.3.0-6ubuntu2~24.04.1`, target `x86_64-linux-gnu`; compiler driver
  `/usr/bin/g++`, SHA256
  `1353e9bdd29a7295c7226bf6c63abccce056d8cac31f112e5cdbecc3f28c2769`.
  Host observed: Linux 6.18.33.2-microsoft-standard-WSL2 x86_64.
  Record cc1plus/runtime identities at execution; no new compiler installation.
- Compile C++20 with `-Wall -Wextra -Werror -pedantic-errors` at O0 and O2;
  use the same source and literal expectations. No NDEBUG-dependent assertions.
- Four positive cases per optimization: normal `{1,2,-2,-1}`;
  partial construction `{1,2,3,-2,-1,8}` (no complete-object `-9`);
  unique-owner transfer `{1,-1}` with empty moved-from unique_ptr; and
  cleanup-without-rollback `{1,-1}` with state still 7. These literal oracles are
  independent of compiler output and test the real destructor/exception mechanism.
- O2 fault build `-DFAULT_SKIP_SECOND`: omit resource 2's release event; require
  exit 1 at `FAIL reverse-completion`, not merely any nonzero exit.
- O2 ordinary binary with argument `terminate`: custom terminate handler emits
  `EXPECTED terminate handler`, exits 77 and avoids abort/core files. The outer
  catch must not execute. This is a specified fatal-path observation, not UB.
- Compile-only `-DQUOTA_PROBE -fsyntax-only`: the five-iteration sum must be rejected
  with `-fconstexpr-loop-limit=4` for that limit, then accepted with limit 32.
  No raised production ANVL limit; no inference about general compile-time RSS.
- Five compiler invocations, four runtime invocations; one attempt each, no
  source repair/retry hidden as the original run. A failure stops qualification;
  fix only with a recorded explanation and new input/result identity.
- Each invocation: external timeout 30 seconds, inherited CPU limit 30 seconds,
  virtual-address limit 1 GiB and output-file limit 8 MiB. This is a safety cap,
  not a measured process-tree RSS guarantee or benchmark. Dedicated mktemp directory
  under `target/process-018/`; retain outputs and print exact path/hashes.
- No filesystem/network behavior in the witness beyond process output; only
  compiler-generated scratch files. No hostile guest execution, sanitizer suite,
  hardware target matrix or complete C++ conformance claim.

## Development handoff

| Disposition | Comparison / independent observation | Owner, prerequisite, gate and reopen trigger |
| --- | --- | --- |
| Retain checked semantics; prefer validated library/ABI adapters | Explicit copy/codec versus checked view versus generated target-bound adapter. Exact bytes, invalid lengths/alignment, overflow destination state and foreign lifetime/unwind cases before cost. | B2/B7/B10 before public layout/host contract. Reuse native P03/P04; new ABI/unsafe semantics needs approval. Reopen for actual library integration or a failing adapter boundary. |
| Reuse scoped resource ownership; compare ergonomics | Manual Result/cleanup baseline, scoped ownership and acquisition-bound cleanup plan. Same partial-acquisition/transfer/failure traces; measure annotation, diagnosis, runtime, retained resources and code size. | B3/B5/B6 before callable/cleanup ABI freeze. Current ANVL completion policy stays authoritative; new destructor/exception/cancellation behavior needs approval. C++ witness qualifies only its own finite observations. Reopen on a concrete consumer or missed cleanup. |
| Retain bounded constants; defer broad staging | Current direct evaluation versus reusable typed interpretation versus bounded generated specialization, when repeated work exists. Literal target-width/overflow results; depth/ops/value/output exhaustion and denied host access. | B6/B9/B10, existing constant-engine consumer and a measured repetition need. Freeze inputs and budgets; no new allowlist/dependency or unlimited escape hatch without approval. Reopen on measured work/benefit, not a foreign default. |
| Compare constrained generic reuse, not unlimited complexity | Ordinary calls/library code versus specialization versus a shared checked implementation. Two types plus a two-axis extension; ambiguity, accepted-client regressions, emitted size and compile cost. | B4/B8/B10 before generic/API policy freeze. C++ atomic constraint identity is a contrary case, not an ANVL rule. Freeze independent expected resolution before trial; stop on semantic ambiguity or unjustified growth. |

These larger common-workload comparisons remain unexecuted outlines. Their owners
must freeze actual corpus, implementation identities and numeric budgets at the
named gates. AI-generated wrappers/specializations remain untrusted proposals;
record repair/verification cost and reject a smaller source that hides more work.
The C1 witness does not close any B-batch deep review or select an ANVL mechanism.

## Execution setup correction

The first launcher attempt failed before compilation: WSL command-line transport
lost the shell-variable references, producing an empty scratch/source argument at
the input-hash step. No witness ran and no expected behavior was changed. Preserve
the failed output; retry the unchanged source/registered cases using stdin script
transport. The original pre-execution registration hash remains in the results;
the amended dossier hash will also be recorded. This is a setup correction, not
a hidden behavioral retry or evidence against the candidate semantics.

The corrected launcher ran all four runtime cases at O0/O2 and both runtime
controls successfully. The low-quota compilation rejected exactly the intended
loop, but the launcher's diagnostic substring expected an unquoted `constexpr`;
GCC prints typographic quotes around that word. Preserve the resulting harness
exit 94 and diagnostic. Inspect the retained `loop iteration count exceeds limit
of 4` text and exit 1 rather than rerunning successful cases. Execute only the
remaining limit-32 compile and artifact hashes. The actual compiler/witness source
and all behavior oracles remain unchanged. Bash's file-size cap was also corrected
to 8192 KiB before the first compiler invocation, matching the registered 8 MiB.

## Recorded outcome

The [full command/output transcript](systems-witnesses-results.txt) retains every
attempt and the original registration/source hashes. Four runtime cases passed
at both O0 and O2. The injected missing-cleanup event was rejected at the intended
oracle; the fatal path reached the custom handler with exit 77; the loop-limit
control rejected at 4 and accepted at 32. Exactly the five planned compiler and
four runtime invocations ran; the first launcher stopped before compilation.
The partial run's diagnostic-matcher failure was reviewed and retained; only the
remaining high-limit compile was subsequently executed, with unchanged source.

Three binaries total 62,032 bytes in `target/process-018/systems-cpp-42F2Po`.
This size is artifact accounting, not a comparative performance result. No timing,
RSS sampling, target matrix or hermetic full-runtime qualification was performed.
The result supports the scoped cleanup/limit distinctions, not source-level ANVL
destructors, general cancellation, a C++ backend choice or complete B5/B6 review.
