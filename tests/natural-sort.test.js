import assert from 'node:assert/strict';
import { test } from 'node:test';

import { sortNaturally } from '../web/app/natural-sort.js';

function assertOrder(...names) {
  const files = names.map(name => ({ name }));
  const sorted = sortNaturally(files.toReversed());
  assert.deepEqual(sorted.map(file => file.name), names);
}

test('numbers are sorted by their value', () => {
  assertOrder('scan1.jpg', 'scan2.jpg', 'scan10.jpg');
  assertOrder('scan_2_9.jpg', 'scan_2_10.jpg', 'scan_10_1.jpg');
  assertOrder('99999999999999999998.jpg', '99999999999999999999.jpg');
});

test('the same number is sorted by the zeros at the beginning', () => {
  assertOrder('scan001.jpg', 'scan01.jpg', 'scan1.jpg', 'scan002.jpg');
});

test('full-width digits are numbers as well', () => {
  assertOrder('回答2.jpg', '回答２.jpg', '回答10.jpg', '回答１０.jpg');
});

test('symbols come before digits, and digits before letters', () => {
  assertOrder('scan(1).jpg', 'scan.jpg', 'scan_1.jpg', 'scan1.jpg', 'scanA.jpg');
});

test('upper and lower case are the same', () => {
  assertOrder('A1.jpg', 'a2.JPG', 'A3.jpg', 'b1.jpg', 'B2.jpg');
  assert.deepEqual(sortNaturally([{ name: 'a' }, { name: 'A' }]), [{ name: 'a' }, { name: 'A' }]);
});
