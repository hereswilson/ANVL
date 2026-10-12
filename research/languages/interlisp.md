# Interlisp

Screened 2026-09-29: assistive development, histories and reproducible change for
B8/B9 (F18/F32/F34, P02/P03). Historical environment lessons, not adoption of its
runtime or a claim that automatic repair is generally correct.

[Index](README.md) · [Shared comparison and replay](../../experiments/process-018/interactive-screening.md)

## Primary evidence and contrary search

Inspected the project's [timeline](https://interlisp.org/history/timeline/),
particularly the 1965-1971 accounts. This maintained historical narrative records
DWIM's heuristic corrections, automatically applied for close matches and queried
otherwise, with confidence-related unattended defaults. History records inputs
and corrections; selected edits/assignments can be undone. The File Package tracks
definitions associated with files and whether they need rewriting. These show
integrated assistance and change tracking, not general external-effect rollback.

The current Medley [Common Lisp usage notes](https://interlisp.org/software/using-medley/cl-using/)
also describe DWIM attempting corrections before ordinary error handling. This
includes automatic case correction; the notes warn about incomplete Common Lisp
support and an unfamiliar porting workflow. They also describe separate interpreter
function and compiler macro definitions. Our inference: interpreted/compiled
correspondence needs testing, not assumption. This is documentation context, not
a reproduced modern productivity result. No Medley
image, compiler or complete manual was executed/audited. Some documentation entry
points were unavailable; no full-manual claim follows from the timeline.

Contrary search here examines the documented automatic/default correction and
selective-undo behavior. Our security/reproducibility concerns are derived risks,
not claims of a measured exploit or reasons Interlisp became less common.
Earlier RI-ASSISTIVE-ENVIRONMENT historical-limit wording should be read with
that qualification; its frozen record is preserved, not silently rewritten.

## Overlap and improvement hypothesis

Reuse RI-ASSISTIVE-ENVIRONMENT and RI-LIVE-ENVIRONMENT, [Pharo/Smalltalk](pharo-smalltalk.md)
and [Self](self.md) for live tooling, and P02's current verified transactions.
Edit history, content identity and process recovery are complementary but distinct.
A history entry is not automatically a replayable specification or permission.

Our hypothesis: offer inspectable repair candidates bound to exact source state,
with explicit validation and approval, rather than confidence-triggered mutation.
Two near-matching, same-typed functions can have different meanings. A stale
correction or undo after a dependent edit must reject/revalidate; an external
message cannot be erased by changing source history. Compare ordinary diagnostics
and manual repair, structured suggestions, and checked proposals using the shared
corpus and literal outcomes. Count false suggestions, total correct-repair effort,
retained history and cold-replay success, not simply suggestions accepted.

Modern agents broaden possible search and explanation; they do not prove intent
or make timeout/confidence an authorization rule. An image can remain useful for
exploration while reproducible source/build state remains separately required.

## Disposition and next evidence

**Reuse integrated feedback and explicit change histories; decline automatic
permission inferred from confidence or silence.** B8/P02 owns repair UX and
authority; B9 owns cold rebuild/dependency identity before reproducibility claims.
PROCESS-018 owns screening. Current source-transaction controls have a bounded
replay in the shared dossier; no DWIM alternative or user/agent benefit was tested.

Reopen on a real repair workflow with excessive verified completion cost. Before
a comparison, freeze ambiguous/stale/dependent-edit tasks, candidate versions,
budgets and allowed actions; obtain scoped authorization for any new agent/user
trial. Live runtime mutation, arbitrary undo or authority changes need explicit
design approval. Historical causes of adoption and comparative productivity remain
unknown. This meets scoped C1, not B8/B9 deep-review closure.

## 2026-10-12 check

No corrections. Current-versus-historical context: the Medley Interlisp Project is
an active restoration with rolling releases (latest
[medley-260810](https://github.com/Interlisp/medley/releases), August 2026). Its
[2024 annual report](https://interlisp.org/project/status/2024medleyannualreport/)
lists Medley Online, automated installers, an experimental WASM build, LOOPS revival
work and an initial Common Lisp LOOP macro, while TCP/IP and older-release images
remain unfinished. The DWIM/history/File Package statements above remain
historical-environment evidence, not claims about every current build.
