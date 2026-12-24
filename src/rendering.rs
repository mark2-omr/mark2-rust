//! Draws the areas that were recognized over the scan, in its original size or as a thumbnail.

use crate::{image::Image, recognition::Overlay};

/// Sharp enough for the size the thumbnails are shown at on a high-density display
const THUMBNAIL_WIDTH: usize = 320;
const THUMBNAIL_QUALITY: u8 = 70;

/// Creates a JPEG file with a small version of the scan.
pub fn thumbnail(image: &Image, overlays: &[Overlay]) -> Vec<u8> {
    let mut canvas = shrink(image, THUMBNAIL_WIDTH);
    let scale = (
        canvas.width as f64 / image.width as f64,
        canvas.height as f64 / image.height as f64,
    );
    draw(&mut canvas, overlays, scale);

    let mut file = Vec::new();
    let mut encoder = jpeg_encoder::Encoder::new(&mut file, THUMBNAIL_QUALITY);
    encoder.set_sampling_factor(jpeg_encoder::SamplingFactor::F_2_2);
    encoder
        .encode(
            &canvas.pixels,
            canvas.width as u16,
            canvas.height as u16,
            jpeg_encoder::ColorType::Rgb,
        )
        .expect("the thumbnail is small enough");
    file
}

/// Creates a PNG file with the scan in its original size.
pub fn log_image(image: &Image, overlays: &[Overlay]) -> Vec<u8> {
    let mut canvas = to_rgb(image);
    draw(&mut canvas, overlays, (1.0, 1.0));

    let mut file = Vec::new();
    let mut encoder = png::Encoder::new(&mut file, canvas.width as u32, canvas.height as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_compression(png::Compression::Fast);
    let result = encoder
        .write_header()
        .and_then(|mut writer| writer.write_image_data(&canvas.pixels));
    result.expect("writing to memory does not fail");
    file
}

fn to_rgb(image: &Image) -> Image {
    let pixels = match image.channels {
        1 => image.pixels.iter().flat_map(|&gray| [gray; 3]).collect(),
        _ => image.pixels.clone(),
    };
    Image {
        width: image.width,
        height: image.height,
        channels: 3,
        pixels,
    }
}

/// Blends the overlays into an RGB image, which can have another scale than the scan.
fn draw(canvas: &mut Image, overlays: &[Overlay], (scale_x, scale_y): (f64, f64)) {
    let scaled = |position: i32, scale: f64, size: usize| {
        let position = (f64::from(position) * scale).round_ties_even();
        (position.max(0.0) as usize).min(size)
    };
    let stride = canvas.width * 3;
    for Overlay { rect, color, alpha } in overlays {
        // The result for each value that a channel can have
        let blended = color.map(|color| {
            std::array::from_fn::<u8, 256, _>(|value| {
                let ratio = (value as f32 * (1.0 - alpha) + f32::from(color) * alpha) / 255.0;
                (ratio * 255.0 + 0.5) as u8
            })
        });

        let [left, right] = [rect.left, rect.right].map(|x| scaled(x, scale_x, canvas.width) * 3);
        let [top, bottom] = [rect.top, rect.bottom].map(|y| scaled(y, scale_y, canvas.height));
        for y in top..bottom {
            let row = &mut canvas.pixels[y * stride..][..stride];
            // An empty area has no pixels to draw
            let pixels = row.get_mut(left..right).unwrap_or_default();
            for pixel in pixels.as_chunks_mut::<3>().0 {
                for (value, blended) in pixel.iter_mut().zip(&blended) {
                    *value = blended[usize::from(*value)];
                }
            }
        }
    }
}

/// Averages the pixels that fall on each pixel of a smaller RGB image.
fn shrink(image: &Image, max_width: usize) -> Image {
    let channels = image.channels;
    let width = image.width.min(max_width);
    let height =
        (image.height as f64 * width as f64 / image.width as f64).round_ties_even() as usize;
    let height = height.clamp(1, image.height);

    let mut pixels = Vec::with_capacity(width * height * 3);
    let mut column_sums = vec![0_u32; image.width * channels];
    for y in 0..height {
        // Adding up whole rows first is fast, since it can be done for many pixels at once
        let rows = y * image.height / height..(y + 1) * image.height / height;
        column_sums.fill(0);
        for y in rows.clone() {
            for (sum, &value) in column_sums.iter_mut().zip(image.row(y)) {
                *sum += u32::from(value);
            }
        }

        for x in 0..width {
            let columns = x * image.width / width..(x + 1) * image.width / width;
            let count = (columns.len() * rows.len()) as u32;
            let sums = &column_sums[columns.start * channels..columns.end * channels];
            let average = |channel: usize| {
                (sums.iter().skip(channel).step_by(channels).sum::<u32>() / count) as u8
            };
            pixels.extend(if channels == 1 {
                [average(0); 3]
            } else {
                [average(0), average(1), average(2)]
            });
        }
    }
    Image {
        width,
        height,
        channels: 3,
        pixels,
    }
}
