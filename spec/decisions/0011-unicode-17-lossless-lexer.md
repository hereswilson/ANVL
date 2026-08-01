# Decision 0011: pin Unicode 17 and use a single-pass lossless lexer

- Status: accepted
- Date: 2026-07-28
- Decision owner: hereswilson
- Core source semantics: 0.3.1, clarified where the earlier lexical sketch was incomplete
- Authority release: 0.4.1 development candidate
- Affected rules: SRC-003 through SRC-005, SRC-008 through SRC-011,
  LIT-001 through LIT-004, FST-001, DIA-001, TST-001, TST-002,
  TST-004, TST-006, LEAN-004, REPRO-001

M1A-002 cannot let a bootstrap implementation silently define identifier,
literal, trivia, recovery, or diagnostic behavior. This decision closes those
gaps before the implementation is accepted.

## Research pins

The lexical authority uses Unicode 17.0.0 and was checked against these
primary sources on 2026-07-28:

| Input | Version and immutable evidence |
| --- | --- |
| UAX #31, Unicode Identifiers and Syntax | revision 43, 2025-08-20; XID profile |
| UAX #15, Unicode Normalization Forms | revision 57, 2025-07-30; NFC algorithm and conformance requirement |
| UTS #39, Unicode Security Mechanisms | revision 32, 2025-09-04; confusable and mixed-script guidance |
| UTS #55, Unicode Source Code Handling | version 2, revision 5, 2024-01-29; lexical security guidance |
| `DerivedCoreProperties-17.0.0.txt` | 1,134,783 bytes; SHA-256 `24c7fed1195c482faaefd5c1e7eb821c5ee1fb6de07ecdbaa64b56a99da22c08` |
| `NormalizationTest-17.0.0.txt` | 2,827,429 bytes; SHA-256 `5019ffd530751a741900c849c0e010332f142a3612234639bd200b82138a87db` |

UAX #31 revision 44 was also available at the review date. Decision 0006 had
already frozen revision 43, and the normative XID sets used here come from the
separately hashed Unicode 17 data file, so this task does not silently replace
the annex pin. A later prose-reference update can evaluate revision 44 without
coupling it to lexer implementation.

The downloaded files were used to verify the headers, versions, sizes, and
hashes. They are not copied into the repository because the selected crates
already embed the same versioned tables; the authority retains independent
official hashes so a replacement implementation can be checked without
trusting those crates.

## Unicode implementation alternatives

| Approach | Correctness and deterministic drift | Performance and memory | Security and supply chain | Maintenance | Decision |
| --- | --- | --- | --- | --- | --- |
| Rust standard library character predicates | Does not expose XID_Start/XID_Continue or NFC; behavior would follow the bootstrap toolchain rather than ANVL authority | Fast and already linked | No dependency, but silently using the wrong profile is a security and compatibility defect | Small code, incomplete behavior | Rejected |
| Generate and vendor ANVL-specific Unicode tables | Can be exact and reproducible from official hashes | Potentially smallest tables, but requires designing and measuring compression and lookup | No runtime crate; ANVL would own data ingestion, generator, and review risk | High before bootstrap needs justify it | Deferred until bootstrap or measured dependency pressure justifies ownership |
| Pin small Unicode crates whose tables report 17.0.0 | Exact XID and NFC behavior with independent official oracles and constant version assertions | Compact lookup tables; identifier normalization allocates only the normalized identity | Lockfile checksums, compatible licenses, advisory review, two direct and two transitive packages | Mature APIs and least ANVL-owned semantic code | Selected |

The bootstrap syntax crate pins `unicode-ident` 1.0.24 exactly. It reports
Unicode 17.0.0, has no runtime dependencies, and is licensed
`(MIT OR Apache-2.0) AND Unicode-3.0`. It pins
`unicode-normalization` 0.1.25 exactly. It reports Unicode 17.0.0, is licensed
`MIT OR Apache-2.0`, and directly depends on `tinyvec` 1.12.0, which resolves
`tinyvec_macros` 0.1.1. Both transitive crates are available under
Apache-2.0, MIT, or Zlib terms. Cargo.lock pins these crates and registry
checksums: `unicode-ident`
`e6e4313cd5fcd3dad5cafa179702e2b244f760991f45397d14d4ebf38247da75`,
`unicode-normalization`
`5fd4f6878c9cb28d874b009da9e8d183b5abc80117c40bbd187a1fde336be6e8`,
`tinyvec` `bb4ebadaa0af04fab11ae01eb5f9fdb5f9c5b875506e210e71c07873528baa7f`,
and `tinyvec_macros`
`1f3ccbac311fea05f86f61904b462b55fb3df8837a366dfc601a0161d0532f20`.
Searches of the RustSec advisory database for both direct
package names found no package advisory on 2026-07-28; normal dependency
review remains a CI/release obligation.

## Scanner alternatives

| Approach | Losslessness, recovery, and determinism | Performance and memory | Security and supply chain | Maintenance | Decision |
| --- | --- | --- | --- | --- | --- | --- |
| Regex or generated-lexer dependency | Nested comments and malformed maximal candidates need side channels; progress depends on generator integration | Usually fast, but adds automata and may copy matched text | Adds a semantic dependency and separates security-sensitive recovery from matching | Grammar split between declarations and handwritten recovery | Rejected |
| Parser combinators | Expressive but make trivia, maximal malformed tokens, and guaranteed progress indirect | Iterator and allocation overhead is harder to bound | Adds a general parsing dependency at an untrusted-input boundary | More abstraction than the lexical grammar needs | Rejected |
| One forward byte-index scanner over validated UTF-8 | Direct byte spans, longest match, nested comments, explicit recovery, and one deterministic path | O(n), at most source-bytes-plus-EOF items, values allocated only when normalized | No lexer-framework dependency; scalar-boundary and bounded raw-byte tests cover hostile input | One implementation path and ordinary Rust tests | Selected |

The selected scanner emits one ordered stream of token and trivia items. Each
non-EOF item has a nonempty raw byte span, spans are contiguous, and their
concatenation reconstructs the accepted source. EOF is the only zero-width
item. Identifiers retain source spelling and carry NFC identity. Literal
tokens retain source spelling and carry a decoded or separator-free normalized
value only when valid.

## Security and recovery

ANVL deliberately keeps its existing stricter rule that directional controls
are rejected outside text and comments, even though UTS #55 also describes
display-aware languages that allow them. The exact rejected Bidi_Control set
is U+061C, U+200E..U+200F, U+202A..U+202E, and U+2066..U+2069.

The lexer does not issue isolated confusable warnings. UTS #39 comparisons are
most useful between names in the same symbol scope, so M1B resolution owns
mixed-script and confusable diagnostics. This avoids noisy context-free
warnings without dropping the security obligation.

Malformed lexemes remain byte-preserving items and receive stable diagnostics.
Every scanning step consumes at least one scalar or reaches EOF. A caller must
provide a maximum source-byte count; over-limit input is represented by one
error token, L1013, and `complete: false`. This provides an enforceable resource
boundary without adding an independent token limit whose upper bound is already
derived from source length.

## Validation gates

M1A-002 is accepted only when:

- the generated lexical registry and Rust bindings reproduce;
- red/green TDD covers every token/trivia class and diagnostic family;
- official-version assertions prove both Unicode crates report 17.0.0;
- bounded raw-byte generation proves deterministic output, forward progress,
  panic freedom, source reconstruction, and the linear item bound;
- executable conformance cases claim only obligations they actually exercise;
- GitHub Actions runs the aggregate check on Windows and Linux; and
- the aggregate repository check passes with dependency and evidence records.
