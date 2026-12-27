"""Break the compiler's riskiest checks one at a time and require a test to notice.

A check that nobody has seen fail proves little. Each entry below puts one mistake into
a copy of the source, runs the tests that should notice it and takes it out again.

    python tools/break_checks.py              # every mistake
    python tools/break_checks.py slice loop   # those with one of these words in the name
    python tools/break_checks.py --list

Run it after changing one of these checks or its tests. Add an entry when a check would
give wrong answers without an error. The copy and its build stay in target/break-checks.
"""

import argparse
from pathlib import Path
import re
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parent.parent
WORK = ROOT / "target" / "break-checks"
COPY = WORK / "source"

# Which tests should notice. The last one runs random programs instead.
TESTS = {
    "types": "-p anvl-type --test type_checking",
    "owners": "-p anvl-type --test affine_flow --test access_checking",
    "loops": "-p anvl-elaborate --test source_records_text",
    "text": "-p anvl-runtime --lib text",
    "slices": "-p anvl-native --features native-dev --lib native_slices",
    "boxes": "-p anvl-elaborate --test source_boxes",
    "counted": "-p anvl-native --features native-dev --lib ordinary",
    "code": "--release -p anvl-elaborate --features cli --test bootstrap_steps bootstrap_llvm",
    "files": "--release -p anvl-elaborate --features cli --test bootstrap_lexer bootstrap_program",
    "random": "tools/random_arrays.py --first 70000 --count 400",
}

TYPE = "crates/anvl-type/src/lib.rs"
MATCH = "crates/anvl-type/src/pattern.rs"
OWNER = "crates/anvl-type/src/ownership.rs"
TEXT = "crates/anvl-runtime/src/text.rs"
SSA = "crates/anvl-ssa/src/lib.rs"
HELPER = "crates/anvl-native/src/shared/native_owned_runtime.h"
WORKER = "crates/anvl-native/src/shared/native/process.rs"
CODE = "crates/anvl-native/src/shared/native/codegen.rs"
PROOF = "crates/anvl-native/src/shared/native/codegen/inout.rs"
LENT = "crates/anvl-native/src/shared/native/codegen/arrays.rs"
# The compiler in ANVL.
ANVL = "examples/bootstrap/"
DRIVER = "crates/anvl-elaborate/examples/support/bootstrap_program.rs"
SHORT = "crates/anvl-elaborate/examples/support/bootstrap_short.rs"

