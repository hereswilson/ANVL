# Decision 0004: fix source-coordinate conventions

- Status: accepted
- Date: 2026-07-28
- Decision owner: repository owner
- Core source semantics: 0.3.1, unchanged
- Authority release: 0.4.1 development candidate
- Affected rules: SRC-001, SRC-002, SRC-003, SRC-007

Source spans cross compiler, editor, diagnostic, semantic-graph, and future
implementation boundaries. Leaving their indexing and malformed-input behavior
implicit would make otherwise-correct implementations disagree.

The authority therefore preserves raw source bytes and makes zero-based,
half-open byte spans canonical. Valid positions are UTF-8 scalar boundaries or
EOF. Machine line and Unicode-scalar column indexes are zero-based; renderers
display them one-based. LF, CRLF, and bare CR each form one logical line break,
with CRLF completing only after LF.

Malformed UTF-8 is rejected before normal source mapping. L1001 begins at the
longest valid prefix and covers one offending byte unless the remaining bytes
are a structurally valid scalar prefix truncated only by EOF, in which case it
covers the remaining suffix. The lexical registry binds this policy and the
existing L1001-L1004 source diagnostics for implementation use.
