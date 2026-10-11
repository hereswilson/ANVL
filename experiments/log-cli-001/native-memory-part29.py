"""Part29 private-storage wrapper; retains frozen source/observation authority."""
import argparse
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
PLAN = HERE / "native-memory-part29-plan.json"

spec = importlib.util.spec_from_file_location("part28_helpers", HERE / "native-aggregate-part28.py")
aggregate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(aggregate)
equal, keys, read_json, file_hash = aggregate.equal, aggregate.keys, aggregate.read_json, aggregate.file_hash


def checked_storage(directory, *, receipt_name="execution.json"):
    directory = directory.resolve(strict=True)
    plan = read_json(PLAN)
    equal(ROOT / plan["fixture_plan"] == aggregate.PLAN, True, "exact old fixture-plan path")
    equal(file_hash(aggregate.PLAN), plan["fixture_plan_sha256"], "unchanged frozen six-fixture plan")
    equal(plan["storage_version"], "anvl-private-native-storage/1", "private storage version")
    additional = plan["additional_fixtures"]
    if not isinstance(additional, list) or len(additional) != 1:
        raise ValueError("one frozen private swap fixture required")
    keys(additional[0], ["name", "bits", "max", "source", "rows", "invalid", "faults"])
    equal(additional[0]["name"], "swap", "private additional fixture")
    equal(additional[0]["bits"], 8, "swap result width")
    equal(additional[0]["max"], 255, "swap result maximum")
    equal(additional[0]["faults"], ["snapshot-fault"], "private additional fault")
    directory, fixture, _ = aggregate.checked_fixture(directory, additional_fixtures=additional, receipt_name=receipt_name)
    sidecar_path = directory / "storage.json"
    if not sidecar_path.is_file() or sidecar_path.resolve(strict=True) != sidecar_path:
        raise ValueError("storage sidecar must be at its exact fixture path")
    storage = read_json(sidecar_path)
    keys(storage, ["schema", "version", "fixture_sha256", "fixtures"])
    equal(storage["schema"], "anvl-native-storage-experiment/1", "storage sidecar schema")
    equal(storage["version"], plan["storage_version"], "storage sidecar version")
    equal(storage["fixture_sha256"], file_hash(directory / "fixture.json"), "storage fixture bytes")
    entries = storage["fixtures"]
    if not isinstance(entries, list) or len(entries) != 7:
        raise ValueError("seven exact storage entries required")
    equal([entry["name"] for entry in entries], [entry["name"] for entry in fixture["fixtures"]], "ordered storage/source bindings")
    for entry in entries:
        keys(entry, ["name", "scratch_bytes"])
        if type(entry["scratch_bytes"]) is not int or not 0 <= entry["scratch_bytes"] <= 4_194_304:
            raise ValueError("canonical explicit scratch bytes must remain within4MiB")
    artifacts = [(item, artifact) for item in fixture["fixtures"] for artifact in item["artifacts"]]
    if len(artifacts) != 18:
        raise ValueError("fourteen normal artifacts plus four private faults required")
    for item, artifact in artifacts:
        ir_path = directory / item["name"] / artifact["name"] / "input.ll"
        aggregate.bound_file(ir_path, artifact["ir_sha256"], 1_048_576)
        comments = [line.strip() for line in ir_path.read_text(encoding="utf-8").splitlines()]
        if comments.count("; storage " + plan["storage_version"]) != 1:
            raise ValueError("every bound artifact must declare exactly one private storage-version comment")
    private_storage = {"manifest": storage, "plan": str(PLAN), "plan_sha256": file_hash(PLAN),
                       "sidecar": str(sidecar_path), "sidecar_sha256": file_hash(sidecar_path),
                       "limits": "Producer-owned explicit result/parameter/payload/edge staging byte summary, not independently reconstructed allocation, backend-hidden spills, physical peak/stack safety, production runtime accounting or a stable profile. Existing source/PanicInfo authority and test-only containment limits remain."}
    return directory, additional, private_storage


def execute(directory):
    directory, additional, private_storage = checked_storage(directory)
    aggregate.execute(directory, additional_fixtures=additional, private_storage=private_storage)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixture_directory", type=pathlib.Path)
    execute(parser.parse_args().fixture_directory)
