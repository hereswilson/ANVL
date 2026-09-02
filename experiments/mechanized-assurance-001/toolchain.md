# Pinned Lean assurance toolchain

The assurance project uses `leanprover/lean4:v4.33.1` through elan 4.2.4.
Both are test-only and neither is an ANVL runtime or Rust dependency. The exact
pin is in `lean/lean-toolchain`; `lean/lake-manifest.json` records that the Lake
project has no packages.

Official release artifacts verified before bootstrap:

| Artifact | SHA-256 |
| --- | --- |
| elan 4.2.4 Windows x86_64 zip | `fad2e980a191c15884cc1d80d170ffc5fa84f3774541020145b66d1a644c6111` |
| elan 4.2.4 Linux x86_64 tar.gz | `42b94d4244e8353142c456ec0e4ca6528fd898a6c604d4059f494e706e431f63` |
| Lean 4.33.1 Windows x86_64 tar.zst | `f63029c0e1e6daed0f4807481b6fcd8f8b77fbce6d63f205c7f9191072387a7a` |
| Lean 4.33.1 Linux x86_64 tar.zst | `890afd185370f85666025b883914ab4f4b339136f8c96167b69cfb62aecaf235` |

After installing elan from its verified archive, install the exact toolchain
with `elan toolchain install leanprover/lean4:v4.33.1`. Run the focused check
from the repository root with
`python experiments/mechanized-assurance-001/test_mechanization.py`.

The recorded WSL reproduction copied the experiment without `.lake`, put the
installed toolchain's `bin` directory first on `PATH`, redirected elan network
endpoints to an unreachable loopback port, and ran the same Python check. This
demonstrates cached offline execution after the one approved bootstrap; it is
not a claim that the Windows and WSL runs use different physical hardware.
