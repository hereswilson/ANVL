# Typed-output boundary: approval review

Date: 2026-09-08. Status: proposed; preparation is authorized, adoption is not.
Read with [the original proposal](typed-output-boundary-proposal.md), preserved
unchanged (SHA-256 `a8e6bef84af1b563e1e9a5f127befa72f84f5846fe361adee45794be674965f0`).
The clarifications below supersede ambiguous wording there if both are approved.
No source syntax, wire format, ABI, default budget or language outcome changes.

## Recommendation and source comparison

Keep a distinct post-execution envelope. Validate the whole observation by
borrowing; prepare necessary storage; then transfer ownership. On a recoverable
failure retain the original observation and a separate structured error.

| Alternative | Evidence and benefit | Cost / ANVL disposition |
| --- | --- | --- |
| Retain input on failed conversion; move on success | Rust's [FromUtf8Error](https://doc.rust-lang.org/std/string/struct.FromUtf8Error.html) returns the original byte vector through a consuming conversion without copying its bytes | Supports the ownership idiom, not ANVL's aggregate, provenance or budget rules. Recommended with whole-vector validation. |
| Replace the returned result with a late error | Wasmtime's [call hook](https://docs.wasmtime.dev/api/wasmtime/struct.Store.html#method.call_hook) can replace a returned Wasm result with a hook trap | Simpler single error channel, but it does not expose the original result through that channel. Not recommended for this evidence-preserving boundary. This does not imply Wasmtime rolls back execution or loses all state. |
| Retain a cloned raw observation and separately type values | Straightforward recovery strategy, compared locally by retained payload capacity | Duplicates retained payload storage and traversal; poor fit for affine ownership. Do not use recursive clones as the preservation mechanism. |
| Automatically rerun execution | Could hide a transient failure | Repeats possible side effects. [RFC 9110 section 9.2.2](https://www.rfc-editor.org/rfc/rfc9110.html#section-9.2.2) restricts automatic non-idempotent retries without additional knowledge. This is an analogy, not an ANVL standard; this boundary must not rerun execution. |
| Pre-reserve enough validation fuel before execution | Could avoid late fuel exhaustion | No sufficient bound has been established for ANVL outputs; does not remove type/infrastructure failure handling. Future measured optimization, not a prerequisite. |

Rust [Vec::try_reserve](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.try_reserve)
provides a fallible reservation operation that preserves existing contents on
error. This supports preparing wrapper storage before ownership transfer; it
does not make ordinary allocations elsewhere recoverable. Sources checked on the
date above. These are design precedents, not proof this exact design is fastest
or a consensus recommendation for programming languages.

## Contract clarifications included in the approval request

1. **Atomic ownership transfer, not execution rollback.** Borrow and validate
   every required payload under one budget before moving any payload. Perform
   fallible preparation before committing ownership. No partially typed vector
   escapes on failure. Consuming recovery retains the outcome, details, event
   sequence and ordered inout values; it discards typing evidence only. Any
   fallible typed-to-raw reconstruction preparation precedes consuming typed
   payloads; a recoverable preparation failure retains the typed envelope.
2. **Recorded events versus real effects.** Preserve recorded execution events
   unchanged. External effects may already have occurred depending on the host
   adapter. Validation neither authenticates those effects nor rolls them back.
   The current reference evaluator consumes supplied transcripts; a public
   observation's constructor is not evidence that external I/O happened.
3. **Deterministic checks.** Check entry/context/target binding first, then header
   coherence; for coherent complete observations check inout arity, return value
   (if Return), then inout values in declaration order. `complete=true` requires
   an outcome and neither limit nor invalid reason. A coherent stopped observation
   has `complete=false`, no outcome and exactly one limit or invalid reason. Other combinations
   fail explicitly. Coherent stopped observations stay untyped, without requiring
   a complete inout vector or traversing stopped payloads for reusable typing.
4. **Budget and phase truth.** One explicitly positive output budget covers the
   validation vector, with existing bounded type/payload charges. Consumed fuel
   is not refunded on failure. A validation failure is not a program panic,
   ResourceAbort, pre-execution AdmissionError or permission to retry execution.
5. **Memory limits.** Recoverable reservation/preparation failures retain the
   observation and report a distinct output-infrastructure failure. Process
   abort, OS OOM or crash cannot promise a returned envelope. Do not claim zero
   total allocations: wrapper/type metadata and validation work storage remain.
6. **Origin is separate from shape.** Only the execution adapter holding the
   admitted entry binding may attach engine-origin evidence. Explicit validation
   of caller-built data can establish shape admissibility, not execution origin.

## Actual implementation fit and required follow-through

Inspection of `crates/anvl-runtime/src/admission.rs` shows `from_untyped` consumes
its payload and loses it on error. Sequentially applying it is NOT a correct
implementation of this proposal. Its existing private `validate_payload` borrows
the payload and is the mechanism to share; do not build a second type validator.

`Observation::semantic_observation(&self)` in runtime `lib.rs` currently clones
outcomes, events and inout payloads. A consuming adapter conversion is required
for this path before claiming no duplicate affine payloads. Public raw
`SemanticObservation` construction must remain distinct from execution provenance.
Exact nominal/generic checking must reuse the checked context, not the prototype's
simplified tokens. Keep typed wrappers private and non-Clone.

The Ponytail skill influenced the experiment by keeping it standalone, std-only
and outside production dependencies. This is a model of ownership/failure
mechanics, not a replacement runtime or a second admission framework.

## Approval scope and remaining acceptance

### Isolated experiment evidence

The standalone [Rust model](typed_output_probe.rs) began with a failing stub:
five tests failed and one passed (`target/process-016/typed-output-probe-red.log`).
Subsequent checks exercise late failure without partial export, payload-pointer
and capacity preservation, exact shared fuel, stopped results, type/order/context
negatives and injected reservation failure. Results are indexed in
`results.json`; the model is compiled directly with `rustc --test -D warnings`
on Windows and WSL Ubuntu, not linked into the workspace.

Final reviewed runs passed **9 tests per host**, including all **64 header
combinations**, late second-inout type failure and real capacity-overflow
reservation rejection. Logs: `typed-output-probe-windows-reviewed-2.log` and
`typed-output-probe-ubuntu-reviewed-2.log` under `target/process-016/`.
Earlier `*-reviewed.log` failures are preserved: the matrix test expected 128
cases instead of 64; its behavior assertions passed. This was a test-count
correction, not evidence of a discovered runtime semantic defect.

Three 1 MiB payload buffers retained **3,145,728 bytes** with ownership transfer
versus **6,291,456 bytes** for the raw-plus-cloned-buffer comparison. This is
payload capacity only: metadata, allocator traffic and RSS are excluded. It
demonstrates the avoidable duplicate, not a universal 50% memory improvement.
Payloads and observations are non-Clone; pointer/capacity assertions and drop
counters check preservation and single destruction. Test durations are not
controlled performance comparisons.

The model uses flat symbolic type/context tokens and recorded event strings.
It does not establish authentic engine provenance, recursive nominal validation,
actual cross-call typed reuse, instantiation/depth accounting or production
memory behavior. Its reuse test revalidates recovered raw data. Its consuming
raw recovery may allocate vector metadata and does not prove recoverable
reconstruction failure handling. That remains a production acceptance obligation.
Reservation fault injection exercises the error branch, not an OS OOM event.

Approval authorizes the original six-point proposal **with the six clarifications
above**, followed by TDD production implementation. It does not certify production
correctness, approve new language outcomes or close PROCESS-016/LOG-002.

After approval, require actual reference/SSA execution, both target widths,
complete Return/Panic/ResourceAbort inout handling, every header combination,
exact/insufficient shared budgets, nominal/phantom/stale-context negatives,
late-failure preservation, typed reuse in a subsequent compatible call, consuming
raw recovery, adapter provenance and affected consumer qualification. Measure
actual allocation traffic and runtime on frozen representative workloads; a
payload-capacity model is not an RSS or speed benchmark.

Unrelated batch-002 inferred-effect regression remains a known failing test;
this isolated approval review does not claim a green full repository.
