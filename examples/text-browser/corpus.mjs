// Run the examples/basics probes in the browser compiler. Their answers were
// worked out for the command line, so they are independent of this compiler.
// node examples/text-browser/corpus.mjs PATH_TO_ANVL_TEXT [FOLDER ...]
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { load } from "./run.mjs";

const basics = fileURLToPath(new URL("../basics", import.meta.url));

// A page passes one text. Call any other entry from one that accepts it.
function wrap(source, args) {
  if (args.length === 1 && /\bfn main\(\w+: text\)/.test(source)) return source;
  if (args.length) return null;
  const entry = /\bfn main\(\)(\s*->\s*[^{!]+)(!\{[^}]*\})?\s*\{/;
  const [whole, result, effects = ""] = entry.exec(source) ?? [];
  if (!whole) return null;
  const probe = whole.replace("main", "probe_entry");
  return source.replace(whole, probe) + `\nfn main(src: text)${result}${effects} { probe_entry() }\n`;
}

function rejected(expected, message) {
  const [, position, code] = /:(\d+:\d+): ([A-Z]+\d+): /.exec(message) ?? [];
  return expected === code || expected === `${position}: ${code}`;
}

function check(compiler, scratch, folder, { file, args, modules, expect }) {
  const source = readFileSync(join(folder, file), "utf8");
  // The front end rejects a program before the compiler looks at its entry.
  const program = expect.kind === "reject" && !args.length ? source : wrap(source, args);
  if (program === null || modules) return ["skipped", "takes arguments or modules"];
  // The command line has a 64-bit usize. Browser modules have a 32-bit one.
  if ([...source.matchAll(/\b(\d+)_usize/g)].some(([, n]) => BigInt(n) >> 32n)) return ["skipped", "needs a 64-bit usize"];
  const input = join(scratch, "probe.anvl"), output = join(scratch, "probe.wasm");
  writeFileSync(input, program);
  rmSync(output, { force: true });
  const built = spawnSync(compiler, [input, output], { encoding: "utf8" });
  if (built.status !== 0) {
    const message = built.stderr.trim().split("\n").at(-1);
    if (expect.kind === "reject" && rejected(expect.value, message)) return ["passed"];
    // A program the front end accepted needs a feature the emitter lacks.
    if (!message.includes("source admission failed")) return ["unsupported", message];
    return ["failed", message];
  }
  let kind = "value", value;
  try {
    // Some programs loop for longer than the default work limit allows.
    value = load(readFileSync(output), { work: 0xffff_ffff })(args[0] ?? "");
  } catch (error) {
    [, value] = /^program panicked: (\w+)/.exec(error.message) ?? [];
    kind = value ? "panic" : "error";
    value ??= error.message;
  }
  const wanted = expect.kind === "panic" ? expect.value.match(/^\w+/)[0] : expect.value;
  return kind === expect.kind && value === wanted ? ["passed"] : ["failed", `${kind} ${value}, expected ${expect.kind} ${wanted}`];
}

export function run(compiler, folders) {
  const scratch = mkdtempSync(join(fileURLToPath(new URL("../../target/", import.meta.url)), "corpus-"));
  const results = [];
  try {
    for (const folder of folders) {
      for (const probe of JSON.parse(readFileSync(join(folder, "expected.json"), "utf8"))) {
        const [status, detail] = check(resolve(compiler), scratch, folder, probe);
        const name = relative(basics, join(folder, probe.file)).replaceAll("\\", "/");
        // An unsettled answer is worth seeing but cannot fail the run.
        results.push({ name, status: probe.provisional && status === "failed" ? "provisional" : status, detail });
      }
    }
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
  return results;
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  const [compiler, ...folders] = process.argv.slice(2);
  if (!compiler) throw new Error("usage: node corpus.mjs PATH_TO_ANVL_TEXT [FOLDER ...]");
  const all = readdirSync(basics, { recursive: true, withFileTypes: true })
    .filter(entry => entry.name === "expected.json").map(entry => entry.parentPath).sort();
  const results = run(compiler, folders.length ? folders.map(folder => resolve(folder)) : all);
  for (const { name, status, detail } of results) {
    if (status !== "passed" && status !== "skipped") console.log(status, name, detail);
  }
  const count = status => results.filter(result => result.status === status).length;
  console.log(["passed", "failed", "unsupported", "provisional", "skipped"].map(status => `${count(status)} ${status}`).join(", "));
  process.exitCode = count("failed") ? 1 : 0;
}
