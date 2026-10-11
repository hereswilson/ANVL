"""Pinned tools and bounded Linux scalar runner; not production native support."""
import hashlib
import json
import os
import pathlib
import re
import struct
import subprocess
import tempfile
import time

from bridge import canonical
from lower import CONTRACT, lower, validate

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]


def file_hash(path):
    with pathlib.Path(path).open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def write_new_receipt(path, evidence):
    """Publish complete bytes without replacing a file/link; parent is trusted.

    A same-volume hard link avoids Windows exclusive-open symlink following.
    Unsupported filesystems fail closed; this is not crash-durable storage.
    """
    with tempfile.TemporaryDirectory(prefix=".receipt-", dir=path.parent) as temporary:
        staged = pathlib.Path(temporary) / "receipt.json"
        staged.write_bytes(canonical(evidence))
        path.hardlink_to(staged)


def qualify(sdk=None):
    sdk = sdk or json.loads((HERE / "local-sdk.json").read_bytes())
    llvm = json.loads((HERE / sdk["llvm_runtime"]).read_bytes())
    inputs = {entry["path"]: entry["sha256"] for entry in sdk["tools"].values()}
    inputs.update({str(ROOT / llvm["tool_directory"] / "bin" / entry["name"]): entry["sha256"].removeprefix("sha256:")
                   for entry in llvm["tools"] if entry["execution_allowed"]})
    inputs.update({entry["path"]: entry["sha256"].removeprefix("sha256:") for entry in llvm["runtime_libraries"]})
    inputs.update({"/lib/x86_64-linux-gnu/" + name: digest for name, digest in sdk["extra_runtime"].items()})
    for path, digest in inputs.items():
        if not pathlib.Path(path).is_file() or file_hash(path) != digest:
            raise ValueError("missing or stale SDK input: " + path)
    tools = {name: entry["path"] for name, entry in sdk["tools"].items()}
    tools.update({entry["name"]: str(ROOT / llvm["tool_directory"] / "bin" / entry["name"])
                  for entry in llvm["tools"] if entry["execution_allowed"]})
    return tools, inputs


