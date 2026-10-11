"""Test-only controlled launcher failures; never a production entrypoint."""
import importlib.util
import json
import os
from pathlib import Path
import runpy
import sys
import time

mode, evidence = sys.argv[1], Path(sys.argv[2])
script = Path(__file__).with_name("anvl_log.py")


def record(name, value):
    temporary = evidence / (name + ".tmp")
    temporary.write_text(json.dumps(value), encoding="utf-8")
    temporary.replace(evidence / (name + ".json"))


def release():
    end = time.monotonic() + 20
    while not (evidence / "release").exists():
        if time.monotonic() >= end:
            raise RuntimeError("test observer did not release injected failure")
        time.sleep(0.02)


try:
    if len(sys.argv) == 4:
        variant = importlib.util.spec_from_file_location("windows_supervisor", sys.argv[3])
        bridge = importlib.util.module_from_spec(variant)
        variant.loader.exec_module(bridge)
        # Preserve fixed production helper lookup while executing archived code.
        bridge.__file__ = str(Path(__file__).with_name("windows_supervisor.py"))
        sys.modules["windows_supervisor"] = bridge
    import windows_supervisor
    import anvl_log

    io_mode = mode in {f"{kind}-{channel}" for kind in ("deadline", "release")
                       for channel in ("stdin", "stdout", "stderr")}
    channel = mode.rsplit("-", 1)[-1] if io_mode else "stderr"
    fill_fd = {"stdin": None, "stdout": 1, "stderr": 2}[channel]
    filled = 0
    if fill_fd is not None:
        os.set_blocking(fill_fd, False)
        try:
            for size in (4096, 1):
                while filled < 1_048_576:
                    try:
                        count = os.write(fill_fd, b"x" * size)
                    except BlockingIOError:
                        break
                    if count <= 0:
                        raise RuntimeError("fixture write made no progress")
                    filled += count
                else:
                    raise RuntimeError("output did not reach fixture ceiling")
        finally:
            os.set_blocking(fill_fd, True)
        if not filled:
            raise RuntimeError("output fixture accepted no bytes")
    record("fixture", {"stderr_prefilled": filled if fill_fd == 2 else 0,
                       "stdout_prefilled": filled if fill_fd == 1 else 0,
                       "full_observed": fill_fd is not None, "mode": mode})

    if io_mode:
        original_run = windows_supervisor.run

        def observed_run(arguments, scratch):
            try:
                return original_run(arguments, scratch)
            finally:
                # Observation only: preserve actual evidence before normal scratch
                # cleanup. Never fabricate a worker receipt after termination.
                for name in ("native.json", "worker.json"):
                    path = scratch / name
                    if path.exists():
                        with path.open("rb") as stream:
                            raw = stream.read(16_385)
                        if len(raw) > 16_384:
                            raise RuntimeError("oversize observed receipt")
                        (evidence / name).write_bytes(raw)
        windows_supervisor.run = observed_run

    original_popen = windows_supervisor.subprocess.Popen
    original_close = os.close
    spawned = False
    close_fault = mode == "close-failure"

    class ObservedProcess(original_popen):
        def __init__(self, *args, **kwargs):
            global spawned
            super().__init__(*args, **kwargs)
            spawned = True
            record("helper", {"pid": self.pid})

        def wait(self, timeout=None):
            if mode == "cancel" and timeout == 75:
                release()
                raise KeyboardInterrupt()
            return super().wait(timeout=timeout)

    def close(fd):
        global close_fault
        if spawned and close_fault:
            close_fault = False
            release()
            original_close(fd)
            raise RuntimeError("injected post-spawn descriptor cleanup failure")
        return original_close(fd)

    windows_supervisor.subprocess.Popen = ObservedProcess
    os.close = close
    if mode == "missing-backend":
        os.environ["PATH"] = str(evidence / "missing-backend")
    elif mode == "report-failure":
        original_read = anvl_log.read_receipt

        def read(path):
            result = original_read(path)
            if path.name == "native.json":
                record("completed-native", result)
                raise ValueError("injected native receipt rejection after supervision")
            return result
        anvl_log.read_receipt = read
    elif not io_mode and mode not in ("kill-helper", "cancel", "close-failure"):
        raise ValueError("unknown probe mode")
    # Run the real outer entrypoint: its cancellation policy must not write a
    # traceback to the deliberately full application stderr pipe.
    if mode == "report-failure":
        code = anvl_log.main(["--", "-"])
    else:
        sys.argv = [str(script), "--", "-"]
        try:
            runpy.run_path(str(script), run_name="__main__")
        except SystemExit as result:
            code = result.code
    record("outcome", {"code": code})
    sys.exit(code)
except SystemExit:
    raise
except BaseException as error:
    record("probe-error", {"type": type(error).__name__, "message": str(error)})
    sys.exit(97)
