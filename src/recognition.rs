//! Finds the page on a scan by the squares in its corners, and reads the marks and digits on it.

use crate::{
    digits,
    image::Image,
    layout::{Area, Page, QuestionKind},
};

// The size of the page on the layout, and the size and the centers of the squares in its corners
const PAGE_WIDTH: f64 = 595.0;
const PAGE_HEIGHT: f64 = 842.0;
const SQUARE_WIDTH: f64 = PAGE_WIDTH * 0.03;
const SQUARE_HEIGHT: f64 = PAGE_HEIGHT * 0.02;
const LEFT: f64 = PAGE_WIDTH * 0.14 + SQUARE_WIDTH / 2.0;
const TOP: f64 = PAGE_HEIGHT * 0.03 + SQUARE_HEIGHT / 2.0;
const RIGHT: f64 = PAGE_WIDTH * 0.83 + SQUARE_WIDTH / 2.0;
const BOTTOM: f64 = PAGE_HEIGHT * 0.95 + SQUARE_HEIGHT / 2.0;
/// The centers of the squares that can be between the ones at the top, and their values. The sum of
/// the values is the number of the page. Every page has at least one of these squares and there are
/// none at the bottom, so they also show which way up the page is. Their positions are symmetric, so
/// that they are the same after a half turn.
const PAGE_SQUARES: [(f64, u32); 3] = [
    (PAGE_WIDTH * 0.37 + SQUARE_WIDTH / 2.0, 1),
    (PAGE_WIDTH * 0.6 + SQUARE_WIDTH / 2.0, 2),
    (PAGE_WIDTH * 0.485 + SQUARE_WIDTH / 2.0, 4),
];

// The limits are generous, so that only scans whose marks would be read at wrong positions are
// treated as errors. A square as printed has a score of about 0.8 or more, and a scan has a
// distortion of about 1.
const MIN_SQUARE_SCORE: f64 = 0.1;
const DISTORTION_TOLERANCE: f64 = 0.3;
// This one is strict, since a page that is turned or numbered by mistake is read at wrong positions
const MIN_PAGE_SQUARE_SCORE: f64 = 0.5;

/// Pixels darker than this can belong to a square
const SQUARE_DARKNESS: u8 = 128;

const RED: [u8; 3] = [255, 0, 0];
const GREEN: [u8; 3] = [0, 255, 0];
const BLUE: [u8; 3] = [0, 0, 255];
const ORANGE: [u8; 3] = [255, 165, 0];

/// How dark and how much of an area has to be filled in to be a mark, both from 0 to 1.
#[derive(Debug, Clone, Copy)]
pub struct Thresholds {
    pub color: f64,
    pub area: f64,
}

/// The answers of each question: none when it is blank, and several when they need to be checked.
pub type Answers = Vec<Vec<i32>>;

#[derive(Debug, Clone)]
pub struct Recognition {
    pub answers: Answers,
    /// The areas that were recognized, to be drawn over the scan
    pub overlays: Vec<Overlay>,
}

/// A colored rectangle.
#[derive(Debug, Clone, PartialEq)]
pub struct Overlay {
    pub rect: Rect,
    pub color: [u8; 3],
    pub alpha: f32,
}

/// An area of a scan in pixels. It is empty when the right or the bottom is not after the left or
/// the top.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecognitionError {
    /// A corner of the page has no square
    NoSquare,
    /// The squares that were found are not in the corners of the page
    MisplacedSquares,
    /// An area of the layout is outside of the scan
    AreaOutside,
    /// The layout has no area for a digit
    NoArea,
}

/// Turns a scan so that the page on it is upright, when it was scanned on its side or upside down.
/// A scan is returned as it is when this is not known, such as for sheets that were printed without
/// the squares for it.
pub fn turn_upright(image: Image) -> Image {
    // A page on its side is wider than it is high. After a quarter turn it is upright or upside down.
    let turned = (image.width > image.height).then(|| image.turned_right());
    match is_upside_down(turned.as_ref().unwrap_or(&image)) {
        Some(false) => turned.unwrap_or(image),
        Some(true) => turned.unwrap_or(image).turned_around(),
        None => image,
    }
}

