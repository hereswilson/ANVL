# Poly research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/poly.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-12-14 UTC. Scope: cognitive-fab/poly v1.8.0 release, snapshot 9931dc79481be0204f8f575fb17ee1d7bddab6b6 (2026-12-06), not Poly/ML. State-machine DSL and selected TypeScript compiler, reference checker and host runtime. M3/SR2/SR3 are earlier author reports, not reruns on this release.

[Source record](../records/poly.json)

## Design

Poly makes the agent-authored state transition the subject of checking and execution, leaving the host responsible for external work. State invariants alone cannot rule out repeated intents if state never changes [S1](#source-s1), [S2](#source-s2), [S36](#source-s36).

## Implementation

The compiler emits a contract, executable JavaScript and property modules. The reference explorer retains reachable states, edges and discovery parents. Translation validation compares outcomes, reasons, state and ordered intents over the checked instance [S7](#source-s7), [S8](#source-s8), [S9](#source-s9), [S10](#source-s10). A separate loader verifies the artifacts; the ledger extends SQLite transactions [S15](#source-s15), [S21](#source-s21).

## Strengths

Executable counterexamples connect a failure to its path. Boundary checks distinguish a type escape, a value outside the finite sample and an exhausted search. Selected properties with unreachable premises do not earn ordinary success [S8](#source-s8), [S11](#source-s11), [S35](#source-s35).

## Tradeoffs

Reachable configurations multiply with message orders. Even linear storage in the explicit graph can be expensive: a project example exhausted its heap with a wide amount range, but a different reported heap slowdown was retracted after isolating concurrent load. Treat both as upstream observations. Prior checks can be cached, but trust-sensitive admission does not reuse that cache [S8](#source-s8), [S19](#source-s19), [S27](#source-s27).

## Worked boundary

Suppose an irreversible request reaches its endpoint, then the worker loses the acknowledgement. Two attempts of 100 ms and one 50 ms backoff give a 250 ms modeled horizon: a 249 ms key window is too short. Even 250 ms cannot cover arbitrary downtime. The worker checks elapsed time from the first allow, and the endpoint must actually honor the key. A new emission has a new identity [S1](#source-s1), [S12](#source-s12), [S13](#source-s13), [S14](#source-s14).

## Alternatives

Compare ordinary typed handlers plus independent scenario tests, a separate finite-state model, or a checked transition language. The first avoids a second representation, the second risks model drift, the third must pay exploration and host-integration costs. A local transaction can be simpler when no external effect crosses its boundary [S15](#source-s15), [S28](#source-s28), [S36](#source-s36).

## ANVL implications

B8/F32/F34: extend the existing verified-change comparison with stale fixes and a consumer oracle. B10/F24: trial an explicit vacuity control for bounded checks. B5/B7/F27: compare recorded and externally observed effects only at an authorized retryable consumer. See research/languages/poly.md; no proposal to require a new DSL or certificate for ordinary programs [S9](#source-s9), [S11](#source-s11), [S16](#source-s16), [S18](#source-s18).

## Experiment

Unrun: compare a normal patch plus clean recheck with an anchored suggestion and replay. Keep the same user requirement and inputs. Move a line, then change a guard at its old address; reject stale application. Seed a disabled guard and a never-triggered premise. Check exact results, denial and side effects separately. Track latency, peak memory, tokens, human corrections and delivered correct tasks. Reject stale acceptance, scope expansion or cost without improvement [S17](#source-s17), [S18](#source-s18), [S28](#source-s28), [S33](#source-s33).

## AI native considerations

In the project's historical M3 study both Poly arms delivered admitted programs but neither won: each used about 3.5 times the tokens per delivery of plain TypeScript, which had zero primary failures. A strict-domain patch fixed selected saved failures; the later two-task repeat reported 0/20 runs with primary failures versus 5/20 previously. Neither demonstrates general superiority. Some commands requiring a person are excluded from MCP, not every action that can change state [S22](#source-s22), [S23](#source-s23), [S28](#source-s28), [S29](#source-s29), [S30](#source-s30), [S31](#source-s31), [S37](#source-s37).

## Open questions

Documentary review complete for the named DSL snapshot. Revisit when the grammar, admission defaults, retry-window clock, provider guarantees, kernel or study protocol changes. Actual target deduplication, memory bounds, migration support, recovery and productivity remain unqualified here [S1](#source-s1), [S2](#source-s2), [S13](#source-s13), [S27](#source-s27), [S28](#source-s28).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Lexical lets, if/else, integer operators and guarded transition handlers. Actions are not general function calls. | [S1](#source-s1), [S2](#source-s2), [S4](#source-s4), [S6](#source-s6) |
| [F02](../features/f02.md) | language | A finite inclusive for expands to guarded copies under a known upper bound; it cannot serve as an unbounded event loop. | [S2](#source-s2), [S4](#source-s4), [S7](#source-s7) |
| [F03](../features/f03.md) | language | Nominal records, enums and tagged alternatives with payload matching. An uncovered union case can be rejected before exploration. | [S1](#source-s1), [S2](#source-s2), [S5](#source-s5) |
| [F04](../features/f04.md) | language | Total finite maps use enum or zero-based range keys; the latter lower to fixed-length JSON arrays. Not arbitrary growable containers. | [S2](#source-s2), [S5](#source-s5), [S6](#source-s6) |
| [F05](../features/f05.md) | partial | String inputs have finite check domains. Machine expressions compare for equality or membership rather than offering general text processing. | [S2](#source-s2), [S4](#source-s4) |
| [F06](../features/f06.md) | partial | Integer ranges and signed quotient/remainder, with a static zero-divisor check. Host number operations do not establish exact unbounded arithmetic. | [S1](#source-s1), [S5](#source-s5), [S6](#source-s6) |
| [F07](../features/f07.md) | absent | Machine syntax has handlers but no user function values, lambda or capture construct. Embedded TypeScript is a restricted front end. | [S2](#source-s2), [S4](#source-s4), [S25](#source-s25) |
| [F08](../features/f08.md) | partial | Configuration properties quantify and aggregate over bounded groups. No general lazy sequence protocol in handler expressions. | [S2](#source-s2), [S4](#source-s4) |
| [F09](../features/f09.md) | language | Named payload arguments occur in intent/completion forms; not a general variadic function ABI. | [S2](#source-s2), [S4](#source-s4) |
| [F10](../features/f10.md) | language | A machine encapsulates state and actions; parent and child machines compose. A detached address is not field access. | [S1](#source-s1), [S2](#source-s2), [S34](#source-s34) |
| [F11](../features/f11.md) | absent | The standalone grammar has field projections and action messages, not user methods, properties or extensions. | [S2](#source-s2), [S4](#source-s4) |
| [F12](../features/f12.md) | partial | Typed action surfaces constrain messages but are not general trait implementations with conformance or coherence rules. | [S1](#source-s1), [S2](#source-s2), [S4](#source-s4) |
| [F13](../features/f13.md) | partial | The host supplies transports through runtime interfaces. This is not a machine-level dynamic type or loadable plugin ABI. | [S14](#source-s14), [S25](#source-s25) |
| [F14](../features/f14.md) | absent | Composition and signals replace subclassing in the closed machine grammar; no inheritance declaration. | [S1](#source-s1), [S2](#source-s2), [S4](#source-s4) |
| [F15](../features/f15.md) | partial | Map and address constructors take types and literals can need an expected type. No user-defined generic functions are exposed by that grammar. | [S2](#source-s2), [S4](#source-s4) |
| [F16](../features/f16.md) | language | Records are nominal, action guards narrow parameter visibility, and tagged constructors are explicit. Policy Tri is not machine Bool. | [S1](#source-s1), [S2](#source-s2), [S6](#source-s6) |
| [F17](../features/f17.md) | partial | Ranges constrain integer values. A narrower check domain may only be an assumption; it is not a universal proof of a dependent type. | [S1](#source-s1), [S2](#source-s2), [S5](#source-s5) |
| [F18](../features/f18.md) | language | Project-local use declarations select qualified machine names. Cycles are permitted but not arbitrary cross-project imports. | [S2](#source-s2), [S4](#source-s4) |
| [F19](../features/f19.md) | partial | Handlers read a snapshot; disjoint map writes can compose, overlapping writes on a path are diagnosed. This is not move or borrow checking. | [S1](#source-s1), [S5](#source-s5), [S7](#source-s7) |
| [F20](../features/f20.md) | partial | Explicit timer cancellation, deadlines and optional child stop paths control work. No general destruction-on-scope-exit claim for host resources. | [S1](#source-s1), [S3](#source-s3), [S13](#source-s13), [S34](#source-s34) |
| [F21](../features/f21.md) | unknown | The checker retains a graph in a Node process and the kernel persists state. A source-level collector contract or cycle policy was not established. | [S8](#source-s8), [S15](#source-s15), [S26](#source-s26) |
| [F22](../features/f22.md) | not_applicable | The reviewed surface is a finite machine DSL with opaque addresses and host messages; native layout and raw pointer control belong outside it. | [S1](#source-s1), [S2](#source-s2), [S4](#source-s4) |
| [F23](../features/f23.md) | language | A rejected step records its reason without state change. Unhandled actions and effect failure, exhaustion and optional abstention are distinct outcomes. | [S1](#source-s1), [S3](#source-s3), [S7](#source-s7) |
| [F24](../features/f24.md) | language | Declared invariants and path properties constrain pure transition logic. Effects are intents; the policy and runtime mediate actual authority. | [S1](#source-s1), [S2](#source-s2), [S14](#source-s14), [S35](#source-s35) |
| [F25](../features/f25.md) | partial | Timer and cancellation intents, worker leases and opt-in parent-terminal stops are not forced cancellation of arbitrary host work. | [S1](#source-s1), [S3](#source-s3), [S13](#source-s13), [S34](#source-s34) |
| [F26](../features/f26.md) | language | Detached actors exchange messages. Configurations explore delivery order under bounds; attached children use a different atomic cascade. | [S1](#source-s1), [S2](#source-s2), [S8](#source-s8) |
| [F27](../features/f27.md) | partial | Journaled execution, duplicate-action keys, replay and scoped retries. Provider assumptions and downtime still matter. PT11 specifies migration; delivery unverified. | [S1](#source-s1), [S2](#source-s2), [S13](#source-s13), [S15](#source-s15), [S16](#source-s16) |
| [F28](../features/f28.md) | partial | The compiler unrolls bounded loops and emits contracts and machine modules. This is not arbitrary user-supplied compile-time code. | [S2](#source-s2), [S4](#source-s4), [S10](#source-s10) |
| [F29](../features/f29.md) | partial | Effect kinds, labels and risk tags declare inspectable metadata. Not runtime reflection over arbitrary values. | [S2](#source-s2), [S3](#source-s3), [S10](#source-s10) |
| [F30](../features/f30.md) | partial | The host provides transports via checked wrappers. The runtime uses SQLite for journaling and outbox state; neither is ambient SQL/network access in handlers. | [S14](#source-s14), [S15](#source-s15), [S26](#source-s26) |
| [F31](../features/f31.md) | partial | Project manifests and installed-package hashes bind dependencies to a build. npm workspaces build Poly itself; hashing is not vetting package behavior. | [S2](#source-s2), [S20](#source-s20), [S21](#source-s21), [S26](#source-s26) |
| [F32](../features/f32.md) | tooling | Diagnostics, fixes, editor integration, dependency-keyed check reuse and fault seeding. Omitted and vacuous checks must be distinguished from success. | [S11](#source-s11), [S18](#source-s18), [S19](#source-s19), [S24](#source-s24), [S33](#source-s33), [S35](#source-s35) |
| [F33](../features/f33.md) | tooling | Node/TypeScript runtime, generated JavaScript machine modules and a restricted embedded front end. No inference about native or Wasm execution. | [S10](#source-s10), [S21](#source-s21), [S25](#source-s25), [S26](#source-s26) |
| [F34](../features/f34.md) | tooling | AST-targeted fixes, stale checks, command schemas and recorded agent trials. A grant, admitted build and correct application are separate judgments. | [S17](#source-s17), [S18](#source-s18), [S22](#source-s22), [S23](#source-s23), [S28](#source-s28), [S31](#source-s31) |

## Source S1

[Machine semantics](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/docs/04-semantics.md)

Inspected: PS1–5, PS7, PS9–11, PS23: pre-state writes, ordered intents, framed rejection, abstract interpretation boundary, actor composition, kernel and external assumptions.

Limits: Runtime and provider obligations are premises, not conclusions of checking.

## Source S2

[Language and tooling contracts](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/docs/03-technical-spec.md)

Inspected: PT1–4, PT6, PT11–13, PT14a, PT19, PT33: grammar, bounded unrolling, domain modes, witnesses, migration design and limits.

Limits: Some sections specify a design; implementation claims below cite code separately.

## Source S3

[December 6 release](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/docs/release-notes-v1.8.md)

Inspected: Explicit abstention, wired descendant stops, optional narrower grants and a correction to same-named budget lookup across machines.

Limits: Author reports include environment-related failures, skips and pending tests. A release label is not evidence of universal safety.

## Source S4

[Compiler syntax types](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/packages/poly-core/src/ast.ts)

Inspected: Inspected declaration, statement, type and expression unions, handler argument and counted-loop forms.

Limits: Only the Poly surface, not the TypeScript implementation language.

## Source S5

[Core checker](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/packages/poly-core/src/check/check.ts)

Inspected: Inspected map domains, recursive records, possible zero division, overlapping writes, child grants and missing match alternatives.

Limits: Specific checks, not a proof of totality or arithmetic precision.

## Source S6

[Reference evaluator](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/packages/poly-ref/src/eval.ts)

Inspected: Boolean short circuiting, integer quotient, map and record interpretation, named environments.

Limits: Uses host numbers. Not evidence of arbitrary precision.

## Source S7

[Reference step](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/packages/poly-ref/src/step.ts)

Inspected: Handler environment, range iteration, intent accumulation, map writes and pattern payloads.

Limits: Independent of generated code, but not an independent requirements oracle.

## Source S8

[Reachability engine](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/packages/poly-ref/src/explore.ts)

Inspected: Graph retains states, outgoing edges, parent links and a visited index, differentiating escape, bound and collision.

Limits: Bounded exploration, not evidence of affordable memory use.

## Source S9

[Translation check](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/packages/poly-ref/src/tv.ts)

Inspected: Checks lowered verdicts, reasons, state including hidden representation, ordered intents and selected upper endpoints of cut classes against reference semantics.

Limits: A finite instance check, not global correctness, and not proof of host-handler behavior.

## Source S10

[Code generator](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/packages/poly-lower/src/lower.ts)

Inspected: Inspected emitted contract, state-step JS, invariants, effects and fault injection switches including wrong frame and reordered effects.

Limits: Source inspection only; generated artifacts not executed.

## Source S11

[Non-vacuity analysis](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/packages/poly-ref/src/vacuity.ts)

Inspected: Selected implications, conjunctions and quantified members have reachability checks on their premises.

Limits: Not every nesting is analyzed.

## Source S12

[Retry analyzer](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/packages/poly-ref/src/retrysafe.ts)

Inspected: PL4003 unguarded irreversible retries and PL4004 key horizon checks. Timeout and capped backoff computation; modeled delivery witness.

Limits: The delivery part is constructed, not a trace captured from a remote service.

## Source S13

[Effect worker](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/packages/poly-runtime/src/worker.ts)

Inspected: Expired leases, unknown attempts and WindowLapsed. lapsed compares elapsed time since the first matching allowed verdict with the declared window.

Limits: The observed reference point is the first allow, not a timestamp from the endpoint.

## Source S14

[Host wrappers](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/packages/poly-runtime/src/capabilities.ts)

Inspected: Transport injection, network target and redirect checks, keyed writes, method restrictions and credential boundary.

Limits: Does not establish an OS sandbox, transport trust or endpoint deduplication.

## Source S15

[Transaction boundary](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/packages/poly-runtime/src/ledger-store.ts)

Inspected: SQLite store extension records step and associated ledger events inside the existing transaction.

Limits: No cross-system transaction or general user database API implied.

## Source S16

[Replay implementation](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/packages/poly-check/src/replay.ts)

Inspected: Source re-evaluation and lowered replay on accepted windows use recorded decisions. Missing archived history and unrun gates are distinguished.

Limits: Cannot infer an external outcome missing from the journal.

## Source S17

[Syntax identities](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/packages/poly-core/src/ids.ts)

Inspected: Names and positional AST paths determine truncated path hashes, independent of formatting.

Limits: Index shifts can move IDs; not a unique persistent identity guarantee.

## Source S18

[Checked fixes](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/packages/poly-check/src/fixes.ts)

Inspected: Proposal carries node digest; stale edits are refused; embedded edits are read back and compared to the expected AST.

Limits: Local checks are not multi-file transactions or validation of intent.

## Source S19

[Checker cache](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/packages/poly-check/src/cache.ts)

Inspected: Key includes format and toolchain contents. Missing, unparsable or wrong-key entries miss. Admission avoids this cache.

Limits: A matching key is not authentication of the result payload.

## Source S20

[Handler dependency closure](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/packages/poly-check/src/handlers.ts)

Inspected: Tracks imports and package bytes including package manifests; lock digest recorded when available.

Limits: Installed package bytes are hashed, not linted. Trust in dependency behavior remains separate.

## Source S21

[Runtime verification](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/packages/poly-runtime/src/load.ts)

Inspected: verifyBuild checks loaded bytes, certificate, trust keys and associated policies.

Limits: No reproducible build or assurance of the publisher assumed.

## Source S22

[Agent interface](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/packages/poly-agent/src/mcp.ts)

Inspected: JSON-RPC command projection over standard streams; only named tool entries are exposed.

Limits: A transport is not a successful AI task.

## Source S23

[Command registry](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/packages/poly-check/src/commands.ts)

Inspected: Human approval and acceptance are omitted from agent tools; ordinary admission is exposed. Edit-check and lint handler commands have distinct scopes.

Limits: Do not infer the server is read-only or every command requires human approval.

## Source S24

[Editor service](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/packages/poly-agent/src/lsp.ts)

Inspected: Staged diagnostics, actions and standalone formatting; fuller checks on save.

Limits: No completion or navigation parity claim.

## Source S25

[Embedded Poly](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/packages/poly-embed/src/read.ts)

Inspected: TypeScript compiler API reads specified syntactic forms into Poly nodes; rejects forms outside the subset.

Limits: Host-language syntax does not extend machine semantics.

## Source S26

[Implementation manifest](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/package.json)

Inspected: Private npm workspace with Node >=22, TypeScript build, compiler and vendor packages.

Limits: These dependencies belong to the toolchain, not a package language in Poly.

## Source S27

[Implementation experience](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/docs/examples/language-findings.md)

Inspected: Findings 3, 5, 7 and 16: state size, shadowing, admission reuse and a retracted heap explanation.

Limits: Local author observations from earlier examples, not comparable benchmarks.

## Source S28

[M3 agent comparison](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/docs/m3/report.md)

Inspected: Ten tasks, four arms, five runs each, matched caps and independent scenario tests. Read primary outcomes, baseline floor, deviations and range failures.

Limits: Vendor-run historic toolchain, single model. A failed scenario is not necessarily a distinct bug.

## Source S29

[Strict-domain patch](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/docs/v1/sr/s400-on-b8a8cfb.patch)

Inspected: Default handling for checked action parameters changed in the older toolchain.

Limits: A historical intervention, not a guarantee about every current input.

## Source S30

[SR2 rescoring](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/docs/v1/sr/sr2-report.txt)

Inspected: Range refusals changed failing scenarios to passes on saved deliveries without changing their clean verdicts.

Limits: Rescoring existing deliveries is not a fresh agent run.

## Source S31

[SR3 selected follow-up](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/docs/v1/sr/sr3-report.txt)

Inspected: Twenty T3/T7 task runs in the Poly arms, compared to twenty prior runs; token and primary scenario outcomes by arm.

Limits: Selected repeat, not all arms or all tasks. No independent rerun.

## Source S32

[Prior release limits](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/docs/release-notes-v1.7.md)

Inspected: Rules listing omits embedded modules and is not enforcement. The hand-written refund demo is not a measured baseline.

Limits: Earlier release; v1.8 carries forward these limitations.

## Source S33

[Seeded defect checks](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/packages/poly-check/src/defects.ts)

Inspected: In-memory source changes paired with expected findings, distinct from ordinary tests.

Limits: Only the specified artificial mistakes are exercised.

## Source S34

[Runtime integration](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/packages/poly-runtime/src/runtime.ts)

Inspected: Wired child stops, grant narrowing prior to budget checks and certification fault controls.

Limits: A stop request is not proof of cleanup or timely delivery.

## Source S35

[Check pipeline](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/packages/poly-check/src/pipeline.ts)

Inspected: Tracks omitted stages, vacuity and inconclusive verdicts apart from findings.

Limits: No evidence that all intended requirements were specified.

## Source S36

[Layer and trust split](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/docs/02-architecture.md)

Inspected: Poly composes model checking, a reference interpreter, a generated machine, policies and a separate execution kernel.

Limits: Design scope; do not conflate a modeled action with its handler.

## Source S37

[SR3 reported aggregates](https://github.com/cognitive-fab/poly/blob/9931dc79481be0204f8f575fb17ee1d7bddab6b6/docs/v1/sr/sr3-analysis.json)

Inspected: Read the reported run counts and token components including cache reads.

Limits: Not independently reproduced and not a bill or measure of source brevity.
