# Decision 0002: distinguish source-encoding diagnostics

- Status: accepted
- Date: 2026-07-28
- Decision owner: repository owner
- Core source semantics: 0.3.1, unchanged
- Authority release: 0.4.1 development candidate
- Affected rules: SRC-001, SRC-002

The guide already rejects a leading UTF-8 byte-order mark and accepts bare
carriage returns with a portability warning, but the diagnostic catalog did
not assign either condition a stable code. Reusing L1001 for the byte-order
mark would be inaccurate because `EF BB BF` is valid UTF-8. Omitting the bare
carriage-return warning would leave agent and editor behavior inconsistent.

The authority therefore assigns:

- L1003 `forbidden_bom`, an error emitted before tokenization over bytes 0..3
  when a source begins with `EF BB BF`; and
- L1004 `bare_carriage_return`, a portability warning over each bare CR byte.
  The CR is still accepted as one logical line break. CRLF does not warn.

L1001 remains reserved for malformed or truncated UTF-8 byte sequences. This
decision changes diagnostic conformance, not accepted Core-0 program behavior
or runtime semantics. The development-candidate release number remains 0.4.1;
the new specification-graph and rule-set hashes identify the clarification.
