// The app as it is served, after `cargo xtask build`. Runs the Rust code like worker.js.

import assert from 'node:assert/strict';
import { existsSync, globSync, readFileSync } from 'node:fs';
import { before, test } from 'node:test';

import { hasText } from '../web/app/texts.js';

const root = new URL('../', import.meta.url);
const [app] = globSync('dist/app-*', { cwd: root });
const skip = app ? false : 'dist/ has not been built';

const readFixture = name => readFileSync(new URL(`tests/fixtures/${name}`, root));
let mark2;

before(async () => {
  if (skip) return;
  mark2 = await import(new URL(`${app}/mark2.js`, root));
  mark2.initSync({ module: readFileSync(new URL(`${app}/mark2_bg.wasm`, root)) });
});

test('a sample is recognized', { skip }, () => {
  const pages = JSON.parse(mark2.readLayoutFile(readFixture('layout.xlsx')));
  assert.equal(pages.length, 1);

  const page = JSON.stringify(pages[0]);
  const scan = new mark2.Scan(readFixture('image_001.jpg'), page, 0.1, 0.4);
  assert.deepEqual(JSON.parse(scan.answers), [[4], [1], [1], [2], [5], [1], [1]]);
  assert.deepEqual([...scan.thumbnail().subarray(0, 2)], [0xff, 0xd8]);
  assert.equal(Buffer.from(scan.logImage()).toString('latin1', 1, 4), 'PNG');

  assert.equal(scan.pageNumber, 1);

  const scans = [
    { name: 'image_001.jpg', answers: JSON.parse(scan.answers) },
    { name: 'broken.jpg', answers: null },
    null,
  ];
  const sheets = scans.map(scan => ({ scans: [scan], needsCheck: scan === null }));
  const result = mark2.writeResult(JSON.stringify(pages), JSON.stringify(sheets), true);
  // It cannot be used as a layout
  assert.throws(() => mark2.readLayoutFile(result), { message: 'layoutIsResult' });
});

test('a file that is not an image has no answers', { skip }, () => {
  const scan = new mark2.Scan(new Uint8Array(100), '{"questions":[]}', 0.1, 0.4);
  assert.equal(scan.answers, 'null');
  assert.equal(scan.pageNumber, undefined);
});

test('there is a text for each error of a layout', { skip }, () => {
  const row = (...cells) => JSON.stringify([[], [], [], cells]);
  const read = {
    layoutUnreadable: () => mark2.readLayoutFile(new Uint8Array(100)),
    layoutPageNumber: () => mark2.readRepositoryLayout(row(1, 'Q1', 0, 1)),
    layoutNoQuestions: () => mark2.readRepositoryLayout('[[]]'),
  };
  for (const [name, call] of Object.entries(read)) {
    assert.throws(call, { message: name });
    assert.ok(hasText(name));
  }
  assert.ok(hasText('layoutIsResult'));
});

test('the service worker keeps all the files of the page', { skip }, () => {
  const serviceWorker = readFileSync(new URL('dist/service-worker.js', root), 'utf8');
  const page = readFileSync(new URL('dist/index.html', root), 'utf8');
  const urls = [...page.matchAll(/(?:href|src)="([^#"][^"]*)"/g)].map(match => match[1]);
  const local = urls.filter(url => !url.startsWith('https:'));
  assert.ok(local.length > 10);
  for (const url of local) {
    assert.ok(existsSync(new URL(`dist/${url}`, root)), url);
    assert.ok(serviceWorker.includes(`['${url}', 'sha256-`), url);
  }
});
