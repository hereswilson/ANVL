# M1F-003 bounded source-to-outcome assurance

ANVL already composes raw source through validation, lexing, parsing, resolution,
type checking, and elaborated semantic materialization. Its strongest runtime
comparison starts later, from typed experiment programs. The existing verified
change kernel is the smallest real bridge between those worlds: it executes a
bounded `u8` arithmetic function after the complete front end accepts it.

M1F-003 tightens that existing seam so expression structure comes from the
accepted syntax tree, exposes it only to local tests, and runs the same prepared
graph through the source and checked-SSA interpreters. A frozen companion AST is
evaluated by the independent Python M1F model. Any disagreement fails; no result
is selected by voting.

The experiment intentionally stops at arithmetic literals, grouping, and the
five checked binary operators already supported by the verified-change slice.
General lowering is deferred because the elaborated `BuildGraph` does not yet
carry a complete executable contract for binders, control, calls, contracts,
resources, and access. Inventing those facts in a test adapter would reduce,
not increase, confidence.