# Name, tests, file, the right code and the mistake.
MISTAKES = [
    ("number: takes the type of a value that is no number", "types", MATCH,
     "return numeric_type(&ty).then_some(ty);", "return Some(ty);"),
    ("number: a call that waits for its type decides", "types", TYPE,
     "Some(SyntaxKind::Path) => open_path(node, module, environment),",
     "Some(SyntaxKind::Path) => false && open_path(node, module, environment),"),
    ("number: code that never finishes decides", "types", MATCH,
     "if let Some(ty) = ty\n            && ty != CanonicalType::Primitive(PrimitiveType::Never)\n",
     "if let Some(ty) = ty\n"),
    ("number: one with a type on it counts as plain", "types", TYPE,
     ".is_some_and(|text| integer_suffix_type(text).is_none()),", ".is_some(),"),
    ("loop: the wanted type does not reach a `break`", "types", TYPE,
     "let wanted = exit.as_ref().and_then(LoopExit::wanted);",
     "let wanted = exit.as_ref().and_then(|_| None::<CanonicalType>);"),
    ("loop: one that gives no value gets a type", "loops", TYPE,
     "if ty.is_some() && never_finishes(&expression, module, checker) {",
     "if ty.is_none() && never_finishes(&expression, module, checker) {"),
    ("owner: a taken value is still there", "owners", OWNER,
     "root.initialized = false;\n                    Some(CheckedOperationKind::Move)",
     "Some(CheckedOperationKind::Move)"),
    ("owner: a value left on one path counts as left on all", "owners", OWNER,
     "root.initialized = reachable.iter().all(", "root.initialized = reachable.iter().any("),
    ("owner: an unknown index counts as another element", "owners", OWNER,
     "(PlaceSegment::Index(Some(left)), PlaceSegment::Index(Some(right)))\n                if left != right =>",
     "(PlaceSegment::Index(left), PlaceSegment::Index(right))\n                if left != right || left.is_none() =>"),
    ("owner: the left side of `==` may change", "owners", OWNER,
     "&& syntax_kind(node) == Some(SyntaxKind::Equality)",
     "&& syntax_kind(node) == Some(SyntaxKind::Comparison)"),
    ("owner: an `inout` value need not come back", "owners", OWNER,
     "let empty = flow.reachable\n", "let empty = !flow.reachable\n"),
    ("box: what it holds leaves without `take`", "boxes", OWNER,
     "&& (!context.owns()\n", "&& (true || !context.owns()\n"),
    ("box: it may change while something reads what it holds", "boxes", OWNER,
     "        place.segments.push(PlaceSegment::Contents);\n        let held",
     "        place.root = format!(\"in {}\", place.root).into();\n        let held"),
    ("box: what it holds may be passed as `inout`", "boxes", OWNER,
     "&& normalized.segments.contains(&PlaceSegment::Contents)\n", "&& normalized.segments.is_empty()\n"),
    ("box: a match gives away what it only reads", "boxes", SSA,
     "        // Reading a field gives a view of a value that its record still owns.\n        let field = matches!(\n            self.graph.nodes()[scrutinee.get() as usize].operation(),\n            SemanticOp::ProjectField { .. } | SemanticOp::Contents { .. }\n",
     "        let field = matches!(\n            self.graph.nodes()[scrutinee.get() as usize].operation(),\n            SemanticOp::ProjectField { .. }\n"),
    ("counted: a run gets one allocation too many", "counted", HELPER,
     "if (allocation_ordinal>=local_receipts) {", "if (allocation_ordinal>local_receipts) {"),
    ("counted: a run that may fail keeps no record", "counted", WORKER,
     "if operation.is_fallible() {\n                    return false;\n                }\n", ""),
    ("counted: a planned failure is ignored", "counted", WORKER,
     "            && input.allocator().is_empty()\n", ""),
    ("slice: the end may lie past the text", "text", TEXT,
     "let last = self.offset(end)?;", "let last = self.offset(end).unwrap_or(self.as_str().len());"),
    ("slice: compiled code accepts an end past the text", "slices", CODE,
     "let absent = self.b.ins().bor(missing, reversed);",
     "let absent = self.b.ins().band(missing, reversed);"),
    ("slice: compiled code accepts an end before the start", "slices", CODE,
     "let absent = self.b.ins().bor(missing, reversed);",
     "let absent = self.b.ins().bor(missing, missing);\n                let _ = reversed;"),
    ("slice: each position is counted from the beginning", "slices", HELPER,
     "if (index-found>TEXT_STRIDE) text_seek(", "if (index-found>TEXT_STRIDE && !index) text_seek("),
    ("array: a reader gets the buffer after it changed", "random", PROOF,
     "if held != Held::Version(version) {\n                            return None;\n                        }\n                        if let Op::ArraySet { result, .. } = *op {",
     "if held != Held::Version(version) && matches!(op, Op::ArraySet { .. }) {\n                            return None;\n                        }\n                        if let Op::ArraySet { result, .. } = *op {"),
    ("array: a call that changes one leaves it as it was", "random", PROOF,
     "held = Held::Written(address);\n", ""),
    ("array: a change to a copy reaches the caller", "random", PROOF,
     "if read || (parameter.is_some() && !ours) {", "if read {"),
    ("array: a call reads and changes the same one", "random", PROOF,
     "if read || (parameter.is_some() && !ours) {", "if parameter.is_some() && !ours {"),
    ("array: a change is not handed back", "random", PROOF,
     "if parameter.is_some() && !committed(&addresses, result, tail) {",
     "if parameter.is_none() && !committed(&addresses, result, tail) {"),
    ("array: a record keeps the shared buffer", "random", PROOF,
     ".any(|r| versions.contains_key(r))\n", ".any(|r| versions.contains_key(r) && false)\n"),
    ("code: a number that is too large goes on", "code", ANVL + "numeric.anvl",
     "result, true);\n    fails_if(inout n, failed, step, OVERFLOW);",
     "result, true);\n    fails_if(inout n, Operand::Truth(false), step, OVERFLOW);"),
    ("code: a number can be shifted by all of its bits", "code", ANVL + "numeric.anvl",
     '"icmp uge ", b.layout', '"icmp ugt ", b.layout'),
    ("code: the lowest number can be divided by -1", "code", ANVL + "numeric.anvl",
     'inout n, "or", "i1", zero, over);', 'inout n, "or", "i1", zero, zero);'),
    ("code: the highest number does not fit into its type", "code", ANVL + "numeric.anvl",
     '"icmp sle i128 "', '"icmp slt i128 "'),
    ("code: fractions that are no number are not all the same", "code", ANVL + "numeric.anvl",
     "i64 9221120237041090560", "i64 -2251799813685248"),
    ("code: a failure names the step behind it", "code", ANVL + "numeric.anvl",
     "n.why = step * 8 + reason;", "n.why = (step + 1) * 8 + reason;"),
    ("code: an index can be one too large", "code", ANVL + "compose.anvl",
     '"icmp uge i64 "', '"icmp ugt i64 "'),
    ("code: the rest of a value is never dropped", "code", ANVL + "compose.anvl",
     "if taken == NONE { drop_at(inout out, inout page, src, layouts, parts, inout n, ty, base, offset); return; };",
     "if taken == NONE { return; };"),
    ("code: only the first parts of two values are compared", "code", ANVL + "equals.anvl",
     "for i in 0..layout.count {\n        let part", "for i in 0..1_u32 {\n        let part"),
    ("code: two values that are needed share their room", "code", ANVL + "storage.anvl",
     "|| meets_any(clashes, first, members, second) || meets_any(clashes, second, members, first)", ""),
    ("code: a call writes where it still reads", "code", ANVL + "storage.anvl",
     "note_clash(inout clashes, values[usize(new)].spot, others);", ""),
    ("code: a value overwrites the parts that it is built from", "code", ANVL + "storage.anvl",
     "!builds || !is_there(", "!builds && !is_there("),
    ("code: an update overwrites its new element", "code", ANVL + "storage.anvl",
     "return !is_owner(values, old) || values[usize(old)].root != values[usize(step.value)].root;", "return false;"),
    ("code: the end of a function overwrites what it gives back", "code", ANVL + "storage.anvl",
     "if end.act != Act::Return { return; };", "if end.act == Act::Return { return; };"),
    ("code: values that change places overwrite each other", "code", ANVL + "llvm.anvl",
     "in_the_way = in_the_way || moves", "in_the_way = in_the_way && moves"),
    ("code: a function takes any room", "code", ANVL + "llvm.anvl",
     "if room > MOST_ROOM { return false; };", ""),
    ("code: a part of a long text is lost", "code", ANVL + "page.anvl",
     "inout shown, page.count);", "inout shown, page.count + 1);"),
    ("code: a function keeps what the one before knew", "code", ANVL + "llvm.anvl",
     "        for i in 0..f.values { o[usize(i)] = Operand::Own; };\n", ""),
    ("code: what a call has changed is only its result", "code", SHORT,
     "**given == \"ok\").count() > 1;\n            let value", "**given == \"ok\").count() > 9;\n            let value"),
    ("code: two arguments of one type count once", "code", DRIVER,
     """} else if line.starts_with("takes ")\n                || """, "} else if "),
    ("code: the steps of later functions count from zero again", "code", DRIVER,
     "places.push((steps, String::new()));", "places.push((0, String::new()));"),
    ("files: a declaration needs only those before it", "files", ANVL + "interface.anvl",
     "(declared < first || declared >= end)", "declared < first"),
    ("files: a name that a file passes on is its own", "files", ANVL + "outline.anvl",
     '"\\npub use "', '"\\nuse "'),
]


