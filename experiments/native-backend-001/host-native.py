"""Interactive host adapter over the frozen native compiler and sandbox."""
import importlib
import json
import os
import selectors
import subprocess
import tempfile
import time

import native
from bridge import canonical, sha256
from native import NativeTools, HERE, file_hash

calls_adapter = importlib.import_module("calls-native")
lowering = importlib.import_module("host-lower")
Session = importlib.import_module("host-session").Session
IO_CHUNK = 65536


class HostTools(calls_adapter.CallsTools):
    session = None

    def setup_runner(self, source=None):
        source = source if source is not None else (HERE/"p03-host-runner.c").read_text()
        source = source.replace('"p03-runner.c"',json.dumps(str(HERE/"p03-runner.c")))
        key = sha256(source.encode())[:16]
        self.runner_source = self.directory/f"host-runner-{key}.c"
        self.runner_object = self.directory/f"host-runner-{key}.o"
        if not self.runner_object.exists():
            self.runner_source.write_text(source,encoding="utf-8")
            self.c_object(self.runner_source,self.runner_object,0,"gnu11")
        if not (self.directory/"start.o").exists():
            self.checked([self.tools["as"],"--64","-o",self.directory/"start.o",HERE/"start.s"])

    def compile(self, ssa, route, level, name):
        normalized = lowering.normalize(ssa)
        previous = native.lower
        try:
            # ponytail: the existing sequential compiler hook avoids duplicating
            # three pipelines. Use explicit callbacks if the probe gains threads.
            native.lower = lowering.lower
            executable = NativeTools.compile(self,ssa,route,level,name)
        finally: native.lower = previous
        path = executable.parent/"binding.json"
        binding = json.loads(path.read_bytes())
        binding.update({"abi":"anvl-native-p03-host-contract/1","abi_sha256":file_hash(HERE/"p03-host-contract.json"),
            "normalized_ssa_sha256":sha256(canonical(normalized)),"runner_source":str(self.runner_source),
            "runner_source_sha256":file_hash(self.runner_source),"runner_object":str(self.runner_object),
            "runner_object_sha256":file_hash(self.runner_object),"supervisor_sha256":file_hash(HERE/"host-native.py"),
            "protocol_sha256":file_hash(HERE/"host-session.py")})
        path.write_bytes(canonical(binding))
        return executable

    def execute_host(self, executable, ssa, identifier, inputs, mode=None, timeout=60):
        if self.session is not None or not 0 < timeout <= 60: raise ValueError("host session bounds/reentry")
        self.session = Session(ssa,identifier,inputs)
        try:
            # Preserve the original BPF, bwrap mounts, namespace and syscall set.
            self.execute_bytes(executable,b"",mode,timeout)
            return self.last_session
        finally: self.session = None

    def run(self, argv, data=b"", timeout=60, pass_fds=()):
        if self.session is None: return super().run(argv,data,timeout,pass_fds)
        if data: raise ValueError("preloaded host transcript is forbidden")
        session = self.session
        command = [self.tools["prlimit"],"--as=2147483648","--cpu=60","--fsize=4194304","--core=0","--",*map(str,argv)]
        started = time.monotonic()
        stdout = bytearray()
        status, reason, code = "complete", None, None
        with tempfile.TemporaryFile(dir=self.directory) as err, selectors.DefaultSelector() as selector:
            process = subprocess.Popen(command,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=err,bufsize=0,
                env={"LANG":"C","LC_ALL":"C","TMPDIR":str(self.directory)},pass_fds=pass_fds)
            try:
                os.set_blocking(process.stdin.fileno(),False)
                os.set_blocking(process.stdout.fileno(),False)
                selector.register(process.stdout,selectors.EVENT_READ)
                writing, eof = False, False
                while not eof:
                    remaining = started+timeout-time.monotonic()
                    if remaining <= 0: raise subprocess.TimeoutExpired(command,timeout)
                    if session.pending and not writing:
                        selector.register(process.stdin,selectors.EVENT_WRITE)
                        writing = True
                    elif not session.pending and writing:
                        selector.unregister(process.stdin)
                        writing = False
                    if len(session.observations) == len(session.inputs) and not process.stdin.closed:
                        process.stdin.close()
                    for key,_ in selector.select(min(remaining,0.25)):
                        try:
                            if key.fileobj is process.stdout:
                                block = os.read(process.stdout.fileno(),min(IO_CHUNK,4194305-len(stdout)))
                                if not block:
                                    eof = True
                                    break
                                stdout.extend(block)
                                session.feed(block)
                            else:
                                session.sent(os.write(process.stdin.fileno(),session.pending[:IO_CHUNK]))
                        except BlockingIOError: continue
                if not process.stdin.closed: process.stdin.close()
                code = process.wait(timeout=max(0.001,started+timeout-time.monotonic()))
                session.finish(code)
            except subprocess.TimeoutExpired:
                status, reason = "timeout", "host wall deadline"
            except (ValueError,OSError) as error:
                status = "request_limit" if session.rejected_request is not None else "protocol_rejected"
                reason = str(error)
            finally:
                if process.poll() is None: process.kill()
                code = process.wait(timeout=5)
                process.stdin.close()
                process.stdout.close()
            err.seek(0)
            stderr = err.read(4194305)
        if len(stderr) > 4194304:
            status, reason = "protocol_rejected", "host stderr bound"
        stdout = bytes(stdout)
        prefix = self.directory/f"host-session-{len(self.commands):05}"
        prefix.with_suffix(".stdout").write_bytes(stdout)
        prefix.with_suffix(".stderr").write_bytes(stderr)
        report = {"status":status,"reason":reason,"exit":code,"observations":session.observations,
            "serviced_prefix":session.events,"rejected_request":session.rejected_request,
            "inputs":session.inputs,"stdout_path":str(prefix.with_suffix(".stdout")),"stdout_sha256":sha256(stdout),
            "stderr_path":str(prefix.with_suffix(".stderr")),"stderr_sha256":sha256(stderr),
            "pending_response_bytes":len(session.pending) if session.pending_event is not None else 0}
        prefix.with_suffix(".json").write_bytes(canonical(report))
        self.commands.append({"argv":command,"input_sha256":sha256(canonical(session.inputs)),"exit":code,
            "stdout_sha256":sha256(stdout),"stderr_sha256":sha256(stderr),"host_status":status,
            "host_report":str(prefix.with_suffix(".json")),"host_report_sha256":file_hash(prefix.with_suffix(".json")),
            "elapsed_seconds":time.monotonic()-started})
        (self.directory/"commands.json").write_bytes(canonical(self.commands))
        self.last_session = report
        return code,stdout,stderr
