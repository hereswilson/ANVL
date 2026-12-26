// From the repository root, run node examples/text-browser/build.mjs.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { run as corpus } from "./corpus.mjs";
import { load } from "./run.mjs";

const root = fileURLToPath(new URL("../../", import.meta.url));
const target = join(root, "target");
const read = name => readFileSync(new URL(name, import.meta.url), "utf8");
const options = { cwd: root, stdio: "inherit" };
execFileSync("cargo", [
  "build", "--locked", "--profile", "wasm-package", "-p", "anvl-wasm", "--example", "anvl-text",
], options);
const compiler = join(process.env.CARGO_TARGET_DIR || target, "wasm-package", "examples",
  process.platform === "win32" ? "anvl-text.exe" : "anvl-text");
mkdirSync(target, { recursive: true });
const scratch = mkdtempSync(join(target, "text-programs-"));
function compile(name, source, flags = []) {
  const path = join(scratch, name + ".wasm");
  execFileSync(compiler, [source, path, ...flags], options);
  const bytes = readFileSync(path);
  assert.deepEqual(WebAssembly.Module.imports(new WebAssembly.Module(bytes)), []);
  return bytes;
}

function probe(name, source, flags) {
  const file = join(scratch, name + ".anvl");
  writeFileSync(file, "module main;\n" + source);
  return load(compile(name, file, flags));
}