/// Returns nothing when the page has no square that shows which way up it is.
fn is_upside_down(image: &Image) -> Option<bool> {
    let squares = find_squares(image).ok()?;
    let has_page_square = |y| {
        PAGE_SQUARES.iter().any(|&(x, _)| {
            score_at(image, interpolate(x, y, &squares))
                .is_some_and(|score| score >= MIN_PAGE_SQUARE_SCORE)
        })
    };
    if has_page_square(TOP) {
        Some(false)
    } else if has_page_square(BOTTOM) {
        Some(true)
    } else {
        None
    }
}

/// Reads the number of an upright page, from 1 to 7. Returns nothing when it is not certain, such as
/// when one of the squares is damaged, or when the sheet was printed without them.
///
/// Sheets that were printed before there were page numbers have the first one on all pages.
pub fn read_page_number(image: &Image) -> Option<u32> {
    let squares = find_squares(image).ok()?;
    let mut number = 0;
    for (x, value) in PAGE_SQUARES {
        match score_at(image, interpolate(x, TOP, &squares)) {
            Some(score) if score >= MIN_PAGE_SQUARE_SCORE => number += value,
            Some(_) => return None,
            None => {}
        }
    }
    (number > 0).then_some(number)
}

/// Returns the score of the square with its center close to a position, if there is anything that
/// looks like one.
fn score_at(image: &Image, (x, y): (i32, i32)) -> Option<f64> {
    // Up to the size of a square away from the position, as far as this is on the scan
    let range = |center: i32, size: usize, ratio: f64| {
        let distance = (size as f64 * ratio) as i32;
        let limit = |position: i32| (position.max(0) as usize).min(size);
        (limit(center - distance), limit(center + distance))
    };
    let (left, right) = range(x, image.width, SQUARE_WIDTH / PAGE_WIDTH);
    let (top, bottom) = range(y, image.height, SQUARE_HEIGHT / PAGE_HEIGHT);
    find_square(image, left, top, right - left, bottom - top).map(|square| square.score)
}

pub fn recognize(
    image: &Image,
    page: &Page,
    thresholds: Thresholds,
) -> Result<Recognition, RecognitionError> {
    let squares = find_squares(image)?;
    let mut overlays = squares
        .map(|square| Overlay {
            rect: square.rect,
            color: RED,
            alpha: 0.8,
        })
        .to_vec();
    let mut add_overlay = |rect, color| {
        overlays.push(Overlay {
            rect,
            color,
            alpha: 0.4,
        })
    };

    let mut answers = Answers::new();
    for question in &page.questions {
        let mut values = Vec::new();
        match question.kind {
            QuestionKind::Mark | QuestionKind::Multiple => {
                for area in &question.areas {
                    let rect = locate(area, &squares);
                    let is_marked = filled_ratio(image, rect, thresholds.color)? > thresholds.area;
                    if is_marked {
                        values.push(area.value);
                    }
                    add_overlay(rect, if is_marked { GREEN } else { RED });
                }
            }
            QuestionKind::Digit => {
                let rect = locate(
                    question.areas.first().ok_or(RecognitionError::NoArea)?,
                    &squares,
                );
                let (pixels, width) = red_pixels(image, rect)?;
                values = digits::read(&pixels, width, thresholds.color);
                add_overlay(rect, [RED, BLUE, ORANGE][values.len().min(2)]);
            }
            QuestionKind::Other => {}
        }
        answers.push(values);
    }
    Ok(Recognition { answers, overlays })
}

/// A square in a corner of the page.
#[derive(Debug, Clone, Copy)]
pub struct Square {
    pub rect: Rect,
    pub center: (i32, i32),
    /// How much it looks like a square of the layout, from 0 to 1
    pub score: f64,
}

