//! Scanned images: JPEG, PNG, GIF and BMP files.

use std::{io::Cursor, num::NonZeroU64};

use image::{ImageDecoder, codecs::bmp::BmpDecoder};
use zune_core::{bytestream::ZCursor, colorspace::ColorSpace, options::DecoderOptions};

/// Larger images are not scans of a page, and would not fit in the memory (A3 in 600 dpi has 70
/// million pixels)
const MAX_PIXELS: u32 = 150_000_000;

/// An image with 8 bits per channel, row by row from the top.
pub struct Image {
    pub width: usize,
    pub height: usize,
    /// 1 for grayscale, or 3 for red, green and blue
    pub channels: usize,
    pub pixels: Vec<u8>,
}

impl Image {
    /// Returns nothing when the file is broken or has another format.
    pub fn decode(file: &[u8]) -> Option<Self> {
        let image = match file {
            [0xff, 0xd8, ..] => decode_jpeg(file),
            [0x89, b'P', b'N', b'G', ..] => decode_png(file),
            [b'G', b'I', b'F', b'8', ..] => decode_gif(file),
            [b'B', b'M', ..] => decode_bmp(file),
            _ => None,
        }?;
        let is_complete = image.pixels.len() == image.width * image.height * image.channels;
        is_complete.then_some(image)
    }

    pub fn black(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            channels: 1,
            pixels: vec![0; width * height],
        }
    }

    pub fn row(&self, y: usize) -> &[u8] {
        let stride = self.width * self.channels;
        &self.pixels[y * stride..][..stride]
    }

    /// The red channel of a part of a row. The marks are recognized from it, so that red print is
    /// ignored.
    pub fn red(&self, y: usize, left: usize, right: usize) -> impl Iterator<Item = u8> {
        self.row(y)[left * self.channels..right * self.channels]
            .iter()
            .step_by(self.channels)
            .copied()
    }

    /// The image after a quarter turn clockwise.
    pub fn turned_right(&self) -> Self {
        let mut pixels = Vec::with_capacity(self.pixels.len());
        for x in 0..self.width {
            for y in (0..self.height).rev() {
                let start = (y * self.width + x) * self.channels;
                pixels.extend_from_slice(&self.pixels[start..][..self.channels]);
            }
        }
        Self {
            width: self.height,
            height: self.width,
            channels: self.channels,
            pixels,
        }
    }

    /// The image after a half turn.
    pub fn turned_around(mut self) -> Self {
        // This reverses the channels of each pixel as well, which are then put back in order
        self.pixels.reverse();
        if self.channels > 1 {
            for pixel in self.pixels.chunks_exact_mut(self.channels) {
                pixel.reverse();
            }
        }
        self
    }
}

/// Returns the size of an image, or nothing when an image of that size cannot be decoded.
fn checked_size(width: usize, height: usize) -> Option<(usize, usize)> {
    let pixels = width.checked_mul(height)?;
    let is_possible = (1..=MAX_PIXELS as usize).contains(&pixels);
    is_possible.then_some((width, height))
}

fn decode_jpeg(file: &[u8]) -> Option<Image> {
    let options = DecoderOptions::default().set_strict_mode(false);
    let mut decoder = zune_jpeg::JpegDecoder::new_with_options(ZCursor::new(file), options);
    decoder.decode_headers().ok()?;
    let (width, height) = decoder.dimensions()?;
    let (width, height) = checked_size(width, height)?;

    // The color conversion takes about as long as the rest, and is not needed for grayscale scans
    let is_gray = decoder.input_colorspace()? == ColorSpace::Luma;
    let (channels, colorspace) = if is_gray {
        (1, ColorSpace::Luma)
    } else {
        (3, ColorSpace::RGB)
    };
    decoder.set_options(options.jpeg_set_out_colorspace(colorspace));
    Some(Image {
        width,
        height,
        channels,
        pixels: decoder.decode().ok()?,
    })
}

fn decode_png(file: &[u8]) -> Option<Image> {
    let limits = png::Limits {
        bytes: MAX_PIXELS as usize * 4,
    };
    let mut decoder = png::Decoder::new_with_limits(Cursor::new(file), limits);
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().ok()?;
    let (width, height) = reader.info().size();
    let (width, height) = checked_size(width as usize, height as usize)?;
    let mut pixels = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut pixels).ok()?;
    pixels.truncate(info.buffer_size());

    // The colors of transparent pixels are used as they are
    let channels = match info.color_type {
        png::ColorType::Grayscale => 1,
        png::ColorType::GrayscaleAlpha => {
            pixels = pixels
                .as_chunks::<2>()
                .0
                .iter()
                .map(|&[gray, _]| gray)
                .collect();
            1
        }
        png::ColorType::Rgba => {
            pixels = without_alpha(&pixels);
            3
        }
        _ => 3,
    };
    Some(Image {
        width,
        height,
        channels,
        pixels,
    })
}

fn without_alpha(pixels: &[u8]) -> Vec<u8> {
    let pixels = pixels.as_chunks::<4>().0.iter();
    pixels
        .flat_map(|&[red, green, blue, _]| [red, green, blue])
        .collect()
}

/// Decodes the first frame.
fn decode_gif(file: &[u8]) -> Option<Image> {
    let mut options = gif::DecodeOptions::new();
    options.set_memory_limit(gif::MemoryLimit::Bytes(NonZeroU64::new(MAX_PIXELS.into())?));
    let mut decoder = options.read_info(file).ok()?;
    let (width, height) = checked_size(decoder.width().into(), decoder.height().into())?;
    let global_palette = decoder.global_palette().map(<[u8]>::to_vec);
    let frame = decoder.read_next_frame().ok()??;
    let palette = frame.palette.as_ref().or(global_palette.as_ref())?;

    let mut pixels = vec![0; width * height * 3];
    let frame_width = usize::from(frame.width);
    for (i, &index) in frame.buffer.iter().enumerate() {
        let x = usize::from(frame.left) + i % frame_width;
        let y = usize::from(frame.top) + i / frame_width;
        if x < width && y < height && frame.transparent != Some(index) {
            let color = palette.get(usize::from(index) * 3..)?.get(..3)?;
            pixels[(y * width + x) * 3..][..3].copy_from_slice(color);
        }
    }
    Some(Image {
        width,
        height,
        channels: 3,
        pixels,
    })
}

fn decode_bmp(file: &[u8]) -> Option<Image> {
    let decoder = BmpDecoder::new(Cursor::new(file)).ok()?;
    let (width, height) = decoder.dimensions();
    let (width, height) = checked_size(width as usize, height as usize)?;
    let has_alpha = decoder.color_type().has_alpha();
    let mut pixels = vec![0; usize::try_from(decoder.total_bytes()).ok()?];
    decoder.read_image(&mut pixels).ok()?;
    if has_alpha {
        pixels = without_alpha(&pixels);
    }
    let channels = pixels.len() / (width * height);
    Some(Image {
        width,
        height,
        channels,
        pixels,
    })
}