class NativeTools:
    def __init__(self):
        self.tools, self.pins = qualify()
        self.directory = pathlib.Path(tempfile.mkdtemp(prefix="scalar-", dir=ROOT / "target/native-backend-001"))
        self.commands = []

    def _command(self, argv):
        command = [self.tools["prlimit"], "--as=2147483648", "--cpu=60", "--fsize=4194304", "--core=0", "--", *map(str, argv)]
        # Include nested SDK tools (e.g. time -- cc1); libraries remain startup pins.
        for path in set(command).intersection(self.pins):
            if not pathlib.Path(path).is_file() or file_hash(path) != self.pins[path]:
                raise ValueError("missing or stale SDK input before dispatch: " + path)
        return command

    def run(self, argv, data=b"", timeout=60, pass_fds=()):
        if len(data) > 4097 * 24:
            raise ValueError("bounded input exceeded")
        started = time.monotonic()
        command = self._command(argv)
        with tempfile.TemporaryFile(dir=self.directory) as out, tempfile.TemporaryFile(dir=self.directory) as err:
            try:
                completed = subprocess.run(command, input=data, stdout=out, stderr=err, timeout=timeout,
                                           env={"LANG": "C", "LC_ALL": "C", "TMPDIR": str(self.directory)}, pass_fds=pass_fds)
                code = completed.returncode
            except subprocess.TimeoutExpired:
                code = "timeout"
            out.seek(0)
            err.seek(0)
            stdout, stderr = out.read(4194305), err.read(4194305)
        self.commands.append({"argv": command, "input_sha256": hashlib.sha256(data).hexdigest(), "exit": code,
                              "stdout_sha256": hashlib.sha256(stdout).hexdigest(), "stderr_sha256": hashlib.sha256(stderr).hexdigest(),
                              "stderr_tail": stderr[-2048:].decode(errors="replace"), "elapsed_seconds": time.monotonic() - started})
        (self.directory / "commands.json").write_bytes(canonical(self.commands))
        return code, stdout, stderr

    def checked(self, argv):
        code, stdout, stderr = self.run(argv)
        if code != 0:
            raise RuntimeError(f"tool failed ({code}): {argv}\n{stderr.decode(errors='replace')[-2048:]}")
        return stdout

    def c_object(self, source, output, level=0, standard="c11"):
        assembly = output.with_suffix(".s")
        self.checked([self.tools["cc1"], "-quiet", f"-std={standard}", "-ffreestanding", "-nostdinc", "-fno-builtin",
                      "-fno-stack-protector", "-fno-pic", "-fno-pie", "-fno-asynchronous-unwind-tables", "-m64",
                      "-march=x86-64", "-mtune=generic", "-mno-red-zone", f"-O{level}", source, "-o", assembly])
        self.checked([self.tools["as"], "--64", "-o", output, assembly])

    def setup_runner(self):
        self.c_object(HERE / "runner.c", self.directory / "runner.o", 0, "gnu11")
        self.checked([self.tools["as"], "--64", "-o", self.directory / "start.o", HERE / "start.s"])

    def link(self, obj, executable):
        self.checked([self.tools["ld"], "-m", "elf_x86_64", "-static", "--build-id=none", "-z", "noexecstack",
                      "-e", "_start", "-o", executable, self.directory / "runner.o", self.directory / "start.o", obj])

    def compile(self, ssa, route, level, name):
        if level not in (0, 2) or not re.fullmatch(r"[a-zA-Z0-9_-]{1,128}", name):
            raise ValueError("unsupported optimization level or artifact name")
        text = lower(ssa, route)
        directory = self.directory / name
        directory.mkdir()
        source = directory / ("input." + {"N01": "mlir", "N02": "ll", "N03": "c"}[route])
        source.write_text(text, encoding="utf-8")
        obj = directory / "probe.o"
        if route == "N03":
            self.c_object(source, obj, level)
        else:
            ir = source
            if route == "N01":
                legal = directory / "legal.mlir"
                self.checked([self.tools["mlir-opt"], "--convert-arith-to-llvm", "--convert-cf-to-llvm",
                              "--convert-func-to-llvm", "--reconcile-unrealized-casts", source, "-o", legal])
                # Textual admission is supplementary; translation must also reject
                # any operation that survived outside the final LLVM dialect.
                ir = directory / "input.ll"
                self.checked([self.tools["mlir-translate"], "--mlir-to-llvmir", legal, "-o", ir])
            optimized = directory / "optimized.ll"
            self.checked([self.tools["opt"], f"-passes=default<O{level}>", "-S", ir, "-o", optimized])
            self.checked([self.tools["llc"], "-mtriple=" + CONTRACT["native_triple"], "-mcpu=x86-64",
                          "-relocation-model=static", "-filetype=obj", f"-O={level}", optimized, "-o", obj])
        executable = directory / "probe"
        self.link(obj, executable)
        headers = self.checked([self.tools["llvm-readobj"], "--file-headers", "--program-headers", executable])
        if b"Format: elf64-x86-64" not in headers or b"PT_INTERP" in headers:
            raise ValueError("unexpected executable format or dynamic loader")
        (directory / "headers.txt").write_bytes(headers)
        (directory / "binding.json").write_bytes(canonical({"route": route, "level": level, "source_width": ssa["target_width"],
            "native_triple": CONTRACT["native_triple"], "ssa_sha256": hashlib.sha256(canonical(ssa)).hexdigest(),
            "source_sha256": file_hash(source), "object_sha256": file_hash(obj), "executable_sha256": file_hash(executable)}))
        return executable

    def execute(self, executable, inputs, mode=None, timeout=60):
        if len(inputs) > 4097 or any(len(row) != 3 or any(type(v) is not int or not 0 <= v <= 255 for v in row) for row in inputs):
            raise ValueError("invalid scalar transport input")
        data = b"".join(struct.pack("<QQQ", *row) for row in inputs)
        return self.execute_bytes(executable, data, mode, timeout)

    def execute_bytes(self, executable, data, mode=None, timeout=60):
        # Linux classic BPF, audit arch x86-64, stateless syscall allowlist.
        filters = [(0x20, 0, 0, 4), (0x15, 1, 0, 0xC000003E), (0x06, 0, 0, 0x80000000), (0x20, 0, 0, 0)]
        for syscall in (0, 1, 60, 231, 59):
            filters += [(0x15, 0, 1, syscall), (0x06, 0, 0, 0x7FFF0000)]
        filters += [(0x06, 0, 0, 0x00050001)]  # EPERM for all other syscalls.
        with tempfile.TemporaryFile(dir=self.directory) as policy:
            policy.write(b"".join(struct.pack("HBBI", *entry) for entry in filters))
            policy.flush()
            policy.seek(0)
            argv = [self.tools["bwrap"], "--die-with-parent", "--new-session", "--unshare-all", "--unshare-user",
                    "--as-pid-1", "--disable-userns", "--assert-userns-disabled", "--clearenv", "--cap-drop", "ALL",
                    "--ro-bind", str(executable.resolve()), "/probe", "--seccomp", str(policy.fileno()), "/probe"]
            if mode is not None:
                argv.append(mode)
            return self.run(argv, data, timeout, (policy.fileno(),))


def decode(word, ssa, identifier):
    fn, _, _, _ = validate(ssa)
    if type(word) is not int or not 0 <= word < 2**64:
        raise ValueError("invalid native word")
    if word & (1 << 63):
        ordinal, payload = (word & ~(1 << 63)) >> 8, word & 255
        if ordinal not in {s["node_ordinal"] for s in fn["source_subjects"]} or payload not in (1, 2):
            raise ValueError("invalid native panic")
        outcome = {"panic": {"definition": fn["subject"], "node_ordinal": ordinal, "payload": "Overflow" if payload == 1 else "DivideByZero"}}
    elif fn["result"] == "bool" and word in (0, 1):
        outcome = {"return": {"kind": "bool", "value": bool(word)}}
    elif fn["result"] == "u8" and word <= 255:
        outcome = {"return": {"kind": "unsigned", "width": "u8", "value": word}}
    else:
        raise ValueError("invalid native result")
    return {"schema": "anvl-m1f-observation/1", "id": identifier, "status": "complete", "outcome": outcome,
            "invalid": None, "limit": None, "host_events": [], "allocation_events": [], "inout_outputs": []}
