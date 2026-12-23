# Goose loop comparison

Partial documentary review on 2026-12-22. No local Goose execution.
See the [source record](../language-matrix/records/goose.json),
[two feature claims](../language-matrix/details/goose.json) and
[profile](../language-matrix/profiles/goose.md).

## What to compare

Goose checks whether iterations can safely run independently. Its
[loop guide](https://github.com/aardappel/goose/blob/6a4acbf24437950c4b6351f7839840149f2415c6/docs/parallel_loops.md#L60-L90)
separates single-thread SIMD from thread-pool work. Track them separately
in the [benchmark comparison](../../examples/basics/bench/README.md#goose-loop-comparison),
outside the fixed six.

The [upstream Windows results](https://github.com/aardappel/goose/blob/6a4acbf24437950c4b6351f7839840149f2415c6/bench/spmd/RESULTS.md#L101-L109)
show why the compiler matters. For AVX2 particles, plain and marked loops
took 33.8 and 29.1 ms under clang, respectively, and 28.4 and 32.6 ms
under MSVC. These are best kernel times on one machine. The
[plain loop](https://github.com/aardappel/goose/blob/6a4acbf24437950c4b6351f7839840149f2415c6/bench/spmd/README.md#L40-L56)
uses the same flags and may already be vectorized.

## A five-element check

At width four, compare a scalar reference with confirmed SIMD on one core.
Read from `[4, 9]` at indices `[0, 2, 1, 0, 1]`, writing `-1` instead of
reading at the second position. Expect `[4, -1, 9, 4, 9]`. This tests an
[inactive lane and a scalar tail](https://github.com/aardappel/goose/blob/6a4acbf24437950c4b6351f7839840149f2415c6/docs/parallel_loops.md#L436-L458).
Enable the second lookup alone to require a bounds fault. Restore the mask
and change the last index to 2 to require a tail fault.

Reject any wrong value, stray write, missing fault or spurious fault.
Keep the scalar path if gains disappear on a held-out input. Revisit through
the [language watch](watch.md) when lowering or fault rules change.