/// Finds the squares in the corners of the page, clockwise from the top left one.
pub fn find_squares(image: &Image) -> Result<[Square; 4], RecognitionError> {
    let part = |size: usize, ratio: f64| (size as f64 * ratio) as usize;
    let (margin_x, margin_y) = (part(image.width, 0.01), part(image.height, 0.01));
    let (width, height) = (part(image.width, 0.3), part(image.height, 0.08));
    let (left, right) = (margin_x, image.width - margin_x - width);
    let (top, bottom) = (margin_y, image.height - margin_y - height);

    let find = |x, y| find_square(image, x, y, width, height).ok_or(RecognitionError::NoSquare);
    let squares = [
        find(left, top)?,
        find(right, top)?,
        find(right, bottom)?,
        find(left, bottom)?,
    ];

    // A photo of the page is distorted as well, so more is allowed the more the areas look like
    // squares
    let min_score = squares
        .iter()
        .map(|square| square.score)
        .fold(f64::INFINITY, f64::min);
    if distortion(&squares) > 1.0 + DISTORTION_TOLERANCE * min_score {
        return Err(RecognitionError::MisplacedSquares);
    }
    Ok(squares)
}

/// Finds the area of connected dark pixels in a region that looks most like a square.
fn find_square(
    image: &Image,
    left: usize,
    top: usize,
    width: usize,
    height: usize,
) -> Option<Square> {
    // Column by column, with a frame of light pixels so that the neighbors of every pixel can be
    // looked at
    let stride = height + 2;
    let mut is_dark = vec![false; (width + 2) * stride];
    for y in 0..height {
        for (x, red) in image.red(top + y, left, left + width).enumerate() {
            is_dark[(x + 1) * stride + y + 1] = red < SQUARE_DARKNESS;
        }
    }

    let mut best: Option<Square> = None;
    let mut stack = Vec::new();
    for start in 0..is_dark.len() {
        if !is_dark[start] {
            continue;
        }

        // Follow the dark pixels connected to this one in 8 directions.
        // They are cleared when found, so that each pixel belongs to one area and is visited once.
        let (mut count, mut sum_x, mut sum_y) = (0, 0, 0);
        let (mut min_x, mut max_x, mut min_y, mut max_y) = (usize::MAX, 0, usize::MAX, 0);
        is_dark[start] = false;
        stack.push(start);
        while let Some(pixel) = stack.pop() {
            let (x, y) = (pixel / stride - 1, pixel % stride - 1);
            count += 1;
            sum_x += x;
            sum_y += y;
            (min_x, max_x) = (min_x.min(x), max_x.max(x));
            (min_y, max_y) = (min_y.min(y), max_y.max(y));

            for column in [pixel - stride, pixel, pixel + stride] {
                for neighbor in [column - 1, column, column + 1] {
                    if is_dark[neighbor] {
                        is_dark[neighbor] = false;
                        stack.push(neighbor);
                    }
                }
            }
        }

        let score = square_score(image, max_x - min_x + 1, max_y - min_y + 1, count);
        if score > best.map_or(MIN_SQUARE_SCORE, |square| square.score) {
            best = Some(Square {
                rect: Rect {
                    left: (left + min_x) as i32,
                    top: (top + min_y) as i32,
                    right: (left + max_x) as i32,
                    bottom: (top + max_y) as i32,
                },
                center: ((left + sum_x / count) as i32, (top + sum_y / count) as i32),
                score,
            });
        }
    }
    best
}

/// How much an area of connected dark pixels looks like a square of the layout, from 0 to 1: it has
/// the expected width and height, and is filled. Black edges of the scan and dust have scores close
/// to 0.
fn square_score(image: &Image, width: usize, height: usize, count: usize) -> f64 {
    let (width, height) = (width as f64, height as f64);
    let width_ratio = width / (image.width as f64 * SQUARE_WIDTH / PAGE_WIDTH);
    let height_ratio = height / (image.height as f64 * SQUARE_HEIGHT / PAGE_HEIGHT);
    width_ratio.min(1.0 / width_ratio) * height_ratio.min(1.0 / height_ratio) * count as f64
        / (width * height)
}

