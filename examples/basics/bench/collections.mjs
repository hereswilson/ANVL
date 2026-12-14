// node examples/basics/bench/collections.mjs <freshly built anvl-text compiler>
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { cpus } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { load } from "../../text-browser/run.mjs";

if (process.argv.length !== 3) throw new Error("usage: node collections.mjs PATH_TO_ANVL_TEXT");
const compiler = resolve(process.argv[2]);
const root = fileURLToPath(new URL("../../../", import.meta.url));
const { goals } = JSON.parse(readFileSync(new URL("./bench.json", import.meta.url), "utf8"));
const trials = 101;
const sizes = [9, 33, 129]; // Just over powers of two, including a partial final chunk.

// The three collection kernels take one ASCII byte per iteration.
function vector(input) {
  const values = [];
  for (let i = 1; i <= input.length; i++) values.push(i);
  let sum = 0;
  for (let i = 1; i <= input.length; i++) sum += i * values.pop();
  return String(sum);
}

function map(input) {
  const entries = new Map();
  for (let i = 0; i < input.length; i++) entries.set(i, i + 1);
  let sum = 0;
  for (let i = input.length; i > 0; i--) sum += i * entries.get(i - 1);
  return String(sum);
}

function builder(input) {
  const parts = [];
  for (let i = 0; i < input.length; i++) parts.push(i % 2 === 0 ? "λ" : "🦀");
  return parts.join("");
}

function frequency(input) {
  const counts = new Map();
  for (const word of input.match(/[^ \t-\r]+/gu) ?? []) {
    counts.set(word, (counts.get(word) ?? 0) + 1);
  }
  const lines = [];
  for (const [word, count] of counts) lines.push(`${word} ${count}`);
  return lines.join("\n");
}

// Both mixes use three-byte keys in reverse lexical order and tabs.
// Derive counts from the repetition period independently of either counter.
function words(n, period) {
  const keys = Array.from({ length: period }, (_, i) => "w" + i.toString(36).padStart(2, "0")).reverse();
  const input = Array.from({ length: n }, (_, i) => keys[i % period]).join("\t");
  const expected = keys.map((key, i) => `${key} ${Math.ceil((n - i) / period)}`).join("\n");
  return [input, expected];
}

function cases({ vec, map: lookup, builder: build, words: count }) {
  return sizes.flatMap(n => [
    ["push + pop", n, vec, vector, "x".repeat(n), String(n * (n + 1) * (n + 2) / 6)],
    ["put + get", n, lookup, map, "x".repeat(n), String(n * (n + 1) * (2 * n + 1) / 6)],
    ["append + finish", n, build, builder, "x".repeat(n), "λ🦀".repeat(Math.floor(n / 2)) + (n % 2 ? "λ" : "")],
    ["words repeated", n, count, frequency, ...words(n, 4)],
    ["words distinct", n, count, frequency, ...words(n, n)],
  ]);
}

function sampler(fn, input, expected) {
  // Validate warmups and every timed result. Keep the checks outside the interval.
  for (let i = 0; i < 32; i++) assert.equal(fn(input), expected);
  let calls = 1;
  const samples = [];
  function batch() {
    const answers = new Array(calls);
    const start = performance.now();
    for (let i = 0; i < calls; i++) answers[i] = fn(input);
    const elapsed = performance.now() - start;
    for (const answer of answers) assert.equal(answer, expected);
    return elapsed;
  }
  while (calls < 65536 && batch() < 2) calls *= 2;
  return {
    run() { samples.push(1000 * batch() / calls); },
    summary() {
      samples.sort((a, b) => a - b);
      return [calls, ...[50, 95, 99].map(p => samples[Math.ceil(trials * p / 100) - 1])];
    },
  };
}

const sources = {
  vec: "examples/basics/bench/collections/vec.anvl",
  map: "examples/basics/bench/collections/map.anvl",
  builder: "examples/basics/bench/collections/builder.anvl",
  words: "examples/word_frequency.anvl",
};
const programs = {};
mkdirSync(join(root, "target"), { recursive: true });
const scratch = mkdtempSync(join(root, "target", "collections-"));
try {
  for (const [name, source] of Object.entries(sources)) {
    const path = join(scratch, name + ".wasm");
    execFileSync(compiler, [source, path, "--std"], { cwd: root });
    programs[name] = load(readFileSync(path));
  }
} finally {
  rmSync(scratch, { recursive: true, force: true });
}

const workloads = cases(programs);
assert.equal(workloads.length, 15);
for (const [label, n, wasm, js, input, expected] of workloads) {
  assert.equal(wasm(input), expected, `${label} n=${n} Wasm`);
  assert.equal(js(input), expected, `${label} n=${n} JS`);
}
console.log(process.version, process.platform, process.arch, cpus()[0]?.model);
console.log(`Warm calls, ${trials} alternating batches. Percentiles of batch means in µs/call.`);
console.log("ANVL includes UTF-8 transfer and result formatting. JS uses native strings and built-ins.");
console.log("Compilation, instantiation, generating inputs and checking results are excluded.");
console.log(`workload\tn\tengine\tcalls/batch\tp50\tp95\tp99\tWasm p50 goal (JS / ${goals.speedup})`);
for (const [label, n, wasm, js, input, expected] of workloads) {
  const pair = [sampler(wasm, input, expected), sampler(js, input, expected)];
  for (let i = 0; i < trials; i++) {
    pair[i % 2].run();
    pair[1 - i % 2].run();
  }
  const rows = pair.map(sampler => sampler.summary());
  const target = (rows[1][1] / goals.speedup).toPrecision(5);
  for (const [i, engine] of ["Wasm", "JS"].entries()) {
    const [calls, ...times] = rows[i];
    console.log([label, n, engine, calls, ...times.map(t => t.toFixed(3)), i === 0 ? target : ""].join("\t"));
  }
}
