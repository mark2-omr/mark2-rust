// Keeps the app in a cache, so that it starts quickly and works offline.

// Filled in by `cargo xtask build`: all the files with their hashes
const version = 'VERSION';
const assets = [/* ASSETS */];

// The same as in the original Mark2, so that its caches are deleted as well
const CACHE_PREFIX = 'offline-cache-';
const cacheName = CACHE_PREFIX + version;

addEventListener('install', event => event.waitUntil(install()));
addEventListener('activate', event => event.waitUntil(activate()));
addEventListener('fetch', event => event.respondWith(respond(event.request)));

async function install() {
  await cacheAssets();
  // Does not wait until all the tabs are closed. Those with the previous version still get its files.
  await skipWaiting();
}

async function activate() {
  await deleteOldCaches();
  // Also the tabs that were loaded without a service worker, so that they get their files from the
  // cache when the server does not have them any more
  await clients.claim();
}

async function cacheAssets() {
  // Fails as long as the server has files of different versions. The browser tries it again later.
  const files = await Promise.all(assets.map(async ([url, integrity]) => {
    const response = await fetch(url, { integrity, cache: 'no-cache' });
    if (!response.ok) throw new Error(`${url}: ${response.status}`);
    return [url, response];
  }));

  // After going back to an older version, its cache can still be there and in use, so it is only
  // replaced now. The caches have to be in the order of the installations, see deleteOldCaches.
  await caches.delete(cacheName);
  const cache = await caches.open(cacheName);
  try {
    await Promise.all(files.map(([url, response]) => cache.put(url, response)));
  } catch (error) {
    // There is not enough space
    await caches.delete(cacheName);
    throw error;
  }
}

/** Keeps the previous version, which can still be used in other tabs. */
async function deleteOldCaches() {
  const names = await caches.keys();
  const oldNames = names.filter(name => name.startsWith(CACHE_PREFIX) && name !== cacheName);
  await Promise.all(oldNames.slice(0, -1).map(name => caches.delete(name)));
}

async function respond(request) {
  // The address of the page can have the ID of a survey
  const isNavigation = request.mode === 'navigate';
  const isPage = isNavigation && request.url.split('?')[0] === registration.scope;
  const cached = await caches.match(isPage ? registration.scope : request, { cacheName });
  if (cached || isNavigation) return cached ?? fetch(request);

  // A tab with the previous version needs its files
  return await caches.match(request) ?? fetch(request);
}
