import assert from 'node:assert/strict';
import { test } from 'node:test';

import { arrangeScans } from '../web/app/answer-sheets.js';

const ERROR = 'error';

/** The numbers of the scans. Those without a number are undefined, or errors. */
function arrange(pageCount, ...numbers) {
  const scans = numbers.map(number => (
    number === ERROR ? { answers: null } : { answers: [], pageNumber: number }
  ));
  const sheets = arrangeScans(scans, pageCount);
  // No scan is lost or used twice
  const used = sheets.flatMap(sheet => sheet.scans).filter(scan => scan !== null);
  assert.deepEqual(used.sort((a, b) => a - b), [...numbers.keys()]);
  return sheets;
}

const sheet = (...scans) => ({ scans, needsCheck: false });
const sheetToCheck = (...scans) => ({ scans, needsCheck: true });

test('pages in order need no check', () => {
  assert.deepEqual(arrange(2, 1, 2, 1, 2), [sheet(0, 1), sheet(2, 3)]);
  assert.deepEqual(arrange(3, 1, 2, 3, 1, 2, 3), [sheet(0, 1, 2), sheet(3, 4, 5)]);
  const pages = [0, 1, 2, 3, 4, 5, 6];
  assert.deepEqual(arrange(7, ...pages.map(page => page + 1)), [sheet(...pages)]);
  assert.deepEqual(arrange(2), []);
});

test('scans are in the order of the pages when the sheets have no page numbers', () => {
  // Older sheets have the first number on all pages, or none
  assert.deepEqual(arrange(2, 1, 1, 1, 1), [sheet(0, 1), sheet(2, 3)]);
  assert.deepEqual(arrange(2, undefined, ERROR, 1), [sheet(0, 1), sheet(2, null)]);
  assert.deepEqual(arrange(1, 1, 2, 1), [sheet(0), sheet(1), sheet(2)]);

  // Something that looks like another number on a single scan does not change this
  const numbers = Array(20).fill(1).with(6, 2);
  assert.ok(arrange(2, ...numbers).every(({ scans: [first, second] }, index) => (
    first === index * 2 && second === first + 1
  )));
});

test('pages in another order are put in their places', () => {
  assert.deepEqual(arrange(2, 1, 2, 2, 1, 1, 2), [sheet(0, 1), sheetToCheck(3, 2), sheet(4, 5)]);
  // The two sheets of paper were swapped
  assert.deepEqual(arrange(4, 3, 4, 1, 2), [sheetToCheck(2, 3, 0, 1)]);
});

test('a missing page does not move the sheets after it', () => {
  assert.deepEqual(
    arrange(3, 1, 3, 1, 2, 3, 1, 2, 1, 2, 3),
    [sheetToCheck(0, null, 1), sheet(2, 3, 4), sheetToCheck(5, 6, null), sheet(7, 8, 9)],
  );
  assert.deepEqual(arrange(2, 1, 2, 1), [sheet(0, 1), sheetToCheck(2, null)]);
});

test('every sheet whose scans can belong to different ones needs a check', () => {
  // The first page is missing, or all the sheets were turned over
  assert.ok(arrange(2, 2, 1, 2, 1, 2).every(({ needsCheck }) => needsCheck));
  assert.ok(arrange(3, 2, 3, 1, 2, 3, 1).every(({ needsCheck }) => needsCheck));
});

test('a scan without a number is on the page that is left', () => {
  assert.deepEqual(arrange(3, 1, undefined, 3), [sheetToCheck(0, 1, 2)]);
  assert.deepEqual(arrange(3, undefined, 2, 3, 1, 2, 3), [sheetToCheck(0, 1, 2), sheet(3, 4, 5)]);
  assert.deepEqual(arrange(4, 2, undefined, 1, 2, 3, 4).slice(0, 2), [
    sheetToCheck(2, 0, 1, null),
    sheetToCheck(null, 3, 4, 5),
  ]);
  // The layout has no such page
  assert.deepEqual(arrange(2, 1, 5, 1, 2), [sheetToCheck(0, 1), sheet(2, 3)]);
  // This is an error already
  assert.deepEqual(arrange(3, 1, ERROR, 3), [sheet(0, 1, 2)]);
});

test('blank backs of the last page do not move the other scans', () => {
  assert.deepEqual(
    arrange(3, 1, 2, 3, ERROR, 1, 2, 3, ERROR),
    [sheet(0, 1, 2), sheetToCheck(3, null, null), sheet(4, 5, 6), sheetToCheck(7, null, null)],
  );
});

test('numbers start again after the seventh page', () => {
  const numbers = [1, 2, 3, 4, 5, 6, 7, 1, 2];
  const second = numbers.map((_, page) => page + 9);
  assert.deepEqual(
    arrange(9, ...numbers, ...numbers),
    [sheet(...numbers.keys()), sheet(...second)],
  );
});
