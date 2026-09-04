"""Real checked-SSA lowering contract; native execution has a separate check."""
import copy
import json
import pathlib
import subprocess
import sys

from bridge import canonical, request, verify_response
from lower import lower


def main():
    producer = pathlib.Path(sys.argv[1]).resolve(strict=True)
    fixtures = json.loads(pathlib.Path(__file__).with_name("fixtures-p01-p02.json").read_bytes())
    checked = 0
    rejected = 0
    for width in (32, 64):
        for fixture in fixtures["arithmetic"] + [fixtures["branch"]]:
            sent = request(fixture, width, fixture.get("arguments", [[0, 0], [255, 2]]))
            completed = subprocess.run([str(producer)], input=canonical(sent), capture_output=True, timeout=60, check=True)
            ssa = verify_response(sent, json.loads(completed.stdout))
            for route, marker in (("N01", "func.func @anvl_probe"), ("N02", "define i64 @anvl_probe"), ("N03", "u64 anvl_probe")):
                text = lower(ssa, route)
                assert marker in text and text == lower(ssa, route)
                checked += 1
            for fault in ("type", "mode", "missing_block", "duplicate_id", "subject", "unknown_operation", "wrong_operand", "extra_field"):
                bad = copy.deepcopy(ssa)
                fn = bad["functions"][0]
                instruction = next(i for b in fn["blocks"] for i in b["instructions"] if i["operation"]["kind"] == "checked_binary")
                if fault == "type": fn["parameters"][0] = "usize"
                elif fault == "mode": fn["parameter_modes"][0] = "inout"
                elif fault == "missing_block": fn["blocks"].pop()
                elif fault == "duplicate_id": instruction["results"][0]["id"] = fn["blocks"][0]["parameters"][0]["id"]
                elif fault == "subject": instruction["subject"]["definition"] = "f" * 64
                elif fault == "unknown_operation": instruction["operation"]["kind"] = "allocate"
                elif fault == "wrong_operand": instruction["operation"]["arguments"][0] = 999999
                else: instruction["operation"]["nsw"] = True
                for route in ("N01", "N02", "N03"):
                    try:
                        lower(bad, route)
                    except ValueError:
                        rejected += 1
                    else:
                        raise AssertionError(f"{route}: escaped {fault}")
    assert checked == 36 and rejected == 288
    print(json.dumps({"lowering_texts_checked": checked, "malformed_ssa_rejections": rejected, "native_execution_claim": False}))


if __name__ == "__main__":
    main()
