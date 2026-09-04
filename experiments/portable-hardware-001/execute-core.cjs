'use strict';
const assert = require('node:assert/strict');
const crypto = require('node:crypto');
const fs = require('node:fs');

const [payloadPath, outputPath] = process.argv.slice(2);
assert(payloadPath && outputPath, 'usage: node execute-core.cjs PAYLOAD OUTPUT');
const bytes = fs.readFileSync(payloadPath);
assert(bytes.length <= 1_048_576, 'Core payload exceeds its approved maximum');
const wasmModule = new WebAssembly.Module(bytes);
assert.deepEqual(WebAssembly.Module.imports(wasmModule), []);
assert.deepEqual(WebAssembly.Module.exports(wasmModule), [{name: 'anvl_observe_v1', kind: 'function'}]);
const value = new WebAssembly.Instance(wasmModule).exports.anvl_observe_v1();
assert.equal(value, 42n);
const observation = '{"allocation_events":[],"host_events":[],"inout_outputs":[],"outcome":{"return":{"kind":"unsigned","value":42,"width":"u8"}},"schema":"anvl-m1f-observation/1","status":"complete"}';
const digest = value => 'sha256:' + crypto.createHash('sha256').update(value).digest('hex');
fs.writeFileSync(outputPath, JSON.stringify({
  schema: 'anvl-portable-core-v8-execution/1', status: 'passed',
  payload_sha256: digest(bytes), observation_sha256: digest(observation),
  node: process.version, v8: process.versions.v8
}));
