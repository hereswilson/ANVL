"""Compare compiled code with the interpreter on random programs about arrays.

Compiled code lets several versions of an array share one buffer where it can prove that
no old version is read after a change. A wrong proof gives wrong answers without an
error. These programs save copies, change the original or the copy in some way, on some
paths, and then read either one. Most functions do only one such thing, because a second
one can make the proof fail and hide the first.

    python tools/random_arrays.py --anvl target/release/anvl --count 500
    python tools/random_arrays.py --anvl target/release/anvl --count 500 -- --native --llvm

`--first` starts at another program. One that differs is kept in the output folder.
To see that the test still notices a wrong proof, break one condition of
crates/anvl-native/src/shared/native/codegen/inout.rs and run it again.
"""

import argparse
from concurrent.futures import ThreadPoolExecutor
import os
from pathlib import Path
import random
import subprocess
import sys
import tempfile

SIZES = [8, 8, 8, 2, 3, 5, 6, 7, 16, 40]
TYPES = {"A": "A", "B": "B", "E": "E", "u": "u32"}

HEAD = """module main;
enum K {{ X, Y, Z, }}
struct R {{ k: K, p: u32, q: u32, }}
type A = [u32; {n}];
type B = [R; {n}];
enum E {{ One(A), Seven(u32, u32, u32, u32, u32, u32, u32), Nil, }}
struct HA {{ x: A, n: u32, }}
struct HB {{ x: B, n: u32, }}
struct HE {{ x: E, n: u32, }}
fn kind(k: K) -> u32 {{ match k {{ K::X => 1, K::Y => 2, K::Z => 3, }} }}
fn sumA(x: A) -> u32 !{{panic}} {{
    var t = 0_u32;
    for i in 0..{n}_usize {{ t = (t * 3 + x[i]) % 997; }};
    t
}}
fn sumB(x: B) -> u32 !{{panic}} {{
    var t = 0_u32;
    for i in 0..{n}_usize {{ t = (t * 3 + x[i].p + x[i].q * 2 + kind(x[i].k)) % 997; }};
    t
}}
fn sumE(x: E) -> u32 !{{panic}} {{
    match x {{
        E::One(whole) => sumA(whole),
        E::Seven(first, _, third, _, _, _, last) => first + third * 2 + last * 3,
        E::Nil => 5,
    }}
}}"""


class Variable:
    """`kind` is A or B for an array, E for an enum of that size, and u for a number."""

    def __init__(self, name, kind, mutable):
        self.name, self.kind, self.mutable = name, kind, mutable


class Function:
    """`parameters` are pairs of a mode and a kind. Everyone also gets `inout acc`."""

    def __init__(self, name, parameters, result):
        self.name, self.parameters, self.result = name, parameters, result