/// How much the shape formed by the centers of the squares differs from the one on the layout: the
/// ratio between the largest and the smallest scale of the distances between them. It is 1 for the
/// same shape, whatever its size and tilt.
fn distortion(squares: &[Square; 4]) -> f64 {
    const LAYOUT: [(f64, f64); 4] = [(LEFT, TOP), (RIGHT, TOP), (RIGHT, BOTTOM), (LEFT, BOTTOM)];

    let (mut min, mut max) = (f64::INFINITY, 0.0_f64);
    for i in 0..squares.len() {
        for j in i + 1..squares.len() {
            let ((x1, y1), (x2, y2)) = (squares[i].center, squares[j].center);
            let scale = f64::from(x1 - x2).hypot(f64::from(y1 - y2))
                / (LAYOUT[i].0 - LAYOUT[j].0).hypot(LAYOUT[i].1 - LAYOUT[j].1);
            (min, max) = (min.min(scale), max.max(scale));
        }
    }
    max / min
}

/// Converts an area on the layout to the area on the scan.
fn locate(area: &Area, squares: &[Square; 4]) -> Rect {
    let (x, y) = (f64::from(area.x), f64::from(area.y));
    let (left, top) = interpolate(x, y, squares);
    let (right, bottom) = interpolate(
        x + f64::from(area.width),
        y + f64::from(area.height),
        squares,
    );
    Rect {
        left,
        top,
        right,
        bottom,
    }
}

/// Converts a position on the layout to a position on the scan, from the centers of the four
/// squares. The centers form a rectangle on the layout, so the position between them (u, v) is
/// calculated for each axis.
fn interpolate(x: f64, y: f64, squares: &[Square; 4]) -> (i32, i32) {
    let u = (x - LEFT) / (RIGHT - LEFT);
    let v = (y - TOP) / (BOTTOM - TOP);
    let between = |[p0, p1, p2, p3]: [i32; 4]| {
        let (across, down, both) = (
            f64::from(p1 - p0),
            f64::from(p3 - p0),
            f64::from(p0 - p1 + p2 - p3),
        );
        (f64::from(p0) + across * u + down * v + both * u * v) as i32
    };
    (
        between(squares.map(|square| square.center.0)),
        between(squares.map(|square| square.center.1)),
    )
}

/// Returns how much of an area is dark, or NaN when it is empty.
fn filled_ratio(image: &Image, rect: Rect, color_threshold: f64) -> Result<f64, RecognitionError> {
    let lightest = ((1.0 - color_threshold) * 255.0) as i32;
    let count: usize = red_rows(image, rect)?
        .map(|row| row.filter(|&red| i32::from(red) < lightest).count())
        .sum();
    let size = (f64::from(rect.right) - f64::from(rect.left))
        * (f64::from(rect.bottom) - f64::from(rect.top));
    Ok(count as f64 / size)
}

/// Returns the red channel of an area row by row, and its width.
fn red_pixels(image: &Image, rect: Rect) -> Result<(Vec<u8>, usize), RecognitionError> {
    let width = usize::try_from(i64::from(rect.right) - i64::from(rect.left)).unwrap_or(0);
    Ok((red_rows(image, rect)?.flatten().collect(), width))
}

fn red_rows(
    image: &Image,
    rect: Rect,
) -> Result<impl Iterator<Item = impl Iterator<Item = u8>>, RecognitionError> {
    let Rect {
        left,
        top,
        right,
        bottom,
    } = rect;
    let is_empty = left >= right || top >= bottom;
    let is_inside =
        left >= 0 && top >= 0 && right as usize <= image.width && bottom as usize <= image.height;
    if !is_empty && !is_inside {
        return Err(RecognitionError::AreaOutside);
    }
    let rows = if is_empty {
        0..0
    } else {
        top as usize..bottom as usize
    };
    Ok(rows.map(move |y| image.red(y, left as usize, right as usize)))
}
