# Decision 0061: `text::slice` copies part of a text

- Status: accepted and implemented
- Date: 2026-12-25
- Owner: Wilson (hereswilson)
- Changes: TXT-002, ALC-001 and ALC-004.
- Scope: one new built-in function. Finding, splitting and trimming stay in ANVL code.

Owner approval: asked on 2026-12-25 "Should I add `text::slice`, which copies part
of a text in one step, let a plain number in a branch or an array take the type of
the values beside it (so `if c { 0 } else { n }` and `[0, n]` work), and try out
letting a program read what a box holds without taking it out?", Wilson replied
"yes, add text::slice, the plain number change and the box trial".

## Contract

```text
text::slice(value: text, start: usize, end: usize) -> Option<text> !{alloc}
```

1. Positions count characters (Unicode scalar values), as in `text::scalar_at`. The
   result holds the characters from `start` up to but not including `end`.
2. The text is only read. The three arguments are evaluated once, from left to right.
3. When `start` is after `end`, or the text has fewer than `end` characters, the
   result is `None` and no memory is requested.
4. When both positions are the same and the text reaches that far, the result is an
   empty text.
5. The copy is one allocation of exactly the bytes it needs. When there is no memory
   left the run stops, as it does for `text::concat`.

## Evidence and alternatives

| Choice | Alternative | Reason |
| --- | --- | --- |
| `None` for a range that is not there | Stop the program, or shorten the range to fit | `text::scalar_at` gives `None` too, and so does Rust's [`get`](https://doc.rust-lang.org/std/primitive.str.html#method.get). [Python](https://docs.python.org/3/library/stdtypes.html#common-sequence-operations) shortens the range, which hides a wrong position. |
| Count characters | Count bytes, as Rust and Go do | A byte position can fall inside a character. All other positions in ANVL count characters. |
| Copy | A view into the text | A view costs nothing, but needs a rule for how long it may live. [Decision 0025](0025-bounded-second-class-access.md) leaves that out for now. |

## Consequences

Before this, a program copied a field one character at a time, with two allocations
for each. On one Windows computer, splitting a text of 57,040 characters into its 8,800
words that way used up the 65,536 allocations of a compiled run after 3.2 seconds. With
`text::slice` the same program finishes in 0.85 seconds.

Finding a position does not start from the beginning. The interpreters and the
compiled code both keep the byte offset of every 64th character that a jump has
passed, so a slice costs its own length and at most 64 characters on either side.

3,400 random programs that slice literals, input, joined texts, fields and other
slices gave Python's answers: 3,000 in the interpreters, through Cranelift and through
LLVM, and 400 in WebAssembly.

Like the other functions that allocate, it cannot be used as a function value or in a
contract or constant.
