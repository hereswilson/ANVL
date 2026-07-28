# ANSL

ANSL is the working name for the AI-Native Safe Systems Language.

## Status

M0-000 through M0-003 are complete. The repository contains a generated
v0.4.1 authority-bootstrap bundle and dependency-free Rust bindings. It
preserves Core-0 source semantics v0.3.1 while replacing the unavailable v0.4
implementation-kit hashes through the accepted bootstrap decision.

| Authority item | v0.4.1 value |
| --- | --- |
| Specification graph | `sha256:0e779918a038288e4283841cc87175d2ceefc2063d1961f72da181f41836731a` |
| Rule set | `sha256:81d9363920289c5f58fffe4232d8c2417af9fe5ba1eae026b6b45644337da441` |
| Semantic configuration | `sha256:df80ec66cffa6a6a0889483f75b7cfaed8139a24d5b560e90064edee7fcd6402` |

Authority root: `spec/spec-graph.json`. The graph records its known bootstrap
limits; executable obligations remain unimplemented until their milestones.

## Local foundation check

```powershell
./scripts/check.ps1
```

`scripts/check.ps1` verifies byte-for-byte specification and Rust-binding
regeneration, fail-closed authority schemas, formatting, tests, and Clippy.

Regenerate or directly verify the authority bundle with:

```powershell
./tools/specgen.ps1
./tools/specgen.ps1 -Verify
./tools/bindgen.ps1
./tools/bindgen.ps1 -Verify
```

Rust is pinned to 1.96.0. The `ansl-spec` crate exposes the generated authority
tables that later compiler crates consume.

## Governance

- Ownership: `@hereswilson` through `.github/CODEOWNERS`.
- CI: GitHub Actions through `.github/workflows/ci.yml`.
- License: Apache-2.0.

The provider-neutral entry point for future CI is `scripts/check.ps1`.
