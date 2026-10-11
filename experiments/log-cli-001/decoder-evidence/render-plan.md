# ANVL report rendering

Status: [decimal batch passes](render-decimal-successor.json), and
[quoted-service/compiler successor passes](render-quote-successor.json) scoped
two-host correctness. [Row/edge successor](render-row-successor.json) now passes
scoped two-host rendering checks. [Sorted fail-stop cursor](report-cursor-successor.json)
now passes scoped two-host checks; [composed line processing](process-line-successor.json)
also passes a fixed-sequence witness. Real stream/startup integration is next. Existing LOG001 output
contract and accepted Decision0046 only; no new language or host authority.
Application code owns all formatting. Reuse the4096-byte output-buffer shape
and existing two-engine literal harness; no dependency or second framework.

First TDD batch: append unsigned decimal into a caller-owned buffer. Literal
values0,9,10,100,1203,4294967295,10000000000000000000,18446744073709551615
cover zero/internal zero/ten-digit/20-digit boundaries. Test exact remaining
capacity (including19-digit9999999999999999999 at4077), one byte short,
start4096/4097/usizeMAX, full unchanged prefix/tail
and no mutation on ordinary capacity rejection. Internal RenderResult reports
status0 success,1 insufficient capacity,9 invalid start; used is next position
on success, original start on ordinary rejection. This is a private helper
contract, not new public diagnostics. Runtime abort is not rollback.

Run a real constant-failure stub first. Then implement quotient/remainder with
descending powers of ten, guarding power growth by value/divisor>=10.
Convert only0..9 to ASCII with bounded u8 increments; no unsupported casts.
Keep decimal code in the complete live application source when compiling.
Retain any actual compiler stop before adjusting diagnostic test allowances.
Literal wrong-result controls: offset ASCII digit base; omit final digit.
Both must execute specified wrong bytes, bracketed by restored originals.

Following batches: quote owned service bytes; JSON keeps valid non-ASCII UTF8,
human uses ASCII-only lowercase escapes including DEL and surrogate pairs.
Test quotes/backslash/slash/short controls/NUL/U+001F/DEL/é/U+2028/😀,
already-decoded literal backslash-u, normalization-distinct names, ignored
poison tails, ordinary/maximum rows, empty/multiple report pieces and exact LF.
Never reuse encoded-JSON decoded_unit on already-owned service bytes.

Quoted-service batch: validate the owned UTF8 and calculate its exact encoded
length before writing; a second pass emits into the existing output buffer.
This avoids temporary4096-byte scratch copies and preserves output on ordinary
failure, without conservatively rejecting a smaller actual encoding that fits.
Private status9 covers invalid start, key status, empty/overlong key or invalid
UTF8; status1 is insufficient remaining capacity; success0 returns next position.
Neither rejection changes bytes or position. Errors are not public diagnostics.
Runtime abort remains distinct. Exercise exact/one-below maximum256-NUL quoted
size1538, poison tails, valid-prefix-then-invalid UTF8, malformed length/status,
DEL vs tilde, minimum/maximum UTF8 widths and supplementary scalar boundaries.
Faults must produce literal wrong bytes: uppercase hex, raw non-ASCII human
output and omitted quote escaping. Test each restored original before/after.

Execution finding: actual stub red fails literal status0/used12 as intended.
Implemented quoting reaches SSA verification but stops with Invalid(Access)
before execution. The independent source test later_checked_argument_preserves_
inout_on_success_and_panic reproduces it: put(inout slot,input+1).
Decision0025 requires reservations across later argument evaluation. Current
Call lowering stores tokens only in a local vector; later checked arithmetic
does not transfer/release that earlier token at its control-flow split.
The successor fixes the existing lowering boundary, not verification or access
timing. This failure, source, binary and independent red remain historical.
No semantic approval was required. All21 source inout tests and25 SSA execution
tests now pass per host, including direct graph match/propagation interactions;
those graph checks do not enable new source forms. Quoting passes all10 tests
per host, with review-added malformed-prefix/no-write cases at usable offset7.
Three precise injected-fault wrong-output witnesses pass with original brackets;
these are not unchanged correct-oracle assertion kills.

Bound derivation from the existing oracle:256 service bytes expand at most6x;
quoted service1538 bytes, count/sum20 each and maximum10 digits (validated u32
duration). JSON row1647 bytes,1648 with comma; human row1592 inclLF.
Reject inconsistent private maximum>4294967295 when relying on this bound.
JSON prefix11/suffix3 bytes; human header46 inclLF. These are row/chunk bounds,
not a whole-report size cap. Validate complete content and untouched tail.

Sorted traversal uses the private established index. Complete report assembly
and streaming driver remain later work; tests providing scratch storage do not
establish ANVL-owned startup. ANVL must retry only the unaccepted suffix after
partial writes; Interrupted/Unavailable/Failed stop, stdout flush follows all
successful writes. Live effects, grants and containment remain LOG004/005 work.

