# Detailed language feature inventory

Generated from the linked owners. This is a question-by-question inventory, not an exhaustive language specification or a score.

[Broad matrix](MATRIX.md) · [Method and meanings](README.md) · [Question catalogue](subfeatures.json) · [ANVL detail](detail-profiles/anvl.md)

365 subfeatures under 34 existing groups; 65 comparators plus ANVL. 6668/23725 classified comparator cells; 17057 unknown. Classified includes documented absence and partial mechanisms, not just available features. Coverage counts are not a completion percentage or evidence of runtime qualification.

Unknown children do not inherit a parent's support. ANVL intent is separate from implementation; unselected is not rejection, and no comparator finding approves ANVL semantics.

## Browse by feature

| Group | Questions | Parent capability |
| --- | --- | --- |
| [F01](detail-features/f01.md) | 14 | Bindings, arithmetic, conditions, direct functions |
| [F02](detail-features/f02.md) | 14 | Repetition, early exit, iteration |
| [F03](detail-features/f03.md) | 12 | Records, variants, tuples, destructuring and exhaustive matching |
| [F04](detail-features/f04.md) | 28 | Fixed arrays, slices, growable sequences, maps and sets |
| [F05](detail-features/f05.md) | 16 | Text, bytes, Unicode, formatting, regex and binary packing |
| [F06](detail-features/f06.md) | 14 | Numeric range/precision, decimal/big integers, vectors |
| [F07](detail-features/f07.md) | 9 | First-class functions, closures/captures, higher-order APIs |
| [F08](detail-features/f08.md) | 10 | Generators, lazy sequences and comprehensions |
| [F09](detail-features/f09.md) | 6 | Named/default/variadic arguments and ergonomic API calls |
| [F10](detail-features/f10.md) | 7 | Encapsulation, construction and composition |
| [F11](detail-features/f11.md) | 7 | Methods, properties and extensions |
| [F12](detail-features/f12.md) | 7 | Interfaces, traits, protocols and constrained polymorphism |
| [F13](detail-features/f13.md) | 6 | Runtime polymorphism, plugins and heterogeneous collections |
| [F14](detail-features/f14.md) | 6 | Class inheritance, overriding, mixins and delegation |
| [F15](detail-features/f15.md) | 8 | Generic reuse, inference and specialization |
| [F16](detail-features/f16.md) | 8 | Structural/union typing, narrowing and nullable values |
| [F17](detail-features/f17.md) | 11 | Advanced type relations, associated types, GADTs and type-level computation |
| [F18](detail-features/f18.md) | 7 | Modules, visibility, namespaces and abstraction boundaries |
| [F19](detail-features/f19.md) | 9 | Ownership, borrowing and alias control |
| [F20](detail-features/f20.md) | 7 | Deterministic resource cleanup |
| [F21](detail-features/f21.md) | 7 | Shared/cyclic data and automatic memory management |
| [F22](detail-features/f22.md) | 9 | Low-level layout, pointers, FFI, atomics and freestanding use |
| [F23](detail-features/f23.md) | 8 | Recoverable failure, absence, exceptions and propagation |
| [F24](detail-features/f24.md) | 9 | Contracts, effects and explicit authority |
| [F25](detail-features/f25.md) | 8 | Async tasks, structured concurrency and cancellation |
| [F26](detail-features/f26.md) | 9 | Channels, actors, isolation and synchronization |
| [F27](detail-features/f27.md) | 8 | Supervision, restart, distributed recovery and upgrade |
| [F28](detail-features/f28.md) | 9 | Compile-time computation, macros and derivation |
| [F29](detail-features/f29.md) | 7 | Reflection, annotations and dynamic adaptation |
| [F30](detail-features/f30.md) | 46 | Files, processes, networking, databases, time and cryptography |
| [F31](detail-features/f31.md) | 8 | Packages, dependency resolution, publishing and compatibility |
| [F32](detail-features/f32.md) | 11 | Formatting, diagnostics, debugging, tests, REPL and editor workflows |
| [F33](detail-features/f33.md) | 10 | Native, portable, embedded and host-language integration |
| [F34](detail-features/f34.md) | 10 | AI-readable structure, safe edits, reproducible repair and recovery |

## Browse by language

