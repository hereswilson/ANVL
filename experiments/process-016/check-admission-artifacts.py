"""Release-producer admission/binding checks; retain all artifacts for inspection."""
import hashlib
import json
from pathlib import Path
import subprocess
import sys


def require(condition, reason):
    if not condition:
        raise RuntimeError(reason)


def main():
    producer, source, root = (Path(value).resolve() for value in sys.argv[1:])
    spec_bytes = (Path(__file__).resolve().parents[2] / "spec/spec-graph.json").read_bytes()
    graph_hash = "sha256:" + hashlib.sha256(spec_bytes).hexdigest()
    config_hash = json.loads(spec_bytes)["semantic_configuration_hash"]
    root.mkdir()  # create-only; never reuse or overwrite an evidence directory

    def invoke(command, output, budget):
        return subprocess.run(
            [str(producer), command, str(source), str(output),
             "--admission-budget", budget],
            capture_output=True, text=True, timeout=60,
        )

    def inspect(directory, expected_nodes):
        manifest = json.loads((directory / "manifest.json").read_bytes())
        require(manifest["specification_graph_hash"] == graph_hash
                and manifest["semantic_configuration_hash"] == config_hash,
                "artifact does not bind current authority")
        bindings = manifest["bindings"]
        require({path.name for path in directory.iterdir()} == set(bindings) | {"manifest.json"},
                "unexpected or missing artifact role")
        for role, binding in bindings.items():
            data = (directory / role).read_bytes()
            require(binding == {"sha256": "sha256:" + hashlib.sha256(data).hexdigest(),
                                "bytes": len(data)}, f"invalid binding: {role}")
        config = json.loads((directory / "compiler_configuration").read_bytes())
        require(config["admission_budget"] == {
            "nodes": expected_nodes, "instantiations": 10000, "depth": 128},
            "budget was not captured exactly")
        require((directory / "source").read_bytes() == source.read_bytes(), "source mismatch")
        require((directory / "producer").read_bytes() == producer.read_bytes(), "producer mismatch")
        return {path.name: hashlib.sha256(path.read_bytes()).hexdigest() for path in directory.iterdir()}

    for command in ("build", "component"):
        failed = root / f"{command}-exhausted"
        result = invoke(command, failed, "1,1,1")
        require(result.returncode != 0 and "Limit" in result.stderr
                and not result.stdout and not failed.exists(), "exhaustion published output")
        results = []
        for suffix, nodes in (("first", 100000), ("repeat", 100000), ("different-budget", 100001)):
            directory = root / f"{command}-{suffix}"
            result = invoke(command, directory, f"{nodes},10000,128")
            require(result.returncode == 0, result.stderr)
            results.append(inspect(directory, nodes))
        require(results[0] == results[1], "same-input artifact nondeterminism")
        require(results[0]["payload"] == results[2]["payload"], "budget changed guest code")
        require(results[0]["compiler_configuration"] != results[2]["compiler_configuration"],
                "changed budget missing from bound inputs")
        require(results[0]["manifest.json"] != results[2]["manifest.json"], "manifest lost budget binding")
        result = invoke(command, root / f"{command}-first", "100000,10000,128")
        require(result.returncode != 0, "existing artifact overwritten")
        require(inspect(root / f"{command}-first", 100000) == results[0], "overwrite changed artifact")
        if command == "component":
            result = subprocess.run([str(producer), "admit-component", str(root / "component-first")],
                                    capture_output=True, text=True, timeout=60)
            require(result.returncode == 0, result.stderr)
            admission = json.loads(result.stdout)
            require(admission["status"] == "nested-bytes-and-resources-valid"
                    and not admission["execution_authorized"], "incorrect nested admission claim")
        print(f"PASS {command}: exact bindings/budgets, deterministic repeat, budget-independent payload, exhaustion and create-only rejection", flush=True)


if __name__ == "__main__":
    main()
