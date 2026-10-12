# C

Catalogued 2026-09-29 from the 2026-09-06 inventory/2026-09-25 routing review.
Deepened 2026-09-29: representation, arithmetic boundaries, allocation and interop.
F05/F06/F19/F20/F22/F23/F33; B1/B2/B5/B6/B7/B10. Selected questions only.

[Language index](README.md) · [Feature status](../language-feature-inventory-2026.md) · [Integration view](../feature-comparison-and-prospects-2026.md#integration-candidate-view)

## Primary evidence and contrary limits

[C23 N3096](https://www.open-std.org/jtc1/sc22/wg14/www/docs/n3096.pdf), working
draft dated 2023-04-01, selected 6.2.6.1, 7.20 and memory-management text:

- Struct/union padding can take unspecified values after a store. Member-value
  equality is not a bytewise serialization or equality contract.
- The checked add/subtract/multiply macros report representability and store a
  wrapped result on overflow. A checked foreign operation is not automatically
  ANVL's failure/commit policy.
- Failed nonzero-size realloc leaves the old allocation unchanged. Overwriting
  the sole owner pointer before checking the returned null can lose ownership.
  This draft makes zero-size realloc undefined; do not infer one universal
  allocation contract across historical C versions.

These are strengths in explicit representation/control and useful primitive
contracts, with obligations exposed rather than solved by the ABI. A draft is not
a compiler-support matrix or public ANVL interface. Full atomics/provenance,
freestanding libraries and the published standard are not reviewed here.

[GCC warnings](https://gcc.gnu.org/onlinedocs/gcc/Warning-Options.html), rolling
documentation, distinguishes required diagnostics from optional warnings; not all
warnings are enabled by Wall, and optimization can affect effectiveness. Clang's
[UBSan checks](https://clang.llvm.org/docs/UndefinedBehaviorSanitizer.html) likewise
have distinct groups and bounds coverage. Our inference: a warning-free or sampled
sanitizer-clean adapter is not a safety proof; test the explicit trust boundary.
Neither document certifies the installed toolchain's complete analysis coverage.

[Ritchie's 1993 history](https://cm-bell-labs.github.io/who/dmr/chist.html), selected
origins/early implementation/portability discussion, ties early design choices to
very small machines and one-pass compilation. Portability became a later concern.
The lesson is to distinguish durable low-level interfaces from historical compiler
constraints; not to reproduce old syntax because it was successful. No modern
comparative productivity or adoption-causation result follows from the account.

## Overlap, hypothesis and development route

[Fortran](fortran.md), [COBOL](cobol.md) and [Zig](zig.md) supply related layout/
adapter cases. Reuse F22/B7 and the
[native closeout](../../experiments/native-backend-001/closeout/research.md): its
dated C/GCC control, explicit layout queries and compiled faults are inherited
finite evidence, not freshly rerun or a production/general FFI. Direct LLVM stays
selected. This screening ran no new C program.

Our hypothesis: a narrow ABI plus checked adapters can preserve ecosystem access
without importing ambient pointer/overflow assumptions into ordinary ANVL. Compare
explicit copied codecs, scoped validated views and generated contract-bound
adapters, with the existing component boundary as a containment alternative.
Literal bytes, wrong length/alignment, failure-after-partial-write and escaped
lifetime cases precede startup/call/memory measurements. AI can propose wrappers;
it cannot infer missing ownership, target or permission contracts from a C header.

**Prefer library/interop; retain checked source semantics and explicit target
contracts; decline treating raw C layout as a wire format.** PROCESS-018 owns
screening. B2/B6 owns arithmetic/output-on-failure before API publication; B5/B7
owns allocator/ownership and public FFI; B10/M3 owns lowering qualification.
The [shared dossier](../../experiments/process-018/systems-screening.md) supplies
counterexamples, common comparisons and gates. Freeze target/SDK/compiler/options,
corpus and budgets before new execution. New ABI/unsafe semantics/dependencies need
approval. Reopen for an actual foreign consumer, mismatch or measured adapter cost;
no broad safety, target support or speed advantage has been demonstrated here.

## B7 follow-through — 2026-09-29

[The host-boundary review](../../experiments/process-018/host-boundary-review.md)
now compares three owned wire adapters with independent byte/value oracles.
A reused checked plan removes repeated schema work, not ownership-copy cost;
fixed handwritten decoding remains a reasonable baseline. Current grant/worker
tests preserve authority separately from layout. No C ABI, pointer provenance,
callback/unwind or new target is qualified by this Rust wire experiment.
The nine-row handoff owns actual embedding, scoped views and allocator/lifetime
tests before the corresponding public API. Prior native layout evidence stays
dated and target-scoped; no duplicate C feature implementation is proposed.

## 2026-10-12 check

No corrections; the C23 (ISO/IEC 9899:2024) scope above stands. Status added
for later work: WG14 editor's reports [N3436](https://open-std.org/JTC1/SC22/WG14/www/docs/n3436.htm),
[N3551](https://open-std.org/JTC1/SC22/WG14/www/docs/n3551.htm) and
[N3686](https://open-std.org/JTC1/SC22/WG14/www/docs/n3686.htm) show the C2y
working draft gaining named loops, `if` declarations, case ranges and
`_Countof`/`<stdcountof.h>`. These are draft features, not C23. `defer` is a
separate Technical Specification project, [ISO/IEC AWI TS 25755](https://www.iso.org/standard/91402.html)
(registered 2025-06-25, stage 20.00), and no inspected C2y draft integrates it.
GCC `cleanup` and GLib `g_auto*` remain the deployable scope-exit mechanisms.
The WG14 home page and cppreference C pages were rate-limited and not read today.
