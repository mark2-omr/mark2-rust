//! Reading and writing of Excel spreadsheets (.xlsx), limited to what the layouts and the results
//! need.
//!
//! The crates for spreadsheets support much more, and would make the download several times larger.

mod archive;
mod reader;
mod writer;

pub use reader::read_first_sheet;
pub use writer::{AnswerSheet, ScanAnswers, write_result};

/// The first two headers of a result, which also tell it from a layout
pub const RESULT_HEADERS: (&str, &str) = ("No", "File");

/// Reads the escape at the beginning of a text, such as `_x000D_`. Excel stores the characters that
/// XML does not allow in this way. Returns the character and the length of the escape.
fn parse_escape(text: &str) -> Option<(char, usize)> {
    const LENGTH: usize = "_x0000_".len();
    let escape = text.get(..LENGTH)?;
    let digits = escape.strip_prefix("_x")?.strip_suffix('_')?;
    if !digits.bytes().all(|digit| digit.is_ascii_hexdigit()) {
        return None;
    }
    let code = u32::from_str_radix(digits, 16).ok()?;
    Some((char::from_u32(code)?, LENGTH))
}
