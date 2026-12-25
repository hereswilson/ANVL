# The parser and resolver with `inout`

Trial copies of [the parser, scanner and resolver](../README.md) and the three
[collections](../../../library) they use. They need this branch, where a function
may take an `inout` value if it fills it again before it returns. Compare them
with the originals:

```sh
d=examples/bootstrap; run="target/release/anvl run"
$run $d/parser.anvl --module lexer=$d/lexer.anvl --module string_builder=library/string_builder.anvl --input examples/quickstart.anvl > target/before.txt
$run $d/inout/parser.anvl --module lexer=$d/inout/lexer.anvl --module string_builder=$d/inout/string_builder.anvl --input examples/quickstart.anvl > target/after.txt
cmp target/before.txt target/after.txt && diff $d/parser.anvl $d/inout/parser.anvl | less
```

The resolver takes the facts file from [its walkthrough](../README.md#resolve-imports-across-files):

```sh
m=$d/inout; $run $m/resolve.anvl --module lexer=$m/lexer.anvl --module string_builder=$m/string_builder.anvl --module map=$m/map.anvl --module vec=$m/vec.anvl --input target/facts.txt
```
