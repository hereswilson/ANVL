# Draft authority patch: complete nominal identity and checked SSA context

Status: prepared for owner review, NOT accepted and NOT implemented.
Approval to prepare: "Ok yes I approve all of these"; see
`owner-approval-followthrough.json`. This document proposes amendments to Decision
0027 and the SSA admission contract. It does not edit their accepted versions.
The rationale, contrary options and primary sources are in
`nominal-context-proposal.md`. No source syntax, ABI or public record export is
introduced by this patch.

Review revision: typed boundary information, distinct pre-execution limit errors
and direct dependency edges are clarified below. See
`nominal-contract-revision-evidence.md` for experiments, alternatives and limits.

## 1. Version boundary

Retain `anvl-digest/1`, SHA-256 and the `anvl-semantic-hash/1` typed framing from
Decision 0027. Add domains `recursive-component-v2` and `definition-v2`.
All definitions in a newly materialized complete build use v2, including functions
without nominal types. A single build cannot mix v1 and v2 definition/component
subjects. Retain v1 decoders solely for explicitly historical inspection/replay;
v1 identities cannot discharge current checked nominal context or current links.
An old hash is never relabeled v2. Unknown versions still fail closed.

This deliberately migrates all definition subjects instead of implementing a
fragile mixed-domain classification based on apparent nominal reachability.
Authority-hash changes also invalidate dependent current fingerprints even when
their domain name is unchanged. Recompute those artifacts from their actual
inputs; preserve all historical campaigns and record migration separately.
The source edition and accepted source programs are unchanged.

## 2. Exact v2 definition transcript

Use the existing Decision 0027 header, field framing and canonical-type encoding.
Keep v1 component-member fields 0x50, 0x51, 0x52, 0x53 and list 0x57 unchanged in
meaning and order. Append field **0x59** containing the declaration shape below.
Include this field for every member; non-nominal definitions encode empty bytes.
For struct/enum/opaque definitions it must contain the complete shape, never an
empty default. Component list 0x58 retains symbol-sorted member order.

Hash components under `recursive-component-v2`. Derive `definition-v2` subjects
using the unchanged fields 0x60 component descriptor, 0x61 u32be member ordinal,
and 0x62 exact symbol. Keep the existing dependency-first SCC algorithm and
local-ordinal/external-descriptor references. No iterative hash fixed point.

### Shape encoding (content of member field 0x59)

All fields below use the same tag:u8, length:u32be, bytes framing. Lists use the
existing counted list representation. Strings are UTF-8; names are exactly the
resolver's accepted normalized names, not raw spelling. Ordinals are zero-based.
Reject duplicate normalized names where the language already forbids them.

| Tag | Content |
| --- | --- |
| 0x01 | UTF-8 `anvl-nominal-shape/1` |
| 0x02 | UTF-8 kind: `struct`, `enum`, or `opaque` |
| 0x03 | u32be checked generic arity |
| 0x04 | Ordered list of stored field entries (struct); ordered variant entries (enum); empty list (opaque) |

A field entry contains 0x01 u32be declaration ordinal, 0x02 normalized field name,
and 0x03 checked canonical type transcript. An enum variant entry contains 0x01
u32be declaration ordinal, 0x02 normalized variant name, 0x03 payload kind string
`unit`, `tuple` or `record`, and 0x04 ordered payload list. Unit uses an empty
list; tuple items are canonical-type transcripts; record items are field entries.
Unit, empty tuple and empty record variants remain distinct. Opaque is an explicit
kind, not a claim to know storage or permission to accept arbitrary runtime values.

Generic declaration types use canonical Parameter ordinals, not fresh inference
variables or generated instantiation names. Runtime validation substitutes checked
arguments using the retained checker catalog. Preserve field order; do not sort
fields by name, offset or constructor evaluation order. Whitespace, comments,
provenance, document versions and allocation identities are excluded.

