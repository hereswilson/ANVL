# Decision 0048: Checked integer counts and fixed-width shifts

- Status: accepted
- Date: 2026-09-26
- Owner: hereswilson
- Scope: PROCESS-018 / LR14; Core-0 source semantics 0.3.3 clarification

The owner selected checked-integer counts with "I do approve", recorded with
exact proposal/model/result hashes in
`experiments/process-018/owner-approval-lr14.json`. Subsequently the owner approved
the recommended fixed-width bit-loss behavior with "Okay if we've covered enough
to know that's what should happen then let's make it so." The earlier dated
approval remains historical; it did not select the bit-loss rule on its own.

## Contract

Both operands of `<<` and `>>` must be integer primitives. Their signedness and
width may differ. The count retains its original type and mathematical value;
there is no implicit conversion to usize or to the left type. Evaluate left then
right exactly once. At the operation, reject a negative count or a count at least
the left operand's bit width with `InvalidShift`, before narrowing for execution.
The result has exactly the left type. An unsuffixed count literal remains
contextually usize; ordinary left-to-right expression typing still applies.
For example `value << (1 + 1)` uses usize counts, while `value << (1_i8 + 1)`
uses i8 counts. Already typed variables, constants and call results are not coerced.

For a valid count k and left width w, `<<` retains `(bits(left) * 2^k) mod 2^w`.
Signed results reinterpret those w bits as two's complement. Signed `>>` is
arithmetic; unsigned `>>` is zero-filled. Lost bits do not cause `Overflow`.
Ordinary integer arithmetic remains checked and requires its existing exact
operand relationship. Invalid constant evaluation reports existing K6103;
successful numeric results are identical to runtime results. Malformed typed
input is an admission/type error, not a fabricated language panic.

## Reasoning and alternatives

The frozen LR14 comparison evaluates exact-usize, same-type and checked-integer
counts. Checked-integer counts avoid needless conversion boilerplate while
preserving full-value bounds checks, at the cost of explicit mixed-type handling
in every consumer. Masking counts was rejected: it silently changes invalid input.

Fixed-width bit loss matches the purpose of bit manipulation and the guide's
existing separation between checked arithmetic and bitwise operations. C# defines
discarded high bits and no overflow for shifts, but promotes small integers and
masks counts; ANVL does not copy those latter choices
([C# operators](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/operators/bitwise-and-shift-operators)).
Go specifies modular unsigned shift behavior, but allows counts ANVL rejects
([Go specification](https://go.dev/ref/spec#Integer_overflow)).
Rust documents negative/oversized count failure and arithmetic signed right shift
([Rust reference](https://doc.rust-lang.org/reference/expressions/operator-expr.html)).
Zig offers a separate overflow-reporting shift; that is an optional future API,
not part of this change
([Zig 0.15.2](https://ziglang.org/documentation/0.15.2/#shlWithOverflow)).
These sources support the distinctions, not a universal performance or safety claim.

The tradeoff is intentional loss of high bits; code wanting multiplication with
overflow detection must use checked arithmetic. No unsafe-code guarantee is
weakened. Source acceptance widens; old exact-usize programs retain typing. The
runtime's accidental narrow-width overflow is a defect relative to the clarified
bitwise rule, not a compatibility mode. Semantics 0.3.3 and fresh authority hashes
identify the migration; no wire shape, edition, ABI or dependency is added.

## Implementation and qualification

Use the existing numeric, type-checking, checked-SSA and source-lowering paths.
No allocation is required by shift execution; count checking remains bounded
constant work. Test literal outcomes independently in each engine and constant
evaluation; cover all 11 integer count types, logical W32/W64, bit loss, signed
right shifts, negative/huge counts before narrowing, evaluation order, ordinary
arithmetic controls, malformed input and mutation sensitivity. Measure/validate
the affected consumers without changing limits or treating model output as runtime
qualification. Preserve frozen historical evidence and record current-input drift.

Full integer source lowering, Wasm/native shift emission, overflow-reporting APIs,
independent external review and performance superiority are not authorized or
claimed by this decision. Existing unsupported backend profiles remain explicit.
Acceptance authorizes implementation, not task completion or aggregate qualification.
