# M1C-003 bounded owner review packet

This review tests one narrow question: for the frozen tiny changes, does the
source-plus-semantic view add useful checking or explanation over source alone
that is worth its extra context? It is not a general usability or productivity
study.

Use `tools/change-review.ps1 -TaskId refactor-001` to reproduce two compact
views from ordinary private records. Both modes show the candidate source,
stage identity, validation result, exact evidence hash, capability requirement,
and bounded metrics. The semantic receipt additionally retains the exact
M1C-001 readable graph for the changed definition: checked types, effects,
value/access facts, provenance, definition subject, and node content hashes.
It remains available with `anvl change context <validation.cap>` but is not
dumped into the default human review view.

For the representative constant-folding task, the accepted candidate is:

```anvl
module task; fn main() -> u8 !{} { 3_u8 }
```

Windows measurement over all twelve tasks found a median 42-byte source-only
context versus 2,137 bytes for source plus semantics. Both modes accepted all
36 measured workflows, produced the same reference result, and needed five CLI
round trips. Median end-to-end process time was 156,362 microseconds for text
and 156,548 for semantic mode; this tiny run does not support a speed claim.

Please judge the following, optionally with a stopwatch:

1. Which view makes it easier to decide that the change is correct?
2. Does the semantic view expose a fact you would otherwise have to trust or
   reconstruct?
3. Does its extra detail hide the relevant source or increase review burden?
4. For this bounded CLI proof, should the semantic view be retained,
   simplified, or removed while keeping the local validators and source-only
   workflow?

Record only this bounded observation. Do not infer population usability,
accessibility, productivity, token efficiency, adoption, or superiority.

## Recorded outcome

Repository owner `hereswilson` approved the recommended **simplify** outcome
on 2026-08-16. For these tiny tasks, source was sufficient to understand the
change and the raw semantic graph imposed disproportionate review context. The
implementation therefore keeps the exact graph as hashed machine evidence and
shows source, acceptance, observed value, evidence identity/size, semantic-node
and runtime-transition counts, and required capability in the default compact
review. This is one bounded owner observation, not a usability study.
