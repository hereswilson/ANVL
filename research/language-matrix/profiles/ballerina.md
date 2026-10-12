# Ballerina research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/ballerina.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Rolling Swan Lake guides; current line is Swan Lake Update 13 (2201.13.0 release notes, 2201.13.6 newest patch listed) [S15]; old master spec identifies itself as 2022R4 preview; the LLM natural expressions tutorial was written for experimental 2201.13.0-m3+ milestones, and natural expressions shipped in 2201.13.0 but remain experimental behind --experimental. 2026-10-12 check: F04 note gained map insertion order; F34 note updated; no support changes.

[Source record](../records/ballerina.json)

## Design

Network-oriented typed programming combines structural data, explicit errors, service objects and concurrency isolation in one source model. [S1](#source-s1), [S3](#source-s3), [S5](#source-s5), [S6](#source-s6)

## Implementation

Remote calls have distinct syntax and service lifecycle hooks. Isolation is checked under conditions on receivers and arguments; a function modifier alone does not prove arbitrary shared data safe. [S5](#source-s5), [S6](#source-s6)

## Strengths

Visible network boundaries, integrated API schemas and typed failure results are strong candidates for consistent human/agent tooling. [S3](#source-s3), [S6](#source-s6), [S8](#source-s8)

## Tradeoffs

A service-oriented core can burden non-network domains. Isolation constraints and limited dependent-return mechanisms complicate generalization; integrated tooling still needs explicit update policy. [S1](#source-s1), [S4](#source-s4), [S5](#source-s5), [S9](#source-s9)

## Worked boundary

Dependencies.toml is not exact reproducibility by default: patch/minor resolution can advance without sticky mode. An isolated function cannot safely consume arbitrary shared mutable arguments. A non-optional handle can hold Java null; checked and unchecked Java exceptions map to different Ballerina failure paths. [S5](#source-s5), [S7](#source-s7), [S12](#source-s12)

## Alternatives

Compare ordinary typed libraries with language-level remote syntax; compare exact lock/update commands with convenience auto-updates; keep nominal and structural schemas as competing candidates.

## ANVL implications

B4/B5/B6/B7/B9: pressure-test structural contracts, visible remote effects and exact resolution under existing F16/F24/F26/F31. Treat experimental model-call syntax as research, not an ANVL commitment.

## Experiment

Unrun proposal: freeze two repository snapshots with a newer compatible package, an aliased mutable service receiver, invalid network payloads and semantically false but well-shaped LLM data. Unexpected dependency drift or accepted unsafe aliasing falsifies transfer claims.

## AI native considerations

Natural expressions demonstrate typed model integration, not proof that models are truthful. ANVL should distinguish structured output acceptance, factual validation, permissions and reproducibility. [S10](#source-s10)

## Open questions

Exact compiler/spec/experimental-LLM version alignment must be pinned before trials. F27 durable supervision remains unselected; native-image compatibility and collector/resource costs are unrun workload questions, not undocumented existence.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Typed bindings/functions and expression evaluation form ordinary computation. | [S1](#source-s1), [S2](#source-s2) |
| [F02](../features/f02.md) | language | While/foreach plus break/continue/return provide conventional repetition and exits. | [S1](#source-s1), [S2](#source-s2) |
| [F03](../features/f03.md) | language | Records, tuples and binding-pattern matching. | [S2](#source-s2), [S4](#source-s4) |
| [F04](../features/f04.md) | language | Arrays/maps and keyed tables with structural keys; map iteration follows field-insertion order and tables keep member order. | [S3](#source-s3), [S1](#source-s1) |
| [F05](../features/f05.md) | partial | The 2023R1 spec defines immutable Unicode-scalar strings and Unicode-mode regex semantics; binary/host conversions retain explicit boundary rules. | [S13](#source-s13) |
| [F06](../features/f06.md) | partial | 2023R1 defines signed64 int, binary64 float and decimal values; not a general SIMD/arbitrary-precision promise. | [S13](#source-s13) |
| [F07](../features/f07.md) | language | Function values/closures and object methods. | [S4](#source-s4) |
| [F08](../features/f08.md) | language | Query expressions transform collections; stream generators may terminate with errors. | [S3](#source-s3) |
| [F09](../features/f09.md) | language | Named/default/rest arguments, spread and included-record parameters. | [S4](#source-s4) |
| [F10](../features/f10.md) | language | Classes construct objects with explicit initializer failure. | [S2](#source-s2) |
| [F11](../features/f11.md) | partial | Object methods and member access; extension/property bundle only partly reviewed. | [S2](#source-s2), [S4](#source-s4) |
| [F12](../features/f12.md) | language | Structural object contracts can be constrained by distinct nominal identity. | [S1](#source-s1), [S3](#source-s3) |
| [F13](../features/f13.md) | language | Object values dispatch methods through their structural API; distinct identity is an additional compatibility boundary. | [S1](#source-s1), [S3](#source-s3) |
| [F14](../features/f14.md) | partial | Interface/type inclusion is supported; implementation inheritance is explicitly unsupported. | [S4](#source-s4) |
| [F15](../features/f15.md) | partial | Typed collections and contextual type inference; general user-defined generic abstraction not qualified. | [S3](#source-s3), [S4](#source-s4) |
| [F16](../features/f16.md) | language | Union/optional types and is-based narrowing. | [S2](#source-s2) |
| [F17](../features/f17.md) | partial | typedesc-dependent return support is restricted; documented ensureType implementation is external. | [S4](#source-s4) |
| [F18](../features/f18.md) | language | Packages/modules organize imports and public interfaces. | [S1](#source-s1), [S9](#source-s9) |
| [F19](../features/f19.md) | partial | readonly/isolation restrict shared mutation; not a general borrow/lifetime system. | [S5](#source-s5) |
| [F20](../features/f20.md) | partial | Service listener lifecycle is defined; general deterministic destruction not established. | [S6](#source-s6) |
| [F21](../features/f21.md) | partial | JVM profile inherits managed reachability/GC; native-image embeds a runtime too. Isolation restrictions are not deterministic destruction. | [S11](#source-s11), [S14](#source-s14) |
| [F22](../features/f22.md) | partial | Java FFI handle values identify foreign receivers and can contain Java null; overload and checked-exception declarations must match Java APIs. | [S12](#source-s12) |
| [F23](../features/f23.md) | language | Native errors/check propagation coexist with panic; Java unchecked exceptions become panic, checked exceptions require an error return alternative. | [S2](#source-s2), [S12](#source-s12) |
| [F24](../features/f24.md) | partial | Isolation and visible remote operations encode some effects, not complete authority enforcement. | [S5](#source-s5), [S6](#source-s6) |
| [F25](../features/f25.md) | partial | start/future/wait/cancel exist; repeated wait errors and cancellation semantics need workload qualification. | [S2](#source-s2) |
| [F26](../features/f26.md) | language | Workers, isolated state and constrained lock operations support concurrent code. | [S1](#source-s1), [S5](#source-s5) |
| [F27](../features/f27.md) | unknown | Full supervision/durable recovery/upgrade contracts not reviewed. | unverified |
| [F28](../features/f28.md) | tooling | Schema/API binding generators are integrated; general macro system unestablished. | [S9](#source-s9) |
| [F29](../features/f29.md) | partial | Type descriptors expose runtime type information; reflective authority requires separate review. | [S4](#source-s4) |
| [F30](../features/f30.md) | library | Network clients/listeners and observability integrations are documented library facilities. | [S6](#source-s6), [S8](#source-s8) |
| [F31](../features/f31.md) | tooling | Central package tooling and dependency graph/semver commands; default lock policy allows upgrades. | [S7](#source-s7), [S9](#source-s9) |
| [F32](../features/f32.md) | tooling | Integrated build/test/format/doc; shell/profiler marked experimental in CLI listing. | [S9](#source-s9) |
| [F33](../features/f33.md) | partial | Default build emits an uber JAR; --graalvm makes a host-local AOT executable containing runtime/dependencies and warns for incompatible packages. | [S11](#source-s11) |
| [F34](../features/f34.md) | partial | Natural expressions (released in 2201.13.0 but still experimental behind --experimental) return typed data or error; correctness, prompt safety and repair gains unproven. | [S10](#source-s10), [S15](#source-s15) |

## Source S1

[Language specification](https://ballerina.io/spec/lang/master/)

Inspected: Version header and type/expression/module/concurrency structure.

Limits: 2022R4 preview, not proof of current implementation conformance.

## Source S2

[Language basics](https://ballerina.io/learn/language-basics/)

Inspected: Loops, records/classes, nil/unions, error/check and start/wait/cancel.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S3

[Data](https://ballerina.io/learn/data/)

Inspected: Tables, readonly keys, query expressions, streams and error termination.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S4

[Advanced features](https://ballerina.io/learn/advanced-general-purpose-language-features/)

Inspected: Named/default/rest calls, record inclusion, structural object typing, distinct types and limited dependent returns.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S5

[Concurrency](https://ballerina.io/learn/concurrency/)

Inspected: readonly, isolated functions/objects, lock and safe transfer constraints.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S6

[Network interaction](https://ballerina.io/learn/network-interaction/)

Inspected: Remote methods, services/listeners and response lifetime limitations.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S7

[Dependencies](https://ballerina.io/learn/manage-dependencies/)

Inspected: Default patch/minor updates, locked minimums and sticky resolution.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S8

[Observability](https://ballerina.io/learn/overview-of-ballerina-observability/)

Inspected: Enabling metrics/logs/traces and provider setup.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S9

[CLI](https://ballerina.io/learn/cli-commands/)

Inspected: build/test/format, dependency graph, semver, schema binding generation and experimental shell/profiler.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S10

[Natural expressions](https://ballerina.io/learn/work-with-llms-using-natural-expressions/)

Inspected: Experimental prerequisite and typed LLM result/error example.

Limits: Tutorial, not a semantic correctness or security proof for model output.

## Source S11

[GraalVM executable profile](https://ballerina.io/learn/graalvm-executable-overview/)

Inspected: JAR versus AOT/native-image pipeline, retained runtime/dependencies and compatibility warnings.

Limits: Author performance/attack-surface praise not treated as measured advantage.

## Source S12

[Foreign Java interface](https://ballerina.io/learn/ballerina-ffi/)

Inspected: Java handle receivers, overload selection, checked/unchecked failures and foreign null handling.

Limits: Selected documentary review, no runtime execution.

## Source S13

[2023R1 specification](https://ballerina.io/spec/lang/2023R1/)

Inspected: Selected lexical, numeric and string sections: signed64 int, binary64 float, decimal and Unicode scalar strings.

Limits: Selected historical release spec; rolling guide/extensions may be newer.

## Source S14

[JVM collection](https://docs.oracle.com/en/java/javase/25/gctuning/introduction-garbage-collection-tuning.html)

Inspected: Inherited JVM dynamic allocation/reachability/reclamation model.

Limits: Host-runtime evidence only; no Ballerina-specific collector audit.

## Source S15

[Swan Lake Update 13 (2201.13.0) release notes](https://ballerina.io/downloads/swan-lake-release-notes/swan-lake-2201.13.0/)

Inspected: Update 13 release; natural expressions and compile-time code generation are experimental behind --experimental; navigation lists 2201.13.6.

Limits: Release note; no date shown; no execution.
