# Security across compiler and system boundaries

PROCESS-018, 2026-10-02. Research and development guidance, not a new language
contract or security certification. The owner requested that the weird-machine
idea be thought through and integrated. The practical conclusion is to preserve
specific safety and authority properties across layers and hostile interactions,
using existing qualification work. This review runs no new security experiment.

## What the research supports

A weird machine is an unintended computational model exposed by a system's
operations or state transitions. An attacker can compose existing behavior;
injecting executable code or achieving Turing completeness is not necessary.
Bratus's [original presentation](https://www.cs.dartmouth.edu/~sergey/hc/rss-hacker-research.pdf)
emphasizes composition and assumptions across layers. This motivates boundary
analysis, not a claim that every unusual computation is a vulnerability.

Finite source code does not imply finitely many possible input histories. Even
so, arbitrarily many attacks can share one repairable defect. In a genuinely
finite-state model, reachability is decidable in principle; practical state
explosion differs from undecidability. The halting problem prevents a universal
decision procedure for arbitrary unbounded programs, not proofs of particular
invariants. None of this establishes a trend from Linux CVE counts or proves
that a particular operating system must contain an exploitable weird machine.

Primary sources were inspected on 2026-10-02 in the selected scopes below.
Publication/version dates are distinct from that review date. The supplied social
post is motivation, not technical authority; the original Dartmouth PDF was
accessible at the alternate author URL above. No exhaustive literature claim.

