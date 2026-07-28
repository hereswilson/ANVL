# ANVL

ANVL (pronounced "anvil") is the AI-Native Versatile Language.

## Status

M0-000 through M0-004 are complete. The repository contains a generated
v0.4.1 authority-bootstrap bundle and dependency-free Rust bindings. It
preserves Core-0 source semantics v0.3.1 while replacing the unavailable v0.4
implementation-kit hashes through the accepted bootstrap decision.

| Authority item | v0.4.1 value |
| --- | --- |
| Specification graph | `sha256:2ca03c173916ed97719a565445a948955ed015b08e0c4590bad3474c9155831e` |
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
regeneration, fail-closed authority schemas, formatting, tests, and Clippy.

Regenerate or directly verify the authority bundle with:

```powershell
./tools/specgen.ps1
./tools/specgen.ps1 -Verify
./tools/bindgen.ps1
./tools/bindgen.ps1 -Verify
```

Rust is pinned to 1.96.0. The `anvl-spec` crate exposes the generated authority
tables that later compiler crates consume.

## Governance

- Ownership: `@hereswilson` through `.github/CODEOWNERS`.
- CI: GitHub Actions through `.github/workflows/ci.yml`.
- License: Apache-2.0.

The provider-neutral entry point for future CI is `scripts/check.ps1`.
