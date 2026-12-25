//! The recognition of digits that are drawn by the tests.

use mark2::digits;

const SIZE: usize = 60;
const PAPER: u8 = 240;

type Point = (f64, f64);

/// Draws lines through the points, whose coordinates go from 0 to 1.
fn draw(points: &[Point]) -> Vec<u8> {
    let mut pixels = vec![PAPER; SIZE * SIZE];
    for (i, pixel) in pixels.iter_mut().enumerate() {
        let position = |i: usize| (i as f64 + 0.5) / SIZE as f64;
        let point = (position(i % SIZE), position(i / SIZE));
        if points
            .windows(2)
            .any(|line| distance(point, line[0], line[1]) < 0.035)
        {
            *pixel = 50;
        }
    }
    pixels
}

fn distance((x, y): Point, (x1, y1): Point, (x2, y2): Point) -> f64 {
    let (width, height) = (x2 - x1, y2 - y1);
    let position = ((x - x1) * width + (y - y1) * height) / (width * width + height * height);
    let position = position.clamp(0.0, 1.0);
    (x1 + position * width - x).hypot(y1 + position * height - y)
}

fn add_frame(pixels: &mut [u8]) {
    for (i, pixel) in pixels.iter_mut().enumerate() {
        let (x, y) = (i % SIZE, i / SIZE);
        if [x, y].iter().any(|&i| !(2..SIZE - 2).contains(&i)) {
            *pixel = 0;
        }
    }
}

const ONE: [Point; 2] = [(0.52, 0.2), (0.48, 0.8)];
const TWO: [Point; 7] = [
    (0.32, 0.33),
    (0.4, 0.22),
    (0.58, 0.22),
    (0.66, 0.35),
    (0.58, 0.5),
    (0.32, 0.78),
    (0.7, 0.78),
];
const SEVEN: [Point; 3] = [(0.3, 0.22), (0.7, 0.22), (0.45, 0.8)];

#[test]
fn digits_are_read() {
    assert_eq!(digits::read(&draw(&ONE), SIZE, 0.1), [1]);
    assert_eq!(digits::read(&draw(&TWO), SIZE, 0.1), [2]);
    assert_eq!(digits::read(&draw(&SEVEN), SIZE, 0.1), [7]);
}

#[test]
fn frame_of_the_box_is_ignored() {
    for (points, digit) in [(&ONE[..], 1), (&TWO, 2), (&SEVEN, 7)] {
        let mut pixels = draw(points);
        add_frame(&mut pixels);
        assert_eq!(digits::read(&pixels, SIZE, 0.1), [digit]);
    }
}

#[test]
fn blank_box_has_no_digit() {
    let mut pixels = vec![PAPER; SIZE * SIZE];
    assert!(digits::read(&pixels, SIZE, 0.1).is_empty());
    add_frame(&mut pixels);
    assert!(digits::read(&pixels, SIZE, 0.1).is_empty());
    // A speck of dust
    pixels[SIZE * SIZE / 2 + SIZE / 2] = 0;
    assert!(digits::read(&pixels, SIZE, 0.1).is_empty());
    // An empty area
    assert!(digits::read(&[], 0, 0.1).is_empty());
}

#[test]
fn uncertain_digit_has_two_answers() {
    // Between a 4 and a 9
    let points = [
        (0.62, 0.8),
        (0.65, 0.2),
        (0.53, 0.2),
        (0.33, 0.5),
        (0.65, 0.5),
    ];
    assert_eq!(digits::read(&draw(&points), SIZE, 0.1), [9, 4]);
}
