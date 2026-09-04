# P03 calls, ordered copyback and effect/layout contract

Frozen at `e2b33506e0dd5f330f9acd8423faa3f717136c39` before P03 implementation.
This extends the experiment, not ANVL semantics or its public ABI. P01/P02
inputs, code and completed records remain unchanged.

## Source cases and export admission

`fixtures-p03-source.json` freezes 13 actual source programs and 1058 complete
source/argument/width observations. Nested and panic cases cover every u8 entry
value. Mixed inputs distinguish overflow before and after the bool update;
16/17/128 ordered mixed inout parameters exercise boundary layout and indexing.
The sources come from existing checked-source conformance tests. The exporter
must compile those sources through the real pipeline, preserve every definition,
call, typed edge projection, access token and entry inout commit, and compare
complete source/SSA observations with the independent Python graph interpreter.
It must not embed expected answers in exported SSA.

The experiment-only producer accepts a closed, digest-bound request for an
exact frozen source/id pair, with 1..4096 input rows, at most 128 u8/bool
arguments, 8192 source bytes and 1 MiB request bytes. Export accepts at most eight
definitions, 4096 graph nodes, read/inout copy parameters, u8/bool results and
only the operations exercised here. Recursive call graphs, unsupported types,
contracts, host operations in this source-only exporter, affine language values
and unknown operations are rejected. Access tokens remain affine metadata.
Interpreter budgets: 8192 transitions, 16 frames, 4096 locals/continuations,
256 KiB value bytes, 4096 value elements, no heap/host/allocator/trace requests.
Input errors are exit 2; resource/incomplete outcomes never count as equivalence.
Every subprocess keeps the existing 60-second timeout.

## Native ABI to exercise after export qualification

Use N01/N02/N03 at O0/O2 with the existing pinned Linux x86-64 SDK and sandbox.
Both source widths use that actual machine ABI; neither implies i386 execution.
Use explicit caller-owned arrays of u64 scalar slots and a fixed output layout
for outcome, panic definition/site/payload and ordered inout slots. Fully
initialize slots before use. Pass ordinary pointers with the target C calling
convention, matching exact caller/callee signatures; no sret/byval/noalias,
nonnull, dereferenceable, inbounds, overflow, exact or effect-elision promises.
ANVL panic is a tagged result, not C++/platform unwinding. Copyback is explicit
on both normal and panic edges, not a successful-return-only store. Access
metadata may be erased only after independent closed-shape/ownership admission.
Freeze exact slot indices, runtime framing and decoder controls before native
implementation; this document alone is not that executable ABI or native evidence.

## Required later P03 parts, not waived

Host effects must use verified graph fixtures from `component_host.rs`, with
normal/nested-panic, unchosen-call and 128/129 request-boundary cases. Freeze
the exact graph and input-only transcript before their implementation. Collect
events in the trusted external supervisor from actual requests, never accept
a guest-supplied event list as host observation. The shared sandbox needs an
explicit framed request/response adapter; do not silently expand capabilities.

Target-width/layout probes must separate source width, pointer/index width,
slot layout/alignment and cross-object target identity. Reuse existing graph
authority for usize/aggregate cases if checked source rejects them; record
unsupported source cases, never broaden elaboration to make a probe pass.
P05 supplies object-only ELF/COFF/Mach-O evidence; SDK absence is not support.

Native negative controls must include omitted/swapped normal and panic copyback,
wrong callee or panic owner, omitted/reordered/extra host event, bad bool/range,
wrong slot offset/width and stale source/target/SDK binding. Require successful
compilation for semantic mutations; retain all failed attempts and reproducers.

## Research basis and limits

LLVM requires matched caller/callee conventions; data layout must match the
backend rather than express a frontend preference. `sret` also makes validity
and alignment promises. This motivates ordinary explicitly laid-out buffers in
this experiment, not a claim that sret or aggregate returns are unsuitable for
production. [LLVM reference](https://llvm.org/docs/LangRef.html#calling-conventions),
[layout](https://llvm.org/docs/LangRef.html#data-layout),
[attributes](https://llvm.org/docs/LangRef.html#parameter-attributes).

MLIR func calls require matching types; the LLVM dialect has at most one result
per call. Keeping ordered inout data explicit avoids treating MLIR's multi-result
surface as a portable machine ABI. [func dialect](https://mlir.llvm.org/docs/Dialects/Func/#funccall-funccallop),
[LLVM dialect](https://mlir.llvm.org/docs/Dialects/LLVM/#llvmcall-llvmcallop).
Moving documentation is guidance; validate emitted syntax against the already
pinned LLVM 23.1.0 tools before native execution. No performance preference or
stable ABI is inferred from this bounded representation choice.
