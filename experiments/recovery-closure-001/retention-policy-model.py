"""Finite policy comparison, not production code or a proof of all service states."""
from itertools import product
import json


def explore(kind, policy, cap=2, steps=6):
    # Oracle history is test data, not proposed implementation storage.
    states = {(frozenset(), frozenset(), False): ()}
    violations = {}
    visited = set(states)
    events = list(product("CR" if kind == "cancel" else "A", range(3)))
    for _ in range(steps):
        next_states = {}
        for (retained, history, poisoned), trace in states.items():
            for action, identity in events:
                kept, seen = set(retained), set(history)
                stop = poisoned
                path = trace + (f"{action}{identity}",)
                if kind == "cancel" and action == "R":
                    executes = not stop and identity not in kept
                    if executes and identity in seen:
                        violations.setdefault("lost_cancellation", path)
                    kept.discard(identity)
                    seen.discard(identity)
                elif kind == "apply" and identity in kept:
                    pass  # Typed already-used rejection.
                else:
                    accepted = not stop
                    if identity not in kept and len(kept) >= cap:
                        if policy == "fail_closed":
                            accepted = False
                            if kind == "cancel":
                                stop = True  # Lost overflow ID cannot later execute.
                        elif policy == "evict":
                            kept.remove(min(kept))
                    if kind == "apply" and accepted:
                        if identity in seen:
                            violations.setdefault("reused_grant", path)
                        seen.add(identity)
                    if kind == "cancel":
                        seen.add(identity)
                    if accepted and (policy != "drop_overflow" or len(kept) < cap):
                        kept.add(identity)
                if len(kept) > cap:
                    violations.setdefault("retained_state_exceeds_cap", path)
                state = frozenset(kept), frozenset(seen), stop
                if state not in visited:
                    visited.add(state)
                    next_states[state] = path
        states = next_states
    return {"kind": kind, "policy": policy, "states": len(visited), "violations": violations}


if __name__ == "__main__":
    rows = [explore(kind, policy) for kind in ("cancel", "apply")
            for policy in ("unbounded", "evict", "drop_overflow", "fail_closed")]
    for row in rows:
        violations = row["violations"]
        if row["policy"] == "fail_closed":
            assert not violations, row
        elif row["policy"] == "unbounded":
            assert "retained_state_exceeds_cap" in violations, row
        else:
            assert ("lost_cancellation" if row["kind"] == "cancel" else "reused_grant") in violations, row
    print(json.dumps({"capacity": 2, "identities": 3, "maximum_steps": 6,
                      "source_and_authority_creation": "No modeled transition creates a grant or source.",
                      "limitation": "Fail-closed cancellation exhaustion is permanent session quarantine; applies deny new commits when full. No restart authority, heap, JSON, framing or timing proof.",
                      "rows": rows}, indent=2))