| Source and scope | Finding and limitation | ANVL inference |
| --- | --- | --- |
| Bratus, 2009 presentation, composition and cross-layer examples, linked above | Existing operations can provide unintended computational primitives. The talk is conceptual, not a theorem about all Linux behavior. | Review composed state transitions, not only isolated functions. |
| Paykin et al., 2019, [Weird Machines as Insecure Compilation](https://arxiv.org/pdf/1911.00157), definitions, robust properties and limitations | Models attacks that expose target behavior unavailable in source contexts. Its framework can still classify intentionally insecure source behavior, such as plaintext password storage, as unexploitable. | Secure compilation and a good application security policy are separate obligations; preserving an inadequate specification is insufficient. |
| Abate et al., [Trace-Relating Compiler Correctness and Secure Compilation](https://arxiv.org/abs/1907.05320v4), ESOP 2020 abstract | Relates different source/target observations, including resource exhaustion and abstraction differences. | Specify the observation relation before comparing engines; exact internal allocation counts need not agree. This is a design lead, not an implemented ANVL proof. |
| Thibault et al., [SECOMP](https://arxiv.org/abs/2401.16277v7), CCS 2024 / revised 2025 abstract | Machine-checked secure compilation confines dynamically compromised components through explicit compartments and interfaces. | Compartmentalization is a serious alternative to trusting all linked native code. No adoption, performance comparison or equivalent ANVL guarantee follows. |
| [seL4 proof assumptions](https://sel4.systems/Verification/assumptions.html), verification scope and physical assumptions | Proofs state dependencies on initialization, low-level mechanisms and hardware; confidentiality is limited to modeled channels. | Name the trusted base, platform/configuration and excluded observations for every claim. Kernel choice or certification name alone is not evidence. |
| [SPIN manual](https://spinroot.com/spin/Man/Manual.html), simulation, exhaustive search and truncation | Exhaustive finite-model verification differs from random simulation, approximate storage and depth-limited search. | Small protocol models are candidates; report state coverage, bounds and model-to-code correspondence. Do not install a model checker for this documentation slice. |
| Ali, Smith and Locasto, 2024, [Weird Machines in Package Managers](https://www.cs.dartmouth.edu/~sws/pubs/als24.pdf), abstract and RPM dependency model | Package dependency metadata can express unexpected computation; the study is specific to its construction, not a proof that every package manager is insecure. | Future package/FORGE work must treat resolution and metadata interpretation as active, resource-consuming computation, even without install scripts. |

## Property and trust boundary

The proposed review question is: can an admitted program or attacker-controlled
input cause a forbidden observable action through a lower layer or a sequence of
otherwise legal operations? Apply it to ANVL itself and to library/application
contracts, without making all programs total or restricting intentional general
computation merely because it is expressive.

For each changed boundary, the existing task's test map records:

- **Attacker control and assumptions:** source, serialized graphs, host replies,
  linked foreign code, request ordering, retained state or build metadata. State
  what remains trusted: validators, compiler passes, runtime, launcher, OS,
  hardware, dependencies and any proof checker. Minimize privilege and shared
  mutable state where useful; do not claim a smaller trusted base without counting
  moved responsibilities and dependencies.
- **Property and observations:** exact operation/resource authorization, ordered
  committed effects, validated values, failure phase and resource bounds as
  applicable. Define which source and target observations correspond. Pure
  annotations, content hashes and valid types are not grants. Timing leakage,
  availability and confidentiality require their own models, not inference from
  memory safety or matching return values.
- **Composition and failure:** validate requests before their effects and responses
  before consumption or subsequent effects. A live response cannot be checked
  before its producing I/O occurs. Prior effects cannot generally be undone;
  retain the known committed prefix and do not invent rollback or exactly-once
  remote delivery. Cancellation and quarantine are not automatic useful recovery.
- **Input interpretation:** use the accepted grammar, version, duplicate-field,
  length, Unicode and extension rules at every consumer. Reject where that
  contract requires rejection, rather than guessing a repair. Editor recovery
  may produce diagnostics or proposals, never an executable validation bypass.
  Reuse validated representations to reduce inconsistent parsing, while retaining
  independent byte/trace oracles to challenge a shared decoder bug.

These are review obligations derived from existing authority, not new normative
ANVL semantics. Any uncovered ambiguity about public behavior, grants, retries,
recovery, ABI or stable limits still needs its existing owner decision.

Boundary checks cannot prove that a structurally valid host acknowledgement is
truthful. State which host/OS services must behave correctly; a compromised
in-process foreign library may be outside the isolation guarantee altogether.
Likewise, an authorized program can misuse its legitimate access. Application
policy, dependency review and appropriately isolated execution remain necessary.
Memory safety and a small input grammar remove attack classes, not these duties.

## Existing evidence and the gap

The [stream replay checkpoint](../log-cli-001/decoder-evidence/stream-replay-successor.json)
records typed read/write/flush admission, dependent count/padding checks, trusted
operation matching and ANVL-owned partial-write suffixes. The replay path
prevalidates a supplied finite transcript; it is not live-I/O authorization or
proof that an unbounded input stream can be prevalidated. It also retains the
reference/SSA budget distinction; a diagnostic allowance is not a product policy.

The raw [transport](../../crates/anvl-host/src/log_stream.rs) explicitly delegates
grant authentication and containment to its caller. Its fixed buffers and latched
protocol failure do not establish the complete source-to-handle boundary.
[B7's prior review](host-boundary-review.md) and the
[recovery checkpoint](../recovery-closure-001/README.md) provide scoped grant,
effect-prefix and stale-authority examples. Their dated results are not rerun here.
[B10 assurance](backend-assurance-review.md) already distinguishes model proofs,
concrete observations and missing implementation correspondence.

The gap is qualification of the composed path under a declared attacker model,
not evidence that those earlier controls are useless or broken. Current admission
checks, independent oracles, fault controls and containment remain foundations.
No whole-language soundness, full abstraction, noninterference, production
containment, vulnerability absence or end-to-end security theorem is claimed.

## Alternatives and decision criteria

| Approach | Strongest case | Limitation and disposition |
| --- | --- | --- |
| Existing validation, scoped capabilities and adversarial integration tests | Directly exercises the shipping consumer with low additional tool cost. | Finite examples miss histories and correlated mistakes. Retain now, expand at the affected boundary. |
| Explicit state model and finite exhaustive checking | Finds sequence/order defects and produces counterexamples for small protocols. | Abstraction can omit the bug; state space grows quickly. Pilot only when a concrete sequence gap remains, with faithful implementation mapping and fixed search budget. |
| Narrow mechanized invariants or translation validation | Can establish more than sampled tests for a named property. | A weak statement, unsound translation or unchecked environment invalidates the intended conclusion. Reuse the current assurance process; new tooling/proof scope retains Decision0037 gates. |
| Full secure-compilation proof or compartmentalized native design | Strong protection against explicitly modeled adversarial contexts. | Substantial semantics, backend, platform and maintenance obligations. Keep as a B7/B10 research direction before the relevant ABI/security promise, not a prerequisite for this CLI or a reason to switch backend. |

An experiment earns adoption only if it detects a predeclared plausible defect
missed by the cheaper baseline, or establishes a required stronger property with
acceptable cost. Compare validation/compile/runtime work, memory, diagnostics and
maintenance against the unchanged useful workload; no security fault can be traded
away by averaging a speed score. A surviving fault, unsupported route or incomplete
search remains a gap. No automatic limit increase or proof-framework dependency.

## Delivery routing and experiments

These are refinements of existing consumer gates, not a new feature inventory.
New trials below are **unrun**. Reuse prior controls only with verified unchanged
inputs/scope. PROCESS-018 owns research; the named delivery owners own execution.

| Existing owner and trigger | Smallest useful check and independent oracle | Deliberate fault and exit evidence |
| --- | --- | --- |
| B6/B7, F24/F30/F33; LOG-004/005 before live profile qualification | Actual source-to-dispatch-to-handle path: denied identity/grant/size/channel before calls; every accepted response respects its request; short reads are not EOF; partial writes submit only the suffix; failure stops application retries; successful exit requires stdout flush. Literal event/byte prefixes and read/write spies derive from Decision0046. | Bypass one guard, reuse an accepted prefix, or report success after failed flush. Intended assertion must fail, then restore production and replay. Qualify bounded observation retention and blocked-I/O termination/reaping on each claimed host; replay alone cannot close this row. |
| B1/B6/B10, F24/F33 and P04; next lowering/optimization/backend change | Freeze a source/target observation relation, independently expected values/effect order and explicit budget failures; include malicious admitted/raw-input attempts at the actual entry boundary. Compare only supported, defined cells. | Erase an effect guard, swap operation identity or move an effect across failure. Equivalent successful values are insufficient. Source, raw IR and final executable coverage remain separate; new formal proof work is consumer-gated. |
| B7/B10, F29/F33/P07; before a new foreign ABI or compartment claim | Named target, foreign attacker power, lifetime/unwind/re-entry and allowed-call contract; independent layout/byte checks and actual caller/callee failure observations. Compare copied mediation against a narrower faster alternative only on the same contract. | Stale handle, wrong target/schema, late callback or forbidden cross-boundary call. Contain dangerous tests; never invoke uncontrolled UB as a safety oracle. Actual OS/native enforcement and proof assumptions need separate evidence. |
| B8, F32/F34/P02/P06/P08; next service/recovery/agent-authority change | Compose stale IDs, duplicates, cancellation, close/reopen and recovery on the real protocol. Preserve grants/epochs and the recorded committed prefix. Freeze a small reachable-state model only if existing transition tests leave a concrete gap. | Replay consumed authority or reset protection during recovery; positive recovery must still work under its declared fault/fairness assumptions. Distinguish safe quarantine, resumed service and bounded exhaustion; no arbitrary-state self-stabilization claim. |
| B9, F31/F33/P05; M4/M5/M7 and first package/FORGE consumer | Malformed/ambiguous metadata, cycles, version skew, changed cache authority and build hooks under explicit grants; freeze intended graph/result and whole-resolution resource observations. Package identity is not permission or safety. | Omit cycle/work accounting or reuse a cached permission after revocation. Record bounded resolution, denied side effects and clean-build provenance; ordinary metadata must not acquire ambient build authority. No current FORGE implementation or new language restriction. |

For a new campaign, preregister the concrete cases/generator, routes, seeds if
used, state/depth/work/output/time budgets, non-pass classifications and stop
conditions in the consumer's existing plan before execution. Do not select one
universal numeric cap or call bounded search an unbounded proof. Retain minimized
counterexamples and classified faults, not just aggregate test counts.

AI can help propose models, mutations, counterexamples and minimized tests. Its
candidate must not control the specification, trusted checker, expected answer
or permission policy. Proof/build inputs can themselves execute code; reuse the
existing isolation and proof-quality rules. Agent assistance or matching engines
with shared infrastructure is not independent-person review.

The [agent-engineering follow-through](agent-engineering.md) applies this boundary
to inter-agent text, lossy memory, tool/browser fallback and tracing. Validate
structured data without interpreting it as new authority; bind approvals to the
actual current operation. Test stale permissions across memory/cache/recovery and
secret disclosure across telemetry/restoration. Sanitization, typed messages and
service separation do not prove injection resistance or erase the trusted base.

## Integration and validation boundary

[Contribution policy](../../CONTRIBUTING.md#security-composition-review) owns the
reusable checkpoint. [The feature audit](../../research/feature-design-evidence-audit-2026.md#security-composition-follow-through)
routes this review to existing batches; [the CLI plan](../log-cli-001/plan.md)
owns immediate delivery order. [Validation](security-composition-validation.json)
records this documentation slice. Support labels, alpha acceptance denominators,
accepted decisions, historical experiments and RELEASE-001 are unchanged.

This integration is complete when links, owner routes, metadata and the reviewed
documentation cascade validate. That does not complete any trial above, LOG-004,
LOG-005, the broader PROCESS-018 task or the blocked application goal. No compiler
rewrite, dependency, new grant, semantics amendment, commit or push is included.
