// The card where the layout and the images are chosen, and the recognition.

import { download } from './dom.js';
import { hideGallery, showGallery } from './gallery.js';
import { showError, showMessage } from './messages.js';
import { sortNaturally } from './natural-sort.js';
import { WorkerPool } from './pool.js';
import { fetchSurvey } from './repository.js';
import { createResult } from './results.js';
import { hasText, isJapanese, t, translatePage } from './texts.js';
import { setUpTheme } from './theme.js';
import { watchUpdates } from './updates.js';

const title = document.getElementById('title');
const layoutButton = document.getElementById('load-layout');
const layoutInput = document.getElementById('layout-file');
const layoutMessage = document.getElementById('layout-message');
const layoutSelect = document.getElementById('layout-select');
const imagesButton = document.getElementById('load-images');
const imagesInput = document.getElementById('image-files');
const imagesMessage = document.getElementById('images-message');
const areaThreshold = document.getElementById('area-threshold');
const colorThreshold = document.getElementById('color-threshold');
const parallelism = document.getElementById('parallelism');
const startButton = document.getElementById('start');
const workersError = document.getElementById('workers-error');
const progressCard = document.getElementById('progress-card');
const progress = document.getElementById('progress');
const progressText = document.getElementById('progress-text');
const downloadButton = document.getElementById('download');

// One processor is left for the page and the rest of the system
const processors = navigator.hardwareConcurrency ?? 1;
const automaticParallelism = Math.min(Math.max(processors - 1, 1), 8);
const pool = new WorkerPool(automaticParallelism);

/** The pages of the layout that was loaded from a file, or the layouts of a survey */
let pages = null;
let survey = null;
let imageFiles = [];
let isRunning = false;
/** Whether the dialog for choosing files is open */
let isChoosingFiles = false;
/** The last recognition: the pages and the thresholds it was started with, and its results */
let recognition = null;

addEventListener('error', ({ message }) => showError(message));
addEventListener('unhandledrejection', ({ reason }) => showError(String(reason)));

translatePage();
document.title = `Mark2 - ${t('markRecognition')}`;
setUpTheme();
setUpParallelism();
setUpThreshold(areaThreshold);
setUpThreshold(colorThreshold);
updateControls();

pool.start().catch(showWorkersError);
const surveyId = new URLSearchParams(location.search).get('r');
if (surveyId) {
  loadSurvey(surveyId);
} else {
  title.textContent = t('markRecognition');
}
watchUpdates(() => (
  // The file is chosen some time before its pages are known
  !isRunning && !isChoosingFiles && !layoutInput.files.length && !pages && !imageFiles.length
)).catch(console.error);

function setUpParallelism() {
  for (let size = 1; size <= processors; size++) {
    parallelism.add(new Option(size === automaticParallelism ? t('automatic', size) : size, size));
  }
  parallelism.value = automaticParallelism;
  parallelism.addEventListener('change', () => {
    pool.size = Number(parallelism.value);
  });
}

function setUpThreshold(input) {
  const output = document.querySelector(`output[for="${input.id}"]`);
  const update = () => {
    output.value = input.value;
  };
  input.addEventListener('input', update);
  update();
}

/** Only enables the controls that can be used. */
function updateControls() {
  for (const control of [layoutButton, layoutSelect, imagesButton, parallelism]) {
    control.disabled = isRunning;
  }
  startButton.disabled = isRunning || !(pages ?? survey) || !imageFiles.length;
  progressCard.hidden = !isRunning && !recognition;
  progressText.hidden = !isRunning;
  downloadButton.hidden = isRunning;
}

/** The results do not belong to the layout or the images any more when these change. */
function clearResults() {
  recognition = null;
  hideGallery();
}

layoutButton.addEventListener('click', () => openFiles(layoutInput));
imagesButton.addEventListener('click', () => openFiles(imagesInput));

function openFiles(input) {
  // The same file can be chosen again, such as after it was changed
  input.value = '';
  isChoosingFiles = true;
  input.click();
}

for (const input of [layoutInput, imagesInput]) {
  for (const type of ['change', 'cancel']) {
    input.addEventListener(type, () => {
      isChoosingFiles = false;
    });
  }
}