class Program:
    def __init__(self, seed):
        self.random = random.Random(seed)
        self.size = SIZES[seed % len(SIZES)]
        self.names = 0
        self.functions = []
        self.lines = [HEAD.format(n=self.size)]

    def name(self, prefix):
        self.names += 1
        return f"{prefix}_{self.names}"

    def chance(self, part):
        return self.random.random() < part

    # ---- Values ----

    def arrays(self, scope, kind=None, mutable=False):
        kinds = "ABE" if kind is None else kind
        return [v for v in scope if v.kind in kinds and (v.mutable or not mutable)]

    def number(self, scope):
        known = [v.name for v in scope if v.kind == "u"]
        if not known or self.chance(0.5):
            return f"{self.random.randrange(50)}_u32"
        name = self.random.choice(known)
        if self.chance(0.7):
            return name
        return f"({name} * {self.random.randrange(2, 9)} + {self.random.randrange(9)}) % 997"

    def index(self, scope):
        known = [v.name for v in scope if v.kind == "u"]
        at = self.random.randrange(self.size)
        if not known or self.chance(0.6):
            return str(at)
        return f"usize(({self.random.choice(known)} + {at}) % {self.size})"

    def element(self, scope, kind):
        if kind == "A":
            return self.number(scope)
        case = self.random.choice("XYZ")
        return f"R {{ k: K::{case}, p: {self.number(scope)}, q: {self.number(scope)} }}"

    def fresh(self, scope, kind):
        if kind == "E":
            case = self.random.random()
            if case < 0.6:
                return f"E::One({self.value(scope, 'A')})"
            numbers = ", ".join(self.number(scope) for _ in range(7))
            return f"E::Seven({numbers})" if case < 0.9 else "E::Nil"
        if kind == "A" and self.chance(0.4):
            return "[" + ", ".join(self.number(scope) for _ in range(self.size)) + "]"
        return f"[{self.element(scope, kind)}; {self.size}]"

    def value(self, scope, kind):
        known = self.arrays(scope, kind)
        makers = [f for f in self.functions if f.result == kind]
        if known and self.chance(0.6):
            return self.random.choice(known).name
        if makers and self.chance(0.6):
            call = self.call(scope, self.random.choice(makers))
            if call:
                return call
        return self.fresh(scope, kind)

    def observe(self, array):
        """Everything in the array has an effect on the result."""
        name = array.name
        if array.kind == "E" and self.chance(0.5):
            whole = self.name("x")
            arms = f"E::One({whole}) => {whole}[0] + {whole}[1] * 2, E::Seven(_, two, _, _, _, _, _) => two, E::Nil => 3,"
            return f"acc = (acc * 7 + (match {name} {{ {arms} }})) % 99991;".replace(
                "two", self.name("x")
            )
        if self.chance(0.35) or array.kind == "E":
            all_of_it = f"sum{array.kind}({name})"
        elif array.kind == "A":
            all_of_it = " + ".join(f"{name}[{i}] * {i + 1}" for i in range(self.size))
        else:
            fields = [f"{name}[{i}].{'pq'[i % 2]} * {i + 1}" for i in range(self.size)]
            all_of_it = " + ".join(fields) + f" + kind({name}[{self.random.randrange(self.size)}].k)"
        return f"acc = (acc * 7 + {all_of_it}) % 99991;"

    # ---- Changes ----

    def call(self, scope, function, change=None, read=None):
        """Lend `change` to be changed and `read` to be read, if they are given."""
        lent = {}
        for i, (mode, kind) in enumerate(function.parameters):
            if mode != "inout":
                continue
            free = [v.name for v in scope if v.kind == kind and v.mutable]
            free = [name for name in free if name not in lent.values() and name != "acc"]
            if not free:
                return None
            wanted = change in free
            lent[i] = change if wanted else self.random.choice(free)
        if change is not None and change not in lent.values():
            return None
        rest = [v for v in scope if v.name not in lent.values() and v.name != "acc"]
        arguments = []
        for i, (mode, kind) in enumerate(function.parameters):
            known = self.arrays(rest, kind) if kind != "u" else []
            if mode == "inout":
                arguments.append(f"inout {lent[i]}")
            elif kind == "u":
                arguments.append(self.number(rest))
            elif any(v.name == read for v in known):
                arguments.append(read)
            elif known and self.chance(0.93):
                # The newest array is often a copy of one that is changed here.
                known = known[-1:] if self.chance(0.5) else known
                arguments.append(self.random.choice(known).name)
            else:
                arguments.append(self.fresh(rest, kind))
        return f"{function.name}({', '.join(arguments + ['inout acc'])})"

    def run(self, call, function):
        if function.result == "unit":
            return f"{call};"
        return f"let {self.name('w')} = {call};"

    def change(self, scope, array):
        """One statement that changes an array."""
        if self.chance(0.4):
            changers = [f for f in self.functions if ("inout", array.kind) in f.parameters]
            self.random.shuffle(changers)
            for function in changers:
                call = self.call(scope, function, array.name)
                if call:
                    return self.run(call, function)
        if array.kind == "E":
            others = [v for v in scope if v.name != array.name]
            return f"{array.name} = {self.value(others, 'E')};"
        if array.kind == "B" and self.chance(0.25):
            field = self.random.choice("pq")
            return f"{array.name}[{self.index(scope)}].{field} = {self.number(scope)};"
        if self.chance(0.85):
            return f"{array.name}[{self.index(scope)}] = {self.element(scope, array.kind)};"
        others = [v for v in scope if v.name != array.name]
        return f"{array.name} = {self.value(others, array.kind)};"

    def sometimes(self, scope, lines, depth):
        """The same lines, or those lines in a branch or a loop."""
        if depth > 2 or self.chance(0.6):
            return lines
        inner = ["    " + line for line in lines]
        if self.chance(0.6):
            lines = [f"if {self.number(scope)} % 2 == {self.random.randrange(2)} {{"] + inner
            if self.chance(0.5):
                lines += ["} else {"]
                lines += ["    " + line for line in self.block(list(scope), depth + 1, 2)]
            return lines + ["};"]
        times = self.random.randrange(1, 4)
        return [f"for {self.name('i')} in 0..{times}_u32 {{"] + inner + ["};"]

    def copy(self, scope, array, mutable):
        """A second name with the same contents."""
        copied = Variable(self.name("v"), array.kind, mutable)
        scope.append(copied)
        keyword = "var" if mutable else "let"
        return copied, f"{keyword} {copied.name} = {array.name};"

    # ---- Patterns ----

    def block(self, scope, depth, most):
        lines = []
        for _ in range(self.random.randrange(1, most + 1)):
            lines += self.pattern(scope, depth)
        return lines

    def pattern(self, scope, depth):
        """`scope` gets the new variables."""
        known, mutable = self.arrays(scope), self.arrays(scope, None, True)
        patterns = [(3, self.declare)]
        if known:
            patterns += [(3, self.change_copy), (1, self.hold_in_record)]
        if mutable:
            patterns += [
                (6, self.keep_old),
                (4, self.change_one_read_another),
                (4, self.old_and_new_in_one_call),
                (2, self.only_change),
                (2, self.carry_around_loop),
            ]
        patterns += [(4, self.array_of_its_own)]
        weights, choices = zip(*patterns)
        return self.random.choices(choices, weights)[0](scope, depth)

    def declare(self, scope, depth):
        kind = self.random.choice("AABEu")
        value = self.number(scope) if kind == "u" else self.value(scope, kind)
        new = Variable(self.name("v"), kind, self.chance(0.6))
        scope.append(new)
        return [f"{'var' if new.mutable else 'let'} {new.name} = {value};"]

    def keep_old(self, scope, depth):
        array = self.random.choice(self.arrays(scope, None, True))
        old, line = self.copy(scope, array, self.chance(0.5))
        lines = [line] + self.sometimes(scope, [self.change(scope, array)], depth)
        seen = self.random.sample([old, array], self.random.randrange(1, 3))
        return lines + [self.observe(array) for array in seen]

    def change_copy(self, scope, depth):
        array = self.random.choice(self.arrays(scope))
        copied, line = self.copy(scope, array, True)
        lines = [line] + self.sometimes(scope, [self.change(scope, copied)], depth)
        seen = self.random.sample([copied, array], self.random.randrange(3))
        return lines + [self.observe(array) for array in seen]

    def change_one_read_another(self, scope, depth):
        array = self.random.choice(self.arrays(scope, None, True))
        others = [v for v in self.arrays(scope, array.kind) if v.name != array.name]
        if not others:
            return self.keep_old(scope, depth)
        return [self.change(scope, array), self.observe(self.random.choice(others))]

    def old_and_new_in_one_call(self, scope, depth):
        array = self.random.choice(self.arrays(scope, None, True))
        kept = {("read", array.kind), ("take", array.kind)}
        takers = [f for f in self.functions if ("inout", array.kind) in f.parameters]
        takers = [f for f in takers if kept & set(f.parameters)]
        if not takers:
            return self.keep_old(scope, depth)
        function = self.random.choice(takers)
        old, line = self.copy(scope, array, self.chance(0.3))
        call = self.call(scope, function, array.name, old.name)
        if not call:
            return [line, self.observe(old)]
        lines = [line, self.run(call, function)]
        if self.chance(0.4):
            lines.append(self.observe(self.random.choice([array, old])))
        return lines

    def only_change(self, scope, depth):
        array = self.random.choice(self.arrays(scope, None, True))
        return self.sometimes(scope, [self.change(scope, array)], depth)

    def array_of_its_own(self, scope, depth):
        """The new array may never be used again after the branch that changes it."""
        kind = self.random.choice("AABE")
        makers = [f for f in self.functions if f.result == kind]
        value = None
        if makers and self.chance(0.4):
            value = self.call(scope, self.random.choice(makers))
        array = Variable(self.name("v"), kind, True)
        lines = [f"var {array.name} = {value or self.fresh(scope, kind)};"]
        inner = scope + [array]
        old, line = self.copy(inner, array, False)
        changed = [self.change(inner, array)]
        if self.chance(0.5):
            changed.append(self.observe(array))
        lines += [line] + self.sometimes(inner, changed, depth) + [self.observe(old)]
        if self.chance(0.3):
            scope += [array, old]
        return lines

    def hold_in_record(self, scope, depth):
        array = self.random.choice(self.arrays(scope))
        holder = self.name("h")
        fields = f"x: {array.name}, n: {self.number(scope)}"
        lines = [f"var {holder} = H{array.kind} {{ {fields} }};"]
        if array.mutable:
            lines.append(self.change(scope, array))
        held = Variable(self.name("v"), array.kind, False)
        scope.append(held)
        return lines + [f"let {held.name} = {holder}.x;", self.observe(held)]

    def carry_around_loop(self, scope, depth):
        array = self.random.choice(self.arrays(scope, None, True))
        last, line = self.copy(scope, array, True)
        counter = Variable(self.name("i"), "u", False)
        inner = scope + [counter]
        body = [self.change(inner, array), self.observe(last)]
        if self.chance(0.6):
            body.append(f"{last.name} = {array.name};")
        if depth < 2 and self.chance(0.5):
            body += self.block(inner, depth + 1, 2)
        times = self.random.randrange(1, 4)
        lines = [line, f"for {counter.name} in 0..{times}_u32 {{"]
        lines += ["    " + line for line in body] + ["};"]
        if self.chance(0.7):
            lines.append(self.observe(self.random.choice([last, array])))
        return lines

    # ---- Functions ----

    def result(self, scope, kind):
        if kind == "u":
            return self.number(scope)
        known = self.arrays(scope, kind)
        if known and self.chance(0.9):
            return self.random.choice(known).name
        return self.fresh(scope, kind)

    def function(self):
        name, scope, parameters, declared = self.name("f"), [Variable("acc", "u", True)], [], []
        for _ in range(self.random.randrange(1, 4)):
            kind = self.random.choice("AAABEu")
            mode = "inout" if self.chance(0.3 if kind == "u" else 0.65) else "read"
            if mode == "read" and kind != "u" and self.chance(0.3):
                mode = "take"
            parameter = Variable(self.name("p"), kind, mode == "inout")
            scope.append(parameter)
            parameters.append((mode, kind))
            word = "" if mode == "read" else f"{mode} "
            declared.append(f"{word}{parameter.name}: {TYPES[kind]}")
        result = self.random.choice(["u", "A", "B", "E", "unit", "unit"])
        body = []
        if result != "unit" and self.chance(0.3):
            early = self.result(scope, result)
            body.append(f"if acc % 3 == {self.random.randrange(3)} {{ return {early}; }};")
        body += self.block(scope, 0, self.random.choice([1, 1, 1, 2, 2, 3]))
        arrow = "" if result == "unit" else f" -> {TYPES[result]}"
        head = f"fn {name}({', '.join(declared + ['inout acc: u32'])}){arrow} !{{panic}} {{"
        if result != "unit":
            body.append(self.result(scope, result))
        self.lines += [head] + ["    " + line for line in body] + ["}"]
        self.functions.append(Function(name, parameters, result))

    def trial(self, function):
        """A function that calls another one and reads all that it was given."""
        name, scope, lines, arguments = self.name("t"), [Variable("seed", "u", False)], [], []
        for mode, kind in function.parameters:
            value = self.number(scope) if kind == "u" else self.fresh(scope, kind)
            new = Variable(self.name("v"), kind, True)
            scope.append(new)
            lines.append(f"var {new.name} = {value};")
            arguments.append(("inout " if mode == "inout" else "") + new.name)
        call = f"{function.name}({', '.join(arguments + ['inout acc'])})"
        if function.result == "unit":
            lines.append(f"{call};")
        else:
            new = Variable(self.name("v"), function.result, False)
            scope.append(new)
            lines.append(f"let {new.name} = {call};")
        for variable in scope[1:]:
            number = f"acc = (acc * 7 + {variable.name}) % 99991;"
            lines.append(number if variable.kind == "u" else self.observe(variable))
        head = f"fn {name}(seed: u32, inout acc: u32) !{{panic}} {{"
        self.lines += [head] + ["    " + line for line in lines] + ["}"]
        return name

    def source(self):
        for _ in range(self.random.randrange(8, 16)):
            self.function()
        trials = [self.trial(function) for function in list(self.functions)]
        self.lines += ["fn main(seed: u32) -> u32 !{panic} {", "    var acc = seed;"]
        for i, trial in enumerate(trials):
            self.lines.append(f"    {trial}((seed + {i}) % 97, inout acc);")
        self.lines += ["    acc", "}", ""]
        return "\n".join(self.lines)


