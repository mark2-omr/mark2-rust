import assert from 'node:assert/strict';
import { test } from 'node:test';

import { createResult } from '../web/app/results.js';

const pages = [
  { questions: [{ text: 'Q1', kind: 'mark' }, { text: 'Q2', kind: 'other' }, { text: 'Q5', kind: 'multiple' }] },
  { questions: [{ text: 'Q3', kind: 'mark' }, { text: 'Q4', kind: 'digit' }] },
];
const file = { name: 'scan.jpg' };
const thumbnail = new Blob();

test('answers with several marks and blank ones have to be checked', () => {
  const result = createResult(file, 5, pages, { answers: [[], [3, 8]], thumbnail });
  // The sixth scan is the second page of the third answer sheet
  assert.equal(result.number, 3);
  assert.equal(result.page, pages[1]);
  assert.equal(result.isError, false);
  assert.deepEqual(result.blank, [{ number: 4, text: 'Q3', kind: 'mark', answers: [] }]);
  assert.deepEqual(result.multiple, [{ number: 5, text: 'Q4', kind: 'digit', answers: [3, 8] }]);
});

test('questions that are not recognized are not blank', () => {
  const result = createResult(file, 0, pages, { answers: [[1], [], [1, 3]], thumbnail });
  assert.equal(result.number, 1);
  assert.deepEqual(result.blank, []);
  assert.deepEqual(result.multiple, []);
});

test('multiple-choice questions allow several marks but flag blanks', () => {
  const result = createResult(file, 0, pages, { answers: [[1], [], []], thumbnail });
  assert.deepEqual(result.multiple, []);
  assert.deepEqual(result.blank, [{ number: 3, text: 'Q5', kind: 'multiple', answers: [] }]);
});

test('scans that could not be recognized are errors without answers to check', () => {
  const result = createResult(file, 0, pages, { answers: null, thumbnail: null });
  assert.equal(result.isError, true);
  assert.deepEqual([...result.blank, ...result.multiple], []);
});
