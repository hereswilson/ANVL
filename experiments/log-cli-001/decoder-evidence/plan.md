# Decoded-unit cursor: preregistered September 30 slice

Use the existing LOG contract/oracle, RFC 8259/3629 handoff and LOG-002's tested
binary-accumulation byte widening. No new language rule or public API. Application
logic stays ANVL. The span-retaining scanner remains the syntax authority;
preflight remains the UTF-8 authority. This helper reads an already accepted
string payload (between its quotes), not arbitrary JSON or invalid UTF-8.

Return DecodedUnit {status:u8,next:usize,value:u32}. Private statuses: 0 is one
decoded code point (not necessarily a scalar), 1 is end-of-span, 2 invalid span
or insufficient encoded input. End leaves next=end/value=0; an actual escaped
NUL returns status0 and advances. Returned units advance through ORIGINAL bytes.
Combine adjacent escaped high/low surrogates only; preserve unmatched surrogates
for decoded-key equality BEFORE the existing deferred Unicode rejection. Never
turn a decoded backslash into a new escape. Check spans and bound lookahead even
under the validated-input precondition. No service-sized cap on arbitrary keys.

Freeze literal raw/escaped values, exact cursors, Unicode boundaries, high/high/
low sequences, surrogate interruption, nonrecursive backslashes, EOF versus NUL,
three offsets, invalid spans, and a low surrogate present outside end. Both
logical widths and admitted reference/SSA observations must agree with literals.
First retain the runnable constant-unit/no-progress stub failure. Then implement
the smallest decoder and run controls that break surrogate combination and
consume the wrong number of original bytes; setup failures are not mutant kills.

Use the unchanged explicit semantic diagnostic profile (1024 nodes, 2048
provenance) and the unchanged 16M element/1GiB logical-byte diagnostic runtime
limits. Compile the WHOLE kernel; retain any new stage-limit failure rather than
removing previous helpers or silently lifting ceilings. Bound each execution
with the existing native runner to 60 seconds/1MiB, builds separately. Reuse
compilation-limits-evidence/run.ps1 with unique decoder-* labels; no new runner.
Byte widening's existing eight-step algorithm is the first implementation, not a
measured optimum. Characterize full-source compile counts and representative
multi-unit costs before profile/performance claims. No complete JSON/CLI claim.

Parallel ownership: root owns kernel/tests and LOG documents; evidence agent
owns only operator-current successors/model routing and dated PROCESS-016 logs.
Compiler Cargo slots are serialized. Operator changes invalidate the M1F broad
input inventory; revalidate it after those inputs stabilize, not mid-edit.

Independent acceptance follow-up while explicit stage configuration awaits owner
approval: promote the retained whole-record decoder/oracle handoff to the
existing test_oracle.py suite, with nested unknown-field and filtered second-line
checks. Freeze literal composed/decomposed/nonrecursive-backslash aggregate bytes.
Production oracle stays unchanged. Validation-first test hardening, not a
fabricated new production red/green: two in-memory scoped faults must complete
with exact wrong outcomes (duplicate dropped -> required-record error; skipped
Unicode validation -> accepted report), with restored positive controls before
and after. Run the existing Python suite on Windows/Ubuntu under the native
runner's 60s/1MiB bound, binding source/test inputs and retaining logs. These
cases must later run through the real ANVL parser/CLI; Python success does not
close LOG-003/004/005 or prove live-stream memory behavior. No host scaffolding
or new compiler API is authorized by this follow-up.

## Repeated-decoding experiment and equality handoff

After the approved stage configuration and both-host literal/fault passes,
measure whole-source ANVL loops decoding 1, 8 and 32 units from a real 65536-byte
array: ASCII A, raw UTF-8 emoji, escaped surrogate-pair emoji. Expected sums
are 65*n or 128512*n, independently fixed; a loop must advance to the supplied
end. Keep the existing semantic1024/provenance2048, elaboration2048, SSA defaults,
16M cumulative reference elements /1GiB logical-byte diagnostic runtime profile
and 60s/1MiB process bounds. Resource stops are findings, never passing outputs.
Record both widths/engines on Windows and Ubuntu, one warmup plus three samples,
alternating engine order; separate input, execution and output-validation timing.
Reuse the existing counted-System allocator: requests/peak-extra are not RSS.
Do not run other Cargo/performance workloads concurrently with measurements.

