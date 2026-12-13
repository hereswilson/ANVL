"""Input-bound local slice evidence; not a proof of execution or approval."""
import hashlib
import io
import json
import pathlib
import re
import subprocess
import zipfile

from task_closure import local_matches, safe_path


def require(condition, message):
    if not condition:
        raise ValueError(message)


def digest(root, name):
    require("*" not in name and "?" not in name, "artifact must be literal")
    path, = local_matches(root, name)
    return hashlib.sha256(safe_path(root, path).read_bytes()).hexdigest()


def snapshot(root, patterns):
    require(isinstance(patterns, list) and patterns and len(patterns) == len(set(patterns)), "missing/duplicate input patterns")
    inputs = {}
    for pattern in patterns:
        paths = local_matches(root, pattern)
        require(paths, f"unmatched input pattern: {pattern}")
        for path in paths:
            safe_path(root, path)
            require(path.is_file(), f"input must be a file: {path}")
            name = path.relative_to(root).as_posix()
            inputs[name] = hashlib.sha256(path.read_bytes()).hexdigest()
    return dict(sorted(inputs.items()))


def upgrade_snapshot(root, revision, receipt):
    """Check the completed upgrade against its pinned compiler tree, including glob coverage."""
    require(isinstance(revision, str) and re.fullmatch(r"[a-f0-9]{40}", revision), "invalid UPGRADE-002 revision")
    git = ["git", "--no-replace-objects", "-C", str(root)]
    require(subprocess.run([*git, "merge-base", "--is-ancestor", revision, "HEAD"]).returncode == 0,
            "UPGRADE-002 revision must be an available ancestor")
    retained = ["tasks/UPGRADE-002.json", "evidence/agent/UPGRADE-002.json", "evidence/quality/UPGRADE-002.json",
                receipt["green"]["path"], receipt["test_oracle"]["control"]["path"]]
    # Ask Git to expand the original patterns, not just the files listed in the receipt.
    patterns = [":(glob)" + pattern for pattern in receipt["input_patterns"]]
    data = subprocess.check_output([*git, "archive", "--format=zip", "-0", revision, "--", *retained, *patterns])
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        hashes = {name: hashlib.sha256(archive.read(name)).hexdigest()
                  for name in archive.namelist() if not name.endswith("/")}
    for path in retained:
        require(hashes.pop(path) == digest(root, path), f"changed archived artifact: {path}")
    return hashes


def verify(root, receipt, task_id, required_inputs=(), *, upgrade_revision=None):
    try:
        require(receipt["schema"] == "anvl-slice-receipt/1", "unknown receipt schema")
        require(receipt["task_id"] == task_id, "wrong task")
        require(receipt["status"] == "qualified", "slice is not qualified")
        for key in ("slice", "scope"):
            require(isinstance(receipt[key], str) and receipt[key].strip(), f"missing {key}")
        if task_id == "UPGRADE-002" and upgrade_revision is not None:
            current = upgrade_snapshot(root, upgrade_revision, receipt)
        else:
            current = snapshot(root, receipt["input_patterns"])
        require(current == receipt["inputs"], "stale or incomplete input inventory")
        require(set(required_inputs).issubset(current), "changed executable input is outside receipt scope")
        for key in ("adversarial", "performance", "research", "security", "limitations"):
            review = receipt["reviews"][key]
            require(isinstance(review, str) and review.strip(), f"missing {key} review")

        def command(record, passed):
            require(isinstance(record["argv"], list) and record["argv"] and all(isinstance(arg, str) and arg for arg in record["argv"]), "missing command")
            require(type(record["exit_code"]) is int and (record["exit_code"] == 0) == passed, "wrong command outcome")
            require(re.fullmatch(r"[0-9a-f]{64}", record["sha256"]), "invalid output hash")
            require(digest(root, record["path"]) == record["sha256"], "missing or changed command output")

        command(receipt["green"], True)
        # Evidence-presence/freshness enforcement, not automated judgment of
        # semantic independence. Reviewers still inspect the actual oracle/control.
        oracle = receipt["test_oracle"]
        for key in ("basis", "failure_mode"):
            require(isinstance(oracle[key], str) and oracle[key].strip(), f"missing oracle {key}")
        command(oracle["control"], True)
        if receipt["strategy"] == "tdd":
            command(receipt["red"], False)
            require(receipt["red"]["argv"] == receipt["green"]["argv"], "different red/green commands")
            require(receipt["red"]["sha256"] != receipt["green"]["sha256"], "identical red/green output")
            require(isinstance(receipt["red"]["expected_failure"], str) and receipt["red"]["expected_failure"].strip(), "missing intended failure")
        else:
            require(receipt["strategy"] == "validation_first" and receipt["red"] is None, "invalid development strategy")
    except (KeyError, TypeError, OSError) as error:
        raise ValueError(f"invalid slice receipt: {error}") from error
    return current


def task_digest(task):
    return hashlib.sha256(json.dumps(task, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf8")).hexdigest()


def verify_tasks(root, tasks, historical, checkpoints, evidence=None, *, upgrade_revision=None):
    evidence = evidence or {}
    names = {task["id"] for task in tasks}
    require(not set(checkpoints) - names, "orphan quality checkpoint")
    pending = []
    for task in tasks:
        name = task["id"]
        checkpoint = checkpoints.get(name)
        if checkpoint is None:
            if task["status"] == "planned":
                continue
            if task["status"] == "complete" and historical.get(name) == task_digest(task):
                continue
            raise ValueError(f"missing current quality checkpoint: {name}")
        require(checkpoint.get("task_id") == name, "checkpoint identity mismatch")
        if checkpoint.get("status") == "pending":
            require(task["status"] != "complete", f"unfinished qualification: {name}")
            require(isinstance(checkpoint.get("reason"), str) and checkpoint["reason"].strip(), "missing pending reason")
            pending.append(name)
            continue
        require(checkpoint.get("status") == "qualified", "unknown checkpoint status")
        current = checkpoint["current"]
        if task.get("development"):
            require(current["strategy"] == task["development"]["strategy"], "task/receipt strategy mismatch")
        changed = evidence.get(name, {}).get("changes", {}).get("files", [])
        executable = [path for path in changed if pathlib.PurePosixPath(path).suffix in (".rs", ".py", ".ps1", ".toml", ".lock", ".c", ".h")]
        verify(root, current, name, executable, upgrade_revision=upgrade_revision if task["status"] == "complete" else None)
    return pending


if __name__ == "__main__":
    root = pathlib.Path(__file__).resolve().parent.parent
    def read(path):
        return json.loads(safe_path(root, path).read_text(encoding="utf-8-sig"))
    tasks = [read(path) for path in sorted((root / "tasks").glob("*.json"))]
    policy = read(root / "tools/quality-cutover.json")
    require(policy["schema"] == "anvl-quality-cutover/1", "unknown cutover schema")
    historical = policy["historical_completed_tasks"]
    require(all(isinstance(value, str) and re.fullmatch(r"[0-9a-f]{64}", value) for value in historical.values()), "invalid historical task digest")
    checkpoints = {path.stem: read(path) for path in sorted((root / "evidence/quality").glob("*.json"))}
    evidence = {path.stem: read(path) for path in sorted((root / "evidence/agent").glob("*.json"))}
    pending = verify_tasks(root, tasks, historical, checkpoints, evidence, upgrade_revision=policy["upgrade_002_revision"])
    print(f"Quality checkpoint policy verified; explicitly pending: {', '.join(pending) or 'none'}. Pending is not qualification.")
