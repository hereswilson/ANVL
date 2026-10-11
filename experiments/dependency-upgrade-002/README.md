# Rust 1.99.0 and Wasmtime 48.0.5 maintenance

[UPGRADE-002](../../tasks/UPGRADE-002.json), October 10–11, 2026. One standalone
maintenance change from clean committed baseline `7056dd8`. No feature, algorithm,
data-layout, expected-answer or public-schema change.

| Item | Before | After |
| --- | --- | --- |
| Exact Rust toolchain | 1.96.0 | 1.99.0 |
| Wasmtime Cargo dependency | 48.0.1 resolved | =48.0.5 |
| Workspace minimum Rust | 1.96 | 1.96 |

The required runtime closure updates 28 package versions: Wasmtime/Pulley
48.0.5, Cranelift 0.135.5 and wasm tools 0.254.2 (new runtime minimum 0.254.1).
All other 117 package records are identical; no packages or release lines were
added. `cargo update --workspace --locked` passes and leaves Cargo.lock unchanged.
The deterministic SPDX inventory was regenerated through its existing tool.

Three compiler lint classes required 14 edits in 13 Rust files:
`chunks_exact_to_as_chunks` (12), `needless_borrows_for_generic_args` (1), and
`byte_char_slices` (1). Complete-chunk iteration/remainders, existing input
validation, little-endian values, closure error construction, and all seven test
delimiter bytes are preserved. No warning suppressions or new expected values.

| Validation | Baseline Windows | Updated Windows | Updated Ubuntu/WSL |
| --- | --- | --- | --- |
| Full ordinary Rust suite | 1,090 passed / 76 ignored | 1,090 passed / 76 ignored | 1,091 passed / 76 ignored |
| Formatting / strict Clippy | — | pass | pass |
| Aggregate repository gate | historical blockers probed | blocked | blocked |

Both scoreboards match every case, diagnostic, summary and native exit exactly:
**22/45 features** (20 values, one panic, one rejection; two provisional cases)
and **3/11 programs**, with zero timeouts. All 61 corpus/harness/expectation
inputs are unchanged. A PASS-to-FAIL control with an unchanged summary is detected.
Existing unsupported cases retain their failures and both harness runs exit 1.
A prior run under test/install load had one program timeout; the quiet baseline
is the comparison authority. See the [comparison transcript](scoreboard-comparison.log).

Cargo-audit 0.22.2 reports **zero vulnerabilities and warnings** against 1,296
RustSec entries at `7eebec69c352c7191b1f13eb95dd510eeca5d1de`; no ignored advisories.
The pre-upgrade findings were:

| Advisory | Affected locked package |
| --- | --- |
| [RUSTSEC-2026-0315](https://rustsec.org/advisories/RUSTSEC-2026-0315.html) | Wasmtime 48.0.1 |
| [RUSTSEC-2026-0316](https://rustsec.org/advisories/RUSTSEC-2026-0316.html) | Wasmtime 48.0.1 |
| [RUSTSEC-2026-0325](https://rustsec.org/advisories/RUSTSEC-2026-0325.html) | Wasmtime 48.0.1 |
| [RUSTSEC-2026-0326](https://rustsec.org/advisories/RUSTSEC-2026-0326.html) | Wasmtime 48.0.1 |
| [RUSTSEC-2026-0327](https://rustsec.org/advisories/RUSTSEC-2026-0327.html) | Wasmtime 48.0.1 |

The [before](baseline-audit.json) and [after](updated-audit.json) scans bind that
same database revision. Cargo audit is version-level inventory, not feature-specific
exploitability analysis or security certification; external CLI artifacts are outside it.

Both aggregate gates stop at `verified-change-001`: retained `conformance_tool`
hash stale for `tools/change-conformance.ps1`. The file is byte-identical to the
clean baseline (SHA256 `e9c02a70af63b0d59ae6a45c2c27c01e2ed098e5409ca6c8a2efd5ec73f5b359`),
while the frozen result expects `b9da914987e75adf9b2bdb2700083dc93723cf22370f32afa78973952a185fd7`.
[Baseline comparison](aggregate-blocker-baseline.log) establishes that origin;
[Windows](aggregate-windows.log) and [Ubuntu](aggregate-ubuntu.log) retain actual
gate results. Later aggregate stages are unreached. The separately probed Core SSA
source hash mismatch also predates this change; historical hashes are not rebound.

Required dashboard regeneration also reconciles pre-existing drift against the
already committed assessment plan. Its owners, feature statuses and underlying
plan were unchanged. Retained transcripts use LF and one final newline for portable
committed hashes and Git whitespace checks; raw workspace originals remain.
SPDX retains its generator's fixed creation date and binds the
new lockfile through its namespace. Ubuntu uses the existing WSL distro and a
separate Linux target cache; no remote/native-ARM qualification is claimed.
The full Rust suite ran on the mounted repository. The slow mounted-filesystem
aggregate attempt was interrupted (exit 143); the same command completed from
13,274 byte-identical files on Ubuntu's native filesystem, without rerunning the
Rust suite. The [copy verification](ubuntu-snapshot-verification.log) and
[interrupted attempt](aggregate-ubuntu-mounted-attempt.log) are retained.
The [first copy setup failure](ubuntu-copy-setup-error.log) omitted a linked,
Git-ignored generated file; it was added unchanged. The [history setup failure](ubuntu-history-setup-error.log)
required an isolated local copy of matching Git history for frozen checks.
The existing memory-model results working file had CRLF while Git stores LF.
Its committed LF bytes were restored before binding documentation hashes;
JSON values and the historical committed file are unchanged, with no frozen
hash fields rebound. The [canonical-byte check](canonical-metadata.log) is retained.

[Machine-readable results and scope](results.json), [agent record](../../evidence/agent/UPGRADE-002.json)
and [current bounded receipt](../../evidence/quality/UPGRADE-002.json) retain the
current input hashes and limits. This maintenance qualification does not close
the broader repository or release gates.
