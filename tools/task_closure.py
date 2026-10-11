"""Local task closure checks; no approval or evidence-execution inference."""
import json
import pathlib
import re


def safe_path(root, path):
    relative = path.relative_to(root)
    current = root
    for part in relative.parts:
        current /= part
        if current.is_symlink() or getattr(current, "is_junction", lambda: False)():
            raise ValueError(f"linked output/input: {path}")
    return path


def local_matches(root, name):
    parts = name.rstrip("/").split("/")
    if (not parts or parts[0] in ("", "*", "**")
            or any(part in ("", ".", "..") for part in parts)
            or not re.fullmatch(r"[A-Za-z0-9_./*?-]+", name)):
        raise ValueError(f"unsafe required output: {name}")
    # Resolve the literal prefix before globbing so linked directories cannot
    # silently make an empty or external glob appear harmless.
    prefix = root
    for part in parts:
        if "*" in part or "?" in part:
            break
        prefix /= part
        safe_path(root, prefix)
    return list(root.glob(name)) if "*" in name or "?" in name else [root / name]


def output_exists(root, name):
    matches = local_matches(root, name)
    files = []
    expanded = []
    for path in sorted(matches, key=lambda item: len(item.parts)):
        if any(parent == path or parent in path.parents for parent in expanded):
            continue  # Already validated by the ancestor's recursive walk.
        safe_path(root, path)
        if path.is_dir():
            expanded.append(path)
            files.extend(safe_path(root, child) for child in path.rglob("*"))
        else:
            files.append(path)
    if not any(path.is_file() for path in files):
        raise ValueError(f"missing required output: {name}")


def check(root, tasks):
    root = pathlib.Path(root).absolute()
    indexed = {}
    for task in tasks:
        if task["id"] in indexed:
            raise ValueError(f"duplicate task: {task['id']}")
        indexed[task["id"]] = task
    for name, task in indexed.items():
        dependencies = task.get("depends_on", [])
        if len(dependencies) != len(set(dependencies)):
            raise ValueError(f"duplicate dependency: {name}")
        for dependency in dependencies:
            if dependency not in indexed:
                # Existing release roadmap references, not completed tasks.
                if name == "RELEASE-001" and dependency in ("M7-GATE", "ADOPT0") and task["status"] != "complete":
                    continue
                raise ValueError(f"unknown dependency: {name} -> {dependency}")
            if task["status"] == "complete" and indexed[dependency]["status"] != "complete":
                raise ValueError(f"incomplete dependency: {name} -> {dependency}")
        if task["status"] == "complete":
            for output in task.get("required_outputs", []):
                # NAME-001 explicitly preserves pre-rename history. Limit the
                # translation to the three actual M0-002 files, not a namespace.
                if (name == "M0-002" and indexed.get("NAME-001", {}).get("status") == "complete"
                        and output in ("crates/ansl-spec/Cargo.toml", "crates/ansl-spec/src/lib.rs", "crates/ansl-spec/src/generated.rs")):
                    output = output.replace("crates/ansl-spec/", "crates/anvl-spec/", 1)
                output_exists(root, output)
    # Iterative topological elimination also rejects cycles among planned tasks.
    remaining = set(indexed)
    while remaining:
        ready = {name for name in remaining if not remaining.intersection(indexed[name].get("depends_on", []))}
        if not ready:
            raise ValueError(f"cyclic dependencies: {sorted(remaining)}")
        remaining -= ready


if __name__ == "__main__":
    root = pathlib.Path(__file__).resolve().parent.parent
    tasks = []
    for path in sorted((root / "tasks").glob("*.json")):
        task = json.loads(safe_path(root, path).read_text(encoding="utf-8-sig"))
        if task["id"] != path.stem:
            raise ValueError(f"task identity mismatch: {path}")
        tasks.append(task)
    check(root, tasks)
    print(f"Task closure verified: {len(tasks)} tasks; outputs, dependencies and cycles checked.")
