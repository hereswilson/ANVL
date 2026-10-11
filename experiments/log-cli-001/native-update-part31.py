"""Closed part31 array-update controller; reuses the qualified private copy leaf."""
import argparse
import importlib.util
import pathlib

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
PLAN = HERE / "native-update-part31-plan.json"
RECEIPT = "execution-update-part31.json"
PRIMITIVE = ROOT / "target/native-toolchain-tests/part30-primitive-__m911k0"

spec = importlib.util.spec_from_file_location("part31_aggregate", HERE / "native-aggregate-part28.py")
aggregate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(aggregate)
equal, keys, read_json, file_hash = aggregate.equal, aggregate.keys, aggregate.read_json, aggregate.file_hash
spec = importlib.util.spec_from_file_location("part31_runtime", HERE / "native-memory-runtime-part30.py")
runtime = importlib.util.module_from_spec(spec)
spec.loader.exec_module(runtime)


def execute(directory, *, private_runtime=None, receipt_name=RECEIPT):
    equal(str(PLAN), str(aggregate.UPDATE_PLAN), "exact closed update plan")
    plan = read_json(PLAN)
    equal(plan["checkpoint"], "part31", "frozen update checkpoint")
    equal(plan["storage_version"], "anvl-private-native-storage/1", "private storage version")
    directory, fixture, _ = aggregate.checked_fixture(directory, fixture_plan=PLAN, receipt_name=receipt_name)
    sidecar_path = directory / "storage.json"
    if not sidecar_path.is_file() or sidecar_path.resolve(strict=True) != sidecar_path:
        raise ValueError("storage sidecar must have its exact fixture path")
    storage = read_json(sidecar_path)
    keys(storage, ["schema", "version", "fixture_sha256", "fixtures"])
    equal(storage["schema"], "anvl-native-storage-experiment/1", "storage sidecar schema")
    equal(storage["version"], plan["storage_version"], "storage sidecar version")
    equal(storage["fixture_sha256"], file_hash(directory / "fixture.json"), "exact fixture bytes")
    entries = storage["fixtures"]
    if not isinstance(entries, list) or len(entries) != 10:
        raise ValueError("ten positive update storage entries required")
    equal([entry["name"] for entry in entries], [entry["name"] for entry in plan["fixtures"]], "frozen positive storage order")
    for entry in entries:
        keys(entry, ["name", "scratch_bytes"])
        if type(entry["scratch_bytes"]) is not int or not 0 <= entry["scratch_bytes"] <= 4_194_304:
            raise ValueError("canonical explicit scratch bytes must remain within4MiB")
    artifacts = [(item, artifact) for item in fixture["fixtures"] for artifact in item["artifacts"]]
    if len(artifacts) != 23:
        raise ValueError("twenty normal update artifacts plus three faults required")
    for item, artifact in artifacts:
        ir_path = directory / item["name"] / artifact["name"] / "input.ll"
        aggregate.bound_file(ir_path, artifact["ir_sha256"], 1_048_576)
        comments = [line.strip() for line in ir_path.read_text(encoding="utf-8").splitlines()]
        if comments.count("; storage " + plan["storage_version"]) != 1:
            raise ValueError("every bound update artifact must declare exactly one storage-version comment")
    private_storage = {"manifest": storage, "plan": str(PLAN), "plan_sha256": file_hash(PLAN),
                       "sidecar": str(sidecar_path), "sidecar_sha256": file_hash(sidecar_path),
                       "controllers": {str(path): file_hash(path) for path in
                                       (pathlib.Path(__file__), HERE / "native-aggregate-part28.py", HERE / "native-memory-runtime-part30.py")},
                       "unsupported_source_plan_negatives": plan["unsupported_source_fixtures"],
                       "limits": "Only the ten positive frozen update sources execute. The exact Unit-element unsupported source/intended rows are retained as dated plan negatives, not new native coverage. Producer-owned explicit scratch summary is not independently reconstructed allocation, hidden spills, physical peak/stack safety or runtime accounting. Updates retain O(n) snapshot copies; no copy-elision or performance claim."}
    qualified = runtime.qualified_runtime(PRIMITIVE) if private_runtime is None else private_runtime
    aggregate.execute(directory, fixture_plan=PLAN, receipt_name=receipt_name, private_storage=private_storage,
                      private_runtime=qualified)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("fixture_directory", type=pathlib.Path)
    execute(parser.parse_args().fixture_directory)
