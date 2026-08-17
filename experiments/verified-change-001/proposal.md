# M1C-003 owner proposal: immutable verified-change capsules

The experiment recommends one bounded private design for Decision 0029. It is
stronger than a mutable transaction record without becoming the future M1E
protocol.

## Proposed choices

1. A change is four immutable, content-addressed artifacts: `Proposal`,
   `ValidationReceipt`, `ApprovalGrant`, and `ApplicationReceipt`. Each stage
   binds the exact hashes of every prior stage. The proposer cannot approve the
   change, and changing any candidate or receipt breaks the chain.
2. The payload combines exact versioned source edits with semantic assertions:
   diagnostic, typed-hole, or exact definition subjects; declared effects and
   capabilities; expected impact; limits; and rollback preimage. Source remains
   authoritative and no public AST/graph patch format is created.
3. Content-addressed obligation envelopes carry results from existing local
   validators; they do not replace those validators with one universal proof
   system.
4. A typed transitive capability-lineage graph explains requirements. It never
   grants them. A separate scoped approval must cover the complete positive
   delta, while unknown mappings and untrusted metadata fail closed.
5. `apply` creates a new immutable single-module workspace generation, or it
   creates no output. It never overwrites the base, so rollback is selecting the unchanged
   preimage. Multi-file live-workspace crash consistency remains M1E work.
6. The strict record encoding is compiler-private v0, disposable, and not an
   M1E JSON-RPC payload or compatibility promise.
7. Source-to-executable lowering covers only the pure frozen vertical subset
   and rejects everything else. It reuses the accepted M1C-001 identities and
   M1C-002 machine instead of adding SSA or another runtime.
8. Every frozen task runs in text-patch control and semantic-capsule modes. The
   first run publishes overhead and failures and may conclude that source-only
   is better. That outcome rolls back the common format rather than weakening
   validation or expanding the proof portfolio.

## Main tradeoffs

The proposal spends more bytes and four explicit stage types to gain stable
identity, actor separation, exact replay, and substitution resistance. It uses
immutable outputs instead of familiar in-place editing to get a truthful,
dependency-free cross-platform atomic boundary. It limits capability adapters
and lowering to what M1C can actually validate, so full lifecycle enforcement,
live workspace application, authentication, and public protocol design stay
open.

## Approval effect

Approval authorizes accepted Decision 0029, the private experiment boundary,
and fail-first M1C-003 implementation over the twelve-task corpus. It does not
approve M1E request/result schemas, JSON-RPC conformance, cryptographic identity,
packages, build/deploy adapters, SSA, ABI, caching, a general structural patch
language, live multi-file atomicity, or human/agent superiority claims.
