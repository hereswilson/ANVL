# Security policy

ANVL has no supported public release yet. The repository is pre-alpha research
software and must not be treated as production, safety-critical, or certified
software.

Report a suspected vulnerability privately through GitHub's **Security** tab
using a private vulnerability report. If private reporting is unavailable,
contact repository owner `@hereswilson` through a private channel before
publishing details. Do not include secrets, exploit payloads, or sensitive user
data in a public issue.

Please include the affected revision, operating system, minimal reproduction,
expected impact, and whether the issue is already public. The project will
acknowledge receipt, reproduce and scope the report, prepare a regression test
and correction, and coordinate disclosure when a public distribution exists.

The checked-in lockfile, deterministic SPDX SBOM, configured weekly Cargo dependency
update checks, immutable CI action pins, bounded execution rules, and repository gate
reduce risk; they do not prove the absence of vulnerabilities. Independent
security review remains a release-candidate requirement where a claim needs it.

Security review includes unintended computation across compiler, parser, host,
service and package boundaries. The [research and consumer checks](experiments/process-018/security-composition.md)
and [contribution checkpoint](CONTRIBUTING.md#security-composition-review) require
explicit attacker control, trusted components, observable properties and hostile
interaction histories. A valid type, signature, digest, passing test suite or
correct compilation alone is not a complete security argument. Formal results
must state their specification, implementation correspondence and assumptions;
ANVL claims neither absence of weird machines nor end-to-end verified security.

## Security in the existing checks

Use the [three check levels](README.md#local-foundation-check). Keep private
findings and sensitive inputs out of public logs and third-party services.

**Edit.** When dependencies or trust boundaries change, follow the affected
version, features, targets and entry path through to the first possible effect.
Look up the upstream advisory and fixed versions in [RustSec](https://rustsec.org/advisories/)
or [OSV](https://osv.dev/); check [CISA KEV](https://www.cisa.gov/known-exploited-vulnerabilities-catalog)
for prioritization, not clearance. Translate the failure into a [weakness](https://cwe.mitre.org/)
and an invariant owned by the affected layer. Add a small valid neighbor and a
failure with an independently predicted reason, location or effect history.
Minimize a safe synthetic seed and retain the repair case. Never install or run
a vulnerable version to reproduce a historical example. Use focused differential
tests and bounded fuzzing where relevant; retain limits, seeds and disagreements.
Edit and Plan do not fetch advisories.

**Commit.** The shared check refreshes RustSec and audits the workspace lock
before builds, including on local slow-test reuse. Record the database revision,
lock hash, affected path, remaining uncertainty and fix or blocker in the change
review. A version match does not prove reachability. An apparently unused path
does not waive a finding. Review warnings separately. A failed or incomplete
audit blocks the check; correct the cause and repeat it.

**Milestone and release.** Run Milestone fresh. In addition to the lockfile
audit, check the deterministic SBOM and tool provenance. Review host isolation,
failure containment, recovery and resource limits on each supported target.
Run local secret scans (Gitleaks and TruffleHog, redacted, no credential
verification) and reconcile findings privately. Distinguish executed checks
from manual review and missing coverage. Bound formal claims to their models,
assumptions and correspondence to shipped bytes. Verify artifact identities,
reproduction and rollback to a trusted build; retain independent review before
release and the [bootstrap qualification requirements](spec/decisions/0046-bounded-streaming-host-and-anvl-bootstrap.md)
including convergence and diverse compilation. Use [NIST SSDF](https://csrc.nist.gov/projects/ssdf)
as review guidance, not a certification claim.

### Historical regression examples

At a parser or complexity assurance checkpoint, confirm both ignored tests
ran and passed: `parser_cost_growth` (redundant-prefix warning and clean
and recovered suffixes) and `const_edit_cost_growth` (ASCII and Unicode
omission and repair). These measure interpreter work and logical allocation,
not physical scalar decodes or a proven bound. Reuse a full bootstrap run
that included both on these inputs. Ordinary workspace tests skip them.

```sh
cargo test --release --locked -p anvl-elaborate --features cli --test bootstrap_lexer cost_growth -- --ignored --nocapture
```

These are analogies to test at ANVL boundaries, not claims of exposure or immunity.

| Upstream failure | Owner, control and remaining gap |
|---|---|
| [Go CVE-2024-34155](https://pkg.go.dev/vuln/GO-2024-3105): parser depth | [Syntax](crates/anvl-syntax/tests/parser.rs) reports incomplete analysis and P1103 on exhausted budgets. [Bootstrap](crates/anvl-elaborate/tests/bootstrap_lexer.rs) accepts 23 array layers, rejects 24 at byte end 33 and accepts repair. Different limits and diagnostics; not every recursion path. |
| [Python CVE-2020-10735](https://docs.python.org/3/library/stdtypes.html#integer-string-conversion-length-limitation): excessive work | [Front-end growth pilot](examples/bootstrap/README.md#parser-cost-pilot) distinguishes one parse from repeated prefixes with identical answers. It neither tests arbitrary-precision decimal conversion nor proves a bound. |
| [Rust CVE-2024-24576](https://blog.rust-lang.org/2024/04/09/cve-2024-24576/): argument boundaries | [Host tests](crates/anvl-host/tests/log_cli_program.rs) check exact typed options and rejection before input selection. [Runner checks](tools/runner-check.tests.ps1) reject changed argv records. Neither proves Windows batch quoting. |
| [Cargo CVE-2023-38497](https://blog.rust-lang.org/2023/08/03/cve-2023-38497/): cache permissions | [Native session](crates/anvl-native/src/shared/native/codegen/session.rs) `session_changed_body_misses_and_corrupt_hit_fails_closed` checks a miss, corrupt reuse under verification and recovery. Filesystem permissions require separate review. |
| [Wasmtime CVE-2023-26489](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-ff4p-7xrq-q5r8): address bounds | [Native arrays](crates/anvl-native/src/shared/native/codegen/array_tests.rs) `nested_rows_preserve_snapshots_and_first_bounds_failure` checks a valid nested update and first invalid access. It does not establish Wasm sandbox or backend correctness. |
