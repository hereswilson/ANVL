"""Actual compiler-produced Component tests, not the earlier handwritten probe."""
import json
import pathlib
import sys
import unittest

from component_runtime import ComponentInvocation, observation
from native_runtime import engine, wasmtime
from trace_host import HostFailure

ROWS = json.loads(pathlib.Path(sys.argv.pop(1)).read_bytes())
BOUNDARY = json.loads(pathlib.Path(sys.argv.pop(1)).read_bytes())


class TypedComponent(unittest.TestCase):
    def test_independently_recomputed_resources_are_complete_and_bounded(self):
        rows = [row for row in [*ROWS, *BOUNDARY] if 'component' in row]
        self.assertTrue(rows)
        for row in rows:
            with self.subTest(case=row['id']):
                component = row['component']
                resources = component['resources']
                self.assertEqual(resources['component_bytes'], len(component['wasm']))
                self.assertEqual(resources['core_modules'], 2)
                self.assertLessEqual(resources['core_functions'], 256)
                self.assertLessEqual(resources['function_locals'], 4096)
                self.assertLessEqual(resources['function_operators'], 100_000)
                self.assertLessEqual(resources['control_depth'], 64)
                self.assertLessEqual(resources['operand_stack'], 4096)
                self.assertEqual(resources['memory_pages'], 1)
                self.assertEqual(resources['core_instances'], 2)
                self.assertEqual(resources['tables'], 0)
                self.assertEqual(resources['handles'], 0)
                self.assertEqual(resources['start_functions'], 0)

    def test_flat_and_indirect_arguments_preserve_normal_and_panic_updates(self):
        native = engine(component=True)
        rows = [row for row in BOUNDARY if 'component' in row]
        expected = {f'arguments-{count}-32-{panic}' for count in (16, 17, 128) for panic in ('false', 'true')}
        self.assertEqual({row['id'] for row in rows}, expected)
        try:
            for row in rows:
                with self.subTest(case=row['id']):
                    invocation = ComponentInvocation(native, row['component'], [])
                    try:
                        for _ in range(2):
                            result = invocation.invoke([argument['value'] for argument in row['program']['arguments']])
                            self.assertEqual(observation(row, invocation, result), row['expected'])
                    finally:
                        invocation.close()
        finally:
            native.close()

    def test_invalid_core_inout_values_trap_before_canonical_narrowing(self):
        native = engine(component=True)
        row = next(row for row in ROWS if row['id'] == 'mixed-32')
        try:
            mutants = row['component']['invalid_inout_mutants']
            self.assertEqual({item['name'] for item in mutants}, {'negative-u8', 'too-wide-u8', 'invalid-bool'})
            for mutant in mutants:
                with self.subTest(mutant=mutant['name']):
                    artifact = dict(row['component'], wasm=mutant['wasm'])
                    invocation = ComponentInvocation(native, artifact, [])
                    try:
                        with self.assertRaises(wasmtime().WasmtimeError):
                            invocation.invoke([argument['value'] for argument in row['program']['arguments']])
                        with self.assertRaisesRegex(HostFailure, 'failed Component instance'):
                            invocation.invoke([argument['value'] for argument in row['program']['arguments']])
                    finally:
                        invocation.close()
        finally:
            native.close()

    def test_real_source_full_observations_and_repeated_calls(self):
        native = engine(component=True)
        try:
            selected = {'nested-32-0', 'panic-32-10', 'mixed-32', 'local-32', 'bool-call-32', 'read-call-32'}
            rows = [row for row in ROWS if row['id'] in selected]
            self.assertEqual({row['id'] for row in rows}, selected)
            for row in rows:
                invocation = ComponentInvocation(native, row['component'], [])
                try:
                    for _ in range(2):
                        result = invocation.invoke([argument['value'] for argument in row['program']['arguments']])
                        self.assertEqual(observation(row, invocation, result), row['expected'])
                finally:
                    invocation.close()
        finally:
            native.close()

    def test_foreign_scalar_arguments_are_not_silently_coerced(self):
        native = engine(component=True)
        row = next(row for row in ROWS if row['id'] == 'nested-32-0')
        invocation = ComponentInvocation(native, row['component'], [])
        try:
            for arguments in [[], [1, 2], [-1], [256], [True], [1.0], ['1']]:
                with self.assertRaises(HostFailure):
                    invocation.invoke(arguments)
        finally:
            invocation.close()
            native.close()


if __name__ == '__main__':
    unittest.main()
