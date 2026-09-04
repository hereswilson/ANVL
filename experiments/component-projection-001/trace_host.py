"""Approved echo test capability only; no guest-visible ambient services.

Logical trace records are fixed: ordinal/u64-le, exact UTF-8 capability and
operation, argument/u8, response/u8. This is test-host storage, not a public ABI
or an RSS limit. Events are projected to JSON only outside the guest callback.
"""
import struct
import time

CAPABILITY = 'anvl:test/trace@0.1.0'
OPERATION = 'echo'


class HostFailure(Exception):
    """Host/runtime failure, never an ANVL language panic."""


class TraceHost:
    PREFIX = CAPABILITY.encode('utf8') + OPERATION.encode('utf8')
    RECORD_BYTES = 8 + len(PREFIX) + 2

    def __init__(self, grants, *, requests=128, trace_bytes=16384):
        if set(grants) != {CAPABILITY}:
            raise HostFailure('capability denied')
        if type(requests) is not int or not 0 <= requests <= 128:
            raise HostFailure('invalid request limit')
        if type(trace_bytes) is not int or not 0 <= trace_bytes <= 16384:
            raise HostFailure('invalid trace limit')
        self.request_limit = requests
        self.trace = bytearray(trace_bytes)
        self.count = 0
        self.active = False
        self.revoked = False
        self.cancelled = False
        self.deadline = 0

    def begin(self):
        if self.active:
            raise HostFailure('reentry forbidden')
        if self.revoked or self.cancelled:
            raise HostFailure('permission revoked or invocation cancelled')
        self.count = 0
        self.deadline = time.monotonic() + 1.0
        self.active = True

    def finish(self):
        self.active = False

    def revoke(self):
        self.revoked = True

    def cancel(self):
        self.cancelled = True

    def echo(self, value):
        if not self.active:
            raise HostFailure('no active invocation')
        if self.revoked:
            raise HostFailure('permission revoked')
        if self.cancelled:
            raise HostFailure('cancelled')
        if time.monotonic() >= self.deadline:
            raise HostFailure('deadline exceeded')
        if type(value) is not int or not 0 <= value <= 255:
            raise HostFailure('invalid echo u8')
        if self.count >= self.request_limit:
            raise HostFailure('host requests exhausted')
        start = self.count * self.RECORD_BYTES
        if start + self.RECORD_BYTES > len(self.trace):
            raise HostFailure('host trace exhausted')
        struct.pack_into('<Q', self.trace, start, self.count)
        self.trace[start + 8:start + self.RECORD_BYTES - 2] = self.PREFIX
        self.trace[start + self.RECORD_BYTES - 2] = value
        self.trace[start + self.RECORD_BYTES - 1] = value
        self.count += 1
        return value

    def events(self):
        def byte(value):
            return {'kind': 'unsigned', 'width': 'u8', 'value': value}
        return [{'ordinal': struct.unpack_from('<Q', self.trace, i * self.RECORD_BYTES)[0],
                 'capability': CAPABILITY, 'operation': OPERATION,
                 'arguments': [byte(self.trace[(i + 1) * self.RECORD_BYTES - 2])],
                 'response': byte(self.trace[(i + 1) * self.RECORD_BYTES - 1])}
                for i in range(self.count)]
