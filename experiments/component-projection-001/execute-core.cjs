'use strict';
// Bounded test runner, not a Component host or execution permit.
const fs = require('node:fs');
const assert = require('node:assert/strict');
assert.equal(process.version, 'v22.20.0');
assert.equal(process.versions.v8, '12.4.254.21-node.33');
const rows = JSON.parse(fs.readFileSync(process.argv[2], 'utf8')).filter(row => row.core);
assert.equal(rows.length, 518);
const instances = new Map();
let executions = 0;
let mutations = 0;
for (const sequence of [rows, [...rows].reverse()]) {
  for (const row of sequence) {
    let instance = instances.get(row.source);
    if (!instance) {
      const module = new WebAssembly.Module(Uint8Array.from(row.core.wasm));
      assert.deepEqual(WebAssembly.Module.imports(module), []);
      instance = new WebAssembly.Instance(module);
      instances.set(row.source, instance);
    }
    const memory = instance.exports.anvl_component_memory_v1;
    assert.equal(memory.buffer.byteLength, 65536);
    assert.throws(() => memory.grow(1), RangeError);
    // Return slots must be written by this invocation, not rely on zeroed memory
    // or a previous successful call. Scratch state is not ANVL mutable storage.
    new Uint8Array(memory.buffer).fill(0xa5);
    const args = row.program.arguments.map(argument => BigInt(argument.value));
    const actual = instance.exports.anvl_component_core_v1(...args).toString();
    assert.equal(actual, row.core.encoded, row.id);
    const view = new DataView(memory.buffer);
    const updated = Array.from({length: row.core.inout_count}, (_, index) =>
      Number(view.getBigInt64(row.core.inout_offset + 8 * index, true)));
    assert.deepEqual(updated, row.expected.inout_outputs.map(value => Number(value.value)), row.id);
    if (row.core.mutated) {
      const mutant = new WebAssembly.Instance(new WebAssembly.Module(Uint8Array.from(row.core.mutated)));
      const corrupted = mutant.exports.anvl_component_memory_v1;
      new Uint8Array(corrupted.buffer).fill(0xa5);
      mutant.exports.anvl_component_core_v1(...args);
      const wrong = new DataView(corrupted.buffer);
      const updates = Array.from({length: row.core.inout_count},(_,index) => Number(wrong.getBigInt64(row.core.inout_offset + 8 * index,true)));
      assert.notDeepEqual(updates,row.expected.inout_outputs.map(value => Number(value.value)),row.id);
      mutations++;
    }
    // Full panic identity follows the same checked sidecar compared independently
    // by the Rust codec and Python model; numeric agreement alone is insufficient.
    if (row.expected.outcome.panic) {
      const word = BigInt(actual);
      const site = Number((word >> 32n) - 1n);
      assert.deepEqual(row.core.sites[site], row.expected.outcome.panic, row.id);
    }
    if (args.length) {
      const invalid = [...args];
      invalid[0] = -1n;
      assert.throws(() => instance.exports.anvl_component_core_v1(...invalid), WebAssembly.RuntimeError);
      invalid[0] = row.program.arguments[0].type === 'bool' ? 2n : 256n;
      assert.throws(() => instance.exports.anvl_component_core_v1(...invalid), WebAssembly.RuntimeError);
    }
    executions++;
  }
}
console.log(JSON.stringify({status: 'passed', cases: rows.length, executions,
  store_mutations_detected: mutations,
  distinct_modules: instances.size, node: process.version, v8: process.versions.v8,
  observation_fields: ['outcome', 'panic-definition', 'panic-node-owner', 'panic-node-ordinal', 'panic-payload', 'ordered-inout']}));
