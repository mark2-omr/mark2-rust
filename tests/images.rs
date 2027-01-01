//! The formats and variants of images that can be read.

use image::{ExtendedColorType, codecs::bmp::BmpEncoder};
use mark2::image::Image;

const WIDTH: usize = 9;
const HEIGHT: usize = 5;
const COLORS: [[u8; 3]; 4] = [[255, 255, 255], [0, 0, 0], [255, 0, 0], [10, 200, 90]];
const GRAYS: [u8; 4] = [255, 0, 90, 200];

/// The color of each pixel: an index into the constants above
fn pattern() -> impl Iterator<Item = usize> {
    (0..WIDTH * HEIGHT).map(|i| (i + i / WIDTH) % 4)
}

fn colors() -> Vec<u8> {
    pattern().flat_map(|i| COLORS[i]).collect()
}

fn grays() -> Vec<u8> {
    pattern().map(|i| GRAYS[i]).collect()
}

fn assert_decoded(file: &[u8], channels: usize, pixels: &[u8]) {
    let image = Image::decode(file).unwrap();
    assert_eq!(
        (image.width, image.height, image.channels),
        (WIDTH, HEIGHT, channels)
    );
    assert_eq!(image.pixels, pixels);
}

fn encode_png(color: png::ColorType, depth: png::BitDepth, data: &[u8]) -> Vec<u8> {
    let mut file = Vec::new();
    let mut encoder = png::Encoder::new(&mut file, WIDTH as u32, HEIGHT as u32);
    encoder.set_color(color);
    encoder.set_depth(depth);
    if color == png::ColorType::Indexed {
        encoder.set_palette(COLORS.as_flattened());
    }
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(data).unwrap();
    writer.finish().unwrap();
    file
}

#[test]
fn png() {
    use png::{BitDepth, ColorType};

    let encode = |color, data: Vec<u8>| encode_png(color, BitDepth::Eight, &data);
    let rgba = pattern().flat_map(|i| {
        let [red, green, blue] = COLORS[i];
        [red, green, blue, 100]
    });
    let gray_alpha = pattern().flat_map(|i| [GRAYS[i], 100]);
    assert_decoded(&encode(ColorType::Rgb, colors()), 3, &colors());
    assert_decoded(&encode(ColorType::Rgba, rgba.collect()), 3, &colors());
    assert_decoded(&encode(ColorType::Grayscale, grays()), 1, &grays());
    assert_decoded(
        &encode(ColorType::GrayscaleAlpha, gray_alpha.collect()),
        1,
        &grays(),
    );
    let indices = pattern().map(|i| i as u8);
    assert_decoded(&encode(ColorType::Indexed, indices.collect()), 3, &colors());

    let deep: Vec<_> = grays().iter().flat_map(|&gray| [gray, 0]).collect();
    let file = encode_png(ColorType::Grayscale, BitDepth::Sixteen, &deep);
    assert_decoded(&file, 1, &grays());

    // Black and white, as many scanners save it
    let file = encode_png(
        ColorType::Grayscale,
        BitDepth::One,
        &[0b0101_0101, 0].repeat(5),
    );
    let row = [0, 255, 0, 255, 0, 255, 0, 255, 0];
    assert_decoded(&file, 1, &row.repeat(5));
}

#[test]
fn gif() {
    let indices: Vec<_> = pattern().map(|i| i as u8).collect();
    let mut file = Vec::new();
    let mut encoder = gif::Encoder::new(
        &mut file,
        WIDTH as u16,
        HEIGHT as u16,
        COLORS.as_flattened(),
    )
    .unwrap();
    let frame = gif::Frame::from_indexed_pixels(WIDTH as u16, HEIGHT as u16, indices, None);
    encoder.write_frame(&frame).unwrap();
    drop(encoder);
    assert_decoded(&file, 3, &colors());
}

#[test]
fn bmp() {
    let encode = |data: &[u8], color| {
        let mut file = Vec::new();
        BmpEncoder::new(&mut file)
            .encode(data, WIDTH as u32, HEIGHT as u32, color)
            .unwrap();
        file
    };
    assert_decoded(&encode(&colors(), ExtendedColorType::Rgb8), 3, &colors());
    // Saved with a palette of gray colors
    let gray_colors: Vec<_> = grays().iter().flat_map(|&gray| [gray; 3]).collect();
    assert_decoded(&encode(&grays(), ExtendedColorType::L8), 3, &gray_colors);
}

#[test]
fn jpeg() {
    let encode = |value: &[u8], color| {
        let mut file = Vec::new();
        jpeg_encoder::Encoder::new(&mut file, 100)
            .encode(
                &value.repeat(WIDTH * HEIGHT),
                WIDTH as u16,
                HEIGHT as u16,
                color,
            )
            .unwrap();
        file
    };
    let gray = Image::decode(&encode(&[90], jpeg_encoder::ColorType::Luma)).unwrap();
    assert_eq!((gray.width, gray.height, gray.channels), (WIDTH, HEIGHT, 1));
    assert!(gray.pixels.iter().all(|gray| gray.abs_diff(90) <= 1));

    let red = Image::decode(&encode(&[200, 30, 20], jpeg_encoder::ColorType::Rgb)).unwrap();
    assert_eq!((red.width, red.height, red.channels), (WIDTH, HEIGHT, 3));
    for pixel in red.pixels.as_chunks::<3>().0 {
        assert!(pixel[0].abs_diff(200) <= 3 && pixel[1].abs_diff(30) <= 3);
    }
}

#[test]
fn images_can_be_turned() {
    // Two rows of three pixels
    let image = |channels: usize| Image {
        width: 3,
        height: 2,
        channels,
        pixels: (0..6 * channels as u8).collect(),
    };

    let turned = image(1).turned_right();
    assert_eq!((turned.width, turned.height, turned.channels), (2, 3, 1));
    assert_eq!(turned.pixels, [3, 0, 4, 1, 5, 2]);
    let turned = image(3).turned_right();
    assert_eq!((turned.width, turned.height, turned.channels), (2, 3, 3));
    assert_eq!(turned.pixels[..9], [9, 10, 11, 0, 1, 2, 12, 13, 14]);

    let turned = image(1).turned_around();
    assert_eq!((turned.width, turned.height, turned.channels), (3, 2, 1));
    assert_eq!(turned.pixels, [5, 4, 3, 2, 1, 0]);
    let turned = image(3).turned_around();
    assert_eq!(turned.pixels[..6], [15, 16, 17, 12, 13, 14]);
}

#[test]
fn broken_files_are_not_read() {
    let file = encode_png(png::ColorType::Rgb, png::BitDepth::Eight, &colors());
    assert!(Image::decode(&file[..file.len() / 2]).is_none());
    assert!(Image::decode(b"BM").is_none());
    assert!(Image::decode(b"GIF89a").is_none());
    assert!(Image::decode(&[0xff, 0xd8, 0xff]).is_none());
    assert!(Image::decode(b"%PDF-1.7").is_none());
}

#[test]
fn huge_images_are_not_read() {
    // Only the header is needed to claim any size
    let mut file = Vec::new();
    let encoder = png::Encoder::new(&mut file, 100_000, 100_000);
    drop(encoder.write_header().unwrap());
    assert!(Image::decode(&file).is_none());

    let mut file = Vec::new();
    let mut encoder = gif::Encoder::new(&mut file, u16::MAX, u16::MAX, &[0, 0, 0]).unwrap();
    let frame = gif::Frame::from_indexed_pixels(1, 1, [0], None);
    encoder.write_frame(&frame).unwrap();
    drop(encoder);
    assert!(Image::decode(&file).is_none());
}