Compare existing loop-based byte widening to an in-memory unrolled eight-bit
arithmetic candidate using existing ANVL remainder/comparison/addition. This
isolates a real decoder cost without a new cast, lookup allocation or compiler
optimization. First test all256 byte inputs against numeric widening independently
of either ANVL implementation. Freeze both candidates in the harness. Select
only if semantics pass and deterministic work/allocation plus observed medians
justify it; stop at this bounded comparison, no broad optimization campaign.
Keep production source unchanged until results and focused literal/fault replay
support selection. Build before timing and retain all stops/setup failures.

Root owns measurement/tests/kernel/results. cli_profile_handoff reviews decoded
key equality and its acceptance literals read-only. Follow with source-written
two-cursor equality over validated payload spans, preserving lone surrogate code
points before Unicode rejection; no arbitrary-key256-byte cap, normalization or
host decoder. Keep complete JSON/CLI and production-resource qualification open.

Equality TDD: KeyEquality {valid:bool,equal:bool}; reject either invalid span
before returning equality. Decode two original-byte cursors, require status0
and strict within-span advancement, compare code points and finish together.
Prevalidated syntax/UTF-8 is required, but unmatched surrogates remain comparable.
Freeze empty/NUL/prefix/last-byte, raw/escaped/hexcase/surrogate, decomposition,
nonrecursive-backslash literals in both operand orders, overlap/end-of-buffer
and invalid span checks. No raw-length shortcut or service-name cap.

The ordinary literal suite keeps the existing16M diagnostic runtime budget.
For the separately named257-character correctness test, explicitly use128M
reference cumulative elements, with1GiB logical bytes and all other limits
unchanged; SSA keeps16M. This is finite diagnostic headroom derived from measured
~131k reference elements per decoded ASCII unit, twice257 plus comparator overhead,
not a production profile. Also demonstrate the16M reference stop on that same
valid input; no passing assertion may truncate or reject the key for its length.
Retain wrong-result controls for prefix equality and skipped value comparison;
require completed wrong answers with restored positive controls. New compile
capacity failures must be measured/documented before diagnostic changes.

## Number-token successor

