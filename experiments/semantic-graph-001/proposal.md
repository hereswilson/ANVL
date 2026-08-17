# M1C-001 owner proposal: layered typed semantic graph and exact subjects

Status: proposed; repository-owner approval required before authority or
production semantics change.

## Proposed decision

Adopt the ten owner-variable selections recorded in `results.json`:

1. exact declaration subjects are name-bound and nominally safe; rename or move
   creates a new subject, and explicit successor evidence carries intended
   lineage;
2. semantic hashes use a versioned typed length-framed transcript and a
   domain/algorithm-qualified descriptor, independent of transport;
3. recursion uses symbol-sorted SCC components with local ordinal references;
4. one validated typed arena provides separate build and analysis results plus
   surface and elaborated projections;
5. generated JSON schemas fail closed but do not define hash bytes, caches, or
   the later protocol;
6. `core0-source-interface-v1` hashes only the governed importer-facing public
   projection, not private or function-body implementation;
7. session IDs and cache keys remain private and source rechecking remains the
   fallback;
8. a bounded provenance arena preserves source and derived origins without
   claiming reversible elaboration;
9. explicit checked limits fail without publishing a partial build graph; and
10. agents receive bounded complete semantic projections, while similarity
    hashes, persistence, compression, and agent-specific indexes wait for
    measured M1C-003 evidence.

## Authority correction

Decision 0020's sentence “A rename changes discovery metadata, not exact
content” is too broad for Core-0. TSG-004 requires resolved symbols in semantic
content, TSG-005 changes a symbol on rename/move, and two structurally equal
nominal declarations must remain distinct. The replacement rule is:

> A rename or move preserves neither symbol identity nor the exact declaration
> subject. A validated successor record may preserve intended lineage and may
> carry separately checked compatibility or migration evidence. A name-erased
> structural digest, if ever added, is only a similarity signal and never exact
> identity, compatibility, succession, or authority.

This is the only proposed Core-0 semantic correction. It makes existing rules
consistent and avoids persistent hidden UUIDs or general graph-canonization.

## Why this candidate

The layered arena is the only representation candidate to cover all 44 frozen
requirements. A raw concatenation produced 18 ambiguities in an independent
49-pair framing probe; typed framing produced none. The main model detected all
20 seeded mutations. A separately written model enumerated 530 directed graphs
and 3,106 input permutations with stable SCC representations, distinct equal
nominals, rename-sensitive exact subjects, and correct public/private interface
invalidation.

The proposal adds no serialization dependency, disk cache, persistent UUID,
general graph canonizer, binary protocol, ABI, package identity, or agent
authority. JSON and deterministic CBOR remain viable future transports.

## Approval effect

Approval authorizes an accepted Decision 0027, the narrow generated-authority
repair, and fail-first M1C-001 implementation. It does not approve M1C-002
runtime semantics, M1C-003 transaction payloads, M1D SSA, M1E protocol formats,
an ABI, a package format, a persistent cache, or an alternate hash algorithm.
