//! The recognition of pages that are drawn by the tests.

use mark2::{
    image::Image,
    layout::{Area, Page, Question, QuestionKind},
    recognition::{RecognitionError, Thresholds, read_page_number, recognize, turn_upright},
};

const THRESHOLDS: Thresholds = Thresholds {
    color: 0.1,
    area: 0.4,
};

/// The corners of the squares as printed, in the coordinates of the layout
const SQUARES: [(f64, f64); 4] = [
    (595.0 * 0.14, 842.0 * 0.03),
    (595.0 * 0.83, 842.0 * 0.03),
    (595.0 * 0.83, 842.0 * 0.95),
    (595.0 * 0.14, 842.0 * 0.95),
];
const SQUARE_SIZE: (f64, f64) = (595.0 * 0.03, 842.0 * 0.02);
/// The corners of the squares for the number of the page, and their values
const PAGE_SQUARES: [((f64, f64), u32); 3] = [
    ((595.0 * 0.37, 842.0 * 0.03), 1),
    ((595.0 * 0.6, 842.0 * 0.03), 2),
    ((595.0 * 0.485, 842.0 * 0.03), 4),
];

/// A sheet of paper, with two pixels for each unit of the layout.
struct Sheet(Image);

impl Sheet {
    fn blank() -> Self {
        let mut image = Image::black(595 * 2, 842 * 2);
        image.pixels.fill(250);
        Self(image)
    }

    fn new() -> Self {
        let mut sheet = Self::blank();
        for corner in SQUARES {
            sheet.fill(corner, SQUARE_SIZE, 20);
        }
        sheet
    }

    fn with_page_number(number: u32) -> Self {
        let mut sheet = Self::new();
        for (corner, value) in PAGE_SQUARES {
            if number & value != 0 {
                sheet.fill(corner, SQUARE_SIZE, 20);
            }
        }
        sheet
    }

    fn fill(&mut self, (x, y): (f64, f64), (width, height): (f64, f64), value: u8) {
        let pixels =
            |start: f64, size: f64| (start * 2.0) as usize..((start + size) * 2.0) as usize;
        for y in pixels(y, height) {
            let row = &mut self.0.pixels[y * self.0.width..][..self.0.width];
            row[pixels(x, width)].fill(value);
        }
    }

    fn recognize(&self, questions: Vec<Question>) -> Result<Vec<Vec<i32>>, RecognitionError> {
        recognize(&self.0, &Page { questions }, THRESHOLDS).map(|recognition| recognition.answers)
    }
}

/// A question with areas of 20 x 10 next to each other.
fn question(kind: QuestionKind, y: i32, count: i32) -> Question {
    let areas = (0..count)
        .map(|i| Area {
            x: 100 + i * 50,
            y,
            width: 20,
            height: 10,
            value: i + 1,
        })
        .collect();
    Question {
        text: String::new(),
        kind,
        areas,
    }
}

#[test]
fn answers_are_the_values_of_the_marks() {
    let mut sheet = Sheet::new();
    sheet.fill((150.0, 200.0), (20.0, 10.0), 100);
    sheet.fill((100.0, 300.0), (20.0, 10.0), 100);
    sheet.fill((200.0, 300.0), (20.0, 10.0), 100);
    let questions = [
        question(QuestionKind::Mark, 200, 3),
        question(QuestionKind::Multiple, 300, 3),
        question(QuestionKind::Mark, 400, 3),
    ];
    assert_eq!(
        sheet.recognize(questions.to_vec()),
        Ok(vec![vec![2], vec![1, 3], vec![]])
    );
}

#[test]
fn thresholds_decide_what_is_a_mark() {
    let mut sheet = Sheet::new();
    // Filled by 30 % and 50 %, and with a color that is too light
    sheet.fill((100.0, 200.0), (6.0, 10.0), 100);
    sheet.fill((150.0, 200.0), (10.0, 10.0), 100);
    sheet.fill((200.0, 200.0), (20.0, 10.0), 235);
    let questions = vec![question(QuestionKind::Mark, 200, 3)];
    assert_eq!(sheet.recognize(questions), Ok(vec![vec![2]]));
}

