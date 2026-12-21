import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { measure } from "./deploy-wasm.mjs";

// Independent, import-free Core function: return early for inverted bounds,
// unavailable, below and above, then return zero. All section sizes fit one byte.
const validator = [
  "2001200256044042020f0b",   // low > high
  "200320048350044042010f0b", // !(valid & enabled)
  "2000200154044042030f0b",   // reading < low
  "2000200256044042040f0b",   // reading > high
  "4200",
].join("");

function core(body = validator, { name = "anvl_component_core_v1", arity = 5, imported = false, memory = false } = {}) {
  const code = Buffer.from(body, "hex");
  const mem = Buffer.from("anvl_component_memory_v1");
  const extra = memory ? [mem.length, ...mem, 2, 0] : [];
  return Buffer.from([
    0, 97, 115, 109, 1, 0, 0, 0,
    1, arity + 5, 1, 0x60, arity, ...Array(arity).fill(0x7e), 1, 0x7e,
    ...(imported ? [2, 7, 1, 1, 109, 1, 102, 0, 0] : []), // import m.f
    3, 2, 1, 0,
    ...(memory ? [5, 4, 1, 1, 1, 1] : []), // one page, fixed maximum
    7, name.length + 4 + extra.length, memory ? 2 : 1, name.length, ...Buffer.from(name), 0, Number(imported), ...extra,
    10, code.length + 4, 1, code.length + 2, 0, ...code, 0x0b,
  ]);
}

function page(bytes) {
  return '<script>throw Error("page code executed")</script>' +
    '<script type="application/octet-stream" id="wasm">' + bytes.toString("base64") + "</script>";
}

test("checks the telemetry contract and accounts for the complete first call", () => {
  const bytes = core();
  const html = page(bytes);
  const result = measure(() => html);
  const phases = ["read_decode_ms", "compile_ms", "instantiate_ms", "first_call_ms"];
  assert.deepEqual(Object.keys(result).sort(), [
    ...phases, "first_result_ms", "wasm_bytes", "wasm_sha256", "result", "checks",
    "node", "v8", "rss_bytes", "heap_used_bytes", "wasm_memory_bytes",
  ].sort());
  assert.equal(result.result, 0);
  assert.equal(result.checks, 10);
  assert.equal(result.wasm_memory_bytes, null);
  assert.equal(result.wasm_bytes, bytes.length);
  assert.equal(result.wasm_sha256, createHash("sha256").update(bytes).digest("hex"));
  assert.equal(result.node, process.version);
  assert.equal(result.v8, process.versions.v8);
  for (const key of ["rss_bytes", "heap_used_bytes"]) {
    assert.ok(Number.isSafeInteger(result[key]) && result[key] > 0);
  }
  for (const key of [...phases, "first_result_ms"]) {
    assert.ok(Number.isFinite(result[key]) && result[key] >= 0);
  }
  const sum = phases.reduce((total, key) => total + result[key], 0);
  assert.ok(Math.abs(sum - result.first_result_ms) <= 0.0001);
});

test("reports exported linear memory capacity in bytes after the first call", () => {
  const result = measure(() => page(core(validator, { memory: true })));
  assert.equal(result.wasm_memory_bytes, 65536);
});

test("rejects both a wrong first call and a constant zero that passes it", () => {
  assert.throws(() => measure(() => page(core("4201"))), /expected 0, got 1/);
  assert.throws(() => measure(() => page(core("4200"))), /expected 1, got 0/);
});

test("rejects imports, missing export and wrong arity", () => {
  assert.throws(() => measure(() => page(core(validator, { imported: true }))), /imports/);
  assert.throws(() => measure(() => page(core(validator, { name: "other" }))), /ABI/);
  assert.throws(() => measure(() => page(core("4200", { arity: 4 }))), /ABI/);
});

test("rejects missing, duplicate, corrupted and noncanonical embedded data", () => {
  const html = page(core());
  for (const bad of ["", html + html, html.replace("AGFz", "AG!Fz"), html.replace(/<\/script>$/, "=</script>")]) {
    assert.throws(() => measure(() => bad), /embedded Wasm/);
  }
});

test("does not report a timing for invalid Core bytes or a trap", () => {
  assert.throws(() => measure(() => page(Buffer.from("bad module"))), WebAssembly.CompileError);
  assert.throws(() => measure(() => page(core("00"))), WebAssembly.RuntimeError);
});

test("CLI fails without a stdout record on unreadable or malformed input", () => {
  const script = fileURLToPath(new URL("./deploy-wasm.mjs", import.meta.url));
  for (const path of [script + "/missing.html", script]) {
    const run = spawnSync(process.execPath, [script, path], { encoding: "utf8" });
    assert.ifError(run.error);
    assert.equal(run.status, 1);
    assert.equal(run.stdout, "");
    assert.match(run.stderr, /ENOENT|ENOTDIR|embedded Wasm/);
  }
});
