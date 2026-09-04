'use strict';
const fs = require('node:fs');
const path = require('node:path');
const assert = require('node:assert/strict');
const directory = process.argv[2];
const mutations = JSON.parse(fs.readFileSync(path.join(directory, 'accepted-mutations.json')));
for (const bytes of mutations) assert(WebAssembly.validate(Uint8Array.from(bytes)));
const rows = JSON.parse(fs.readFileSync(path.join(directory, 'semantic-campaign.json')));
const run = bytes => {
  const module = new WebAssembly.Module(Uint8Array.from(bytes));
  assert.deepEqual(WebAssembly.Module.imports(module), []);
  assert.deepEqual(WebAssembly.Module.exports(module), [{ name: 'anvl_observe_v1', kind: 'function' }]);
  return new WebAssembly.Instance(module, {}).exports.anvl_observe_v1().toString();
};
console.log(JSON.stringify({
  node: process.version, v8: process.versions.v8, validated_mutations: mutations.length,
  rows: rows.map(row => ({id: row.id, encoded: run(row.wasm), mutated: row.mutated ? run(row.mutated) : null})),
}));
