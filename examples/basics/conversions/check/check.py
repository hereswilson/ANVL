"""Cross-check the conversion probes against the approved conversion API.

Usage:
    python3 check.py [path-to-anvl] [--no-rust] [--no-anvl] [--values]

The API was approved by the owner on 2026-10-14. Items as numbered in the
decision (the effect rule is C4):

1. T(x), T an integer type, x an integer or char: exact value or panic Overflow.
2. T::checked_from(x) -> Option<T>, T::wrapping_from(x) (low bits),
   T::saturating_from(x) (clamp), from integers.
3. T(f) with f: f32/f64 and T an integer type is a compile error.
4. T::trunc_from / round_from (ties away from zero) / floor_from / ceil_from(f):
   float source, integer target; round, then panic Overflow on NaN, +/-inf or
   a rounded value outside T. They carry `panic`.
5. T::checked_from(f) is exact: Some(n) only if f is finite, has no
   fractional part (-0.0 -> Some(0)) and n fits T.
6. T::saturating_from(f): truncate, clamp, NaN -> 0 (Rust `as`).
7. No wrapping_from from floats, no `as`, no bool conversions, no char(n);
   char::checked_from(n); u32(c); int->float rounds to nearest, ties to even;
   f64->f32 rounds and overflows to infinity.
8. C4 (Decision 0026 V08): a conversion contributes `panic` when its
   source/target pair can fail on a 32-bit or 64-bit target, except when every
   operand is a compile-time constant (literals, named constants, const-safe
   expressions of them; locals are not) and exact constant evaluation proves
   it cannot fail. A failing constant conversion in a body contributes `panic`
   and panics at run time; in a `const` initializer it is K6103.
   checked_from/wrapping_from/saturating_from never carry `panic`.
9. Conversions are allowed in const initializers (CST-002 amended).

Three independent checks, for every probe in the parent folder:

1. Python model. A small evaluator parses each probe's case lines
   (`if COND { mask = mask + BIT_u32; };`), its `let`/`const` bindings and,
   for panic probes, main's tail expression, and evaluates them with the
   approved semantics in plain Python integers and exact rationals (Fraction):
   its own IEEE rounding (ties to even, subnormals, overflow, signed zero) and
   its own named rounding. Every case must hold, and the bits must add up to
   the value in expected.json. Probes 10, 32 and 43 have hand-written mirrors.
2. Rust. The same case lines are transliterated into a Rust program in which
   each conversion is implemented with Rust std: TryFrom for exact/checked
   integers, `as` for wrapping, int->float, f64<->f32 and float saturation,
   f64::trunc/round/floor/ceil plus an exact range check for the named
   roundings, an exact-integer test (fract() == 0.0) for float checked_from,
   char::from_u32 / u8::try_from(char). rustc parses the literals. There is no
   impl for a form the API does not offer (T(f), wrapping_from(f), ...), so
   such a probe line would not compile. Every case must hold and agree with the
   Python model value for value (`--values` prints them). Mirrors are
   hand-written in Rust too. The generated source is check/build/cases.rs.
3. Shims (needs the anvl binary). Each probe is rewritten with every
   conversion call replaced by a stub function that takes the same argument
   type, checks that it receives the claimed value, and returns the answer
   computed in step 1 (or panics Overflow). The stub declares `!{panic}`
   exactly when C4 says the conversion contributes `panic` at that call site
   (pair rule, with the constant exception), so the shim also checks effect
   clauses. Shims are written to check/shims/ and run with today's compiler:
   integer and char probes must print the expected answer; float and u128
   probes must type-check and stop only at the known lowering gaps (float
   literals in function bodies, u128 literals).

Rejection probes: today's first diagnostic is recorded. A rejection whose code
today's compiler already gives (53, 60-68, 50, 51) must match. One that needs
the API must stop today at N2001 (the missing name) or K6101 (a call in a
constant), and its shim must reproduce the intended code (E5001, T3001,
T3003), or, for K6103, a twin with the failing conversion inlined as a failing
constant operation. A fixed version of every rejection must be accepted.

The CLI target is 64-bit (TargetPointerWidth::W64 in
crates/anvl-elaborate/src/bin/anvl.rs), so usize is 64 bits in the model.
"""
from __future__ import annotations

import json
import math
import os
import re
import shutil
import struct
import subprocess
import sys
from fractions import Fraction
from pathlib import Path

HERE = Path(__file__).resolve().parent
PROBES = HERE.parent
SHIMS = HERE / "shims"
BUILD = HERE / "build"
DEFAULT_ANVL = HERE.parents[3] / "target" / "release" / ("anvl.exe" if os.name == "nt" else "anvl")
POINTER_WIDTH = 64  # the CLI's target

# --------------------------------------------------------------------------
# Types and ranges

UNSIGNED = {"u8": 8, "u16": 16, "u32": 32, "u64": 64, "u128": 128}
SIGNED = {"i8": 8, "i16": 16, "i32": 32, "i64": 64, "i128": 128}
INTS = set(UNSIGNED) | set(SIGNED) | {"usize"}
FLOATS = {"f32", "f64"}
NEVER_PANIC = {"checked_from", "wrapping_from", "saturating_from"}
ROUNDINGS = {"trunc_from", "round_from", "floor_from", "ceil_from"}
POLICIES = NEVER_PANIC | ROUNDINGS


def bits(t: str, width: int = POINTER_WIDTH) -> int:
    if t == "usize":
        return width
    return UNSIGNED.get(t) or SIGNED[t]


def int_range(t: str, width: int = POINTER_WIDTH) -> tuple[int, int]:
    n = bits(t, width)
    if t in SIGNED:
        return -(1 << (n - 1)), (1 << (n - 1)) - 1
    return 0, (1 << n) - 1


CHAR_RANGE = (0, 0x10FFFF)


class Panic(Exception):
    def __init__(self, name: str):
        super().__init__(name)
        self.name = name


class Rejected(Exception):
    pass


# --------------------------------------------------------------------------
# IEEE binary rounding with exact rationals (independent of the host FPU)

F32 = (24, -126, 127)
F64 = (53, -1022, 1023)
FMT = {"f32": F32, "f64": F64}


def round_binary(q: Fraction, fmt, negative_zero: bool = False) -> float:
    """Round an exact rational to the nearest binary32/64 value, ties to even,
    with subnormals and overflow to infinity. Returns a Python float, which
    holds every binary32 and binary64 value exactly. An exact zero is +0.0
    unless negative_zero is set (the caller decides the IEEE sign)."""
    p, emin, emax = fmt
    if q == 0:
        return -0.0 if negative_zero else 0.0
    sign = -1.0 if q < 0 else 1.0
    a = abs(q)
    e = a.numerator.bit_length() - a.denominator.bit_length()
    while Fraction(2) ** e > a:
        e -= 1
    while Fraction(2) ** (e + 1) <= a:
        e += 1
    e = max(e, emin)
    quantum = Fraction(2) ** (e - p + 1)
    scaled = a / quantum
    n = scaled.numerator // scaled.denominator
    rest = scaled - n
    if rest > Fraction(1, 2) or (rest == Fraction(1, 2) and n % 2 == 1):
        n += 1
    value = n * quantum
    largest = (2**p - 1) * Fraction(2) ** (emax - p + 1)
    if value > largest:
        return sign * math.inf
    return sign * float(value)  # sign * 0.0 keeps the sign of an underflow


def to_float(t: str, x: float) -> float:
    if math.isnan(x) or math.isinf(x) or x == 0:
        return x  # NaN, infinities and both zeros are representable in either width
    return round_binary(Fraction(x), FMT[t])


def negative(x: float) -> bool:
    return math.copysign(1.0, x) < 0


# --------------------------------------------------------------------------
# Typed values

