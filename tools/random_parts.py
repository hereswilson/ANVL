"""Compare the code that ANVL writes with the interpreter on random programs about parts.

The compiler in ANVL lets a new value take the place of an old one in memory, also if it is
built from parts of that one, as in `p = P { a: p.b, n: 1, b: p.a };`. If a part is overwritten
before it is read, the program gives a wrong answer without an error. These programs build
records, tuples, cases, arrays and boxes from parts of each other, mostly of the value whose
place they take. They change parts, keep old versions, end loops with a value and hand all of
that to functions.

    python tools/random_parts.py --bootstrap target/release/examples/bootstrap --count 500
    python tools/random_parts.py --bootstrap target/release/examples/bootstrap --arrays

`--first` starts at another program, and `--arrays` takes those of random_arrays.py. The
programs that differ are listed. All of them stay in the output folder, if there is one.
To see that the test still notices a mistake, break a condition in
examples/bootstrap/storage.anvl and run it again.
"""

import argparse
from pathlib import Path
import random
import subprocess
import sys
import tempfile

import random_arrays

TYPES = {
    "A": "[u32; 3]", "E": "E", "P": "P", "Q": "Q", "L": "[E; 3]", "G": "[P; 2]",
    "T": "([u32; 3], E, [u32; 3])", "S": "S", "N": "[[u32; 3]; 2]", "B": "Box<P>", "W": "W", "u": "u32",
}
# How often a value has each of these types.
KINDS = "AAEEPPPQQLLTTSSGGNN"
# What has an owner is given on or dropped as a whole.
OWNED = "BW"

HEAD = """struct E { x: u32, y: u32, }
struct P { a: [u32; 3], n: u32, b: [u32; 3], }
struct Q { n: u8, p: P, e: E, r: P, }
enum S { One([u32; 3], [u32; 3]), Two([u32; 3]), Three(u8, [u32; 3]), Four(P), Nil, }
struct W { w: text, n: u32, v: text, }
fn mix(a: u32, b: u32) -> u32 !{panic} { (a * 31 + b % 9973) % 99991 }
fn seeA(a: [u32; 3]) -> u32 !{panic} { mix(mix(mix(7, a[0]), a[1]), a[2]) }
fn seeE(e: E) -> u32 !{panic} { mix(mix(11, e.x), e.y) }
fn seeP(p: P) -> u32 !{panic} { mix(mix(mix(13, seeA(p.a)), p.n), seeA(p.b)) }
fn seeQ(q: Q) -> u32 !{panic} { mix(mix(mix(mix(17, u32(q.n)), seeP(q.p)), seeE(q.e)), seeP(q.r)) }
fn seeL(l: [E; 3]) -> u32 !{panic} { mix(mix(mix(19, seeE(l[0])), seeE(l[1])), seeE(l[2])) }
fn seeG(g: [P; 2]) -> u32 !{panic} { mix(mix(47, seeP(g[0])), seeP(g[1])) }
fn seeN(n: [[u32; 3]; 2]) -> u32 !{panic} { mix(mix(59, seeA(n[0])), seeA(n[1])) }
fn seeB(b: Box<P>) -> u32 !{panic} { mix(61, seeP(unbox(b))) }
fn seeT(t: ([u32; 3], E, [u32; 3])) -> u32 !{panic} {
    match t { (a, e, b) => mix(mix(mix(23, seeA(a)), seeE(e)), seeA(b)), }
}
fn seeS(s: S) -> u32 !{panic} {
    match s {
        S::One(a, b) => mix(mix(29, seeA(a)), seeA(b)),
        S::Two(a) => mix(31, seeA(a)),
        S::Three(n, a) => mix(mix(37, u32(n)), seeA(a)),
        S::Four(p) => mix(41, seeP(p)),
        S::Nil => 43,
    }
}
fn seeW(w: W) -> u32 !{panic} {
    let one = u32(text::byte_len(w.w)); let two = u32(text::byte_len(w.v));
    mix(mix(mix(mix(53, one), w.n), two), if w.w == w.v { 1 } else { 0 })
}
fn newW(n: u32) -> W !{alloc, panic} {
    W { w: if n % 2 == 0 { text::clone("ab") } else { text::clone("c") }, n: n % 100, v: text::clone("wxyz") }
}
"""


class Variable:
    def __init__(self, name, kind, mutable):
        self.name, self.kind, self.mutable = name, kind, mutable


