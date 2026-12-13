// Run with Node from any directory, then open target/telemetry.html directly.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../../../", import.meta.url));
const target = join(root, "target");
mkdirSync(target, { recursive: true });
const scratch = mkdtempSync(join(target, "telemetry-"));
const artifact = join(scratch, "component");
const output = join(target, "telemetry.html");
try {
  execFileSync("cargo", [
    "run", "--profile", "wasm-package", "--locked", "--offline", "-p", "anvl-wasm", "--",
    "component", "examples/telemetry-validation/validator.anvl", artifact,
    "--admission-budget", "100000,10000,128",
  ], { cwd: root, stdio: "inherit" });

  // Browsers can instantiate the compiler's scalar Core module directly.
  const core = readFileSync(join(artifact, "semantic_core"));
  const template = readFileSync(new URL("index.html", import.meta.url), "utf8");
  const page = template.replace("__ANVL_WASM__", core.toString("base64"));
  const embedded = page.match(/id="wasm">([A-Za-z0-9+/=]+)<\/script>/)[1];
  const module = new WebAssembly.Module(Buffer.from(embedded, "base64"));
  assert.deepEqual(WebAssembly.Module.imports(module), []);
  const run = new WebAssembly.Instance(module).exports.anvl_component_core_v1;
  // Literal cases from validator.anvl's documented contract, including precedence.
  const cases = [
    // reading, low, high, valid, enabled, expected
    [42, 10, 100, true, true, 0],
    [10, 10, 100, true, true, 0],
    [100, 10, 100, true, true, 0],
    [255, 255, 255, true, true, 0],
    [0, 10, 100, false, true, 1],
    [255, 10, 100, true, false, 1],
    [42, 100, 10, false, false, 2],
    [42, 100, 10, true, true, 2],
    [9, 10, 100, true, true, 3],
    [101, 10, 100, true, true, 4],
  ];
  for (const [reading, low, high, valid, enabled, expected] of cases) {
    const args = [reading, low, high, valid, enabled];
    assert.equal(run(...args.map(BigInt)), BigInt(expected), args.join(", "));
  }
  writeFileSync(output, page);
  console.log(`Verified ${cases.length} cases on ${core.length} bytes of Core Wasm. Open ${output}`);
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