class V:
    """kind: int | float | char | bool | opt"""

    def __init__(self, kind, ty, value):
        self.kind, self.ty, self.value = kind, ty, value

    def __repr__(self):
        if self.kind == "opt":
            return "None" if self.value is None else f"Some({self.value!r})"
        if self.kind == "char":
            return f"U+{self.value:04X}"
        return f"{self.value!r}_{self.ty}"


def int_v(t, v):
    lo, hi = int_range(t)
    if not lo <= v <= hi:
        raise Panic("Overflow")
    return V("int", t, v)


# --------------------------------------------------------------------------
# The approved conversion semantics (Python model)

def round_half_away(q: Fraction) -> int:
    a = abs(q)
    n = math.floor(a)
    if a - n >= Fraction(1, 2):
        n += 1
    return n if q >= 0 else -n


ROUND = {
    "trunc_from": math.trunc,      # toward zero (exact on Fraction)
    "round_from": round_half_away,  # nearest, ties away from zero
    "floor_from": math.floor,
    "ceil_from": math.ceil,
}


def pair_can_fail(policy: str, src: str, dst: str) -> bool:
    """C4, pair part: whether the source/target pair can fail on a 32-bit or a
    64-bit target (usize is 32 or 64 bits)."""
    if policy in NEVER_PANIC:
        return False
    if policy in ROUNDINGS:
        return True  # float sources: NaN and infinities always fail
    if src in FLOATS and dst in INTS:
        raise Rejected("T(f) from a float is a compile error (item 3)")
    if dst in FLOATS:
        return False  # int->float and f64<->f32 never fail (item 7)
    if src == "char":
        lo, hi = CHAR_RANGE
        dlo, dhi = int_range(dst)
        return not (dlo <= lo and hi <= dhi)
    for width in (32, 64):
        slo, shi = int_range(src, width)
        dlo, dhi = int_range(dst, width)
        if not (dlo <= slo and shi <= dhi):
            return True
    return False


def needs_panic(policy: str, src: str, dst: str, constant: bool, results: list) -> bool:
    """C4: the conversion contributes `panic` when the pair can fail, unless every
    operand is a compile-time constant and exact constant evaluation shows that it
    does not fail. A constant conversion that fails keeps `panic`."""
    if not pair_can_fail(policy, src, dst):
        return False
    if constant:
        return "panic" in results
    return True


def convert(target: str, policy: str, src: V) -> V:
    if src.kind == "bool":
        raise Rejected("no bool conversions (item 7)")
    if target == "char":
        if policy != "checked_from" or src.kind != "int":
            raise Rejected("only char::checked_from(integer) (item 7)")
        n = src.value
        ok = 0 <= n <= 0x10FFFF and not 0xD800 <= n <= 0xDFFF
        return V("opt", "char", V("char", "char", n) if ok else None)
    if target in FLOATS:
        if policy != "exact":
            raise Rejected("float targets only have T(x)")
        if src.kind == "int":
            return V("float", target, round_binary(Fraction(src.value), FMT[target]))
        if src.kind == "float":
            return V("float", target, to_float(target, src.value))
        raise Rejected("char -> float")
    # integer targets
    lo, hi = int_range(target)
    if src.kind == "float":
        x = src.value
        finite = not (math.isnan(x) or math.isinf(x))
        if policy == "exact":
            raise Rejected("T(f) from a float is a compile error (item 3)")
        if policy == "wrapping_from":
            raise Rejected("wrapping_from is not offered for floats (item 7)")
        if policy == "saturating_from":  # item 6
            if math.isnan(x):
                return V("int", target, 0)
            if math.isinf(x):
                return V("int", target, hi if x > 0 else lo)
            return V("int", target, min(max(math.trunc(x), lo), hi))
        if policy == "checked_from":  # item 5: exact
            q = Fraction(x) if finite else None
            ok = q is not None and q.denominator == 1 and lo <= q.numerator <= hi
            return V("opt", target, V("int", target, q.numerator) if ok else None)
        if policy in ROUNDINGS:  # item 4: round, then range-check
            if not finite:
                raise Panic("Overflow")
            n = ROUND[policy](Fraction(x))
            if not lo <= n <= hi:
                raise Panic("Overflow")
            return V("int", target, n)
        raise Rejected(policy)
    if src.kind not in ("int", "char"):
        raise Rejected(f"{src.kind} -> {target}")
    if policy in ROUNDINGS:
        raise Rejected("named roundings take a float source (item 4)")
    if src.kind == "char" and policy != "exact":
        raise Rejected("only T(c) from char")
    v = src.value
    if policy == "exact":
        if not lo <= v <= hi:
            raise Panic("Overflow")
        return V("int", target, v)
    if policy == "checked_from":
        return V("opt", target, V("int", target, v) if lo <= v <= hi else None)
    if policy == "wrapping_from":
        n = bits(target)
        w = v % (1 << n)
        if target in SIGNED and w >= 1 << (n - 1):
            w -= 1 << n
        return V("int", target, w)
    if policy == "saturating_from":
        return V("int", target, min(max(v, lo), hi))
    raise Rejected(policy)


# --------------------------------------------------------------------------
# A small expression evaluator for the probe subset

TOKEN = re.compile(r"""
    (?P<ws>\s+)
  | (?P<float>\d[\d_]*(?:\.\d[\d_]*(?:[eE][+-]?\d+)?|[eE][+-]?\d+)_(?:f32|f64))
  | (?P<int>(?:0x[0-9A-Fa-f_]+|\d[\d_]*)_(?:u8|u16|u32|u64|u128|usize|i8|i16|i32|i64|i128))
  | (?P<char>'(?:\\u\{[0-9A-Fa-f]+\}|[^'\\])')
  | (?P<name>[A-Za-z_][A-Za-z0-9_]*(?:::[A-Za-z_][A-Za-z0-9_]*)?)
  | (?P<op>==|!=|[-+*/~(),|])
""", re.X)

POLICY_ALT = "|".join(sorted(POLICIES))
CALLEE = re.compile(
    r"(?<![A-Za-z0-9_])(u8|u16|u32|u64|u128|usize|i8|i16|i32|i64|i128|f32|f64|char)"
    rf"(?:::({POLICY_ALT}))?(?=\()")


def tokenize(text: str, base: int):
    out, i = [], 0
    while i < len(text):
        m = TOKEN.match(text, i)
        if not m:
            raise SyntaxError(f"cannot tokenize at {text[i:i+20]!r}")
        if m.lastgroup != "ws":
            out.append((m.lastgroup, m.group(), base + i))
        i = m.end()
    return out


def literal(kind: str, text: str) -> V:
    if kind == "int":
        digits, ty = text.rsplit("_", 1)
        digits = digits.replace("_", "")
        v = int(digits, 16) if digits.lower().startswith("0x") else int(digits)
        return int_v(ty, v)  # LIT-002: the non-negative literal must fit
    if kind == "float":
        digits, ty = text.rsplit("_", 1)
        return V("float", ty, round_binary(Fraction(digits.replace("_", "")), FMT[ty]))
    if kind == "char":
        body = text[1:-1]
        cp = int(body[3:-1], 16) if body.startswith("\\u{") else ord(body)
        return V("char", "char", cp)
    raise SyntaxError(text)