def answer(anvl, path, flags, seed):
    command = [anvl, "run", path, *flags, "--", str(seed % 7)]
    result = subprocess.run(command, capture_output=True, text=True, timeout=120)
    if result.returncode == 0:
        return result.stdout.strip()
    lines = [line for line in result.stderr.splitlines() if "generic copies" not in line]
    return f"exit {result.returncode}: {' '.join(lines)}"


def compare(anvl, folder, flags, seed):
    """`refused` is a program that breaks a rule of the language by chance."""
    path = folder / f"arrays-{seed}.anvl"
    path.write_text(Program(seed).source(), encoding="utf-8", newline="")
    expected = answer(anvl, path, [], seed)
    if expected.startswith("exit 1: anvl: source admission failed"):
        path.unlink()
        return "refused", None
    found = answer(anvl, path, flags, seed)
    if found == expected:
        path.unlink()
        return "same", None
    return "different", f"{path}: {expected} in the interpreter, {found} with {' '.join(flags)}"


def main():
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--anvl", type=Path, required=True)
    parser.add_argument("--count", type=int, default=500)
    parser.add_argument("--first", type=int, default=0)
    parser.add_argument("--jobs", type=int, default=max(1, (os.cpu_count() or 2) // 2))
    parser.add_argument("--output", type=Path, help="where programs that differ are kept")
    parser.add_argument("flags", nargs="*", help="after `--`, instead of --native")
    args = parser.parse_args()
    folder = args.output or Path(tempfile.mkdtemp(prefix="anvl-arrays-"))
    folder.mkdir(parents=True, exist_ok=True)
    anvl, flags = args.anvl.resolve(), args.flags or ["--native"]
    seeds = range(args.first, args.first + args.count)
    counts = {"same": 0, "refused": 0, "different": 0}
    with ThreadPoolExecutor(args.jobs) as pool:
        for kind, detail in pool.map(lambda seed: compare(anvl, folder, flags, seed), seeds):
            counts[kind] += 1
            if detail:
                print(detail, flush=True)
    print(", ".join(f"{count} {kind}" for kind, count in counts.items()))
    # Too many refused programs would make the comparison an empty one.
    return counts["different"] > 0 or counts["same"] * 2 < args.count


if __name__ == "__main__":
    sys.exit(main())
