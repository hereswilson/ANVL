# P03 host export clarifications

Before native host implementation or candidate execution, the initial implemented
export run failed on its first case: both interpreters returned `TraceEvents`.
The driver had mistakenly copied the scalar source probe's zero trace-event
budget. The frozen host contract already requires 129 oracle requests so that
the native 128/129 boundary has a complete independent expectation; it omitted
the corresponding primary event-collection budget.

Set the exporter event budget to **129**, matching its declared oracle request
bound. Preserve the failed and diagnostic runs. The native supervisor still
services at most **128** requests per invocation; the 129th is a resource
rejection, not a language panic or completed comparison. No sandbox, source
semantics, candidate limits or expected results are weakened.
