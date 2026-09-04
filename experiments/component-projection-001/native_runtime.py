"""Pinned native test execution of compiler-generated Core modules.

Not raw hostile-Component admission, a public embedding API, or OS isolation.
Only synchronous serial invocations are supported. No WASI is linked. The
generated-byte independent validation remains a prerequisite, not replaced by
the small engine-interface checks here.
"""
import functools
import hashlib
import pathlib
import sys
import tarfile
import threading
import uuid

from trace_host import CAPABILITY, OPERATION, HostFailure, TraceHost

ROOT = pathlib.Path(__file__).resolve().parents[2]
CACHE = ROOT / 'target/m2-component-host-tools'
PACKAGE = CACHE / 'wasmtime-48.0.0'
NATIVE = {
    'win32': ('win32-x86_64/_wasmtime.dll', '2faa3185203371cf277add09915ca489a269d5c26d06dab74b70ad8c7f0e0300'),
    'linux': ('linux-x86_64/_libwasmtime.so', '145b20e05f9fd4f2f9f05e1769a8df0857e3bac18b34f2ad58f8da4a248115c9'),
}


@functools.lru_cache(maxsize=1)
def wasmtime():
    archive = CACHE / 'wasmtime-py-48.0.0.tar.gz'
    if hashlib.sha256(archive.read_bytes()).hexdigest() != 'dba27d59209fac703e7d5753af78c2af2c1cd1ed735f520ec76dc31c60a05815':
        raise HostFailure('incorrect Python source archive')
    with tarfile.open(archive) as source:
        expected = {}
        prefix = 'wasmtime-48.0.0/wasmtime/'
        for member in source.getmembers():
            if member.name.startswith(prefix) and member.name.endswith('.py'):
                expected[member.name[len('wasmtime-48.0.0/'):]] = source.extractfile(member).read()
    actual = {path.relative_to(PACKAGE).as_posix(): path.read_bytes()
              for path in (PACKAGE / 'wasmtime').rglob('*.py')}
    if not expected or actual != expected:
        raise HostFailure('modified or incomplete Python binding')
    native_path, digest = NATIVE[sys.platform]
    if hashlib.sha256((PACKAGE / 'wasmtime' / native_path).read_bytes()).hexdigest() != digest:
        raise HostFailure('incorrect native Wasmtime 48.0.1 library')
    # Do not let an unchecked cached .pyc bypass the verified source bytes.
    sys.pycache_prefix = str(CACHE / ('unused-pycache-' + uuid.uuid4().hex))
    if pathlib.Path(sys.pycache_prefix).exists():
        raise HostFailure('unexpected bytecode cache')
    sys.dont_write_bytecode = True
    sys.path.insert(0, str(PACKAGE))
    import wasmtime as wt
    if pathlib.Path(wt.__file__).resolve() != (PACKAGE / 'wasmtime/__init__.py').resolve():
        raise HostFailure('unexpected already-loaded Wasmtime binding')
    return wt


def engine(*, component=False):
    wt = wasmtime()
    config = wt.Config()
    for name in ['wasm_threads', 'wasm_tail_call', 'wasm_reference_types', 'wasm_simd',
                 'wasm_relaxed_simd', 'wasm_bulk_memory', 'wasm_multi_value', 'wasm_multi_memory',
                 'wasm_memory64', 'wasm_component_model', 'wasm_component_model_map',
                 'wasm_exceptions', 'wasm_function_references', 'wasm_gc', 'wasm_wide_arithmetic',
                 'wasm_custom_page_sizes', 'wasm_stack_switching', 'shared_memory']:
        setattr(config, name, False)
    config.wasm_component_model = component
    config.consume_fuel = True
    config.epoch_interruption = True
    config.parallel_compilation = False
    config.max_wasm_stack = 512 * 1024
    config.memory_reservation = 65536
    config.memory_reservation_for_growth = 0
    config.memory_guard_size = 65536
    config.memory_may_move = False
    return wt.Engine(config)


class CoreInvocation:
    def __init__(self, engine, source, grants):
        wt = wasmtime()
        self.engine = engine
        self.module = wt.Module(engine, source)
        imports = self.module.imports
        if len(imports) > 1:
            raise HostFailure('extra imports')
        self.host = None
        if imports:
            imported = imports[0]
            if imported.module != CAPABILITY or imported.name != OPERATION or not isinstance(imported.type, wt.FuncType):
                raise HostFailure('unknown import')
            if imported.type.params != [wt.ValType.i32()] or imported.type.results != [wt.ValType.i32()]:
                raise HostFailure('incorrect echo signature')
            # The grant comes only from this host argument, never the guest/corpus.
            self.host = TraceHost(grants)
        elif set(grants):
            raise HostFailure('unused grant')
        exports = {export.name: export.type for export in self.module.exports}
        if set(exports) != {'anvl_component_core_v1', 'anvl_component_memory_v1'}:
            raise HostFailure('incorrect Core interface')
        memory = exports['anvl_component_memory_v1']
        if not isinstance(memory, wt.MemoryType) or memory.limits.min != 1 or memory.limits.max != 1 or memory.is_64 or memory.is_shared:
            raise HostFailure('incorrect fixed memory')
        self.store = wt.Store(engine)
        self.store.set_limits(memory_size=65536, table_elements=0, instances=1, tables=0, memories=1)
        # Instantiation also gets bounded fuel/epoch. Generated semantic Cores have
        # no start function; arbitrary starts are not admitted by this test runner.
        self.store.set_fuel(1_000_000)
        self.store.set_epoch_deadline(1)
        functions = []
        if self.host:
            functions.append(wt.Func(self.store, wt.FuncType([wt.ValType.i32()], [wt.ValType.i32()]),
                                     lambda value: self.host.echo(value)))
        self.instance = wt.Instance(self.store, self.module, functions)
        exports = self.instance.exports(self.store)
        self.run = exports['anvl_component_core_v1']
        self.memory = exports['anvl_component_memory_v1']
        self.deadline_ticks = 1
        self.cancelled = False
        self.revoked = False
        self.active = False

    def host_active(self):
        return self.active or bool(self.host and self.host.active)

    def close(self):
        if self.active:
            raise HostFailure('cannot close active invocation')
        self.store.close()
        self.module.close()

    def cancel(self):
        self.cancelled = True
        if self.host:
            self.host.cancel()
        self.engine.increment_epoch()

    def revoke(self):
        self.revoked = True
        if self.host:
            self.host.revoke()
        self.engine.increment_epoch()

    def invoke(self, arguments):
        if self.active or self.cancelled or self.revoked:
            raise HostFailure('reentry, cancelled, or revoked invocation')
        self.store.set_fuel(1_000_000)
        self.store.set_epoch_deadline(self.deadline_ticks)
        if self.host:
            self.host.begin()
        self.active = True
        timer = threading.Timer(1.0, self.engine.increment_epoch)
        timer.daemon = True
        timer.start()
        try:
            return self.run(self.store, *arguments)
        finally:
            timer.cancel()
            timer.join()
            self.active = False
            if self.host:
                self.host.finish()