def copy_source():
    """Bring the copy up to date. Files that did not change keep their time stamps."""
    listed = subprocess.run(["git", "ls-files", "-z", "-co", "--exclude-standard"], cwd=ROOT,
                            capture_output=True, check=True).stdout.decode().split("\0")
    names = {name for name in listed if name and (ROOT / name).is_file()}
    for old in [path for path in COPY.rglob("*") if path.is_file()]:
        if old.relative_to(COPY).as_posix() not in names:
            old.unlink()
    for name in names:
        source, target = ROOT / name, COPY / name
        content = source.read_bytes()
        if not target.is_file() or target.read_bytes() != content:
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(source, target)


def cargo(*arguments):
    command = ["cargo", *arguments, "--locked", "--target-dir", str(WORK / "build")]
    return subprocess.run(command, cwd=COPY, capture_output=True, text=True,
                          encoding="utf-8", errors="replace")


def run(test):
    """Whether the tests pass, and in a few words what happened."""
    arguments = TESTS[test].split()
    if test == "random":
        built = cargo("build", "--release", "-p", "anvl-elaborate", "--features", "cli", "--bin", "anvl")
        if built.returncode:
            return None, first_error(built)
        compiler = WORK / "build" / "release" / ("anvl.exe" if sys.platform == "win32" else "anvl")
        done = subprocess.run([sys.executable, *arguments, "--anvl", str(compiler)], cwd=COPY,
                              capture_output=True, text=True, encoding="utf-8", errors="replace")
        return done.returncode == 0, (done.stdout.strip().splitlines() or ["no output"])[-1]
    built = cargo("test", "--no-run", *arguments)
    if built.returncode:
        return None, first_error(built)
    done = cargo("test", "--no-fail-fast", *arguments)
    failed = sorted(set(re.findall(r"^test (\S+) \.\.\. FAILED", done.stdout, re.M)))
    ran = sum(int(count) for count in re.findall(r"^test result: .*? (\d+) passed", done.stdout, re.M))
    if done.returncode:
        return False, ", ".join(name.rsplit("::")[-1] for name in failed) or "the tests stopped"
    return ran > 0, f"{ran} tests passed"


