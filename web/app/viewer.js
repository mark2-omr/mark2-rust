// The dialog with the log image of a scan and the answers that have to be checked.

import { create, download } from './dom.js';
import { createLabels } from './labels.js';
import { t } from './texts.js';

const viewer = document.getElementById('viewer');
const name = document.getElementById('viewer-name');
const zoomButton = document.getElementById('viewer-zoom');
const downloadButton = document.getElementById('viewer-download');
const view = document.getElementById('viewer-image');
const image = view.querySelector('img');
const error = document.getElementById('viewer-error');
const info = document.getElementById('viewer-info');
const previousButton = document.getElementById('viewer-previous');
const nextButton = document.getElementById('viewer-next');

let results;
let position;
let createLogImage;
let onMove;
/** The log image that is shown, and the one that is being created */
let logImage = null;
let creation;

/** Shows one of the results, from which the user can move to the others. */
export function openViewer(newResults, newPosition, newCreateLogImage, newOnMove) {
  results = newResults;
  createLogImage = newCreateLogImage;
  onMove = newOnMove;
  // The scroll bar of the page disappears
  const { documentElement } = document;
  const scrollBarWidth = window.innerWidth - documentElement.clientWidth;
  documentElement.style.setProperty('--scroll-bar-width', `${scrollBarWidth}px`);
  viewer.showModal();
  show(newPosition);
}

function move(offset) {
  if (results[position + offset]) {
    show(position + offset);
    onMove(position);
  }
}

function show(newPosition) {
  position = newPosition;
  const result = results[position];
  name.textContent = result.file.name;
  info.replaceChildren(...createInfo(result));
  document.getElementById('viewer-position').textContent = `${position + 1} / ${results.length}`;

  previousButton.disabled = position === 0;
  nextButton.disabled = position === results.length - 1;
  // A button that is disabled loses the focus, and then the keys do not reach the dialog
  if (!viewer.contains(document.activeElement) || document.activeElement.disabled) view.focus();
  showLogImage(result);
}

function createInfo({ number, isError, multiple, blank }) {
  const paragraph = (...content) => create('p', {}, ...content);
  const list = items => create('ul', {}, ...items.map(item => create('li', {}, item)));

  const content = [paragraph(t('numberInSpreadsheet', number))];
  if (isError) {
    content.push(paragraph(...createLabels({ isError })), paragraph(t('scanError')));
  } else if (!multiple.length && !blank.length) {
    content.push(paragraph(t('nothingToCheck')));
  }
  if (multiple.length) {
    content.push(
      paragraph(...createLabels({ multiple })),
      list(multiple.map(({ number, text, answers }) => `${number}. ${text}: ${answers.join(';')}`)),
    );
  }
  if (blank.length) {
    content.push(
      paragraph(...createLabels({ blank })),
      list(blank.map(({ number, text }) => `${number}. ${text}`)),
    );
  }
  return content;
}

async function showLogImage(result) {
  // The thumbnail has the same shape, so it can be shown until the log image is ready
  setZoom(false);
  setImage(result.thumbnail);
  setLogImage(null);
  error.hidden = true;
  view.classList.add('is-loading');

  // When the user moves on in the meantime, only the last log image is created
  const isShown = () => viewer.open && results[position] === result;
  await creation;
  if (!isShown()) return;
  creation = createLogImage(result).catch(error => {
    console.error(error);
    return null;
  });
  const newLogImage = await creation;
  if (!isShown()) return;

  view.classList.remove('is-loading');
  error.hidden = newLogImage !== null;
  setImage(newLogImage);
  setLogImage(newLogImage);
}

function setLogImage(blob) {
  logImage = blob;
  zoomButton.disabled = downloadButton.disabled = !blob;
}

function setImage(blob) {
  URL.revokeObjectURL(image.src);
  if (blob) {
    image.src = URL.createObjectURL(blob);
  } else {
    image.removeAttribute('src');
  }
}

function isZoomed() {
  return view.classList.contains('is-zoomed');
}

function setZoom(isZoomed) {
  view.classList.toggle('is-zoomed', isZoomed);
  zoomButton.title = t(isZoomed ? 'showWholeImage' : 'showOriginalSize');
  zoomButton.querySelector('use').setAttribute('href', isZoomed ? '#icon-zoom-out' : '#icon-zoom-in');
}

image.addEventListener('click', ({ offsetX, offsetY }) => {
  if (!logImage) return;

  // The image is as large as it fits in the center of its element. Returns the position from there.
  const { clientWidth, clientHeight, naturalWidth, naturalHeight } = image;
  const scale = Math.min(clientWidth / naturalWidth, clientHeight / naturalHeight);
  const x = (offsetX - clientWidth / 2) / scale;
  const y = (offsetY - clientHeight / 2) / scale;

  setZoom(!isZoomed());
  view.scrollTo(
    (naturalWidth - view.clientWidth) / 2 + x,
    (naturalHeight - view.clientHeight) / 2 + y,
  );
});

zoomButton.addEventListener('click', () => {
  setZoom(!isZoomed());
  // The arrow keys scroll the image while it is zoomed
  view.focus();
});

downloadButton.addEventListener('click', () => {
  download(`Mark2-Log-${name.textContent.replace(/\.[^.]*$/, '')}.png`, logImage);
});

previousButton.addEventListener('click', () => move(-1));
nextButton.addEventListener('click', () => move(1));
document.getElementById('viewer-close').addEventListener('click', () => viewer.close());

viewer.addEventListener('keydown', event => {
  const offset = { ArrowLeft: -1, ArrowRight: 1 }[event.key];
  if (offset && !isZoomed()) {
    event.preventDefault();
    move(offset);
  }
});

viewer.addEventListener('close', () => {
  setImage(null);
  setLogImage(null);
});
