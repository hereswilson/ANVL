# ANVL

ANVL (pronounced "anvil") is the AI-Native Versatile Language.

## Status

M0 (spec authority) is complete: M0-000 through M0-006 pass the repository's
executable exit gate. The repository contains a generated v0.4.1
authority-bootstrap bundle, dependency-free Rust bindings and command runner,
and a separately executable independent-semantics skeleton. It preserves
Core-0 source semantics v0.3.1 while replacing the unavailable v0.4
implementation-kit hashes through the accepted bootstrap decision.

| Authority item | v0.4.1 value |
| --- | --- |
| Specification graph | `sha256:51ea6c6c93c613f2ab5134c0a7a4b241459b174dc86b89d6ab755863b03be1bb` |
| Rule set | `sha256:4f23bcf8483b4ab46f036e7ad1dcf17305b77964d1c6148a850b0ae863c97afb` |
| Semantic configuration | `sha256:de365321cf8a95db0ee352e3b4201272ce7483e781dc95cb98459d1fe1e8af23` |

Authority root: `spec/spec-graph.json`. The generated
`spec/rule-coverage.json` report records 270/270 rules with registered,
implementation-neutral obligations. Stage-0 coverage is tracked separately in
`conformance/implementations/stage0.json`; M1A-004 currently claims 26/270
obligations through 28 executable source, lexer, tree, and parser cases.

## Local foundation check

```powershell
./scripts/check.ps1
```

`scripts/check.ps1` verifies byte-for-byte specification and Rust-binding
regeneration, fail-closed authority schemas, deterministic runner and
independent-model behavior, per-implementation conformance claims, derived
status freshness, formatting, tests, Clippy, and the task/evidence chain.

Regenerate or directly verify the authority bundle with:

```powershell
./tools/specgen.ps1
./tools/specgen.ps1 -Verify
./tools/bindgen.ps1
./tools/bindgen.ps1 -Verify
```

Rust is pinned to 1.96.0. The `anvl-spec` crate exposes the generated authority
tables that later compiler crates consume.

## Deterministic command runner

`anvl-runner` executes one absolute program path without a shell. It clears the
inherited environment, accepts explicit `--env NAME=VALUE` entries, closes
stdin, bounds runtime and captured output, and emits a versioned JSON envelope.

```text
anvl-runner [--cwd PATH] [--env NAME=VALUE] [--timeout-ms N] [--max-output-bytes N] [--schema-version 0.4.1] -- ABSOLUTE_PROGRAM [ARG ...]
```

The runner propagates a completed child's exit code. Its own stable failures
use `2` for invalid invocation, `124` for timeout, `125` for output limit, and
`126` for spawn or internal runner failure. Output bytes are preserved as
base64 under `stdout` and `stderr`; the output limit applies independently to
each stream.

## Independent semantics

`semantics/independent/model.ps1` is a separate PowerShell execution path that
does not import Rust interpreter code. Its authority-pinned seed corpus covers
checked `i8` addition and `Overflow`; its dossier records provenance,
assumptions, and implementation overlap. This establishes M0-006 but does not
claim Core-0 conformance: M1F still requires agreement with the future primary
and SSA interpreters plus independent acceptance of the dossier.

M1A-001 through M1A-004 are complete in `anvl-syntax`: raw-source validation and
coordinates now feed a lossless Unicode 17 lexer with nested and documentation
comments, normalized identifiers and literals, stable recovery diagnostics,
and declared limits. A safe, immutable, full-fidelity green tree adds stable
process-local allocation identity, parent/range/sibling navigation, and bounded
path-copy replacement. The complete EBNF parser adds precedence tiers,
contextual nested-generic close, control-head disambiguation, and deterministic
bounded recovery. Source, lexer, tree, and parser conformance runners cover 28
cases; the next guide task is M1A-005.

## Governance

- Ownership: `@hereswilson` through `.github/CODEOWNERS`.
- CI: GitHub Actions through `.github/workflows/ci.yml`.
- License: Apache-2.0.
- Development: observable behavior uses recorded red-green TDD; authority and
  infrastructure use declared validation-first evidence.

The provider-neutral entry point for future CI is `scripts/check.ps1`.