def arith(op: str, a: V, b: V) -> V:
    if a.kind != b.kind or a.ty != b.ty:
        raise Rejected(f"mixed operands {a!r} {op} {b!r}")
    if a.kind == "int":
        x, y = a.value, b.value
        if op == "+":
            return int_v(a.ty, x + y)
        if op == "-":
            return int_v(a.ty, x - y)
        if op == "*":
            return int_v(a.ty, x * y)
        if op == "/":
            if y == 0:
                raise Panic("DivideByZero")
            q = abs(x) // abs(y)
            return int_v(a.ty, q if (x >= 0) == (y >= 0) else -q)
        if op == "|":
            return V("int", a.ty, x | y)
    if a.kind == "float":
        x, y = a.value, b.value
        if math.isnan(x) or math.isnan(y):
            return V("float", a.ty, math.nan)
        if op == "/" and y == 0:
            if x == 0:
                return V("float", a.ty, math.nan)
            return V("float", a.ty, -math.inf if negative(x) != negative(y) else math.inf)
        if math.isinf(x) or math.isinf(y):
            r = {"+": x + y, "-": x - y, "*": x * y, "/": x / y}[op]
            return V("float", a.ty, r)
        fx, fy = Fraction(x), Fraction(y)
        r = {"+": lambda: fx + fy, "-": lambda: fx - fy, "*": lambda: fx * fy,
             "/": lambda: fx / fy}[op]()  # y != 0 here for "/"
        # IEEE sign of an exact zero result (round to nearest): * and / give the
        # xor of the signs; x + y gives -0 only for (-0) + (-0); x - y is x + (-y).
        if op in ("*", "/"):
            neg_zero = negative(x) != negative(y)
        elif op == "+":
            neg_zero = negative(x) and negative(y) and x == 0 and y == 0
        else:
            neg_zero = negative(x) and not negative(y) and x == 0 and y == 0
        return V("float", a.ty, round_binary(r, FMT[a.ty], negative_zero=neg_zero))
    raise Rejected(f"{op} on {a.kind}")


def canon(v) -> str:
    if isinstance(v, str):
        return v
    if v.kind == "int" or v.kind == "bool":
        return str(v.value).lower() if v.kind == "bool" else str(v.value)
    if v.kind == "char":
        return "U+%04X" % v.value
    if v.kind == "opt":
        return "None" if v.value is None else f"Some({canon(v.value)})"
    x = v.value
    if math.isnan(x):
        return f"{v.ty}:nan"
    if x == 0:
        return f"{v.ty}:{'-' if negative(x) else '+'}zero"
    if v.ty == "f64":
        return "f64:" + struct.pack(">d", x).hex()
    return "f32:" + struct.pack(">f", x).hex()


def split_top(text: str, sep: str):
    depth = 0
    for i in range(len(text)):
        depth += {"(": 1, ")": -1}.get(text[i], 0)
        if depth == 0 and text.startswith(sep, i):
            return text[:i], text[i + len(sep):]
    return None


def subject(cond: str) -> str:
    """The converted value a case line tests: the left side of ==, or the
    first argument of some_/none_/is_nan_."""
    parts = split_top(cond, " == ")
    if parts:
        return parts[0].strip()
    m = re.match(r"(?:some|none|is_nan)_\w+\((.*)\)$", cond)
    inner = m.group(1)
    parts = split_top(inner, ",")
    return (parts[0] if parts else inner).strip()


def equal(a: V, b: V) -> bool:
    if a.kind != b.kind or a.ty != b.ty:
        raise Rejected(f"== on {a!r} and {b!r}")
    return a.value == b.value  # IEEE: nan != nan, -0.0 == 0.0


class Evaluator:
    def __init__(self, env=None):
        self.env = dict(env or {})
        self.calls = {}  # callee offset -> [callee, policy, src type, [src values], [results]]

    def run(self, text: str, base: int):
        self.toks = tokenize(text, base)
        self.i = 0
        v = self.cmp()
        if self.i != len(self.toks):
            raise SyntaxError(f"trailing tokens in {text!r}")
        return v

    def peek(self):
        return self.toks[self.i] if self.i < len(self.toks) else (None, None, None)

    def take(self, want=None):
        tok = self.peek()
        if want is not None and tok[1] != want:
            raise SyntaxError(f"expected {want}, got {tok}")
        self.i += 1
        return tok

    def cmp(self):
        a = self.add()
        if self.peek()[1] in ("==", "!="):
            op = self.take()[1]
            b = self.add()
            r = equal(a, b)
            return V("bool", "bool", r if op == "==" else not r)
        return a

    def add(self):
        a = self.mul()
        while self.peek()[1] in ("+", "-", "|"):
            op = self.take()[1]
            a = arith(op, a, self.mul())  # left operand is complete first (DYN-001)
        return a

    def mul(self):
        a = self.unary()
        while self.peek()[1] in ("*", "/"):
            op = self.take()[1]
            a = arith(op, a, self.unary())
        return a

    def unary(self):
        if self.peek()[1] == "-":
            self.take()
            v = self.unary()
            if v.kind == "int":
                return int_v(v.ty, -v.value)
            raise Rejected("float unary minus is not used by the probes")
        if self.peek()[1] == "~":
            self.take()
            v = self.unary()
            lo, hi = int_range(v.ty)
            return V("int", v.ty, -v.value - 1 if v.ty in SIGNED else hi - v.value)
        return self.atom()

    def args(self):
        self.take("(")
        out = [self.cmp()]
        while self.peek()[1] == ",":
            self.take()
            out.append(self.cmp())
        self.take(")")
        return out

    def atom(self):
        kind, text, pos = self.take()
        if kind in ("int", "float", "char"):
            return literal(kind, text)
        if text == "(":
            v = self.cmp()
            self.take(")")
            return v
        if kind == "name":
            if self.peek()[1] == "(":
                return self.call(text, pos)
            if text in ("true", "false"):
                return V("bool", "bool", text == "true")
            if text not in self.env:
                raise SyntaxError(f"unknown name {text}")
            return self.env[text]
        raise SyntaxError(f"unexpected {text}")

    def call(self, name, pos):
        head, _, tail = name.partition("::")
        if head in INTS | FLOATS | {"char"} and (not tail or tail in POLICIES):
            policy = tail or "exact"
            [src] = self.args()
            record = self.calls.setdefault(pos, [head, policy, src.ty, [], []])
            record[3].append(src)
            try:
                out = convert(head, policy, src)
            except Panic:
                record[4].append("panic")
                raise
            record[4].append(out)
            return out
        if re.fullmatch(r"some_\w+", name):
            o, want = self.args()
            return V("bool", "bool", o.value is not None and equal(o.value, want))
        if re.fullmatch(r"none_\w+", name):
            [o] = self.args()
            return V("bool", "bool", o.value is None)
        if re.fullmatch(r"is_nan_f(32|64)", name):
            [x] = self.args()
            return V("bool", "bool", math.isnan(x.value))
        raise SyntaxError(f"unknown function {name}")


# --------------------------------------------------------------------------
# Probe parsing

CASE = re.compile(r"^\s*if (?P<cond>.+) \{ mask = mask [+|] (?P<bit>\d+)_u32; \};\s*$")
LET = re.compile(r"^\s*(?P<kw>let|const) (?P<name>[A-Za-z_]\w*)(?:: (?P<ty>[^=]+?))? = (?P<expr>.+);\s*$")


def line_offsets(src: str):
    offs, total = [], 0
    for line in src.splitlines(keepends=True):
        offs.append(total)
        total += len(line)
    return offs


def analyse(src: str):
    """Evaluate bindings and case lines. Returns (cases, evaluator)."""
    ev = Evaluator()
    cases = []
    offs = line_offsets(src)
    for n, line in enumerate(src.splitlines()):
        code = line.split("//")[0] if "'" not in line else line
        m = LET.match(code)
        if m:
            expr = m.group("expr")
            start = offs[n] + line.index(expr, line.index("=") + 1)
            ev.env[m.group("name")] = ev.run(expr, start)
            continue
        m = CASE.match(code)
        if m:
            cond = m.group("cond")
            start = offs[n] + line.index(cond)
            try:
                result = ev.run(cond, start).value
            except Panic as p:
                result = f"panic:{p.name}"
            subj = subject(cond)
            try:
                value = canon(Evaluator(ev.env).run(subj, 0))
            except Panic as p:
                value = f"panic:{p.name}"
            cases.append(dict(line=n + 1, cond=cond, bit=int(m.group("bit")), py=result,
                              subject=subj, value=value))
    return cases, ev


def tail_expression(src: str):
    """main's final expression (panic probes)."""
    lines = src.splitlines()
    end = max(i for i, l in enumerate(lines) if l.strip() == "}")
    for i in range(end - 1, -1, -1):
        if lines[i].strip():
            return i, lines[i].strip()
    raise SyntaxError("no tail expression")


