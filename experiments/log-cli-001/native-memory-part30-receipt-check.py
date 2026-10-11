"""Focused receipt-path regression; no compiler, toolchain or guest execution."""
import importlib.util
import json
import pathlib
import tempfile
from types import SimpleNamespace
from unittest.mock import patch

HERE = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("aggregate_receipts", HERE / "native-aggregate-part28.py")
aggregate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(aggregate)

def check_aggregate(directory):
    for name, plan in (("execution.json", aggregate.PLAN),
                       ("execution-memory-part30.json", aggregate.PLAN),
                       ("execution-update-part31.json", aggregate.UPDATE_PLAN),
                       ("execution-update-runtime-part32.json", aggregate.UPDATE_PLAN),
                       ("execution-update-runtime-part32-C.json", aggregate.UPDATE_PLAN),
                       ("execution-calls-part33.json", aggregate.CALLS_PLAN)):
        fixture = directory / name.replace(".json", "")
        fixture.mkdir()
        outside = directory / (name + ".must-not-be-created")
        (fixture / name).symlink_to(outside)
        try:
            aggregate.checked_fixture(fixture, receipt_name=name, fixture_plan=plan)
        except ValueError as error:
            assert str(error) == "aggregate execution evidence already exists", str(error)
        else:
            raise AssertionError("dangling receipt symlink admitted: " + name)
        assert not outside.exists(), "receipt target was created"
    for name, plan in (("execution-update-part31.json", aggregate.PLAN),
                       ("execution-update-runtime-part32.json", aggregate.PLAN),
                       ("execution-update-runtime-part32-C.json", aggregate.PLAN),
                       ("execution.json", aggregate.UPDATE_PLAN),
                       ("execution-calls-part33.json", aggregate.UPDATE_PLAN),
                       ("execution.json", aggregate.CALLS_PLAN)):
        try:
            aggregate.checked_fixture(directory, receipt_name=name, fixture_plan=plan)
        except ValueError as error:
            assert str(error) == "closed aggregate receipt name required", str(error)
        else:
            raise AssertionError("cross-plan receipt admitted")


def check_guard(module, directory, mode, message):
    receipt = directory / "execution.json"
    outside = directory / "outside.json"
    if mode == "file":
        receipt.write_bytes(b"keep receipt")
    else:
        if mode == "live-symlink":
            outside.write_bytes(b"keep outside")
        receipt.symlink_to(outside)
    try:
        module.checked_fixture(directory)
    except ValueError as error:
        assert str(error) == message, str(error)
    else:
        raise AssertionError("existing receipt admitted")
    if mode == "file":
        assert receipt.read_bytes() == b"keep receipt"
    elif mode == "live-symlink":
        assert outside.read_bytes() == b"keep outside"
    else:
        assert receipt.is_symlink() and not outside.exists()


def check_runtime_receipts(directory):
    bundle = {"version": "anvl-private-native-copy-fill-runtime/1", "copy": {}, "fill": {"candidate": "A"}}
    selected = {**bundle, "fill": {"candidate": "C"}}
    for receipt, runtime, message in (
        ("execution-update-runtime-part32.json", None, "private memory relink requires its exact qualified runtime and separate receipt"),
        ("execution-update-part31.json", bundle, "combined copy/fill runtime requires its exact part32 receipt"),
        ("execution-update-runtime-part32.json", {"version": "anvl-private-native-memory-runtime/1"}, "combined copy/fill runtime requires its exact part32 receipt"),
        ("execution.json", bundle, "private memory relink requires its exact qualified runtime and separate receipt"),
        ("execution-update-runtime-part32.json", bundle, "update execution requires its validated private storage binding"),
        ("execution-update-runtime-part32.json", selected, "exact fill candidate/receipt pairing required"),
        ("execution-update-runtime-part32-C.json", bundle, "exact fill candidate/receipt pairing required"),
        ("execution-update-runtime-part32-C.json", selected, "update execution requires its validated private storage binding"),
    ):
        with patch.object(aggregate, "NativeTools", side_effect=AssertionError("SDK dispatched before admission")):
            try:
                aggregate.execute(directory, fixture_plan=aggregate.UPDATE_PLAN, receipt_name=receipt, private_runtime=runtime)
            except ValueError as error:
                assert str(error) == message, str(error)
            else:
                raise AssertionError("cross-runtime receipt admitted")
    for runtime, message in ((None, "private memory relink requires its exact qualified runtime and separate receipt"),
                             (bundle, "exact fill candidate/receipt pairing required")):
        with patch.object(aggregate, "NativeTools", side_effect=AssertionError("SDK dispatched before calls admission")):
            try:
                aggregate.execute(directory, fixture_plan=aggregate.CALLS_PLAN, receipt_name="execution-calls-part33.json", private_runtime=runtime)
            except ValueError as error:
                assert str(error) == message, str(error)
            else:
                raise AssertionError("unqualified private calls runtime admitted")


