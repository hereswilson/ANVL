"""Dispatch admission/failure checks only; no SDK qualification or guest execution."""
import hashlib
import importlib
import pathlib
import subprocess
import sys
import tempfile
from types import SimpleNamespace
from unittest.mock import patch

from native import NativeTools, file_hash

HostTools = importlib.import_module("host-native").HostTools


def instance(cls, root, paths):
    tools = cls.__new__(cls)
    tools.tools = {"prlimit": str(paths[0])}
    tools.pins = {str(path): file_hash(path) for path in paths}
    tools.directory, tools.commands = root, []
    if cls is HostTools:
        tools.session = object()  # Must reject before consulting host protocol state.
    return tools


def main():
    if not __debug__:
        raise SystemExit("assertion-disabled checks are unsupported")
    failures = []
    with tempfile.TemporaryDirectory(prefix="anvl-native-tools-") as temporary:
        root = pathlib.Path(temporary)
        paths = [root / name for name in ("limiter", "timer", "compiler")]
        for cls in (NativeTools, HostTools):
            for slot, nested in ((0, False), (2, False), (1, True), (2, True)):
                for fault in ("changed", "missing"):
                    for path in paths:
                        path.write_bytes(b"SDK original bytes")
                    tools = instance(cls, root, paths)
                    if fault == "changed":
                        paths[slot].write_bytes(b"substituted bytes")
                    else:
                        paths[slot].unlink()
                    argv = [paths[1], "--", paths[2]] if nested else [paths[2]]
                    with patch("native.subprocess.run", return_value=SimpleNamespace(returncode=0)) as run, \
                         patch("native.subprocess.Popen", side_effect=AssertionError("interactive dispatch escaped")) as popen:
                        try:
                            tools.run(argv)
                        except ValueError as error:
                            if "SDK input" not in str(error):
                                raise
                        except AssertionError:
                            failures.append((cls.__name__, slot, nested, fault, "dispatched"))
                        else:
                            failures.append((cls.__name__, slot, nested, fault, "accepted"))
                        if run.called or popen.called:
                            if not failures or failures[-1][:4] != (cls.__name__, slot, nested, fault):
                                failures.append((cls.__name__, slot, nested, fault, "dispatched"))
        if failures:
            raise AssertionError(f"SDK drift admitted or dispatched: {failures}")

        for path in paths:
            path.write_bytes(b"SDK original bytes")
        for nested in (False, True):
            tools = instance(NativeTools, root, paths)
            argv = [paths[1], "--", paths[2]] if nested else [paths[2]]
            expected = [str(paths[0]), "--as=2147483648", "--cpu=60", "--fsize=4194304", "--core=0", "--", *map(str, argv)]
            def complete(command, **kwargs):
                assert command == expected and kwargs["input"] == b"input"
                assert kwargs["env"] == {"LANG": "C", "LC_ALL": "C", "TMPDIR": str(root)}
                assert kwargs["timeout"] == 5
                kwargs["stdout"].write(b"\x00\xffliteral")
                return SimpleNamespace(returncode=0)
            with patch("native.subprocess.run", side_effect=complete):
                assert tools.run(argv, b"input", timeout=5) == (0, b"\x00\xffliteral", b"")
            assert tools.commands[-1]["stdout_sha256"] == hashlib.sha256(b"\x00\xffliteral").hexdigest()

        for outcome in (7, "timeout"):
            tools = instance(NativeTools, root, paths)
            def incomplete(command, **kwargs):
                kwargs["stdout"].write(b"partial output")
                if outcome == "timeout":
                    raise subprocess.TimeoutExpired(command, kwargs["timeout"])
                kwargs["stderr"].write(b"tool failure")
                return SimpleNamespace(returncode=outcome)
            with patch("native.subprocess.run", side_effect=incomplete):
                try:
                    tools.checked([paths[2]])
                except RuntimeError as error:
                    assert f"tool failed ({outcome})" in str(error)
                else:
                    raise AssertionError("checked() returned incomplete output")
            assert tools.commands[-1]["exit"] == outcome
        # The legacy smoke controller must reject -O before any SDK work.
        script = '''import importlib, sys
sys.path.insert(0, sys.argv[1])
module = importlib.import_module("test-native")
def rejected_sdk(*args): raise ValueError("isolated SDK control")
def forbidden_dispatch(): raise RuntimeError("SDK dispatch reached with assertions disabled")
module.qualify = rejected_sdk
module.NativeTools = forbidden_dispatch
try: module.main()
except SystemExit as error:
    if str(error) != "assertion-disabled replay is unsupported": raise
else: raise RuntimeError("optimized smoke controller did not reject")
'''
        result = subprocess.run([sys.executable, "-B", "-O", "-c", script,
                                 str(pathlib.Path(__file__).resolve().parent)], timeout=5,
                                stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        if result.returncode != 0:
            raise AssertionError("Optimized smoke startup: " + result.stderr.decode(errors="replace")[-2048:])
    print("16 SDK drift controls, two captures, two failures and optimized smoke refusal passed.")


if __name__ == "__main__":
    main()
