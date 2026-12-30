# An ANVL compiler in ANVL

The [opt-in CLI](../../README.md#build-with-the-compiler-written-in-anvl) uses the
ANVL front end through verified steps. The [self-build](#compare-the-compiler-stages)
also uses ANVL's LLVM emitter. Each file is a [module](../../README.md#split-a-program-across-files)
that imports what it needs. No Rust parser, normalizer or resolver is called by the ANVL programs.
For scanning, values, parsing and recovery, the Rust example provides
independent expected outputs. It also joins their files into one source for
`anvl build`, which takes a single file. The last six sections of programs, for
imports, names, types, whole programs, steps and code, are compared with Rust in their tests.

## Run a program

After building the CLI below, try `anvl run examples/quickstart.anvl --native --self-hosted`.
Expect `42`. Rust checks the program and arguments first, then verifies the steps before native
execution. An unsupported case can return to Rust before execution with a reason.
Disagreement or a damaged embedded frontend stops the run.

For repeated edits on x86-64 Windows or Linux, use
`anvl run examples/quickstart.anvl --native --self-hosted --native-opt none --session`.
Send `run` or `fresh` on its own line and close stdin to finish. Each request rereads
the program. `compiler_reused` refers to the fixed compiler and `self_hosted` identifies
runs of the program built from ANVL steps. A fresh request or an incomplete result clears session reuse.
The optional [two-stage CLI build](../../README.md#build-with-the-compiler-written-in-anvl)
embeds the frontend. It still checks the image and SDK on each use and starts
fresh isolated workers. The [scanner benchmark](../basics/bench/README.md#compiler-workload)
measures a workload through the Rust bootstrap CLI, separate from either build.

From the repository root, build the CLI and the comparison tool. The five
commands scan, decode values, parse, parse with places and recover.

```sh
cargo build --release --locked -p anvl-elaborate --features cli --bin anvl --example bootstrap
target/release/anvl run examples/bootstrap/lexer.anvl --module string_builder=library/string_builder.anvl --compare-lowered --input examples/quickstart.anvl
target/release/anvl run examples/bootstrap/values.anvl --module lexer=examples/bootstrap/lexer.anvl --module literals=examples/bootstrap/literals.anvl --module nfc=examples/bootstrap/nfc.anvl --module string_builder=library/string_builder.anvl --compare-lowered --input examples/quickstart.anvl
target/release/anvl run examples/bootstrap/parser.anvl --module lexer=examples/bootstrap/lexer.anvl --module string_builder=library/string_builder.anvl --compare-ssa --input examples/quickstart.anvl
target/release/anvl run examples/bootstrap/places.anvl --module parser=examples/bootstrap/parser.anvl --module lexer=examples/bootstrap/lexer.anvl --module string_builder=library/string_builder.anvl --compare-ssa --input examples/quickstart.anvl
target/release/anvl run examples/bootstrap/recover.anvl --module parser=examples/bootstrap/parser.anvl --module lexer=examples/bootstrap/lexer.anvl --module string_builder=library/string_builder.anvl --compare-ssa --input examples/quickstart.anvl
```

With a second argument, `bootstrap parse examples/quickstart.anvl` prints
the Rust result for that file. The native launcher adds a final newline
when printing an ANVL text result. The Rust helper writes the raw result.

## What to compare

- **Scan** returns token and trivia kinds and widths in original UTF-8 bytes.
  Starting at zero, add each width to recover the next byte boundary.
  For `let x`, [lexer.anvl](lexer.anvl) returns

  ```text
  token kw_let 3
  trivia horizontal_whitespace 1
  token identifier 1
  token eof 0
  ```

  Diagnostics such as `warning L1004 3 4` carry independent half-open byte
  ranges and leave the cursor unchanged. Diagnostic order can differ from
  Rust. A leading BOM rejects the input. Exceeding the scanner byte limit
  produces L1013, one error token covering the source, and EOF.
- **Values** joins [values.anvl](values.anvl), [literals.anvl](literals.anvl)
  and [nfc.anvl](nfc.anvl) with the scanner. Only valid, value-bearing
  tokens produce records. Read two decimal fields, the token's original
  byte offset and the payload byte count. A colon means that many raw
  bytes follow immediately. A semicolon references the source instead.
  Read from the offset for an ASCII identifier or one byte past the opening
  quote for plain text. For example, `let x = 42` gives `4 1;8 7:10 42 -`.
  Text and character payloads preserve embedded newlines and NUL. Only
  identifiers undergo NFC normalization. Integer payloads contain radix,
  digits and suffix separated by spaces. Floats contain spelling and suffix.
  A dash denotes an absent suffix. Use scan mode for lexical diagnostics.
- **Parse** runs [parser.anvl](parser.anvl). It fills a table of tokens and then a
  table of nodes, and allocates nothing for either. The parts of a node come
  before it, so the table is the tree in postorder. Each line of the output names
  one node, ending with `source_file`. On the first error it is `error N`, where
  the token that does not fit ends. Rust still recovers from errors in general
  and supports incremental edits.
- **Places** runs [places.anvl](places.anvl) on the same parser. The two numbers
  before each name are the bytes that the node covers. A blank or a comment
  belongs to the node that follows it, and is found between the tokens. For
  `module a;` the lines are `6 8 identifier`, `6 8 path`, `0 9 module_decl` and
  `0 9 source_file`.
- **Recover** is opt-in. Run [recover.anvl](recover.anvl), which imports the
  parser.
  Clean input gives the same nodes as Parse. For one missing pattern between
  `let` or `var` and `=`, the parser inserts a pattern node and continues.
  The edit pilot's first line is `P1101 47 47 expected underscore found assign 47 48`:
  insert at UTF-8 byte 47, before the token spanning [47,48). The complete
  postorder follows, including the caller. A second supported insertion is
  a missing final `const` semicolon, only at EOF after a complete initializer.
  For example, `P1101 69 69 expected semicolon found eof 69 69` places both
  spans after trailing UTF-8 trivia. Neither a following declaration nor
  a different semicolon context qualifies. Only one insertion is allowed;
  another fault discards the tree. Recovery never admits a program for execution.

The host validates UTF-8. The programs accept up to 65,536 input bytes. The tree
holds up to 131,072 nodes, about one for each byte of ordinary code. Where denser
input fills it, the result is `refused START END large`. A tree can be 256 nodes
deep, as in the Rust compiler. Code that nests deeper gets the same `CLI0001`, at the
innermost bracket. The parser reads its own 42 KB at the default limits of `anvl run`.

The grammar has a node for every level of operators, even around a single operand.
Parse shows them all. The programs below leave out those without an operator, so
their trees are about four times smaller.

The [self-parsing test](../../crates/anvl-elaborate/tests/bootstrap_lexer.rs)
compiles the parser from its separate files, then parses each one, the string
builder included. In two interpreters, every node must have the name and cover
the bytes that Rust says. This checks the parser alone.

With `--native`, the same programs run as compiled code. Scanning, parsing and looking
up names takes about 14 ms for these 42 KB on the development laptop, and over a
second in the interpreter. Printing the 76 KB of results brings that to about 25 ms. It
took 2.5 seconds while a compiled program asked its parent for each piece of memory,
as programs made with `anvl build` still do. Use `--compare-ssa` here.
[LLVM can now borrow some arrays](../../crates/anvl-elaborate/tests/llvm_host.rs#L159).
The lowered interpreter [shares immutable data](../../crates/anvl-native/src/shared/interpret.rs#L1762)
and can copy on update.

## Resolve imports across files

Two programs connect a program's files. [declare.anvl](declare.anvl) lists what
one file declares and imports. That list depends on no other file, so editing
a file means redoing only its own list. [resolve.anvl](resolve.anvl) takes
every list and finds the declaration behind each imported name.

```sh
run="target/release/anvl run"
shared="--module lexer=examples/bootstrap/lexer.anvl --module string_builder=library/string_builder.anvl"
declare="$run examples/bootstrap/declare.anvl $shared --module parser=examples/bootstrap/parser.anvl --module nfc=examples/bootstrap/nfc.anvl --input"
resolve="$run examples/bootstrap/resolve.anvl $shared --module lines=examples/bootstrap/lines.anvl --module map=library/map.anvl --input"
{
  echo "file app main"; $declare examples/basics/modules/01_shapes.anvl
  echo "file app shapes"; $declare examples/basics/modules/shapes.anvl
} > target/facts.txt
$resolve target/facts.txt
```

`file app main` names the package and the module path. For the import
`Area as Size`, the first program prints `use shapes Area Size priv 46 59`. The
numbers are the byte range a diagnostic about it covers, which starts where the
previous token ended. The second prints `name app main Size priv app shapes Area`:
in module `main`, `Size` is private and means `Area` from `shapes`. The comments
at the top of each program describe every line.

Diagnostics come first and use the compiler's codes. Importing the private
`secret` in [05_private_rejected.anvl](../basics/modules/05_private_rejected.anvl)
gives `N2005 app main 33 40`. The programs follow
[NAM-001 to NAM-004 and NAM-006 to NAM-008](../../anvl_unified_development_guide_v0_4.md),
with these limits:

- Names that only look alike get no warning (N2006). That needs the Unicode
  confusables table.
- The caller checks package names and module paths, and sets any limit on the
  size of the graph. A package name cannot contain spaces here.

Results must equal hand-worked answers, five frozen resolver cases such as
[imports.json](../../conformance/cases/resolver/imports.json), and the Rust
resolver on generated graphs with conflicts, private names, cycles and chains
of re-exports. The programs also resolve all thirteen files of the bootstrap itself,
at the default limits of `anvl run`.

## Find what each name stands for

[names.anvl](names.anvl) takes one file and finds the declaration of every name in its
types, functions and constants. It needs no other file, because a file declares or
imports every name that it uses, except the built-in ones.

```sh
modules="--module parser=examples/bootstrap/parser.anvl --module lexer=examples/bootstrap/lexer.anvl --module nfc=examples/bootstrap/nfc.anvl --module string_builder=library/string_builder.anvl"
target/release/anvl run examples/bootstrap/names.anvl $modules --input examples/basics/modules/01_shapes.anvl
```

That file imports `Area as Size` and has `fn main() -> Size`. For this `Size` the
program prints `name 115 119 55 59`: the name at bytes 115 to 119 stands for the
declaration at 55 to 59, which is the import. The comments at the top list the other
lines. An unknown name gives `N2001` and a taken one `N2002`, as in
[NAM-005](../../anvl_unified_development_guide_v0_4.md).

The program goes through the table of nodes once. The parts of a node come before it, so
a variable is looked up before the end of its `let` makes the new name visible, and a
block has seen all of its names when they go out of scope. All names with one spelling
share an entry, so finding one takes a single step.

Some questions need types or the other files, and are left to the next step:

- Which field, case or built-in function a name belongs to. The program marks
  `Option::Some` as a member of `Option` without checking that it exists.
- Whether an import is a type or a value. A variable with the name of an imported type is
  reported as taken, although the compiler allows it.
- Whether a name may be used where it stands. A conversion must be called, and only the
  declared name of a type can build a record or a case, not an alias.

The [tests](../../crates/anvl-elaborate/tests/support/bootstrap_names.rs) compare the
result with hand-worked answers, and with what the Rust checker recorded for every
variable, constant and function in the bootstrap's own files. The checker keeps no such
record for types and the values of constants. There, a test renames one name after the
other and requires both to report it. `bootstrap names FILE` prints the checker's record
for a file. Add `PATH=FILE` for each module that it imports.

## Give each expression its type

[types.anvl](types.anvl) takes one file, finds its names as above and gives every
expression a type. It checks that these types fit the ones that the file writes down, for
variables, parameters, results, fields and cases.

```sh
for part in names tables written check members patterns contents coverage growth circles lines files ownership owners effects numbers fractions decimal constants; do
  modules="$modules --module $part=examples/bootstrap/$part.anvl"
done
modules="$modules --module map=library/map.anvl"
target/release/anvl run examples/bootstrap/types.anvl $modules --input examples/basics/self_host_checks/01_field.anvl
```

`$modules` starts with those of the section above. That file reads `token.span.end`, and the
program prints `197 207 Token` and `197 216 u32`: the bytes of each expression and its type.
[01_field_reject.anvl](../basics/self_host_checks/01_field_reject.anvl) asks for a field
that only the outer record has, and gets `T3001 212 217 Span`, with the code that the Rust
compiler gives it. What is wrong has no type, and nothing that depends on it is reported
again.

Each type is in a table once, so two types are equal when their places are. An expression is
checked with the type that is asked for, if there is one. Where that has `_`, nothing is
asked for, and the value decides. A plain number takes the type, and a generic call learns
its type parameters from it and from the arguments. The program also finds:

- a `match` that misses a value, or an arm that nothing reaches ([coverage.anvl](coverage.anvl));
- a value that is copied or compared although something in it cannot be, and a type that
  would contain itself ([contents.anvl](contents.anvl));
- a generic function or type that needs ever larger copies of itself
  ([growth.anvl](growth.anvl) lists what each one passes on, and
  [circles.anvl](circles.anvl) finds a circle that grows);
- a type of more than 65,536 parts or 128 levels, which a few lines of `let b = (a, a);` make.

Then [ownership.anvl](ownership.anvl) follows each function that has no mistake so far, in
the order in which it runs. A text, a box or anything that holds one belongs to one variable
at a time. `take` leaves the variable empty until it gets a new value. Where two ways meet,
it is empty if it is empty on either, and a loop is followed until nothing changes at its
start. In [03_take_reject.anvl](../basics/self_host_checks/03_take_reject.anvl) the variable
is read after `take`, which gives `O4001`. The other codes are for a missing `take` (O4002),
for changing what is only lent or being read (O4003, O4004), for giving away something lent
(O4005) or a single part (O4006), and for changing what is no variable (O4007).
[owners.anvl](owners.anvl) keeps the variables that are empty as bits, and names each place,
such as `line.from` or `cells[1]`, so that two of them can be compared.

At the end, [effects.anvl](effects.anvl) compares what each function does with its `!{...}`.
A function without that clause does what it does, including what it calls, and has that in
its type. The error `E5001` is at the first place that needs more, as in
[08_transitive_reject.anvl](../basics/self_host_checks/08_transitive_reject.anvl), where a
sum two calls away can overflow. An operation that certainly works needs no `panic`:
`200 + 50` fits a `u8`, and `cells[LAST]` is inside its array. A contract may only compute a
value, and that must never fail (E5002).

What is certain is computed exactly, as a running program would.
[numbers.anvl](numbers.anvl) does that for integers up to 128 bits and
[fractions.anvl](fractions.anvl) for fractions. [decimal.anvl](decimal.anvl) finds the `f64`
nearest to a written number, however many digits it has. [constants.anvl](constants.anvl)
computes every constant with them. It finds a part that a constant cannot have, such as a
call or a `text` (K6101), every constant that needs itself (K6102), and the first operation
that fails (K6103). `A == [1, 2] || 1 / 0 == 1` has no mistake if `A` is `[1, 2]`, because `||`
then skips the rest. All constants together may hold 262,144 values and take 1,000,000 steps
(K6104).

The files that it imports, and those that they import, come after the file in the same text,
in any order. Each starts with its `module` line, and so does the file itself if one of them
uses it. Of such a file only the declarations count, and of a function only its first line.

```sh
cat examples/basics/modules/01_shapes.anvl examples/basics/modules/shapes.anvl > target/joined.anvl
target/release/anvl run examples/bootstrap/types.anvl $modules --input target/joined.anvl
```

One input has room for 64 KB, and the parser alone has 46 KB. So
[interface.anvl](interface.anvl) gives each declaration of a file on its own, without what a
function does, and with the names that it uses. A file only gets what it needs of the others:
the declarations that it imports, those that these use, and so on. Most files of the compiler
get 1.3 KB of the parser. With all that it needs, none has more than 51 KB.

An import that leads nowhere is left to the next section. So is a circle of ever larger
copies that goes through the functions of several files, because an interface does not say
what a function calls.

The [tests](../../crates/anvl-elaborate/tests/support/bootstrap_types.rs) compare four
programs, more than 160 mistakes and the values of 36 constants with hand-worked answers.
Then compiled code checks every example without imports. On December 26, 2026 there were 489
right ones, and all of their 15,556 expressions have the type that the Rust checker
recorded. Of several mistakes, Rust shows a user the first one in the file. That one has to
be the same here, with its place, unless it belongs to a later step. The same goes for the
examples with several files, and for the 36 files of this compiler and its library: their
32,327 expressions, the checker itself included, have the types that Rust gives them.
Another test puts something else in the place of every expression and every list of effects,
and takes away or adds a `take` everywhere. Both must again say the same.
`bootstrap types FILE` prints Rust's types for a file.

They still differ in one way. Rust does not know the names in `let (a, b) = pair;`, while
this program says that only `match` can take a value apart. On December 27, 2026, 10,000 random
programs, most of them wrong in several places, and 4,000 that are nearly right got the same
answer from both.

## Check a whole program

[program.anvl](program.anvl) puts the parts above together. It takes every file of a
program, each behind a line with its name, and answers `checked` or what is wrong. Of
several mistakes, the first line is the one that `anvl check` shows, with the same code,
file and place.

All files have to fit into one input of 64 KB for that. A larger program goes file by file:

1. [outline.anvl](outline.anvl) lists the names that one file imports, and its declarations
   with the names that they use.
2. program.anvl checks one file, with the declarations of others that it needs.
3. [join.anvl](join.anvl) makes one answer of all results.

An answer depends on nothing but its input. So it stays right until the file or something that
it needs changes. A change inside a function concerns only its own file. A change to the first
line of a function, to a type or to a constant concerns every file that needs it.

```sh
target/release/examples/bootstrap check examples/bootstrap/program.anvl
```

This runs the three steps as compiled code. The example checks a part of this compiler with
itself, 30 files in about 3 seconds on the development laptop. Most of that is the time to
start a process for each step. A file that is not given as `PATH=FILE` is looked for beside the
main file and in the library.

The Rust compiler stops after a step that finds a mistake. It looks at imports first, then at
the names in written types, at what aliases stand for, at types that have no end, and at
everything else at last. Each file says where it stopped, and join.anvl keeps the mistakes of
the earliest step, by file and place. Some things take all files: generic functions that pass
ever larger types around in a circle, the limit for all constants, and a missing `main`. If
several files go over that limit only together, the answer has no place. An array of texts and
the few other things that only the later steps of the Rust compiler cannot build yet are
right here.

The [tests](../../crates/anvl-elaborate/tests/support/bootstrap_program.rs) have 40 programs
with a mistake that takes several files, worked out by hand. Every example with modules is
checked too, and more than 300 versions of a program of four files with one change each: a
value, a type, a list of effects, a `take`, a `pub`. All of them get the same first mistake at
once, file by file and from Rust. Then fourteen edits must have exactly those files checked
again that they concern, with the answer that Rust gives. At last the compiler checks itself.

## Lower a program into steps

[steps.anvl](steps.anvl) turns a program that has been checked into steps that a processor
could take, one after the other. This is the form from which the Rust compiler makes code,
[Core SSA](../../crates/anvl-ssa/src/lib.rs). The function

```anvl
fn part(n: u32) -> u32 !{panic} { 100 / n }
```

becomes

```text
fn main::part
takes read copy u32
gives u32
does panic
block 0
in 1 copy u32
let 2 copy number 100 : u32
let 3 copy try_binary divide 2 1 : u32
try 3 9 ok / 4 bad
block 9
in 11 copy u32
return 11
failures 0
block 4
in 7 copy reason
raise 7
```

Each value has a number, is made once and never changes. A block ends by going on to another
one, and hands over what differs from way to way. A division can fail, so it ends its block.
Then block 9 gets the result, or block 4 the reason why there is none. The blocks behind
`failures` only clean up after a failure. Here they have 0 steps, because there is nothing to
drop.

```sh
target/release/examples/bootstrap steps examples/basics/programs/01_gcd_lcm.anvl
```

This checks a program, lowers it in ANVL and shows the steps. Behind them, a line such as
`type main::Pair record text u8` says what each struct or enum holds.

| File | What it lowers |
|---|---|
| [flow.anvl](flow.anvl) | Keeps the steps and what each variable has now, and joins ways |
| [lower.anvl](lower.anvl) | Functions, statements and loops |
| [compute.anvl](compute.anvl) | Operators, names, `if` and blocks |
| [wholes.anvl](wholes.anvl) | Records, cases, arrays, and changes of a part |
| [arms.anvl](arms.anvl) | `match` |
| [calls.anvl](calls.anvl) | Calls, conversions, `?` and the functions that are built in |
| [unready.anvl](unready.anvl) | Refuses what the later steps cannot build yet |
| [copies.anvl](copies.anvl) | Reads what other files ask for |
| [shapes.anvl](shapes.anvl) | Says what types hold |
| [digits.anvl](digits.anvl) | Writes numbers, and says when a run has written enough |

A text, a box or anything that holds one has an owner. On every way it is given away, handed
on or dropped, once. If only one of two ways used it up, the other one drops it before they
meet. If a loop uses up a value that it needs again, the function is lowered once more, and
the value is dropped before the loop. A failure drops everything that is there, and the caller
gets back what it lent.

A generic function is lowered once for each list of types that it is called with, with the
file that declares it. Another file asks for it with a line such as
`want map::map_put<text,~main::Order>`. The function never looks into a value of these
types. So it does not matter that its file cannot see them. The `~` says that one is owned.

What the Rust compiler cannot build yet is refused here too, with the same place: an array of
texts, a text in a pattern, or `inout` for a field.

The tables have room for programs that a person writes: 256 parameters, 64 type parameters,
2,048 variables that own something and a table of 12,000 numbers. A text can be as long as an
input, and a file can have as many functions, types and imports as fit into one. If something
does not fit, the compiler stops and says what.

The [tests](../../crates/anvl-elaborate/tests/bootstrap_steps.rs) have the results of 60
programs and the exact steps of seven functions, worked out by hand, and the results of six
programs that use as much as there is room for. The verifier of the Rust
compiler accepts every step, and it compares them with the types that the program declares.
Every example gets the same result as from Rust in the interpreter for steps. Programs of
several files give the same steps at once and one by one. If a line that hands on or drops a
value is missing or there twice, the verifier refuses the steps. At last the compiler lowers
itself. Compiled by the Rust compiler from these steps, it gives the same ones again. While
this was written, about 10,000 small programs from earlier tests and 1,000 random ones with
three files went through both compilers. That found two kinds of right programs that the Rust
compiler could not build, item 55 of [these findings](../basics/app_feedback/README.md).

## Turn the steps into code

[llvm.anvl](llvm.anvl) turns the steps into code for [LLVM](https://llvm.org/docs/LangRef.html).
That is a language for processors of all kinds. The function from above becomes

```llvm
define internal fastcc i32 @"main::part"(i32 %v1) #0 {
b0:
  %t1 = icmp eq i32 %v1, 0
  br i1 %t1, label %fail, label %b9
b9:
  %v3 = udiv i32 100, %v1
  ret i32 %v3
fail:
  %why = phi i64 [ 10, %b0 ]
  call void @fail(ptr @"at main::part", i64 %why)
  unreachable
}
```

`%v1` is the value 1 of the steps, and `b9` is their block 9. The program only divides if `n`
is not 0. If it is, it ends and says where and why: 10 is the step 1 of this function times 8,
and the reason 2, which stands for a division by zero.

```sh
target/release/examples/bootstrap code examples/basics/programs/01_gcd_lcm.anvl
target/release/examples/bootstrap run examples/basics/programs/12_json_value.anvl
target/release/examples/bootstrap itself
```

`code` shows the code of a whole program, and `run` runs it. For that,
[bootstrap_native.rs](../../crates/anvl-elaborate/examples/support/bootstrap_native.rs) calls
the same pinned Clang and linker as the Rust compiler. The program gets the same runtime and
runs in the same sandbox with the same limits. For `run`, Rust verifies the steps
first. This does not verify the LLVM text emitted from those steps.

### Compare the compiler stages

Run `target/release/examples/bootstrap itself` with the pinned native SDK.

1. Rust builds Stage 1 from the ANVL compiler sources and supplies the declarations.
2. Stage 1 checks those sources, lowers them and emits LLVM. The Rust driver
   requires exactly `checked` followed by one LF and verifies the steps against
   the declarations before emission. Pinned Clang and the linker build Stage 2.
3. Stage 2 repeats that work on the same files with fresh workers and the same
   Rust checks. The driver compares the steps and LLVM byte for byte before
   linking the newly emitted LLVM into Stage 3. It then compares the two
   executables without running Stage 3.

Require all three comparisons and a successful exit. Empty outputs fail.
The report gives lengths and SHA-256 digests and identifies the first differing
byte on mismatch. The [tests](../../crates/anvl-elaborate/tests/bootstrap_steps.rs)
include a trailing diagnostic, truncated LLVM and a change after a zero byte.
The prototype maps the C runtime's debug paths to the same names when run
from the workspace or crate directory. It keeps the line tables and compares
every byte of both executables.
This checks reproducibility on one target. Earlier Windows and Linux samples
with different Clang versions matched in LLVM text apart from the system header.
Both stages trust the Rust driver and verifier, runtime, sandbox and pinned tools. Independent
diverse compilation is [still required](../../PLAN.md#what-still-depends-on-rust).

### Compiler files and costs

| File | What it does |
|---|---|
| [layouts.anvl](layouts.anvl) | Says how much room each type takes, and where its parts are |
| [read_steps.anvl](read_steps.anvl) | Reads the steps back into tables, from a short form |
| [follow.anvl](follow.anvl) | Finds the blocks that a program can get to, and values that are only another name |
| [storage.anvl](storage.anvl) | Decides where each value is in memory, and which ones share their room |
| [llvm.anvl](llvm.anvl) | Functions, blocks and the ways between them |
| [numeric.anvl](numeric.anvl) | Checked operators, comparisons and conversions |
| [compose.anvl](compose.anvl) | Builds values and takes them apart, calls, texts and boxes |
| [fixed.anvl](fixed.anvl) | Values that are known before the program runs |
| [equals.anvl](equals.anvl) | Functions that compare two values |
| [operands.anvl](operands.anvl), [page.anvl](page.anvl) | Write names and values, in parts if there is much of it |
| [start.anvl](start.anvl) | What the runtime calls and has to know about types and functions |
| [helpers.ll](helpers.ll) | Functions that every program can call, which use the runtime |
| [compiler.anvl](compiler.anvl) | All parts of the compiler as one program |

A number is in a register. A struct, a text or an array is in memory, and a function gets its
address. No step changes a value: each one makes a new value. So a change of an array would
copy all of it. The new array takes the place of the old one if no later step reads the old
one. `let before = row; row[0] = 1;` makes a copy, and a change in a loop makes none. A caller
says where it wants a result in memory, and an `inout` value is changed where the caller has it.

A failure ends the program at once, and all that it has goes with it. If there is a result,
everything with an owner has been dropped once. The runtime counts that, and refuses the result
if anything is left.

A function can have 16 MiB of values in memory, as in the Rust compiler. The main function takes
numbers or one text.

One run of a program reads 64 KB, and this part needs all steps of a function at once. So the
driver gives them to it in a [short form](../../crates/anvl-elaborate/examples/support/bootstrap_short.rs):
each kind of line is there once, and after that only its number and what is different. What only
cleans up after a failure is left out, and so are other names for the same value. A function can
have about 4,000 plain statements, 1,000 `if`s, or 512 `if`s next to two texts. That is about ten
times as much as with the steps as they are written, and the code is the same. The driver also
adds up how many steps the functions have, so there can be any number of functions. What all
types of a program hold has to fit into one input.

In one earlier measurement the compiler had 55 files with 18,700 lines, which
became 961 functions with 97,500 lines of code. Clang took half a second, or
five with optimization. A round started 217 processes, eight at a time. On the
development laptop it took 9 seconds on Windows and 0.9 on Linux (see item 56
of [these findings](../basics/app_feedback/README.md)). Excluding startup,
the Windows measurements covered 12 inputs per row.

| Work | Native code from Rust | Code from ANVL | Optimized |
|---|---:|---:|---:|
| Imports and interfaces | 411 ms | 113 ms | 90 ms |
| Checking | 1,124 ms | 356 ms | 293 ms |
| Steps | 1,057 ms | 305 ms | 276 ms |
| Code | 1,120 ms | 164 ms | 132 ms |

These samples predate the borrowing changes in item 36. They do not establish
the cost or coverage of the Rust compiler's current LLVM backend.

The same [tests](../../crates/anvl-elaborate/tests/support/bootstrap_llvm.rs) run this code, as
it is and optimized. The results have to be those from the interpreter, with the same place of
a failure and the same requests for memory. They cover

- each operator, shift and conversion at the limits of all whole numbers, with answers from the
  checked numbers of Rust, which follow the same written rules
- the exact code of seven functions, worked out by hand
- values that begin as the same and then change, and values that are built from their own parts
- all programs from above whose results were worked out by hand, and every example that has a
  step of a new kind
- a program with one drop less or one more, which the runtime has to notice
- code that is too long for one run, and what is too large or cannot be given to a program
- the compiler, which makes itself again: the same steps, the same code and the same executable

A wrong place in memory gives a wrong answer without an error. While this was written, about
17,000 random programs went through it and gave the same as in the interpreter: 5,800 from earlier
tests, 3,100 about arrays and 8,200 about parts of values. Only the last kind had found such a
mistake before, in values that are built from their own parts.
[random_parts.py](../../tools/random_parts.py) makes these programs, and
[break_checks.py](../../tools/break_checks.py) puts 21 mistakes into the files above, one at a
time, which the tests have to notice.

## Verify correctness and measure performance

```sh
cargo test --release --locked -p anvl-elaborate --features cli --test bootstrap_lexer -- --include-ignored
cargo test --release --locked -p anvl-elaborate --features cli --test bootstrap_steps
cargo test --release --locked -p anvl-elaborate --features cli --bin anvl --test cli_self_hosted
cargo test --locked -p anvl-syntax --example lexer_xid --example lexer_nfc
```

After building the CLI and Rust comparison executable above, run the parser
edit pilot from the repository root (add `.exe` on Windows).

```sh
python3 -I -B examples/bootstrap/parse_edit.py --anvl target/release/anvl --rust target/release/examples/bootstrap
```

The pilot checks exact hand-derived postorder nodes against the ANVL parser and
fresh Rust results on a disposable same-path edit. Expected unchanged-caller
answers are `41`, `42` after the edit and `43` after repair. Malformed input
must produce `error 48` and a P1101 execution rejection. The `io` effect parses
but execution must reject it with CLI0001. Alongside these five cases, the
pilot checks recovery for `let`, CRLF, a multibyte comment and `var`, rejection
at EOF and after a malformed suffix, then a clean repair returning `43`.
It also omits and restores the final semicolon with and without a trailing
multibyte comment and CRLF. Both omissions fail strict parsing and execution;
both repairs return `43` through a caller declared before the constant.
Each comparison parses fresh. Rust remains the default front end and
recovery path throughout the [self-hosting work](../../PLAN.md#complete-self-hosting-first).

On Linux with the native SDK, compile once and time fresh processes. Substitute
`values` or `scan` for the other modes.

```sh
target/release/examples/bootstrap parse > target/parse.anvl
target/release/anvl build target/parse.anvl --std --native -o target/native-parser
python3 examples/bootstrap/bench.py parse examples/quickstart.anvl examples/calculator.anvl --rust target/release/examples/bootstrap --native target/native-parser
```

The benchmark checks every output against Rust and rotates launch order.
It reports median and 95th-percentile elapsed time. Three separate warmup
launches under GNU time measure peak RSS. Timings include
process startup, the native launcher, reading input and writing output.
These are end-to-end measurements, so they cannot isolate the cost of the work
in memory. Use `--baseline` with a previous executable for
the same mode and input. Keep the machine idle for performance comparisons.

## Parser cost pilot

```sh
cargo test --release --locked -p anvl-elaborate --features cli --test bootstrap_lexer parser_cost_growth -- --ignored --exact --nocapture
cargo test --release --locked -p anvl-elaborate --features cli --test bootstrap_lexer const_edit_cost_growth -- --ignored --exact --nocapture
```

The [test](../../crates/anvl-elaborate/tests/bootstrap_lexer.rs) parses each
complete function prefix once. Hand-derived nodes, fresh Rust and both ANVL
interpreters must agree. Compare the last run with the sum of all runs up to
that point, modeling a caller that unnecessarily reparses every prefix. The
reference interpreter needs these transitions, printing included:

| Input and work | 8 functions | 16 | 32 |
|---|---:|---:|---:|
| Plain, once | 80,502 | 160,718 | 321,150 |
| Plain, all prefixes | 363,260 | 1,368,248 | 5,303,408 |
| With `// π` per function, once | 83,822 | 167,358 | 334,430 |
| With comments, all prefixes | 378,200 | 1,424,688 | 5,522,528 |

Only the redundant prefix runs exceeded 3× on both doublings. This is a
fixture warning, not a proven bound, a production analyzer or a timing claim.
Before it built a tree and counted how deeply the code nests, the parser printed names
as it went and needed about 40% fewer transitions.

The declaration pilot scans and parses `const x001: u8 = 1_u8;` through
`x512`, omitting and restoring the last semicolon. A second family changes
only the first scalar of each name to `π`. Hand-derived token widths,
diagnostics and postorder must match Rust and both ANVL engines. With the
semicolon missing, the reference interpreter needs:

| Name and operation | 128 declarations | 256 | 512 |
|---|---:|---:|---:|
| ASCII scan | 737,944 | 1,476,248 | 2,952,856 |
| ASCII recovery | 1,158,249 | 2,316,265 | 4,632,361 |

For both edits, each doubling must stay within 3× for transitions, requests and
logical text bytes. All requests come from printing: scanning and parsing on their
own make none. These counts do not measure UTF-8 decoding work.

A separate Windows test replayed `const ` 128/256/512 times on one fresh
[`TextSnapshot`](../../crates/anvl-runtime/src/text.rs) per case. Reading
each six-scalar group forward decoded 1,535/3,071/6,143 scalars. Also
rereading the five keyword letters after each space decoded
51,582/201,470/796,158 when a backward index restarted decoding at zero.

Keyword checks made the actual scanner do the same. On the ASCII declarations
above it decoded 581,435/2,293,371/9,108,731 source scalars, about 4x per
doubling. Lookup now walks back from the last position when that is shorter,
decoding 16,887/33,783/67,575. For the assembled parser reading its own 64,368
scalars, this fell from 89,816,002 to 172,921. In two alternating Windows runs
the reference interpreter averaged 2.53 s before and 2.07 s after, SSA 8.04 s
and 7.26 s. These counts came from a temporary counter in a separate copy.
The [lookup test](../../crates/anvl-runtime/src/text.rs) keeps the bound for
this access pattern. Decoding within the Unicode table is almost unchanged.

## Unicode tables

The Unicode 17 lookup tables come from the pinned bootstrap dependencies.
Each identifier transition uses four six-bit ASCII digits for the first
scalar and its class. The smaller source costs more decoding work: on one
432-byte Unicode probe, two Windows runs of both interpreters took 95–147 ms
before and 182–211 ms after, with 794 allocation requests and 51,469 logical
text bytes in both versions. These are sample times, not a throughput bound.
Run `cargo run --locked -p anvl-syntax --example lexer_xid` for the identifier
data line and `cargo run --locked -p anvl-syntax --example lexer_nfc`
for the four normalization tables. See [LICENSE-UNICODE](LICENSE-UNICODE).
