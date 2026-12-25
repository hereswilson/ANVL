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
      ["(".repeat(35) + "1" + ")".repeat(35), /Execution limit exceeded$/],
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
  assert.throws(() => double("a".repeat(20)), /Arena storage limit exceeded$/);
  assert.equal(double("a".repeat(14)), "a".repeat(229376));
  assert.equal(double(""), "");

  const pair = probe("pair", [
    "fn main(input: text) -> (Option<text>, u64) !{alloc} {",
    "    (Option::Some(text::clone(input)), 18446744073709551615_u64)",
    "}",
  ].join("\n"));
  assert.equal(pair("水\n\"\0"), '(Option::Some("水\\n\\"\\0"), 18446744073709551615)');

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
  assert.throws(() => compare("x".repeat(65536)), /Execution limit exceeded$/);
  assert.equal(compare("🦀".repeat(16384)), "32");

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
    fn main(input: text) -> text !{alloc, panic} {
        var v: Vec<text> = vec_new();
        v = vec_push(take v, text::clone(input));
        let copy = match vec_get(take v, 0_usize, map_copy_text) {
            (rest, Option::Some(x)) => { v = take rest; take x },
            _ => panic("get"),
        };
        var out = builder_new();
        var i = 0_usize;
        while i < 2_usize {
            match vec_pop(take v) {
                (rest, Option::Some(x)) => {
                    v = take rest;
                    assert(x == copy);
                    out = builder_append_owned(take out, take x);
                },
                (rest, Option::None) => {
                    v = take rest;
                    out = builder_append_i64(take out, -9223372036854775807_i64 - 1_i64);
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

  // The command line's conversion probes and their answers. Every numeric type
  // and policy must compile. Six probes need a 64-bit usize and one an array.
  const conversions = corpus(compiler, [join(root, "examples/basics/conversions")]);
  assert.deepEqual(conversions.filter(({ status }) => status === "failed"), []);
  assert.equal(conversions.filter(({ status }) => status !== "passed").length, 7);

  writeFileSync(join(scratch, "text-programs.html"), page);
  for (const file of ["calculator.wasm", "stats.wasm", "word_frequency.wasm", "text-programs.html"]) {
    renameSync(join(scratch, file), join(target, file));
  }
  console.log("Open", join(target, "text-programs.html"));
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
