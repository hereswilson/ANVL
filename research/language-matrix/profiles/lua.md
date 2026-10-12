# Lua research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/lua.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: Lua 5.4 manual/readme; 5.4.9 lgc.c inspected; Programming in Lua chapter is historical and not a current API specification. 2026-10-12 check: Lua 5.5.1 is current and 5.4.9 is the final 5.4 release [S8]; selected 5.5 language sections were checked and F01 updated for global declarations; other cells remain 5.4-scoped.

[Source record](../records/lua.json)

## Design

A compact extension language delegates policy to its host instead of providing every application facility in the core. [S1](#source-s1), [S2](#source-s2)

## Implementation

The distributed source yields an interpreter, bytecode compiler and library. The inspected collector switches strategies when minor collections fail to reclaim enough relative to traversal; those heuristics are workload-specific. [S4](#source-s4), [S5](#source-s5)

## Strengths

The small embedding boundary is a useful ANVL baseline for startup, dependency count and in-process integration. [S2](#source-s2), [S3](#source-s3)

## Tradeoffs

Compact dynamic mechanisms shift obligations to host contracts. GC policy and foreign-resource lifetime are different concerns; collector tunability is not a real-time guarantee. [S1](#source-s1), [S3](#source-s3), [S4](#source-s4)

## Worked boundary

An errored or permanently suspended coroutine can leave pending close variables until explicitly closed. A host API granting file or process access defeats a supposedly restricted script environment. Re-running LuaRocks with --pin is an update action, not frozen replay; a rockspec's command backend can execute arbitrary build/install commands. [S1](#source-s1), [S3](#source-s3), [S6](#source-s6), [S7](#source-s7)

## Alternatives

Compare a C-ABI embedding library with process isolation or Wasm for hostile extensions; do not equate a lighter embedding API with sandbox security.

## ANVL implications

B5/B7/B10: keep F20/F22/F33 lifecycle and authority contracts explicit; investigate a small embeddable ANVL profile without adopting Lua's unchecked types.

## Experiment

Unrun proposal: freeze host allocation/open-handle counters, yield/error/abandon schedules and denied-operation cases. Leak, double-close, unauthorized host access or unacceptable tail latency falsifies the embedding candidate.

## AI native considerations

Hypothesis: a small stable host vocabulary reduces agent API mistakes; dynamic metatables and runtime loading create counterexamples requiring actual traces and boundary validation. [S1](#source-s1), [S3](#source-s3)

## Open questions

External supervision is not selected for F27. Lua 5.4 C API and inspected collector/build/package paths form the documentary scope; signing policy, target ABI and GC/latency remain future deployment qualification, not claims of a sandbox.

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Mutable lexical bindings and expressions form a dynamically typed sequential core. Lua 5.5 adds optional global declarations (global, global<const>); inside their scope undeclared free names are errors, and for-loop control variables are read-only. | [S1](#source-s1), [S9](#source-s9) |
| [F02](../features/f02.md) | language | While/repeat/numeric-for/generic-for support repetition and explicit break/return exits. | [S1](#source-s1) |
| [F03](../features/f03.md) | partial | Tables/multiple returns; no checked algebraic exhaustiveness. | [S1](#source-s1) |
| [F04](../features/f04.md) | language | Tables supply indexed/associative storage. | [S1](#source-s1) |
| [F05](../features/f05.md) | partial | Byte strings, UTF-8 and packing libraries. | [S1](#source-s1) |
| [F06](../features/f06.md) | partial | Configurable integer/float widths; integer overflow wraps. | [S1](#source-s1) |
| [F07](../features/f07.md) | language | First-class functions capture lexical upvalues for higher-order use. | [S1](#source-s1) |
| [F08](../features/f08.md) | partial | Iterators and coroutines; not every comprehension form. | [S1](#source-s1) |
| [F09](../features/f09.md) | partial | Varargs/multiple results; named arguments use table conventions. | [S1](#source-s1) |
| [F10](../features/f10.md) | partial | Tables hold object-like state while closures hide captured values; no class declaration is required. | [S1](#source-s1) |
| [F11](../features/f11.md) | partial | Colon-call syntax supplies a receiver argument; metatable lookup provides property/method behavior. | [S1](#source-s1) |
| [F12](../features/f12.md) | partial | Metamethod conventions supply dynamic protocols, not statically checked trait constraints. | [S1](#source-s1) |
| [F13](../features/f13.md) | language | Runtime table/metatable lookup selects behavior for heterogeneous values. | [S1](#source-s1) |
| [F14](../features/f14.md) | partial | Delegation through metatables can model inheritance; this is a library convention, not nominal class inheritance. | [S1](#source-s1) |
| [F15](../features/f15.md) | absent | Dynamically typed functions can be reused across values; no static generic parameter/inference system is supplied. | [S1](#source-s1) |
| [F16](../features/f16.md) | absent | Values have runtime types and nil; the core has no static structural/union narrowing declarations. | [S1](#source-s1) |
| [F17](../features/f17.md) | absent | The reviewed dynamic core has no static associated-type/GADT/type-computation system. | [S1](#source-s1) |
| [F18](../features/f18.md) | partial | Lexical scope and module loading; not static package visibility. | [S1](#source-s1) |
| [F19](../features/f19.md) | absent | Core references carry no static borrow checking. | [S1](#source-s1) |
| [F20](../features/f20.md) | language | Close variables support scope cleanup; suspended coroutines need care. | [S1](#source-s1) |
| [F21](../features/f21.md) | language | Incremental/generational collector manages shared object graphs. | [S4](#source-s4) |
| [F22](../features/f22.md) | partial | Host C API/userdata; host code remains trusted. | [S1](#source-s1), [S3](#source-s3) |
| [F23](../features/f23.md) | language | Protected calls, error objects and nil. | [S1](#source-s1) |
| [F24](../features/f24.md) | partial | Host-selected environment limits names, not complete effect isolation. | [S1](#source-s1), [S3](#source-s3) |
| [F25](../features/f25.md) | partial | Coroutines suspend/resume cooperatively; they do not imply native threads or structured child-task ownership. | [S1](#source-s1) |
| [F26](../features/f26.md) | partial | Coroutines share the host execution context; parallel isolation and synchronization are host/library concerns. | [S1](#source-s1) |
| [F27](../features/f27.md) | unknown | Supervision/distributed upgrade framework not inspected. | unverified |
| [F28](../features/f28.md) | partial | Runtime load compiles code; hygienic compile-time macros not established. | [S1](#source-s1) |
| [F29](../features/f29.md) | language | Metatables and debug facilities enable dynamic introspection. | [S1](#source-s1) |
| [F30](../features/f30.md) | partial | IO/OS/text libraries; network/database integrations are separate. | [S1](#source-s1) |
| [F31](../features/f31.md) | tooling | LuaRocks rockspecs specify dependency ranges/build rules; make uses an existing luarocks.lock, while --pin deliberately recomputes it. Build commands execute host code. | [S6](#source-s6), [S7](#source-s7) |
| [F32](../features/f32.md) | tooling | Interpreter/debug library and LuaRocks test backends provide diagnostics and test execution; default Busted/script detection depends on project files. | [S1](#source-s1), [S6](#source-s6) |
| [F33](../features/f33.md) | language | ISO C library intended for embedding; build/link choices remain platform-specific. | [S2](#source-s2), [S5](#source-s5) |
| [F34](../features/f34.md) | partial | Small host surface helps bounded integration; dynamic dispatch requires runtime evidence. | [S2](#source-s2), [S3](#source-s3) |

## Source S1

[Reference manual](https://www.lua.org/manual/5.4/manual.html)

Inspected: Types/metatables, errors, GC, close variables, coroutines, function/module/library/C-API sections.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S2

[About Lua](https://www.lua.org/about.html)

Inspected: Embedding goals and implementation portability, not independently measured performance.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S3

[C API introduction](https://www.lua.org/pil/24.html)

Inspected: Historical host-versus-extension API design rationale.

Limits: Historical book edition; do not infer current API signatures.

## Source S4

[Collector implementation](https://www.lua.org/source/5.4/lgc.c.html)

Inspected: 5.4.9 generational/full collection mode transitions and workload heuristic comments.

Limits: Selected collector paths; not a whole-runtime correctness audit.

## Source S5

[Build readme](https://www.lua.org/manual/5.4/readme.html)

Inspected: ISO C source distribution, interpreter/compiler/library outputs, platform and dynamic linking instructions.

Limits: Selected documentary sections; no compiler/runtime execution in this pass.

## Source S6

[LuaRocks rockspec](https://github.com/luarocks/luarocks/blob/main/docs/rockspec_format.md)

Inspected: Version constraints, Lua/external/build dependencies, build command backend and test rules.

Limits: Selected documentary review, no runtime execution.

## Source S7

[LuaRocks make implementation](https://raw.githubusercontent.com/luarocks/luarocks/main/src/luarocks/cmd/make.lua)

Inspected: Command options/help and opts dispatch for authoritative lockfile and --pin override.

Limits: Selected rolling source path, not an executed dependency resolver or pinned commit audit.

## Source S8

[Lua versions](https://www.lua.org/versions.html)

Inspected: Lua 5.5 released 2025-12-22, current 5.5.1 (2026-08-03); 5.4.9 (2026-08-25) final 5.4 release.

Limits: Version history only.

## Source S9

[Lua 5.5 reference manual](https://www.lua.org/manual/5.5/manual.html)

Inspected: Sections 2-4: global declarations, const/close, read-only for-loop variables, _ENV, coroutines, closures, error handling.

Limits: Fetched text ended in section 4.6; library chapter not read; no execution.