Every nominal symbol directly present in the checked declaration signature or
shape contributes a definition dependency, even if unused by executable
expressions. Walk nested tuple/array/function/nominal argument syntax, but do not
expand referenced declarations while collecting edges. Deduplicate by exact
symbol before SCC processing. Process the resulting direct-edge graph with the
existing dependency-first SCC algorithm; dependency descriptors propagate changes
transitively. Do not store the transitive closure as each declaration's edge list.
Missing references are an
incomplete build, not an omitted dependency. The dependency descriptors supply
shape-sensitive identity while canonical types retain symbolic references.
Declaration identity describes logical types; it is not a target ABI/layout hash.

## 3. Bound validation context

Create an opaque, immutable checked nominal context at checked semantic
materialization, from the same accepted source snapshots, resolution, type graph,
authority and target configuration. It binds the v2 subjects and complete generic
declarations. It must not be constructible from an unchecked caller-supplied
symbol-to-shape map. An equivalent fully validated import path may be added only
under a separately specified decoder contract; no such public transport is added
here. Do not retain solver/worklist state as context.

Exact snapshot checks occur before semantic materialization. A stale checker or
semantic graph cannot be paired with another source merely because symbols or
subjects match. The context also binds the execution target width independently
of whether any declaration's logical identity happens to be target-sensitive.

SSA linking requires this context whenever nominal types or nominal operations
occur in any signature, block/result type, constant, constructor, projection,
pattern, allocation or call, including unreachable instructions. Context-free
primitive-only linking remains supported. A context-dependent linked program
retains the validated context; no mutable global registry or silent fallback.
Existing raw nominal fixtures must migrate through the checked path, not acquire
an unchecked metadata escape hatch. Accepted built-in Box/Option/Result/AllocError
families need their explicit checked identities/shapes; they are not exceptions
that admit any nominal value by runtime kind.

### Typed boundary values, not inferred generic provenance

Use an opaque process-local `ValidatedValue` containing the payload, a handle to
its immutable checked context, and its closed instantiated root type. The type
handle resolves nominal symbols through that context's exact v2 subjects and
preserves all generic arguments, including unused/phantom arguments. A checked
`Marker<u8>` cannot be reused as `Marker<bool>` merely because both have identical
stored fields. Box types use the same type handle; allocation ordinals establish
neither nominal identity nor generic arguments. Type information is attached at
the value boundary, not as a new tag on every primitive leaf. No global type
registry, new digest domain for instantiations or public serialized witness is
introduced. Witness handles cannot be supplied as arbitrary public integers/maps.

Only checked execution or an explicit validating construction API may create this
wrapper. Construction from untyped host data requires an explicitly requested
closed type and complete structural/context validation. It establishes that the
data is admissible as that requested type, NOT the data's historical type of
origin or the caller's authenticity. Do not silently strip an existing wrapper
and reconstruct it under a different type during argument admission. Boundary
reuse compares context and complete instantiated type before execution; existing
affine/copy rules still govern consumption. Structural validation is still
mandatory: caller-provided type labels alone are not a trusted witness.

The reference and SSA paths share this pre-execution admission boundary for
nominal-bearing inputs/results. The existing untyped RuntimeValue remains a data
representation, not evidence of generic identity. Existing raw nominal APIs must
be migrated or reject requests for typed-value reuse without this wrapper. This
is an in-memory API contract; any wire transport requires separate versioning.

## 4. Admission obligations

Before yielding a VerifiedProgram, validate all constructors/projections/patterns
and cross-function type relationships using the same context. Require exact
definition identity, nominal kind, generic arity/arguments and instantiated types.
Record construction requires every declared ordinal exactly once, with the
corresponding argument type; arbitrary source evaluation order remains permitted.
Field projection requires a valid base and declared ordinal/result type. Variant
construction/projection must match the exact variant ordinal and payload kind and
shape. Pattern projections must follow a type-correct path and the established
control-flow conditions. Unknown/incomplete metadata never means success.

