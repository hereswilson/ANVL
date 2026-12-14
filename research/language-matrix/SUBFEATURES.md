# Detailed language feature inventory

Generated from the linked owners. This is a question-by-question inventory, not an exhaustive language specification or a score.

[Broad matrix](MATRIX.md) · [Method and meanings](README.md) · [Question catalogue](subfeatures.json) · [ANVL detail](detail-profiles/anvl.md)

365 subfeatures under 34 existing groups; 70 comparators plus ANVL. 8527/25550 classified comparator cells; 17023 unknown. Classified includes documented absence and partial mechanisms, not just available features. Coverage counts are not a completion percentage or evidence of runtime qualification.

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
| [Ada/SPARK](detail-profiles/ada-spark.md) | 99 | 266 | 2026-10-12 |
| [APL](detail-profiles/apl.md) | 65 | 300 | 2026-10-12 |
| [Bend 2](detail-profiles/bend2.md) | 49 | 316 | 2026-10-12 |
| [C](detail-profiles/c.md) | 331 | 34 | 2026-10-12 |
| [C#](detail-profiles/csharp.md) | 348 | 17 | 2026-10-12 |
| [C++](detail-profiles/cpp.md) | 347 | 18 | 2026-10-12 |
| [Chapel](detail-profiles/chapel.md) | 79 | 286 | 2026-10-12 |
| [CLU](detail-profiles/clu.md) | 88 | 277 | 2026-10-12 |
| [COBOL](detail-profiles/cobol.md) | 43 | 322 | 2026-10-12 |
| [Common Lisp](detail-profiles/common-lisp.md) | 114 | 251 | 2026-10-12 |
| [Dafny](detail-profiles/dafny.md) | 74 | 291 | 2026-10-12 |
| [Datalog/Souffle](detail-profiles/datalog-souffle.md) | 65 | 300 | 2026-10-12 |
| [Eiffel](detail-profiles/eiffel.md) | 86 | 279 | 2026-10-12 |
| [Elixir](detail-profiles/elixir.md) | 81 | 284 | 2026-10-12 |
| [Erlang](detail-profiles/erlang.md) | 74 | 291 | 2026-10-12 |
| [Forth](detail-profiles/forth.md) | 72 | 293 | 2026-10-12 |
| [Fortran](detail-profiles/fortran.md) | 72 | 293 | 2026-10-12 |
| [Futhark](detail-profiles/futhark.md) | 58 | 307 | 2026-10-12 |
| [Gleam](detail-profiles/gleam.md) | 96 | 269 | 2026-10-12 |
| [Go](detail-profiles/go.md) | 283 | 82 | 2026-10-12 |
| [Haskell](detail-profiles/haskell.md) | 113 | 252 | 2026-10-12 |
| [Hazel](detail-profiles/hazel.md) | 178 | 187 | 2026-10-12 |
| [Idris 2](detail-profiles/idris2.md) | 111 | 254 | 2026-10-12 |
| [Interlisp](detail-profiles/interlisp.md) | 62 | 303 | 2026-10-12 |
| [Java](detail-profiles/java.md) | 354 | 11 | 2026-10-12 |
| [JavaScript](detail-profiles/javascript.md) | 149 | 216 | 2026-10-12 |
| [Julia](detail-profiles/julia.md) | 89 | 276 | 2026-10-12 |
| [Koka](detail-profiles/koka.md) | 94 | 271 | 2026-10-12 |
| [Kotlin](detail-profiles/kotlin.md) | 333 | 32 | 2026-10-12 |
| [Lustre](detail-profiles/lustre.md) | 39 | 326 | 2026-10-12 |
| [OCaml](detail-profiles/ocaml.md) | 121 | 244 | 2026-10-12 |
| [Oberon](detail-profiles/oberon.md) | 74 | 291 | 2026-10-12 |
| [Perl](detail-profiles/perl.md) | 61 | 304 | 2026-10-12 |
| [Pharo/Smalltalk](detail-profiles/pharo-smalltalk.md) | 95 | 270 | 2026-10-12 |
| [PHP](detail-profiles/php.md) | 80 | 285 | 2026-10-12 |
| [Pony](detail-profiles/pony.md) | 78 | 287 | 2026-10-12 |
| [Prolog](detail-profiles/prolog.md) | 65 | 300 | 2026-10-12 |
| [Python](detail-profiles/python.md) | 160 | 205 | 2026-10-12 |
| [Racket](detail-profiles/racket.md) | 304 | 61 | 2026-10-12 |
| [Roc](detail-profiles/roc.md) | 95 | 270 | 2026-10-12 |
| [Ruby](detail-profiles/ruby.md) | 74 | 291 | 2026-10-12 |
| [Rust](detail-profiles/rust.md) | 280 | 85 | 2026-10-12 |
| [Scala](detail-profiles/scala.md) | 104 | 261 | 2026-10-12 |
| [Scheme](detail-profiles/scheme.md) | 124 | 241 | 2026-10-12 |
| [Self](detail-profiles/self.md) | 65 | 300 | 2026-10-12 |
| [Swift](detail-profiles/swift.md) | 324 | 41 | 2026-10-12 |
| [TypeScript](detail-profiles/typescript.md) | 160 | 205 | 2026-10-12 |
| [Unison](detail-profiles/unison.md) | 76 | 289 | 2026-10-12 |
| [Zig](detail-profiles/zig.md) | 87 | 278 | 2026-10-12 |
| [Lean](detail-profiles/lean.md) | 106 | 259 | 2026-10-12 |
| [Wuffs](detail-profiles/wuffs.md) | 51 | 314 | 2026-10-12 |
| [Clojure](detail-profiles/clojure.md) | 301 | 64 | 2026-10-12 |
| [Lua](detail-profiles/lua.md) | 73 | 292 | 2026-10-12 |
| [F#](detail-profiles/fsharp.md) | 92 | 273 | 2026-10-12 |
| [Ballerina](detail-profiles/ballerina.md) | 88 | 277 | 2026-10-12 |
| [E](detail-profiles/e.md) | 45 | 320 | 2026-10-12 |
| [Mercury](detail-profiles/mercury.md) | 66 | 299 | 2026-10-12 |
| [Hylo](detail-profiles/hylo.md) | 53 | 312 | 2026-10-12 |
| [Effekt](detail-profiles/effekt.md) | 99 | 266 | 2026-10-12 |
| [Mojo](detail-profiles/mojo.md) | 65 | 300 | 2026-12-14 |
| [Nix](detail-profiles/nix.md) | 75 | 290 | 2026-10-12 |
| [Dhall](detail-profiles/dhall.md) | 65 | 300 | 2026-10-12 |
| [Sun](detail-profiles/sun.md) | 159 | 206 | 2026-12-14 |
| [Vx](detail-profiles/vx.md) | 110 | 255 | 2026-12-14 |
| [Kaikai](detail-profiles/kaikai.md) | 168 | 197 | 2026-12-14 |
| [Blood](detail-profiles/blood.md) | 48 | 317 | 2026-12-14 |
| [MoonBit](detail-profiles/moonbit.md) | 143 | 222 | 2026-12-14 |
| [Poly](detail-profiles/poly.md) | 83 | 282 | 2026-12-14 |
| [Dada](detail-profiles/dada.md) | 53 | 312 | 2026-12-14 |
| [Austral](detail-profiles/austral.md) | 111 | 254 | 2026-12-14 |
