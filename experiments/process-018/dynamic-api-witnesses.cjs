'use strict';

// Independent literal oracles frozen in dynamic-api-screening.md before execution.
const { isDeepStrictEqual } = require('node:util');
const faultCopy = process.argv.includes('--fault-copy');

function check(name, actual, expected) {
  if (!isDeepStrictEqual(actual, expected)) {
    console.error(`FAIL ${name}: ${JSON.stringify(actual)}`);
    process.exit(1);
  }
  console.log(`PASS ${name}: ${JSON.stringify(actual)}`);
}

function exitTrace(bodyThrows, closeThrows) {
  const events = [];
  const iterable = {
    [Symbol.iterator]() { return this; },
    next() { events.push('next'); return { value: 1, done: false }; },
    return() {
      events.push('close');
      if (closeThrows) throw new Error('Eclose');
      return { done: true };
    },
  };
  let outcome = 'normal';
  try {
    for (const value of iterable) {
      events.push('body');
      if (bodyThrows) throw new Error('Ebody');
      break;
    }
  } catch (error) { outcome = error.message; }
  return { events, outcome };
}

check('break-closes', exitTrace(false, false),
  { events: ['next', 'body', 'close'], outcome: 'normal' });
check('break-close-error', exitTrace(false, true),
  { events: ['next', 'body', 'close'], outcome: 'Eclose' });
check('body-error-precedence', exitTrace(true, true),
  { events: ['next', 'body', 'close'], outcome: 'Ebody' });

const events = [];
const nested = { n: 0 };
const source = { get item() { events.push('get:item'); return nested; } };
const copy = faultCopy
  ? Object.defineProperties({}, Object.getOwnPropertyDescriptors(source))
  : { ...source };
const eagerEvents = [...events];
const descriptor = Object.getOwnPropertyDescriptor(copy, 'item');
const copiedItem = copy.item;
copiedItem.n = 9;
check('copy-effects-and-alias', {
  eagerEvents, events, plain: descriptor.get === undefined,
  alias: copiedItem === nested, originalValue: nested.n,
}, {
  eagerEvents: ['get:item'], events: ['get:item'], plain: true,
  alias: true, originalValue: 9,
});
