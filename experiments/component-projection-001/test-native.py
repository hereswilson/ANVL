"""Engine boundary tests; these WAT probes are not ANVL source coverage."""
import unittest

from native_runtime import CoreInvocation, engine, wasmtime
from trace_host import CAPABILITY, HostFailure

WT = wasmtime()


def module(body, imports=''):
    return WT.wat2wasm(f'''(module {imports}
        (memory (export "anvl_component_memory_v1") 1 1)
        (func (export "anvl_component_core_v1") (result i64) {body}))''')


class NativeBoundary(unittest.TestCase):
    def setUp(self):
        self.invocations = []

    def create(self, source, grants):
        native_engine = engine()
        try:
            invocation = CoreInvocation(native_engine, source, grants)
        except Exception:
            native_engine.close()
            raise
        self.invocations.append(invocation)
        return invocation

    def tearDown(self):
        for invocation in self.invocations:
            invocation.close()
            invocation.engine.close()

    def test_exact_grant_before_link(self):
        source = module('i32.const 7 call 0 i64.extend_i32_u',
                        f'(import "{CAPABILITY}" "echo" (func (param i32) (result i32)))')
        for grants in [[], ['wasi:filesystem'], [CAPABILITY + '#echo']]:
            with self.assertRaises(HostFailure):
                self.create(source, grants)
        invocation = self.create(source, [CAPABILITY])
        self.assertEqual(invocation.invoke([]), 7)
        self.assertEqual(invocation.host.events()[0]['response']['value'], 7)

    def test_unknown_import_and_wrong_signature_are_rejected(self):
        for namespace, signature in [('clock', '(param i32) (result i32)'),
                                     (CAPABILITY, '(param i64) (result i64)')]:
            source = module('i64.const 0', f'(import "{namespace}" "echo" (func {signature}))')
            with self.assertRaises(HostFailure):
                self.create(source, [CAPABILITY])

    def test_fuel_and_guest_trap_remain_runtime_failures(self):
        for body in ['unreachable', 'loop br 0 end i64.const 0']:
            invocation = self.create(module(body), [])
            with self.assertRaises(WT.Trap):
                invocation.invoke([])
            self.assertFalse(invocation.host_active())

    def test_permission_revoked_and_cancelled_before_execution(self):
        source = module('i32.const 7 call 0 i64.extend_i32_u',
                        f'(import "{CAPABILITY}" "echo" (func (param i32) (result i32)))')
        for action in ['revoke', 'cancel']:
            invocation = self.create(source, [CAPABILITY])
            getattr(invocation, action)()
            with self.assertRaises(HostFailure):
                invocation.invoke([])
            self.assertEqual(invocation.host.events(), [])

    def test_epoch_deadline_interrupts_even_without_host_calls(self):
        invocation = self.create(module('loop br 0 end i64.const 0'), [])
        # Deterministic expired-epoch test, in addition to the real timer per invocation.
        invocation.deadline_ticks = 0
        with self.assertRaises(WT.Trap) as raised:
            invocation.invoke([])
        self.assertEqual(raised.exception.trap_code, WT.TrapCode.INTERRUPT)

    def test_fixed_memory_rejects_growth(self):
        invocation = self.create(module('i64.const 7'), [])
        self.assertEqual(invocation.invoke([]), 7)
        self.assertEqual(invocation.memory.data_len(invocation.store), 65536)
        with self.assertRaises(WT.WasmtimeError):
            invocation.memory.grow(invocation.store, 1)


if __name__ == '__main__':
    unittest.main()
