# Applied-ID representation experiment — before collection

Five fresh release-optimized stdlib-only processes at 0, 1024 and 65536 entries,
fixed order per repetition. Use `BTreeSet<String>`, as in `Service.applied`, with
distinct 71-byte `sha256:`-prefixed hex strings. These are synthetic keys, not
approved proposals or real cryptographic digest values. Never invoke compiler
approval or mutate a source document in this probe.

Signal readiness before allocation and signal exact retained count/payload bytes
after allocation. Keep the set live while the parent samples OS process counters,
then verify its count again before exit. Parent requires clean exit and applies
a 20-second child deadline. Reuse the memory counter reader and OS distinctions
from measurement-plan.md. Preserve every sample, binary/script hashes and
toolchain identity; do not optimize or tune caps from a single run.

This measures actual allocation of the current representation, including allocator
and process effects. It does not measure whole-service working set, proposal
construction/validation cost, 65536 actual commits, durable replay or approval
throughput. Real service tests separately exercise successful commits and cap
exhaustion. Both kinds of evidence are required; neither substitutes for the other.
