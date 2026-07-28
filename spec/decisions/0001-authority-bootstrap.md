# Decision 0001: bootstrap the v0.4.1 authority bundle

- Status: accepted
- Date: 2026-07-27
- Decision owner: repository owner
- Core source semantics: 0.3.1, unchanged
- Authority release: 0.4.1

The v0.4 human guide is present, but the companion v0.4 implementation kit and
the bytes matching its declared hashes are unavailable. Reconstructed files
must not impersonate that missing release.

Version 0.4.1 therefore imports the frozen Core-0 rules, grammar, diagnostics,
and registry content from the v0.4 guide into a new machine-authoritative
bundle. The new graph and asset hashes supersede the unavailable v0.4 hashes.
The guide remains a pinned and mechanically checked migration rendering until a
later task generates the full human rendering from the authority graph.

No Core-0 language behavior is intentionally changed by this transition.
Where the guide supplies prose but no exact machine representation, v0.4.1
retains the prose as the normative rule text instead of inventing behavior.
