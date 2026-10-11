"""Bounded test-fixture model of Decision 0046, NOT an application or host adapter.

Callbacks exchange used byte prefixes instead of the production padded records.
Boolean admission inputs model already-verified authority; they do not authenticate
bindings. Real identity/layout/containment checks remain LOG-004 obligations.
Read fixtures retain all bytes and therefore cannot establish streaming memory use.
"""
import re

from oracle import LEVELS, LogError


class ContractViolation(ValueError):
    pass


def parse_args(args):
    """Pure invocation expectations; never opens the returned input path."""
    def invalid():
        raise LogError("invocation", 0)

    for arg in args:
        if type(arg) is not str or "\0" in arg:
            invalid()
        try:
            arg.encode("utf-8")
        except UnicodeError:
            invalid()
    options, style, seen = {}, "json", set()
    limits = {"--max-line-bytes": ("max_line", 65536),
              "--max-depth": ("max_depth", 32),
              "--max-groups": ("max_groups", 4096),
              "--max-service-bytes": ("max_service", 256)}
    index = 0
    while index < len(args) and args[index] != "--":
        option = args[index]
        if option in seen or index + 1 >= len(args):
            invalid()
        seen.add(option)
        value = args[index + 1]
        if option in limits:
            key, ceiling = limits[option]
            digits = value.lstrip("0")
            if (not re.fullmatch(r"[0-9]+", value) or not 1 <= len(digits) <= 5
                    or not 1 <= int(digits) <= ceiling):
                invalid()
            options[key] = int(digits)
        elif option == "--format" and value in ("json", "table"):
            style = value
        elif option == "--service" and value:
            options["service"] = value
        elif option == "--min-level" and value in LEVELS:
            options["min_level"] = value
        else:
            invalid()
        index += 2
    if index + 2 != len(args) or args[index] != "--" or not args[index + 1]:
        invalid()
    return args[index + 1], style, options


def error_result(error):
    codes = {"encoding": 2, "framing": 2, "json": 2, "unicode": 2, "record": 2,
             "invocation": 3, "io": 4, "line_limit": 5, "depth_limit": 5,
             "service_limit": 5, "group_limit": 5, "overflow": 5}
    if (error.category not in codes or type(error.line) is not int
            or not 0 <= error.line <= (1 << 64) - 1):
        raise ContractViolation("invalid diagnostic")
    return codes[error.category], f"anvl-log: {error.category} line={error.line}\n".encode("ascii")


def admit(grant, io_effect, binding_valid):
    if grant is not True or io_effect is not True or binding_valid is not True:
        raise ContractViolation("fixture admission rejected")


def read_fixture(read, *, grant=True, io_effect=True, binding_valid=True):
    admit(grant, io_effect, binding_valid)
    data = bytearray()
    # Test-only ceiling prevents malformed fixtures from growing without bound.
    for _ in range(256):
        response = read(4096)
        if isinstance(response, OSError):
            raise response
        if response is None:
            return bytes(data)
        if type(response) is not bytes or not 1 <= len(response) <= 4096:
            raise ContractViolation("impossible read response")
        data.extend(response)
    raise ContractViolation("fixture event ceiling")


def write_fixture(data, write, flush, *, grant=True, io_effect=True, binding_valid=True):
    admit(grant, io_effect, binding_valid)
    if type(data) is not bytes or len(data) > 65536:
        raise ContractViolation("fixture report ceiling")
    offset = 0
    while offset < len(data):
        chunk = data[offset:offset + 4096]
        count = write(1, chunk)
        if isinstance(count, OSError):
            raise count
        if type(count) is not int or not 1 <= count <= len(chunk):
            raise ContractViolation("impossible write response")
        offset += count
    result = flush(1)
    if isinstance(result, OSError):
        raise result
    if result is not None:
        raise ContractViolation("impossible flush response")