Rechecked [RFC 8259 section 6](https://www.rfc-editor.org/rfc/rfc8259#section-6)
on 2026-09-30. Unknown values need syntax, not numeric conversion: optional
minus, integer without leading zeroes, optional fraction and signed exponent,
with digits required after a decimal point or exponent sign. No NaN/Infinity.
The existing duration helper stays separate and restrictive. No new semantics.

NumberScan {status:u8,next:usize}: 0 complete number token, 1 invalid span,
2 syntax; failures leave next=start. Do not skip leading whitespace. The next
byte must be JSON whitespace, comma, closing bracket/brace or span end. This
does not validate the enclosing value/container; e.g. a following comma or
whitespace still needs the recursive parser. Physical-line splitting and CR
framing precede this helper. Accept huge magnitudes/exponents as
lexemes without converting or imposing the duration/service caps.

Literal tests cover signs, zero rules, fractions, exponents, integer overflow
spellings, all legal token delimiters, illegal adjacent tokens, non-ASCII digits,
empty/invalid spans and valid-looking bytes outside end, at three offsets on
both logical widths and engines. Retain a no-progress stub red, then implement
three grammar phases. Fault controls allow zero-required fractional/exponent
digits and accept illegal suffixes; require exact completed wrong results,
original controls before/after, no timeout/compile failure counted as detection.
Keep existing compilation/runtime/process limits until an actual retained
capacity failure justifies an explicit finite diagnostic adjustment. Whole-
kernel source is always compiled; no stripped-helper green. Root owns changes;
bounded reviewer is read-only. Key-successor snapshots preserve the prior pass.

Observed number-scanner attempts: the stub executes a wrong cursor for `0`;
the first implementation attempt has a missing-semicolon parser setup failure,
then the corrected whole source hits `LimitExceeded(Nodes)` under semantic 1024.
For the next bounded diagnostic attempt, allow 2048 semantic nodes while keeping
provenance/elaboration at 2048, SSA defaults, runtime and process limits unchanged.
Preserve the old 1024-node failure as a compiler-limit regression assertion.
This finite application-test allowance is not a production profile or automatic
limit growth. Measure actual source counts with the existing stage test.

## Recursive JSON successor

Implement the existing LOG grammar with no host parsing: parse_json checks one
complete value plus surrounding JSON whitespace after UTF-8/physical framing/
depth preflight. Private JsonScan has status,next,unicode_valid,kind. Status0 is
complete,1 invalid span,2 syntax or duplicate,3 deferred Unicode error; failures
return next=start,unicode_valid=false,kind=0. Success kind: object0,array1,string2,
number3,bool4,null5. Root-object/required-field restrictions are later record
validation, never a reason to skip JSON or Unicode checks on a nonobject root.

scan_value recursively validates all members/elements, including unknown ones.
It retains a Unicode flag but never reports that before all syntax/duplicates
and trailing input pass. Explicit internal depth protection at32 supplements,
but does not replace, earlier preflight's application depth error. Number tokens
use scan_number; strings use scan_string; duplicate equality uses decoded_key_equal.

Rescan earlier same-object member names only; skip their already validated values
lexically using quote/escape state and container depth, not recursive validation.
This allocation-free source baseline may be quadratic for wide objects. Retain
it only as a correctness baseline pending depth/wide-object measurements; no new
key-count/length cap. Existing source lacks repeat-array initialization, so do not
generate a giant span-table literal or introduce language syntax for this batch.

Freeze literal grammar/kind and malformed/trailing cases, parent/child/sibling
scope, raw/escaped/NUL/lone-surrogate keys, nested unknown-field duplicates,
quoted delimiters, deferred Unicode versus later syntax/duplicate errors, both
logical widths/engines and edge span offsets. Capture a no-progress red before
implementation. Keep existing diagnostic limits until an observed capacity stop;
record any finite diagnostic adjustment, preserve defaults and the old stop.
Fault controls must finish with specified wrong results for skipped duplicate
checking, ignored quote/depth state and eager Unicode handling, with original
controls before/after. Root owns source/tests/records; cli_profile_handoff is
read-only. Each process stays60s/1MiB, and builds run serially.

The real no-progress stub red is retained as json-red. The first implemented
whole-source attempt reaches the separate 2048 executable-node ceiling before
execution, not the semantic ceiling. Next diagnostic attempt allows4096
executable nodes only; semantic/provenance remain2048, SSA/runtime unchanged.
Keep the old2048 stop as a regression assertion and measure actual counts.

The first grammar suite passes, but the extended scope suite hits reference
ValueElements at16M on the valid52-byte parent/child/sibling fixture. Retain the
actual json-first duplicate-suite failure and assert the same-input stop on both
widths. For JSON-only correctness and composed-depth tests, use128M reference
elements (the existing finite long-key diagnostic allowance), with1GiB logical
bytes unchanged; SSA stays16M. Do not use that pass as stable profile evidence.
Include257-character distinct/duplicate keys and exact32-container/33-preflight
controls. Any remaining stop is a finding, not permission to truncate the input.

After focused JSON correctness, measure the current whole-source baseline with
1/4/16 distinct short keys sharing a prefix, and1/8/32 nested arrays around0.
Both widths/engines/hosts; one warmup plus three samples, alternating engine order.
Reuse counted System allocation for requests/peak-extra (not RSS); time input
admission, execution and output validation separately. Compile before measuring.
Freeze reference128M/SSA16M elements,1GiB logical bytes, other defaults and60s/
1MiB process bounds. Stops stay incomplete rows, never throughput. Completed
results must exactly match independently specified fields; one-container positive
controls must complete and repeated logical counters/statuses must be stable.
Separate wide/deep and widths into bounded processes. No other performance work
runs concurrently. This is a scaling baseline, not a speedup or stable-profile
claim; a direct-ASCII key fast path remains a later candidate if costs justify it.

Final regression attempt json-final records a60s timeout for the older combined
decoded-unit matrix against the larger complete source. Keep that incomplete
attempt. Split decoded-unit, number-token and string-token matrices by logical
width into separate named processes, preserving every fixture/assertion and
source-owned execution path. This is scheduling only, not reduced coverage or
raised limits; number/string have similarly sized matrices. Production kernel
and measurement probes are unchanged. Successor label json-split binds the
new test organization and reruns the full affected set on both hosts.

## Isolated call-copy diagnosis

The JSON baseline records12 reference stops on16 shared-prefix keys and15.64GB
SSA requested allocation traffic for that completed parse. Before attributing
that cost, hold source algorithmic work fixed:16 reads of byte zero, inline or
through peek(input), using64 and65536-byte arrays. Both modules declare peek;
the only source differences are the call expression and capacity. Initialize
only byte zero to1, others0; every result must complete with independently
expected sum16. This small program isolates representation costs; it is not a
stripped-kernel qualification or a change to the ANVL application.

Use W64/reference/SSA on each host, one warmup plus3 samples with alternating
engine order, the existing allocator self-check and separate input/execution/
output timing. Keep reference128M/SSA16M elements,1GiB logical bytes, default
compiler limits for the small source, and60s/1MiB process bounds. Compare called
minus inline requested bytes at each capacity. Repeated logical counters must
remain stable. A capacity-dependent call delta supports a targeted copy/reuse
experiment, not attribution of every JSON allocation; an absent contrast ends
this diagnostic and returns to record implementation. No runtime change, budget
increase, production profile or speedup claim from this probe alone.

Executed call-copy baseline on both hosts:24 measured rows each, all completed
with sum16. SSA called-minus-inline requests grow from241056 bytes at64 capacity
to202418592 at65536; reference grows from183816 to149459976. These deterministic
allocation deltas, not timing differences, select a private SSA storage-reuse
candidate. Root packs admitted RuntimeValues once; internal calls reuse existing
immutable StoredValue objects instead of unpacking/duplicating/repacking arrays.
Language values, public APIs, admission/output boundaries and logical accounting
remain unchanged; reference engine remains the independent comparator.

TDD allocation gate before implementation:16 helper calls must request less than
1MB beyond the same-capacity inline control. Existing small-array overhead is
241056 bytes; the generous1MB allowance separates call bookkeeping from repeated
large-buffer materialization without a timing threshold. Capture the actual
large-array red, then require independently anchored value-isolation, normal/
panic/stop inout-copyback, both-width and unchanged accounting checks. Preserve
baseline logs and measure the original JSON workloads after the candidate; this
is an experimental regression criterion, not a stable language resource limit.

Qualification adds the same gate on W32; only W64 has a pre-change microprobe
baseline. Freeze caller/parameter/local-copy isolation at86 for byte and u32
arrays. Three active frames require9 logical elements and6/24 bytes respectively;
one-below must stop even when backing storage is shared. A three-frame byte-array
inout write followed by allocation denial must preserve[9,8], not entry[7,8].
The low-level abort fixture does not claim source Box support. Temporary omitted-
caller accounting and suppressed abort propagation must execute exact wrong
outcomes; retain failed runs and restore positive controls. Existing normal/panic,
affine Read/Take, target/admission and full SSA/runtime regressions remain required.

Read-only review of the corrected minimal diff found no remaining defect. The
earlier Pure-arm edit error was corrected before execution. Both new fault controls
now fail on completed wrong outcomes on Windows, with restored positives passing:
call-storage-fault-accounting accepts[7,8] instead of ValueElements;
call-storage-fault-abort preserves[7,8] instead of committed[9,8]. These control
runs precede the final both-host qualification input inventory.

## Required-field record successor

Reuse LOG-001's frozen contract/oracle and the complete JSON parser. A private
Copy LogRecord carries status, original service payload start/end (excluding
quotes), decoded UTF-8 byte count, level ordinal0..3 and u64 duration_ms. Status0
is success,1 invalid span/options,2 JSON/duplicates,3 Unicode,4 required-record
rules and5 service capacity. All failed fields are zero. Preflight remains the
caller's encoding/framing/depth prerequisite. Source spans are not retained group
keys: later aggregation must own decoded bytes before input reuse.

Options require1..256 decoded service bytes (existing contract, not new tuning).
Parse the complete JSON and Unicode first; require an object; walk root members
using existing scan_string/scan_value endpoints; compare decoded exact names and
levels with one fixed eleven-u32 ASCII-word helper. Reuse decimal maximum4294967295.
Track presence separately because debug/zero duration are valid. Decode service
units to count UTF-8 bytes; no normalization, case folding, NUL termination or
recursive unescaping. All record restrictions precede service capacity. Long
unknown keys remain legal; only the service value has that cap.

Before implementation, freeze ordinary/escaped/reordered root fields, all enum
values, nested-only names, missing/type/prefix/NUL/coercion errors, duration bounds,
raw/escaped Unicode exact/one-below byte caps and ASCII/Unicode256/257 boundaries,
error precedence, invalid options/spans and bytes outside end. Both logical widths,
reference/SSA, original and end-of-buffer placements where indicated. Reuse the
existing source-owned execution/typed-output harness; start with its unchanged
semantic/provenance2048, elaboration4096, reference128M/SSA16M element diagnostics,
1GiB logical bytes and60s/1MiB child bounds. Actual capacity failures must be
retained before any finite harness-only adjustment; defaults stay unchanged.

Capture the runnable all-zero/status4 stub red on a valid record. Then implement
the smallest source helper and require four completed wrong-result controls:
widened duration maximum, codepoint instead of UTF-8-byte count, accepted empty
service and premature service-cap precedence. Bracket each with original outputs.
Root owns source/tests/evidence; cli_profile_handoff's read-only contract review
confirmed the approach and supplied zero-presence, long-unknown-key and original-
span fixtures. No new semantic rule or approval is needed. No runtime rewrite or
unrelated aggregate rerun; retain measured compiler growth and scoped receipts.

First implemented attempt record-green-attempt1 stops before execution with
T3007. Existing frontend check_modules diagnostics isolate response-byte accounting:
current65,536 stops at65,532 charged bytes during scan_value; doubling operations
or inference-variable maxima does not help. A bounded response-only131,072 probe
accepts checking at73,328 bytes/42,970 operations. These are canonical accepted-
type/diagnostic output charges, not source length, log line length or physical RSS.
Freeze the candidate as record-candidate-type-stop.anvl and test both widths at
73,328 exact/73,327 one-below with existing check_modules, keeping source/frontend
pipeline defaults unchanged. This is checking evidence, not application execution.
Owner approval is requested before extending the public compiler-limit plumbing
to configure the separate TypeLimits; do not implement or bypass it meanwhile.

Approval-pending follow-up: add the review's three discriminators to existing
record matrices: escaped U+07FF/U+0800 with exact/one-below decoded-byte caps;
whitespace-rich reordered fields with literal service span[36,39),bytes3,info,7
at both buffer placements; invalid maximum_service0 on malformed `{` must return
option status1 before JSON status2. These add14 intended paired observations
(28 engine executions), not completed tests. Build/lint the Rust harness, then
replay only the frozen checking-capacity probe on Windows/Ubuntu under the same
60s/1MiB runner bounds. Preserve prior receipts; no full application rerun while
the public frontend-configuration decision remains pending.

## Owned service-key and filtering successor

The preceding TypeLimits approval wait is historical; record-successor.json
records the approved, executed record checkpoint. Continue LOG-003 using the
frozen decoded-identity/byte-order/filter contract and B2's bounded representation
handoff; no new source rule or production profile is proposed.

Private ServiceKey holds status, used length and owned256-byte storage. Reuse
caller-supplied scratch as a Copy value, decoded_unit and bounded byte arithmetic;
no casts, new collection framework or generated giant array initializer. Decode
only payloads already accepted by preflight/record validation. Guard span/progress,
scalar validity and capacity defensively. Success uses only the decoded prefix;
unused scratch tail is not identity. Failure returns length0 and original scratch.
Private statuses:0 success,1 invalid/empty span,2 invalid decoded unit/scalar,
3 capacity. These are not new public diagnostics. A bounded inverse of widen_byte
emits UTF-8 octets without changing language numeric conversions.

Compare valid owned keys in unsigned UTF-8 byte order, including embedded NUL and
length-prefix ties; invalid keys are not equal. Exact service/minimum-level
filtering occurs only after complete record validation. An enabled filter longer
than256 bytes cannot match; it is not a new invocation error. Disabled filters
ignore their scratch bytes/length. Retain owned keys before reusing line/scratch
storage; only new groups retain copies in the later aggregation step.

TDD: real failing constant-error key stub, then literal ASCII/escapes/NUL and
Unicode1/2/3/4-byte boundaries, raw/escaped identity, nonrecursive escapes,
precomposed/decomposed distinction, span isolation,256/257 capacity and invalid
spans/scalars. Test prefix-only ordering against nonzero/different tails and
source-written input/scratch reuse after copy. Literal filter outcomes cover all
levels, no filter, exact/prefix/NUL/long filters, and invalid records even when
filtered out. Exact wrong-result faults for a UTF-8 continuation prefix and
ignored key length must be bracketed by original controls. Source/reference/SSA,
both logical widths and Windows/Ubuntu; retain compiler/resource stops before
any diagnostic-only adjustment. Reuse existing60s/1MiB runner and current
diagnostic budgets. No production tuning or unchanged aggregate rerun.

Root owns all writes/integration. cli_profile_handoff reviews read-only source
capabilities, contract constraints and fixture gaps; no agent writer or competing
performance workload. Evidence labels use owned-key-* under the existing
compilation-limits-evidence runner; report and snapshots stay in this directory.