try {
  let page = read("index.html").replace("__ANVL_RUN__", () => read("run.mjs"));
  const stats = "Stats { count: 5, min: -7, max: 42, sum: 76 }";
  // Reuse each instance across successes, application errors and Wasm traps.
  // Expected values are literals, independent of all compiler backends.
  for (const [name, source, checks, flags] of [
    ["calculator", "calculator.anvl", [
      ["12+3*(4-1)", "21"],
      ["20 / -3 / 2", "-3"],
      ["-9223372036854775808", "-9223372036854775808"],
      ["-9223372036854775808/-1", /program panicked: Overflow$/],
      ["3037000500*3037000500", /program panicked: Overflow$/],
      ["7/(2-2)", /CalcError::DivideByZero$/],
      ["1 + 🍉", /CalcError::ExpectedNumber\(4\)$/],
      ["(".repeat(35) + "1" + ")".repeat(35), "1"],
      ["(".repeat(20000) + "1" + ")".repeat(20000), /Call depth limit exceeded in `\w+` \(calculator\.anvl:\d+:4\)$/],
      [Uint8Array.of(0xed, 0xa0, 0x80), /Invalid UTF-8 input$/],
      [" ".repeat(65535) + "1", "1"],
    ]],
    ["stats", "stats/main.anvl", [
      [read("../stats/sample.csv"), stats],
      ["[1,2,]", /DataError::ExpectedInteger\(5\)$/],
      ["-2147483648\r\n2147483647\r\n", "Stats { count: 2, min: -2147483648, max: 2147483647, sum: -1 }"],
      ["1\n".repeat(2048), "Stats { count: 2048, min: 1, max: 1, sum: 2048 }"],
      ["1\n".repeat(2048) + "1", /DataError::TooLarge$/],
      [read("../stats/sample.json"), stats],
    ]],
    ["word_frequency", "word_frequency.anvl", [
      ["tea 水 tea 🦀 水", "tea 2\n水 2\n🦀 1"],
      ["", ""],
      ["\t\r\n \v\f", ""],
      ["ba a\nA\tba a!\ra ba", "ba 3\na 2\nA 1\na! 1"],
      ["\ufeffé\0 🐈 \ufeffé\0", "\ufeffé\0 2\n🐈 1"],
      ["é e\u0301 A\u00a0B é", "é 2\ne\u0301 1\nA\u00a0B 1"],
      [Uint8Array.of(0xf4, 0x90, 0x80, 0x80), /Invalid UTF-8 input$/],
      ["λ ".repeat(13), "λ 13"],
    ], ["--std"]],
  ]) {
    const bytes = compile(name, "examples/" + source, flags);
    const run = load(bytes);
    for (const [input, expected] of checks) {
      if (expected instanceof RegExp) assert.throws(() => run(input), expected);
      else assert.equal(run(input), expected);
    }
    page = page.replace("__" + name + "__", bytes.toString("base64"));
  }

  // Exercise the same instance after each trap. Using an input-dependent
  // loop distinguishes arena exhaustion from the block execution limit.
  const double = probe("double", [
    "fn main(input: text) -> text !{alloc, panic} {",
    '    if input == "panic" { panic("stop"); };',
    '    assert(input != "assert");',
    "    var value = text::clone(input);",
    "    assert(value == input);",
    "    var i = 0_usize;",
    "    while i < text::byte_len(input) {",
    "        value = text::concat(value, value);",
    "        i = i + 1_usize;",
    "    };",
    "    take value",
    "}",
  ].join("\n"));
  assert.equal(double("🦀"), "🦀".repeat(16));
  assert.throws(() => double("panic"), /program panicked: Explicit$/);
  assert.throws(() => double("assert"), /program panicked: AssertionFailed$/);
  assert.equal(double("α"), "αααα");
  assert.throws(() => double("a".repeat(20)), /Arena storage limit exceeded in `main` \(double\.anvl:2:4\)$/);
  assert.equal(double("a".repeat(14)), "a".repeat(229376));
  assert.equal(double(""), "");

  const pair = probe("pair", [
    "fn main(input: text) -> (Option<text>, u64) !{alloc} {",
    "    (Option::Some(text::clone(input)), 18446744073709551615_u64)",
    "}",
  ].join("\n"));
  assert.equal(pair("水\n\"\0"), '(Option::Some("水\\n\\"\\0"), 18446744073709551615)');

  const piece = probe("piece", `
    fn main(input: text) -> (Option<text>, Option<text>, usize) !{alloc} {
        let size = match text::slice(input, 1, 3) { Option::Some(t) => text::byte_len(t), Option::None => 99, };
        (text::slice(input, 1, 3), text::slice(input, 2, 1), size)
    }`);
  for (const input of ["", "ab", "abc", "aé🦀水", "🦀é水"]) {
    const part = [...input].slice(1, 3).join("");
    const there = [...input].length >= 3;
    const size = there ? Buffer.byteLength(part) : 99;
    assert.equal(piece(input), `(${there ? `Option::Some("${part}")` : "Option::None"}, Option::None, ${size})`);
  }

  // A unit case must skip the unused cells before the trailing boolean.
  // A pair of arguments and a single tuple argument print differently.
  const payload = probe("payload", `
    enum Value { Empty, Duo(text, usize), Nested((text, usize)), }
    fn main(input: text) -> (Value, bool) !{alloc} {
        let n = text::byte_len(input);
        if n == 0_usize { return (Value::Empty, false); };
        if n == 2_usize { return (Value::Duo(text::clone(input), n), true); };
        (Value::Nested((text::clone(input), n)), true)
    }`);
  assert.equal(payload(""), "(Value::Empty, false)");
  assert.equal(payload("xy"), '(Value::Duo("xy", 2), true)');
  assert.equal(payload("🦀"), '(Value::Nested(("🦀", 4)), true)');

  const named = probe("named", `
    enum Shape { Box { w: usize, h: usize, }, Tag { name: text, }, Dot, }
    fn area(shape: Shape) -> usize !{panic} {
        match shape { Shape::Box { h, w } => w * h, Shape::Tag { name } => text::byte_len(name), Shape::Dot => 0_usize, }
    }
    fn main(input: text) -> (Shape, usize, Shape, Shape) !{alloc, panic} {
        let n = text::byte_len(input);
        let shape = Shape::Box { w: n, h: n + 1_usize };
        let size = area(shape) + area(Shape::Tag { name: text::clone(input) });
        (take shape, size, Shape::Tag { name: text::clone(input) }, Shape::Dot)
    }`);
  assert.equal(named("abc"), '(Shape::Box { w: 3, h: 4 }, 15, Shape::Tag { name: "abc" }, Shape::Dot)');

  // Same block count and byte length, different numbers of scalars compared.
  const compare = probe("compare", `
    fn main(input: text) -> usize !{alloc, panic} {
        let copy = text::clone(input);
        var i = 0_usize;
        while i < 32_usize {
            assert(copy == input);
            i = i + 1_usize;
        };
        i
    }`);
  assert.throws(() => compare("x".repeat(65536)), /Execution limit exceeded in `main` \(compare\.anvl:3:8\)$/);
  assert.equal(compare("🦀".repeat(16384)), "32");

  // The page chooses the limit. Each turn runs the same blocks, so twice the
  // turns need twice the work. The error names the function that ran out.
  const spin = readFileSync(join(root, "examples/basics/app_feedback/reports/long_loop.anvl"));
  writeFileSync(join(scratch, "long_loop.anvl"), spin);
  const loop = compile("long_loop", join(scratch, "long_loop.anvl"));
  assert.throws(() => load(loop)("x".repeat(1000)), /Execution limit exceeded in `spin` \(long_loop\.anvl:4:4\)$/);
  assert.equal(load(loop, { work: 50_000_000 })("x".repeat(1000)), "5000000");
  assert.equal(load(loop, { work: 0xffff_ffff })("x".repeat(1000)), "5000000");
  assert.throws(() => load(loop, { work: 100 })("x"), /Execution limit exceeded in `spin`/);

  // What a page needs for a program that returns text, without the adapter.
  const echo = compile("echo", (() => {
    const file = join(scratch, "echo.anvl");
    writeFileSync(file, 'module main;\nfn main(src: text) -> text !{alloc} { text::concat(src, "é\\0水🦀") }\n');
    return file;
  })());
  const { memory, run } = new WebAssembly.Instance(new WebAssembly.Module(echo)).exports;
  for (const input of ["", "\ufeffa\0", "\u007f\u0080\u07ff\u0800\uffff\u{10000}\u{10ffff}", "水".repeat(21845)]) {
    const { written } = new TextEncoder().encodeInto(input, new Uint8Array(memory.buffer, 0, 65536));
    const at = run(written);
    const size = new DataView(memory.buffer).getUint32(at, true);
    const output = new TextDecoder("utf-8", { ignoreBOM: true }).decode(new Uint8Array(memory.buffer, at + 4, size));
    assert.equal(output, input + "é\0水🦀");
    assert.equal(load(echo)(input), output);
  }

  // Deep recursion must stop at ANVL's own limit, at the same depth in every
  // engine mode, and never at the engine's stack.
  const deep = [["narrow", `
    fn deep(n: usize) -> usize !{panic} { if n == 0_usize { 0_usize } else { deep(n - 1_usize) + 1_usize } }
    fn main(src: text) -> usize !{panic} { deep(text::byte_len(src)) }`], ["wide", `
    struct Wide { a: i64, b: i64, c: (i64, i64, i64, i64, i64, i64), }
    struct Two { x: Wide, y: Wide, }
    fn deep(n: usize, w: Wide, v: Two) -> Wide !{panic} {
        if n == 0_usize { return w; };
        let below = deep(n - 1_usize, v.x, Two { x: v.y, y: w });
        Wide { a: below.a + v.x.b, b: v.y.a, c: w.c }
    }
    fn main(src: text) -> i64 !{panic} {
        let w = Wide { a: 1_i64, b: 1_i64, c: (1_i64, 2_i64, 3_i64, 4_i64, 5_i64, 6_i64) };
        deep(text::byte_len(src), w, Two { x: w, y: w }).a
    }`]].map(([name, source]) => {
    const file = join(scratch, name + ".anvl");
    writeFileSync(file, "module main;" + source);
    compile(name, file);
    return join(scratch, name + ".wasm");
  });
  const depths = [[], ["--liftoff-only"], ["--no-liftoff"]].map(mode => execFileSync(process.execPath,
    [...mode, fileURLToPath(new URL("depth.mjs", import.meta.url)), ...deep], { encoding: "utf8" }));
  assert.equal(new Set(depths).size, 1, depths.join());
  const [narrow, wide] = JSON.parse(depths[0]);
  assert(narrow > 1000 && wide > 200, depths[0]);

  // Hold two 32-cell boxes at once. At 65536 iterations even losing one
  // link per iteration would exhaust the 16 MiB arena. The saved text
  // overlaps old slots on the call after a trap if free lists survive it.
  const recycle = probe("recycle", `
    struct Four { a: usize, b: usize, c: usize, d: usize, }
    struct Block { p: Four, q: Four, r: Four, s: Four, }

    fn unwrap(take x: Box<usize>) -> usize { unbox(take x) }
    fn check(inout sum: usize, take v: Box<usize>, f: fn(take Box<usize>) -> usize) -> unit !{panic} {
        sum = sum - f(take v);
    }
    fn main(input: text) -> usize !{alloc, panic} {
        let n = text::byte_len(input);
        // Recycling the small slot as a wide one would overwrite pin.
        let small = box(n + 1_usize);
        let pin = box(n);
        let saved = text::clone(input);
        assert(unbox(take small) == n + 1_usize);
        var i = 0_usize;
        var sum = 0_usize;
        while i < n {
            let row = Four { a: i, b: 2_usize, c: 3_usize, d: 4_usize };
            let block = Block { p: row, q: row, r: row, s: row };
            let wide = box((block, block));
            let marker = Four { a: n, b: 0_usize, c: 0_usize, d: 0_usize };
            let other = box((Block { p: marker, q: marker, r: marker, s: marker }, block));
            let guard = box(i + 1_usize);
            let a = match unbox(take wide) { (left, right) => left.q.a + right.s.d, };
            match unbox(take other) { (first, last) => assert(first.q.a == n && last.s.a == i), };
            sum = sum + a;
            check(inout sum, take guard, unwrap);
            i = i + 1_usize;
        };
        assert(n != 3_usize);
        assert(unbox(take pin) == n);
        assert(saved == input);
        let nested = box(box(n));
        let inner = unbox(take nested);
        let fresh = box(7_usize);
        assert(unbox(take inner) == n);
        assert(unbox(take fresh) == 7_usize);
        sum
    }`);
  assert.throws(() => recycle("abc"), /program panicked: AssertionFailed$/);
  assert.equal(recycle("x".repeat(65536)), "196608");
  assert.equal(recycle("🦀"), "12");

  // Both arms restore the moved vector. The synthetic failure edge
  // must not erase the reassignment at the control-flow join.
  const drain = probe("drain", `
    fn last(take v: Vec<text>) -> (Vec<text>, Option<text>) !{alloc, panic} {
        var rest = take v;
        let item = vec_pop(inout rest);
        (take rest, take item)
    }
    fn main(input: text) -> text !{alloc, panic} {
        var v: Vec<text> = vec_new();
        vec_push(inout v, text::clone(input));
        let copy = match vec_get(inout v, 0_usize, map_copy_text) {
            Option::Some(x) => take x,
            Option::None => panic("get"),
        };
        var out = builder_new();
        var i = 0_usize;
        while i < 2_usize {
            match last(take v) {
                (rest, Option::Some(x)) => {
                    v = take rest;
                    assert(x == copy);
                    builder_append_owned(inout out, take x);
                },
                (rest, Option::None) => {
                    v = take rest;
                    builder_append_i64(inout out, -9223372036854775807_i64 - 1_i64);
                },
            };
            i = i + 1_usize;
        };
        assert(vec_len(v) == 0_usize);
        builder_finish(take out)
    }`, ["--std"]);
  assert.equal(drain("λ🦀"), "λ🦀-9223372036854775808");

  const unsigned = probe("unsigned", `
    fn main(input: text) -> u64 !{panic} {
        let n = u64(text::byte_len(input));
        let max = 18446744073709551615_u64;
        if n == 0_u64 { return max + 1_u64; };
        if n == 1_u64 { return n - 2_u64; };
        if n == 2_u64 { return max * n; };
        max / n + max % n
    }`);
  for (const s of ["", "x", "xx"]) assert.throws(() => unsigned(s), /program panicked: Overflow$/);
  assert.equal(unsigned("🦀"), "4611686018427387906");

  // Here usize has 32 bits, so 2^32 + 1 fails, wraps to 1 or stops at the
  // greatest usize. The command line's 64-bit usize would keep it.
  const sizes = probe("sizes", `
    fn fits(n: u64) -> bool { match usize::checked_from(n) { Option::Some(_) => true, Option::None => false, } }
    fn main(input: text) -> (i64, usize, usize, bool, usize) !{panic} {
        let n = text::byte_len(input);
        let wide = 4294967295_u64 + u64(n);
        let exact = if n < 3_usize { 0_usize } else { usize(wide) };
        (i64(n) - 5_i64, usize::wrapping_from(wide), usize::saturating_from(wide), fits(wide), exact)
    }`);
  assert.equal(sizes(""), "(-5, 4294967295, 4294967295, true, 0)");
  assert.equal(sizes("ab"), "(-3, 1, 4294967295, false, 0)");
  assert.throws(() => sizes("abc"), /program panicked: Overflow$/);

  // Each element has cells of its own, so an update never reaches a copy. An
  // index past the end panics before anything is written.
  const arrays = probe("arrays", `
    struct Row { tag: u32, cells: [i64; 3], }
    fn bump(inout rows: [Row; 2], row: usize, cell: usize) -> i64 !{panic} {
        rows[row].cells[cell] = rows[row].cells[cell] + 100_i64;
        rows[row].cells[cell]
    }
    fn first(rows: [Row; 2]) -> [i64; 3] !{panic} { rows[0_usize].cells }
    fn main(src: text) -> ([Row; 2], [i64; 3], bool, [char; 2], [u8; 0], i64) !{panic} {
        let n = text::byte_len(src);
        let row = Row { tag: 7_u32, cells: [1_i64, 2_i64, 3_i64] };
        var rows = [row; 2];
        let before = rows;
        let seen = bump(inout rows, 1_usize, n);
        rows[0_usize] = Row { tag: 8_u32, cells: [i64(n); 3] };
        let letters = ['a', 'é'];
        (rows, first(before), before == [row, row] && rows != before, letters, [], seen)
    }`);
  assert.equal(arrays("ab"), "([Row { tag: 8, cells: [2, 2, 2] }, Row { tag: 7, cells: [1, 2, 103] }], "
    + "[1, 2, 3], true, ['a', 'é'], [], 103)");
  assert.throws(() => arrays("abc"), /program panicked: Bounds$/);
  assert.equal(arrays(""), "([Row { tag: 8, cells: [0, 0, 0] }, Row { tag: 7, cells: [101, 2, 3] }], "
    + "[1, 2, 3], true, ['a', 'é'], [], 101)");

  // The command line's conversion probes and their answers. Every numeric type
  // and policy must compile. Six probes need a 64-bit usize.
  const conversions = corpus(compiler, [join(root, "examples/basics/conversions")]);
  assert.deepEqual(conversions.filter(({ status }) => status === "failed"), []);
  assert.equal(conversions.filter(({ status }) => status !== "passed").length, 6);

  writeFileSync(join(scratch, "text-programs.html"), page);
  for (const file of ["calculator.wasm", "stats.wasm", "word_frequency.wasm", "text-programs.html"]) {
    renameSync(join(scratch, file), join(target, file));
  }
  console.log("Open", join(target, "text-programs.html"));
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