# --------------------------------------------------------------------------
# C4 constant operands: literals, named constants, const-safe expressions of them

def const_names(src: str) -> set:
    return set(re.findall(r"^const (\w+):", src, re.M))


def is_constant(arg: str, names: set) -> bool:
    """Whether a conversion's operand is a compile-time constant (C4): only
    literals, named constants, operators, parentheses and nested conversions.
    A local (let/var/parameter) or any other call makes it non-constant."""
    try:
        toks = tokenize(arg, 0)
    except SyntaxError:
        return False
    for kind, text, _ in toks:
        if kind in ("int", "float", "char", "op"):
            continue
        if kind == "name":
            head, _, tail = text.partition("::")
            if text in names or text in ("true", "false"):
                continue  # a named constant or a bool literal
            if head in INTS | FLOATS | {"char"} and (not tail or tail in POLICIES):
                continue  # a nested conversion of constants is const-safe (item 9)
        return False
    return True


# --------------------------------------------------------------------------
# Probe specifications (what is not visible in the probe text)

def mirror_10():
    xs = [4294967296, 3, 70000, 5]
    total = 0
    for i in range(4):
        k = convert("usize", "exact", V("int", "u32", i)).value
        w = convert("u64", "exact", V("int", "usize", k + 1)).value
        total += xs[k] * w
    return str(total)


def mirror_32():
    log = []

    def note(digit, v):
        log.append(digit)
        return V("int", "u32", v)

    a1 = convert("u64", "exact", note(1, 70000)).value
    a2 = convert("u64", "exact", convert("u16", "wrapping_from", note(2, 70000))).value
    x = convert("u16", "saturating_from", note(3, 70000))
    y = convert("i64", "exact", note(4, 5))
    b = convert("u64", "exact", x).value * 100 + convert("u64", "exact", y).value
    logv = int("".join(map(str, log)))
    return str(logv * 100000000 + a1 + a2 + b)


def mirror_43():
    limit = 255
    five = convert("u8", "exact", V("int", "u32", 5)).value
    top = convert("u8", "exact", V("int", "u32", limit)).value
    # both operands are constants and fit: C4 gives no `panic`, so `!{}` is accepted
    for v in (5, limit):
        if needs_panic("exact", "u32", "u8", True, [convert("u8", "exact", V("int", "u32", v))]):
            raise Rejected("C4 should make u8(constant that fits) effect-free")
    return str(int_v("u8", top - five).value)


MIRRORS = {"10_usize_index_loop.anvl": mirror_10, "32_order_exactly_once.anvl": mirror_32,
           "43_constant_narrowing_in_pure_fn.anvl": mirror_43}

# Hand-written Rust mirrors: (items, expression).
RUST_MIRRORS = {
    "10_usize_index_loop.anvl": ("", r'''{
        let xs = [4294967296_u64, 3_u64, 70000_u64, 5_u64];
        let mut i = 0_u32;
        let mut total = 0_u64;
        while i < 4_u32 {
            let k: usize = Exact::<usize>::exact(i);
            total = total + xs[k] * Exact::<u64>::exact(k + 1_usize);
            i = i + 1_u32;
        }
        total
    }'''),
    "32_order_exactly_once.anvl": (r'''
fn m32_note(log: &mut u64, digit: u64, v: u32) -> u32 { *log = *log * 10_u64 + digit; v }
fn m32_weigh(x: u16, y: i64) -> u64 { Exact::<u64>::exact(x) * 100_u64 + Exact::<u64>::exact(y) }
''', r'''{
        let mut log = 0_u64;
        let a = Exact::<u64>::exact(m32_note(&mut log, 1_u64, 70000_u32))
            + Exact::<u64>::exact(Wrapping::<u16>::wrapping(m32_note(&mut log, 2_u64, 70000_u32)));
        let b = m32_weigh(Saturating::<u16>::saturating(m32_note(&mut log, 3_u64, 70000_u32)),
                          Exact::<i64>::exact(m32_note(&mut log, 4_u64, 5_u32)));
        log * 100000000_u64 + a + b
    }'''),
    "43_constant_narrowing_in_pure_fn.anvl": (r'''
const M43_LIMIT: u32 = 255_u32;
fn m43_five() -> u8 { Exact::<u8>::exact(5_u32) }
fn m43_top() -> u8 { Exact::<u8>::exact(M43_LIMIT) }
''', "m43_top() - m43_five()"),
}

VALUE_CALLS = {
    "10_usize_index_loop.anvl": {
        "usize(i)": ("u32", [0, 1, 2, 3]),
        "u64(k + 1_usize)": ("usize", [1, 2, 3, 4]),
    },
    "32_order_exactly_once.anvl": {
        "u64(note(inout log, 1_u64, 70000_u32))": ("u32", [70000]),
        "u64(u16::wrapping_from(note(inout log, 2_u64, 70000_u32)))": ("u16", [4464]),
        "u16::wrapping_from(note(inout log, 2_u64, 70000_u32))": ("u32", [70000]),
        "u16::saturating_from(note(inout log, 3_u64, 70000_u32))": ("u32", [70000]),
        "i64(note(inout log, 4_u64, 5_u32))": ("u32", [5]),
        "u64(x)": ("u16", [65535]),
        "u64(y)": ("i64", [5]),
    },
    "43_constant_narrowing_in_pure_fn.anvl": {
        "u8(5_u32)": ("u32", [5]),
        "u8(LIMIT)": ("u32", [255]),
    },
}

# Calls the model never reaches (an earlier operand panics first).
EXTRA_CALLS = {
    "31_order_division_panics_first.anvl": {"u8(big)": ("u32", [300])},
}

NAN, INF = math.nan, math.inf

