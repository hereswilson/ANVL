# ANVL language evolution watch

Owner-authorized on 2026-10-05 following the Sun, Vx and Kaikai reviews. This
watch keeps useful changes visible without restarting a comprehensive language
survey or interrupting implementation. The live [roster](../language-matrix/roster.json)
owns membership; each [source record](../language-matrix/README.md) owns findings.
This page owns watch procedure, not a duplicate feature database.

## Schedule and authority

The app automation `anvl-language-evolution-watch` owns the schedule. Its
weekly Monday run was confirmed active on 2026-12-14 UTC. This watch is
separate from delivery monitoring.
The local computer and app must be available for scheduled local work.

Runs are read-only: report here, with no repository edits, installations,
benchmarks, agents, approvals, commits, pushes or goal changes. A paused/absent
implementation goal stays so. Findings propose work for existing consumer owners;
the watch does not set delivery priorities. Stop at the owner's request.

## Per-project cadence

Use roster IDs. Move an ID between rows to adjust its interval; unlisted IDs
inherit the default. These are target intervals between successful screens,
not a guarantee. A decision-time review takes precedence over the calendar.

| Interval | Projects | Reason |
| --- | --- | --- |
| Weekly | `blood`, `sun`, `vx`, `kaikai` | Fast-changing interfaces and pending compiler evidence. Use the [revision-specific triggers](README.md#december-reviews). |
| Every two weeks | `rust`, `lean`, `zig`, `mojo`, `moonbit` | Bootstrap, verification tooling, active release candidates and native comparisons. A release does not change a pin. |
| Every six weeks | `poly` and all other unlisted active roster IDs | Rotate oldest first, including previously reviewed projects. |
| Every thirteen weeks | `ada-spark`, `cpp`, `dafny`, `datalog-souffle`, `dada`, `austral` | Standards, selected assurance comparisons and less frequent upstream snapshots. |
| At use | `clu`, `interlisp`, `oberon`, `self` | Historical comparisons here, not claims that implementations are inactive. |

Keep a compact last-success date and source ref by cohort in the thread
digest. Group unchanged projects, split only those that differ. Without a
prior success, start at the dated review or mark the gap unknown. After an
inaccessible page, try one official alternative, log the missed interval and
move on; do not reset the success date. Redistribute attention if a project
changes pace. No separate timer or checked-in report per language.

Initial success for the [four December reviews](README.md#december-reviews):
2026-12-14 UTC. Check MoonBit's release notes plus affected docs/core/Moon
sources, Poly's domain and agent reports, and Dada and Austral's upstream
commits. The linked profiles own exact starting revisions. A completed
review stays in rotation. Report candidate corrections by source, revision
and affected F/child ID; a later reviewed edit updates only those claims.
An unchanged screen does not redate a deep review. New IDs inherit the
default interval without a scheduler edit.

## Coverage and efficiency

- Prefer official release notes, changelogs, accepted proposals and primary
  implementation/experiment reports. Social posts are leads, not proof.
- Aim for at most 12 minutes, 24 distinct official update pages and two deeper
  changed items per run. These are work limits, not a claim of exhaustive coverage.
- Start with due weekly projects plus comparators relevant to current decisions;
  then rotate through the oldest unchecked active subjects. The previous report
  carries checked subjects, dates and the next coverage cursor. If that report is
  unavailable, use the last dated coverage below and say which interval is missing.
  Read the current integrated roster, not an older worker checkout. Name the
  revision used and flag any discrepancy instead of losing new subjects.
- Distinguish activity verified, activity unknown, unchanged within the inspected
  range, and inaccessible. Historical material is rechecked at use, not
  polled as an active toolchain. Never infer abandonment from one quiet interval.
- Release screening is not a repeated deep dive. Reuse dated evidence unless a
  change could affect a named ANVL choice or material correctness/security risk.
  This bounded rotation does **not** promise every active language is checked
  every month or that every important update will be caught.
- Recheck directly before the relevant design is frozen even if no watch alert
  occurred. Security advisories for actual dependencies need separate, timely
  handling; this language watch is not that service.

## Required report

Report the exact subjects and date ranges screened, important unchecked/inaccessible
coverage and next cursor. For each material finding include source/version,
what changed, the existing ANVL decision/consumer, contrary evidence, and one of
investigate/defer/dismiss. An investigation must name its smallest discriminating
check and stop/reopen condition. Distinguish author claims, documentary review,
independent review and local execution. Do not turn records reviewed into features
implemented, or marketing/JSON/test counts into a demonstrated advantage.

If nothing material changed, report that only for the inspected scope.
Recurring work must not silently expand its remit.

## Scheduled coverage through December 5, 2026

Reconciled 2026-12-14 from the two completed reports in the ANVL integration
thread. A release check is not a new review of every feature. Dates in the
[matrix](../language-matrix/MATRIX.md) refer to the underlying reviews.

| Report window | Sources reached, including version-only checks | Attempted but activity unverified |
| --- | --- | --- |
| Oct 12–Nov 5 | Rust, Vx, Gleam, Go, Swift, Zig, Lean, Koka (release listing predates window) | Sun, Kaikai |
| Nov 5–Dec 5 | Vx, Rust, C#, Bend 2, C (Clang development notes only) | Sun, Kaikai, Ada/SPARK |

Across both reports: 14 distinct subjects attempted out of the then 65;
11 reached, 3 unresolved, 51 not attempted. This measures only those two
scheduled screens. It excludes manual follow-ups and is not a completeness
score. Stable historical material is revisited when used.

### Manual follow-up — December 14, 2026 UTC

The three unresolved subjects all show activity **after** the last window.
This spot check used commit history where release pages were stale or empty.
It does not retroactively establish activity in earlier windows or refresh
the October feature records. No implementations were run.

| Subject | Dated primary evidence | Disposition |
| --- | --- | --- |
| Sun | [Dec 7, e92b06e](https://github.com/namo-robotics/sun/commit/e92b06ee277a87f64250d2aa8d500a4c1de399a0): the resolver treats completed semantic types as read-only and owns LLVM layouts per context. | B10: at the next layout-cache change, lower the same payload type in two target contexts in both orders. Check offsets against independent target expectations and a cold build. Reject leaked layouts; do not assume a speedup. |
| Kaikai | [Dec 14, daba499](https://github.com/kaikailang-org/kaikai/commit/daba499b6bfc8df8d7e5eca8424a5d60c9ca6247): filtered v0.207.0 snapshot, newer than the v0.141.0 screen. | Version only. Recheck typed holes and context behavior on the chosen revision before B8 use; no inference of compatibility. |
| Ada/SPARK | [Dec 14, d63d479](https://github.com/AdaCore/spark2014/commit/d63d47906337c21e2f1014b3ba295784ce95eb50): the inspected SPARK change only removes a comment. | No design action from this commit. It says nothing about other changes or the current Ada or SPARK release. |

### Focused rotation — December 14, 2026 UTC

Source snapshots compared to the October 12 records, not a continuous
history or a rerun of any external compiler. These selected deltas do not
redate older evidence. The versioned project notes cover [Sun](sun.md),
[Vx](vx.md), [Kaikai](kaikai.md) and [Blood](blood.md). For Blood, distinguish
the [compiler tree](https://github.com/anomalyco/blood) from the December 11
[application releases](https://blood-lang.org/changelog.md) and the newer
[distribution recipes](https://github.com/anomalyco/homebrew-tap/blob/c314bee153c402cb4c5d896fd7297186c62f4ff0/bgrep.rb).
The subsequent reviews used Sun e92b06e, Vx b674257, Kaikai 0.207.0
(daba499) and Blood 5a34411 plus tap c314bee. Compare intervening changes
against those sources, not the original partial screenings. Blood compiler
publication reopens ownership, refinement and cache-invalidation claims;
a utility version bump alone does not.

| Subject and primary source | What changed or was checked | Decision and smallest useful check |
| --- | --- | --- |
| [Chapel 2.11, Dec 10](https://chapel-lang.org/blog/posts/announcing-chapel-2.11/) | Beyond 2.10, the loader rejects a mismatch between the library build and the host or runtime. This is not a general ABI guarantee. | B9/B10: at the next loader change, try a matching artifact then one with a single incompatible target or runtime parameter. Require rejection before any initializer effect. Reuse existing admission checks if sufficient. |
| [Mojo 1.2.0, Oct 22](https://mojolang.org/releases/v1.2.0/) | Corrected the 1.1 absence of match: 1.2 adds patterns and guards. StringSpan no longer permits mutation. Compiler allocator gains are project measurements, not transferable speedups. | B2/B3: try an unmatched guard; do not assume exhaustiveness. For borrowed text, try owner mutation while a view remains live. Require rejection or an explicit snapshot with measured copy cost. |
| [Lean releases](https://lean-lang.org/doc/reference/latest/releases/) | 4.36.0 listed alongside 4.37.0-rc2; an RC is not a reason to replace 4.33.1. | B10: retain the pin. The [value correspondence question](lean.md) matters more than a version bump. |
| [GCC 16 C++ changes](https://gcc.gnu.org/gcc-16/changes.html) | Reconfirmed opt-in P2996 reflection and listed P2900 contracts. No conclusion about final ISO text or other compilers. | B6/B9: defer until staging or contract design; require enabled/disabled compilation and observable failure behavior, not a feature list. |
| [Dafny releases](https://github.com/dafny-lang/dafny/releases) | 4.11.0 still listed; Dec 13 nightly 2914c3b lacks release notes. | B10: no stable change established. Reopen on a documented verification change or a reproducible discrepancy with the pinned example. |
| [Soufflé releases](https://github.com/souffle-lang/souffle/releases) | Release listing still shows 2.5. Development activity was not screened. | B8: retain the existing scope. Reopen for a changed incremental analysis decision; compare recursive deletion against a clean recomputation. |

**Next cursor:** apply the intervals above. Start the unseen rotation at
APL, COBOL, Common Lisp, Eiffel, Elixir, Erlang, Forth, Fortran and Futhark.
Do not infer intervening coverage from older reviews. Carry forward the
two scheduled reports separately from these manual checks.

## Initial coverage baseline

The October 5 reviews establish selected documentary baselines for
[Sun](sun.md), [Vx](vx.md) and [Kaikai](kaikai.md), not a release-history scan of the
entire roster. Their source records list inspected passages and limitations.
Other subjects retain their existing review dates; none is marked freshly watched
by this setup. As of the October 12 snapshot no scheduled run was recorded;
the screen below was manual.

## Status screen — 2026-10-12

Manual screen during the 2026-10-12 research check, within this page's limits:
official pages only, release/status level, no deep re-review. It changes no
support label, record status or ANVL decision; findings go to the named owners.
"Activity verified" means a dated upstream change was observed; it is not a claim
that the change matters to ANVL.

| Subject | Pages read 2026-10-12 | State | Current upstream status | ANVL consumer | Disposition |
| --- | --- | --- | --- | --- | --- |
| [Sun](sun.md) | [site](https://namo-robotics.github.io/sun/), [roadmap](https://namo-robotics.github.io/sun/roadmap/), [repository](https://github.com/namo-robotics/sun) | Activity unknown since 2026-10-05 | No tagged releases; install docs point to a rolling development build on LLVM 20. The goals disclaimer is unchanged. Roadmap ("last updated August 2026") lists Option/Result, fixed arrays, compile-time constants, a language server, TLS/HTTPS and optional CUDA matrices as done; tuples are "under consideration", `Set`/`OrderedMap` and `ref`-parameter borrow tracking are planned, and lambda/function overloads differing only by constraint are rejected pending its issue #194. | B3/B5 callables and borrowing; F04 collections | Defer: nothing changes a named ANVL decision. Re-read lambda/capture pages at the callable decision. |
| [Vx](vx.md) | [README](https://github.com/vx-lang/Vx), [roadmap](https://github.com/vx-lang/Vx/blob/main/ROADMAP.md), [site](https://vxlang.org/) | Version label unresolved | No releases or tags. The record read "v0.0.2" on 2026-10-05; two fetches today returned "v0.0.1" and "v0.0.3", so the label is not relied on. The README limitations list no `while` loop, `spawn on` as a statement with no future/`await`, `Ref<T, Memory>` without effect, manual `Vec` free and no `pub` visibility. The roadmap has 21 of 39 items checked and no dates. | B2/B5/B7/B10 placement and cost; B8 frontend determinism | Defer. Pin a commit before any comparison. |
| [Kaikai](kaikai.md) | [releases](https://github.com/kaikailang-org/kaikai/releases), [README](https://github.com/kaikailang-org/kaikai), [VERSION](https://github.com/kaikailang-org/kaikai/blob/main/VERSION), [site](https://kaikai-lang.org/) | Activity verified | v0.141.0 (released 2026-10-12, marked Latest), after v0.140.0 (2026-10-11) through v0.140.3 (2026-10-12); the record read v0.130.0 on 2026-10-05. The README still says pre-1.0 and unstable, the native backend is the default, the C backend is the parity oracle and `make selfhost` is the fixed-point check (author claims). The typed-hole, concurrency and authorship documents were not re-read. | B3/B8/P01 holes and context; B5/B6 tasks | Defer. Releases arrive several times a day, so pin one and re-read those three documents at the consumer. |
| [C++](cpp.md) | [March 2026 trip report](https://herbsutter.com/2026/03/), [GCC releases](https://gcc.gnu.org/releases.html), [GCC 16 changes](https://gcc.gnu.org/gcc-16/changes.html) | Activity verified | WG21 completed C++26 technical work in March 2026, with reflection included; ISO publication was not confirmed. GCC 16.1 (2026-04-30) and 16.2 (2026-08-07) implement P2996 behind `-std=c++26 -freflection`. | F28/F29, B6/B9 staging | Corrected the comparison table's "draft-only reflection" wording. Defer otherwise. |
| [Zig](zig.md) | [downloads](https://ziglang.org/download/), [0.16.0 notes](https://ziglang.org/download/0.16.0/release-notes.html), [0.17.0 notes](https://ziglang.org/download/0.17.0/release-notes.html) | Activity verified | 0.16.0 (2026-04-13) routes I/O through `std.Io`; `io.async`/`io.concurrent` return futures. 0.17.0 (2026-10-01) is current and is not called stable. Corpus Zig cells are pinned to 0.15.2. | B3/B5 async and allocation; F28 `comptime` | Defer. Requalify the Zig cells used by the next comparison. |
| [TypeScript](typescript.md) | [TypeScript 7.0 announcement](https://devblogs.microsoft.com/typescript/announcing-typescript-7-0/) | Activity verified | 7.0 (2026-07-08) is the native compiler: shared-memory parallel parsing, checking and emitting; `--checkers`/`--builders` are experimental; 7.0 exposes no stable programmatic API. | B8 compiler-service and tooling comparisons | Defer. The source was added to the comparison's industry table. |
| Clojure (queued) | [downloads](https://clojure.org/releases/downloads) | Activity verified | Stable 1.12.6 (2026-09-02); development 1.13.0-alpha9. Checkpoint 015 is pinned to 1.12.4. | B3 call conventions | Dismiss for now: the pinned scope is unchanged. |
| [Elixir](elixir.md) / [Erlang](erlang.md) | [Elixir introduction](https://elixir.hexdocs.pm/introduction.html), [Erlang reference manual](https://www.erlang.org/doc/system/reference_manual.html) | Unchanged within the inspected range | The docs show Elixir v1.20.4 and OTP 29.1.1, the versions in the records' bases. | B5/B6 supervision and messaging | Dismiss. |

Not screened today: Rust, Swift, Koka and Gleam. Their official release pages
were refused by the fetch proxy (HTTP 429 rate limit), so no status is claimed.
ANVL's own bootstrap pin is Rust 1.99.0 (a01af772); that is a toolchain
dependency, not a watch finding. The other roster subjects were rechecked by
the per-language research check of 2026-10-12, not by this screen.

Next cursor: Rust, Swift, Koka and Gleam first, then Sun, Vx and Kaikai. After
that, the subjects not re-reviewed on 2026-10-12, oldest record date first.

## 2026-10-12 check

- Added the dated [status screen](#status-screen--2026-10-12) for Sun, Vx and
  Kaikai and six decision-relevant comparators. It records the latest releases and
  standard stages seen, with no support promotion.
- Noted beside the "No watch run has yet been completed" sentence that the
  snapshot still shows no scheduled run. The automation's live state (the
  schedule authority) could not be inspected, so the schedule text is unchanged.
- Recorded Rust, Swift, Koka and Gleam as not screened because of fetch-proxy rate
  limits, and set the next cursor.
- All 14 relative links, the five original ones included, resolve.
