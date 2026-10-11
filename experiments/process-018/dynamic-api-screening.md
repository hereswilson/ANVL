# Concise APIs, implicit work and validated boundaries

2026-09-29, PROCESS-018 C1. Selected records: [Python](../../research/languages/python.md),
[JavaScript](../../research/languages/javascript.md),
[TypeScript](../../research/languages/typescript.md), [Ruby](../../research/languages/ruby.md),
[PHP](../../research/languages/php.md), [Perl](../../research/languages/perl.md).
Use the existing B2/B3/B4/B6/B7/B8 comparisons; this is not a new feature queue.
Sources, versions and historical limits belong in those records. No language
semantics, ANVL support status, runtime dependencies or backend choice change.

## Shared distinctions and actionable handoff

These cases are source-derived expectations, not executed foreign results except
for the separately preregistered JavaScript observations below. Equivalent-looking
notation need not have equivalent effects, allocation or failure policy.

| Question / disposition | Serious alternatives and falsifier | Owner, prerequisite, acceptance, gate and reopen |
| --- | --- | --- |
| Concise calls without hidden lifetime; compare library-first | Explicit options/factory versus default arguments and flattened callback/block APIs. Repeated calls must distinguish shared mutable defaults from a fresh value; escaped/repeated callbacks must preserve intended control destinations. | B3/B6/B8 before callable/default API freeze. Reuse log transforms and callable witnesses; freeze evaluation/capture/escape semantics, then trace effects, allocations and total repair tokens/time. New call syntax/control policy needs approval. Reopen on a real API requiring awkward plumbing or unexpected state sharing. |
| Typed data versus validated data; retain decoder baseline | Explicit variants/decoder versus narrowing/generated checked adapter. Missing, null, empty string, zero, false and wrong-kind inputs are distinct fixture cells; declarations or type assertions cannot substitute for validation. | B2/B7/B8 before public schema/binding claims. Use independent fixture outcomes and pin all checker flags. Reject a candidate accepting forbidden input or rejecting valid false-like values; measure repairs only after correctness. New optional/coercion policy needs approval. Reopen on malformed-data escape or measured decoder burden. |
| Resource scope versus failure precedence; compare explicit completion | Current ANVL Result/completion versus library-scoped release and bounded primary/secondary failure records. Normal break, body failure, cleanup failure and both failures need separate expected traces. Suppression/replacement/preservation are different contracts. | B3/B5/B6 before cleanup/stream API freeze. Reuse existing C++ and managed-language evidence; exact release attempts and final outcomes precede performance. No exception-system adoption. Reopen on lost diagnostics, leaks or a mismatch with approved completion. |
| Extension convenience versus stable lookup; compare composition | Ordinary functions/delegation versus scoped extensions/refinements or traits. Wrapper defined before activation, duplicate method providers and independently compiled client are distinguishing cases. | B4/B8/B9 before abstraction/module lookup commitments. Bind lexical scope, provider identity and conflict policy; preserve valid clients or provide a diagnostic. New resolution rules need approval. Reopen when a real provider/client cannot evolve cleanly. |
| Text/binary density versus explicit work; compare library baseline | Explicit streaming/length/endian APIs versus context-sensitive reads and packing notation. A one-record request must not silently mean full input retention; a greedy field must not consume a following required field. | B2/B3/B7/B10 at log/binary consumer review. Independent truncated/oversize/Unicode/byte-order fixtures, exact input consumption and peak retention; pin runtime and format. New notation/layout promises need approval. Reopen on measured parser cost or repair burden. |
| Copy convenience versus observable work; retain explicit semantics | Value extraction/copy, descriptor preservation and deep copy are distinct operations, not interchangeable optimizations. Getters and nested aliases distinguish them. | B2/B4/B6/B8 before copy/serialization or optimizer claims. Freeze observation/effect and alias contracts; reject changed trace/state, then measure cost. Reopen on an incorrect lowering or actual need for a new copy abstraction. |

Overlap is intentional: default/capture ownership joins the existing Rust/Ruby/
Gleam callable question; decoding joins Gleam/C#/Kotlin; cleanup joins Java/C++/
C#/Zig; lookup joins OCaml/Eiffel/modules; packing joins C/Fortran/COBOL. Do not
implement six competing mechanisms simply because six languages illustrate them.

