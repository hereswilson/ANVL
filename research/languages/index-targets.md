# Research targets from the Agentic Language Index

Added 2026-12-25 at the owner's request, so that every language on the
[Agentic Language Index](https://language-index.parkerhunt.me/) (edition 14,
100 languages) is a research and comparison target for ANVL. 30 already had
records. This page lists the other 70.

This is a screening list, not a set of reviews. For each language someone read its
own pages. Nobody ran it. Most results below are the makers' own claims, and many of
these projects are only weeks old. The comparisons are proposals. A result that goes
against ANVL reopens a question, and the existing B batches and decisions still
settle it. Nothing here changes the [roster](../language-matrix/roster.json), ANVL's
support labels or the order of work in [AGENTS.md](../../AGENTS.md).

Give a language a [matrix record](../language-matrix/README.md) when its comparison
is about to run. Pin its exact commit first, because several names here are shared
with unrelated projects.

## Start with these

- **Ignored errors:** [Agentica](#effects-and-access) rejects an unused `Result` at compile
  time. ANVL drops one silently, an open question in the
  [page backlog](../../examples/basics/app_feedback/README.md).
- **Rebuild time:** [Pomar, Kova and Fire](#edits-and-rebuilds) publish edit times that can be
  tested against the [goals](../../examples/basics/PERFORMANCE-GOALS.md) of 300 ms for a rebuild
  and 1 s from edit to correct result at 1,000 functions.
- **Errors an agent can act on:** [Codong and Lom](#agent-cost-errors-and-guides) put a fix or an
  edit in the error itself. Compare repair turns on the same seeded mistakes.
- **Faulty edits:** [Metal](#contracts-and-proofs) publishes six small ones. Porting them to ANVL
  is a short test with a clear answer.

## How to read an entry

"Index" is the language's edition 14 score, where C is 50. It averages speed, memory
and code size over 96 programs that only start, answer and exit, so it says little
about longer work. The index is run by the author of Metal. "Established" means public
for at least three years and used in production by organizations other than its makers.
Everything else is experimental.

## Agent cost, errors and guides

Would a different message, guide or shorter form get an agent to a passing program for less?

- **[Codong](https://github.com/brettinhere/Codong)** (experimental, index 27.6). Small scripting language for AI-written code, with web, database and AI model calls built in.
  Errors are JSON with a code, a message, a suggested fix and a flag saying whether to retry. By its own estimate, a compact form of the same error uses about 39% fewer tokens. [Source](https://github.com/brettinhere/Codong/blob/main/README.md)
  **Compare:** Give an agent 50 broken programs in each language and count tokens to a passing fix. If Codong's errors with a fix field need fewer, ANVL should put a suggested fix in every error.
  **Careful:** No commits seen since April 2026. Every number is a 64-bit float, so large whole numbers lose accuracy. Token savings are its own estimates.
- **[ilo](https://github.com/ilo-lang/ilo)** (experimental, index 27.6). Scripting language with very short syntax, built so AI agents spend fewer tokens.
  Every error has a code that never changes meaning, and JSON output carries a version number. An agent can act on the code and ignore the wording, which its docs say may change at any time. [Source](https://github.com/ilo-lang/ilo/blob/main/STABILITY.md)
  **Compare:** Have agents solve ten tasks in ilo and ANVL, counting every token, including docs and retries. If ilo costs less at the same pass rate, ANVL should shorten the forms agents write most.
  **Careful:** The index timed its interpreter, not compiled code. Every plain number is a float, so whole numbers stop being exact past 2^53.
- **[Lom](https://github.com/lom-lang/lom)** (experimental, index 26.5). Language built so that AI models can repair broken programs from precise errors and automatic fixes.
  On its hardest repair task, two models failed 14 of 20 first tries. All 14 passed in round two after seeing the real error output. [Source](https://github.com/lom-lang/lom/blob/main/eval/REPORT-2026-10-28-iter-repair-first.md)
  **Compare:** Have agents fix 30 broken ANVL programs, first from today's errors, then from errors that include an edit a tool can apply. If edits save a third of the rounds, ANVL should add them.
  **Careful:** Its pass rates use its own tasks with no other language as a control, and the index ran its slower interpreter.
- **[ll-lang](https://github.com/Neftedollar/ll-lang)** (experimental, index 16.9). Small functional language for LLMs that translates to F#, TypeScript, Python, Java and C#.
  Compiler errors are one line with a code, position and kind, made for a program to parse. A built-in MCP server offers 30 tools to check, explain and fix code. [Source](https://github.com/Neftedollar/ll-lang/blob/main/README.md)
  **Compare:** Give agents ANVL's current errors and one-line errors in ll-lang's style for the same seeded bugs. If one line fixes as many in fewer tokens, ANVL should make it the default.
  **Careful:** Its speed and memory are those of F# and .NET. The index token gap with F# is small, 132 against 139. No commits seen since June 2026.
- **[Clank](https://github.com/dalurness/clank)** (experimental, index 15.4). A terse typed language for AI agents, with a language guide short enough to read in one go.
  The full spec is about 3,500 tokens and clank spec prints it. Number rules in types, such as a divisor above zero, are checked at compile time by a small built-in solver. [Source](https://github.com/dalurness/clank/blob/main/SPEC.md)
  **Compare:** Give a model that has seen neither language only its spec. If Clank's 3,500-token spec gives as many first-try passes as ANVL's docs for fewer tokens, ANVL should cut its spec to match.
  **Careful:** Its aim of 40 to 60% fewer tokens than Python is a target. The index counted 192 tokens per program for Clank and 88 for Python.
- **[Faber](https://github.com/faberlang/faber)** (experimental, index 32.6). Typed language for models to write and people to read, using math symbols, for CPUs and GPUs.
  Help is built into the compiler. In its offline trial, agents with the full guides passed 23 of 25 runs in about 30 turns, against 18 of 25 in about 57 turns with error messages. In 21 of the 25 error-message runs, agents also read library source files. [Source](https://faberlang.org/papers/11-binary-is-the-documentation/)
  **Compare:** Give agents five offline ANVL tasks, with guides inside the compiler and then with error messages only. If the guides halve the number of failed commands, ANVL should ship them in its binary.
  **Careful:** The speed, GPU and agent results come from the maker's own papers, and most of those are still marked draft.
- **[Tacit](https://github.com/weetster/tacit)** (experimental, index 41.3). A language stored as an exact tree with hashed definitions, meant for models rather than people.
  In its own test, Claude Sonnet solved 29 of 47 tasks first try with only the language guide, and Tacit code used 4.5 times as many tokens as Python. [Source](https://github.com/weetster/tacit/blob/main/decisions/0070-p3-frozen.md)
  **Compare:** Split ANVL's agent bill into guide tokens, code tokens and repair turns. If the guide is the largest share, as Tacit found, ANVL should shorten its guide before changing syntax.
  **Careful:** No commits since May 2026. Its compiler never turns on LLVM optimisation, so the speed rank reflects the current toolchain more than the design.
- **[AILANG](https://github.com/sunholo-data/ailang)** (experimental, index 13.3). A functional language for AI-written code that lists each function's side effects in its type.
  On its 25 core tasks, models passed 95.7% of runs in AILANG and 94.1% in Python, but an AILANG run cost about 6 times as much ($0.029 against $0.0045). [Source](https://ailang.sunholo.com/benchmarks/latest.json)
  **Compare:** Run one agent on the same 25 small tasks in ANVL and Python. If ANVL also passes about as often but costs several times more, as AILANG does, cut its guide and repair turns first.
  **Careful:** Its results mix models and unequal run counts, so the Python comparison is rough. 69 of its 75 ms index median is startup.
- **[Vera](https://github.com/aallan/vera/commit/8ce43128e813252d85f9c07efadaab60a0cc3ff5)** (experimental, index 13.9). Language for models to write, with no variable names and required rules on functions, run as Wasm.
  In the maker's 60-problem test with nine models, Vera programs were right 98.7% of the time on average, against 96.7% for Python and 99.7% for TypeScript. Each model ran once. [Source](https://github.com/aallan/vera-bench)
  **Compare:** Run the same 60 VeraBench problems in ANVL with only a guide file as help. If ANVL solves fewer than Vera's 98.7%, list the failures and fix the errors or syntax that caused most of them.
  **Careful:** The 60 problems are the maker's own, and most gaps are one or two problems. The index times it inside wasmtime, which adds startup.
- **[Goth](https://github.com/sigilante/goth)** (experimental, index 19.8). An experimental functional language with math symbols and unnamed variables, meant for AI models.
  In its own tests, one model passed 64% of tasks when writing Goth as text but 50% when writing the syntax tree as JSON. Index mistakes were under 10% of failures. [Source](https://github.com/sigilante/goth/blob/master/docs/BENCHMARK-ASSESSMENT.md)
  **Compare:** Have agents do the same tasks through ANVL text and through any structured edit tool it offers. If the structured route passes fewer first tries, as in Goth's test, ANVL should make text the default.
  **Careful:** Type checking is off by default and effects are not enforced, so annotations are not guarantees. Its model tests are small and self-run.
- **[Alien](https://github.com/alienlang/alien)** (experimental, index 55.9). A functional, garbage-collected language for coding agents, built to native code or WebAssembly.
  The compiler turns contracts written beside the code into Lean proofs, and checks effects such as files, network and process calls across modules. [Source](https://github.com/alienlang/alien/blob/main/docs/verification-and-security.md)
  **Compare:** Give one agent the same 10 tasks in both. Compare dollars per passing task. If Alien's garbage collection makes it cheaper than ANVL's ownership at similar speed, ANVL should offer a simpler way to share data.
  **Careful:** One page says it uses fewer tokens than Python, another says 5% more. This index measures 163 against Python's 88. Speed claims are its own.
- **[Crystal](https://github.com/crystal-lang/crystal)** (established, index 29.7). Compiled language with Ruby-like syntax, type inference, garbage collection and light threads.
  Types are inferred, and a variable that may be nil gets a union type. Calling a method nil lacks fails to compile until an if test rules nil out. [Source](https://crystal-lang.org/reference/latest/syntax_and_semantics/if_var.html)
  **Compare:** Drop local type annotations from ANVL programs, as Crystal allows, then count tokens and first-try compiles. If tokens fall and errors do not rise, ANVL should infer more types.
  **Careful:** The index runs tiny programs that start and exit, so it says little about garbage collection in long-running services.
- **[AWK](https://git.savannah.gnu.org/cgit/gawk.git)** (established, index 27.5). A small language for picking lines and columns out of text. This entry is the GNU version.
  A program is a list of patterns with actions. Awk reads each line and splits it into fields by itself, so the code holds only the rule. [Source](https://manpages.debian.org/stable/gawk/gawk.1.en.html)
  **Compare:** Give an agent 20 log-summary tasks in both. Compare dollars and source tokens per passing task. If AWK costs under half as much, ANVL needs a short form for reading lines and fields.
  **Careful:** The score is for GNU Awk. Debian also ships mawk and original-awk, and the result may not carry over to them.
- **[Bash/Shell](https://git.savannah.gnu.org/cgit/bash.git)** (established, index 23.9). The GNU command shell, used to run programs and join them together in scripts.
  Version 5.3 can capture a command's output without starting a child process, using ${ command; }. [Source](https://tiswww.case.edu/php/chet/bash/NEWS)
  **Compare:** Give an agent 10 tasks that join three existing programs. If Bash passes as many hidden tests for less money, ANVL needs a simple standard way to run and pipe other programs.
  **Careful:** Startup is 3.5 ms of a 62.6 ms median, so the score mostly measures loops and arithmetic rather than running other programs.
- **[R](https://svn.r-project.org/R/)** (established, index 17.4). A language for statistics, data tables and charts.
  Integer overflow does not wrap. It returns a missing value with a warning, so the bad result is marked and the program keeps running. [Source](https://stat.ethz.ch/R-manual/R-devel/library/base/html/Arithmetic.html)
  **Compare:** Give an agent 10 table tasks: group, join and fit a line. If R passes more hidden checks for less money, ANVL should add a table library or document handing that work to R.
  **Careful:** 207 of its 226 ms median is startup, so the rank says little about R's speed on real data.

## Edits and rebuilds

Can several agents change one program quickly without breaking each other's work?

- **[Pomarlang](https://github.com/bbodi/pomarlang/releases)** (experimental, index 47.9). Small systems language that compiles fast and marks every change and allocation in the code.
  A debug build of 50,000 lines takes about 48 ms and 48 MB of memory on a 24-core Linux machine, by the author's own benchmark. It writes machine code directly instead of using LLVM. [Source](https://bbodi.github.io/pomarlang/)
  **Compare:** Time a one-function edit and rebuild at 1,000, 10,000 and 50,000 lines. If Pomar stays under 0.1 s while ANVL slows as programs grow, ANVL needs a faster debug build path.
  **Careful:** The index links no source; this entry uses bbodi/pomarlang, whose version matches. The 48 ms is a debug build; release took about 4.5 s.
- **[Kova](https://github.com/kovalang-org)** (experimental, index 62.2). Native language for agents to write and people to review, built around very fast compile times.
  In its own test, 16 copies of a 50,000-line program each took 20 edits with tests. All finished in 7.8 seconds, against 68.6 for Rust and 43.0 for Blood. [Source](https://github.com/kovalang-org/kova/blob/main/bench/results/SWARM-HEADLINE.md)
  **Compare:** Run Kova's loop on a 50,000-line ANVL program: 16 copies, 20 edits each with tests. If ANVL takes over twice Kova's time or disk per copy, fix incremental builds before adding features.
  **Careful:** The speed tables are its author's own, and the public repository was about two weeks old when checked.
- **[Fire](https://github.com/justrach/firelang)** (experimental, index 63.6). Language for AI agents where a solver checks each function's stated rules before it compiles.
  The maker reports 65 ms to rebuild after changing one of 32 small functions, against 97 ms for Rust, in development builds on one Apple laptop. [Source](https://github.com/justrach/firelang/blob/main/film/art/fire-rebuilds.txt)
  **Compare:** Change one of 32 functions and rebuild in Fire, Rust and ANVL on one machine. Fire reports 65 ms, and 97 ms for Rust. If ANVL takes over twice Rust's time, incremental builds should come first.
  **Careful:** The index builds Fire with --system, which skips proofs and lets arithmetic wrap, so its score is for the unchecked mode.
- **[HolyC](https://github.com/Jamesbarford/holyc-lang)** (experimental, index 47.0). A modern compiler for the C dialect that Terry Davis created for his TempleOS operating system.
  Running with hcc -jit -Memsafe tracks every MAlloc and Free, then reports double frees, bad frees and leaks when the program exits. [Source](https://github.com/Jamesbarford/holyc-lang/blob/main/src/cli.c)
  **Compare:** Time ten small programs from edit to output with hcc -jit and with ANVL's interpreter. If ANVL takes over twice as long, cut its start-up time before adding language features.
  **Careful:** The score is for this compiler, not the TempleOS original. Its README warns of many bugs and uneven error messages.
- **[H0](https://github.com/h0lang/h0)** (experimental, index 69.3). Very terse language for AI agents: one function per line, with Korean letters as shorthand.
  Each function is one line with its own hash. An edit states the hash it expects and is refused if that function has changed since, so two agents cannot silently overwrite each other. [Source](https://github.com/h0lang/h0/blob/main/README.md)
  **Compare:** Give two agents overlapping edits to one file, 100 times. Count lost or broken changes with ANVL's tools and with H0's hash-checked edits. If H0 loses fewer, ANVL should add the check.
  **Careful:** Its index code uses one-letter registers, not the shared variable names, which cuts tokens. Its own speed table covers only two byte loops.
- **[SEMAPRAX](https://github.com/wavect/semaprax)** (experimental, index 42.3). A language whose tools let AI agents query and edit a program by meaning, not just by text.
  An edit names the exact program revision it was planned against. If the code has changed since, the tool rejects the patch and leaves the files alone. It can also preview what a rename touches. [Source](https://github.com/wavect/semaprax#preview-a-rename)
  **Compare:** Have two agents edit one module at the same time. If Semaprax's revision-bound patches leave fewer silently broken merges than ANVL's text edits, ANVL should reject edits planned against an old revision.
  **Careful:** Its own status table rates the full goal as partial, and it says verified does not mean fully proven.
- **[ZeroLang](https://github.com/vercel-labs/zerolang)** (experimental, index 47.1). Vercel Labs project: once a language edited as a graph, now tools for agents writing machine code.
  Version 0.3.4 stored the program as a typed graph. Agents sent edits by node, and stale or badly typed edits were refused before anything was saved. [Source](https://github.com/vercel-labs/zerolang/blob/v0.3.4/README.md)
  **Compare:** Give agents the same ten changes as checked graph edits and as ANVL text edits. If graph edits waste fewer tokens on failed or stale changes, ANVL should add an edit-by-symbol command.
  **Careful:** The index scored 0.3.4 from June 2026. Its README now says it is not a programming language, so the score covers a dropped design.
- **[Dart](https://github.com/dart-lang/sdk)** (established, index 28.7). Google's typed, garbage-collected language, best known for writing Flutter apps.
  Package authors can ship machine-applied fixes for their API changes. Users preview them with dart fix --dry-run and apply them with dart fix --apply. [Source](https://dart.dev/tools/dart-fix)
  **Compare:** Rename a library function that 50 callers use. If agents updating ANVL code miss a call or spend more than running dart fix once, ANVL should let packages ship their own migrations.
  **Careful:** The index programs are tiny, so about two thirds of its measured time is start-up.

## Contracts and proofs

Which mistakes can be ruled out before the program runs, and what does that cost to write?

- **[Metal](https://github.com/ParkerrDev/metal-lang)** (experimental, index 82.6). Small systems language that proves rules about integer programs before making native code or Wasm.
  In its own test of six faulty edits, the default build blocked all six. Rust warned on two and built all six, but strict Clippy and shadowing lints made Rust block all six too. [Source](https://github.com/ParkerrDev/metal-lang/blob/master/bench/guardrails/results.md)
  **Compare:** Port Metal's six faulty edits: overflow, divide, negate, unused input, dropped value, reused name. If ANVL's default build accepts any that Metal blocks, ANVL should reject it by default.
  **Careful:** Metal's author runs the index. Metal gained a short form with single-letter names after an earlier edition, because of its code size score.
- **[Rattle](https://github.com/anthropics/rattle)** (experimental, index 63.5). A Rust-like research language from Anthropic that proves programs correct before it builds them.
  Its proved zlib unpacks files about 1.5 times as fast as libdeflate in its authors' early benchmark, with the proof covering the final machine code. [Source](https://github.com/anthropics/rattle)
  **Compare:** Plant 20 overflow and bounds bugs. Count how many each compiler rejects before running, and the agent cost to fix them. If Rattle rejects more at similar cost, ANVL should add provable contracts.
  **Careful:** Its page lists known holes and warns against real use. Speed results are its own. Building the compiler takes four to six hours.
- **[Truss](https://github.com/finiteloop/truss)** (experimental, index 58.4). A language for AI agents where each package states what it does and must prove it.
  Libraries ship a proof file beside the source. Callers rely on the contract and replay the proof instead of redoing it. A separate Rust verifier can check selected machine code in the final program. [Source](https://github.com/finiteloop/truss#readme)
  **Compare:** Swap a library and time the recheck in both. If stored proofs catch the same seeded bugs in less time than ANVL needs to recheck, ANVL packages should carry evidence that callers can replay.
  **Careful:** Its README calls it just a prototype. Proofs cover only the stated claims and rest on listed assumptions about the operating system.
- **[Dewdrop](https://github.com/dewdrop-org/dewdrop)** (experimental, index 63.2). Systems language with region memory and built-in proofs, for native code and WebAssembly.
  Contracts can be proved at compile time without an outside solver. Strict mode rejects unproved functions and any assume. Proved facts let the compiler drop run-time guards. [Source](https://github.com/dewdrop-org/dewdrop/blob/HEAD/docs/formal-verification.md)
  **Compare:** Time loops whose index bounds Dewdrop proves against ANVL with its checks left in. If the proved code is clearly faster at equal safety, ANVL should use its contracts to remove checks.
  **Careful:** The licence gives no rights to Anthropic, or to Claude when it works for Anthropic's benefit. It says independent users may use the work with tools they choose, for their own non-Anthropic purposes. Read it before testing with Claude. Overflow wraps in the indexed build.
- **[Foundation](https://github.com/mirkobrombin/foundation-lang)** (experimental, index 45.8). Compiled language where services, routes and contracts are part of the source the compiler checks.
  In Language 2, a function marked @proved fails the build unless every obligation is proved. The compiler then drops the bounds and range checks it proved can never fail. [Source](https://github.com/mirkobrombin/foundation-lang/blob/main/docs/verification.md)
  **Compare:** Count the run-time checks @proved removes from a parser and a sort, and the tokens of proof text it costs. If most checks go for little text, ANVL should try the same kind of small prover.
  **Careful:** Commits are dated from May 2025 but the GitHub repository dates from August 2026. Proofs need the optional Language 2 setting.
- **[Vow](https://github.com/vow-lang/vow)** (experimental, index 39.4). A language for AI agents that checks written promises about code with a solver before building.
  The compiler passes contracts to a bounded model checker and returns failing inputs as JSON, so an agent can repair the code and try again. Debug builds also check contracts at run time. [Source](https://github.com/vow-lang/vow#readme)
  **Compare:** Give agents Vow's 40 benchmark specs in both languages at equal spend. If solver counterexamples pass more hidden tests than ANVL's run-time checks, ANVL should report a failing input at compile time.
  **Careful:** Release builds drop contract checks and plain arithmetic wraps. The index programs have no contracts, so the score says nothing about verification.
- **[Quod](https://github.com/quod-lang/quodlang)** (experimental, index 42.5). Language where an agent writes code with a proof, then compiles it to Rust, C# or Python.
  The compiler rejects a contract that allows two different results for one input, and prints that input with both results. [Source](https://github.com/quod-lang/quodlang#what-quod-adds)
  **Compare:** Have agents write tests for ten ANVL tasks, then search for wrong programs that still pass. If more slip through than with Quod's contract check, ANVL should try a similar check.
  **Careful:** The index used its run-time checks because most programs were not proved, so the score does not measure verified code.
- **[AICore](https://github.com/keaz/aicore)** (experimental, index 33.5). Rust-like language for people and AI agents that declares side effects and checks contracts.
  A function marked total must be shown to return for every allowed input. The compiler rejects indexing, open-ended loops, and any overflow or division it cannot prove safe. [Source](https://github.com/keaz/aicore/blob/main/docs/reference/effects.md)
  **Compare:** Write 50 small functions that should never panic. Count how many AICore accepts as total and how many ANVL's panic tracking clears. If AICore clears more, ANVL should reason about value ranges.
  **Careful:** The index saw && and || run both sides; current docs say they stop early, so retest. Its own status table calls memory work partial.
- **[Aver](https://github.com/jasisz/aver)** (experimental, index 34.9). A small functional language for AI to write and people to review, with intent and tests in the code.
  It can ship a WebAssembly module with a Lean proof, tied to its exact bytes, of what selected exports compute. A separate verifier checks the proof without trusting the compiler. [Source](https://github.com/jasisz/aver/blob/main/docs/certification.md)
  **Compare:** Show reviewers the same changes in both languages, some of them wrong. If Aver's stated intent helps them catch more than ANVL's effect signatures alone, ANVL should keep intent beside the code.
  **Careful:** The score is for generated Rust, with loops and branches turned into 447 functions. The proofs cover WebAssembly output, not that Rust build.
- **[Prove](https://code.botwork.se/Botwork/prove)** (experimental, index 40.5). Language where each function states its intent and promises, built partly to resist AI-written code.
  A recursive function must name a measure that shrinks on every call. The compiler rejects it when it cannot show that, unless the author marks the function trusted. [Source](https://code.botwork.se/Botwork/prove/src/branch/main/docs/contracts.md)
  **Compare:** Seed endless-recursion bugs in both. If Prove's shrinking-measure rule stops them at compile time for a small token cost, ANVL should offer the same rule for recursive functions.
  **Careful:** Its docs say one goal is to stop AI generating correct Prove code. The indexed build has no bounds checks, so its speed is not like for like.
- **[Millipede](https://github.com/graydon/millipede)** (experimental, index 46.6). Research language inside Lean, with a proved compiler and fixed limits on time and memory.
  Each build writes a file listing limits on stack use and on instructions per step. Its gzip compressor is proved against the format's standards, and its unpacker is proved safe on any input. [Source](https://github.com/graydon/millipede/blob/main/doc/status.md)
  **Compare:** Write a gzip decoder in ANVL and feed it a million corrupted files. If ANVL ever panics where Millipede returns an error, ANVL should add a way to prove that a function cannot panic.
  **Careful:** The index linked it in unproved mode, so no proof covers the timed program. The author says they cannot say with high confidence how true its claims are.
- **[F*](https://github.com/FStarLang/FStar)** (established, index 23.3). Language for writing programs with machine-checked proofs, then turning them into OCaml, F# or C.
  HACL*, a cryptography library written in F*, is proved memory safe, correct and free of secret-dependent timing, then compiled to plain C. [Source](https://github.com/hacl-star/hacl-star)
  **Compare:** Write one length-prefixed message parser in ANVL and in F* compiled to C, then fuzz both. If ANVL crashes or accepts input that the F* proof rules out, ANVL needs checkable length facts.
  **Careful:** HACL* is in maintenance mode and pinned to an older F*. The index build skipped proofs with --lax and ran as OCaml, so it shows neither the cost nor the benefit of proving.
- **[Raptor](https://github.com/xyzzyapps/raptor)** (experimental, index 38.3). Perl-like scripting language based on part of Raku, run by a Go program or compiled through C.
  A variable can carry a rule that is checked again on every assignment, so a bad value is caught where it is set. Random-input tests are part of the language. [Source](https://github.com/xyzzyapps/raptor)
  **Compare:** Plant 20 bad-value bugs in an ANVL program and compare plain types with a rule checked at each assignment. If the rules catch five or more extra, ANVL should add types with a stated range.
  **Careful:** Its benchmark page claims wins over C but says Windows startup takes most of the time in short tests. Its docs warn of bugs and memory leaks.

## Effects and access

Do ANVL's effects say enough about what code can do, and do they stop it?

- **[Omega (AienOS)](https://github.com/drakestapleton/omega-mv)** (experimental, index 82.1). A pointer-free systems language that builds small programs, GPU code and its own compiler.
  It lists the system calls a program can make from its source, checks the compiled file holds no others, and can build a Linux filter that blocks the rest. [Source](https://github.com/drakestapleton/omega-mv/blob/main/docs/handbook/05-memory-effects-and-safety.md)
  **Compare:** Trace the system calls of 20 compiled programs. If Omega's source-derived list matches every trace and ANVL's effects miss any call, ANVL should check effects against the compiled file.
  **Careful:** Its release notes report gains on a 96-task suite, the same count as this index, so its rank may reflect tuning. Its other results are its own.
- **[Sweat](https://github.com/taserob/sweat-lang)** (experimental, index 81.1). Native systems language with its own compiler and no libc, meant for both people and coding agents.
  Mark a function @realtime and the compiler walks every call it can reach. It rejects any that allocates, frees, blocks or does I/O, and prints the call chain. [Source](https://github.com/taserob/sweat-lang/blob/main/SPEC.md)
  **Compare:** Give agents a no-allocation task in both. If Sweat's one attribute and call-chain error reach a passing fix in fewer tokens than ANVL's alloc effect, ANVL should print the chain too.
  **Careful:** Nine days old at this check. The README's speed table against Rust is the maker's own and predates version 1.1.7.
- **[V](https://github.com/vlang/v)** (experimental, index 38.2). A small, fast-compiling language close to Go that turns its code into C.
  A function marked noalloc is rejected if it, or any function it can reach, might allocate memory. The error shows the chain of calls that leads there. [Source](https://github.com/vlang/v/blob/master/doc/noalloc.md)
  **Compare:** Mark 20 functions as allocation-free in both. Count wrong rejections and missed allocations. If V's check makes fewer mistakes or its errors get fixed in fewer turns, ANVL should copy its call chains.
  **Careful:** Integer overflow wraps silently unless a flag is set, and production builds remove contract checks. Check the flags behind any claim.
- **[Hale](https://github.com/hale-lang/hale)** (experimental, index 30.4). A language for services built from components that own their state and exchange typed messages.
  A function can carry number limits, such as 0 allocations and 4,096 stack bytes per call. The compiler finds the worst path through everything it calls and rejects code over the limit. [Source](https://github.com/hale-lang/hale/blob/main/docs/src/effects.md)
  **Compare:** Write 10 functions that break an allocation or stack limit. If Hale rejects more of them than ANVL's yes-or-no alloc effect does, with few false alarms, ANVL should add number limits.
  **Careful:** Proofs cover only the claims you name, under stated assumptions. Any release may break existing code.
- **[Omega (CathedralOS)](https://github.com/CathedralOS/Omega)** (experimental, index 48.0). A systems language that makes code prove its memory use, crashes and system access are allowed.
  A signature must say when a function can crash, such as only when a divisor is zero, and which services it can reach, such as file writes. Calls that break either rule do not compile. [Source](https://github.com/CathedralOS/Omega#machines-)
  **Compare:** Write callers of a function that panics only on zero. If Omega's conditional crash clause marks fewer safe callers as panicking than ANVL's effect does, with no more repair turns, ANVL should add conditions.
  **Careful:** Its safety table lists design guarantees, and version 0.1.0 came out on 25 December 2026. No outside check of them was found.
- **[Sigil](https://github.com/goodnasubi/sigil)** (experimental, index 54.4). Language for AI to write while people review only each function's purpose, promises and effects.
  The effects a function declares must equal the ones the compiler infers, or it is an error. The sigil spec command prints just the contracts for a person to review. [Source](https://github.com/goodnasubi/sigil/blob/main/llms.txt)
  **Compare:** Seed ANVL code with undeclared and leftover effects and have reviewers see signatures only. If Sigil's exact match exposes more of them, ANVL should also require an exact match.
  **Careful:** Contracts are checked while the program runs; only a small subset is proved. The required clauses add to its token count.
- **[Nim](https://github.com/nim-lang/Nim)** (established, index 46.0). A compiled general-purpose language with Python-like layout and automatic memory management.
  The compiler follows calls to work out which exceptions a function can raise. A function marked raises: [] fails to compile if an ordinary exception can escape. Defects, such as division by zero, are not tracked. [Source](https://nim-lang.org/docs/manual.html)
  **Compare:** Port 20 functions with error paths. Count tokens spent on effect notes and bugs caught. If Nim infers the same facts and catches as many bugs for fewer tokens, ANVL should infer more effects.
  **Careful:** The -d:danger flag removes bounds and overflow checks, so check which flag a speed result used. The index does not say.
- **[Calor](https://github.com/juanmicrosoft/calor)** (experimental, index 20.0). Language for coding agents that states side effects and contracts, then compiles to C#.
  In a July 2026 test, agents caught 9 of 9 planted bugs in Calor and 4 of 9 in C#. The gain vanished when the test was rerun in December with a newer model and Calor version: agents caught all nine in both languages. [Source](https://github.com/juanmicrosoft/calor/blob/main/docs/benchmarking/evidence-ledger.md)
  **Compare:** Run Calor's five agent tasks in ANVL with effect labels required, then inferred. If required labels cost more and catch no extra planted bugs, ANVL should infer them.
  **Careful:** In its own December test of five tasks, agents cost about 1.4 times as much in Calor as in C#, and every run passed in both.
- **[Ultraviolet](https://github.com/blacklight-foundation/ultraviolet)** (experimental, index 27.4). Systems language where files and network are reachable only through values passed to a function.
  A program receives an explicit Context and can pass on a narrower version, such as file access limited to one folder. A function cannot use access it was not given. [Source](https://ultraviolet-lang.org/)
  **Compare:** Plant a hidden network call deep in a library in both. If Ultraviolet's passed-in access stops it and ANVL's effects only label it, ANVL should add access values that can be narrowed.
  **Careful:** No commits seen since 3 July 2026. The specification runs past 31,000 lines, and this check did not confirm the compiler does all of it.
- **[Lumen](https://github.com/alliecatowo/lumen)** (experimental, index 23.6). Language for building AI agent workflows, with typed tools, limits on their use and tracked effects.
  Every call to an outside tool is checked against grants, such as a time limit, token cap or allowed domain, before it runs. A trace can record its input and output. [Source](https://github.com/alliecatowo/lumen/blob/main/SPEC.md)
  **Compare:** Write one tool-calling agent in both and try calls that break a limit. If Lumen's grants block more of them with less code, ANVL should let an effect declaration carry limits.
  **Careful:** It targets AI workflows, not systems code. The index timed it through its test command because lumen run prints extra lines.
- **[Tcl](https://github.com/tcltk/tcl)** (established, index 23.0). A long-lived scripting language, often built into other programs and used for testing.
  A parent script can run untrusted code in a safe interpreter with file and process commands hidden, and cap its command count or set a deadline. The script cannot catch the limit error. [Source](https://www.tcl-lang.org/man/tcl9.0/TclCmd/interp.html)
  **Compare:** Run an endless loop from an untrusted agent in both. If ANVL's WebAssembly runner cannot stop it at a set budget and report it as cleanly as Tcl's interp limit, ANVL needs a built-in step limit.
  **Careful:** It is interpreted, and about two thirds of its index time is start-up.
- **[Agentica](https://github.com/agentica-lang/agentica)** (experimental, index 28.7). Ruby-like language with static types and unchangeable values that runs on its own virtual machine.
  Ignoring a returned Result is a compile error, CHECK-UNUSED-RESULT. Code must handle it, pass it on or discard it by name. [Source](https://github.com/agentica-lang/agentica/blob/master/skills/agentica-programming/SKILL.md)
  **Compare:** Plant 20 ignored errors in matching ANVL and Agentica programs. If Agentica rejects them at compile time and ANVL lets them through, ANVL should make an unused error result an error.
  **Careful:** Start-up on its virtual machine is 2.4 of its 4.2 ms run time, so short programs say little about longer jobs.

## Ownership and data layout

Is there an easier way to share or lay out data at the same safety and speed?

- **[Gig](https://github.com/UBIDECO/gig)** (experimental, index 57.0). Memory-safe systems language built from Zig, with lightweight tasks and no garbage collector.
  Safe pointers can only read, and each is tied to a block of code, so most references need no lifetime notes. Data changes through local variables or by handing over ownership, and no task outlives its block. [Source](https://github.com/GigLang/gig/blob/gig/README.md)
  **Compare:** Port the same ten pointer-heavy programs to both. Count lines, agent retries and annotations. If Gig's read-only pointers need fewer fixes at equal safety, ANVL should simplify its ownership rules.
  **Careful:** Audits on 17 and 21 December 2026 found 14 and then 5 more ways to break memory or thread safety without unsafe. The project says the last 5 are fixed. Most unsafe library code was not audited line by line.
- **[H](https://github.com/hlangdev/h-lang)** (experimental, index 46.8). Compiled language with Ruby-like syntax and a garbage collector that can be switched off.
  Memory taken inside an arena block cannot be returned or stored outside it. The compiler checks this without lifetime annotations, then frees everything at once when the block ends. [Source](https://github.com/hlangdev/h-lang/blob/main/wiki/Memory-Model.md)
  **Compare:** Write ten parsers and frame loops that need scratch memory. Compare speed, peak memory and annotations. If H's checked arena blocks win on two of three, ANVL should add scoped arenas.
  **Careful:** Its own tests put it level with C, but there it used unchecked pointers while Rust and Go kept their checks. Whole numbers wrap on overflow.
- **[Zed (dataflow language)](https://github.com/ZedPL/zedc)** (experimental, index 44.7). A dataflow language where values never change, so code can run in parallel. Not the Zed editor.
  An index or division that could fail returns a named failure the caller must handle. When the compiler proves the range is safe, the check disappears. [Source](https://github.com/ZedPL/zedc/wiki/Features)
  **Compare:** Rebuild a tree and update a large array in both. Compare run time and agent fix attempts. If Zed's reference counting matches ANVL's speed with fewer attempts, ANVL should relax ownership rules.
  **Careful:** Its "beats gcc" headline covers 7 of 8 chosen programs. Across all 17 in the same report it takes 1.46 times as long as C.
- **[Objective-C](https://github.com/llvm/llvm-project)** (established, index 45.8). C with Smalltalk-style objects, long the main language for Mac and iPhone apps.
  With ARC, the compiler inserts the retain and release calls for objects, so code gets automatic memory management without a garbage collector. [Source](https://clang.llvm.org/docs/AutomaticReferenceCounting.html)
  **Compare:** Have agents build a shared, changing object graph in Objective-C with ARC and in ANVL. If the ARC versions pass more hidden tests for less money, ANVL needs an easier way to share data.
  **Careful:** Its index programs use 106 tokens against 105 for C, so the score probably says little about its object features.
- **[Koru](https://github.com/korulang/koru)** (experimental, index 45.5). A systems language where each call must handle every named outcome; it compiles through Zig.
  Types can carry duties such as commit or close, and the compiler refuses code that skips them. In its own four-bug test, Koru refused unchecked input at compile time where plain Rust accepted it. [Source](https://github.com/korulang/koru/blob/main/bakeoff/README.md)
  **Compare:** Seed 20 bugs such as a skipped commit, an unclosed handle or unchecked input. If Koru refuses more of them at compile time than ANVL's ownership rules do, ANVL should track required next steps in types.
  **Careful:** Default builds are debug builds and fast builds drop checks, so ask which mode a timing used. Its status page listed 24 failing tests on 24 December.
- **[Odin](https://github.com/odin-lang/Odin)** (established, index 48.0). C alternative with manual memory management, used for graphics tools, games and desktop apps.
  Marking an array #soa stores each field in its own block of memory, while code keeps the same item.field syntax. [Source](https://odin-lang.org/docs/overview/#soa-data-types)
  **Compare:** Sum one field across a million records in ANVL and in an Odin #soa array. If ANVL is over 1.5 times slower, give it an opt-in column layout that keeps the same field syntax.
  **Careful:** Its index programs let signed overflow wrap, so its times leave out a check that ANVL and some rivals pay for.

## Native code and other languages

Is the output small and fast, the same on every target, and easy to connect to C?

- **[BuildLang](https://github.com/HarperZ9/buildlang)** (experimental, index 78.6). Systems language whose function signatures list side effects; it compiles mainly through C.
  Programs that use only integers, slices, arguments and printed output can be built without the C library. Its own write-up gives a 48 KiB median memory peak, against 2,083 KiB for C. [Source](https://github.com/HarperZ9/buildlang/blob/main/docs/LANGUAGE-INDEX-V2.11.md)
  **Compare:** Build ten index programs in ANVL with and without the C library. If dropping it cuts peak memory below 100 KiB with no slowdown, ANVL should offer that mode for programs with no heap or files.
  **Careful:** Its write-up claims first place at 79.90, but edition 14 ranks it fourth. Its docs call the linear type checker a lint, not a guarantee.
- **[Pascal](https://gitlab.com/freepascal.org/fpc/source)** (established, index 56.8). Free, long-lived Object Pascal compiler that makes native programs for many systems.
  Range checks can be switched on and off for a single statement, so a programmer can keep them everywhere except one measured hot spot. [Source](https://wiki.freepascal.org/$rangeChecks)
  **Compare:** Build the same programs from nothing in Free Pascal with checks on and in ANVL. If Pascal builds in under half the time and runs within 20% of ANVL's speed, ANVL's release build does too much work.
  **Careful:** The index compiles it with only -O3, so range checks are off and its score is for unchecked code.
- **[Modula-9](https://github.com/atverm/m9c)** (experimental, index 46.9). A Modula and Pascal style language for code that machines write and people audit.
  No compiler flag turns overflow and index checks off. The author measured a cost of about 3% on one benchmark and 24% in a tight matrix loop. A single loop can claim its range, which drops its checks, and a review command lists every claim. [Source](https://github.com/atverm/m9c/blob/main/docs/bench.md)
  **Compare:** Time a tight matrix loop in ANVL with checks on and off. If checks cost more than the 24% Modula-9 reports, ANVL should add a range claim for loops that reviewers can list.
  **Careful:** Benchmarks are the author's own, on one machine. The public repo is a mirror with one commit per release, so its history shows little.
- **[Visual Basic (.NET)](https://github.com/dotnet/roslyn)** (established, index 17.5). Microsoft's readable, typed .NET language, now kept stable instead of gaining new syntax.
  The compiler checks all integer arithmetic for overflow by default, and one build option turns the checks off. [Source](https://learn.microsoft.com/en-us/dotnet/visual-basic/reference/command-line-compiler/removeintchecks)
  **Compare:** Time one integer-heavy program in VB and ANVL with overflow checks on and off. If ANVL's checks add a larger share of run time than VB's, ANVL should remove checks it can prove are not needed.
  **Careful:** The index starts it through the dotnet command, so about 26 of its 28 ms is runtime startup.
- **[D](https://github.com/dlang/dmd)** (established, index 42.2). Compiled language in the C family, with garbage collection and code that can run while compiling.
  A C compiler is built into the D compiler. A D program can import a C source file by name and call it, with no hand-written binding file. [Source](https://dlang.org/spec/importc.html)
  **Compare:** Take five common C libraries and measure agent tokens and time to a first correct call. If D wins by importing C directly, ANVL should read C files itself rather than ask for bindings.
  **Careful:** The index used DMD. D's download page points to its GCC and LLVM compilers for strong optimization, so this run time may understate D.
- **[With](https://github.com/withlang-dev/with/releases/tag/v0.16.1)** (experimental, index 47.5). A systems language with ownership but no lifetime notes, built to use C libraries directly.
  The compiler contains Clang, so three commands can create a project, fetch a C library and run a program that calls it, with no separate C compiler. [Source](https://github.com/withlang-dev/with)
  **Compare:** Have an agent call SQLite and zlib from each language. Compare dollars and turns to a passing test. If With costs at least 20% less, ANVL should read C headers itself.
  **Careful:** The index build checked every index, but the spec says release builds do not. The author says the compiler still has safety bugs.
- **[Vala](https://gitlab.gnome.org/GNOME/vala)** (established, index 38.6). Language with C#-like syntax for GNOME desktop apps; it compiles to C.
  A library written in Vala comes with a C header, so C programs call it like any other C library. It adds no runtime layer of its own. [Source](https://gitlab.gnome.org/GNOME/vala/-/blob/main/README.md)
  **Compare:** Write one library in each and call it from C and Python. Count the lines of hand-written glue. If Vala needs far fewer, ANVL should produce a C header with every library build.
  **Careful:** Its array indexes are unchecked, so its speed skips work that checked languages do. The index does not test the desktop apps Vala is made for.
- **[Intent](https://github.com/lhaig/intent)** (experimental, index 41.5). Language for AI assistants to write, with rules stated on functions, compiled through Rust.
  One set of tests can run on several targets, and the tool reports when they disagree. Its compiler is also written in Intent and rebuilds its own tools byte for byte. [Source](https://github.com/lhaig/intent)
  **Compare:** Run ANVL's whole test set as native code and as Wasm, and compare every output and panic. If any case differs, ANVL's test command should run both targets by default.
  **Careful:** In its source, the direct Wasm backend writes 0 for array reads and skips contract checks, though the README says all targets enforce them.
- **[BHC (Haskell)](https://github.com/arcanist-sh/bhc)** (experimental, index 10.4). A new Haskell compiler written in Rust that produces native programs and WebAssembly.
  It compiles the same test programs with GHC, the main Haskell compiler, and compares output. All 219 agree so far. [Source](https://arcanist.sh/bhc/status/)
  **Compare:** Run ANVL's test programs natively and as WebAssembly, then compare output. bhc matches on 236 of 243. If ANVL matches on a smaller share, close that gap before adding targets.
  **Careful:** Compiled programs do not free memory yet, which may explain the 67 MiB peak. The 305 tokens are GHC's program plus a short header.

## Tests, libraries and long-running work

What should come with the language instead of being rebuilt each time?

- **[NanoLang](https://github.com/jordanhubbard/nanolang)** (experimental, index 40.4). Small language for AI models to write, with tests beside each function; it compiles to C.
  Functions carry shadow test blocks. By default the compiler runs them, including those of imported modules, before it writes the executable. [Source](https://github.com/jordanhubbard/nanolang/blob/main/docs/RELEASE_5.0.md)
  **Compare:** Give agents ten ANVL tasks, with and without a required test for each function. If required tests lift hidden-test passes by five points for under 20% more cost, ANVL should require them.
  **Careful:** The formal proofs cover a core subset, not the compiler, and the docs list checks that still differ between its two back ends.
- **[Astra](https://github.com/jaimeam/astra)** (experimental, index 20.5). Interpreted language for AI agents with declared effects, structured errors and repeatable tests.
  Tests swap effects for fixed stand-ins: a set clock, seeded randomness, an in-memory database or recorded web replies. A web request with no recording fails the test. [Source](https://github.com/jaimeam/astra/blob/main/docs/testing.md)
  **Compare:** Have agents write tests for code that uses time and network in both. If Astra's built-in stand-ins give fewer flaky or skipped tests, ANVL should let a test replace each effect.
  **Careful:** Startup is 309 ms in the index, though its docs call startup fast. The test setup turns text into byte lists first, which may add cost.
- **[Kujo](https://github.com/kujolang/kujo)** (experimental, index 22.6). Scripting language for automation and for programs that call AI models.
  It can save AI model replies to files and replay them offline, matched by a hash of the request that leaves out credentials. By default, a missing recording is an error, not a live call. [Source](https://github.com/kujolang/kujo/blob/main/docs/AI_RUNTIME.md)
  **Compare:** Test a program that calls an AI model 100 times in both. Measure test time, cost and flaky results. If Kujo's built-in recordings win, ANVL should offer replay for outside calls.
  **Careful:** Its docs say a normal run is not a sandbox; limits need the --untrusted flag. Most of its index run time is startup (29 of 35 ms).
- **[Ultra](https://github.com/leostera/ultralang)** (experimental, index 72.5). A systems language with a built-in state checker that builds small programs without other tools.
  Each program carries a hash-checked copy of its source that ultra pull can recover. ultra check explores declared state machines and says whether the search was exhaustive. [Source](https://github.com/leostera/ultralang#readme)
  **Compare:** Seed a bad state in a small bounded queue. If Ultra's state checker finds it and ANVL's tests miss it at a similar token cost, ANVL should add a small state explorer.
  **Careful:** Eight days old. Its README reports its score on this index for each release, so it may be tuned to it. The index lists no licence, but the repo has MIT.
- **[Hot](https://github.com/hot-dev/hot)** (experimental, index 12.7). Workflow language with its own runtime for events, schedules, AI agents and background jobs.
  Each run keeps the event that started it, so a failed step is retried with the same input. Finished steps earlier in the chain do not run again. [Source](https://hot.dev/docs/platform/durability)
  **Compare:** Kill a five-step job at random points in both. If Hot's saved events lose or repeat fewer steps than an ANVL version of similar length, ANVL needs a library for resumable jobs.
  **Careful:** Built for long-running services. In the index, 107 of its 144 ms is startup, so the score says little about its real use.
- **[LLMLang](https://github.com/paulprogrammer/llmlang)** (experimental, index 35.4). Terse prefix-style language for AI models, with web server, database and tracing features included.
  HTTP routes, SQL drivers and tracing come with the toolchain. One metadata line on a function records a timed OpenTelemetry span for each call. [Source](https://github.com/paulprogrammer/llmlang#auto-instrumented-telemetry)
  **Compare:** Have agents build one small web service with a database in LLMLang and in ANVL. If ANVL costs over twice as much, ship HTTP and SQL libraries before any new syntax.
  **Careful:** It promises to save tokens, yet the index counted 143 tokens for its programs against 105 for C.
- **[VibeLang](https://github.com/smithersai/vibelang)** (experimental, index 18.1). TypeScript compiler that lets each project add its own syntax through plugins.
  Plugins turn their own syntax into plain TypeScript before type checking. If two plugins claim the same syntax, the build stops and names both packages. [Source](https://github.com/smithersai/vibelang/blob/main/docs/user/src/setup/language-plugins.md)
  **Compare:** Write ten workflow and validation tasks in plain ANVL and in VibeLang with a fitting plugin. If the plugin version costs agents fewer tokens and errors, ANVL should test project-level syntax.
  **Careful:** The index ran it with no plugins, so its scores are really for TypeScript on Node. Its three listed plugins are still private.

## Already covered

These 30 index languages have records: [Ada](../language-matrix/profiles/ada-spark.md), Blood, [C](../language-matrix/profiles/c.md), [C#](../language-matrix/profiles/csharp.md), [C++](../language-matrix/profiles/cpp.md), [Common Lisp](../language-matrix/profiles/common-lisp.md), [F#](../language-matrix/profiles/fsharp.md), [Fortran](../language-matrix/profiles/fortran.md), [Go](../language-matrix/profiles/go.md), [Goose](../language-matrix/profiles/goose.md), [Haskell](../language-matrix/profiles/haskell.md), [Idris 2](../language-matrix/profiles/idris2.md), [Java](../language-matrix/profiles/java.md), [JavaScript](../language-matrix/profiles/javascript.md), [Kotlin](../language-matrix/profiles/kotlin.md), [Lean 4](../language-matrix/profiles/lean.md), [Lua](../language-matrix/profiles/lua.md), [Mojo](../language-matrix/profiles/mojo.md), MoonBit, [OCaml](../language-matrix/profiles/ocaml.md), [Perl](../language-matrix/profiles/perl.md), [PHP](../language-matrix/profiles/php.md), [Python](../language-matrix/profiles/python.md), [Ruby](../language-matrix/profiles/ruby.md), [Rust](../language-matrix/profiles/rust.md), [Scala](../language-matrix/profiles/scala.md), [Scheme](../language-matrix/profiles/scheme.md), [Swift](../language-matrix/profiles/swift.md), [TypeScript](../language-matrix/profiles/typescript.md), [Zig](../language-matrix/profiles/zig.md).

Blood and MoonBit have no profile link because their records are on the `codex/blood-roster` branch.
