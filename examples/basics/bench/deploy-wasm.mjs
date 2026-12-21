// One trusted telemetry page per Node process. No browser or page scripts run.
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { performance } from "node:perf_hooks";
import { pathToFileURL } from "node:url";

function decode(page) {
  const match = page.match(/<script type="application\/octet-stream" id="wasm">([A-Za-z0-9+/=]+)<\/script>/);
  if (!match || page.match(/\bid="wasm"/g)?.length !== 1) {
    throw new Error("expected one embedded Wasm script");
  }
  // Buffer.from alone accepts stray padding and noncanonical encodings.
  const bytes = Buffer.from(match[1], "base64");
  if (!bytes.length || bytes.toString("base64") !== match[1]) {
    throw new Error("invalid embedded Wasm base64");
  }
  return bytes;
}

export function measure(readPage) {
  const start = performance.now();
  const bytes = decode(readPage());
  const decoded = performance.now();
  const module = new WebAssembly.Module(bytes);
  const compiled = performance.now();
  if (WebAssembly.Module.imports(module).length) throw new Error("unexpected Wasm imports");
  const instance = new WebAssembly.Instance(module);
  const run = instance.exports.anvl_component_core_v1;
  if (typeof run !== "function" || run.length !== 5) throw new Error("invalid telemetry ABI");
  const instantiated = performance.now();
  const first = run(42n, 10n, 100n, 1n, 1n);
  const finished = performance.now();
  const memoryBytes = instance.exports.anvl_component_memory_v1?.buffer.byteLength ?? null;
  const { rss, heapUsed } = process.memoryUsage();

  if (first !== 0n) throw new Error(`first call: expected 0, got ${first}`);
  // Literal controls from telemetry-validation/browser/build.mjs, outside the interval.
  const controls = [
    // reading, low, high, valid, enabled, expected
    [10, 10, 100, true, true, 0n],
    [100, 10, 100, true, true, 0n],
    [255, 255, 255, true, true, 0n],
    [0, 10, 100, false, true, 1n],
    [255, 10, 100, true, false, 1n],
    [42, 100, 10, false, false, 2n],
    [42, 100, 10, true, true, 2n],
    [9, 10, 100, true, true, 3n],
    [101, 10, 100, true, true, 4n],
  ];
  for (const [reading, low, high, valid, enabled, expected] of controls) {
    const args = [reading, low, high, valid, enabled];
    const actual = run(...args.map(BigInt));
    if (actual !== expected) throw new Error(`${args}: expected ${expected}, got ${actual}`);
  }

  return {
    wasm_bytes: bytes.length,
    wasm_memory_bytes: memoryBytes,
    wasm_sha256: createHash("sha256").update(bytes).digest("hex"),
    read_decode_ms: decoded - start,
    compile_ms: compiled - decoded,
    instantiate_ms: instantiated - compiled,
    first_call_ms: finished - instantiated,
    first_result_ms: finished - start,
    result: Number(first),
    checks: 1 + controls.length,
    node: process.version,
    v8: process.versions.v8,
    rss_bytes: rss,
    heap_used_bytes: heapUsed,
  };
}

if (import.meta.main ?? (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url)) {
  try {
    if (process.argv.length !== 3) throw new Error("usage: node deploy-wasm.mjs PATH_TO_TELEMETRY_HTML");
    const path = process.argv[2];
    const result = measure(() => readFileSync(path, "utf8"));
    console.log(JSON.stringify(result));
  } catch (error) {
    console.error(error.message);
    process.exitCode = 1;
  }
}
