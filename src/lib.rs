//! Mark recognition (OMR) of scanned answer sheets.
//!
//! A port of the recognition of Mark2 (<https://github.com/mark2-omr/Mark2>), which gives the same
//! answers. Everything here is plain Rust that can be tested natively; [`wasm`] has the functions
//! called from the browser.

pub mod digits;
pub mod image;
pub mod layout;
pub mod recognition;
pub mod rendering;
pub mod scan;
#[cfg(target_arch = "wasm32")]
mod wasm;
pub mod xlsx;
