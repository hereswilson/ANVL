# Decision 0012: own a safe standard-library full-fidelity tree core

- Status: accepted
- Date: 2026-07-29
- Decision owner: hereswilson
- Core source semantics: 0.3.1, unchanged
- Authority release: 0.4.1 development candidate
- Affected rules: FST-001, FST-002, FST-004, FST-005, FST-006,
  ENG-001, ENG-002, TST-001, TST-002, TST-004, LEAN-004,
  REPRO-001

M1A-003 needs a full-fidelity immutable tree substrate before a parser can
produce grammar structure. The substrate must not silently define grammar,
recovery, semantic identity, or a permanent dependency-facing API.

## Primary-source review and bounded comparison

The comparison was performed on 2026-07-29 against Rowan 0.16.1 registry and
source metadata, the rust-analyzer syntax architecture, Microsoft Roslyn's
syntax API, and Tree-sitter's editing documentation. It evaluated only the
tree-storage and navigation layer required by M1A-003; no competing parser was
implemented because parsing is M1A-004.

| Approach | Correctness and contract fit | Runtime and memory | Security and supply chain | Portability and maintenance | Decision |
| --- | --- | --- | --- | --- | --- |
| Rowan 0.16.1 behind ANVL wrappers | Closely matches immutable green nodes, red navigation, exact token text, and path-copy replacement, but its raw `u16` kind mapping and identity behavior still require ANVL adapters | Compact mature representation and optimized cursors; uses 32-bit text sizes | MIT/Apache-2.0, Rust 1.77, four runtime dependencies (`countme`, `hashbrown`, `rustc-hash`, `text-size`); its cursor and compact allocation modules form explicit unsafe boundaries | Mature Rust implementation, but not reusable by a future ANVL self-host and more machinery than M1A-003 requires | Rejected for Stage-0; retain as behavioral and performance reference |
| Tree-sitter | Provides concrete trees, navigation, errors, and incremental sharing, but also owns generated grammar, lexing, parsing, edit ranges, and runtime behavior | Mature incremental parser with a C11 runtime | Adds FFI/runtime and a separate grammar authority at the untrusted-source boundary | Conflicts with the planned authority-driven M1A-004 parser instead of serving only as storage | Rejected |
| Safe standard-library `Arc` green tree with contextual red wrappers | Directly models generated grammar kinds, token/trivia kinds, missing/skipped leaves, exact text, opaque allocation identity, and deterministic path-copy replacement | One allocation per green node or leaf and one per materialized red wrapper; ordinary traversal is linear and replacement is proportional to depth | No new dependency and no unsafe code; preserves the existing lockfile and avoids triggering a compiler-dependency trust boundary | Small Rust surface, straightforward to reproduce in ANVL during self-hosting, and public behavior remains implementation-neutral | Selected |

Roslyn and rust-analyzer agree on the properties ANVL needs: immutable
full-fidelity green storage, exact leaf text, and a contextual navigation layer.
Tree-sitter confirms the value of retaining old trees and sharing unchanged
structure but is intentionally not selected as ANVL's parser authority.

## Frozen tree contract

ANVL exposes its own types and never exposes an implementation dependency.
Grammar nodes use the generated `SyntaxKind` registry; the only meta-node kind
is `error`. Leaves are:

- `token(TokenKind, exact_text)`, including zero-width EOF;
- `trivia(TriviaKind, exact_text)`;
- `missing(expected TokenKind)` with zero text; or
- `skipped(TokenKind, exact_text)`.

No other leaf is zero width. Normalized lexical values and semantic facts do
not enter the green tree. A node caches the checked sum of child byte widths.
The builder enforces caller-declared text, element, and open-depth limits and
does not return a partial root after invalid events or a limit failure.

A syntax node ID is opaque equality/hash identity for its green allocation.
Cloning or structurally reusing that allocation preserves the ID. Building the
same shape and text again produces a different ID. IDs are process-local and
not serializable; document version plus path or byte range locates a concrete
occurrence. Stage-0 deliberately does not content-intern equal nodes.

Replacing a node or token path-copies its ancestors into a new root and retains
the exact same green allocations for unaffected children. The old root remains
valid. Actual incremental re-lexing and parsing are later work; M1A-003 proves
the immutable edit and reuse substrate they require.

## Validation gates

M1A-003 is accepted only when:

- a focused tree suite is recorded red before implementation and green after;
- every generated grammar, token, and trivia kind participates in the tree API;
- exact reconstruction, checked widths, parent/child/sibling/token navigation,
  byte ranges, and deterministic traversal pass;
- path replacement proves old-root immutability, new-ancestor identity, and
  unchanged-child reuse;
- bounded generated trees prove panic freedom, identity separation, invariant
  rejection, and all declared resource limits;
- executable conformance claims FST-002, FST-004, FST-005, and FST-006 only;
- each conformance case carries its complete construction, edit, limit, report,
  and assertion inputs so another implementation can execute it without reading
  Stage-0 source;
- the crate remains `forbid(unsafe_code)` with no new dependency; and
- the aggregate Windows/Linux repository check remains green.
