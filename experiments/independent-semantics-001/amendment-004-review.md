# Decision 0036 amendment review: bounded capacity evidence

## Approval requested

Approve `bounded_split` in preregistration Amendment 004. No affected
production result exists yet.

## Why this is necessary

Frozen cases R04 and X03 ask `try_text_concat` to exceed the 32-bit capacity
limit. Both Rust interpreters correctly compute that limit from the actual UTF-8
byte length of their text values. The smallest overflowing program therefore
needs more than 4 GiB of materialized text, while the frozen experiment permits
only 256 MiB peak working set. Pretending a small string has a different length
would require a test-only production semantic change and would weaken oracle
independence.

## Recommended bounded split

- Keep R04, X03, and U19 unchanged and visible in the original freeze.
- Replace R04 and X03 only in the exact executable counts with bounded target-32
  text-allocation cases, preserving 48 fixed and eight holdout comparisons.
- Run the original capacity boundary as a separately reported symbolic logical-
  length witness in Python, the source runtime, and the SSA runtime.
- Do not count that witness as ordinary three-way program agreement.
- Let U19 survive the non-certificate baseline, then evaluate K04's balance
  certificate. Retain K04 only if it uniquely proves that capacity failure
  precedes allocator consumption and remains within every frozen budget.

This keeps ANVL semantics, the public observation boundary, dependencies, and
resource budgets unchanged. It costs one narrower, separately labeled witness
instead of an infeasible end-to-end allocation.

## Alternatives rejected

Raising the experiment above 4 GiB would discard the resource bound and risk
host instability. Adding a sparse logical-text runtime value or artificial
capacity ceiling would change production behavior merely to satisfy a test.

Approval changes only the M1F evidence accounting described above. It does not
approve a positive result, a certificate, M1F completion, M2, a language or
runtime semantic change, a public format, or independent-person review.
