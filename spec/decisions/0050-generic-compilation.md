# Decision 0050: Generic compilation and instantiation limits

- Status: accepted
- Date: 2026-10-14
- Owner: Wilson (hereswilson)

Owner sign-off: `C:\Users\Wilson\dev\anvl-basics\decisions\OWNER-DECISIONS-2026-10-14.md`, approved in full on 2026-10-14.
The approved contract below is transcribed from that file. Acceptance records
the design; it does not claim implementation or qualification.

**G1. How generics compile.** Each instantiation has per-type meaning
(monomorphization), made during elaboration, outward from `main`, keyed by
the generic definition plus its concrete type arguments. Copies whose
*layout key* matches share one machine-code body. The layout key is computed
per function. For each type argument it contains:

- size and alignment;
- niche / enum-layout facts;
- calling-convention class;
- the copy, move and drop routines, but only those the body actually uses.

Generic values are passed in ANVL's own calling convention, which depends on
layout alone. Medium and large values (24 bytes and up in the experiment) are
passed by address. Sharing must be invisible to programs.

**G2. Polymorphic recursion.** It is rejected by the type checker. The rule
follows Go's `InvalidInstanceCycle`: build the instantiation graph over
generic definitions (an edge from F to G for each call of G inside F, labelled
with how F's type parameters flow into G's type arguments). Reject any cycle
that grows a type argument, that is, where a parameter flows into a strictly
larger type containing itself. The rule applies even to functions nobody
calls, so `anvl check`, dev and release always agree.

- Give it its own diagnostic code, reported at the call that closes the cycle.
- Probes: generics/50 (direct) and generics/53 (through two functions).

**G3. Copy limits.**

- **What is counted:** distinct instantiations (definition plus concrete type
  arguments), counted on the instantiation graph. The count is the same in
  every build mode and is taken before any layout sharing or lazy code
  generation.
- **Per-definition cap:** 8,192 copies, with its own diagnostic code.
- **Report and warning:** always report copy counts per definition (LEAN-006).
  Warn when the program total passes 10,000.
- **Program-wide backstop:** 250,000 copies, raisable in the package manifest.
- **Declaration limits:** copies never count toward the declaration limits of
  the active resource profile.
- **Probe:** generics/51 (its busiest definition needs 2,097,152 copies).

Amendment 2026-10-18, approved by owner Wilson in this optimization round: 4,096 described the implementation profile at the time; generic copies remain excluded from the declaration limits of every active resource profile.

**G4. Dev versus release.** Build modes may differ in how code is made:

- the backend;
- optimization, inlining and merging;
- caching;
- lazy code generation;
- layout sharing.

They may never differ in:

- which programs compile, or any diagnostic;
- results, panics and their kinds, or effects;
- which checks can fail (a check is dropped only when proven unable to fail);
- which contracts are checked.

Stack depth, memory use and timing are excepted. CI compares dev and release
on the tests each change touches, and on the whole corpus nightly
(TST-005, LLVM-001).

**G5. Sharing.** Sharing by layout key is used from the start, in every mode.
The LLVM release pipeline switches on MergeFunctions explicitly; LLVM leaves
it off by default, and rustc only turns it on at opt-level 2 and above. Use
forwarding stubs (thunks), unless the spec guarantees that programs can never
compare function values from different instantiations.

**G5 amendment, accepted 2026-10-21.** Wilson's D3 approval in the coding-agent
message "Owner decisions on proposed Decision 0054, 2026-10-21, after Claude's
pressure test" supersedes "from the start" above and G1's immediate body-sharing
requirement. [Decision 0054](0054-shared-native-lowering.md) v1 computes and
records G1 layout keys but emits one body per concrete instance, with PanicInfo
constants baked in. G5 body sharing is a separate step, required before
Cranelift becomes the default dev backend. G2/G3 checks and counts still happen
before sharing; the eventual G1 key/sharing policy and G4 remain binding.

When sharing lands, only shared bodies whose panic sites or callees depend on
the instance take one hidden pointer to a static instance record. Function
values point to context-supplying entries where needed. The context/thunk
requirement follows per-instance PanicInfo subjects (ERR-004), not G5's
conditional comparability rule: Core-0 function values are not comparable
(guide §8.1, line 1182; LEAN-007), so entries with identical behavior may
be folded. A key or shape conflict falls back to no sharing and emits an
internal diagnostic that fails CI. LLVM release still enables MergeFunctions
explicitly under this context contract. Acceptance records these obligations;
it does not authorize the sharing implementation now.

## Staged implementation

Record call type arguments and reject growing instantiation cycles first, then
make per-type copies during elaboration. Lay out generic records and enums per
copy, with names such as `swap<u64, bool>` in diagnostics. Conversion support
follows. Layout sharing and its calling convention follow the ordinary-language
fixes; the content cache and fast-iteration pipeline come afterward.
