# P01/P02 pre-execution clarification

Recorded after fixture freeze `ea114e4512ff62692636801b5ba5fdd16091f538`,
before implementing/executing the bridge or any candidate. The original
`fixtures-p01-p02.json` is retained unchanged.

The equality requirement's phrase `definition/node/payload/message` means all
fields of the existing `anvl_runtime::PanicInfo`. That type has definition,
node subject and payload; an explicit panic's text is the
`PanicPayload::Explicit` payload, not a fourth, independent message field.
P01/P02 exercise `Overflow` and `DivideByZero`. The existing observation
projection preserves their complete payload and semantic identity. This
clarification neither invents nor removes source semantics. Explicit text
panics, other types, calls, inout, effects and allocation remain outside the
initial scalar bridge and require separately frozen P03 cases before support.

The bridge accepts at most 4096 argument rows per request, 4096 source bytes
and 1 MiB of request JSON. It rejects unsupported source/SSA shapes before
calling the shared projection helpers. These bounds are experiment transport
limits, not a change to ANVL's compiler or supported programs. Exhaustive P02
execution will use batches without omitting operand pairs.

The bridge's serialized SSA is private experiment data, not a public format
or a serialized proof. Only the Rust producer holds `VerifiedProgram`; native
consumers must validate the input contract and bind the producer, source,
target, inputs and generated artifacts. A digest detects changed data, not
semantic correctness or a malicious producer.

Initial test-harness corrections are retained in the execution record: SHA-256
0.11 digest bytes need explicit hex formatting, and a proposed negative `u16`
source fixture is rejected by the existing elaborator before bridge export.
Neither is counted as the intentional missing-implementation red. No frozen
P01/P02 source needed modification; all six compile at widths 32 and 64.
