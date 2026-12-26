/**
 * Installs the service worker, with which the app starts quickly and works offline.
 *
 * It replaces the one of the version before as soon as it has loaded all the files. The page is then
 * reloaded, but only if it is not used. Otherwise it keeps working with the files of its version, and
 * the new version is shown the next time.
 */
export async function watchUpdates(isUnused) {
  // The old version would still be shown after a change during the development
  const isDevelopment = location.hostname === 'localhost';
  const { serviceWorker } = navigator;
  if (isDevelopment || !serviceWorker) return;

  // On the first visit, there is no version that is replaced
  let isInstalled = Boolean(serviceWorker.controller);
  serviceWorker.addEventListener('controllerchange', () => {
    if (isInstalled && isUnused()) location.reload();
    isInstalled = true;
  });

  const registration = await serviceWorker.register('service-worker.js', { updateViaCache: 'none' });
  // The page has no controller either when the user has reloaded it without the cache
  isInstalled ||= Boolean(registration.active);

  // The browser does not look for a new version when the page is reloaded without the cache, or while
  // the app stays open, which can be for days
  const update = () => {
    // Fails when the user is offline
    registration.update().catch(console.warn);
  };
  update();
  addEventListener('online', update);
  document.addEventListener('visibilitychange', () => {
    if (document.visibilityState === 'visible') update();
  });
}
