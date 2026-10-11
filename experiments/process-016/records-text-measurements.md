# Records/text measurement and instruction-borrowing experiment

2026-09-06, PROCESS-016, in progress. No performance superiority or release claim.

## Method and controls

`cargo run --release --locked --offline -p anvl-elaborate --example measure_records_text`
runs the same compiler pipeline and both interpreters. Workloads: scalar loop,
two-field record construction/projection, text literal/comparison, combined
record/text. Iterations: 1, 64, 256. Text lengths: 16 and 4096 ASCII bytes.
Target widths: W32 and W64 (not separate native CPU builds). Each campaign has
504 rows: seven measured samples after one warmup per engine; engine order
alternates. All full semantic observations must equal the reference observation,
which must be complete and return the independently calculated
`n*(n-1)/2 + 2*n` as u32. The allocator has a direct allocation/reallocation/free
self-check, including exact requested bytes and return to starting live bytes.

Compilation and fixture setup are outside measurement; input cloning, execution
and result construction are inside. Output formatting/comparison is outside the
counters. Requested heap volume, allocation calls and peak extra requested bytes
are not RSS, allocator overhead or logical language allocation events.
Both platforms share one physical machine; host load was not isolated and builds
and runs could overlap. Timing is exploratory, not a statistical speed guarantee.

## Demonstrated cost and candidate

SSA cloned each instruction on execution, including its owned text constants and
metadata. The candidate borrows the immutable instruction from the program for
its existing lifetime. It does not remove logical steps, change limits, alter the
reference engine, or introduce another cache/representation. This is a measured
refactor under existing correctness tests (green/refactor/green), not a fabricated
new semantic failing test. The old and candidate measurements are retained.

W64, 256 iterations; requested-byte counts match across Windows and Ubuntu:

| Workload | Original SSA bytes | Borrowed SSA bytes | Original / borrowed calls |
| --- | ---: | ---: | ---: |
| Scalar | 1,299,116 | 825,260 | 31,287 / 15,389 |
| Record | 2,004,140 | 1,345,452 | 46,391 / 24,093 |
| Text, 16 bytes | 2,037,188 | 1,372,868 | 45,624 / 22,814 |
| Text, 4096 bytes | 10,393,028 | 7,639,748 | 45,624 / 22,814 |
| Record/text, 16 bytes | 2,742,212 | 1,893,060 | 60,728 / 31,518 |
| Record/text, 4096 bytes | 11,098,052 | 8,159,940 | 60,728 / 31,518 |

Large combined median execution: Windows 9.423 ms -> 5.468 ms; Ubuntu
6.046 ms -> 4.316 ms. The small combined Ubuntu median instead worsened from
3.288 ms to 3.833 ms. Keep this contrary result: do not present universal speedup.
Large combined reference requested bytes were 4,168,132, so the candidate still
has substantial allocation overhead. No retrospective passing budget is set here.

## Retained evidence

All logs/CSVs below are under `target/process-016/`; hashes are SHA-256.

| Artifact | Hash |
| --- | --- |
| records-text-windows.csv | 83e1b89d43ef082a28ec44009813d6aa56baf45b3ee54b90adb43dfbfeafbd34 |
| records-text-ubuntu.csv | 5ea7557c3adae9b465ec9619676d616e3e3e833f10b20cf5879f576414d2ff29 |
| records-text-borrow-windows.csv | 11f9f3c8a1f55d642e23c42fbf4578208512b469e5e9c28e3395e19c7591159b |
| records-text-borrow-ubuntu.csv | 6e14f164138da05820b214eaf4e2f528ce0406c46fd0ff637500f82a483caa4a |
| borrow-instruction-final-tests-windows.log | c63aa17adbc56cb073f19017a5828d0a8aad6b4cae31c99bfed021fed5c9dc05 |
| borrow-instruction-final-tests-ubuntu.log | a1f760f1f24129d7c53ca0c755299576e7e9d9a7467f9a049d3701246f656797 |
| borrow-instruction-clippy-clean.log | ad93e8e46e330e4e61b5920b21bef3b8af8c7bb86f77a2080b788c26e19a4ac0 |

Both affected suites passed 117 tests. Strict all-target Clippy passed after
correcting needless borrows and the harness's constant assertion. Failed lint logs
remain; they were not language defects. The measured harness hash was
`d357113b3720f91ed16bfec79c027dcdb8161590f4f09f1166a76ba0d240207c`;
its debug-only guard was subsequently changed to an explicit exit for Clippy,
yielding `6b67a3fc61d10b53a164e2667d82709af2c09f4c4bbb279d9a1048b89ddb37ac`.
Release measurement logic is unchanged. Candidate interpreter hash:
`ee55daaf502d57108f2f8f3416a98f91c3fed33574f3c9001ffeaa49eec08e85`.
Original interpreter hash:
`026b2b126a3568069bff43db83536aaa8a5234378687d984c3efa6e7512fb260`.

## Open work

The unchanged array allocation gate passed both hosts, including its two checker
tests: Windows log `borrow-instruction-array-gate-windows.log`
(`0ff3e9e43a5fe2c84ce9b7ba936705d446385748615470133f127b94a90420d0`)
and Ubuntu log `borrow-instruction-array-gate-ubuntu.log`
(`34ae96533a6419bdfaf260e0549e274d7fd64cc3402ef534a845c0fa62947993`).
No frozen array baseline or measurement harness was edited.

Reconcile live bindings only after
qualification/approval, and run the full aggregate. Final receipts must cover
complete current dependencies, not just the selected hashes above. Nominal SSA
admission remains unfixed. Borrowed operands and text constant materialization
are candidates for subsequent measured experiments, not claimed improvements.
Affine record fields, record signatures/exports, other text operations and native
code performance are not qualified by these bounded supported workloads.
