# Decision 0057: a function may take an `inout` value and give it back

- Status: accepted and implemented
- Date: 2026-12-25
- Owner: Wilson (hereswilson)
- Changes: OWN-003, OWN-004, EXP-002, LIFE-001 and LIFE-002. Adds ACC-005.
  Replaces the part of [Decision 0025](0025-bounded-second-class-access.md)
  (V05) that never let an owned value leave an `inout` parameter.
- Scope: `take` on an `inout` parameter. It also covers an index for texts that
  are read out of order, which changes no rule and no answer.

Owner approval: asked on 2026-12-25 "Should I add both trials to ANVL's main
development branch: the text index, and the rule that a function may take an
`inout` value if it fills it again before returning, with the collections library
and the ANVL-written parser and resolver switched to use it?", Wilson replied
"yes, add both trials and switch the library to inout and add for loops".

## Contract

```text
fn add(inout names: Names, take name: text) !{alloc, panic} {
    names = names_with(take names, take name);
}
```

1. `take p` may move the whole value of an `inout` parameter `p`. Taking a field
   or an element is still O4006. Taking from a `read` parameter is still O4005.
2. `p` is then uninitialized. Reading it, passing it on or taking it again is
   O4001, as for a moved `var`. Assigning it a whole new value fills it again and
   drops nothing.
3. Every way of returning must find every `inout` parameter filled: the end of
   the body, `return` and an early return by `?`. Otherwise it is O4001 at that
   exit, and the message says to assign a new value first.
4. A panic needs no such care. If a call panics while the value is out, the
   caller's variable stays empty. Nothing can read it, because a panic cannot be
   caught, and unwinding drops only the values that still exist.
5. A call still needs a filled variable for `inout`. For the caller nothing
   changes: the variable is full again when the call returns.

A panic terminator in SSA names the `inout` parameters that are empty. The
verifier accepts that only for owned values.

## Evidence and alternatives

[The two trials](../../research/feature-comparison-and-prospects-2026.md#two-trials-2026-12-25)
have the measurements.

| Choice | Alternative | Reason |
| --- | --- | --- |
| Take the value, then fill it | Keep passing values in and out with `x = f(take x)` | The parser had 122 of those statements and every function in between had to hand its values back. All 122 are gone, with the same output and the same native speed. |
| Check every exit | Offer only a built-in that swaps in a new value, like Rust's `mem::replace` | A swap needs a spare value. A generic `T` may not have one. |
| Leave the variable empty when a call panics | Require a value there too | The value may already be gone. Nothing can read the variable afterwards. |
| Refuse `?` while the value is out | Fill it from a saved copy | A copy would hide an allocation. Put a value back first, then return the error. |

Swift has the same rule for its noncopyable types: a function may consume an
`inout` parameter if it is initialized again before the function returns
([SE-0390](https://github.com/swiftlang/swift-evolution/blob/main/proposals/0390-noncopyable-structs-and-enums.md)).
Rust refuses it
([E0507](https://doc.rust-lang.org/stable/error_codes/E0507.html)).

## Consequences

Programs that were accepted before still are, and mean the same. Taking an
`inout` value used to be O4005.

The collections, such as [`Vec`](../../library/vec.anvl), now change a variable in
place. `v = vec_push(take v, x)` becomes `vec_push(inout v, x)`, and a lookup
returns only its answer. Programs that call them have to change. Everything in
this repository has.

About 7,400 random programs with loops, early returns and panics gave a model's
answer in the interpreters, most of them in native code and 141 in WebAssembly,
with no memory error. In the interpreter the parser takes about 10% longer than
with `x = f(take x)`, while the collections take less time than before.

The rule text changed, so the rule-set hash and every function identity did too.
The values recorded by the native
[stream worker](../../crates/anvl-native/src/shared/stream.rs) were derived again
and matched to the same functions, blocks and host calls as before.