Runtime input validation checks complete nested values against the retained
context: digest, kind, fields, payloads, generic instantiation and target-dependent
integer values. A valid record must not be rejected merely to close the gap.
Type mismatch and resource exhaustion must never be conflated. Nominal-bearing
input admission returns either a validated input or the following in-memory
`AdmissionError`: `ContextMismatch`, `TypeMismatch`, or `Limit(kind)` where kind
is `Nodes`, `Instantiations`, `Depth` or `CounterOverflow`. Context mismatch
includes missing, old-domain, stale-snapshot or wrong-target context. The
production linker uses the corresponding distinct validation-limit error rather
than classifying budget exhaustion as malformed SSA. Existing structural SSA
verification errors remain unchanged.

These are pre-execution API results, not language panics, resource-abort values,
successful SemanticObservations or newly invented diagnostic codes. No host IO,
allocator transcript consumption or inout mutation occurs on failure. Adapters
must propagate the distinct result; they cannot convert a limit to TypeMismatch
to retain an old return signature. A future serialized admission result needs an
explicit schema; this patch does not define a new public wire observation format.

Validation must be bounded before allocating or expanding substituted types.
Use explicit caller-supplied positive budgets for visited type/value nodes,
instantiations and depth (root depth 1). Count each requested instantiation and
each visited node, including repeated visits, in deterministic input order; charge
before work, reject checked arithmetic overflow, and do not reset per field.
Use symbolic cycle tracking rather than unbounded unfolding. No allocation cache
may alter these logical charges. Existing SemanticLimits also apply to catalog
entries/edges and encoded bytes. Implementation defaults require measurement;
this patch does not silently approve arbitrary numeric thresholds.

Check the fixed-size context/target token before traversing values; failure wins
over later type/limit errors. Then visit arguments in parameter order and nested
children in declaration/index order. Before inspecting a node or performing an
instantiation, check the applicable counters in order: counter overflow, depth,
nodes, instantiations. Charge before that work. The first encountered failure
ends admission; there is no unbounded second traversal to discover a supposedly
more informative type error. Therefore a mismatch hidden beyond exhausted fuel
returns Limit, while a mismatch found earlier returns TypeMismatch. An exactly
sufficient budget succeeds. Recursive declaration traversal tracks symbolic
states; finite runtime trees are visited without treating a repeated declaration
as proof that the remaining payload is valid. No nominal execution starts before
the complete input vector is admitted.

## 5. Required TDD and migration evidence

Before implementation, preserve failing tests for changed field type/name/count/
order, enum payload kinds/ordinals, generic arity, referenced-type changes, stale
contexts and old-domain substitution. Positive metamorphic controls: whitespace,
comments and deterministic input permutations that do not change declaration
meaning. Nominal renames remain distinct under Decision 0027.

Test direct and mutual recursion with deterministic declaration ordering, generic
substitution boundaries, wrong target, and budget exhaustion before large
allocation. Independently encode fixed transcript vectors rather than deriving
expected bytes with the production encoder. Mutate constructors/projections/calls
and runtime values; retain valid record/variant controls on both W32/W64.

Update the accepted decision registry, exact authority hashes and generated
schemas only after owner acceptance of this patch. Update every current consumer
of definition descriptors, including protocols/transactions/backends; reject
downgrades and retain historical readers as explicitly historical. This patch
does not make public nominal export or a new wire context format available.

Finally rerun affected suites, unchanged performance gates, native/Wasm consumers
and the full repository aggregate. Receipt migration records actual versions and
inputs; no historical result is relabeled as a new run. Rollback restores the
previous source-rechecking path and keeps unsupported exports closed, but cannot
claim that the known nominal boundary defect is resolved.

## Owner decision requested

Accept or revise this exact contract before changing implementation authority.
The principal cost is broad, explicit identity migration and consumer
requalification. The benefit is that a current verified program has one complete,
snapshot-bound definition of nominal types rather than unrelated partial checks.