# Rejection probes:
#   fix:   (old text, new text) giving the same program minus the mistake
#   shim:  code the shim of the probe itself must give today (the conversion
#          stubbed), or None when the probe's own code is checked directly
#   orig:  conversions in the probe -> (source type for the stub, values)
#   fixed: conversions in the fixed version -> (source type, values)
#   twin:  "const" for K6103 probes: the failing conversion is inlined as a
#          failing constant operation and must give K6103 today
REJECTS = {
    "40_reject_narrowing_in_pure_fn.anvl": dict(
        fix=("u8 !{} {", "u8 !{panic} {"), shim="E5001",
        orig={"u8(x)": ("u32", [7])}),
    "41_reject_usize_to_u32_in_pure_fn.anvl": dict(
        fix=("u32 !{} {", "u32 !{panic} {"), shim="E5001",
        orig={"u32(n)": ("usize", [7])}),
    "42_reject_u64_to_usize_in_pure_fn.anvl": dict(
        fix=("usize !{} {", "usize !{panic} {"), shim="E5001",
        orig={"usize(n)": ("u64", [7])}),
    "44_reject_float_to_int_in_pure_fn.anvl": dict(
        fix=("i64 !{} {", "i64 !{panic} {"), shim="E5001",
        orig={"i64::trunc_from(x)": ("f64", [2.5])}),
    "45_reject_char_to_u8_in_pure_fn.anvl": dict(
        fix=("u8 !{} {", "u8 !{panic} {"), shim="E5001",
        orig={"u8(c)": ("char", [65])}),
    "46_reject_inferred_panic_in_pure_caller.anvl": dict(
        fix=("u8 !{} {", "u8 !{panic} {"), shim="E5001",
        orig={"u8(x)": ("u32", [7])}),
    "47_reject_const_narrowing_overflow.anvl": dict(
        fix=("u8(256_u32)", "u8(255_u32)"), shim="K6103", twin="const",
        orig={"u8(256_u32)": ("u32", [256])},
        fixed={"u8(255_u32)": ("u32", [255])}),
    "48_reject_const_nan_to_int.anvl": dict(
        fix=("i32::trunc_from(NAN)", "i32::saturating_from(NAN)"), shim="K6103", twin="const",
        orig={"i32::trunc_from(NAN)": ("f64", [NAN])},
        fixed={"i32::saturating_from(NAN)": ("f64", [NAN])}),
    "49_reject_bool_to_u8.anvl": dict(
        fix=("let flag = true;", "let flag = 1_u32;"), shim="T3001",
        orig={"u8(flag)": ("u32", [1])}),
    "50_reject_u8_to_bool.anvl": dict(fix=("bool(n)", "n != 0_u8")),
    "51_reject_char_constructor.anvl": dict(
        fix=("char(n)", "match char::checked_from(n) {\n        Option::Some(c) => c,\n"
             "        Option::None => '?',\n    }"),
        fixed={"char::checked_from(n)": ("u32", [65])}),
    # An f64 argument where only integers are accepted: today's checker gives T3003
    # for an f64 passed to an integer parameter (TYP-002 float/integer conversion).
    # The expected value is T3001, the code the decision suggests for item 3.
    "52_reject_wrapping_from_float.anvl": dict(
        fix=("i32::wrapping_from(x)", "i32::saturating_from(x)"), shim="T3003",
        orig={"i32::wrapping_from(x)": ("i64", [2])},
        fixed={"i32::saturating_from(x)": ("f64", [2.5])}),
    "53_reject_as_cast.anvl": dict(
        fix=("n as u32", "u32(n)"), fixed={"u32(n)": ("usize", [7])}),
    "54_reject_result_not_widened.anvl": dict(
        fix=("u32(small)", "u64(small)"), shim="T3003",
        orig={"u32(small)": ("u8", [5])}, fixed={"u64(small)": ("u8", [5])}),
    "55_reject_float_constructor.anvl": dict(
        fix=("i32(x)", "i32::trunc_from(x)"), shim="T3003",
        orig={"i32(x)": ("i64", [2])}, fixed={"i32::trunc_from(x)": ("f64", [2.5])}),
    "56_reject_round_from_in_pure_fn.anvl": dict(
        fix=("i32 !{} {", "i32 !{panic} {"), shim="E5001",
        orig={"i32::round_from(x)": ("f64", [2.5])}),
    "57_reject_constant_overflow_in_pure_fn.anvl": dict(
        fix=("u8 !{} {", "u8 !{panic} {"), shim="E5001",
        orig={"u8(300_u32)": ("u32", [300])}),
    "58_reject_local_narrowing_in_pure_fn.anvl": dict(
        fix=("u8 !{} {", "u8 !{panic} {"), shim="E5001",
        orig={"u8(n)": ("u32", [5])}),
    "60_reject_implicit_widening_let.anvl": dict(fix=("5_u32", "5_u64")),
    "61_reject_implicit_widening_argument.anvl": dict(fix=("70000_u32", "70000_u64")),
    "62_reject_implicit_mixed_signedness.anvl": dict(fix=("70000_u32", "70000_i64")),
    "63_reject_implicit_int_to_float.anvl": dict(fix=("7_i32", "7.0_f64")),
    "64_reject_implicit_widening_assignment.anvl": dict(fix=("5_u32", "5_u64")),
    "65_reject_implicit_widening_return.anvl": dict(fix=("70000_u32", "70000_u64")),
    "66_reject_float_literal_needs_rounding.anvl": dict(fix=("16777217", "16777216")),
    "67_reject_implicit_char_to_u32.anvl": dict(
        fix=("= c;", "= u32(c);"), fixed={"u32(c)": ("char", [97])}),
    "68_reject_u32_index.anvl": dict(
        fix=("xs[i]", "xs[usize(i)]"), fixed={"usize(i)": ("u32", [2])}),
}

# --------------------------------------------------------------------------
# Shims


def anvl_lit(v: V) -> str:
    if v.kind == "int":
        return f"~{-v.value - 1}_{v.ty}" if v.value < 0 else f"{v.value}_{v.ty}"
    if v.kind == "char":
        return "'\\u{%X}'" % v.value
    if v.kind == "opt":
        return "Option::None" if v.value is None else f"Option::Some({anvl_lit(v.value)})"
    if v.kind == "float":
        x, t = v.value, v.ty
        if math.isnan(x):
            return f"(0.0_{t} / 0.0_{t})"
        if math.isinf(x):
            inf = f"1.0_{t} / 0.0_{t}"
            return f"({inf})" if x > 0 else f"(0.0_{t} - {inf})"
        if x == 0 and negative(x):
            return f"(0.0_{t} * (0.0_{t} - 1.0_{t}))"
        if x < 0:
            return f"(0.0_{t} - {anvl_lit(V('float', t, -x))})"
        if t == "f64":
            s = repr(x)
        else:
            s = next(c for c in ("%.*g" % (p, x) for p in range(1, 12))
                     if round_binary(Fraction(c), F32) == x)
        if "." not in s and "e" not in s:
            s += ".0"
        if "e" in s and "." not in s.split("e")[0]:
            s = s.replace("e", ".0e", 1)
        return f"{s}_{t}"
    raise ValueError(v)


MAX_LIT = {t: f"{int_range(t)[1]}_{t}" for t in INTS}


def find_calls(src: str):
    """Every conversion callee in the source: (offset, callee text, full call text)."""
    out = []
    for m in CALLEE.finditer(src):
        line_start = src.rfind("\n", 0, m.start()) + 1
        if "//" in src[line_start:m.start()]:
            continue
        depth, j = 0, m.end()
        while True:
            depth += {"(": 1, ")": -1}.get(src[j], 0)
            j += 1
            if depth == 0:
                break
        out.append((m.start(), m.group(), src[m.start():j]))
    return out


def failing(head: str) -> str:
    """An expression of type `head` that panics Overflow at run time and is
    K6103 in a constant."""
    return f"{MAX_LIT[head]} + 1_{head}"


def stub(k: int, callee: str, src_ty: str, srcs: list, results: list, constant: bool) -> str:
    head, _, tail = callee.partition("::")
    policy = tail or "exact"
    ret = f"Option<{head}>" if policy == "checked_from" else head
    eff = "!{panic}" if needs_panic(policy, src_ty, head, constant, results) else "!{}"

    def body(r):
        if r == "panic":
            return f"{{ let top = {MAX_LIT[head]}; top + 1_{head} }}"
        return anvl_lit(r)

    def poison(r):
        if r == "panic":
            return f"0_{head}"
        if r.kind == "int":
            return f"({anvl_lit(r)} ^ 1_{head})"
        if r.kind == "opt":
            inner = "'\\u{0}'" if head == "char" else f"0_{head}"
            return f"Option::Some({inner})" if r.value is None else "Option::None"
        return anvl_lit(r)

    pairs = []
    for s, r in zip(srcs, results):
        if not any(s is t or (canon(s) == canon(t)) for t, _ in pairs):
            pairs.append((s, r))
    if src_ty in FLOATS:  # float literals do not lower in bodies today; no argument check
        text = body(pairs[0][1])
        if text.startswith("{"):
            text = text[1:-1].strip()
    else:
        text = poison(pairs[-1][1])
        for s, r in reversed(pairs):
            b = body(r)
            text = f"if x == {anvl_lit(s)} {{ {b[1:-1].strip() if b.startswith('{') else b} }} else {{ {text} }}"
    return f"fn cv{k}(x: {src_ty}) -> {ret} {eff} {{ {text} }}\n"


