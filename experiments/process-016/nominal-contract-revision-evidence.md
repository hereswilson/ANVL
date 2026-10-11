# Evidence for the nominal contract revision

Status: design evidence, not accepted authority or production qualification.
The owner requested evidence-based resolution of the three draft review findings.
The revised contract is `nominal-authority-patch-draft.md`.

## Choices and contrary evidence

**Type information at boundaries.** Current RuntimeValue records/variants omit
generic arguments and LogicalBox omits nominal identity. A payload cannot recover
information that is absent, notably an unused generic parameter. Java's type
erasure/reifiability rules illustrate this tradeoff; .NET retains runtime generic
type information. Neither establishes which representation is best for ANVL.
[Java language specification, reifiable types](https://docs.oracle.com/javase/specs/jls/se24/html/jls-4.html#jls-4.7),
[Microsoft, runtime generics](https://learn.microsoft.com/en-us/dotnet/csharp/programming-guide/generics/generics-in-the-run-time).

Recommendation: opaque, context-bound typed wrappers at boundaries; not new
metadata on every primitive leaf. Reusing typed values checks full generic
identity. Explicit construction from untyped data validates against a requested
type but cannot prove historical origin/authenticity. These are different
operations, not interchangeable paths. This avoids promising impossible generic
origin detection from payload alone. Cost: API migration, retained type/context
handles and validation. Actual heap/runtime overhead is unmeasured; no claim of
zero-cost reification, reflection support or production safety.

**Distinct validation failure.** Pre-execution AdmissionError distinguishes
ContextMismatch, TypeMismatch and Limit. The draft specifies ordering and budget
charging, with no execution/IO/inout mutation before whole-input admission.
This is an in-memory API proposal, not a silent change to SemanticObservation or
its wire format. Cost: adapters must propagate a new result boundary. A resource
failure cannot be disguised as invalid user data. The model tests only a small
abstract operation budget; it does not implement depth, overflow, recursive
instantiation, complete value checking or side-effect containment.

**Direct edges.** Store direct nominal references from all nested signature/shape
syntax; let dependency-first component hashing propagate changes. Do not expand
declarations to store a closure at every node. The exhaustive finite experiment
checks all 512 directed graphs on three vertices, including cycles/self-loops,
against a separately coded matrix closure oracle. A 64-node chain has 63 direct
edges versus 2016 transitive-closure edges. These are exact graph counts, not
compiler memory/time measurements. This checks reachability, not the production
SCC ordering or digest encoder. Those still require independent transcript vectors
and change-propagation tests in the implementation.

## Reproduction and result limits

Windows: `python -B experiments/process-016/test_nominal_contract.py`.
Ubuntu: the same command using python3. Three tests pass on each host.
No production code was changed for these design probes.

The initial tests failed because the experiment model did not exist
(`target/process-016/nominal-contract-red.log`, SHA-256
`fc04f37392cabcd8c835c041ac066adcf373f9ae1eb64313b9d96f7774de9929`).
After adding the model, the initial green logs were retained. Expected graph
reachability initially reused the tested helper; this was strengthened with the
independent matrix oracle before drawing the final graph conclusion.
Final logs are `target/process-016/nominal-contract-oracle-windows.log` and
`target/process-016/nominal-contract-oracle-ubuntu.log`.

The fail-first cycle is for the experiment implementation, not a reproduced
production bug. Tests choosing an error precedence demonstrate consistency of the
model with that choice, not external proof that the policy is uniquely best.
Prior Rust probes, not this Python model, establish the actual nominal admission
and omitted-layout identity gaps. Full source/SSA/runtime/native/Wasm tests and
measured budgets remain mandatory after the exact authority patch is accepted.
