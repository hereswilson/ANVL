# Small real programs

Eleven programs that combine features the way ordinary code does. Each lists
what it needs in `expected.json` (`needs`), so you can see which milestone
unlocks it. Expected answers come from independent Python versions.

```
python ../run.py ../../../target/release/anvl.exe --dir programs
# On Unix, use ../../../target/release/anvl.
```

At Codex's commit 7056dd8 (October 10, 20:10), 3 of 11 pass: `01_gcd_lcm`,
`05_matrix_multiply` and `06_signed_stats`, all matching the Python answers.

- 02 and 03 now reach execution, but the reference interpreter hits its array
  element limit while the SSA interpreter finishes, so the CLI reports
  "reference and checked SSA execution disagree".
- 04 stops at the fixed 1,000,000-step interpreter limit.
- 08–10 now pass name lookup and type-check up to features that don't run yet.
- 11 fails T3004 on `unwrap_or(Option::None, 40_u64)`: the checker doesn't take
  `T` from the second argument. The spec says type arguments are inferred from
  arguments and expected result, so this looks like a checker gap.
- `07_word_count` lists its `break` arm last to avoid the corpus 47 checker bug.

If a program turns out to be wrong by the spec, fix the program and keep its intent.
