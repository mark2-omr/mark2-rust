// The light and dark mode. The page starts in the right one by the script in index.html.

const STORAGE_KEY = 'mark2-dark-mode';

const root = document.documentElement;
const inputs = document.getElementsByName('theme');
const systemTheme = matchMedia('(prefers-color-scheme: dark)');

export function setUpTheme() {
  setDarkMode(root.classList.contains('dark'));
  for (const input of inputs) {
    input.addEventListener('change', () => {
      setDarkMode(input.value === 'dark');
      try {
        localStorage.setItem(STORAGE_KEY, input.value === 'dark');
      } catch {
        // The browser can block the storage. The mode is still used until the page is closed.
      }
    });
  }
  systemTheme.addEventListener('change', () => {
    if (!isSelected()) setDarkMode(systemTheme.matches);
  });
}

/** Whether the user has selected a mode. Otherwise it is the one of the system. */
function isSelected() {
  try {
    return localStorage.getItem(STORAGE_KEY) !== null;
  } catch {
    return false;
  }
}

function setDarkMode(isDark) {
  root.classList.toggle('dark', isDark);
  for (const input of inputs) input.checked = (input.value === 'dark') === isDark;
}