layoutInput.addEventListener('change', async () => {
  const [file] = layoutInput.files;
  if (!file) return;

  try {
    pages = await pool.call('readLayoutFile', file);
    layoutMessage.value = t('layoutLoaded');
    clearResults();
  } catch (error) {
    // The results stay, since they belong to the layout before
    pages = null;
    layoutMessage.value = layoutError(error);
  }
  updateControls();
});

function layoutError(error) {
  console.error(error);
  return t(hasText(error.message) ? error.message : 'layoutUnreadable');
}

imagesInput.addEventListener('change', () => {
  if (!imagesInput.files.length) return;

  imageFiles = [...imagesInput.files];
  imagesMessage.value = t('imagesLoaded', imageFiles.length);
  clearResults();
  updateControls();
});

/** Uses the layouts of a survey in the repository instead of a file. */
async function loadSurvey(id) {
  document.body.ariaBusy = true;
  try {
    survey = await fetchSurvey(id);
    for (const [index, { name }] of survey.layouts.entries()) {
      layoutSelect.add(new Option(name, index));
    }
    layoutSelect.addEventListener('change', () => {
      clearResults();
      updateControls();
    });
    document.getElementById('layout-row').hidden = true;
    layoutSelect.hidden = false;
  } catch (error) {
    console.error(error);
    showError(t('surveyError'));
  }
  title.textContent = survey?.name ?? t('markRecognition');
  document.body.ariaBusy = null;
  updateControls();
}

startButton.addEventListener('click', async () => {
  workersError.hidden = true;
  clearResults();
  isRunning = true;
  updateControls();
  try {
    recognition = await recognize();
  } finally {
    isRunning = false;
    updateControls();
  }
  if (recognition) showResults();
});

/** Returns nothing when the recognition cannot start, after an error was shown. */
async function recognize() {
  const thresholds = {
    area: areaThreshold.valueAsNumber / 100,
    color: colorThreshold.valueAsNumber / 100,
  };
  const files = sortNaturally(imageFiles);
  const startTime = performance.now();
  progressText.textContent = `0 / ${files.length}`;
  progress.max = files.length;

  // The Rust code can still be loading
  progress.removeAttribute('value');
  try {
    await pool.start();
  } catch (error) {
    showWorkersError(error);
    return null;
  }
  progress.value = 0;

  if (survey) {
    try {
      pages = await pool.call('readRepositoryLayout', survey.layouts[layoutSelect.value].rows);
    } catch (error) {
      showError(layoutError(error));
      return null;
    }
  }

  const results = await Promise.all(files.map(async (file, index) => {
    const output = await recognizeFile(file, pages[index % pages.length], thresholds);
    progress.value++;
    progressText.textContent = `${progress.value} / ${files.length}`;
    return createResult(file, index, pages, output);
  }));
  return { pages, thresholds, results, duration: performance.now() - startTime };
}

async function recognizeFile(file, page, thresholds) {
  try {
    return await pool.call('recognize', file, page, thresholds);
  } catch (error) {
    // The file could not be read, or the worker failed. The other images are still recognized.
    console.error(file.name, error);
    return { answers: null, thumbnail: null };
  }
}

function showWorkersError(error) {
  console.error(error);
  workersError.hidden = false;
}

function showResults() {
  const { results, thresholds, duration } = recognition;
  showGallery(results, ({ file, page }) => pool.call('createLogImage', file, page, thresholds));
  showMessage(t('elapsedTime', (duration / 1000).toFixed(2)));
  const failedCount = results.filter(result => result.isError).length;
  if (failedCount) showError(t('failedScans', failedCount));
}

downloadButton.addEventListener('click', async () => {
  const { pages, thresholds, results } = recognition;
  const scans = results.map(({ file, answers }) => ({ name: file.name, answers }));
  const file = await pool.call('writeResult', pages, scans, isJapanese);

  const pad = (number, length = 2) => String(Math.round(number)).padStart(length, '0');
  const now = new Date();
  const date = [now.getFullYear(), now.getMonth() + 1, now.getDate()];
  const time = [now.getHours(), now.getMinutes(), now.getSeconds()];
  const name = [
    'Mark2-Result',
    `A${pad(thresholds.area * 100, 3)}`,
    `C${pad(thresholds.color * 100, 3)}`,
    `${date.map(part => pad(part)).join('')}_${time.map(part => pad(part)).join('')}`,
  ].join('-');
  download(`${name}.xlsx`, file);
});
