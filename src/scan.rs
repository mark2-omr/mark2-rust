//! The recognition of one file.

use crate::{
    image::Image,
    layout::Page,
    recognition::{
        Answers, Overlay, Recognition, Rect, Thresholds, read_page_number, recognize, turn_upright,
    },
    rendering,
};

/// A scanned page with the result of its recognition. The page is turned upright.
pub struct Scan {
    image: Image,
    page_number: Option<u32>,
    recognition: Option<Recognition>,
}

impl Scan {
    pub fn recognize(file: &[u8], page: &Page, thresholds: Thresholds) -> Self {
        match Image::decode(file) {
            Some(image) => {
                let image = turn_upright(image);
                let page_number = read_page_number(&image);
                let recognition = recognize(&image, page, thresholds).ok();
                Self {
                    image,
                    page_number,
                    recognition,
                }
            }
            None => Self {
                image: Image::black(595, 842),
                page_number: None,
                recognition: None,
            },
        }
    }

    /// The number that is printed on the page, or nothing when it is not certain. The answers are
    /// always read as those of the given page, whatever its number is.
    pub fn page_number(&self) -> Option<u32> {
        self.page_number
    }

    /// The answers of each question, or nothing when the scan could not be recognized.
    pub fn answers(&self) -> Option<&Answers> {
        self.recognition
            .as_ref()
            .map(|recognition| &recognition.answers)
    }

    /// A small version of the log image as a JPEG file.
    pub fn thumbnail(&self) -> Vec<u8> {
        rendering::thumbnail(&self.image, &self.overlays())
    }

    /// The scan with the areas that were recognized as a PNG file.
    pub fn log_image(&self) -> Vec<u8> {
        rendering::log_image(&self.image, &self.overlays())
    }

    fn overlays(&self) -> Vec<Overlay> {
        match &self.recognition {
            Some(recognition) => recognition.overlays.clone(),
            None => {
                let rect = Rect {
                    left: 0,
                    top: 0,
                    right: self.image.width as i32,
                    bottom: self.image.height as i32,
                };
                vec![Overlay {
                    rect,
                    color: [255, 0, 0],
                    alpha: 0.4,
                }]
            }
        }
    }
}
