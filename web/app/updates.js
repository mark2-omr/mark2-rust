let isUpdating = false;

/**
 * Installs the service worker, with which the app starts quickly and works offline, and offers to
 * update when it has loaded a new version.
 *
 * The page is also reloaded when the update was started in another tab, but only if it is not used.
 */
export async function watchUpdates(isUnused) {
  // The old version would still be shown after a change during the development
  const isDevelopment = location.hostname === 'localhost';
  const { serviceWorker } = navigator;
  if (isDevelopment || !serviceWorker) return;

  serviceWorker.addEventListener('controllerchange', () => {
    if (isUpdating || isUnused()) location.reload();
  });

  const watch = worker => {
    const check = () => {
      // On the first visit, there is no version that is replaced
      if (worker.state === 'installed' && serviceWorker.controller) showUpdateBar(worker);
    };
    check();
    worker.addEventListener('statechange', check);
  };
  const registration = await serviceWorker.register('service-worker.js', { updateViaCache: 'none' });
  registration.addEventListener('updatefound', () => watch(registration.installing));
  // It may have been found before
  if (registration.installing) watch(registration.installing);
  if (registration.waiting) watch(registration.waiting);
}

function showUpdateBar(worker) {
  const bar = document.getElementById('update');
  const updateButton = document.getElementById('update-now');
  updateButton.onclick = () => {
    isUpdating = true;
    updateButton.disabled = true;
    worker.postMessage({ type: 'SKIP_WAITING' });
  };
  document.getElementById('update-later').onclick = () => {
    bar.hidden = true;
  };
  bar.hidden = false;
}
