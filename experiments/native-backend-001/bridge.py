"""Experiment transport and input-only projection; no native lowering here."""
import hashlib
import json
import copy
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
from semantics.independent.m1f_model import observe  # noqa: E402


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode()


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def request(fixture, width, inputs):
    return {"schema": "anvl-native-bridge-request/1", "id": fixture["id"],
            "source": fixture["source"], "source_sha256": sha256(fixture["source"].encode()),
            "target_width": width, "inputs": inputs, "inputs_sha256": sha256(canonical(inputs))}


def verify_response(sent, received):
    """Check transport identities and three complete observations; return SSA only.

    This is not an independent proof that graph/SSA match the source: that
    binding still trusts the pinned Rust producer. Native emission must also
    validate its supported SSA shape; a fresh digest alone is not sufficient.
    """
    def equal(actual, expected, label):
        # JSON booleans must not compare equal to integers as Python's do.
        if canonical(actual) != canonical(expected):
            raise ValueError(f"bridge mismatch: {label}")

    try:
        equal(received["schema"], "anvl-native-bridge-response/1", "schema")
        for key in ("id", "source", "source_sha256", "inputs_sha256", "target_width"):
            equal(received[key], sent[key], key)
        equal(received["source_sha256"], sha256(sent["source"].encode()), "source digest")
        equal(received["inputs_sha256"], sha256(canonical(sent["inputs"])), "input digest")
        equal(received["ssa_sha256"], sha256(canonical(received["ssa"])), "SSA digest")
        equal(received["ssa"]["schema"], "anvl-native-scalar-ssa/1", "SSA schema")
        equal(received["ssa"]["target_width"], sent["target_width"], "SSA target")
        program = received["program"]
        equal(program["target_width"], sent["target_width"], "graph target")
        equal(program["id"], sent["id"], "graph id")
        equal(program["entry"], received["ssa"]["entry"], "entry")
        equal(len(received["observations"]), len(sent["inputs"]), "row count")
        for ordinal, (arguments, row) in enumerate(zip(sent["inputs"], received["observations"])):
            equal(sorted(row), ["arguments", "ordinal", "source", "ssa"], "row fields")
            equal(row["ordinal"], ordinal, "row ordinal")
            equal(row["arguments"], arguments, "row arguments")
            independent_input = copy.deepcopy(program)
            parameters = next(definition["parameters"] for definition in program["definitions"]
                              if definition["id"] == program["entry"])
            equal(len(arguments), len(parameters), "parameter count")
            independent_input["arguments"] = [{"type": parameter["type"], "value": value}
                                              for parameter, value in zip(parameters, arguments)]
            independent = observe(independent_input)
            if independent["outcome"] and "panic" in independent["outcome"]:
                info = independent["outcome"]["panic"]
                info["node_ordinal"] = received["ordinal_maps"][info["definition"]][info["node_ordinal"]]
            equal(independent["status"], "complete", "independent completeness")
            equal(row["source"], independent, f"source/independent observation {ordinal}")
            equal(row["ssa"], independent, f"SSA/independent observation {ordinal}")
        return copy.deepcopy(received["ssa"])
    except (KeyError, TypeError, IndexError, StopIteration) as error:
        raise ValueError("malformed bridge response") from error
