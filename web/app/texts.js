/** The language of the page: Japanese, or English for everyone else */
export const isJapanese = /^ja\b/i.test(navigator.language);

const texts = {
  aboutMark2: ['Mark2について', 'About Mark2'],
  advancedSettings: ['詳細設定', 'Advanced Settings'],
  allScans: ['すべて', 'All'],
  areaThreshold: ['面積閾値', 'Area Threshold'],
  automatic: [size => `${size} (自動)`, size => `${size} (Auto)`],
  blank: ['空欄', 'Blank'],
  close: ['閉じる', 'Close'],
  colorThreshold: ['色閾値', 'Color Threshold'],
  darkMode: ['ダークモード', 'Dark mode'],
  download: ['ダウンロード', 'Download'],
  downloadLogImage: ['ログ画像をダウンロード', 'Download the log image'],
  elapsedTime: [seconds => `処理時間: ${seconds} 秒`, seconds => `Elapsed Time: ${seconds} seconds`],
  error: ['エラー', 'Error'],
  failedScans: [
    count => `${count} 個の画像ファイルを認識できませんでした。`,
    count => `${count} images could not be recognized.`,
  ],
  firstPage: ['最初のページ', 'First page'],
  gitHubRepository: ['GitHubリポジトリ', 'GitHub Repository'],
  imagesLoaded: [
    count => `${count} 個の画像ファイルが読み込まれました。`,
    count => `${count} images loaded.`,
  ],
  lastPage: ['最後のページ', 'Last page'],
  layout: ['座標データ', 'Layout'],
  layoutIsResult: [
    '座標ファイルではなく、認識結果のファイルです。',
    'This is a result file, not a layout file.',
  ],
  layoutLoaded: ['座標ファイルが読み込まれました。', 'Layout file loaded.'],
  layoutNoQuestions: ['座標データに設問がありません。', 'The layout has no questions.'],
  layoutPageNumber: [
    '座標データに1より小さいページ番号があります。',
    'The layout has a page number less than 1.',
  ],
  layoutUnreadable: ['座標データを読み込めませんでした。', 'The layout could not be loaded.'],
  lightMode: ['ライトモード', 'Light mode'],
  loadImages: ['画像ファイルの読み込み', 'Load Images'],
  loadLayout: ['座標ファイルの読み込み', 'Load Layout'],
  logImageError: ['ログ画像を作成できませんでした。', 'The log image could not be created.'],
  markRecognition: ['マーク認識', 'Mark Recognition'],
  menu: ['メニュー', 'Menu'],
  multipleMarks: ['複数マーク', 'Multiple marks'],
  newVersion: ['新しいバージョンが利用可能です。', 'A new version is available.'],
  nextImage: ['次の画像', 'Next image'],
  nextPage: ['次のページ', 'Next page'],
  nothingToCheck: ['確認が必要な回答はありません。', 'No answers to check.'],
  numberInSpreadsheet: [
    number => `Excelの「No」: ${number}`,
    number => `No in the spreadsheet: ${number}`,
  ],
  parallelism: ['並列数', 'Parallelism'],
  previousImage: ['前の画像', 'Previous image'],
  previousPage: ['前のページ', 'Previous page'],
  scanError: ['この画像は認識できませんでした。', 'This image could not be recognized.'],
  showOriginalSize: ['原寸で表示', 'Show in original size'],
  showWholeImage: ['全体を表示', 'Show the whole image'],
  startRecognition: ['マーク認識を開始', 'Start Recognition'],
  surveyError: [
    '座標データを読み込むことができません。URLを確認して、ページを再読み込みしてください。',
    'The layout could not be loaded. Check the URL and reload the page.',
  ],
  updateNow: ['今すぐ更新', 'Update now'],
  withBlanks: ['空欄あり', 'With blanks'],
  workersError: [
    'ワーカーを起動できませんでした。マーク認識を開始すると、もう一度起動します。',
    'The workers could not be started. Start the recognition to try again.',
  ],
};

/** Returns a text in the language of the page. */
export function t(name, value) {
  const text = texts[name][isJapanese ? 0 : 1];
  return typeof text === 'function' ? text(value) : text;
}

/** Whether there is a text with this name. */
export function hasText(name) {
  return Object.hasOwn(texts, name);
}

/** Fills in the texts of the elements with a data-text or data-title attribute. */
export function translatePage() {
  document.documentElement.lang = isJapanese ? 'ja' : 'en';
  for (const element of document.querySelectorAll('[data-text]')) {
    element.textContent = t(element.dataset.text);
  }
  for (const element of document.querySelectorAll('[data-title]')) {
    element.title = t(element.dataset.title);
  }
}
