# Austral

**Documentary review complete for this snapshot, December 14, 2026 UTC.**
[Language specification](https://austral-lang.org/spec/spec.html) and
[compiler and library at 0962d2a](https://github.com/austral/austral/tree/0962d2a8a5d77f7daacd7f696819520733f4897d).
[Sources and broad comparison](../language-matrix/profiles/austral.md) ·
[Individual questions](../language-matrix/detail-profiles/austral.md).
No external compiler run, audited safety result or adoption decision.

## Return ownership when an operation refuses it

The [box implementation](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/standard/src/Box.aum)
answers a question a plain failure code leaves open: **who owns the input now?**
On success the caller gets a box containing the input. On allocation failure
it gets the original value back. Swapping returns the displaced value too.
By contrast, [buffer growth](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/standard/src/Buffer.aum)
can abort. A consuming map builds a second buffer before freeing the first;
an in-place map requires exclusive access and preserves the element type.

For B2/B4/B5/B6, at the next **recoverable** transfer of a non-copyable
value, compare returning the input on refusal against the caller retaining
ownership until success. Use the [propagation tests](../../crates/anvl-elaborate/tests/source_propagation.rs)
for the existing early-return control, not as proof that such an API exists.

| Case | Independently expected observation |
| --- | --- |
| Accept token A | Recipient alone holds A. Its eventual release occurs once. |
| Refuse A before transfer | Caller alone retains A. No recipient effect; retry can consume A once. |
| Refuse, return B with equal contents or let both sides release A | Reject the result. Equal payload bytes are not equivalent ownership. |

Keep panic and resource exhaustion separate from recoverable failure. Measure
peak live storage, bytes copied, allocations and time on success and refusal.
Keep the simpler contract if equally safe and easier to use. Do not make
every ANVL value linear.

## Check the authority of the actual operation

The [tutorial](https://austral-lang.org/tutorial/capability-based-security)
describes a hierarchy rooted at program entry. The
[terminal implementation](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/standard/src/IO/Terminal.aum)
consumes linear stream tokens on release, but the records are empty.
Meanwhile the [entry checker](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/lib/Entrypoint.ml)
permits a zero-argument entry point. The
[pervasive library](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/lib/builtin/Pervasive.aui)
also provides output and argument access without a token. That may be a
deliberate convenience. It rules out treating every operation as gated.

For B7, extend [exact grant controls](../../crates/anvl-host/tests/contract.rs)
when another adapter exposes the same effect. With an unchanged valid grant,
require the same single authorized operation through both routes. With a
revoked or mismatched grant, require no operation through either route.
A typed token cannot replace host enforcement, build-input provenance or
review of foreign bindings. No new host access is requested.

## Keep the checker and documentation aligned

The spec restricts consuming outer bindings in loops. The
[checker](https://github.com/austral/austral/blob/0962d2a8a5d77f7daacd7f696819520733f4897d/lib/LinearityCheck.ml)
tracks pending consumption and reassignment instead. Before borrowing this
rule, distinguish zero, one and two iterations and a missing replacement on
one branch. For B8, compare a diagnostic naming that branch and owner with
the ordinary message. Grade completed repairs against the trace, including
the false fix of disposing of an item still needed later. Compare tokens,
time and retries, not JSON field counts.

Reopen on a relevant ownership, allocator, authority, FFI or diagnostic
change, or before choosing an API. Compare [Blood](blood.md) on the same
resource examples. A quiet repository is not evidence of abandonment.
