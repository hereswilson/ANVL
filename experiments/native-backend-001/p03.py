"""P03 transport: reuse complete-observation comparison, keep SSA tags distinct."""
import copy

from bridge import canonical, sha256, request as scalar_request, verify_response as scalar_verify


def request(fixture, width, inputs):
    value = scalar_request(fixture, width, inputs)
    value["schema"] = "anvl-native-p03-request/1"
    return value


def verify_response(sent, received):
    """Reuse graph execution/ordinal mapping, not the scalar SSA admission.

    Only schema tags are adapted in private copies for the existing transport
    comparator. This neither verifies serialized SSA nor proves its source
    projection; a native consumer still needs separate closed SSA admission.
    """
    try:
        if (sent["schema"] != "anvl-native-p03-request/1"
                or received["schema"] != "anvl-native-p03-response/1"
                or received["ssa"]["schema"] != "anvl-native-calls-ssa/1"
                or set(received) != {"schema", "id", "source", "source_sha256", "inputs_sha256", "target_width",
                                     "ssa_sha256", "ssa", "program", "ordinal_maps", "observations"}
                or received["ssa_sha256"] != sha256(canonical(received["ssa"]))):
            raise ValueError("P03 schema or SSA digest mismatch")
        normalized_sent, normalized = copy.deepcopy(sent), copy.deepcopy(received)
        normalized_sent["schema"] = "anvl-native-bridge-request/1"
        normalized["schema"] = "anvl-native-bridge-response/1"
        normalized["ssa"]["schema"] = "anvl-native-scalar-ssa/1"
        normalized["ssa_sha256"] = sha256(canonical(normalized["ssa"]))
        scalar_verify(normalized_sent, normalized)
        return copy.deepcopy(received["ssa"])
    except (KeyError, TypeError) as error:
        raise ValueError("malformed P03 response") from error