def first_error(done):
    lines = [line for line in done.stderr.splitlines() if line.startswith("error")]
    return (lines or ["cargo failed"])[0]


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("words", nargs="*")
    parser.add_argument("--list", action="store_true")
    options = parser.parse_args()
    sys.stdout.reconfigure(encoding="utf-8")
    chosen = [mistake for mistake in MISTAKES
              if not options.words or any(word in mistake[0] for word in options.words)]
    if options.list or not chosen:
        for name, test, *_ in chosen or MISTAKES:
            print(f"{test:7} {name}")
        return 0 if chosen else 2
    # Two runs in one copy would undo each other's mistakes.
    WORK.mkdir(parents=True, exist_ok=True)
    lock = WORK / "running"
    try:
        lock.open("x").close()
    except FileExistsError:
        print(f"Another run is using the copy. If that is not so, delete {lock}.")
        return 2
    try:
        return try_all(chosen)
    finally:
        lock.unlink()


def try_all(chosen):
    copy_source()
    bad = 0
    for test in dict.fromkeys(mistake[1] for mistake in chosen):
        passed, note = run(test)
        print(f"{'passes' if passed else 'FAILS':7} {test} without a mistake: {note}", flush=True)
        if not passed:
            return 1
    for name, test, file, right, wrong in chosen:
        path = COPY / file
        text = path.read_text(encoding="utf-8")
        if text.count(right) != 1:
            print(f"OLD     {name}: {file} no longer has that code once", flush=True)
            bad += 1
            continue
        path.write_text(text.replace(right, wrong), encoding="utf-8", newline="\n")
        try:
            passed, note = run(test)
        finally:
            path.write_text(text, encoding="utf-8", newline="\n")
        verdict = {False: "caught", True: "MISSED", None: "BROKEN"}[passed]
        bad += verdict != "caught"
        print(f"{verdict:7} {name}: {note}", flush=True)
    print(f"{len(chosen) - bad} of {len(chosen)} mistakes were noticed")
    return bad > 0


if __name__ == "__main__":
    sys.exit(main())
