// A separate engine and BigInt mathematics check the actual production instruction sequence.
const fs = require('node:fs');
const assert = require('node:assert/strict');
const path = require('node:path');
const root = process.argv[2];
assert(root, 'probe directory is required');
let count = 0;
for (const operator of ['add', 'subtract', 'multiply', 'divide', 'remainder']) {
  const bytes = fs.readFileSync(path.join(root, `${operator}.wasm`));
  assert(WebAssembly.validate(bytes));
  const { probe } = new WebAssembly.Instance(new WebAssembly.Module(bytes), {}).exports;
  for (let a = 0n; a < 256n; ++a) for (let b = 0n; b < 256n; ++b) {
    let expected;
    if ((operator === 'divide' || operator === 'remainder') && b === 0n) expected = (1n << 32n) | 2n;
    else {
      expected = ({ add: () => a + b, subtract: () => a - b, multiply: () => a * b, divide: () => a / b, remainder: () => a % b })[operator]();
      if (expected < 0n || expected > 255n) expected = (1n << 32n) | 1n;
    }
    assert.equal(probe(a, b), expected, `${operator} ${a} ${b}`);
    count++;
  }
}
// Actual rejected alternatives: raw wrapping and raw divide traps lose ANVL observations.
const wrap = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(path.join(root, 'raw-add.wasm')))).exports.probe;
assert.equal(wrap(255n, 1n), 256n);
assert.notEqual(wrap(255n, 1n), (1n << 32n) | 1n);
const divide = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(path.join(root, 'raw-divide.wasm')))).exports.probe;
assert.throws(() => divide(1n, 0n), WebAssembly.RuntimeError);
console.log(`${count} exact u8 comparisons and 2 lossy-alternative controls passed; Node ${process.version}; V8 ${process.versions.v8}`);