def make_shim(src: str, calls: dict[int, tuple]) -> str:
    """calls: offset -> (callee, src_ty, [src V], [result V or 'panic'])."""
    found = find_calls(src)
    names = const_names(src)
    stubs, out = [], src
    for k, (pos, callee, full) in reversed(list(enumerate(found))):
        if pos not in calls:
            raise KeyError(f"no source type for call {full!r} at {pos}")
        callee_, src_ty, srcs, results = calls[pos]
        constant = is_constant(full[len(callee) + 1:-1], names)
        stubs.append(stub(k, callee, src_ty, srcs, results, constant))
        out = out[:pos] + f"cv{k}" + out[pos + len(callee):]
    # Constants cannot call functions today: move the constants that call a stub,
    # and those that depend on them, into main as lets (source order).
    consts = re.findall(r"^const (\w+): ([^=]+) = (.+);\n", out, re.M)
    hoist, changed = set(), True
    while changed:
        changed = False
        for n, _, e in consts:
            if n not in hoist and (re.search(r"\bcv\d+\(", e)
                                   or any(re.search(rf"\b{h}\b", e) for h in hoist)):
                hoist.add(n)
                changed = True
    if hoist and "!{panic} {\n" in out and "\nfn main(" in out:
        out = re.sub(r"^const (\w+): [^=]+ = .+;\n",
                     lambda m: "" if m.group(1) in hoist else m.group(0), out, flags=re.M)
        lets = "".join(f"    let {n}: {t} = {e};\n" for n, t, e in consts if n in hoist)
        out = re.sub(r"(\nfn main\(\)[^\n]*\{\n)", lambda m: m.group(1) + lets, out, count=1)
    return out + "\n" + "".join(reversed(stubs))


def const_twin(src: str, calls: dict[int, tuple]) -> str:
    """K6103 twin: each conversion in a constant replaced by its result, or by a
    failing constant operation of the target type when the conversion fails."""
    out = src
    for pos, callee, full in reversed(find_calls(src)):
        head = callee.partition("::")[0]
        _, _, _, results = calls[pos]
        r = results[0]
        text = f"({failing(head)})" if r == "panic" else anvl_lit(r)
        out = out[:pos] + text + out[pos + len(full):]
    return out


def calls_from_table(src: str, table: dict) -> dict:
    calls = {}
    for pos, callee, full in find_calls(src):
        if full not in table:
            raise KeyError(f"call {full!r} missing from table")
        src_ty, values = table[full]
        head, _, tail = callee.partition("::")
        policy = tail or "exact"
        srcs, results = [], []
        for v in values:
            sv = V("float" if src_ty in FLOATS else "char" if src_ty == "char" else "int", src_ty, v)
            srcs.append(sv)
            try:
                results.append(convert(head, policy, sv))
            except Panic:
                results.append("panic")
        calls[pos] = (callee, src_ty, srcs, results)
    return calls


# --------------------------------------------------------------------------
# Rust transliteration

RUST_PRELUDE = r'''
#![allow(unused, non_snake_case, unused_comparisons, unconditional_panic,
         arithmetic_overflow, overflowing_literals, clippy::all)]
use std::convert::TryFrom;
use std::panic;

// The approved semantics expressed with Rust std. A conversion the API does not
// offer (T(f) from a float, wrapping_from a float, a named rounding from an
// integer) has no impl, so a probe line using it would not compile.
trait Exact<T> { fn exact(self) -> T; }
trait Checked<T> { fn checked(self) -> Option<T>; }
trait Wrapping<T> { fn wrapping(self) -> T; }
trait Saturating<T> { fn saturating(self) -> T; }
trait Trunc<T> { fn trunc_from(self) -> T; }
trait Round<T> { fn round_from(self) -> T; }
trait Floor<T> { fn floor_from(self) -> T; }
trait Ceil<T> { fn ceil_from(self) -> T; }

macro_rules! int_int { ($s:ty => $($t:ty),*) => { $(
    impl Exact<$t> for $s { fn exact(self) -> $t {
        <$t>::try_from(self).unwrap_or_else(|_| panic!("Overflow")) } }
    impl Checked<$t> for $s { fn checked(self) -> Option<$t> { <$t>::try_from(self).ok() } }
    impl Wrapping<$t> for $s { fn wrapping(self) -> $t { self as $t } }
    impl Saturating<$t> for $s { fn saturating(self) -> $t {
        match <$t>::try_from(self) { Ok(v) => v,
            Err(_) => if self < (0 as $s) { <$t>::MIN } else { <$t>::MAX } } } }
)* } }
macro_rules! all_ints { ($m:ident, $s:ty) => {
    $m!($s => u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128); } }
all_ints!(int_int, u8); all_ints!(int_int, u16); all_ints!(int_int, u32);
all_ints!(int_int, u64); all_ints!(int_int, u128); all_ints!(int_int, usize);
all_ints!(int_int, i8); all_ints!(int_int, i16); all_ints!(int_int, i32);
all_ints!(int_int, i64); all_ints!(int_int, i128);

// An integral f64 (already rounded) to T: None for NaN, infinities and values
// outside T. Every integral f64 inside the i128/u128 ranges converts exactly with
// `as`, and TryFrom does the range check exactly.
fn integral_to_int<T: TryFrom<u128> + TryFrom<i128>>(r: f64) -> Option<T> {
    if !r.is_finite() { return None; }
    assert!(r.fract() == 0.0, "integral_to_int needs an integral value");
    if r >= 0.0 {
        if r < 340282366920938463463374607431768211456.0 { T::try_from(r as u128).ok() } else { None }
    } else if r >= -170141183460469231731687303715884105728.0 {
        T::try_from(r as i128).ok()
    } else { None }
}
// float -> integer. f32 widens to f64 exactly, so f64::trunc/round/floor/ceil
// round the same real number. Rust's round is ties away from zero (item 4).
// checked_from is exact (item 5): finite with no fractional part, then in range.
// saturating_from is Rust `as` (item 6).
macro_rules! float_int { ($s:ty => $($t:ty),*) => { $(
    impl Trunc<$t> for $s { fn trunc_from(self) -> $t {
        integral_to_int::<$t>((self as f64).trunc()).unwrap_or_else(|| panic!("Overflow")) } }
    impl Round<$t> for $s { fn round_from(self) -> $t {
        integral_to_int::<$t>((self as f64).round()).unwrap_or_else(|| panic!("Overflow")) } }
    impl Floor<$t> for $s { fn floor_from(self) -> $t {
        integral_to_int::<$t>((self as f64).floor()).unwrap_or_else(|| panic!("Overflow")) } }
    impl Ceil<$t> for $s { fn ceil_from(self) -> $t {
        integral_to_int::<$t>((self as f64).ceil()).unwrap_or_else(|| panic!("Overflow")) } }
    impl Checked<$t> for $s { fn checked(self) -> Option<$t> {
        let f = self as f64;
        if f.is_finite() && f.fract() == 0.0 { integral_to_int::<$t>(f) } else { None } } }
    impl Saturating<$t> for $s { fn saturating(self) -> $t { self as $t } }
)* } }
all_ints!(float_int, f32); all_ints!(float_int, f64);

// integer/float -> float: `as` rounds to nearest, ties to even; f64 -> f32 overflows to inf.
macro_rules! to_float { ($($s:ty),*) => { $(
    impl Exact<f32> for $s { fn exact(self) -> f32 { self as f32 } }
    impl Exact<f64> for $s { fn exact(self) -> f64 { self as f64 } }
)* } }
to_float!(u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, f32, f64);

// char
impl Exact<u32> for char { fn exact(self) -> u32 { u32::from(self) } }
impl Exact<u8> for char { fn exact(self) -> u8 {
    u8::try_from(self).unwrap_or_else(|_| panic!("Overflow")) } }
impl Checked<char> for u32 { fn checked(self) -> Option<char> { char::from_u32(self) } }

// Canonical text of a value, shared with the Python model (check.py: canon).
trait Show { fn show(&self) -> String; }
macro_rules! show_int { ($($t:ty),*) => { $( impl Show for $t {
    fn show(&self) -> String { format!("{}", self) } } )* } }
show_int!(u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128);
impl Show for f64 { fn show(&self) -> String {
    if self.is_nan() { "f64:nan".into() }
    else if *self == 0.0 { if self.is_sign_negative() { "f64:-zero".into() } else { "f64:+zero".into() } }
    else { format!("f64:{:016x}", self.to_bits()) } } }
impl Show for f32 { fn show(&self) -> String {
    if self.is_nan() { "f32:nan".into() }
    else if *self == 0.0 { if self.is_sign_negative() { "f32:-zero".into() } else { "f32:+zero".into() } }
    else { format!("f32:{:08x}", self.to_bits()) } } }
impl Show for char { fn show(&self) -> String { format!("U+{:04X}", *self as u32) } }
impl Show for bool { fn show(&self) -> String { format!("{}", self) } }
impl<T: Show> Show for Option<T> { fn show(&self) -> String {
    match self { Some(v) => format!("Some({})", v.show()), None => "None".into() } } }

fn some<T: PartialEq>(o: Option<T>, want: T) -> bool { o == Some(want) }
fn none<T>(o: Option<T>) -> bool { o.is_none() }
fn is_nan_f64(x: f64) -> bool { x.is_nan() }
fn is_nan_f32(x: f32) -> bool { x.is_nan() }

fn outcome<F: FnOnce() -> R + panic::UnwindSafe, R: Show>(f: F) -> String {
    match panic::catch_unwind(f) {
        Ok(v) => v.show(),
        Err(e) => {
            let msg = e.downcast_ref::<&str>().map(|s| s.to_string())
                .or_else(|| e.downcast_ref::<String>().cloned()).unwrap_or_default();
            if msg.contains("divide by zero") { "panic:DivideByZero".into() }
            else if msg.contains("verflow") { "panic:Overflow".into() }
            else { format!("panic:{}", msg) }
        }
    }
}

// Sanity checks of the Rust primitives the probes rely on.
fn rust_sanity() {
    assert!((0.0_f64 * (0.0_f64 - 1.0_f64)).is_sign_negative());
    assert!(!(0.0_f64 - 0.0_f64).is_sign_negative());
    assert_eq!(2.5_f64.round(), 3.0); assert_eq!((-2.5_f64).round(), -3.0);
    assert_eq!((0.49999999999999994_f64 + 0.5).floor(), 1.0); // the naive rounding trap
    assert_eq!(0.49999999999999994_f64.round(), 0.0);
}
'''

