// Print how deep each program recurses before ANVL's own limit stops it. The
// engine's stack overflow is a RangeError and depends on the engine.
import { readFileSync } from "node:fs";
import { load } from "./run.mjs";

console.log(JSON.stringify(process.argv.slice(2).map(path => {
  const run = load(readFileSync(path));
  let low = 0, high = 65536;
  while (high - low > 1) {
    const depth = low + high >> 1;
    try {
      run("x".repeat(depth));
      low = depth;
    } catch (error) {
      if (!/^Call depth limit exceeded in `deep`/.test(error.message)) throw error;
      high = depth;
    }
  }
  return low;
})));
