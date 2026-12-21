"""Plan local Edit commands from Cargo's workspace metadata. Never execute tests."""
import json
from pathlib import Path
import re
import subprocess
import sys


def features(packages):
    flags = [f for p, f in (("anvl-elaborate", "anvl-elaborate/cli"), ("anvl-native", "anvl-native/native-dev"))
             if p in packages]
    return ["--features", ",".join(flags)] if flags else []


def changed_paths(root):
    def git(*args):
        return subprocess.check_output(["git", "--no-optional-locks", *args], cwd=root)

    if git("rev-parse", "--show-prefix").rstrip(b"\r\n") or git("ls-files", "--unmerged", "-z"):
        raise ValueError("expected the repository root without unresolved conflicts")
    # Treat a rename as a deletion and an addition, including moves between crates.
    # A working edit can cancel a staged one in a single diff against HEAD.
    diff = ("diff", "--no-ext-diff", "--no-renames", "--name-only", "-z")
    staged = git(*diff, "--cached", "HEAD", "--")
    working = git(*diff, "--")
    new = git("ls-files", "--others", "--exclude-standard", "-z")
    return set((staged + working + new).decode("utf-8").split("\0")) - {""}


def checked_path(root, path):
    if (re.search(r'[\x00-\x1f\x7f\\:*?"<>|\[\]]', path)
            or any(not part or part.endswith((".", " ")) for part in path.split("/"))
            or (root / path).resolve() != root / path):
        raise ValueError(f"unsafe input {path!r}")
    return root / path


def inputs(root, explicit):
    if not explicit:
        return changed_paths(root)
    edits = None
    selected = set()
    for value in explicit:
        path = value.replace("\\", "/").removesuffix("/")
        file = checked_path(root, path)
        if file.is_file():
            selected.add(path)
            continue
        if edits is None:
            edits = changed_paths(root)
        if file.is_dir():
            within = {p for p in edits if Path(path) in Path(p).parents}
            if not within:
                raise ValueError(f"no changes in {path!r}")
            selected.update(within)
        elif path in edits and not file.exists():
            selected.add(path)  # A tracked deletion.
        else:
            raise ValueError(f"unknown input {path!r}")
    return selected


def selector(name):
    if not re.fullmatch(r"[A-Za-z0-9_][A-Za-z0-9_-]*", name):
        raise ValueError(f"unsafe Cargo selector {name!r}")
    return name


def plan(data, explicit):
    root = Path(data["workspace_root"])
    paths = sorted(inputs(root, explicit))
    if not paths:
        raise ValueError("no changes found")
    packages = data["packages"]
    owners = {Path(p["manifest_path"]).parent: selector(p["name"]) for p in packages}
    reverse = {name: set() for name in owners.values()}
    if len(reverse) != len(packages) or set(data["workspace_members"]) != {p["id"] for p in packages}:
        raise ValueError("ambiguous or incomplete workspace metadata")
    tests = {}
    for package in packages:
        name = package["name"]
        for dep in package["dependencies"]:
            if dep.get("path"):
                # The manifest directory survives renaming, optional edges and dependency kinds.
                reverse[owners[Path(dep["path"])]].add(name)
        for target in package["targets"]:
            if "test" in target["kind"]:
                tests.setdefault((name, Path(target["src_path"])), set()).add(selector(target["name"]))

    sources, full, focused = set(), set(), set()
    for path in paths:
        file = checked_path(root, path)
        # These three fixtures are included directly by testing_cli.rs.
        if path in ("examples/testing/pages_test.anvl", "examples/testing/byte_property.anvl",
                    "examples/testing/bank_model.anvl"):
            if "testing_cli" not in tests.get(("anvl-elaborate", root / "crates/anvl-elaborate/tests/testing_cli.rs"), ()):
                raise ValueError("missing anvl-elaborate testing_cli target")
            focused.add(("anvl-elaborate", "testing_cli"))
            continue
        matches = [(name, file.relative_to(folder)) for folder, name in owners.items() if file.is_relative_to(folder)]
        if len(matches) != 1 or not path.endswith(".rs"):
            raise ValueError(f"unknown or ambiguous input {path!r}")
        name, relative = matches[0]
        if relative.parts[0] == "src" or relative.as_posix() == "build.rs":
            sources.add(name)
        elif file == root / "crates/anvl-ssa/tests/m1f_adapter.rs":
            # Also imported as a module by independent_semantics.rs.
            full.add(name)
        elif (name, file) in tests:
            focused.update((name, test) for test in tests[name, file])
        elif relative.parts[0] in ("tests", "examples", "benches"):
            full.add(name)
        else:
            raise ValueError(f"unclassified input {path!r}")

    pending = list(sources)
    while pending:
        for dependent in reverse[pending.pop()] - sources:
            sources.add(dependent)
            pending.append(dependent)
    full.update(sources)
    commands = []
    if full:
        commands.append([arg for name in sorted(full) for arg in ("-p", name)] + ["--all-targets"] + features(full))
    for name, test in sorted(focused):
        if name not in full:
            commands.append(["-p", name, "--test", test] + features({name}))
    return {"paths": paths, "commands": commands}


if __name__ == "__main__":
    try:
        metadata = json.load(sys.stdin.buffer)
        if Path(metadata["workspace_root"]) != Path.cwd():
            raise ValueError("Cargo workspace does not match the checkout")
        print(json.dumps(plan(metadata, sys.argv[1:])))
    except (OSError, subprocess.CalledProcessError, ValueError, KeyError, TypeError, RuntimeError) as error:
        sys.exit(f"Cannot determine affected tests ({error}). Choose a narrower -ChangedPath, -Test or -Package, or run Commit.")
