# Decision 0006: stage verification gates by risk

- Status: accepted
- Date: 2026-07-28
- Decision owner: repository owner
- Core source semantics: 0.3.1, unchanged
- Authority release: 0.4.1 development candidate
- Affected rules: AGENT-009, AGENT-013, AGENT-SEC-003, SRC-003,
  SRC-005, LIT-001, FST-001, DIA-001, TST-001, TST-002, TST-004,
  TST-006, LEAN-004, REPRO-001

The guide already requires research, portability, fuzzing, diagnostic
conformance, performance evidence, dependency provenance, and release
provenance. Those requirements need milestone triggers so they are neither
forgotten nor imposed before they provide evidence.

## Research and authority policy

External research is required only when a task depends on an unresolved,
versioned, security-sensitive, or platform-specific external fact. The task
records primary sources, exact versions or access dates, the accepted decision,
rejected alternatives when material, and the conformance evidence that will
detect drift. Research informs an authority decision; it does not silently
define language behavior.

The M1 lexical review uses these primary sources:

| Source | Pin | Use |
| --- | --- | --- |
| Unicode Standard Annex #31, Unicode Identifiers and Syntax | Unicode 17.0.0, revision 43, 2025-08-20, https://www.unicode.org/reports/tr31/tr31-43.html | XID_Start/XID_Continue profile and identifier versioning |
| Unicode Standard Annex #15, Unicode Normalization Forms | Unicode 17.0.0, revision 57, 2025-07-30, https://www.unicode.org/reports/tr15/tr15-57.html | NFC and the official NormalizationTest.txt conformance oracle |
| Unicode Technical Standard #39, Unicode Security Mechanisms | Unicode 17.0.0, revision 32, 2025-09-04, https://www.unicode.org/reports/tr39/tr39-32.html | Identifier security and confusable data |
| Unicode Technical Standard #55, Unicode Source Code Handling | version 2, revision 5, 2024-01-29, https://www.unicode.org/reports/tr55/tr55-5.html | Lexically aware source-security diagnostics |
| Rust Compiler Development Guide, UI tests | accessed 2026-07-28, https://rustc-dev-guide.rust-lang.org/tests/ui.html | Non-normative diagnostic test precedent |
| Rust Fuzz Book, Structure-Aware Fuzzing | accessed 2026-07-28, https://rust-fuzz.github.io/book/cargo-fuzz/structure-aware-fuzzing.html | Non-normative fuzzing strategy precedent |
| SLSA provenance specification | version 1.2, accessed 2026-07-28, https://slsa.dev/spec/v1.2/provenance | First public binary-release provenance gate |

## Staged gates

### Before M1A-002 implementation is accepted

- Lexical authority must pin Unicode 17.0.0 and the exact identifier profile,
  NFC behavior, official imported data versions, and hashes. A future Unicode
  upgrade is a governed language-compatibility change because identifier sets
  may grow.
- Authority must define documentation-comment spellings, complete literal and
  escape grammar, token/trivia kinds, malformed-lexeme recovery, and stable
  lexical diagnostics. The implementation may not choose these silently.
- CI must run the repository check on Windows and Linux. Other hosts are added
  only when ANVL declares support for them.
- The lexer must have TDD cases plus a bounded raw-byte fuzz check for progress,
  panic freedom, deterministic output, byte-lossless reconstruction, and
  resource limits. Every reproducible failure is minimized and committed as a
  regression case with its seed or bytes.
- Machine diagnostic code, severity, primary cause, and byte span are normative.
  Human rendering snapshots begin when a renderer exists and remain
  non-normative prose checks.

### At M1A exit

- Attach grammar and semantic-path coverage, formatter round-trip/idempotence
  results, and representative lexer/parser time and peak-memory baselines.
- Run the adversarial corpus on every declared host. Add macOS only if it is a
  declared supported host; otherwise exercise it at the first release-candidate
  portability gate.

### When the first third-party compiler dependency is proposed

- Record its source, pinned version, license, advisory status, transitive
  dependencies, and any embedded standard-data version. Preserve the lockfile.
  A dependency that determines language semantics must prove the same pinned
  standard version as the ANVL authority.

### At the first public binary release

- Publish artifact hashes and SLSA-compatible provenance from the pinned
  source, toolchain, lockfile, target, and workflow. Continuous external
  fuzzing and broader release matrices are considered then, based on a stable
  public compiler surface.

OSS-Fuzz integration, mutation testing on every change, macOS on every current
commit, and release attestations before binaries exist are deliberately
deferred. Bounded local/CI fuzzing, deterministic regression replay, two-host
CI, and the existing independent-review rules cover the present M1 risk.
