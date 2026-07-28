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
| Specification graph | `sha256:8f1ead0c8c0a8887469b0ab5abdee64ae9b47434c8e541db481c16b7e4a1e651` |
| Rule set | `sha256:583ccd6b995156e3c5d517f1937ada5440e9325ebfbc4e16a22099a9fff8370a` |
| Semantic configuration | `sha256:de365321cf8a95db0ee352e3b4201272ce7483e781dc95cb98459d1fe1e8af23` |

Authority root: `spec/spec-graph.json`. The graph records its known bootstrap
limits; executable obligations remain unimplemented until their milestones.
The generated `spec/rule-coverage.json` report currently records 249/249 rules
with registered obligations and 0/249 obligations implemented.

## Local foundation check

```powershell
./scripts/check.ps1
```

`scripts/check.ps1` verifies byte-for-byte specification and Rust-binding
regeneration, fail-closed authority schemas, deterministic runner and
independent-model behavior, formatting, tests, Clippy, and the complete M0
task/evidence chain.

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

The next guide task is M1A-001: implement the UTF-8 byte source model, line
mapping, and invalid-byte diagnostic.

## Governance

- Ownership: `@hereswilson` through `.github/CODEOWNERS`.
- CI: GitHub Actions through `.github/workflows/ci.yml`.
- License: Apache-2.0.

The provider-neutral entry point for future CI is `scripts/check.ps1`.
