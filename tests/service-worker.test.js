// The service worker with a cache in memory instead of the one of the browser.

import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { runInNewContext } from 'node:vm';

const source = readFileSync(new URL('../web/service-worker.js', import.meta.url), 'utf8');
const scope = 'https://example.com/';
const absolute = ({ url }) => new URL(url, scope).href;

/** A browser with the files that the server has, which are the names of their versions. */
function createBrowser() {
  const stored = new Map();
  const server = new Map();
  const load = request => {
    const file = server.get(absolute(request));
    if (!file) throw new TypeError(`${request.url} is not on the server`);
    return file;
  };
  const caches = {
    keys: async () => [...stored.keys()],
    delete: async name => stored.delete(name),
    async open(name) {
      if (!stored.has(name)) stored.set(name, new Map());
      return {
        put: async (url, { file }) => { stored.get(name).set(absolute({ url }), file); },
      };
    },
    async match(request, { cacheName } = {}) {
      const url = absolute(request.url ? request : { url: request });
      const names = cacheName ? [cacheName] : [...stored.keys()];
      return names.map(name => stored.get(name)?.get(url)).find(Boolean);
    },
  };

  /** Puts a version on the server, and returns its service worker. */
  function deploy(version) {
    const urls = ['./', 'favicon.svg', `app-${version}/worker.js`];
    server.clear();
    urls.forEach(url => server.set(absolute({ url }), version));

    const listeners = {};
    const worker = { isActivated: false, hasClaimed: false };
    const script = source
      .replace('VERSION', version)
      .replace('[/* ASSETS */]', JSON.stringify(urls.map(url => [url, 'sha256-'])));
    runInNewContext(script, {
      addEventListener: (type, listener) => { listeners[type] = listener; },
      caches,
      clients: { claim: async () => { worker.hasClaimed = true; } },
      fetch: async request => {
        if (request.url) return load(request);
        // The service worker loads the files of its version by their URL
        const file = server.get(absolute({ url: request }));
        return { ok: Boolean(file), file };
      },
      registration: { scope },
      skipWaiting: async () => { worker.isActivated = true; },
    });
    const run = type => new Promise(resolve => listeners[type]({ waitUntil: resolve }));
    worker.install = async () => {
      await run('install');
      if (worker.isActivated) await run('activate');
    };
    worker.get = (url, mode = 'no-cors') => new Promise(resolve => {
      listeners.fetch({ request: { url: absolute({ url }), mode }, respondWith: resolve });
    });
    return worker;
  }

  return { caches, server, deploy };
}

test('a new version is used at once, also in tabs without a service worker', async () => {
  const { deploy } = createBrowser();
  await deploy('v1').install();
  const worker = deploy('v2');
  await worker.install();
  assert.ok(worker.isActivated);
  assert.ok(worker.hasClaimed);
  assert.equal(await worker.get('./', 'navigate'), 'v2');
  assert.equal(await worker.get('./?r=1', 'navigate'), 'v2');
});

test('tabs with the previous version still get its files', async () => {
  const { caches, deploy } = createBrowser();
  await deploy('v1').install();
  await deploy('v2').install();
  const worker = deploy('v3');
  await worker.install();
  assert.deepEqual(await caches.keys(), ['offline-cache-v2', 'offline-cache-v3']);
  assert.equal(await worker.get('app-v2/worker.js'), 'v2');
  await assert.rejects(worker.get('app-v1/worker.js'));
  // Files that all the versions have
  assert.equal(await worker.get('favicon.svg'), 'v3');
});

test('the page of the previous version is not shown any more', async () => {
  const { caches, server, deploy } = createBrowser();
  // The original Mark2 has the page under this name in its cache
  server.set(`${scope}index.html`, 'original');
  await (await caches.open('offline-cache-original')).put('index.html', { file: 'original' });
  const worker = deploy('v1');
  await worker.install();
  server.set(`${scope}index.html`, 'v1');
  assert.equal(await worker.get('index.html', 'navigate'), 'v1');
});

test('a version that cannot be loaded changes nothing', async () => {
  const { caches, server, deploy } = createBrowser();
  await deploy('v1').install();
  const worker = deploy('v2');
  server.delete(`${scope}app-v2/worker.js`);
  await assert.rejects(worker.install());
  assert.ok(!worker.isActivated);
  assert.deepEqual(await caches.keys(), ['offline-cache-v1']);
});

test('the previous version is kept after going back to an older one', async () => {
  const { caches, deploy } = createBrowser();
  for (const version of ['v1', 'v2', 'v1', 'v3']) await deploy(version).install();
  assert.deepEqual(await caches.keys(), ['offline-cache-v1', 'offline-cache-v3']);
});

test('going back to an older version that cannot be loaded keeps its cache', async () => {
  const { caches, server, deploy } = createBrowser();
  await deploy('v1').install();
  const current = deploy('v2');
  await current.install();
  const worker = deploy('v1');
  server.delete(`${scope}app-v1/worker.js`);
  await assert.rejects(worker.install());
  assert.deepEqual(await caches.keys(), ['offline-cache-v1', 'offline-cache-v2']);
  assert.equal(await current.get('app-v1/worker.js'), 'v1');
});
