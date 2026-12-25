//! The reading of layouts from the rows of a table.

use mark2::layout::{
    Area, Cell, LayoutError, Page, Question, QuestionKind, from_repository, from_spreadsheet,
};
use serde_json::{Value, json};

fn rows(rows: Value) -> Vec<Vec<Cell>> {
    serde_json::from_value(rows).unwrap()
}

fn question(text: &str, kind: QuestionKind, areas: &[[i32; 5]]) -> Question {
    let areas = areas.iter().map(|&[value, x, y, width, height]| Area {
        x,
        y,
        width,
        height,
        value,
    });
    Question {
        text: text.into(),
        kind,
        areas: areas.collect(),
    }
}

#[test]
fn questions_are_added_to_their_pages() {
    let rows = rows(json!([
        ["", "", "", "", 1, "", "", "", 2, "", "", ""],
        [],
        [
            "No", "Text", "Page", "Type", "X", "Y", "W", "H", "X", "Y", "W", "H"
        ],
        [1, "Age", 1, 1, 10, 20, 8, 12, 30, 20, 8, 12],
        [2, "Number", 3, 2, 50, 60, 20, 20],
        [3, "Name", 1, 0],
        [4, "Hobbies", 1, 3, 10, 40, 8, 12, 30, 40, 8, 12],
    ]));
    let pages = vec![
        Page {
            questions: vec![
                question(
                    "Age",
                    QuestionKind::Mark,
                    &[[1, 10, 20, 8, 12], [2, 30, 20, 8, 12]],
                ),
                question("Name", QuestionKind::Other, &[]),
                question(
                    "Hobbies",
                    QuestionKind::Multiple,
                    &[[1, 10, 40, 8, 12], [2, 30, 40, 8, 12]],
                ),
            ],
        },
        Page::default(),
        Page {
            questions: vec![question(
                "Number",
                QuestionKind::Digit,
                &[[1, 50, 60, 20, 20]],
            )],
        },
    ];
    assert_eq!(from_spreadsheet(&rows), Ok(pages.clone()));
    assert_eq!(from_repository(&rows), Ok(pages));
}

#[test]
fn numbers_are_rounded_and_numbers_as_texts_are_shown() {
    let rows = rows(json!([
        ["", "", "", "", 1.0],
        [],
        [],
        [1, 2.5, 1, 1, 10.5, 11.5, 7.6, 12.2],
    ]));
    let areas = [[1, 10, 12, 8, 12]];
    let pages = from_spreadsheet(&rows).unwrap();
    assert_eq!(
        pages[0].questions,
        [question("2.5", QuestionKind::Mark, &areas)]
    );
}

#[test]
fn incomplete_areas_and_rows_are_left_out() {
    let rows = rows(json!([
        ["", "", "", "", 1, "", "", "", 2, "", "", "", 3],
        [],
        [],
        [1, "Q1", 1, 1, 10, 20, 8, 12, 30, "", 8, 12, 50, 20, 8, 12],
        [2, "no page", "", 1, 10, 20, 8, 12],
        [3, "", 1, 1, 10, 20, 8, 12],
        [],
    ]));
    let mut expected = question(
        "Q1",
        QuestionKind::Mark,
        &[[1, 10, 20, 8, 12], [3, 50, 20, 8, 12]],
    );
    let pages = from_spreadsheet(&rows).unwrap();
    assert_eq!(pages[0].questions[0], expected);

    // An empty text is only allowed in the repository
    let complete = [&rows[..4], &rows[5..6]].concat();
    let pages = from_repository(&complete).unwrap();
    expected = question("", QuestionKind::Mark, &[[1, 10, 20, 8, 12]]);
    assert_eq!(pages[0].questions[1], expected);
    assert_eq!(from_repository(&rows), Err(LayoutError::Unreadable));
}

#[test]
fn errors_tell_what_is_wrong() {
    let read = |table| from_spreadsheet(&rows(table)).unwrap_err();
    assert_eq!(read(json!([])), LayoutError::NoQuestions);
    assert_eq!(read(json!([["", "", "", "", 1]])), LayoutError::NoQuestions);
    assert_eq!(
        read(json!([[], [], [], [1, "Q1", 0, 1]])),
        LayoutError::PageNumber
    );
    assert_eq!(
        read(json!([
            ["No", "File", 1],
            ["", "", "Q1"],
            [1, "scan.jpg", 3]
        ])),
        LayoutError::IsResult
    );
    // It would take up the whole memory
    assert_eq!(
        read(json!([[], [], [], [1, "Q1", 1_000_000_000, 1]])),
        LayoutError::Unreadable
    );
    assert_eq!(from_repository(&[]), Err(LayoutError::Unreadable));
}
