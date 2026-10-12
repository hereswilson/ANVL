# Wuffs research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/wuffs.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Current official repository docs; stable library v0.3 noted by project, not a pinned compiler revision. 2026-10-12 check: README (updated November 2023) and release/c README still name v0.3 (April 2023) as latest stable; the GitHub page lists no releases; docs re-read, no compilation.

[Source record](../records/wuffs.json)

## Design

Intentionally restricted language for untrusted-data libraries: remove capabilities that create lifetime and ambient-authority hazards rather than solve every general-purpose problem [S1](#source-s1), [S3](#source-s3).

## Implementation

Facts and interval reasoning discharge buffer/numeric checks; loop invariants are explicit, and branch joins retain common facts. C output makes integration possible without shipping a Wuffs compiler to consumers [S1](#source-s1), [S5](#source-s5). Source decoder structs implement built-in interfaces; stable generated C dispatches through named vtables. The callback restriction therefore does not imply absence of all runtime polymorphism [S9](#source-s9), [S10](#source-s10).

## Strengths

Caller-owned buffers and resumable codecs make memory/work boundaries inspectable. This is useful evidence for a restricted parser profile, not a universal-language replacement [S4](#source-s4), [S6](#source-s6).

## Tradeoffs

No allocation, callbacks or general host I/O changes API shape; parsing often needs multiple host calls. Hand-written convenience helpers and host code enlarge the trusted boundary [S3](#source-s3), [S6](#source-s6), [S7](#source-s7).

## Worked boundary

Worked case: a bounds fact about an argument before suspension must not authorize access after resume with a different buffer. Wuffs discards receiver/argument facts across suspension. A bounds-safe decoder can still produce semantically wrong output [S4](#source-s4), [S5](#source-s5). A different decoder call during suspended work causes an error and subsequent calls stay disabled; recovery requires decoder reinitialization and host stream rewind, not merely retry [S8](#source-s8).

## Alternatives

Compare a small checked parser profile, ordinary memory-safe code with runtime checks, and sandboxed host adapters. Restriction reduces proof obligations but does not eliminate compiler bugs [S1](#source-s1), [S3](#source-s3).

## ANVL implications

F19/F22/F24/F25 route B5/B6/B7/B10; add Wuffs as the restricted-power comparator within existing parser/weird-machine and authority studies, not a new general runtime commitment [S3](#source-s3), [S6](#source-s6). B4/B7 compare closed interface dispatch against open callbacks separately; restricted source authority can coexist with a useful host-selected provider [S3](#source-s3), [S9](#source-s9), [S10](#source-s10).

## Experiment

Proposed B7/B10: malformed lengths, integer extrema, split input, changed resume buffers and host allocation failure. Use independent format examples plus lifecycle traces; compare proof effort, throughput and retained bytes [S4](#source-s4), [S5](#source-s5), [S6](#source-s6). Add wrong-method-during-suspension and retry-without-rewind histories; B4 compares direct and interface-selected decoding under identical outputs [S8](#source-s8), [S10](#source-s10).

## AI native considerations

B8/P02 should preserve fact provenance and invalidate edits across mutation/suspension. Compiler-accepted proofs establish only their predicates, not application intent or trust in the compiler [S1](#source-s1), [S5](#source-s5).

## Open questions

Exact fact invalidation contains a documented TODO, and the project acknowledges compiler bugs. No full safety proof, host audit or new execution is claimed; these are established limits rather than silently closed assurance work [S1](#source-s1), [S5](#source-s5), [S6](#source-s6).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Bindings, arithmetic and conditions. | [S2](#source-s2) |
| [F02](../features/f02.md) | language | Labeled loops, break/continue and return. | [S2](#source-s2) |
| [F03](../features/f03.md) | partial | Structs/statuses; algebraic variants unestablished. | [S2](#source-s2) |
| [F04](../features/f04.md) | partial | Fixed arrays/slices and 2-D tables; dynamic allocation excluded; indexing must be proved in bounds at compile time [S1]. | [S1](#source-s1), [S2](#source-s2), [S6](#source-s6) |
| [F05](../features/f05.md) | partial | Byte processing; no general String type. | [S2](#source-s2) |
| [F06](../features/f06.md) | partial | Bounded unsigned arithmetic/refinements; broad numerics excluded. | [S2](#source-s2), [S5](#source-s5) |
| [F07](../features/f07.md) | absent | No user callbacks; functions are methods. | [S2](#source-s2), [S3](#source-s3) |
| [F08](../features/f08.md) | partial | Buffer coroutines, not value generators. | [S4](#source-s4) |
| [F09](../features/f09.md) | partial | Required named arguments; defaults/varargs unestablished. | [S2](#source-s2) |
| [F10](../features/f10.md) | partial | Public/private structs; construction host-oriented. | [S2](#source-s2), [S6](#source-s6) |
| [F11](../features/f11.md) | partial | Methods; extension/property families unestablished. | [S2](#source-s2) |
| [F12](../features/f12.md) | partial | Built-in interfaces such as base.image_decoder have source implementations; a general user-defined constrained-generic/trait system is not established. | [S8](#source-s8), [S9](#source-s9) |
| [F13](../features/f13.md) | partial | Generated library exposes decoder-interface vtable dispatch. This coexists with the ban on arbitrary user-supplied callbacks; it is not an open plugin/FFI system. | [S3](#source-s3), [S9](#source-s9), [S10](#source-s10) |
| [F14](../features/f14.md) | absent | Class inheritance absent from documented struct language. | [S2](#source-s2) |
| [F15](../features/f15.md) | unknown | General user generics not established. | unverified |
| [F16](../features/f16.md) | partial | Nullable pointers with checked facts. | [S5](#source-s5) |
| [F17](../features/f17.md) | partial | Refinements/facts, explicitly not dependent types. | [S5](#source-s5) |
| [F18](../features/f18.md) | language | Packages and public/private declarations. | [S2](#source-s2) |
| [F19](../features/f19.md) | language | Caller-owned/callee-borrowed dynamic memory. | [S6](#source-s6) |
| [F20](../features/f20.md) | not_applicable | No source allocation/free; host owns lifecycle. | [S6](#source-s6) |
| [F21](../features/f21.md) | absent | No allocation or retained dynamic-pointer graph. | [S3](#source-s3), [S6](#source-s6) |
| [F22](../features/f22.md) | partial | C ABI output; no source atomics/thread control. | [S1](#source-s1), [S6](#source-s6) |
| [F23](../features/f23.md) | partial | Statuses (ok/note/suspension/error, no payload); no panics or exceptions [S3]. | [S2](#source-s2), [S3](#source-s3), [S4](#source-s4) |
| [F24](../features/f24.md) | language | Effects, facts, loop invariants and hermetic restrictions. | [S3](#source-s3), [S5](#source-s5) |
| [F25](../features/f25.md) | partial | Coroutines only; no task scheduler. | [S4](#source-s4) |
| [F26](../features/f26.md) | partial | Separate objects may run independently; same object unsafe. | [S6](#source-s6) |
| [F27](../features/f27.md) | not_applicable | Durable recovery belongs to embedding host. | [S3](#source-s3) |
| [F28](../features/f28.md) | partial | Compile-time proof checks; macros unestablished. | [S5](#source-s5) |
| [F29](../features/f29.md) | unknown | General reflection not established. | unverified |
| [F30](../features/f30.md) | absent | Ambient service I/O forbidden; host supplies buffers. | [S3](#source-s3) |
| [F31](../features/f31.md) | partial | Generated library distribution; general resolver unreviewed. | [S1](#source-s1), [S7](#source-s7) |
| [F32](../features/f32.md) | partial | Compiler/formatter; whole IDE/REPL not established. | [S2](#source-s2) |
| [F33](../features/f33.md) | partial | C generation, host toolchain-dependent. | [S1](#source-s1) |
| [F34](../features/f34.md) | unknown | Checked agent repair system not established. | unverified |

## Source S1

[Project rationale and limits](https://raw.githubusercontent.com/google/wuffs/main/README.md)

Inspected: Library/language distinction, C generation, restricted power, bugs and API stability warnings.

Limits: Project safety/performance claims are not independently reproduced.

## Source S2

[Language guide](https://raw.githubusercontent.com/google/wuffs/main/doc/wuffs-the-language.md)

Inspected: Structs, method-only functions, named args, arrays/slices, effects, loops and formatting.

Limits: Compact guide; not a complete formal specification.

## Source S3

[Hermeticity](https://raw.githubusercontent.com/google/wuffs/main/doc/note/hermeticity.md)

Inspected: No ambient system calls, allocation, mutable globals, callbacks or unbounded recursion.

Limits: Source restriction is not an OS sandbox for a host application.

## Source S4

[Coroutines](https://raw.githubusercontent.com/google/wuffs/main/doc/note/coroutines.md)

Inspected: Suspension/resumption, receiver state, no recursive coroutines and fact invalidation.

Limits: Buffer streaming, not a general task scheduler.

## Source S5

[Facts](https://raw.githubusercontent.com/google/wuffs/main/doc/note/facts.md)

Inspected: Bounds/null facts, mutation invalidation, join intersection and loop invariants.

Limits: Explicit TODO for exact invalidation rules prevents proof-completeness claims.

## Source S6

[Memory safety](https://raw.githubusercontent.com/google/wuffs/main/doc/note/memory-safety.md)

Inspected: Caller-owned buffers, no saved dynamic pointers, allocation-free APIs and thread boundary.

Limits: Unsafe host makes whole application unsafe; partial initialization exists.

## Source S7

[Library guide](https://raw.githubusercontent.com/google/wuffs/main/doc/wuffs-the-library.md)

Inspected: Generated codec APIs versus hand-written convenience helpers.

Limits: Helper code does not automatically inherit language guarantees.

## Source S8

[Image decoder API](https://raw.githubusercontent.com/google/wuffs/main/doc/std/image-decoders.md)

Inspected: Common decoder protocol, coroutine call ordering, error-disabled state and reinitialization/stream rewind.

Limits: Current documentation, not a replay of every format.

## Source S9

[GIF decoder interface implementation](https://raw.githubusercontent.com/google/wuffs/main/std/gif/decode_gif.wuffs)

Inspected: Source declaration implements base.image_decoder and checked state/field declarations.

Limits: Selected source sections, not a whole decoder audit.

## Source S10

[Stable v0.3 C interface dispatch](https://raw.githubusercontent.com/google/wuffs/main/release/c/wuffs-v0.3.c)

Inspected: Decoder vtable fields/initialization and image_decoder decode_image_config dispatch through function pointers.

Limits: Inspected named generated-code regions only, not all 46,000 lines or compilation. Stable C ABI and rolling Wuffs source are separate snapshots.
