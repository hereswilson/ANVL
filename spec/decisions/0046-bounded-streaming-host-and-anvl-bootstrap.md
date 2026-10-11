# Decision 0046: Bounded streaming host and replaceable bootstrap

- Status: accepted
- Date: 2026-09-06
- Owner: hereswilson
- Scope: LOG-001 through LOG-005; long-term implementation-language requirement

## Accepted streaming contract

The owner approved the proposal with "ok do that and then I approve of 46" after
clarifying the long-term ANVL implementation target. The approval record is
`experiments/log-cli-001/owner-approval-0046.json`.

Adopt the exact logical API, authority, observation, containment, qualification
and rollback boundaries in `experiments/log-cli-001/decision-0046.md`, SHA-256
`b7f789adfed6b8bff1601f24895e0c79ad1734ae0790786b3fe6b5a9b82fa239`.
That original proposal remains immutable historical input, including its
then-current proposed status; this decision records acceptance.

The separately named experimental `log-stream-0.1` profile permits bounded live
byte-stream read/write/flush operations over one selected input and inherited
stdout/stderr, through trusted versioned bindings. It does not widen existing
pure Wasm admission. Application parsing, validation, filtering, aggregation and
formatting remain ANVL source, not host implementation shortcuts.

Approval authorizes implementation and testing, not a claim that the profile is
implemented, safely contained, portable, production-ready or qualified. All
acceptance and enforcement requirements in the proposal remain gates. New source
syntax, stable ABI, wider memory/runtime families or Wasm projection require their
own approval. The accepted internal M3 native sequence is unchanged.

## ANVL implementation target

The long-term target is ANVL compiling ANVL, with ANVL-owned standard libraries,
runtime, compiler tooling and platform adapters written in ANVL wherever practical.
Rust is the initial bootstrap implementation, not a permanent semantic or runtime
dependency. New interfaces must be specified in terms of ANVL values, behavior,
effects and authority rather than Rust-specific layouts, traits or ownership APIs.

Migrate incrementally through existing build/bootstrap gates: retain the working
bootstrap as a comparison and recovery path until its replacement is qualified.
For each replacement, record equivalent observable behavior, failure/authority
tests, reproducible builds and relevant resource measurements. Compiler replacement
also retains stage-convergence and diverse-compilation obligations; self-hosting
alone does not establish compiler trust or justify discarding independent checks.

Every remaining Rust-owned production component must have a documented migration
dependency or justified boundary exception at the self-hosting gate. This is a
delivery requirement, not a demand to rewrite functioning bootstrap components
before ANVL can express and validate their replacements.

OS APIs, machine ABIs, required assembly stubs and external systems remain explicit
boundaries. The target does not require rewriting an OS, LLVM, third-party systems
or independent test oracles in ANVL, nor eliminating necessary foreign interfaces.
No current self-hosting, release, certification, commit or push claim follows.
