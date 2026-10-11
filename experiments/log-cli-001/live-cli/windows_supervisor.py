"""Private bridge to the existing Windows Job supervisor; no application logic."""
import json
import os
from pathlib import Path
import shutil
import subprocess
from contextlib import ExitStack


def run(arguments, scratch):
    import msvcrt

    shell = shutil.which("pwsh")
    if shell is None:
        raise RuntimeError("Windows supervisor unavailable")
    helper = Path(__file__).with_name("windows-launcher.ps1")
    request = scratch / "request.json"
    report = scratch / "native.json"
    process = None
    try:
        with ExitStack() as close:
            # Own temporary copies; do not change caller inheritance flags.
            handles = []
            for fd in (0, 1, 2):
                copy = os.dup(fd)
                close.callback(os.close, copy)
                handles.append(msvcrt.get_osfhandle(copy))
            if any(handle <= 0 for handle in handles):
                raise ValueError("invalid application stream")
            raw = json.dumps({"arguments": arguments, "handles": handles,
                              "cwd": os.getcwd()}, ensure_ascii=True).encode("utf-8")
            if len(raw) > 131_072:
                raise ValueError("oversized launch request")
            with request.open("xb") as stream:
                stream.write(raw)
            for handle in handles:
                os.set_handle_inheritable(handle, True)
            startup = subprocess.STARTUPINFO(lpAttributeList={"handle_list": handles})
            process = subprocess.Popen(
                [shell, "-NoLogo", "-NoProfile", "-NonInteractive", "-File", str(helper),
                 "-RequestPath", str(request)],
                stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                startupinfo=startup, close_fds=True, creationflags=subprocess.CREATE_NO_WINDOW,
                env={"SystemRoot": os.environ.get("SystemRoot", ""),
                     "TEMP": str(scratch), "TMP": str(scratch)})
        # Parent copies close immediately after spawn, not after the worker exits.
        status = process.wait(timeout=75)
    except BaseException:
        # Waiting here proves helper reaping only. Its Job kill-on-close kills
        # the worker; without native completion evidence, never claim success.
        if process is not None:
            if process.poll() is None:
                process.kill()
            process.wait(timeout=5)
        raise
    if status != 0:
        raise RuntimeError("Windows supervisor did not complete")
    return report
