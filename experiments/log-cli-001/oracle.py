"""Batch fixture oracle, intentionally not the streaming production implementation.

Uses Python's parser independently of the future ANVL parser. Entire fixture bytes
and decoded objects are retained: do not use this oracle for streaming memory claims.
"""
import json
import re

LEVELS = ("debug", "info", "warn", "error")


class LogError(ValueError):
    def __init__(self, category, line):
        self.category, self.line = category, line
        super().__init__(f"{category} at line {line}")


class IntegerToken(str):
    pass


class FractionToken(str):
    pass


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("duplicate key")
        result[key] = value
    return result


def reject_constant(value):
    raise ValueError("non-JSON numeric constant")


def check_depth(text, maximum, line):
    depth, quoted, escaped = 0, False, False
    for char in text:
        if quoted:
            if escaped:
                escaped = False
            elif char == "\\":
                escaped = True
            elif char == '"':
                quoted = False
        elif char == '"':
            quoted = True
        elif char in "[{":
            depth += 1
            if depth > maximum:
                raise LogError("depth_limit", line)
        elif char in "]}":
            depth -= 1


def check_unicode(value, line):
    if isinstance(value, str):
        if any(0xD800 <= ord(char) <= 0xDFFF for char in value):
            raise LogError("unicode", line)
    elif isinstance(value, dict):
        for key, item in value.items():
            check_unicode(key, line)
            check_unicode(item, line)
    elif isinstance(value, list):
        for item in value:
            check_unicode(item, line)


def analyze(data, *, service=None, min_level="debug", max_line=65536,
            max_depth=32, max_groups=4096, max_service=256,
            counter_max=(1 << 64)-1):
    """Return ordered summary rows or a categorized first-line failure.

    Smaller limits/counter_max are test seams, not a production CLI API.
    """
    limits = (max_line, max_depth, max_groups, max_service, counter_max)
    ceilings = (65536, 32, 4096, 256, (1 << 64)-1)
    if (any(type(value) is not int or not 1 <= value <= ceiling
            for value, ceiling in zip(limits, ceilings))
            or min_level not in LEVELS or (service is not None and
            (type(service) is not str or not service))):
        raise LogError("invocation", 0)
    if service is not None:
        check_unicode(service, 0)
    groups = {}
    lines = data.split(b"\n")
    if lines[-1] == b"":
        lines.pop()
    for number, raw in enumerate(lines, 1):
        # CR is a terminator only immediately before an actual LF.
        terminated = number < len(lines) or data.endswith(b"\n")
        if terminated and raw.endswith(b"\r"):
            raw = raw[:-1]
        if len(raw) > max_line:
            raise LogError("line_limit", number)
        try:
            text = raw.decode("utf-8")
        except UnicodeDecodeError:
            raise LogError("encoding", number) from None
        if text.startswith("\ufeff"):
            raise LogError("encoding", number)
        if "\r" in text:
            raise LogError("framing", number)
        check_depth(text, max_depth, number)
        try:
            value = json.loads(text, parse_int=IntegerToken, parse_float=FractionToken,
                               parse_constant=reject_constant,
                               object_pairs_hook=unique_object)
        except (ValueError, RecursionError):
            raise LogError("json", number) from None
        check_unicode(value, number)
        if type(value) is not dict:
            raise LogError("record", number)
        name, level, duration = (value.get(key) for key in
                                 ("service", "level", "duration_ms"))
        if (type(name) is not str or not name or type(level) is not str
                or level not in LEVELS or type(duration) is not IntegerToken
                or not re.fullmatch(r"0|[1-9][0-9]{0,9}", duration)
                or int(duration) > 4294967295):
            raise LogError("record", number)
        if len(name.encode("utf-8")) > max_service:
            raise LogError("service_limit", number)
        if ((service is not None and name != service)
                or LEVELS.index(level) < LEVELS.index(min_level)):
            continue
        if name not in groups:
            if len(groups) >= max_groups:
                raise LogError("group_limit", number)
            groups[name] = [0, 0, 0]
        count, total, maximum = groups[name]
        amount = int(duration)
        if count == counter_max or amount > counter_max-total:
            raise LogError("overflow", number)
        groups[name] = [count+1, total+amount, max(maximum, amount)]
    return [dict(service=name, count=groups[name][0],
                 duration_sum_ms=groups[name][1], duration_max_ms=groups[name][2])
            for name in sorted(groups, key=lambda name: name.encode("utf-8"))]


def render(groups, *, human=False):
    if not human:
        return (json.dumps({"groups": groups}, ensure_ascii=False,
                           separators=(",", ":")) + "\n").encode("utf-8")
    rows = ["service\tcount\tduration_sum_ms\tduration_max_ms"]
    for group in groups:
        rows.append("\t".join([json.dumps(group["service"], ensure_ascii=True),
                               str(group["count"]), str(group["duration_sum_ms"]),
                               str(group["duration_max_ms"])]))
    return ("\n".join(rows) + "\n").encode("ascii")