def check_write(name, module, directory, mode):
    # Isolate tool failure and a late collision; the real execute/finally writes.
    receipt = directory / "execution.json"
    outside = directory / "outside.json"
    (directory / "fixture.json").write_bytes(b"{}")
    fixture = {key: "receipt-check" for key in (
        "source_sha256", "entry", "ssa_debug_sha256", "abi", "target",
        "kernel_sha256", "memory_version")}
    fixture.update(layouts=[], artifacts=[])
    admitted = {"scalar": (directory, fixture, [], [], []),
                "arithmetic": (directory, fixture, []),
                "aggregate": (directory, fixture, []),
                "layout": (directory, fixture, [], [])}[name]

    def fail_tool(*args):
        if mode == "late-file":
            receipt.write_bytes(b"keep late receipt")
        elif mode == "late-symlink":
            receipt.symlink_to(outside)
        raise RuntimeError("injected tool failure")

    tools = SimpleNamespace(directory=directory, pins={}, c_object=fail_tool)
    with patch.object(module, "checked_fixture", return_value=admitted), \
            patch.object(module, "NativeTools", return_value=tools), \
            patch.object(module, "ROOT", directory):
        try:
            module.execute(directory)
        except FileExistsError:
            assert mode != "fresh", "fresh failure receipt was rejected"
        except RuntimeError as error:
            assert mode == "fresh", "late receipt collision was overwritten"
            assert str(error) == "injected tool failure"
        else:
            raise AssertionError("injected failure was swallowed")
    if mode == "late-file":
        assert receipt.read_bytes() == b"keep late receipt"
    elif mode == "late-symlink":
        assert receipt.is_symlink() and not outside.exists(), "symlink target created"
    else:
        evidence = json.loads(receipt.read_bytes())
        assert evidence["state"] == "failed"
        assert evidence["error"] == "injected tool failure"


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("assertion-disabled replay is unsupported")
    root = HERE.parents[1] / "target/native-toolchain-tests"
    root.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="part30-receipt-check-", dir=root) as temporary:
        directory = pathlib.Path(temporary).resolve(strict=True)
        check_aggregate(directory)
        check_runtime_receipts(directory)
        failures = []
        for name, filename, message in (
            ("scalar", "native-scalar-part25.py", "execution evidence already exists; use a fresh fixture"),
            ("arithmetic", "native-arithmetic-part26.py", "execution evidence already exists"),
            ("layout", "native-layout-part27.py", "layout execution evidence already exists"),
            ("aggregate", "native-aggregate-part28.py", "aggregate execution evidence already exists"),
        ):
            spec = importlib.util.spec_from_file_location(name + "_receipts", HERE / filename)
            module = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(module)
            for phase, modes in (("guard", ("file", "live-symlink", "dangling-symlink")),
                                 ("write", ("late-file", "late-symlink", "fresh"))):
                for mode in modes:
                    fixture = directory / (name + "-" + phase + "-" + mode)
                    fixture.mkdir()
                    try:
                        if phase == "guard":
                            check_guard(module, fixture, mode, message)
                        else:
                            check_write(name, module, fixture, mode)
                    except Exception as error:
                        failures.append(f"{name}/{phase}/{mode}: {type(error).__name__}: {error}")
        assert not failures, "\n".join(failures)
    print("46 receipt checks passed: aggregate/calls plan/runtime guards and four sibling admission/write lifecycles; no native execution.")
