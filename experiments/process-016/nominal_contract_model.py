"""Tiny decision model, NOT a decoder, type checker, provenance proof or runtime."""


def admit(actual_type, expected_type, payload, actual_context, expected_context, budget, work):
    # Payload shape/provenance validation is deliberately outside this witness probe.
    if actual_context != expected_context:
        return "context_mismatch"
    for _ in range(work):
        if budget == 0:
            return "limit"
        budget -= 1
    if actual_type != expected_type:
        return "type_mismatch"
    return "accepted"


def reachable(edges, start):
    seen = set()
    pending = list(edges[start])
    while pending:
        node = pending.pop()
        if node not in seen:
            seen.add(node)
            pending.extend(edges[node] - seen)
    return seen
