/** Creates an element with the given properties and content. */
export function create(tag, properties, ...content) {
  const element = Object.assign(document.createElement(tag), properties);
  element.append(...content);
  return element;
}

/** Creates one of the icons defined in index.html. */
export function createIcon(name) {
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
  svg.classList.add('icon');
  svg.append(document.createElementNS('http://www.w3.org/2000/svg', 'use'));
  svg.firstChild.setAttribute('href', `#icon-${name}`);
  return svg;
}

/** Lets the user save a file. */
export function download(name, blob) {
  const url = URL.createObjectURL(blob);
  create('a', { href: url, download: name }).click();
  // The browser has started to read the file by then
  setTimeout(() => URL.revokeObjectURL(url), 60_000);
}