TRAIT = {None: "Exact::<{}>::exact", "checked_from": "Checked::<{}>::checked",
         "wrapping_from": "Wrapping::<{}>::wrapping",
         "saturating_from": "Saturating::<{}>::saturating",
         "trunc_from": "Trunc::<{}>::trunc_from", "round_from": "Round::<{}>::round_from",
         "floor_from": "Floor::<{}>::floor_from", "ceil_from": "Ceil::<{}>::ceil_from"}


def to_rust(expr: str) -> str:
    out = CALLEE.sub(lambda m: TRAIT[m.group(2)].format(m.group(1)), expr)
    out = re.sub(r"\bsome_\w+\(", "some(", out)
    out = re.sub(r"\bnone_\w+\(", "none(", out)
    return out.replace("~", "!")


def rust_probe(name: str, src: str, cases, tail=None):
    fn = "probe_" + re.sub(r"\W", "_", name)
    lines = [f"fn {fn}() {{"]
    for line in src.splitlines():
        code = line if "'" in line else line.split("//")[0]
        m = LET.match(code)
        if m:
            ty = f": {m.group('ty')}" if m.group("ty") else ""
            lines.append(f"    let {m.group('name')}{ty} = {to_rust(m.group('expr'))};")
    for c in cases:
        lines.append(f'    println!("{name}|{c["bit"]}|{{}}", outcome(|| {to_rust(c["cond"])}));')
        lines.append(f'    println!("{name}|v{c["bit"]}|{{}}", outcome(|| {to_rust(c["subject"])}));')
    if tail:
        lines.append(f'    println!("{name}|tail|{{}}", outcome(|| {to_rust(tail)}));')
    lines.append("}")
    return "\n".join(lines) + "\n", fn


def rust_mirror(name: str):
    items, expr = RUST_MIRRORS[name]
    fn = "mirror_" + re.sub(r"\W", "_", name)
    return items + f'fn {fn}() {{\n    println!("{name}|mirror|{{}}", outcome(|| {expr}));\n}}\n', fn


def run_rust(programs) -> dict:
    BUILD.mkdir(exist_ok=True)
    body = RUST_PRELUDE + "".join(p for p, _ in programs)
    body += "fn main() {\n    rust_sanity();\n    panic::set_hook(Box::new(|_| {}));\n"
    body += "".join(f"    {fn}();\n" for _, fn in programs) + "}\n"
    (BUILD / "cases.rs").write_text(body)
    exe = BUILD / "cases"
    for cmd in (["rustc"], ["rustc", "+stable"]):
        r = subprocess.run(cmd + ["-C", "overflow-checks=on", "-O", "-o", str(exe), str(BUILD / "cases.rs")],
                           capture_output=True, text=True, cwd=BUILD)
        if r.returncode == 0:
            break
    else:
        print(r.stderr[:4000])
        raise SystemExit("rustc failed")
    out = subprocess.run([str(exe)], capture_output=True, text=True, check=True).stdout
    exe.unlink()  # keep only the generated source, build/cases.rs
    res = {}
    for line in out.splitlines():
        name, key, value = line.split("|", 2)
        res[(name, key)] = value
    return res


# --------------------------------------------------------------------------
# Running anvl

def anvl(binary, command, path):
    r = subprocess.run([str(binary), command, str(path)], capture_output=True, text=True, timeout=120)
    text = (r.stdout + r.stderr).strip()
    return r.returncode, text


def u128_gap(text):
    """u128 literals do not lower yet: internal MissingFact("integer_literal")."""
    return "MissingFact" in text and "integer_literal" in text


def float_gap(text):
    return "float literal is not yet supported" in text


def first_line(text):
    line = text.splitlines()[0] if text else "(no output)"
    return re.sub(r"^anvl: (source admission failed: )?(\S+\.anvl:)?", "", line)


def model_sanity(problems):
    """The Python model's own primitives on the cases the probes depend on."""
    ev = Evaluator()
    nz = ev.run("0.0_f64 * (0.0_f64 - 1.0_f64)", 0).value
    pz = ev.run("0.0_f64 - 0.0_f64", 0).value
    checks = [
        (negative(nz) and nz == 0, "0.0 * (0.0 - 1.0) is -0.0"),
        (not negative(pz) and pz == 0, "0.0 - 0.0 is +0.0"),
        (round_binary(Fraction(round_binary(Fraction("0.49999999999999994"), F64)) + Fraction(1, 2), F64) == 1.0,
         "binary64 0.49999999999999994 + 0.5 rounds to 1.0 (the trap probe 35 targets)"),
        (round_binary(Fraction(4503599627370497) + Fraction(1, 2), F64) == 4503599627370498.0,
         "binary64 (2^52 + 1) + 0.5 rounds to 2^52 + 2 (the trap probe 35 targets)"),
    ]
    for ok, what in checks:
        if not ok:
            problems.append(f"model sanity: {what}")


