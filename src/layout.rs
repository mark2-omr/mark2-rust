//! The layout of an answer sheet: the questions on each page and the areas where they are answered.

use serde::{Deserialize, Serialize};

/// More pages than any survey has
const MAX_PAGES: usize = 10_000;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Page {
    pub questions: Vec<Question>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Question {
    pub text: String,
    pub kind: QuestionKind,
    pub areas: Vec<Area>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum QuestionKind {
    /// The answer is the value of the single area that is filled in
    Mark,
    /// The answer is the handwritten digit in the first area
    Digit,
    /// The answers are the values of any areas that are filled in
    Multiple,
    /// Not recognized
    Other,
}

/// The position on a page of 595 x 842 (A4), and the answer that it stands for.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub value: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutError {
    /// The file or its contents cannot be read
    Unreadable,
    /// The spreadsheet is a result of the recognition
    IsResult,
    PageNumber,
    NoQuestions,
}

/// A cell of the table that describes a layout.
///
/// The first row has the values of the areas from the fifth column on, in every fourth column. The
/// questions start in the fourth row, with the text, the page number and the type in the second to
/// the fourth column, followed by x, y, the width and the height of the area of each value.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum Cell {
    Number(f64),
    Text(String),
    Boolean(bool),
    #[default]
    Empty,
}

impl Cell {
    fn integer(&self) -> Option<i32> {
        match *self {
            Cell::Number(number) => {
                let rounded = number.round_ties_even();
                (rounded >= i32::MIN.into() && rounded <= i32::MAX.into()).then_some(rounded as i32)
            }
            _ => None,
        }
    }

    fn text(&self) -> Option<String> {
        match self {
            Cell::Number(number) => Some(number.to_string()),
            Cell::Text(text) => Some(text.clone()),
            Cell::Boolean(value) => Some(value.to_string().to_uppercase()),
            Cell::Empty => None,
        }
    }
}

const FIRST_QUESTION_ROW: usize = 3;
const TEXT: usize = 1;
const PAGE_NUMBER: usize = 2;
const TYPE: usize = 3;
const AREA_COLUMNS: usize = 4;

/// Reads the layout from the rows of a spreadsheet. The rows and the areas that are not complete
/// are left out.
pub fn from_spreadsheet(rows: &[Vec<Cell>]) -> Result<Vec<Page>, LayoutError> {
    // The answers in a result can be read as a layout, so it has to be rejected by its header
    if let Some([Cell::Text(number), Cell::Text(file), ..]) = rows.first().map(Vec::as_slice)
        && (number.as_str(), file.as_str()) == crate::xlsx::RESULT_HEADERS
    {
        return Err(LayoutError::IsResult);
    }

    let mut pages = Vec::new();
    let values = rows.first().map_or_else(Vec::new, |row| read_values(row));
    for row in rows.iter().skip(FIRST_QUESTION_ROW) {
        let Some(page_number) = cell(row, PAGE_NUMBER).integer() else {
            continue;
        };
        add_pages(&mut pages, page_number)?;
        let (Some(text), Some(kind)) = (cell(row, TEXT).text(), cell(row, TYPE).integer()) else {
            continue;
        };
        add_question(
            &mut pages,
            page_number,
            text,
            kind,
            read_areas(row, &values),
        )?;
    }
    ensure_questions(pages)
}

/// Reads the layout from the values of a layout in the repository. All the rows have to be
/// complete.
pub fn from_repository(rows: &[Vec<Cell>]) -> Result<Vec<Page>, LayoutError> {
    let mut pages = Vec::new();
    let values = read_values(rows.first().ok_or(LayoutError::Unreadable)?);
    for row in rows.iter().skip(FIRST_QUESTION_ROW) {
        let page_number = cell(row, PAGE_NUMBER)
            .integer()
            .ok_or(LayoutError::Unreadable)?;
        let kind = cell(row, TYPE).integer().ok_or(LayoutError::Unreadable)?;
        let text = cell(row, TEXT).text().unwrap_or_default();
        add_pages(&mut pages, page_number)?;
        add_question(
            &mut pages,
            page_number,
            text,
            kind,
            read_areas(row, &values),
        )?;
    }
    ensure_questions(pages)
}

fn cell(row: &[Cell], column: usize) -> &Cell {
    row.get(column).unwrap_or(&Cell::Empty)
}

fn read_values(row: &[Cell]) -> Vec<i32> {
    row.iter()
        .skip(AREA_COLUMNS)
        .step_by(AREA_COLUMNS)
        .filter_map(Cell::integer)
        .collect()
}

fn read_areas(row: &[Cell], values: &[i32]) -> Vec<Area> {
    let areas = row.as_chunks::<AREA_COLUMNS>().0.iter().skip(1).zip(values);
    areas
        .filter_map(|(cells, &value)| {
            let [x, y, width, height] = cells.each_ref().map(Cell::integer);
            Some(Area {
                x: x?,
                y: y?,
                width: width?,
                height: height?,
                value,
            })
        })
        .collect()
}

fn add_pages(pages: &mut Vec<Page>, page_number: i32) -> Result<(), LayoutError> {
    let count = usize::try_from(page_number).unwrap_or(0);
    if count > MAX_PAGES {
        return Err(LayoutError::Unreadable);
    }
    if pages.len() < count {
        pages.resize_with(count, Page::default);
    }
    Ok(())
}

fn add_question(
    pages: &mut [Page],
    page_number: i32,
    text: String,
    kind: i32,
    areas: Vec<Area>,
) -> Result<(), LayoutError> {
    let page = usize::try_from(page_number)
        .ok()
        .and_then(|number| pages.get_mut(number.checked_sub(1)?));
    let kind = match kind {
        1 => QuestionKind::Mark,
        2 => QuestionKind::Digit,
        3 => QuestionKind::Multiple,
        _ => QuestionKind::Other,
    };
    page.ok_or(LayoutError::PageNumber)?
        .questions
        .push(Question { text, kind, areas });
    Ok(())
}

fn ensure_questions(pages: Vec<Page>) -> Result<Vec<Page>, LayoutError> {
    let has_questions = pages.iter().any(|page| !page.questions.is_empty());
    if has_questions {
        Ok(pages)
    } else {
        Err(LayoutError::NoQuestions)
    }
}
