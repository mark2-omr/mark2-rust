// Puts the scans together to answer sheets, by the numbers that are printed on the pages.

/** The squares on a page show one of these many numbers. The page after the last one has the first. */
const NUMBER_COUNT = 7;

/**
 * Sheets that were printed before there were page numbers have the first one on all pages. The
 * numbers are only used when more of the scans than this have another one, and not when there is just
 * something on a few of them that looks like it.
 */
const MIN_NUMBERED_RATIO = 0.1;

/**
 * Returns the answer sheets with the index of the scan of each page, which is null when the page is
 * missing.
 *
 * The scans are expected to have the pages of the layout over and over again. With page numbers, a
 * sheet can also have its pages in another order, and a missing page does not move all the scans
 * after it to other pages. Such a sheet needs a check, since its scans can belong to different
 * sheets: when a page is missing in 1, 2, 1, 2, the rest looks like sheets that were turned over.
 */
export function arrangeScans(scans, pageCount) {
  const pageNumbers = Array.from({ length: pageCount }, (_, page) => page % NUMBER_COUNT + 1);
  // A number that the layout does not have is as good as none
  const numbers = scans.map(({ pageNumber }) => (
    pageNumbers.includes(pageNumber) ? pageNumber : null
  ));
  const isNumbered = areNumbered(numbers);

  return split(numbers, pageNumbers, isNumbered).map(sheet => {
    if (!isNumbered) {
      return { scans: pageNumbers.map((_, page) => sheet[page] ?? null), needsCheck: false };
    }
    const pages = placeOnPages(sheet, numbers, pageNumbers);
    return {
      scans: pages,
      needsCheck: pages.some((scan, page) => scan !== sheet[page])
        // Scans that could not be recognized are errors already
        || sheet.some(scan => numbers[scan] === null && scans[scan].answers !== null),
    };
  });
}

function areNumbered(numbers) {
  const known = numbers.filter(number => number !== null);
  return known.filter(number => number > 1).length > known.length * MIN_NUMBERED_RATIO;
}

/** Splits the indices of the scans into those of each answer sheet. */
function split(numbers, pageNumbers, isNumbered) {
  const sheets = [];
  for (const [scan, number] of numbers.entries()) {
    const sheet = sheets.at(-1);
    const isComplete = !sheet || sheet.length === pageNumbers.length;
    if (isComplete || isNumbered && startsSheet(number, sheet.map(scan => numbers[scan]))) {
      sheets.push([scan]);
    } else {
      sheet.push(scan);
    }
  }
  return sheets;

  /** Whether a scan cannot be on the same sheet as the ones before, from their numbers. */
  function startsSheet(number, previous) {
    if (number === null) return false;
    // Something else was scanned in between, such as the blank back of the last page
    if (number === 1 && previous.every(number => number === null)) return true;

    const count = list => list.filter(other => other === number).length;
    return count(previous) === count(pageNumbers);
  }
}

/** Returns the scan for each page of an answer sheet. */
function placeOnPages(sheet, numbers, pageNumbers) {
  const pages = pageNumbers.map(() => null);
  for (const scan of sheet) {
    if (numbers[scan] !== null) {
      const page = pages.findIndex((other, page) => (
        other === null && pageNumbers[page] === numbers[scan]
      ));
      pages[page] = scan;
    }
  }

  // The ones without a number are most likely on the page after the previous scan
  let previousPage = -1;
  for (const scan of sheet) {
    if (numbers[scan] === null) {
      const nextPage = previousPage + 1;
      pages[pages[nextPage] === null ? nextPage : pages.indexOf(null)] = scan;
    }
    previousPage = pages.indexOf(scan);
  }
  return pages;
}
