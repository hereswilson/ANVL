# M1F-001 overlap and assumptions dossier

Status: agent work complete; independent-person review pending. This dossier is evidence for the frozen `anvl-m1f0.1/1` subset, not a proof or certification.

## What is independently implemented

The Python model in `semantics/independent/m1f_model.py` is a dependency-free explicit abstract machine. It decodes the frozen typed programs itself and owns its value representation, environments, control flow, contracts, transcript cursors, limits, cleanup audit, and canonical projection. It neither imports nor invokes Rust and was not translated from either Rust interpreter.

The source engine and checked-SSA engine are existing Rust implementations with distinct execution paths. The M1F Rust adapter constructs their native graph and SSA inputs from the shared typed program and projects their observations. It does not calculate expected results. The Python model never consumes Rust-produced results.

The retained K04 checker separately validates a bounded capacity/allocator-balance witness. Python, source Rust, and SSA Rust each execute their own `u32::MAX + 1` capacity arithmetic. This is narrower than executing a materialized 4 GiB text value and is reported separately under approved Amendment 004.

## Deliberate overlap and correlated-failure risks

- All three implementations are interpreted against the same ANVL normative prose and authority graph. A specification error can therefore be reproduced consistently.
- They consume the same experiment-only typed corpus. The corpus is not an independent source-language parser and can encode the same mistaken assumption for every implementation.
- The same Codex session researched the designs, authored the Python model, authored or changed the Rust adapters, generated the production corpus, and investigated disagreements. Mutation diversity reduces but cannot remove that authorship correlation.
- The Rust source and SSA paths share Rust, `RuntimeValue`, `SemanticObservation`, diagnostic/runtime facilities, and parts of the source-to-SSA compiler graph. Their agreement is not independent-oracle evidence by itself.
- The adapter and `serde_json` decoder are trusted translation surfaces. A common adapter defect can cause source and SSA to receive the same wrong typed input.
- Expected observations embedded in `production-corpus.json` were produced by the Python model and then checked by Rust. Rebuilding the corpus recomputes those expectations; the frozen canonical hash and source/SSA checks prevent silent drift but do not make the expected values externally authored.
- Mutation hooks are seeded defects chosen by the implementing session. Killing all 24 shows sensitivity to those faults only; it does not estimate an unknown real-defect population.
- The generator has 16 deterministic families. It produced 256/256 valid cases, 221 unique programs after removing case IDs, 35 duplicates, no discards, and no new named semantic path beyond the fixed and holdout suite. It is bounded generation, not coverage-complete fuzzing.
- Windows and Ubuntu/WSL share the same physical machine and mounted working tree. They provide OS, Python-runtime, and Rust-target diversity, not hardware, compiler-version, author, or organization diversity.

## Trusted base and assumptions

- Authority: Decision 0036, Amendment 004, the frozen manifest/cases/holdouts/mutations/certificate hypotheses, and the ANVL v0.4.1 rules they cite.
- Python: CPython standard library behavior, integer and IEEE-754 operations used by the model, UTF-8/JSON handling, and deterministic dictionary/list construction. The measured hosts use CPython 3.13.15 on Windows and 3.12.3 on Ubuntu/WSL.
- Rust: rustc/cargo 1.96.0, the repository's source/SSA/runtime crates, and locked test-only `serde_json` 1.0.151 with `arbitrary_precision`. No M1F runtime dependency or unsafe block was added.
- Inputs are already typed, linked, finite, and within the experiment envelope. Unknown schema, malformed values, unsupported types/operations, and exhausted dimensional limits fail closed.
- Host and allocator behavior is an explicit finite transcript. There are no clocks, randomness, files, networks, ambient capabilities, schedulers, or real allocator effects in the claimed execution.
- Exact comparison covers complete return values, structured panic or resource-abort outcomes, ordered host events, ordered allocation requests/responses, and ordered entry `inout` outputs. Invalid and incomplete observations are classified but never counted as semantic agreement.
- Majority vote has no authority. Any future valid disagreement must be preserved, deterministically minimized, classified against governing authority, and resolved before the claim widens.
- K04's logical lengths are symbolic facts checked by a small checker. The artifact does not prove arbitrary allocation safety, real memory behavior, or correspondence beyond its exact capacity/balance claim.

## Covered boundary

The production comparison contains 48 fixed cases, 8 holdouts, 256 deterministic generated programs, and both sides of 8 metamorphic relations. Of 328 exact three-implementation observation matches, 316 are complete and eligible as agreement evidence; 8 invalid and 4 incomplete matches are classification evidence only. The total portfolio kills all 24 frozen mutants. A seeded U02 disagreement demonstrates deterministic, preserving reduction; no real valid three-way disagreement occurred.

Named paths cover checked arithmetic success and panic, strict and short-circuit order, both `if` paths, block/loop/break/continue/return, local shadow/read/write, tuples/arrays/records/variants/index/match/guards, read/take/inout calls, requirements/ensures/assertions, affine cleanup, host and allocation success/mismatch/exhaustion, resource abort, target width, NaN/signed zero, and transition/frame/value-depth/trace limits. Applicable combinations include host+order, host+checked arithmetic, allocation+fallibility, allocation+resource abort, call+access mode, inout+success/panic/resource abort, contract+result/abrupt exit, affine+take/guard/panic, aggregate+index/match, pointer width+input validation/capacity, and limit+complete/incomplete replay.

## Explicit exclusions and claim limits

The evidence excludes lexing, parsing, resolution, type inference, diagnostics recovery, package/module loading, protocol transport, public serialization stability, unbounded programs, optimizer transformations, native/WebAssembly lowering, physical layout, ABI, machine code, real allocation, concurrency, atomics, unsafe code, raw pointers, FFI, clocks, randomness, scheduling, locale, and text normalization beyond typed values.

It does not establish exhaustive equivalence, soundness, completeness, compiler or backend correctness, security or safety certification, production stability, performance superiority, or portability beyond the two measured host environments. Genuine review by a person or organization independent of the owner and implementing Codex session remains mandatory before M1F-001 can be complete.
