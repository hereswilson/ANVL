# Equivalent-source comparison — before execution

Compare the existing telemetry source against (1) whitespace-compacted source
with unchanged tokens, and (2) a version inlining the pure `in_range` predicate.
Keep input types, result priorities, constants and effect declarations unchanged.
No syntax or inference redesign. Preserve candidate rejection if any existing
profile cannot accept a variant; do not loosen a compiler budget to help it.

Use release CLI checks and reference/SSA full-observation comparison for a fixed
boundary set: u8 values 0, 1, 10, 11, 100, 101 and 255 for reading/low/high,
both booleans for valid/enabled, all 1372 combinations per source. Expected values
come from a small independent decision function, not another compiler run.
Also use the existing two-Wasm-engine path where its source fixture routing
allows an exact candidate; distinguish missing engine coverage from correctness.

Report source bytes and generated artifact bytes. For timing, collect one warmup
then five runs per candidate with process-startup scope explicit, only after other
heavy work stops. Do not label concurrent-gate times controlled benchmarks.
Keep real tokenizer counts unavailable unless an identified offline tokenizer
and vocabulary can be obtained from the configured local tools. Compact source
bytes alone establish neither lower token cost nor better human/agent usability.

The preferred production fixture remains unchanged unless results support a
specific benefit without loss of correctness, readability or service admission.
Even a favorable result is a tiny workload finding, not a language-wide ranking.
