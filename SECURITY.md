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

The checked-in lockfile, deterministic SPDX SBOM, weekly Cargo dependency
updates, immutable CI action pins, bounded execution rules, and repository gate
reduce risk; they do not prove the absence of vulnerabilities. Independent
security review remains a release-candidate requirement where a claim needs it.
