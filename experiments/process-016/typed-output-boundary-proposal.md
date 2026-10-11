# Typed output boundary clarification

Status: proposed for owner approval; not accepted authority or implementation.
Scope: Decision 0047 in-memory results; no source, wire, ABI or budget-default change.

## Observed gap

Decision 0047 requires context-bound typed inputs/results, but specifies its
AdmissionError as a pre-execution result with no host IO, allocator transcript
consumption or inout mutation. Output inspection necessarily follows execution.
Reusing that API-level guarantee for a late type/limit failure would be false.

`crates/anvl-runtime/src/lib.rs` constructs SemanticObservation with outcomes,
host/allocation events and inout values; its public constructor can also construct
untrusted observations. The reference finish path preserves entry inout values
for return, panic, resource abort and incomplete evaluations. SSA finish paths
likewise carry observations separately from program/input admission. None of this
by itself creates a context-bound generic result witness.

## Recommendation

Use a distinct post-execution result envelope shared by the reference and SSA
adapters. Do not report an output-check failure as a language panic, resource
abort, successful semantic observation or pre-execution admission failure.

1. Bind automatic output typing to the same admitted entry subject, immutable
   context and target used for execution. An arbitrary public SemanticObservation
   must not be relabeled as proven execution merely by attaching a context.
   An explicitly named validation API may establish structural admissibility of
   untrusted output data, but must not claim historical origin or authentic effects.
2. For coherent complete observations, validate a Return value against the exact
   checked result type, then inout outputs in declared parameter order against
   their exact closed types. Panic and ResourceAbort have no return value; retain
   their existing outcome and validate their complete inout vector. Preserve
   existing panic/abort meaning; typed values do not imply successful execution.
3. Incomplete or invalid observations remain available as untyped stopped-run
   evidence. Do not export reusable typed outputs from them. Contradictory
   complete/outcome/limit/invalid combinations fail output validation explicitly.
4. Share an explicit positive caller output budget across the entire vector.
   Preserve fixed context/target checks first, then existing bounded type/payload
   validation and exact generic identity. No per-output reset or default ceiling.
5. On output type/context/limit failure, return a distinct post-execution failure
   containing the unchanged original observation and a structured reason. The
   effects recorded there have already occurred: no rollback, automatic retry,
   replay or no-effects claim. Do not release partially validated typed outputs.
6. On success, move payloads into private typed wrappers rather than duplicating
   affine payloads or recursively cloning unchecked trees. Keep outcome kind,
   panic/abort details, host/allocation events and inout order available. An
   explicit consuming conversion may recover the original untyped observation;
   it discards typed reuse evidence, not the historical events.

## Tradeoffs and alternatives

The envelope and adapter migration add API work and a separately budgeted pass.
They preserve generic identity without hiding effects or making replay unsafe.
Moving payloads avoids a second retained copy but means the typed result cannot
also expose an independently owned duplicate raw result for free.

Returning only AdmissionError is shorter but loses phase/effect information.
Converting validation exhaustion into a program ResourceAbort changes an already
observed result. Automatic retries can duplicate IO. Always cloning a raw and a
typed observation adds memory/traversal cost and obscures affine transfer. None
of these alternatives is recommended.

Pre-reserving a provably sufficient output budget could reduce late limit
failures in the future; no such bound is established now. It is not a substitute
for preserving the observation when validation cannot complete.

## Required acceptance evidence after approval

Use fail-first tests for wrong nominal/generic result types, stale/wrong-target
contexts, malformed inout count/order/type, contradictory observations and exact
versus insufficient shared output budgets. Positive controls must include return,
panic and resource abort with inout values, and incomplete-run evidence without
typed export. Demonstrate that a late failure preserves all prior host/allocation
events and inout values unchanged and releases no partial typed vector. Prove
typed output reuse across a subsequent compatible call, with phantom/generic
mismatches rejected. Run both engines/targets, memory checks and affected consumers.

Owner action requested: approve this distinct post-execution envelope and its
stopped-run/abort handling before implementing the new output policy.
