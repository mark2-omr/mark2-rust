/** The language of the page: Japanese, or English for everyone else */
export const isJapanese = /^ja\b/i.test(navigator.language);

const texts = {
  aboutMark2: ['Mark2について', 'About Mark2'],
  advancedSettings: ['詳細設定', 'Advanced Settings'],
  areaThreshold: ['面積閾値', 'Area Threshold'],
  automatic: [size => `${size} (自動)`, size => `${size} (Auto)`],
  close: ['閉じる', 'Close'],
  colorThreshold: ['色閾値', 'Color Threshold'],
  darkMode: ['ダークモード', 'Dark mode'],
  download: ['ダウンロード', 'Download'],
  downloadLogImage: ['ログ画像をダウンロード', 'Download the log image'],
  elapsedTime: [seconds => `処理時間: ${seconds} 秒`, seconds => `Elapsed Time: ${seconds} seconds`],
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
  nextImage: ['次の画像', 'Next image'],
  nextPage: ['次のページ', 'Next page'],
  parallelism: ['並列数', 'Parallelism'],
  previousImage: ['前の画像', 'Previous image'],
  previousPage: ['前のページ', 'Previous page'],
  showOriginalSize: ['原寸で表示', 'Show in original size'],
  showWholeImage: ['全体を表示', 'Show the whole image'],
  startRecognition: ['マーク認識を開始', 'Start Recognition'],
  surveyError: [
    '座標データを読み込むことができません。URLを確認して、ページを再読み込みしてください。',
    'The layout could not be loaded. Check the URL and reload the page.',
  ],
  unorderedSheets: [
    count => `${count} 件の調査票で、ページの順番や枚数が合いません。枠がオレンジ色の画像と、結果のFile列に色が付いた行を確認してください。`,
    count => `${count} answer sheets have missing pages or pages in another order. Check the images with an orange frame, and the rows of the result whose files are highlighted.`,
  ],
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