def main(argv):
    binary = Path(argv[1]) if len(argv) > 1 and not argv[1].startswith("--") else DEFAULT_ANVL
    use_rust = "--no-rust" not in argv
    use_anvl = "--no-anvl" not in argv and binary.exists()
    entries = json.loads((PROBES / "expected.json").read_text())
    expected = {e["file"]: e for e in entries}
    problems = []
    model_sanity(problems)
    files = {p.name for p in PROBES.glob("*.anvl")}
    for e in entries:
        if e["file"] not in files:
            problems.append(f"{e['file']}: in expected.json but no such file")
    if use_anvl:
        if SHIMS.exists():
            shutil.rmtree(SHIMS)
        SHIMS.mkdir()

    programs, py_cases, shim_jobs, mirrors = [], {}, [], []
    n_cases = n_tails = 0
    for path in sorted(PROBES.glob("*.anvl")):
        name, src = path.name, path.read_text()
        exp = expected.get(name)
        if exp is None:
            problems.append(f"{name}: missing from expected.json")
            continue
        kind, value = exp["expect"]["kind"], exp["expect"]["value"]
        if kind == "reject":
            if name not in REJECTS:
                problems.append(f"{name}: rejection without a REJECTS entry")
            continue
        if name in MIRRORS:
            try:
                got = MIRRORS[name]()
            except (Panic, Rejected) as p:
                got = f"{type(p).__name__}: {p}"
            if got != value:
                problems.append(f"{name}: Python mirror gives {got}, expected.json says {value}")
            calls = calls_from_table(src, VALUE_CALLS[name])
            shim_jobs.append((name, make_shim(src, calls), value))
            mirrors.append(name)
            programs.append(rust_mirror(name))
            print(f"{name}: value {got} (Python mirror)")
            continue
        try:
            cases, ev = analyse(src)
        except Rejected as r:
            problems.append(f"{name}: the Python model rejects the probe: {r}")
            continue
        tail = None
        if kind == "panic":
            idx, tail = tail_expression(src)
            start = line_offsets(src)[idx] + src.splitlines()[idx].index(tail)
            try:
                v = ev.run(tail, start)
                got = f"value {v!r}"
            except Panic as p:
                got = f"panic:{p.name}"
            except Rejected as r:
                got = f"rejected: {r}"
            if got != f"panic:{value}":
                problems.append(f"{name}: Python model gives {got}, expected panic {value}")
            n_tails += 1
            print(f"{name}: {got} (Python)")
        else:
            bits_ = [c["bit"] for c in cases]
            if len(set(bits_)) != len(bits_) or any(b & (b - 1) for b in bits_):
                problems.append(f"{name}: bits are not distinct powers of two")
            mask = sum(c["bit"] for c in cases if c["py"] is True)
            bad = [c for c in cases if c["py"] is not True]
            for c in bad:
                problems.append(f"{name}:{c['line']}: Python model says {c['py']} for {c['cond']}")
            if str(mask) != value or str(sum(bits_)) != value:
                problems.append(f"{name}: mask {mask} (all bits {sum(bits_)}) vs expected.json {value}")
            n_cases += len(cases)
            print(f"{name}: {len(cases)} cases, mask {mask} (Python)")
        py_cases[name] = (cases, tail)
        programs.append(rust_probe(name, src, cases, tail))
        calls = {pos: (r[0], r[2], r[3], r[4]) for pos, r in ev.calls.items()}
        if name in EXTRA_CALLS:
            extra = calls_from_table(src, {**{f: ("?", []) for _, _, f in find_calls(src)},
                                           **EXTRA_CALLS[name]})
            calls.update({k: v for k, v in extra.items() if k not in calls})
        shim_jobs.append((name, make_shim(src, calls), value))

    if use_rust:
        rs = run_rust(programs)
        agree, values = 0, []
        for name, (cases, tail) in py_cases.items():
            for c in cases:
                r = rs.get((name, str(c["bit"])))
                rv = rs.get((name, "v" + str(c["bit"])))
                if r != "true":
                    problems.append(f"{name}:{c['line']}: Rust says {r} for {c['cond']}")
                elif rv != c["value"]:
                    problems.append(f"{name}:{c['line']}: {c['subject']}: Python {c['value']}, Rust {rv}")
                else:
                    agree += 1
                    values.append(f"  {name[:2]} {c['subject']:<42} = {rv}")
            if tail:
                r = rs.get((name, "tail"))
                want = "panic:" + expected[name]["expect"]["value"]
                if r != want:
                    problems.append(f"{name}: Rust tail gives {r}, expected {want}")
                else:
                    agree += 1
        n_mirror = 0
        for name in mirrors:
            r = rs.get((name, "mirror"))
            if r != expected[name]["expect"]["value"]:
                problems.append(f"{name}: Rust mirror gives {r}, expected {expected[name]['expect']['value']}")
            else:
                n_mirror += 1
        if "--values" in argv:
            print("\nValues (Python model == Rust std):\n" + "\n".join(values))
        print(f"\nRust: {agree} case/tail evaluations hold and agree with the Python model "
              f"value for value; {n_mirror} of {len(mirrors)} mirrors agree "
              "(std TryFrom / as / f64::trunc,round,floor,ceil / char::from_u32)")

    if use_anvl:
        print("\nShims (conversions replaced by stubs returning the computed answers):")
        runs = gaps = 0
        for name, shim, value in shim_jobs:
            spath = SHIMS / name
            spath.write_text(shim)
            code, text = anvl(binary, "run", spath)
            line = first_line(text)
            kind = expected[name]["expect"]["kind"]
            if kind == "panic":
                ok = code != 0 and f"panicked: {value}" in text
            else:
                ok = code == 0 and text.strip() == value
            gap = float_gap(text) or u128_gap(text)
            status = "runs, matches" if ok else ("type-checks; stops at known lowering gap" if gap else "MISMATCH")
            runs += ok
            gaps += (not ok and gap)
            if not ok and not gap:
                problems.append(f"shim {name}: {line}")
            print(f"  {name:<45} {status}: {line}")

        print("\nRejections (today's output; shim or twin; fixed version):")
        rej_today = rej_shim = rej_differ = 0
        for name, spec in REJECTS.items():
            if name not in expected:
                problems.append(f"{name}: in REJECTS but not in expected.json")
                continue
            src = (PROBES / name).read_text()
            exp = expected[name]
            want = exp["expect"]["value"]
            code, text = anvl(binary, "check", PROBES / name)
            today = first_line(text)
            note = ""
            if want in text and code != 0:
                rej_today += 1
            elif not exp["provisional"] and spec.get("shim") is None:
                problems.append(f"{name}: today {today}, expected {want}")
            elif not re.search(r"\b(N2001|K6101)\b", today):
                problems.append(f"{name}: today {today}; expected the missing-API stop (N2001/K6101)")
            if spec.get("shim") and want not in text:
                calls = calls_from_table(src, spec["orig"])
                if spec.get("twin") == "const":
                    sh, label = const_twin(src, calls), "twin"
                else:
                    sh, label = make_shim(src, calls), "shim"
                (SHIMS / name).write_text(sh)
                _, t = anvl(binary, "check", SHIMS / name)
                note = f"; {label}: {first_line(t)}"
                if spec["shim"] not in t:
                    problems.append(f"{name}: {label} gives {first_line(t)}, expected {spec['shim']}")
                elif spec["shim"] in want:
                    rej_shim += 1
                else:
                    rej_differ += 1
                    note += f" (today's convention; the expected value {want} is a suggested code)"
            old, new = spec["fix"]
            fixed = new.join(src.rsplit(old, 1))  # the code, not a comment
            if fixed == src:
                problems.append(f"{name}: fix text not found")
            table = spec.get("fixed", spec.get("orig"))
            if find_calls(fixed):
                fixed = make_shim(fixed, calls_from_table(fixed, table))
            fpath = SHIMS / name.replace(".anvl", "_fixed.anvl")
            fpath.write_text(fixed)
            fcode, ftext = anvl(binary, "run", fpath)
            fline = first_line(ftext)
            accepted = (fcode == 0 or "panicked:" in ftext or "not yet supported" in ftext
                        or u128_gap(ftext))
            if not accepted:
                problems.append(f"{name}: fixed version not accepted: {fline}")
            print(f"  {name:<45} today: {today}{note}\n  {'':<45} fixed: {fline}")

    print(f"\n{n_cases} mask cases and {n_tails} panic tails checked in the Python model.")
    if use_anvl:
        print(f"Shims: {runs} run and match, {gaps} stop at a known lowering gap. "
              f"Rejections: {rej_today} give their expected value today, "
              f"{rej_shim} reproduce their expected code through a shim or twin, "
              f"{rej_differ} give today's convention for the same mistake (suggested codes).")
    if problems:
        print(f"\n{len(problems)} PROBLEMS:")
        for p in problems:
            print("  " + p)
        return 1
    print("All checks pass.")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
