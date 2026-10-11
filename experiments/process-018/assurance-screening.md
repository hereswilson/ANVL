# Assurance screening and statement-strength audit

PROCESS-018, 2026-09-29. C1: Ada/SPARK, Dafny, Bend 2 and Lean, completing
the frozen 49-language/family plus Lean census. This is a scoped source and
existing-artifact review, not four whole-language reviews or B10 completion.
No language semantics, historical proof artifact, dependency or approval changed.

## Primary evidence and contrary cases

Sources accessed 2026-09-29; section selection is explicit. Rolling documents
are observations, not pinned executable qualification. No SPARK, Dafny or Bend
compiler was run. The earlier [Bend/Lean dossier](bend-lean.md) retains its
selected implementation inspection and failed paper-fetch limits.

| Source and inspected scope | Finding and boundary |
| --- | --- |
| [SPARK User's Guide](https://docs.adacore.com/spark2014-docs/html/ug/en/usage_scenarios.html), retrieved 28.0w, sections 8.1 and 8.3.1.4 | Staged assurance supports selective adoption. Proof relies on valid, initialized, noninterfering inputs and contracts at unproved boundaries; `Storage_Error` is excluded. Pointer/tasking restrictions and proof effort remain costs. This supersedes the inherited 27.0w citation only for this selected review. |
| [Dafny reference](https://dafny.org/dafny/DafnyRef/DafnyRef), rolling sections 11.2.4, 11.2.22, 13.6.1.8 | The assumption audit identifies skipped proofs, assumed bodies and foreign contracts; ordinary successful audit exit can still contain findings. It is documented as under development, not a qualification certificate. No exact current binary version inferred. |
| [Dafny verification optimization](https://dafny.org/dafny/VerificationOptimization/VerificationOptimization), variability, difficult assertions and encapsulation | Solver effort can change with irrelevant-looking edits; examples include a Z3-upgrade regression and more explicit lemmas. Resource/seed variation belongs in a future SMT trial, not just elapsed time for a lucky proof. No example was reproduced here. |
| [Bend 2 guide](https://github.com/bendlang/bend/blob/main/guide/GUIDE.md), rolling quantities/templates/laws/proofs | Human-owned laws and separately supplied proofs are useful workflow candidates. The guide also explicitly leaves translation to BendTT unproved. Its broad bug-free claim cannot establish unstated requirements or end-to-end machine behavior. This is Bend 2, not Bend 1/HVM. |
| [Lean validation](https://lean-lang.org/doc/reference/latest/ValidatingProofs/), statement meaning, axioms, rechecking and comparator | Kernel acceptance and intended meaning are separate. Stronger validation also protects trusted statements and referenced definitions; unreviewed generated builds require isolation. Latest tooling is not automatically available or authorized at our 4.33.1 pin. |

Historical distinction: the inherited Dafny 2014 report and SPARK 27.0w notes
remain dated records, not evidence for today's compiler implementation. No claim
is made that these mechanisms were unpopular because they were inferior or ahead
of their time. We have not established adoption causes or universal proof costs.

## Seven existing statements: actual guarantees

Read in full: [Decision 0037](../../spec/decisions/0037-bounded-mechanized-assurance-bridge.md),
[preregistration](../mechanized-assurance-001/preregistration.json),
[model](../mechanized-assurance-001/lean/Anvl/MechanizedAssurance.lean),
[crosscheck](../mechanized-assurance-001/lean/Crosscheck.lean),
[axiom report driver](../mechanized-assurance-001/lean/AxiomCheck.lean),
[tests](../mechanized-assurance-001/test_mechanization.py),
[mapping](../mechanized-assurance-001/correspondence.json) and
[historical results](../mechanized-assurance-001/mechanization-results.json).
These findings qualify interpretation without rewriting the frozen checkpoint.

| Target | What the statement establishes | What it does not establish / worked falsifier |
| --- | --- | --- |
| T01 partition/step | Exhausts the five constructors; two equalities to the same function result imply equal results | Determinism is by functional encoding. Any wrong total `step` also satisfies that part. It does not establish correspondence or intended transition rules; the selected projection checks only body-return. Constructor disjointness comes from the datatype, not an operational reachability argument. |
| T02 normal-only ensures | The three-case `beginsEnsures` Boolean is true iff the outcome is returned | No actual contract expression, event ordering or interpreter entry is modeled. A Rust path executing ensures after panic is invisible without a current correspondence observation. |
| T03 inout commit | Every complete-outcome tag maps to true | There is no value/store/frame in this definition. A true flag with an incorrect committed value would satisfy it. The mapping explicitly omits concrete values and nested frames. |
| T04 cleanup | For arbitrary duplicate-free inputs, the output equals the reverse; the statement also repeats input `Nodup` | This is a legitimate unbounded list-policy fact, not a proof of runtime destruction. Reverse preserves multiplicity mathematically, but the theorem has no cleanup transitions, transfer, nesting or drop callbacks. Input distinctness is assumed, not derived from production reachability. |
| T05 mismatch cursor | Unequal request/expected strings take the unchanged-cursor mismatch branch for any transcript/cursor | Transcript contents are not checked; only length is used on the success path. Expected is supplied independently. Capability/argument/type/response validation and foreign effects remain outside. |
| T06 capacity preflight | Extent plus additional exceeding capacity, calculated over natural numbers, selects a record with allocation/consumption flags false | It does not model machine-width arithmetic or a sequence of effects. Allocating early and then reporting false flags would not be excluded by this model. |
| T07 fuel | A constant incomplete outcome is distinct from every complete outcome and invalid | No fuel counter, decrement, recursive evaluator or fairness appears. An actual evaluator misclassifying budget exhaustion needs a concrete test; this theorem alone cannot detect it. |

Small or definitional proofs are not inherently bad. The issue is the gap between
their exact statements and any stronger production interpretation. These seven
are policy/model checks, not seven independent proofs of runtime correctness.

The frozen eight mutations replace a definition while leaving its corresponding
theorem unchanged. This gives useful definition-versus-law sensitivity. The test
accepts **any nonzero compiler exit**, however; it does not classify intended
proof failures versus import, syntax or infrastructure failures. Do not report a
fresh semantic kill score from that exit check alone. No new mutant execution is
claimed by this source audit.

The correspondence unit test compares four stored labels, then computes the Lean
label. It does not execute Python/source-Rust/SSA-Rust on those selected cases.
The separate `check-mechanization.ps1` does invoke the frozen production-corpus
Rust test; distinguish that executable path from the JSON equality check. The
72-state crosscheck executes a separate Python policy model, not the whole
production evaluator. Neither same-label equality nor the historical 79-row hash
proves completeness, independent semantics or current cross-host performance.

## Worked interactions and common comparison contract

These are analytical counterexamples, not newly executed foreign programs:

1. A sorting law asserting only sorted output admits the empty-list algorithm.
   Add input/output multiset preservation, then test duplicates as well as order.
   Tests, contracts and proofs need the same externally owned requirement.
2. A proved non-aliasing routine called through an unchecked foreign adapter can
   violate its premise. Preserve validation at that boundary; proof inside the
   routine does not grant authority or validate the caller.
3. T04's list can be correct while a drop callback is omitted. Compare actual
   event identities/order, including transferred and nested roots, not just flags.
4. A correct proof of the wrong translated term cannot certify the source. Bind
   the statement, definitions, exporter, input, implementation and target identity;
   test altered bindings separately from invalid proof terms.
5. A verifier timeout and a clean proof are different outcomes. Likewise a clean
   process exit and an audit without findings are different predicates.

Overlaps: SPARK/Dafny/Eiffel share contract concerns but have different static/
dynamic and caller-assumption boundaries; Lean/Bend/Idris share proof trust but
not identical type systems or production mappings. Koka's immutable-core limits
and Lustre/Vélus' actual entry point reinforce scope checking. These are B5/B6/
B7/B8/B10 interactions, not duplicate feature proposals or a new verifier mandate.

For B10 compare (A) existing literal/property/differential tests, (B) a narrow
implementation-linked verified checker, and (C) a requirement-bound evidence
bundle combining operation traces, explicit assumptions and checkable claims.
C is a synthesized challenger, not a new proof system. Each must target the same
operation/failure contract and expose unproved boundaries. A stronger formal
guarantee can justify extra cost; a theorem count without additional detection or
useful scope cannot. Numeric extension and Rust-to-Lean remain separately gated.

## Bounded replay preregistration

Frozen before running, 2026-09-29: reuse installed Lean 4.33.1 at commit
`819816b2e0a3bf405af45ae5c7af2491d8f5bee6` and current locked/offline Rust.
One Windows attempt; no download, tool upgrade, source mutation or timing claim.
Use the direct installed `lake.exe` to build `Anvl`, run `AxiomCheck.lean`, then
run `Crosscheck.lean`. Expected: seven axiom-free reports and the historical
79 canonical lines (72 abstract plus seven selected), LF-normalized SHA256
`2c05165a92f96502c90deca899674d9fcfbd59c259b8057d6ca972ff45066792`.
Reject an in-memory omitted row and altered row using the same count/hash checks.
Then run only `source_and_ssa_match_the_frozen_production_corpus` with Cargo
locked/offline and exact filtering. Success means that named test executes once
and passes, not that all seven production mappings have been re-proved.
Stop on mismatch, unavailable installed tools or build/test failure; no expected
answer changes. Allow 180 seconds per Lean process, 180 seconds for Cargo; no
new peak-memory/two-host qualification. Documentation review is not TDD; replay
of unchanged tests is not a new red/green cycle.

Input SHA256 at preregistration:

| Existing artifact | SHA256 |
| --- | --- |
| Model | `98a9ccf5b49fa1c1ee34e2ff1c5c5d0509632592552bd9afda9bef061e033245` |
| Crosscheck | `c59ad5cdb7d81bb049977925886fb58d2fb9d7a62ad3685ee6f2bfd452c4406d` |
| Existing mutation/correspondence tests | `2d152ed0eced08d6e40f33c17f13333d9f03268b6cfea0ff81ffb87afd6ca1d0` |
| Original preregistration | `e56088083d34453da609bedb785c257a8b16b9bc051317bd8cca4faab156523d` |
| Correspondence table | `a63fb3eae86285a524213d9a6b0709bbb5ab0443058d3454214bef69547a8d8a` |
| Historical results | `7bebafc9cf0632083a0502ba6e70e67521b2e79f3d746ad3e1ff9c9789281081` |

### Replay result

The [command/output record](assurance-results.txt) records one successful replay:
seven axiom-free reports, all 79 canonical rows and both row-integrity controls;
the exact current Rust test passed once (two others filtered). Its corpus contains
48 fixed, eight holdout, 256 generated cases and eight metamorphic pairs: 328
case evaluations per engine. These compare actual source/SSA observations with
inherited expected data, not a newly independently established semantics oracle.
Combined elapsed time 33.913 seconds; not a benchmark. No eight-mutation/Python/
WSL rerun, new peak-memory measurement or current cross-host qualification.

All six pre-read existing inputs remained byte-identical. The initial document
SHA256 was `db835361b6bff9fbabfd1bd79af085b258a28f57fc2200950fd2fc12c65d0331`.
After execution, one omitted `f` in this table's correspondence digest was
corrected against the identical before/after shell reads. No expected output or
historical artifact changed. Post-replay Rust test/corpus identities are recorded
as such, not retroactively described as preregistered hashes.

## Actionable disposition, not new implementation authority

| Existing owner / activation | Recommendation and prerequisite | Acceptance and reopen condition |
| --- | --- | --- |
| PROCESS-018 integrator, now; B10 consumer | Reuse this seven-statement audit; retain valid historical model evidence with narrower interpretation | Each assurance claim names modeled state, premises, production connection and exclusions. Reopen on a claim extending beyond that boundary. |
| B6/B7 access/contract owner, before assurance expansion | Retain current checked boundaries; compare selective contracts with tests on one alias-sensitive operation | Invalid callers, malformed values and absent assumptions must fail appropriately; record annotation effort and valid-case rejection. New semantics use the existing owner gate. |
| B10 mechanized owner, before next proof run/promotion | Recommend TDD hardening of mutation reason checks and current observation binding; no test implementation in this pass | Deliberate setup failure cannot count as a semantic kill; altered production observation cannot be hidden by editing all stored labels. Preserve old results; any formal-scope change needs Decision 0037 amendment. |
| B10 mechanized/certified-lowering owner, after prerequisite audit and owner amendment | Compare narrow checker and supported Rust-to-Lean route with baseline; use dossier's bounded Decision 0048 proposal | Independent mathematical contract, wrong width/count/translation controls, proof dependencies, unsupported cases and measured effort; stop after frozen attempt/cost limits. No Aeneas install or production verifier approval here. |
| B8/B10 AI-tooling owner, before proof-productivity claims | Compare requirement-bound evidence bundle with ordinary reviewed tests/contracts; protect definitions as well as laws | A weak-but-provable requirement must not count as task completion. Measure total correct-task effort and escaped defects; do not optimize proof count. |

C1 completion is breadth completion only. C2 reconciliation and B1-B10 deep reviews
remain open; this audit accelerates B10 but does not close it or expand the goal.

Later checkpoint: [B10's finite review](backend-assurance-review.md) completes the
classified mutation and concrete-observation slice, preserving this original
screening, all model artifacts and theorem-scope limits. It also records stale
native live-layout bindings as a development prerequisite. Broader proof/checker
trials and current native qualification are still not complete.
