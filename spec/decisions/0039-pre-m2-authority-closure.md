# Decision 0039: Pre-M2 authority closure

- Status: accepted
- Date: 2026-09-02
- Owner: hereswilson
- Milestone: M1-CLOSE-001

## Context and evidence

The pre-M2 reconciliation found four unclaimed M1 obligations. `NAM-005`
conflicted with Decision 0038's accidental shadowing boundary; `SER-002` was
assigned to M1D despite Decision 0027 deferring compact transport; `AGT-002`
used optional `MAY` language but was generated as an M1E requirement; and
`AGT-003` lacked an explicit syntactic-category result.

The naming choice was checked against the Rust Reference's permissive scopes,
Go's declaration and scope rules, and Zig's rejection of shadowing. Those
languages demonstrate legitimate alternatives rather than a universal
consensus. ANVL keeps the stricter rule because unambiguous active paths are a
better fit for structural agent edits, review, and an affine ownership model;
the existing implementation had only demonstrated Copy-scalar shadowing.

RFC 8949 shows that deterministic CBOR requires application-profile choices
beyond choosing CBOR, including preferred serialization, map ordering, and
protocol restrictions. Without a compiler-cache or package-transport consumer,
fixing those choices in M1 would be speculative and would contradict the
earlier deferral.

Primary sources:

- <https://doc.rust-lang.org/reference/names/scopes.html>
- <https://go.dev/ref/spec>
- <https://ziglang.org/documentation/0.12.1/#Shadowing>
- <https://www.rfc-editor.org/rfc/rfc8949.html>

## Decision

1. `NAM-005` remains authoritative. A new local whose normalized name is
   already visible on its active lexical path is rejected with `N2002`.
   Decision 0038 is corrected to use distinct local names; separate match arms
   remain independent scopes.
2. `SER-002` moves to `M4+`, no earlier than the first concrete compiler-cache
   or package-transport consumer. JSON and its exact schemas remain sufficient
   for M1 and M2. This is scheduling, not removal of the CBOR obligation.
3. `AGT-002` is classified `optional` and cannot block a milestone. It may be
   promoted only after a frozen editor/agent corpus demonstrates useful,
   bounded, non-rejecting prefix analysis.
4. The protocol advances from 0.4.0 to 0.4.1. `anvl/hole/complete` advances to
   method version 2 and result schema `anvl-hole-complete-result/2`, adding the
   required deterministic `valid_next_syntactic_categories` field. The current
   sealed-hole endpoint returns exactly `["expression"]`, retains the exact
   expected type, and retains individually build-checked candidates. Version 1
   is superseded rather than silently reinterpreted.

## Tradeoffs and alternatives

Allowing Rust-style shadowing would make type-refinement idioms shorter, but it
would add binding ambiguity for humans and agents and require unproven affine
cleanup semantics. Distinct local names are more verbose but safer at the
current language frontier.

Implementing CBOR now would provide a compact format sooner, but it would freeze
normalization, tag, numeric, and ordering policy without a measured consumer.
Deferral preserves the requirement while avoiding unused code and premature
compatibility promises.

Mandating sealed-prefix analysis would create an M1 feature from explicitly
optional language. Keeping it optional preserves experimentation without
weakening typed holes, parser recovery, diagnostics, or complete builds.

Adding the completion field in place would be smaller, but clients could not
distinguish the old and new contracts. A protocol and method-version increment
costs fixture and schema updates while making compatibility explicit at the
cheapest point, before a public compatibility promise.

## Migration, rollback, and reopen triggers

Existing internal protocol clients must negotiate 0.4.1 and consume hole
completion method version 2. Rollback may restore protocol 0.4.0 and method v1
only before any 0.4.1 artifact is released; it must not reinterpret v2 bytes as
v1. The CBOR and prefix-analysis scheduling overrides can be removed without
changing complete-program semantics.

Reopen the naming rule if real affine implementations and human/agent studies
show a safe, materially better shadowing model. Reopen CBOR when a concrete
consumer can freeze and benchmark a complete application profile. Reopen
prefix sealing when a preregistered corpus can measure non-rejection,
usefulness, determinism, and resource bounds. Version the completion method
again if its category vocabulary or candidate contract changes incompatibly.

Repository owner `hereswilson` approved this decision on 2026-09-02.
