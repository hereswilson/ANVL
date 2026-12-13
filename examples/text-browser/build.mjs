// From the repository root, run node examples/text-browser/build.mjs.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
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
try {
  let page = read("index.html").replace("__ANVL_RUN__", () => read("run.mjs"));
  const stats = "Stats { count: 5, min: -7, max: 42, sum: 76 }";
  // Reuse each instance across successes, application errors and Wasm traps.
  // Expected values are literals, independent of all compiler backends.
  for (const [name, source, checks] of [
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
  ]) {
    const path = join(scratch, name + ".wasm");
    execFileSync(compiler, ["examples/" + source, path], options);
    const bytes = readFileSync(path);
    assert.deepEqual(WebAssembly.Module.imports(new WebAssembly.Module(bytes)), []);
    const run = load(bytes);
    for (const [input, expected] of checks) {
      if (expected instanceof RegExp) assert.throws(() => run(input), expected);
      else assert.equal(run(input), expected);
    }
    page = page.replace("__" + name + "__", bytes.toString("base64"));
  }
  writeFileSync(join(scratch, "text-programs.html"), page);
  for (const file of ["calculator.wasm", "stats.wasm", "text-programs.html"]) {
    renameSync(join(scratch, file), join(target, file));
  }
  console.log("Open", join(target, "text-programs.html"));
} finally {
  rmSync(scratch, { recursive: true, force: true });
}
