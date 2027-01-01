//! The spreadsheets with the results. The layout that is read in `scans.rs` was saved by Excel.

use mark2::{
    layout::{self, Cell, LayoutError, Page, Question, QuestionKind},
    xlsx::{AnswerSheet, ScanAnswers, read_first_sheet, write_result},
};

fn page(texts: &[&str]) -> Page {
    let questions = texts.iter().map(|&text| Question {
        text: text.into(),
        kind: QuestionKind::Mark,
        areas: Vec::new(),
    });
    Page {
        questions: questions.collect(),
    }
}

fn scan(name: &str, answers: Option<&[&[i32]]>) -> Option<ScanAnswers> {
    Some(ScanAnswers {
        name: name.into(),
        answers: answers.map(|answers| answers.iter().map(|answer| answer.to_vec()).collect()),
    })
}

fn sheet<const N: usize>(scans: [Option<ScanAnswers>; N], needs_check: bool) -> AnswerSheet {
    AnswerSheet {
        scans: scans.to_vec(),
        needs_check,
    }
}

fn text(text: &str) -> Cell {
    Cell::Text(text.into())
}

#[test]
fn result_has_a_row_for_each_answer_sheet() {
    let pages = [page(&["Q1", "Q2"]), page(&["Q3"])];
    let first = scan("1.jpg", Some(&[&[3], &[1, 4]]));
    let sheets = [
        sheet([first, scan("2.jpg", Some(&[&[5]]))], false),
        sheet([scan("3.jpg", None), scan("4.jpg", Some(&[&[2]]))], false),
        sheet([None, scan("5.jpg", Some(&[&[7]]))], true),
        // The last page is missing
        sheet([scan("6.jpg", Some(&[&[], &[6]])), None], false),
    ];
    let rows = read_first_sheet(&write_result(&pages, &sheets, true)).unwrap();
    let number = |number: i32| Cell::Number(number.into());
    assert_eq!(
        rows,
        [
            vec![text("No"), text("File"), number(1), number(2), number(3)],
            vec![Cell::Empty, Cell::Empty, text("Q1"), text("Q2"), text("Q3")],
            vec![
                number(1),
                text("1.jpg;2.jpg"),
                number(3),
                text("1;4"),
                number(5)
            ],
            vec![
                number(2),
                text("3.jpg;4.jpg"),
                Cell::Empty,
                Cell::Empty,
                number(2)
            ],
            vec![
                number(3),
                text("5.jpg"),
                Cell::Empty,
                Cell::Empty,
                number(7)
            ],
            vec![number(4), text("6.jpg"), Cell::Empty, number(6)],
        ]
    );
    assert_eq!(layout::from_spreadsheet(&rows), Err(LayoutError::IsResult));
}

#[test]
fn texts_are_kept_as_they_are() {
    let texts = [
        "問1 <年齢> & \"性別\"",
        "  spaces  ",
        "two\nlines",
        "control \u{1} character\r",
        "_x0041_ is not an escape",
        "😀",
        "",
    ];
    let rows = read_first_sheet(&write_result(&[page(&texts)], &[], false)).unwrap();
    assert_eq!(rows[1][2..], texts.map(text));
}

#[test]
fn columns_go_on_after_z() {
    let texts: Vec<_> = (0..800).map(|i| i.to_string()).collect();
    let texts: Vec<_> = texts.iter().map(String::as_str).collect();
    let rows = read_first_sheet(&write_result(&[page(&texts)], &[], false)).unwrap();
    assert_eq!(rows[1].len(), 802);
    assert_eq!(rows[1][801], text("799"));
}

#[test]
fn broken_files_are_not_read() {
    let file = write_result(&[page(&["Q1"])], &[], false);
    for length in [0, 10, file.len() / 2, file.len() - 1] {
        assert_eq!(read_first_sheet(&file[..length]), None);
    }
    assert_eq!(read_first_sheet(&[0; 1000]), None);
}
