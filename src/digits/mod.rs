//! Reads the handwritten digit in an answer box.

mod classifier;

/// A digit read with a lower probability needs to be checked by the user
const MIN_PROBABILITY: f32 = 0.9;

/// The model was trained on digits that fit in 20 x 20 pixels
const DIGIT_SIZE: f64 = 20.0;

/// Returns no values for a blank box, the digit, or the two most probable digits when it is
/// uncertain.
///
/// The pixels are the brightness of the box, row by row.
pub fn read(pixels: &[u8], width: usize, color_threshold: f64) -> Vec<i32> {
    let Some(image) = normalize(pixels, width, color_threshold) else {
        return Vec::new();
    };
    let probabilities = classifier::classify(&image);
    let mut digits: Vec<_> = (0..probabilities.len()).collect();
    digits.sort_by(|&a, &b| probabilities[b].total_cmp(&probabilities[a]));
    let count = if probabilities[digits[0]] >= MIN_PROBABILITY {
        1
    } else {
        2
    };
    digits[..count].iter().map(|&digit| digit as i32).collect()
}

/// Converts the box to the input of the model, or returns nothing when nothing is written in it.
fn normalize(pixels: &[u8], width: usize, color_threshold: f64) -> Option<classifier::Input> {
    let height = pixels.len().checked_div(width)?;
    if width < 8 || height < 8 {
        return None;
    }

    // Most of the box is paper, so the median is its brightness even on tinted or dark scans
    let paper = median(pixels);
    let ink_level = f64::from(paper) - color_threshold * 255.0;
    let is_ink = pixels
        .iter()
        .map(|&pixel| f64::from(pixel) < ink_level)
        .collect();
    let ink = Ink {
        width,
        height,
        is_ink,
    };
    let ink = ink.keep_digit(ink.inside_of_frame())?;

    let ink_pixels = pixels
        .iter()
        .zip(&ink.is_ink)
        .filter_map(|(&pixel, &is_ink)| is_ink.then_some(pixel));
    let darkest = ink_pixels.min()?;
    let range = f32::from(paper) - f32::from(darkest);
    let darkness: Vec<_> = pixels
        .iter()
        .zip(&ink.is_ink)
        .map(|(&pixel, &is_ink)| {
            if is_ink {
                (f32::from(paper) - f32::from(pixel)) / range
            } else {
                0.0
            }
        })
        .collect();
    Some(fit_to_model(&darkness, &ink))
}

fn median(pixels: &[u8]) -> u8 {
    let mut histogram = [0; 256];
    for &pixel in pixels {
        histogram[usize::from(pixel)] += 1;
    }
    let mut count = 0;
    let is_middle = |&number: &usize| {
        count += number;
        count > pixels.len() / 2
    };
    histogram.iter().position(is_middle).unwrap_or(0) as u8
}

/// The pixels of a box that something is written or printed on.
struct Ink {
    width: usize,
    height: usize,
    is_ink: Vec<bool>,
}

/// A part of a box. The right and the bottom are exclusive.
#[derive(Clone, Copy)]
struct Bounds {
    left: usize,
    top: usize,
    right: usize,
    bottom: usize,
}

impl Bounds {
    const NONE: Self = Self {
        left: usize::MAX,
        top: usize::MAX,
        right: 0,
        bottom: 0,
    };

    fn width(self) -> usize {
        self.right.saturating_sub(self.left)
    }

    fn height(self) -> usize {
        self.bottom.saturating_sub(self.top)
    }

    fn union(self, other: Self) -> Self {
        Self {
            left: self.left.min(other.left),
            top: self.top.min(other.top),
            right: self.right.max(other.right),
            bottom: self.bottom.max(other.bottom),
        }
    }
}

/// A line along an edge: how far it reaches into the box, and the gaps between its ends and the
/// corners.
#[derive(Clone, Copy)]
struct Line {
    depth: usize,
    start_gap: usize,
    end_gap: usize,
}

