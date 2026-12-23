"""Typed execution experiment over compiler-generated, independently validated bytes.

This is not yet the complete raw Component admission/containment implementation.
Reuse the bounded serial invocation policy from the Core host.
"""
import re

from native_runtime import CoreInvocation, wasmtime
from trace_host import CAPABILITY, OPERATION, HostFailure, TraceHost

WT = wasmtime()
from wasmtime.component import Bool, Component, ComponentInstanceType, FuncType, Linker, Record, RecordType, ResultType, S64, U8  # noqa: E402


class ComponentInvocation(CoreInvocation):
    def __init__(self, engine, artifact, grants):
        self.engine = engine
        self.module = Component(engine, bytes(artifact['wasm']))
        imports = self.module.type.imports(engine)
        self.signed_profile = re.fullmatch(
            r'anvl:artifact-h[0-9a-f]{64}/entry@0\.2\.0', artifact['export_name']) is not None
        if self.signed_profile and (imports or grants):
            raise HostFailure('signed Component imports and grants are unsupported')
        self.host = None
        if imports:
            if set(imports) != {CAPABILITY} or not isinstance(imports[CAPABILITY], ComponentInstanceType):
                raise HostFailure('unknown Component import')
            interface = imports[CAPABILITY].exports(engine)
            if set(interface) != {OPERATION} or not isinstance(interface[OPERATION], FuncType):
                raise HostFailure('unknown Component host operation')
            echo = interface[OPERATION]
            if echo.params != [('value', U8())] or echo.result != U8():
                raise HostFailure('incorrect typed echo signature')
            self.host = TraceHost(grants)
        elif set(grants):
            raise HostFailure('unused grant')
        if set(self.module.type.exports(engine)) != {artifact['export_name']}:
            raise HostFailure('incorrect Component export')
        self.store = WT.Store(engine)
        self.store.set_limits(memory_size=65536, table_elements=0, instances=4, tables=0, memories=1)
        self.store.set_fuel(1_000_000)
        self.store.set_epoch_deadline(1)
        self.linker = Linker(engine)
        if self.host:
            with self.linker.root() as root:
                with root.add_instance(CAPABILITY) as instance:
                    instance.add_func(OPERATION, lambda _store, value: self.host.echo(value))
        self.instance = self.linker.instantiate(self.store, self.module)
        interface_index = self.module.get_export_index(artifact['export_name'])
        if interface_index is None:
            raise HostFailure('missing entry interface')
        with interface_index:
            function_index = self.module.get_export_index('invoke', interface_index)
            if function_index is None:
                raise HostFailure('missing invoke')
            with function_index:
                self.run = self.instance.get_func(self.store, function_index)
        if self.run is None:
            raise HostFailure('incorrect invoke kind')
        signature = self.run.type(self.store)
        self.parameter_types = [ty for _, ty in signature.params]
        allowed = (S64, Bool) if self.signed_profile else (U8, Bool)
        if any(not isinstance(ty, allowed) for ty in self.parameter_types):
            raise HostFailure('unsupported foreign argument type')
        fields = signature.result.fields if isinstance(signature.result, RecordType) else []
        outcome = fields[0][1] if fields and fields[0][0] == 'outcome' else None
        returned = outcome.ok if isinstance(outcome, ResultType) else None
        if self.signed_profile:
            if (len(self.parameter_types) > 16 or len(fields) != 1
                    or not isinstance(returned, allowed)
                    or not any(isinstance(ty, S64) for ty in [*self.parameter_types, returned])):
                raise HostFailure('unsupported signed Component signature')
        elif isinstance(returned, S64):
            raise HostFailure('unsupported foreign result type')
        self.deadline_ticks = 1
        self.cancelled = False
        self.revoked = False
        self.active = False
        self.failed = False

    def invoke(self, arguments):
        if self.failed:
            raise HostFailure('failed Component instance; create a fresh instance')
        if len(arguments) != len(self.parameter_types):
            raise HostFailure('wrong foreign argument arity')
        for argument, ty in zip(arguments, self.parameter_types):
            if isinstance(ty, U8):
                if type(argument) is not int or not 0 <= argument <= 255:
                    raise HostFailure('invalid foreign u8')
            elif isinstance(ty, S64):
                if type(argument) is not int or not -(1 << 63) <= argument < (1 << 63):
                    raise HostFailure('invalid foreign i64')
            elif type(argument) is not bool:
                raise HostFailure('invalid foreign bool')
        try:
            return super().invoke(arguments)
        except BaseException:
            # A runtime/host failure is not an ANVL panic, and prior effects are
            # not rolled back. Never rely on reuse of a partially failed instance.
            self.failed = True
            raise

    def close(self):
        if self.active:
            raise HostFailure('cannot close active invocation')
        self.store.close()
        self.linker.close()
        self.module.close()


def observation(row, invocation, result):
    entry = next(definition for definition in row['program']['definitions'] if definition['id'] == row['program']['entry'])
    types = [parameter['type'] for parameter in entry['parameters'] if parameter['mode'] == 'inout']
    if not isinstance(result, Record) or set(vars(result)) != {'outcome', *[f'updated{i}' for i in range(len(types))]}:
        raise HostFailure('invalid typed observation record')
    def scalar(value, ty):
        if ty == 'bool' and type(value) is bool:
            return {'kind': 'bool', 'value': value}
        if ty == 'u8' and type(value) is int and 0 <= value <= 255:
            return {'kind': 'unsigned', 'width': 'u8', 'value': value}
        if (ty == 'i64' and invocation.signed_profile and type(value) is int
                and -(1 << 63) <= value < (1 << 63)):
            return {'kind': 'signed', 'width': 'i64', 'value': value}
        raise HostFailure('invalid typed scalar')
    if isinstance(result.outcome, Record):
        panic = result.outcome
        if set(vars(panic)) != {'definition', 'owner', 'ordinal', 'payload'}:
            raise HostFailure('invalid typed panic')
        def digest(record):
            if not isinstance(record, Record) or set(vars(record)) != {'a', 'b', 'c', 'd'}:
                raise HostFailure('invalid typed digest')
            return b''.join(getattr(record, name).to_bytes(8, 'little') for name in ['a', 'b', 'c', 'd']).hex()
        definition, owner = digest(panic.definition), digest(panic.owner)
        # The existing independent projection has one owner identity. Require the
        # actual second digest to match it, never silently discard that field.
        if owner != definition:
            raise HostFailure('panic node owner mismatch')
        payload = {'overflow': 'Overflow', 'divide-by-zero': 'DivideByZero'}.get(panic.payload)
        if payload is None:
            raise HostFailure('unknown typed panic payload')
        outcome = {'panic': {'definition': definition, 'node_ordinal': panic.ordinal, 'payload': payload}}
    else:
        outcome = {'return': scalar(result.outcome, entry['result_type'])}
    return {'schema': 'anvl-m1f-observation/1', 'id': row['id'], 'status': 'complete',
            'outcome': outcome, 'limit': None, 'invalid': None,
            'host_events': invocation.host.events() if invocation.host else [], 'allocation_events': [],
            'inout_outputs': [scalar(getattr(result, f'updated{i}'), ty) for i, ty in enumerate(types)]}
