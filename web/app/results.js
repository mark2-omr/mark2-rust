/**
 * Returns the result of one scan, with the answers that have to be checked.
 *
 * The place of the scan is its answer sheet and its page. The answers are null when the scan could
 * not be recognized.
 */
export function createResult(file, { sheetIndex, pageIndex, needsCheck }, pages, output) {
  const { answers, thumbnail } = output;
  const page = pages[pageIndex];
  const previousQuestions = pages.slice(0, pageIndex).flatMap(page => page.questions).length;
  const questions = answers === null ? [] : page.questions.map(({ text, kind }, i) => ({
    // The number in the first row of the spreadsheet
    number: previousQuestions + i + 1,
    text,
    kind,
    answers: answers[i],
  }));

  return {
    file,
    page,
    answers,
    thumbnail,
    // The number in the first column of the spreadsheet
    number: sheetIndex + 1,
    isError: answers === null,
    // Whether the scan may belong to another answer sheet
    needsCheck,
    multiple: questions.filter(({ kind, answers }) => kind !== 'multiple' && answers.length > 1),
    blank: questions.filter(({ kind, answers }) => kind !== 'other' && answers.length === 0),
  };
}