Modern flow tooling, generated decoders and AI-assisted repairs may reduce the
cost of explicit APIs compared with older handwritten workflows. That is an ANVL
hypothesis to measure with fixed-context repair tasks, not permission to weaken
acceptance, omit runtime checks or infer historical adoption causes.

## Bounded JavaScript witness preregistration

Written before execution. Purpose: challenge two plausible substitutions with
real established JavaScript behavior, not qualify ANVL or rank languages.
[ECMAScript abstract operations](https://tc39.es/ecma262/multipage/abstract-operations.html)
was retrieved as a 2027 rolling draft. Selected IteratorClose and
CopyDataProperties rules describe the cases; no new draft feature is exercised.
The former distinguishes an already-thrown completion from break when close
also fails; the latter obtains enumerable property values rather than preserving
their getter descriptors. Host I/O and scheduling are outside this test.

Source: [dynamic-api-witnesses.cjs](dynamic-api-witnesses.cjs). Four literal
oracles are frozen independently of the observed output:

1. Break: events `next, body, close`; outcome `normal`.
2. Break with close throwing: same events; outcome `Eclose`.
3. Body and close both throwing: same events; outcome `Ebody`.
4. Object spread: getter executes at copy time exactly once; copied property is
   ordinary data; nested object is aliased and mutation is visible in the original.

Negative control: `--fault-copy` substitutes descriptor copying, keeps the same
fixtures/oracles, and must fail specifically `copy-effects-and-alias` after the
three iterator cases pass. It is a plausible wrong-equivalence check, not a
mutation score for a production compiler. No source/oracle repair after results;
retain unexpected failures and stop to revise a separately dated plan if needed.

Read-only feasibility inspection found installed Node v24.19.0, V8
13.6.233.17-node.51, win32/x64 at
`C:\Users\Wilson\.cache\codex-runtimes\codex-primary-runtime\dependencies\node\bin\node.exe`.
Executable SHA256 `3602f2bb1a10f2cbab4c36886218a33c1ab3db87290e73b033c46c77147d0237`.
Freeze this plan/source hashes immediately before running. Two child processes,
one normal and one fault attempt; `--max-old-space-size=64` limits V8 old space,
**not** total RSS or process memory. External 10-second deadline each, kill on
timeout, 16-KiB combined output acceptance limit checked after capture. This is
not a hard streaming output limit. No network or filesystem operations in the
witness, package installation, benchmark or concurrent performance workload.

Use PowerShell ProcessStartInfo with no shell/window, redirected asynchronous
stdout/stderr and an external timeout, following the existing oracle-check
launcher pattern. Normal run must exit 0 with four PASS records; stop if not.
Fault run must exit 1 with three PASS records and the named FAIL. Record exact
command, tool/source identity, output, exit codes, attempts and limitations.
Do not interpret Node type stripping as a TypeScript checker.

## Results recorded after execution

[Exact execution transcript](dynamic-api-witnesses-results.txt): the four normal
cases passed. The descriptor-copy substitution failed specifically on eager
evaluation and plain-property observations; all three unchanged iterator cases
still passed. Two processes, one attempt each, no source/oracle changes or retry.
The preregistration and source hashes are retained in the transcript. These are
actual Node observations, not ANVL behavior, production mutation coverage or a
speed/memory benchmark. The invalid alternative was caught for the intended
reason rather than a launch/parse error.

## Remaining work

The other five languages' selected cases remain source/worked evidence, not
executed interpreter tests. A Windows PATH query found no python/python3/ruby/php/
perl/tsc executables; this is not a machine-wide absence claim. Pin and preregister
an installed or separately approved compiler before claims about its diagnostics,
performance or compatibility. Existing host/ANVL evidence can still discriminate
API alternatives during C3; an absent foreign runtime is not a blanket deferral.

C3 must choose useful experiments from these obligations, not execute every
possible language permutation. Report correctness/effects and retained memory
before density/speed; measure total edit-to-correct cost, not just short snippets.
Historical reasons for broad adoption/non-adoption remain unknown unless a
specific source supports them. No universal optimum or whole-language coverage.
