# COBOL research profile

Generated from the linked research record; no new runtime qualification.

[Matrix](../MATRIX.md) · [Individual subfeatures](../detail-profiles/cobol.md) · [Research method](../README.md)

State: **documented_review**. Reviewed: 2026-10-12 UTC. Scope: GnuCOBOL 3.2-Final guide revised 2026-09-08 (3.3/4.0 material explicitly tentative), older 3.1 guide and compiler manual; separate RM/COBOL 12.17 May2020 arithmetic, historical Micro Focus ISO2002 OO, and Visual COBOL 4.0 JVM examples in a 2021 vendor book. Dialects are not one composite implementation; IBM arithmetic is not qualified. 2026-10-12 check: ISO/IEC 1989:2023 (edition 3, published 2023-01, marked to be revised) is the current standard, but GnuCOBOL 3.2 (28 Jul 2023) is still the current release and claims only selected COBOL 2014/2023 items, not 2023 conformance [S9,S10,S11]; added table search/sort, bounds-check and declaratives evidence; no execution.

[Source record](../records/cobol.json)

## Design

Explicit business records and decimal policies serve data-processing workloads; compatibility is dialect- and encoding-sensitive [S1](#source-s1), [S2](#source-s2).

## Implementation

GnuCOBOL lowers to C; source and flags select static versus dynamic calls [S2](#source-s2). The revised guide separates released and tentative facilities [S7](#source-s7). Managed Visual COBOL is a distinct JVM implementation with host metadata/GC, not a feature extension automatically available to GnuCOBOL [S8](#source-s8).

## Strengths

Record/file organization and explicit rounding expose business concerns directly [S1](#source-s1). The lesson is precise policy, not copying verbosity.

## Tradeoffs

Overlaid storage and dialect options complicate migration; numeric equality need not mean byte equivalence [S1](#source-s1), [S4](#source-s4). Managed interoperation changes runtime/GC dependencies, while native code retains different storage obligations [S8](#source-s8).

## Worked boundary

Worked arithmetic case: RM12.17 SIZE ERROR can preserve an overflowing receiver while updating another, not roll back the statement [S5](#source-s5). Worked serialization case: reusing an oversized JSON output buffer can retain old trailing bytes; send only the generated length or initialize it. Documented JSON PARSE syntax presently raises an exception rather than parsing [S7](#source-s7).

## Alternatives

Compare scaled integers, an established decimal library and generated checked record adapters with explicit rounding, range and encoding [S4](#source-s4).

## ANVL implications

F03/F05/F06/F22/P05/P07 route B2/B6/B7/B9. Prefer library/interop and versioned migrations; new native decimal semantics remain gated [S4](#source-s4). B2/B6 compare checked decimal transactions against per-receiver partial update; B4 records OO as a dialect facility instead of reimplementing another object family [S5](#source-s5), [S6](#source-s6).

## Experiment

B2/B9 freeze decimal strings and record versions, then inject overflow, encoding errors and partial updates [S4](#source-s4), [S5](#source-s5). B7 tests short JSON output into a formerly longer buffer and rejects an unavailable parser before cost measurements [S7](#source-s7).

## AI native considerations

Agent-generated copybook adapters cannot infer business rounding or encoding from names. P05 requires version-specific mapping and independent value/byte oracles [S4](#source-s4).

## Open questions

Documented within the named dialect/version scope, not all COBOL products. IBM precision remains unqualified because its page body was inaccessible; RM12.17 is an explicit alternate, not a substitute [S3](#source-s3), [S5](#source-s5). Advanced type computation, structured concurrency, distributed recovery and agent advantage remain unestablished. Current vendor releases require refreshed sources before selection [S8](#source-s8). ISO/IEC 1989:2023 is the current standard, yet the current GnuCOBOL release predates it and claims only selected 2014/2023 items; standard-level claims must not be read as GnuCOBOL behavior [S9](#source-s9), [S10](#source-s10).

## Feature detail

| Feature | Availability | Scope and limits | Sources |
| --- | --- | --- | --- |
| [F01](../features/f01.md) | language | Bindings/arithmetic/conditions/procedures. | [S1](#source-s1) |
| [F02](../features/f02.md) | language | PERFORM repetition and explicit exits. | [S1](#source-s1) |
| [F03](../features/f03.md) | partial | Records/REDEFINES; overlays not checked variants. | [S1](#source-s1) |
| [F04](../features/f04.md) | partial | OCCURS tables with sequential SEARCH, binary SEARCH ALL and a table form of SORT; subscript checks depend on --debug/-fec options; no standard map/set suite established. | [S1](#source-s1), [S2](#source-s2) |
| [F05](../features/f05.md) | partial | Strings, packed/display data and encoding-sensitive records; current guide documents JSON generation but says JSON PARSE is not implemented in the runtime. Unicode/regex breadth unqualified. | [S1](#source-s1), [S7](#source-s7) |
| [F06](../features/f06.md) | partial | Decimal/rounding/size errors; precision vendor-specific. | [S1](#source-s1), [S5](#source-s5) |
| [F07](../features/f07.md) | partial | PROGRAM-POINTER can target program/function/entry; this is not the unsupported FUNCTION-POINTER spelling, nor evidence of lexical closures. | [S7](#source-s7) |
| [F08](../features/f08.md) | partial | Separate Visual COBOL JVM iterator syntax lowers to Java Iterable/Iterator; GnuCOBOL lazy-generator support not established. | [S8](#source-s8) |
| [F09](../features/f09.md) | partial | USING parameters/optional forms; ergonomic bundle partial. | [S1](#source-s1) |
| [F10](../features/f10.md) | partial | Programs plus OO class/factory construction in separate dialect. | [S1](#source-s1), [S6](#source-s6) |
| [F11](../features/f11.md) | partial | Methods in Micro Focus OO dialect. | [S6](#source-s6) |
| [F12](../features/f12.md) | partial | OO interfaces; generic constraints not established. | [S6](#source-s6) |
| [F13](../features/f13.md) | partial | Dynamic CALL plus dialect-specific object polymorphism. | [S2](#source-s2), [S6](#source-s6) |
| [F14](../features/f14.md) | partial | OO dialect inheritance; not GnuCOBOL claim. | [S6](#source-s6) |
| [F15](../features/f15.md) | partial | Visual COBOL JVM typed generic iterator interoperation is documented; generic inference/specialization breadth unqualified. | [S8](#source-s8) |
| [F16](../features/f16.md) | partial | Storage overlays/condition tests; checked unions unestablished. | [S1](#source-s1) |
| [F17](../features/f17.md) | unknown | Not established in this source review; see open_questions before relying on this capability. | unverified |
| [F18](../features/f18.md) | partial | Programs/copybooks; full module semantics differ by dialect. | [S1](#source-s1), [S2](#source-s2) |
| [F19](../features/f19.md) | partial | Explicit pointers/storage; checked ownership unestablished. | [S1](#source-s1) |
| [F20](../features/f20.md) | partial | Explicit file/storage release; automatic scoped cleanup unestablished. | [S1](#source-s1) |
| [F21](../features/f21.md) | partial | Managed Visual COBOL uses host GC; not a guarantee for native storage or deterministic external-resource release. | [S6](#source-s6), [S8](#source-s8) |
| [F22](../features/f22.md) | partial | Foreign CALL/layout; atomics/freestanding unreviewed. | [S1](#source-s1), [S2](#source-s2) |
| [F23](../features/f23.md) | language | Status/exception/size-error clauses. | [S1](#source-s1) |
| [F24](../features/f24.md) | partial | Checked arithmetic clauses; general effects unestablished. | [S1](#source-s1) |
| [F25](../features/f25.md) | unknown | Not established in this source review; see open_questions before relying on this capability. | unverified |
| [F26](../features/f26.md) | partial | File/record locking; source actor model unestablished. | [S1](#source-s1) |
| [F27](../features/f27.md) | unknown | Not established in this source review; see open_questions before relying on this capability. | unverified |
| [F28](../features/f28.md) | partial | COPY/REPLACE and conditional compilation. | [S1](#source-s1) |
| [F29](../features/f29.md) | partial | Managed class/method/field metadata in Visual COBOL; general reflection policy not qualified. | [S8](#source-s8) |
| [F30](../features/f30.md) | partial | Files/time/environment plus JSON generation; databases/network require integrations. GnuCOBOL JSON parser grammar does not establish runtime support. | [S1](#source-s1), [S7](#source-s7) |
| [F31](../features/f31.md) | partial | GnuCOBOL dialect/build controls; vendor book demonstrates Maven-consumable JVM artifacts, not a universal COBOL registry. | [S2](#source-s2), [S8](#source-s8) |
| [F32](../features/f32.md) | tooling | Compiler diagnostics, source mapping and runtime tracing. | [S2](#source-s2) |
| [F33](../features/f33.md) | partial | GnuCOBOL generates C/native modules; separate Visual COBOL targets JVM bytecode. Runtime/interop contracts remain product-specific. | [S2](#source-s2), [S8](#source-s8) |
| [F34](../features/f34.md) | unknown | AI migration accuracy not established. | unverified |

## Source S1

[GnuCOBOL programmer guide](https://gnucobol.sourceforge.io/HTML/gnucobpg.html)

Inspected: Data records, PERFORM/CALL, file organizations, REDEFINES, SIGN, ROUNDED and SIZE ERROR.

Limits: Older guide; selected clauses, not all dialects.

## Source S2

[GnuCOBOL compiler manual](https://gnucobol.sourceforge.io/doc/gnucobol.html)

Inspected: C generation, static/dynamic calls, tracing and dialect flags.

Limits: No current compiler binary or cross-vendor equivalence run.

## Source S3

[IBM SIZE ERROR page](https://www.ibm.com/docs/en/cobol-zos/6.4.0?topic=operations-size-error-phrases)

Inspected: Fetch attempted, no usable body.

Limits: Blocked; cannot support feature facts.

## Source S4

[Inherited COBOL screening](../../languages/cobol.md)

Inspected: Decimal/layout/migration counterexamples and unresolved vendor precision.

Limits: Inherited source findings, no runtime execution.

## Source S5

[RM/COBOL 12.17 reference](https://www.microfocus.com/documentation/rm-cobol/1217/RMC-LRM.pdf)

Inspected: 2020 manual: arithmetic modes/composite size, rounding, SIZE ERROR, overlap and DIVIDE remainder rules.

Limits: Distinct vendor/version; cannot substitute for IBM arithmetic mode.

## Source S6

[Micro Focus OO COBOL concepts](https://www.microfocus.com/documentation/reuze/60d/opconc.htm)

Inspected: ISO2002-style classes/factories/instances, methods/interfaces, inheritance and polymorphism.

Limits: Historical vendor dialect; not GnuCOBOL support or current Visual COBOL qualification.

## Source S7

[GnuCOBOL 3.2-Final Programmer's Guide, revised 8 September 2026](https://sourceforge.net/p/gnucobol/code/HEAD/tree/external-doc/guide/PDFs/gnucobpg-letter.pdf?format=raw)

Inspected: Title/version caveats, program/function declarations and pointers, intrinsic catalog, JSON GENERATE/PARSE and implementation-status appendix.

Limits: Selected sections of 852 pages; 3.3/4.0 additions tentative, not a runtime execution or an ISO-wide conformance claim.

## Source S8

[Visual COBOL: New Application Modernization Tools for the Java Developer](https://www.microfocus.com/media/documentation/visual-cobol-new-application-modernization-tools-for-the-java-developer-documentation.pdf)

Inspected: 2021 book: Visual COBOL 4.0 scope, JVM compilation, managed metadata/GC, iterator lowering, Java interoperation and Maven packaging.

Limits: Selected chapters; historical vendor/version, not current product qualification or GnuCOBOL facilities.

## Source S9

[ISO/IEC 1989:2023 catalogue entry](https://www.iso.org/standard/74527.html)

Inspected: Fetched 2026-10-12: edition 3 published 2023-01, replaces ISO/IEC 1989:2014, stage 90.92 "to be revised" with a DIS 1989 expected; abstract scope and exclusions.

Limits: Catalogue abstract only; the standard text was not read and no implementation conformance follows.

## Source S10

[GnuCOBOL project home page](https://gnucobol.sourceforge.io/)

Inspected: Fetched 2026-10-12: current release 3.2 (released 28 July 2023) recommended for all users; NIST COBOL 85 test claim; COBOL 2014 compiler-directing feature set; LINE SEQUENTIAL file I/O changes "per COBOL2023".

Limits: Project self-description; no claim of COBOL 2014 or COBOL 2023 conformance and no conformance certification.

## Source S11

[GnuCOBOL release folders](https://sourceforge.net/projects/gnucobol/files/gnucobol/)

Inspected: Fetched 2026-10-12: release folders up to 3.2 (2023-07-28); no 3.3 folder; nightly_snapshots folder modified 2025-12-15.

Limits: Folder listing only; snapshot contents and tentative 3.3/4.0 features not qualified.
