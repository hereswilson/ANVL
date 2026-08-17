# Decision 0027: layered typed semantic graph and exact subjects

- Status: accepted
- Date: 2026-08-16
- Scope: M1C-001 semantic graph levels, exact node and recursive-definition
  identity, public source-interface fingerprints, provenance, limits, session
  reuse, inspection schemas, and bounded agent projections
- Core source semantics changed: no; this decision corrects an identity
  architecture inconsistency without changing accepted Core-0 programs
- Experiment: `semantic-graph-001`
- Owner authorization: approved by repository owner `hereswilson` on
  2026-08-16

## Outcome

Adopt a dependency-free typed semantic arena with separate complete build and
incomplete analysis results. Materialize surface and elaborated views in
M1C-001; only a complete elaborated build graph is executable. Reserve and
reject Core SSA until M1D. Keep compiler worklists, solver state, caches, and
allocation identities private.

Use SHA-256 over an application-owned typed, length-framed transcript rather
than over JSON, CBOR, or a compiler data structure. Each field has a one-byte
type tag and a big-endian unsigned 32-bit byte length. Lists also carry a
checked unsigned 32-bit item count. Ordered semantic sequences retain their
order; canonical sets sort by complete encoded element bytes. Every transcript
begins with its schema, hash domain, language edition, semantic schema, exact
rule-set hash, and exact semantic-configuration hash. Integers encode
signedness, width, and fixed-width big-endian value bytes; `usize` additionally
binds target width; floats encode exact IEEE bits; characters encode scalar
value; and text encodes UTF-8 semantic value bytes.

Every digest is carried in a fail-closed `DigestDescriptor` containing schema,
domain, algorithm, and lowercase hexadecimal digest. SHA-256 is the only v1
algorithm. Unknown schema versions, domains, algorithms, or malformed digests
cannot discharge identity. A future algorithm transition requires a separate
decision and may temporarily carry two fully qualified descriptors; bare
digest bytes are never compared across algorithms or domains.

### V1 transcript registry

The following registry freezes the application-owned v1 byte transcript. A
field is `tag:u8 || byte_length:u32be || value`; a list value is
`item_count:u32be` followed by each item as a tag `0x00` field. An embedded
digest descriptor is the four strings `schema`, `domain`, `algorithm`, and
`digest`, each as `byte_length:u32be || UTF-8 bytes`, in that order. Every hash
transcript begins with fields `0x01` hash schema, `0x02` domain, `0x03`
edition, `0x04` semantic schema, `0x05` rule-set descriptor, and `0x06`
semantic-configuration descriptor.

Canonical types use nested typed fields, never inspection JSON. Field `0x01`
is the form. Primitive adds `0x02` name; nominal adds `0x02` symbol and list
`0x03` arguments; tuple adds list `0x03` elements; array adds `0x02` element
and `0x03` `u64be` length; function adds list `0x02` parameters, `0x03`
result, and list `0x04` effects; type parameter adds `0x02` `u32be` ordinal.
A function parameter has `0x01` access mode and `0x02` canonical type.

A node uses `0x40` kind, `0x41` canonical type, list `0x42` closed effects,
`0x43` value category, `0x44` access transition, `0x45` resolved symbol or
empty bytes, one property field, then list `0x48` ordered child descriptors.
Property tags are `0x46` none, `0x47` UTF-8 text, `0x49` boolean byte,
`0x4a` integer, `0x4b` float, and `0x4c` Unicode scalar as `u32be`. Integer
content uses `0x01` signedness byte, `0x02` `u16be` width, `0x03` empty or
explicit `u16be` target width, and `0x04` fixed-width big-endian value bytes.
Float content uses `0x01` width byte and `0x02` exact big-endian IEEE bits.

A recursive-component member uses `0x50` symbol, `0x51` declaration kind,
`0x52` canonical signature, `0x53` root-node descriptor, and list `0x57`
dependencies. A dependency uses `0x54` `local` plus `0x55` `u32be` ordinal,
or `0x54` `external` plus `0x56` exact definition descriptor. The component
uses list `0x58` members. A definition subject uses `0x60` component
descriptor, `0x61` `u32be` ordinal, and `0x62` exact symbol.

The source-interface transcript uses `0x10` interface class and list `0x11`
entries. Each entry uses
`0x20` public name, `0x21` target symbol, `0x22` declaration kind, `0x23`
`u32be` generic arity, `0x24` canonical type, `0x25` public shape, `0x26`
constant value, and list `0x27` ordered contracts. Entries and canonical sets
sort by their complete encoded bytes; semantically ordered lists retain order.

## Exact identity and recursion

An exact declaration subject binds the transcript schema, edition, authority
hashes, exact TSG-005 symbol identifier, declaration kind, canonical checked
signature and body facts, and dependency subjects. Rename, move, declaration
kind, package, or generic-arity changes therefore create a new exact subject.
Structurally equal nominal declarations remain distinct.

This supersedes Decision 0020's overbroad sentence that a rename changes only
discovery metadata. A separately validated `SuccessorEvidence` may relate an
exact predecessor and successor and may carry a separately checked
compatibility or migration judgment. It does not assert exact equality,
compatibility, authority, or behavioral equivalence. A future name-erased
digest, if evidence justifies one, is a similarity signal only.

For recursive definitions:

1. build the exact definition-dependency graph under explicit limits;
2. compute strongly connected components and process the condensation graph
   dependency-first;
3. sort component members by exact TSG-005 symbol identifier;
4. encode references within a component as checked local ordinals and external
   references as exact definition descriptors;
