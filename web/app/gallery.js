// The card with the thumbnails of the scans that were recognized.

import { create, createIcon } from './dom.js';
import { createLabels } from './labels.js';
import { t } from './texts.js';
import { openViewer } from './viewer.js';

/** Fills the rows whether they have 2, 3, 4 or 6 columns. */
const PAGE_SIZE = 48;

const gallery = document.getElementById('gallery');
const itemList = document.getElementById('gallery-items');
const pagers = document.querySelectorAll('.pager');

let createLogImage;
let results = [];
let page = 0;
let thumbnailUrls = [];

/** Shows the results. The given function creates the log image of one of them. */
export function showGallery(newResults, newCreateLogImage) {
  results = newResults;
  createLogImage = newCreateLogImage;
  showPage(0);
  gallery.hidden = false;
}

export function hideGallery() {
  gallery.hidden = true;
  results = [];
  itemList.replaceChildren();
  releaseThumbnails();
}

function showPage(newPage) {
  page = newPage;
  const start = page * PAGE_SIZE;
  const shownResults = results.slice(start, start + PAGE_SIZE);
  releaseThumbnails();
  itemList.replaceChildren(...shownResults.map((result, i) => createItem(result, start + i)));
  for (const pager of pagers) pager.replaceChildren(...createPagerButtons());
}

function releaseThumbnails() {
  thumbnailUrls.splice(0).forEach(url => URL.revokeObjectURL(url));
}

function createItem(result, position) {
  let image = createIcon('broken-image');
  if (result.thumbnail) {
    const url = URL.createObjectURL(result.thumbnail);
    thumbnailUrls.push(url);
    image = create('img', { src: url, alt: '' });
  }

  const { name } = result.file;
  const button = create(
    'button',
    { type: 'button', className: 'gallery-item', title: name },
    create('span', { className: 'thumbnail' }, image),
    create('span', { className: 'gallery-name' }, name),
    create('span', { className: 'labels' }, ...createLabels(result)),
  );
  button.classList.toggle('gallery-item-error', result.isError);
  button.addEventListener('click', () => {
    openViewer(results, position, createLogImage, followViewer);
  });
  return create('li', {}, button);
}

/** Shows the page with the scan in the viewer, so that it is there when the viewer is closed. */
function followViewer(position) {
  const newPage = Math.floor(position / PAGE_SIZE);
  if (newPage !== page) showPage(newPage);
}

function createPagerButtons() {
  const count = Math.ceil(results.length / PAGE_SIZE);
  if (count < 2) return [];

  const createButton = (target, properties, content) => {
    const isDisabled = target < 0 || target >= count;
    const button = create('button', { type: 'button', disabled: isDisabled, ...properties }, content);
    button.addEventListener('click', () => {
      showPage(target);
      // The pager below the thumbnails is far from the first one
      gallery.scrollIntoView();
    });
    return button;
  };
  const createIconButton = (target, text, icon) => (
    createButton(target, { title: t(text), className: 'icon-button' }, createIcon(icon))
  );
  const createNumber = number => {
    if (number === null) return create('span', {}, '…');
    const isCurrent = number === page + 1;
    return createButton(number - 1, { ariaCurrent: isCurrent ? 'page' : null }, number);
  };

  return [
    createIconButton(page > 0 ? 0 : -1, 'firstPage', 'first'),
    createIconButton(page - 1, 'previousPage', 'previous'),
    ...pageNumbers(page + 1, count).map(createNumber),
    createIconButton(page + 1, 'nextPage', 'next'),
    createIconButton(page < count - 1 ? count - 1 : count, 'lastPage', 'last'),
  ];
}

/**
 * Returns the page numbers to show: the first and the last one, and the ones around the current
 * one. There are always as many of them, with null for a gap.
 */
function pageNumbers(current, count) {
  if (count <= 7) return Array.from({ length: count }, (_, i) => i + 1);

  const middle = Math.min(Math.max(current, 4), count - 3);
  const second = middle === 4 ? 2 : null;
  const secondLast = middle === count - 3 ? count - 1 : null;
  return [1, second, middle - 1, middle, middle + 1, secondLast, count];
}