#[test]
fn other_questions_have_no_answers() {
    let mut sheet = Sheet::new();
    sheet.fill((100.0, 200.0), (20.0, 10.0), 0);
    let questions = vec![question(QuestionKind::Other, 200, 1)];
    assert_eq!(sheet.recognize(questions), Ok(vec![vec![]]));
}

#[test]
fn positions_follow_the_squares() {
    // The page is smaller on the scan, and not in its corner
    let scale = |(x, y): (f64, f64)| (x * 0.95, y * 0.98);
    let on_scan = |x: f64, y: f64| {
        let (x, y) = scale((x, y));
        (x + 12.0, y - 2.0)
    };
    let mut sheet = Sheet::blank();
    for (x, y) in SQUARES {
        sheet.fill(on_scan(x, y), scale(SQUARE_SIZE), 20);
    }
    sheet.fill(on_scan(200.0, 700.0), scale((20.0, 10.0)), 100);
    let questions = vec![question(QuestionKind::Mark, 700, 3)];
    assert_eq!(sheet.recognize(questions), Ok(vec![vec![3]]));
}

#[test]
fn page_is_only_turned_when_its_direction_is_known() {
    let is_kept = |sheet: Sheet| {
        let pixels = sheet.0.pixels.clone();
        turn_upright(sheet.0).pixels == pixels
    };
    let upside_down = |sheet: Sheet| Sheet(sheet.0.turned_around());

    // Sheets that were printed without the square for it are read as before
    let mut marked = Sheet::new();
    marked.fill((100.0, 200.0), (20.0, 10.0), 100);
    assert!(is_kept(upside_down(marked)));

    // Something else at the bottom is not that square
    let mut sheet = Sheet::new();
    sheet.fill((595.0 * 0.6, 842.0 * 0.955), (20.0, 6.0), 20);
    assert!(is_kept(sheet));

    for number in 1..=7 {
        assert!(is_kept(Sheet::with_page_number(number)));
        assert!(!is_kept(upside_down(Sheet::with_page_number(number))));
    }
}

#[test]
fn pages_have_a_number_from_1_to_7() {
    for number in 1..=7 {
        let sheet = || Sheet::with_page_number(number).0;
        for image in [
            sheet(),
            sheet().turned_around(),
            sheet().turned_right(),
            sheet().turned_right().turned_around(),
        ] {
            assert_eq!(read_page_number(&turn_upright(image)), Some(number));
        }
    }
}

#[test]
fn page_number_has_to_be_certain() {
    assert_eq!(read_page_number(&Sheet::blank().0), None);
    assert_eq!(read_page_number(&Sheet::new().0), None);

    // Half of the second square is missing, so this could be the first or the third page
    let mut sheet = Sheet::with_page_number(1);
    let (right, _) = PAGE_SQUARES[1];
    sheet.fill(right, (SQUARE_SIZE.0 * 0.4, SQUARE_SIZE.1), 20);
    assert_eq!(read_page_number(&sheet.0), None);

    // Dust and thin lines are not squares
    let mut sheet = Sheet::with_page_number(1);
    sheet.fill(right, (2.0, 2.0), 20);
    sheet.fill((595.0 * 0.48, 842.0 * 0.04), (40.0, 0.5), 20);
    assert_eq!(read_page_number(&sheet.0), Some(1));
}

#[test]
fn page_needs_its_squares() {
    let mut sheet = Sheet::blank();
    assert_eq!(sheet.recognize(vec![]), Err(RecognitionError::NoSquare));

    // The ones at the bottom are something else, since they are too close together
    for corner in [SQUARES[0], SQUARES[1], (160.0, 780.0), (420.0, 780.0)] {
        sheet.fill(corner, SQUARE_SIZE, 20);
    }
    assert_eq!(
        sheet.recognize(vec![]),
        Err(RecognitionError::MisplacedSquares)
    );
}

#[test]
fn layout_has_to_fit_on_the_page() {
    let sheet = Sheet::new();
    let far_right = question(QuestionKind::Mark, 200, 12);
    assert_eq!(
        sheet.recognize(vec![far_right]),
        Err(RecognitionError::AreaOutside)
    );
    let no_area = question(QuestionKind::Digit, 200, 0);
    assert_eq!(
        sheet.recognize(vec![no_area]),
        Err(RecognitionError::NoArea)
    );
}
