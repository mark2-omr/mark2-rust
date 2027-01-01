// Runs the functions of the Rust code in a Web Worker. They are called through the pool.

import { initSync, readLayoutFile, readRepositoryLayout, Scan, writeResult } from './mark2.js';

const functions = {
  /** Reads the pages of a layout from a spreadsheet. */
  readLayoutFile(file) {
    return JSON.parse(readLayoutFile(read(file)));
  },

  /** Reads the pages of a layout from its rows in the repository. */
  readRepositoryLayout(rows) {
    return JSON.parse(readRepositoryLayout(JSON.stringify(rows)));
  },

  /**
   * Returns the answers, which are null when the scan could not be recognized, a thumbnail, and the
   * number that is printed on the page, if it is certain.
   */
  recognize(file, page, thresholds) {
    return useScan(file, page, thresholds, scan => ({
      answers: JSON.parse(scan.answers),
      thumbnail: new Blob([scan.thumbnail()], { type: 'image/jpeg' }),
      pageNumber: scan.pageNumber,
    }));
  },

  /** Returns the scan with the recognized areas. */
  createLogImage(file, page, thresholds) {
    return useScan(file, page, thresholds, scan => (
      new Blob([scan.logImage()], { type: 'image/png' })
    ));
  },

  /** Returns the spreadsheet with the answers of all the answer sheets. */
  writeResult(pages, sheets, isJapanese) {
    const file = writeResult(JSON.stringify(pages), JSON.stringify(sheets), isJapanese);
    const type = 'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet';
    return new Blob([file], { type });
  },
};

function read(file) {
  return new Uint8Array(new FileReaderSync().readAsArrayBuffer(file));
}

function useScan(file, page, { color, area }, use) {
  const scan = new Scan(read(file), JSON.stringify(page), color, area);
  try {
    return use(scan);
  } finally {
    scan.free();
  }
}

addEventListener('message', ({ data: { module, name, args } }) => {
  if (module) {
    initSync({ module });
    postMessage({});
    return;
  }

  try {
    postMessage({ result: functions[name](...args) });
  } catch (error) {
    // The memory can be in any state after a panic
    const isBroken = error instanceof WebAssembly.RuntimeError;
    postMessage({ error: error.message, isBroken });
  }
});
