# Mark2 (Rust)

Mark2 is a web application for mark recognition. This is a version of [Mark2](https://github.com/mark2-omr/Mark2) whose recognition is written in Rust and runs in the browser as WebAssembly. It gives the same answers as the original, and starts and works much faster.

**Try it: https://omr.mark2.org/**

Everything runs in the browser. The scans are not sent anywhere.

## Requirements

- [Rust](https://rustup.rs/) (`rust-toolchain.toml` selects the toolchain and the WebAssembly target)
- [Node.js](https://nodejs.org/) 24 or later, only for the tests of the scripts

## Build

```sh
% cargo xtask build
```

This creates the site in `dist/`. There is nothing else to install: the build uses `wasm-bindgen` as a library, and the page is plain HTML, CSS and JavaScript.

## Testing locally

```sh
% python3 -m http.server --directory dist 8000
```

Any other static web server works as well. On http://localhost:8000 a new build is shown after reloading the page. On http://127.0.0.1:8000 the service worker is installed as in production, so the page works offline. After a new build, it reloads itself when it is not used.

## Tests

```sh
% cargo test
% cargo clippy --workspace --all-targets
% node --test
```

`tests/wasm.test.js` tests the site in `dist/`, and is skipped when it has not been built.

## Deployment

Pushing to `main` runs `.github/workflows/github-pages.yml`, which builds the site and deploys it to GitHub Pages at https://omr.mark2.org/.

The contents of `dist/` can also be copied to any other static web server. The app only uses relative URLs, so it can be in any folder.

It can replace the original Mark2 at the same address: the original is updated to this version when it is opened, and users keep their dark mode setting.

## Page numbers

Squares between the two at the top of a sheet show the number of its page, so that Mark2 finds the questions of a page by itself. They are as large as the ones in the corners, 3 % of the width and 2 % of the height of the page, with their top edge at 3 % of the height:

| Square | Left edge | Page 1 | 2 | 3 | 4 | 5 | 6 | 7 |
| --- | --- | :-: | :-: | :-: | :-: | :-: | :-: | :-: |
| Left (1) | 37 % | ■ | | ■ | | ■ | | ■ |
| Center (4) | 48.5 % | | | | ■ | ■ | ■ | ■ |
| Right (2) | 60 % | | ■ | ■ | | | ■ | ■ |

The eighth page starts again with the squares of the first one. Nothing else should be printed close to the three positions. At the bottom, where a page that is upside down has them, there can be small text such as a page number, but nothing that looks like these squares.

- The scans still have to be in order, with one answer sheet after another. Within an answer sheet, the pages can be in any order.
- Answer sheets with missing pages or pages in another order are highlighted, since their scans can belong to different answer sheets. This cannot always be seen from the page numbers: when the second page of one sheet and the first page of the next are missing, the rest looks like one sheet.
- Older sheets have the left square on all pages. When nearly all the scans have this number, they are read in the order of the pages, as before.

## How it works

| Path | Contents |
| --- | --- |
| `src/image.rs` | Reads JPEG, PNG, GIF and BMP files |
| `src/recognition.rs` | Finds the squares in the corners of the page, turns it upright, and reads its number and the marks |
| `src/digits/` | Handwritten digit recognition, see its [README](src/digits/README.md) |
| `src/rendering.rs` | Log images and thumbnails |
| `src/layout.rs` | The layout of the answer sheets |
| `src/xlsx/` | Reads the layouts and writes the results as spreadsheets |
| `src/wasm.rs` | The functions that are called from JavaScript |
| `web/index.html`, `web/app/` | The page. `texts.js` has all the texts in Japanese and English |
| `web/app/answer-sheets.js` | Puts the scans together to answer sheets by their page numbers |
| `web/app/pool.js`, `web/app/worker.js` | Web Workers that run the Rust code in parallel |
| `web/service-worker.js` | Keeps the app in a cache |
| `samples/` | Sample answer sheets, layouts, and scans in [Japanese](samples/ja/README.md) and [English](samples/en/README.md) |
| `xtask/` | The build |

The browser compiles the Rust code once and shares it with all the workers, which are only started when there is something to do.

The build puts everything that the page loads into a folder with a version in its name, so that files of different versions are never mixed.

## Differences from the original

The answers can only differ when a mark is almost exactly at a threshold, since the JPEG files are decoded by another library whose colors differ slightly. PNG, GIF and BMP files give exactly the same answers.

- Canceling the dialog for choosing files keeps the files that were chosen before.
- Images can be larger than 24 MB.
- Pages that were scanned on their side or upside down are turned upright. This needs a square between the ones at the top of the sheet. Sheets without it have to be scanned upright, as before.
- The pages of an answer sheet are found by their [numbers](#page-numbers), when they are printed on the sheets.
- Questions with `type` `3` in the layout allow multiple marks as normal answers (not highlighted in the results).
- The text of a question that Excel has converted to a date is shown as a number in the results.

## License

MIT, see [LICENSE](LICENSE). The model for the digits is from the ONNX Model Zoo under the Apache License 2.0, see [src/digits/LICENSE](src/digits/LICENSE). The files in `tests/fixtures/` are from the samples of Mark2.
