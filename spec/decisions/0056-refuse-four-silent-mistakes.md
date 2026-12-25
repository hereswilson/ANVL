# Decision 0056: refuse four silent mistakes and accept `A()`

- Status: accepted and implemented
- Date: 2026-12-25
- Owner: Wilson (hereswilson)
- Changes: OWN-003, OP-003, LIT-004 and `variant-decl`. Adds ERR-006 and T3012.
- Scope: which programs the compiler accepts. An accepted program means what it
  meant before.

Owner approval: asked on 2026-12-25 "Should I change ANVL's rules to allow
`A()`, refuse ignored `Result`s, refuse owned values read through a branch or
changed during an `==`, and refuse oversized float numbers, and try the `inout`
change and a text index on a separate branch before you decide on those two?",
Wilson replied "yes, change the rules and try inout and the text index".

## Contract

1. **Ignored results.** A `Result` that is the value of an expression statement,
   or the final value of a `loop` body, is T3012 at that expression. This looks
   at the type of the whole expression, so it also covers an `if`, `match` or
   block. It does not look inside an `Option` or a tuple.
2. **Discarding on purpose.** `let _ = value;` evaluates the value, binds nothing
   and drops it at once. It takes any type. The initializer is an owning
   position, so a named owned value still needs `take`.
3. **Branch values.** The value of an `if` branch or `match` arm is an owning
   position whenever something uses it, even if only to read it. A named owned
   value there is O4002, and one that is only readable is O4005. A plain block
   such as `{ a }` still reads `a` in place. So does a branch in a statement that
   ignores its value.
4. **Comparisons.** `==` and `!=` read an owned left side until the comparison
   ends. A right side that assigns it, takes it or passes it as `inout` is O4004.
   A copied left side keeps the value it had when it was read (OWN-002).
5. **Float literals.** A literal whose nearest value in its type is infinite is
   T3002, with or without a suffix, also in constants and patterns. One too
   small to represent still rounds to zero. Arithmetic can still reach infinity.
6. **Empty variant lists.** The grammar accepts `A()` as a variant with an empty
   tuple payload, as the compiler and [Decision 0047](0047-complete-nominal-identity-and-admission.md)
   already did. It is built and matched as `E::A()`. `A` alone is still a unit
   variant.

## Evidence and alternatives

[The comparison with other languages](../../research/feature-comparison-and-prospects-2026.md#evidence-for-seven-open-language-choices-2026-12-25)
has the sources and the compiler runs.

| Choice | Alternative | Reason |
| --- | --- | --- |
| Refuse an ignored `Result` | Warn, as Rust does | ANVL has no warning that stops a build, and an agent can miss one. The fix is one line. |
| Own the value of a branch | Carry a borrowed value out of it | The compiler has no way to do that yet, and most such programs already failed with an internal error. Allowing it later breaks nothing. |
| Refuse a change during `==` | Copy the left side first | A copy would hide an allocation. |
| Refuse an infinite literal | Keep it | It gave `inf` without a warning. Rust and Java refuse it. |
| Accept `A()` | Refuse it, as Swift does | The compiler and Decision 0047 already accepted it. |

## Consequences

733 ANVL programs in eleven projects were checked before and after. The only one
that built before and no longer does is [the report](../../examples/basics/app_feedback/reports/ignored_result.anvl)
of the ignored `Result`.

Two other shapes used to build and are now refused. One reads two fields of the
same record through a branch, as in `text::byte_len(if c { p.a } else { p.b })`.
The other ends a `loop` body with a `Result`. Put the read inside each branch,
or handle the `Result`.

The rule text changed, so the rule-set hash and every function identity did too.
The native [stream worker](../../crates/anvl-native/src/shared/stream.rs) records
its two programs by identity, and their reviewed host calls by function position.
Those values were derived again. Each host call was matched to the same function,
block, operation and arguments as before.