Row/edge batch preregistration (2026-09-30): root owns kernel and existing render
tests; cli_evidence_triage completed read-only contract/bound review. Reuse the
accepted LOG001 literals and existing quoting/decimal helpers. No new research
question, dependency, language feature or public contract is introduced.
append_group validates start, service length/UTF8, positive count, maximum<=u32MAX
and sum>=maximum before capacity and before any write. These are cheap private
guards, not proof of arbitrary aggregate reachability; fold_record owns valid
aggregation. Status9 invalid,1 capacity,0 success; rejection preserves all bytes
and original cursor. Human ignores comma; JSON adds it only for later rows.
append_report_edge emits JSON prefix/suffix, human header/empty suffix. All
successes use actual encoded size, not worst-case reservation. Test ordinary,
escaped/non-ASCII, zero duration, maximum counters and256-NUL maximum rows;
exact fit/one short, invalid metadata/UTF8 with and without available space,
4096/4097/usizeMAX, full poisoned prefix/tail and empty/two-row composition.
Expected bytes are hand literals (repeated literal escapes for the maximum),
not a second formatter. Run an actual stub red before implementation. Use the
existing source integration harness, both widths/engines and Windows/Ubuntu,
unchanged diagnostic budgets and runner60s/1MiB. Fault controls must reach the
unchanged complete-buffer assertion and verify its intended rejection; restore
originals before/after. No whole-report traversal/live CLI or resource qualification
claim from buffer tests. Preserve any compilation/capacity failure before retry.

Row/edge outcome:28 rendering tests per host pass,12 new and16 decimal/quote
regressions.368 paired observations/736 engine executions per host, including
four intended unchanged-buffer-assertion kills.60 envelopes and332 source/tool
keys reconcile; two genuine stub reds and one unsupported-unary attempt remain.
Only equivalent ==false syntax was needed; limits/accounting are unchanged.
Final source/test/binaries are archived; an intermediate first-pass binary was
not retained and is explicitly excluded from final qualification provenance.
Its reconstructed test bytes match the original receipt hash. Read-only review
found no helper defect but identified ignored intermediate statuses in the
success-composition fixture. Do not reuse it as a driver: real orchestration must
propagate first failure, skip subsequent rows/suffix, traverse the established
sorted index and wait for fully valid input before emitting any summary.
Suite times are harness observations, not application runtime/allocation/RSS.

Sorted chunk batch preregistration (2026-09-30): reuse the row/edge helpers and
the already-established private sorted index, without re-sorting or buffering a
whole report. ReportCursor{status,next} uses0 prefix,1..used rows,used+1 suffix,
used+2 terminal. Successful chunks advance; empty human suffix advances without
a write; terminal is idempotent. Any failure preserves next/output, latches status
and prevents later emission; preexisting failure takes precedence. Validate
used<=4096 and next<=used+2, then order rank<used before group access. Producer
invariants establish permutation/sortedness; this is not arbitrary-state repair.
Only invoke reporting after complete input validation. Root owns code/tests;
cli_evidence_triage reviews this private design read-only. New support/report.rs
owns cursor/traversal tests and reuses the parent literal/typed group harness.
Actual stub red precedes implementation. Test empty JSON/human sequences, terminal
idempotence, insertion order opposite output order, malformed index/row and sticky
error repeat, used/next/pointer maxima, last4095 index and successful ANVL-loop
composition. Independently specified bytes/cursors/full buffer are the oracle.
Exact wrong-index and bypassed-latch mutants must fail unchanged assertions,
bracketed by originals. Start with existing grouping diagnostic profile (reference
128M elements; SSA16M; admission8M/32K/depth128), not new production limits; both
widths/hosts under serial60s/1MiB containment. Preserve capacity failures before
any adjustment. No actual file/stdin/startup/whole-stream claim from this slice.

October1 capacity finding: initial cursor stub cannot execute at the prior
type-response131072 allowance. The bounded probe measures131146 bytes for both
widths; exact131146 accepts,131145 rejects. Doubling operations or inference
variables alone does not help. A response-only262144 diagnostic allowance admits
the complete stub pipeline (5396 executable/3783 semantic nodes,37 functions).
Update only the shared test allowance; production defaults/accounting stay intact.
The pre-execution failure is NOT a behavioral red. Retain exact source/tests/
binary and rerun the stub before implementation to obtain an actual behavioral red.

October1 outcome:25 nonempty checks per host pass (10 cursor,6 renderer regressions,
1 explicit capacity probe,8 compiler checks),152 paired observations and8 intended
oracle assertion kills per host.45 envelopes/333 input keys reconcile with no binary
archive exception. Implemented response exact134811 accepts/134810 rejects. Review
added failure after the first successful row: exact77JSON/57human partial bytes,
no suffix/stale scratch. Complete input must still be validated before ANY report.
Next composition batch and source-line test map are in plan.md Current execution;
live streams/startup/resources and full gate remain open. No new physical-cost claim.

October1 composition outcome: process-line-successor.json binds26 checks per host,
including12 composition tests and2 exact-resource probes. Literal three-line
JSON/human reports, first-failure suppression and unchanged-oracle controls pass.
The capture fixture is not a live writer and assumes valid generated groups.
See the current plan for scoped allowances, retained capacity failures and the
owner-pending Copy-array startup proposal. No host/production-budget change.