5. hash the component transcript, then derive each member subject from the
   component descriptor, local ordinal, and symbol identifier.

Allocation order and map iteration never affect identity. V1 introduces no
iterative neighbor hashing, persistent UUID, or general graph canonization.

## Graph and provenance boundary

The production boundary is a validated Rust typed arena with a closed semantic
kind registry and checked indexes. Every executable expression records its
canonical type, closed effects, value category, access transition, resolved
identity where applicable, ordered children, explicit implicit operations, and
provenance. Explicit operations cover copy, move, drop, replacement drop,
checked arithmetic and indexing, Option/Result propagation, contract checks,
and allocation boundaries.

An `AnalysisGraph` may contain typed hole or error nodes and records
`complete = false`. It cannot convert to a `BuildGraph`, yield an executable
artifact, or publish exact build/interface digests. A `BuildGraph` contains
only the closed build-kind set, validates every index and root, and records
`complete = true`.

Provenance uses a bounded deduplicated arena. A source origin contains document
identity, document version, and authoritative source-byte span. A derived
origin contains an exact rule identifier, generated operation kind, and
ordered unique input-origin indexes. Provenance, coordinates, diagnostics, and
document version are excluded from semantic content hashes. This supports
explanation and derivation; it does not claim lossless reverse elaboration.

Opaque `node_id` values are process-local and nonserialized. A session may
reuse one only when semantic level, backing green allocation identity, and a
private exact context fingerprint all match. The context includes authority,
package/module instance, resolution bindings, expected type, ownership/access
entry state, and relevant callee/interface facts. M1C-001 adds no disk cache or
persistent query framework; source plus pinned authority is the fallback for
unknown or retired graph/hash versions.

## Public interface and inspection boundary

`core0-source-interface-v1` fingerprints a sorted importer-facing projection:
exported bindings and re-exports; public binding name and target symbol;
declaration kind and arity; canonical type including parameter access modes and
closed effects; public nominal stored shapes and variants; expanded public
aliases; public constant type and value; and ordered public contracts.
Function bodies and private declarations are excluded.

This is an importer semantic-checking fingerprint only. It makes no ABI,
layout, behavioral-equivalence, inlining, package, assurance, or declared
compatibility promise.

Generated JSON Schema Draft 2020-12 graph, node, digest, provenance, interface,
and completeness schemas are fail closed and use kind-specific payload
alternatives. JSON is a deterministic inspection and conformance projection,
not the hash transcript, cache representation, M1E protocol, or promised
compact transport.

## Limits, failure, and agent views

Callers supply `SemanticLimits` for source definitions, graph nodes,
child/reference edges, property bytes, provenance records and edges, SCC
members and edges, transcript bytes, decoder bytes and depth, diagnostics, and
explanation output. Arithmetic is checked. Limit exhaustion returns one
deterministic incomplete result and publishes no build graph, digest,
interface, executable artifact, or applying transaction. Representative
measurements, not the language specification, select later CLI defaults.

Tools may expose deterministic, bounded whole-graph and one-definition-closure
projections. Each projection carries exact subjects, provenance, requested
level, limits, and completeness. It exposes no solver, worklist, cache, or
M1E transaction state. M1C-003 must measure source-only versus semantic-view
correctness, rejection, context bytes, round trips, wall time, memory, and
review quality before adding similarity hashes, persistence, compression,
binary transport, or agent-specific indexes.

## Evidence and alternatives

The pre-registered comparison evaluated five representation candidates, four
hash encodings, five recursive-identity candidates, and four rename-identity
candidates against 44 frozen cases and 20 mutations. The selected combination
was the only representation hard-pass. A separately written model enumerated
530 directed graphs and 3,106 input permutations. Its framing probe found 18
raw-concatenation ambiguities and no typed-framing collisions across the 49
tested pairs. Forty-eight primary, official, archival, and local sources cover
twelve research strata with 24 contrary findings.

Source-only rechecking remains the fallback but is insufficient as the only
M1C representation. A monolithic compiler snapshot or fully public compiler
graph leaks private state and couples identity to implementation. An
interface-only graph cannot execute expressions. JSON and deterministic CBOR
remain possible transports but do not define semantic identity. Persistent
UUIDs and name-insensitive exact identity conflict with Core-0 nominal and
reproducibility requirements. Persistent caches, interning, compression,
query frameworks, signatures, alternate digests, ABI/layout hashes, and
protocol payloads remain deferred.

The experiment is executable architecture evidence, not a cryptographic
proof, formal semantics, production benchmark, security proof, human study, or
adoption claim. Production tests, mutation/metamorphic checks, independent
encoding, measurements, and Windows plus locked/offline Linux replay remain
required before M1C-001 completes.

## Migration, rollback, and reopen triggers

Digest domain, graph/schema level, and interface class version independently.
Rollback removes public graph projection, interface persistence, and successor
records while retaining source, syntax, resolution, type, ownership, access,
effect, contract, and resource validators plus full source rechecking. Because
M1C-001 creates no persistent cache, package, ABI, or protocol dependency, that
rollback does not reinterpret Core-0 source.

Reopen this decision when the direct interpreter needs compiler-private state;
a valid recursive component cannot be represented within deterministic limits;
an independent encoder disagrees on a transcript or subject; public/private
changes invalidate the interface incorrectly; M1C-003 shows no measurable
correctness or workflow benefit; representative measurements justify a
different encoding or cache; security review finds substitution, downgrade,
collision-domain, decoder, provenance, or authority confusion; or a simpler
design passes every frozen and production requirement.