class Program:
    def __init__(self, seed):
        self.random = random.Random(seed)
        self.used, self.lines, self.functions, self.loops = 0, [], [], []

    def name(self, prefix):
        self.used += 1
        return f"{prefix}{self.used}"

    def names(self, count):
        return [self.name("m") for _ in range(count)]

    def chance(self, part):
        return self.random.random() < part

    def index(self, size):
        if self.loops and self.chance(0.35):
            return f"({self.random.choice(self.loops)} + {self.random.randrange(size)}) % {size}"
        return str(self.random.randrange(size))

    def places(self, scope, kind, only=None):
        """All parts of this type, or whole variables, that can be read."""
        found = []

        def go(path, here):
            if here == kind:
                found.append(path)
            inner = {"P": [(".a", "A"), (".b", "A")], "Q": [(".p", "P"), (".r", "P"), (".e", "E")]}
            for step, part in inner.get(here, []):
                go(path + step, part)
            if here == "L":
                go(f"{path}[{self.index(3)}]", "E")
            if here in "GN":
                go(f"{path}[{self.index(2)}]", "P" if here == "G" else "A")
            if here == "B":
                go(f"unbox({path})", "P")

        for variable in scope:
            if variable.kind not in "uW" and (not only or variable.name in only):
                go(variable.name, variable.kind)
        return found

    def number(self, scope):
        choice = self.random.random()
        numbers = [variable.name for variable in scope if variable.kind == "u"]
        if numbers and choice < 0.35:
            return self.random.choice(numbers)
        for limit, kind in (0.6, "A"), (0.75, "E"), (0.85, "P"):
            places = self.places(scope, kind) if choice < limit else []
            if places:
                part = {"A": f"[{self.index(3)}]", "E": self.random.choice([".x", ".y"]), "P": ".n"}
                return self.random.choice(places) + part[kind]
        return f"{self.random.randrange(1, 900)}_u32"

    def value(self, scope, kind, like=None, depth=0):
        """A value of this type, mostly from parts of the variables in `like`."""
        some = like if like and self.chance(0.75) else None
        # Another name for a box would take it away.
        places = [] if kind == "B" else self.places(scope, kind, some) or self.places(scope, kind)
        if places and (depth > 2 or self.chance(0.62 if depth else 0.2)):
            return self.random.choice(places)

        def part(kind):
            return self.value(scope, kind, like, depth + 1)

        calls = [function for function in self.functions if function[2] == kind
                 and all(mode == "" for mode, _ in function[1])]
        if calls and depth < 2 and self.chance(0.18):
            name, parameters, _ = self.random.choice(calls)
            given = [self.number(scope) if kind == "u" else part(kind) for _, kind in parameters]
            return f"{name}({', '.join(given)})"
        if kind == "A":
            return f"[{', '.join(self.number(scope) for _ in range(3))}]"
        if kind == "E":
            return f"E {{ x: {self.number(scope)}, y: {self.number(scope)} }}"
        if kind == "P":
            return f"P {{ a: {part('A')}, n: {self.number(scope)}, b: {part('A')} }}"
        if kind == "Q":
            number = self.random.randrange(200)
            return f"Q {{ n: {number}, p: {part('P')}, e: {part('E')}, r: {part('P')} }}"
        if kind == "B":
            return f"box({part('P')})"
        if kind in "LGN":
            inner, count = {"L": ("E", 3), "G": ("P", 2), "N": ("A", 2)}[kind]
            if self.chance(0.2):
                return f"[{part(inner)}; {count}]"
            return f"[{', '.join(part(inner) for _ in range(count))}]"
        whole = [variable.name for variable in scope if variable.kind == kind]
        if whole and self.chance(0.55):
            build = self.tuple_again if kind == "T" else self.case_again
            return build(scope, self.random.choice(whole), like, depth)
        if kind == "T":
            return f"({part('A')}, {part('E')}, {part('A')})"
        return self.case(scope, like, depth)

    def tuple_again(self, scope, whole, like, depth):
        """The same parts, but not always in the same places."""
        a, e, b = self.names(3)
        inner = scope + [Variable(a, "A", False), Variable(e, "E", False), Variable(b, "A", False)]
        other = self.value(inner, "A", like, depth + 1)
        parts = [self.random.choice([b, b, a, other]), e, self.random.choice([a, a, b, other])]
        return f"(match {whole} {{ ({a}, {e}, {b}) => ({', '.join(parts)}), }})"

    def case(self, scope, like, depth):
        def part(kind):
            return self.value(scope, kind, like, depth + 1)

        case = self.random.randrange(5)
        if case == 0:
            return f"S::One({part('A')}, {part('A')})"
        if case == 1:
            return f"S::Two({part('A')})"
        if case == 2:
            return f"S::Three({self.random.randrange(200)}, {part('A')})"
        return f"S::Four({part('P')})" if case == 3 else "S::Nil"

    def case_again(self, scope, whole, like, depth):
        """Another case with the same parts. They can be somewhere else there."""
        a, b, two, n, three, four = self.names(6)
        choose = self.random.choice
        arms = [
            (f"S::One({a}, {b})", [f"S::One({b}, {a})", f"S::One({b}, {b})", f"S::Two({b})", f"S::Three(4, {b})"]),
            (f"S::Two({two})", [f"S::Three(9, {two})", f"S::One({two}, {two})", f"S::Two({two})"]),
            (f"S::Three({n}, {three})", [f"S::Two({three})", f"S::Three({n}, {three})", f"S::One([4, 5, 6], {three})"]),
            (f"S::Four({four})", [f"S::Four(P {{ a: {four}.b, n: {four}.n, b: {four}.a }})", f"S::One({four}.b, {four}.a)"]),
            ("S::Nil", ["S::Nil", self.case(scope, like, depth)]),
        ]
        return f"(match {whole} {{ {', '.join(f'{old} => {choose(new)}' for old, new in arms)}, }})"

    def target(self, scope):
        """A part of a variable that can change, and its type."""
        variable = self.random.choice(scope)
        path, kind = variable.name, variable.kind
        while self.chance(0.7):
            steps = {
                "P": [(".a", "A"), (".b", "A"), (".n", "u")], "Q": [(".p", "P"), (".r", "P"), (".e", "E")],
                "L": [(f"[{self.index(3)}]", "E")], "G": [(f"[{self.index(2)}]", "P")],
                "A": [(f"[{self.index(3)}]", "u")], "E": [(".x", "u"), (".y", "u")],
                "N": [(f"[{self.index(2)}]", "A")],
            }.get(kind)
            if not steps:
                break
            step, kind = self.random.choice(steps)
            path += step
        return variable, path, kind

    def see(self, variable):
        seen = variable.name if variable.kind == "u" else f"see{variable.kind}({variable.name})"
        return f"acc = mix(acc, {seen});"

    def texts_again(self, variable):
        """A record with texts can only be taken apart as a whole."""
        a, n, b = self.names(3)
        new = self.random.choice([
            f"w: take {b}, n: {n} + 1, v: take {a}", f"w: take {a}, n: {n}, v: take {b}",
            f'w: text::concat({a}, "+"), n: {n}, v: take {b}', f'w: take {b}, n: 5, v: text::clone("new")',
            f"w: text::clone({b}), n: {n}, v: take {a}",
        ])
        return f"{variable} = match take {variable} {{ W {{ w: {a}, n: {n}, v: {b} }} => W {{ {new} }}, }};"

    def call(self, scope):
        """A call that changes some variables and reads parts of the others."""
        choices = [function for function in self.functions if any(mode for mode, _ in function[1])]
        if not choices:
            return []
        name, parameters, result = self.random.choice(choices)
        changed = []
        for mode, kind in parameters:
            free = [variable.name for variable in scope
                    if variable.mutable and variable.kind == kind and variable.name not in changed]
            if mode and not free:
                return []
            if mode:
                changed.append(self.random.choice(free))
        rest = [variable for variable in scope if variable.name not in changed]
        lent = iter(changed)
        given = [f"inout {next(lent)}" if mode else self.number(rest) if kind == "u" else self.value(rest, kind)
                 for mode, kind in parameters]
        call = f"{name}({', '.join(given + ['inout acc'])})"
        return [f"{call};"] if result is None else self.declare(scope, result, call)

    def declare(self, scope, kind, value):
        variable = Variable(self.name("v"), kind, self.chance(0.5))
        scope.append(variable)
        return [f"{'var' if variable.mutable else 'let'} {variable.name} = {value};"]

    def statement(self, scope, depth):
        choice = self.random.random()
        mutable = [variable for variable in scope if variable.mutable and variable.kind not in "uW"]
        parts = [variable for variable in mutable if variable.kind not in OWNED]
        texts = [variable.name for variable in scope if variable.kind == "W" and variable.mutable]
        if texts and choice < 0.12:
            return [self.texts_again(self.random.choice(texts))]
        if mutable and choice < 0.42:
            variable = self.random.choice(mutable)
            return [f"{variable.name} = {self.value(scope, variable.kind, [variable.name])};"]
        if parts and choice < 0.62:
            variable, path, kind = self.target(parts)
            new = self.number(scope) if kind == "u" else self.value(scope, kind, [variable.name])
            return [f"{path} = {new};"]
        if choice < 0.72:
            kind = self.random.choice(KINDS + "B")
            if depth < 2 and kind not in OWNED and self.chance(0.25):
                return self.ends_with_value(scope, kind, depth)
            return self.declare(scope, kind, self.value(scope, kind))
        if choice < 0.84:
            return self.call(scope) or [self.see(self.random.choice(scope))]
        if depth < 2 and choice < 0.92:
            if self.chance(0.5):
                index = self.name("at")
                self.loops.append(index)
                body = self.block(list(scope), depth + 1, self.random.randrange(1, 5))
                self.loops.pop()
                return [f"for {index} in 0..{self.random.randrange(1, 4)}_usize {{", *body, "};"]
            test = f"if {self.number(scope)} % 3 == {self.random.randrange(3)} {{"
            body = self.block(list(scope), depth + 1, self.random.randrange(1, 4))
            other = self.block(list(scope), depth + 1, self.random.randrange(3))
            return [test, *body, *(["} else {", *other] if other else []), "};"]
        return [self.see(self.random.choice(scope))]

    def ends_with_value(self, scope, kind, depth):
        """A loop that changes something until it gives a value."""
        count, name = self.name("n"), self.name("v")
        inner = [*scope, Variable(count, "u", False)]
        early = self.value(inner, kind)
        body = self.block(inner, depth + 1, self.random.randrange(1, 4))
        lines = [
            f"var {count} = 0_u32;", f"var {name} = loop {{", f"    {count} = {count} + 1;",
            f"    if acc % 3 == 0 {{ break {early}; }};", *body,
            f"    if {count} > 3 {{ break {self.value(scope, kind)}; }};", "};",
        ]
        scope.append(Variable(name, kind, True))
        return lines

    def block(self, scope, depth, count):
        return ["    " + line for _ in range(count) for line in self.statement(scope, depth)]

    def function(self):
        """One that changes something also changes `acc`. Another one gives a value."""
        parameters, scope, heads = [], [], []
        for _ in range(self.random.randrange(1, 4)):
            kind = self.random.choice(KINDS + "uWB")
            mode = "inout " if kind in OWNED or kind != "u" and self.chance(0.5) else ""
            name = self.name("a")
            parameters.append((mode, kind))
            scope.append(Variable(name, kind, bool(mode)))
            heads.append(f"{mode}{name}: {TYPES[kind]}")
        changes = any(mode for mode, _ in parameters)
        result = None if changes and self.chance(0.5) else self.random.choice(KINDS)
        own = [variable.name for variable in scope]
        body = [] if changes else ["    var acc = 1_u32;"]
        body += self.block(scope, 0, self.random.randrange(1, 6))
        if result:
            early = f"if {self.number(scope)} % 3 == 1 {{ return {self.value(scope, result)}; }};"
            body += ["    " + early] if self.chance(0.3) else []
            # So it needs `acc`, even if it changes nothing else.
            body += [] if changes else ["    if acc == 0 { panic(\"mix\"); };"]
            body.append("    " + self.value(scope, result, own))
        name = self.name("do")
        heads += ["inout acc: u32"] if changes else []
        arrow = f" -> {TYPES[result]}" if result else ""
        self.lines += [f"fn {name}({', '.join(heads)}){arrow} !{{alloc, panic}} {{", *body, "}"]
        self.functions.append((name, parameters, result))

    def source(self):
        for _ in range(self.random.randrange(4, 9)):
            self.function()
        seed, scope, body = Variable("seed", "u", False), [], ["    var acc = seed;"]
        for kind in self.random.sample("AEPQLTSGWNB", 7) + ["P", "S"]:
            name = self.name("v")
            value = "newW(seed)" if kind == "W" else self.value([*scope, seed], kind)
            body.append(f"    var {name} = {value};")
            scope.append(Variable(name, kind, True))
        body += self.block(scope, 0, self.random.randrange(8, 18))
        body += ["    " + self.see(variable) for variable in scope]
        main = ["fn main(seed: u32) -> u32 !{alloc, panic} {", *body, "    acc", "}", ""]
        return HEAD + "\n".join(self.lines + main)


def main():
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--bootstrap", type=Path, required=True)
    parser.add_argument("--count", type=int, default=500)
    parser.add_argument("--first", type=int, default=0)
    parser.add_argument("--arrays", action="store_true", help="the programs of random_arrays.py")
    parser.add_argument("--output", type=Path, help="an empty folder for the programs")
    args = parser.parse_args()
    kind = random_arrays.Program if args.arrays else Program
    with tempfile.TemporaryDirectory(prefix="anvl-parts-") as temporary:
        folder = args.output or Path(temporary)
        folder.mkdir(parents=True, exist_ok=True)
        for seed in range(args.first, args.first + args.count):
            path = folder / f"program-{seed}.anvl"
            path.write_text(kind(seed).source(), encoding="utf-8", newline="")
        return subprocess.run([args.bootstrap.resolve(), "compare", folder]).returncode


if __name__ == "__main__":
    sys.exit(main())