impl Ink {
    /// Finds the printed frame of the box near the edges and returns the area inside it.
    fn inside_of_frame(&self) -> Bounds {
        let (width, height) = (self.width, self.height);
        // A slightly rotated line does not stay in a row, so look at as many rows at once
        let band = ((width.min(height) as f64 * 0.04).round_ties_even() as usize).max(2);

        let at = |x: usize, y: usize| self.is_ink[y * width + x];
        let top = find_line(width, height, band, &at);
        let bottom = find_line(width, height, band, &|x, y| at(x, height - 1 - y));
        let left = find_line(height, width, band, &|y, x| at(x, y));
        let right = find_line(height, width, band, &|y, x| at(width - 1 - x, y));

        // When the area is not exactly on the frame, a line ends inside the area, at the corner
        // with the next line. Other lines that end there are strokes, such as the top of a 7.
        let frame_depth = |line: Line, start: Line, end: Line| {
            let is_frame =
                (line.start_gap == 0 || start.depth > 0) && (line.end_gap == 0 || end.depth > 0);
            if is_frame { line.depth } else { 0 }
        };
        Bounds {
            left: frame_depth(left, top, bottom),
            top: frame_depth(top, left, right),
            right: width - frame_depth(right, top, bottom),
            bottom: height - frame_depth(bottom, left, right),
        }
    }

    /// Erases everything but the digit: the frame, its remains, and specks of dust.
    /// Returns nothing when nothing is left.
    fn keep_digit(&self, inside: Bounds) -> Option<Self> {
        let size = inside.width().min(inside.height()) as f64;
        let margin_x = (inside.width() as f64 * 0.12) as usize;
        let margin_y = (inside.height() as f64 * 0.12) as usize;

        let mut rest = self.is_ink.clone();
        let mut digit = Self {
            is_ink: vec![false; rest.len()],
            ..*self
        };
        let mut digit_bounds = Bounds::NONE;
        for y in inside.top..inside.bottom {
            for x in inside.left..inside.right {
                if !rest[y * self.width + x] {
                    continue;
                }

                let (part, bounds) = take_connected(&mut rest, self.width, inside, x, y);
                let is_speck = (bounds.width().max(bounds.height()) as f64) < size * 0.1;
                let is_frame = (bounds.left == inside.left
                    && bounds.right <= inside.left + margin_x)
                    || (bounds.right == inside.right && bounds.left >= inside.right - margin_x)
                    || (bounds.top == inside.top && bounds.bottom <= inside.top + margin_y)
                    || (bounds.bottom == inside.bottom && bounds.top >= inside.bottom - margin_y);
                if !is_speck && !is_frame {
                    part.iter().for_each(|&pixel| digit.is_ink[pixel] = true);
                    digit_bounds = digit_bounds.union(bounds);
                }
            }
        }

        let digit_size = digit_bounds.width().max(digit_bounds.height()) as f64;
        (digit_size >= size * 0.2 && digit_size > 0.0).then_some(digit)
    }

    fn bounds(&self) -> Bounds {
        let pixels = self
            .is_ink
            .iter()
            .enumerate()
            .filter(|&(_, &is_ink)| is_ink);
        pixels.fold(Bounds::NONE, |bounds, (pixel, _)| {
            let (x, y) = (pixel % self.width, pixel / self.width);
            bounds.union(Bounds {
                left: x,
                top: y,
                right: x + 1,
                bottom: y + 1,
            })
        })
    }
}

/// Finds the line closest to an edge. Seen from that edge, x runs along it and y away from it.
fn find_line(
    length: usize,
    depth: usize,
    band: usize,
    has_ink: &dyn Fn(usize, usize) -> bool,
) -> Line {
    let tolerance = length / 20;
    let mut line = Line {
        depth: 0,
        start_gap: length,
        end_gap: length,
    };
    for y in (0..depth).take_while(|&y| (y as f64) < depth as f64 * 0.15) {
        let covered: Vec<_> = (0..length)
            .filter(|&x| (y..y + band).any(|y| has_ink(x, y)))
            .collect();

        // Digits hardly ever reach from one edge to the other
        let start_gap = covered.first().map_or(length, |&first| first);
        let end_gap = covered.last().map_or(length, |&last| length - 1 - last);
        if ((start_gap + end_gap) as f64) < length as f64 * 0.3
            && covered.len() as f64 >= (length - start_gap - end_gap) as f64 * 0.9
        {
            // The first and the last rows of a rotated line have only a part of it
            line = Line {
                depth: y + band,
                start_gap: line
                    .start_gap
                    .min(if start_gap > tolerance { start_gap } else { 0 }),
                end_gap: line
                    .end_gap
                    .min(if end_gap > tolerance { end_gap } else { 0 }),
            };
        } else if line.depth > 0 {
            break;
        }
    }
    line
}

