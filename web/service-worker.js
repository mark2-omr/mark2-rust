// Keeps the app in a cache, so that it starts quickly and works offline.

// Filled in by `cargo xtask build`: all the files with their hashes
const version = 'VERSION';
const assets = [/* ASSETS */];

// The same as in the original Mark2, whose caches are deleted when it is replaced by this version
const CACHE_PREFIX = 'offline-cache-';
const cacheName = CACHE_PREFIX + version;

addEventListener('install', event => event.waitUntil(cacheAssets()));
addEventListener('activate', event => event.waitUntil(deleteOldCaches()));
addEventListener('fetch', event => event.respondWith(respond(event.request)));

// The user has accepted the update
addEventListener('message', ({ data }) => {
  if (data?.type === 'SKIP_WAITING') skipWaiting();
});

async function cacheAssets() {
  const cache = await caches.open(cacheName);
  // Fails as long as the server has files of different versions. The browser tries it again later.
  await cache.addAll(assets.map(([url, integrity]) => (
    new Request(url, { integrity, cache: 'no-cache' })
  )));
}

async function deleteOldCaches() {
  const names = await caches.keys();
  const oldNames = names.filter(name => name.startsWith(CACHE_PREFIX) && name !== cacheName);
  await Promise.all(oldNames.map(name => caches.delete(name)));
}

async function respond(request) {
  // The address of the page can have the ID of a survey
  const isPage = request.mode === 'navigate' && request.url.split('?')[0] === registration.scope;
  const cached = await caches.match(isPage ? registration.scope : request, { cacheName });
  return cached ?? fetch(request);
}
