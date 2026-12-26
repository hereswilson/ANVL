# Decision 0062: `unbox(b)` reads what a box holds

- Status: accepted and implemented
- Date: 2026-12-26
- Owner: Wilson (hereswilson)
- Changes: ACC-006 (new) and the `Box<T>` row of the prelude.
- Scope: reading only. Changing the content in place stays open.

Owner approval: this was first built as a trial on its own branch. Asked on 2026-12-26
"Should I add Codex's uncommitted ANVL work and the box trial to ANVL's main development
branch, run the full tests on Windows and Ubuntu, and push the result to GitHub?",
Wilson replied "yes, integrate everything, run the full tests and push it".

## Contract

1. `unbox(b)` without `take`, where `b` names a place, reads what the box holds where it
   is. The box keeps it, and no memory is requested.
2. The content is one more step of that place, like a field or an element. It can be
   lent to a function, matched, compared, indexed and read by field. A box inside a box
   is `unbox(unbox(b))`.
3. A copied value such as a number can be taken along: `let n = unbox(b);`. An owned
   value stays in the box. To give it away, write `unbox(take b)`, which uses up the box
   as before. Without `take` that is O4002, or O4005 when the box is only lent.
4. While something reads the content, the box cannot be assigned, taken or passed as
   `inout` (O4004).
5. The content cannot be passed as `inout` (O4007).
6. A box without a name is still taken: `unbox(box(x))` or `unbox(make())`.

## Evidence and alternatives

| Choice | Alternative | Reason |
| --- | --- | --- |
| `unbox(b)` reads and `unbox(take b)` takes | A new sign, such as `*b` in [Rust](https://doc.rust-lang.org/std/boxed/index.html) | `take` already says at every other place whether a value leaves, so this needs no new syntax. Swift makes [the same choice](https://github.com/swiftlang/swift-evolution/blob/main/proposals/0432-noncopyable-switch.md) for enums that cannot be copied: a `switch` reads, and `switch consume x` takes. |
| Reach into a box | A growable array built into the compiler | A tree or a JSON value needs boxes either way. A built-in array is still open for lists. |
| Reading first | Reading and changing together | Reading is what most code was missing. For changing in place, `inout` has to reach through a box in every engine, so it gets a trial of its own. |

This adds one kind of place to [Decision 0025](0025-bounded-second-class-access.md). Its
rules about overlapping access and about nothing being kept after the call stay the same.

## Consequences

Before this, a function that was only lent a tree, a list or a JSON value could not look
inside a box. `vec_get` and `map_get` in the library asked for `inout`, the right to
change the collection, just to read it. They took the path to an item apart and built it
again, which requested memory. Now they only read, so their calls drop the `inout`. The
compiler says so at each call that still has it.

On one Windows laptop, building a list of 10,000 numbers and reading each once took 1.9
seconds in the interpreter and now takes 1.2. Compiled, reading 1,000 items five times
used up all allocations of a run. It takes 0.5 seconds now.

Of 884 ANVL programs, only calls of `vec_get` and `map_get` that still have `inout` are
refused now. One program is accepted that was not: the report that asked for this.

1,991 random programs that read, compare, replace and take boxed trees, records, arrays
and texts match a model in Python: in both interpreters, the lowered form, Cranelift with
and without optimization and LLVM. So do 287 in WebAssembly.

Adding to a list still takes the path to its end apart and builds it again. Compiled code
copies an array or a large enum out of the box to read it.