| Language | Classified | Unknown | Review date UTC |
| --- | --- | --- | --- |
| [ANVL](detail-profiles/anvl.md) | Separate intent and evidence | Not comparable | Local evidence inspection |
| [Ada/SPARK](detail-profiles/ada-spark.md) | 69 | 296 | 2026-10-03 |
| [APL](detail-profiles/apl.md) | 60 | 305 | 2026-10-03 |
| [Bend 2](detail-profiles/bend2.md) | 44 | 321 | 2026-10-03 |
| [C](detail-profiles/c.md) | 331 | 34 | 2026-10-03 |
| [C#](detail-profiles/csharp.md) | 348 | 17 | 2026-10-03 |
| [C++](detail-profiles/cpp.md) | 347 | 18 | 2026-10-03 |
| [Chapel](detail-profiles/chapel.md) | 59 | 306 | 2026-10-03 |
| [CLU](detail-profiles/clu.md) | 77 | 288 | 2026-10-03 |
| [COBOL](detail-profiles/cobol.md) | 38 | 327 | 2026-10-03 |
| [Common Lisp](detail-profiles/common-lisp.md) | 84 | 281 | 2026-10-03 |
| [Dafny](detail-profiles/dafny.md) | 66 | 299 | 2026-10-03 |
| [Datalog/Souffle](detail-profiles/datalog-souffle.md) | 59 | 306 | 2026-10-03 |
| [Eiffel](detail-profiles/eiffel.md) | 82 | 283 | 2026-10-03 |
| [Elixir](detail-profiles/elixir.md) | 54 | 311 | 2026-10-03 |
| [Erlang](detail-profiles/erlang.md) | 50 | 315 | 2026-10-03 |
| [Forth](detail-profiles/forth.md) | 55 | 310 | 2026-10-03 |
| [Fortran](detail-profiles/fortran.md) | 49 | 316 | 2026-10-03 |
| [Futhark](detail-profiles/futhark.md) | 49 | 316 | 2026-10-03 |
| [Gleam](detail-profiles/gleam.md) | 56 | 309 | 2026-10-03 |
| [Go](detail-profiles/go.md) | 283 | 82 | 2026-10-03 |
| [Haskell](detail-profiles/haskell.md) | 86 | 279 | 2026-10-03 |
| [Hazel](detail-profiles/hazel.md) | 53 | 312 | 2026-10-03 |
| [Idris 2](detail-profiles/idris2.md) | 86 | 279 | 2026-10-03 |
| [Interlisp](detail-profiles/interlisp.md) | 62 | 303 | 2026-10-03 |
| [Java](detail-profiles/java.md) | 353 | 12 | 2026-10-03 |
| [JavaScript](detail-profiles/javascript.md) | 134 | 231 | 2026-10-03 |
| [Julia](detail-profiles/julia.md) | 70 | 295 | 2026-10-03 |
| [Koka](detail-profiles/koka.md) | 72 | 293 | 2026-10-03 |
| [Kotlin](detail-profiles/kotlin.md) | 333 | 32 | 2026-10-03 |
| [Lustre](detail-profiles/lustre.md) | 30 | 335 | 2026-10-03 |
| [OCaml](detail-profiles/ocaml.md) | 101 | 264 | 2026-10-03 |
| [Oberon](detail-profiles/oberon.md) | 39 | 326 | 2026-10-03 |
| [Perl](detail-profiles/perl.md) | 52 | 313 | 2026-10-03 |
| [Pharo/Smalltalk](detail-profiles/pharo-smalltalk.md) | 85 | 280 | 2026-10-03 |
| [PHP](detail-profiles/php.md) | 66 | 299 | 2026-10-03 |
| [Pony](detail-profiles/pony.md) | 57 | 308 | 2026-10-03 |
| [Prolog](detail-profiles/prolog.md) | 58 | 307 | 2026-10-03 |
| [Python](detail-profiles/python.md) | 144 | 221 | 2026-10-03 |
| [Racket](detail-profiles/racket.md) | 304 | 61 | 2026-10-03 |
| [Roc](detail-profiles/roc.md) | 41 | 324 | 2026-10-03 |
| [Ruby](detail-profiles/ruby.md) | 60 | 305 | 2026-10-03 |
| [Rust](detail-profiles/rust.md) | 280 | 85 | 2026-10-03 |
| [Scala](detail-profiles/scala.md) | 73 | 292 | 2026-10-03 |
| [Scheme](detail-profiles/scheme.md) | 68 | 297 | 2026-10-03 |
| [Self](detail-profiles/self.md) | 58 | 307 | 2026-10-03 |
| [Swift](detail-profiles/swift.md) | 324 | 41 | 2026-10-03 |
| [TypeScript](detail-profiles/typescript.md) | 137 | 228 | 2026-10-03 |
| [Unison](detail-profiles/unison.md) | 72 | 293 | 2026-10-03 |
| [Zig](detail-profiles/zig.md) | 59 | 306 | 2026-10-03 |
| [Lean](detail-profiles/lean.md) | 81 | 284 | 2026-10-03 |
| [Wuffs](detail-profiles/wuffs.md) | 40 | 325 | 2026-10-03 |
| [Clojure](detail-profiles/clojure.md) | 301 | 64 | 2026-10-03 |
| [Lua](detail-profiles/lua.md) | 58 | 307 | 2026-10-03 |
| [F#](detail-profiles/fsharp.md) | 63 | 302 | 2026-10-03 |
| [Ballerina](detail-profiles/ballerina.md) | 77 | 288 | 2026-10-03 |
| [E](detail-profiles/e.md) | 45 | 320 | 2026-10-03 |
| [Mercury](detail-profiles/mercury.md) | 45 | 320 | 2026-10-03 |
| [Hylo](detail-profiles/hylo.md) | 39 | 326 | 2026-10-03 |
| [Effekt](detail-profiles/effekt.md) | 74 | 291 | 2026-10-03 |
| [Mojo](detail-profiles/mojo.md) | 56 | 309 | 2026-10-03 |
| [Nix](detail-profiles/nix.md) | 66 | 299 | 2026-10-03 |
| [Dhall](detail-profiles/dhall.md) | 63 | 302 | 2026-10-03 |
| [Sun](detail-profiles/sun.md) | 21 | 344 | 2026-10-05 |
| [Vx](detail-profiles/vx.md) | 10 | 355 | 2026-10-05 |
| [Kaikai](detail-profiles/kaikai.md) | 12 | 353 | 2026-10-05 |
