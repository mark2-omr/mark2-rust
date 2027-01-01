//! The functions that the Web Worker calls. Structures are passed as JSON.

use wasm_bindgen::prelude::*;

use crate::{
    layout::{self, LayoutError, Page},
    recognition::Thresholds,
    scan, xlsx,
};

/// Reads a layout from a spreadsheet, and returns the pages.
#[wasm_bindgen(js_name = readLayoutFile)]
pub fn read_layout_file(file: &[u8]) -> Result<String, JsError> {
    let rows = xlsx::read_first_sheet(file).ok_or(LayoutError::Unreadable);
    to_json(rows.and_then(|rows| layout::from_spreadsheet(&rows)))
}

/// Reads a layout from the rows of values that the repository has for it, and returns the pages.
#[wasm_bindgen(js_name = readRepositoryLayout)]
pub fn read_repository_layout(rows: &str) -> Result<String, JsError> {
    let rows: Result<Vec<_>, _> = serde_json::from_str(rows).map_err(|_| LayoutError::Unreadable);
    to_json(rows.and_then(|rows| layout::from_repository(&rows)))
}

/// The message is the name of the text that explains the error to the user.
fn to_json(pages: Result<Vec<Page>, LayoutError>) -> Result<String, JsError> {
    let pages = pages.map_err(|error| {
        JsError::new(match error {
            LayoutError::Unreadable => "layoutUnreadable",
            LayoutError::IsResult => "layoutIsResult",
            LayoutError::PageNumber => "layoutPageNumber",
            LayoutError::NoQuestions => "layoutNoQuestions",
        })
    })?;
    Ok(serde_json::to_string(&pages)?)
}

/// Creates the spreadsheet with the results.
#[wasm_bindgen(js_name = writeResult)]
pub fn write_result(pages: &str, sheets: &str, is_japanese: bool) -> Result<Vec<u8>, JsError> {
    let pages: Vec<Page> = serde_json::from_str(pages)?;
    let sheets: Vec<xlsx::AnswerSheet> = serde_json::from_str(sheets)?;
    Ok(xlsx::write_result(&pages, &sheets, is_japanese))
}

/// A scanned page with the result of its recognition.
#[wasm_bindgen]
pub struct Scan(scan::Scan);

#[wasm_bindgen]
impl Scan {
    #[wasm_bindgen(constructor)]
    pub fn new(
        file: &[u8],
        page: &str,
        color_threshold: f64,
        area_threshold: f64,
    ) -> Result<Self, JsError> {
        let thresholds = Thresholds {
            color: color_threshold,
            area: area_threshold,
        };
        Ok(Self(scan::Scan::recognize(
            file,
            &serde_json::from_str(page)?,
            thresholds,
        )))
    }

    /// The number that is printed on the page, or undefined when it is not certain.
    #[wasm_bindgen(getter, js_name = pageNumber)]
    pub fn page_number(&self) -> Option<u32> {
        self.0.page_number()
    }

    /// The answers of each question, or null when the scan could not be recognized.
    #[wasm_bindgen(getter)]
    pub fn answers(&self) -> Result<String, JsError> {
        Ok(serde_json::to_string(&self.0.answers())?)
    }

    /// A small version of the log image as a JPEG file.
    pub fn thumbnail(&self) -> Vec<u8> {
        self.0.thumbnail()
    }

    /// The scan with the areas that were recognized as a PNG file.
    #[wasm_bindgen(js_name = logImage)]
    pub fn log_image(&self) -> Vec<u8> {
        self.0.log_image()
    }
}