/// Takes the pixels connected to the given one out of the box.
fn take_connected(
    ink: &mut [bool],
    width: usize,
    inside: Bounds,
    x: usize,
    y: usize,
) -> (Vec<usize>, Bounds) {
    let mut bounds = Bounds::NONE;
    let mut part = vec![y * width + x];
    ink[part[0]] = false;

    let mut next = 0;
    while let Some(&pixel) = part.get(next) {
        next += 1;
        let (x, y) = (pixel % width, pixel / width);
        bounds = bounds.union(Bounds {
            left: x,
            top: y,
            right: x + 1,
            bottom: y + 1,
        });
        for y in y.saturating_sub(1).max(inside.top)..(y + 2).min(inside.bottom) {
            for x in x.saturating_sub(1).max(inside.left)..(x + 2).min(inside.right) {
                if ink[y * width + x] {
                    ink[y * width + x] = false;
                    part.push(y * width + x);
                }
            }
        }
    }
    (part, bounds)
}

/// Scales the digit to the size the model was trained on, with its center of mass at the center.
fn fit_to_model(darkness: &[f32], ink: &Ink) -> classifier::Input {
    let bounds = ink.bounds();
    let (left, top) = (bounds.left as f64, bounds.top as f64);
    let (width, height) = (bounds.width() as f64, bounds.height() as f64);
    let scale = DIGIT_SIZE / width.max(height);
    let scaled_width = ((width * scale).round_ties_even() as usize).max(1);
    let scaled_height = ((height * scale).round_ties_even() as usize).max(1);

    // The average over an area with fractional edges
    let average = |left: f64, right: f64, top: f64, bottom: f64| {
        let mut total = 0.0;
        for y in top as usize..ink.height.min(bottom.ceil() as usize) {
            for x in left as usize..ink.width.min(right.ceil() as usize) {
                let covered_x = right.min((x + 1) as f64) - left.max(x as f64);
                let covered_y = bottom.min((y + 1) as f64) - top.max(y as f64);
                total += f64::from(darkness[y * ink.width + x]) * covered_x * covered_y;
            }
        }
        (total / ((right - left) * (bottom - top))) as f32
    };

    let mut scaled = Vec::with_capacity(scaled_width * scaled_height);
    let (mut sum, mut sum_x, mut sum_y) = (0.0, 0.0, 0.0);
    for y in 0..scaled_height {
        for x in 0..scaled_width {
            let value = average(
                left + width * x as f64 / scaled_width as f64,
                left + width * (x + 1) as f64 / scaled_width as f64,
                top + height * y as f64 / scaled_height as f64,
                top + height * (y + 1) as f64 / scaled_height as f64,
            );
            scaled.push(value);
            sum += f64::from(value);
            sum_x += f64::from(value * x as f32);
            sum_y += f64::from(value * y as f32);
        }
    }

    const SIZE: usize = classifier::SIZE;
    let center = (SIZE / 2) as f64;
    let offset_x = (center - sum_x / sum).round_ties_even() as isize;
    let offset_y = (center - sum_y / sum).round_ties_even() as isize;
    let max = scaled.iter().copied().fold(0.0, f32::max);

    let mut image = [0.0; SIZE * SIZE];
    for (i, value) in scaled.iter().enumerate() {
        let x = (i % scaled_width).checked_add_signed(offset_x);
        let y = (i / scaled_width).checked_add_signed(offset_y);
        if let (Some(x @ 0..SIZE), Some(y @ 0..SIZE)) = (x, y) {
            image[y * SIZE + x] = value / max;
        }
    }
    image
}
