//! Writes the spreadsheet with the results.

use std::fmt::Write;

use serde::Deserialize;

use super::{RESULT_HEADERS, archive::ArchiveWriter, parse_escape};
use crate::layout::{Page, QuestionKind};

/// The scans of one answer sheet.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnswerSheet {
    /// The scan of each page, or nothing for a page that is missing
    pub scans: Vec<Option<ScanAnswers>>,
    /// Whether the scans may not belong together, since their page numbers are not as expected
    pub needs_check: bool,
}

/// The answers of one scan.
#[derive(Debug, Clone, Deserialize)]
pub struct ScanAnswers {
    /// The name of the file
    pub name: String,
    /// The answers of each question, or nothing when the scan could not be recognized
    pub answers: Option<Vec<Vec<i32>>>,
}

/// The formats of the cells: indices into `cellXfs` of the styles
const NORMAL: usize = 0;
/// Coral, for several answers, scans that could not be recognized, and the files and the missing pages
/// of answer sheets that have to be checked
const TO_CHECK: usize = 1;
/// Gold, for no answer
const BLANK: usize = 2;

/// Creates a spreadsheet with a row for each answer sheet and a column for each question.
pub fn write_result(pages: &[Page], answer_sheets: &[AnswerSheet], is_japanese: bool) -> Vec<u8> {
    let mut sheet = SheetWriter::default();

    sheet.start_row();
    sheet.text(RESULT_HEADERS.0, NORMAL);
    sheet.text(RESULT_HEADERS.1, NORMAL);
    let questions = || pages.iter().flat_map(|page| &page.questions);
    for number in 1..=questions().count() {
        sheet.number(number as i32);
    }
    sheet.end_row();

    sheet.start_row();
    sheet.skip();
    sheet.skip();
    for question in questions() {
        sheet.text(&question.text, NORMAL);
    }
    sheet.end_row();

    for (index, AnswerSheet { scans, needs_check }) in answer_sheets.iter().enumerate() {
        sheet.start_row();
        sheet.number(index as i32 + 1);
        let names = scans.iter().flatten().map(|scan| scan.name.as_str());
        let names: Vec<_> = names.collect();
        sheet.text(
            &names.join(";"),
            if *needs_check { TO_CHECK } else { NORMAL },
        );
        for (scan, page) in scans.iter().zip(pages) {
            match scan.as_ref().map(|scan| &scan.answers) {
                Some(Some(answers)) => {
                    answers
                        .iter()
                        .zip(&page.questions)
                        .for_each(|(answer, question)| match answer.as_slice() {
                            [] => sheet.blank(BLANK),
                            [value] => sheet.number(*value),
                            values => {
                                let values: Vec<_> = values.iter().map(i32::to_string).collect();
                                let style = if question.kind == QuestionKind::Multiple {
                                    NORMAL
                                } else {
                                    TO_CHECK
                                };
                                sheet.text(&values.join(";"), style);
                            }
                        })
                }
                // There are just not enough scans for the last answer sheet
                None if !needs_check => page.questions.iter().for_each(|_| sheet.skip()),
                Some(None) | None => page.questions.iter().for_each(|_| sheet.blank(TO_CHECK)),
            }
        }
        sheet.end_row();
    }

    let mut archive = ArchiveWriter::default();
    archive.add("[Content_Types].xml", CONTENT_TYPES);
    archive.add("_rels/.rels", RELATIONSHIPS);
    archive.add("xl/workbook.xml", WORKBOOK);
    archive.add("xl/_rels/workbook.xml.rels", WORKBOOK_RELATIONSHIPS);
    archive.add("xl/styles.xml", &styles(is_japanese));
    archive.add("xl/worksheets/sheet1.xml", &sheet.sheet());
    archive.add("xl/sharedStrings.xml", &sheet.strings());
    archive.finish()
}

/// Writes the cells of a sheet from left to right and from top to bottom.
#[derive(Default)]
struct SheetWriter {
    rows: String,
    row: usize,
    column: usize,
    strings: String,
    string_count: usize,
}

impl SheetWriter {
    fn start_row(&mut self) {
        self.row += 1;
        self.column = 0;
        let row = self.row;
        self.push(format_args!("<row r=\"{row}\">"));
    }

    fn end_row(&mut self) {
        self.rows.push_str("</row>");
    }

    fn skip(&mut self) {
        self.column += 1;
    }

    fn number(&mut self, value: i32) {
        let reference = self.next_reference();
        self.push(format_args!("<c r=\"{reference}\"><v>{value}</v></c>"));
    }

    fn text(&mut self, text: &str, style: usize) {
        let reference = self.next_reference();
        let index = self.string_count;
        self.push(format_args!(
            "<c r=\"{reference}\" s=\"{style}\" t=\"s\"><v>{index}</v></c>"
        ));

        self.strings.push_str("<si><t xml:space=\"preserve\">");
        escape(text, &mut self.strings);
        self.strings.push_str("</t></si>");
        self.string_count += 1;
    }

    fn blank(&mut self, style: usize) {
        let reference = self.next_reference();
        self.push(format_args!("<c r=\"{reference}\" s=\"{style}\"/>"));
    }

    fn next_reference(&mut self) -> String {
        let mut letters = Vec::new();
        let mut number = self.column + 1;
        while number > 0 {
            number -= 1;
            letters.push(char::from(b'A' + (number % 26) as u8));
            number /= 26;
        }
        self.column += 1;
        letters.iter().rev().collect::<String>() + &self.row.to_string()
    }

    fn push(&mut self, content: std::fmt::Arguments) {
        self.rows
            .write_fmt(content)
            .expect("writing to memory does not fail");
    }

    fn sheet(&self) -> String {
        format!(
            "{XML}<worksheet xmlns=\"{MAIN}\"><sheetData>{}</sheetData></worksheet>",
            self.rows
        )
    }

    fn strings(&self) -> String {
        format!("{XML}<sst xmlns=\"{MAIN}\">{}</sst>", self.strings)
    }
}

/// Escapes the text for XML, and the characters that XML does not allow in the way of Excel (such
/// as `_x0001_`).
fn escape(text: &str, escaped: &mut String) {
    for (position, character) in text.char_indices() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '\t' | '\n' => escaped.push(character),
            '\0'..' ' | '\u{fffe}' | '\u{ffff}' => {
                let _ = write!(escaped, "_x{:04X}_", u32::from(character));
            }
            // Excel would replace what only looks like an escape, so its first character is escaped
            '_' if parse_escape(&text[position..]).is_some() => escaped.push_str("_x005F_"),
            _ => escaped.push(character),
        }
    }
}

const XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";
const MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";

const CONTENT_TYPES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/><Override PartName="/xl/sharedStrings.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml"/></Types>"#;

const RELATIONSHIPS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#;

const WORKBOOK: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Sheet1" sheetId="1" r:id="rId1"/></sheets></workbook>"#;

const WORKBOOK_RELATIONSHIPS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/><Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings" Target="sharedStrings.xml"/></Relationships>"#;

fn styles(is_japanese: bool) -> String {
    // The default fonts of Excel
    let font = if is_japanese {
        r#"<name val="游ゴシック"/><family val="2"/><charset val="128"/>"#
    } else {
        r#"<name val="Calibri"/><family val="2"/>"#
    };
    // The colors are coral (29) and gold (51)
    format!(
        r#"{XML}<styleSheet xmlns="{MAIN}"><fonts count="1"><font><sz val="11"/>{font}</font></fonts><fills count="4"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill><fill><patternFill patternType="solid"><fgColor indexed="29"/></patternFill></fill><fill><patternFill patternType="solid"><fgColor indexed="51"/></patternFill></fill></fills><borders count="1"><border><left/><right/><top/><bottom/><diagonal/></border></borders><cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs><cellXfs count="3"><xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0"/><xf numFmtId="0" fontId="0" fillId="2" borderId="0" xfId="0" applyFill="1"/><xf numFmtId="0" fontId="0" fillId="3" borderId="0" xfId="0" applyFill="1"/></cellXfs><cellStyles count="1"><cellStyle name="Normal" xfId="0" builtinId="0"/></cellStyles></styleSheet>"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{layout::Question, xlsx::archive::Archive};

    #[test]
    fn multiple_choice_questions_do_not_highlight_multiple_marks() {
        let page = Page {
            questions: vec![
                Question {
                    text: "Single".into(),
                    kind: QuestionKind::Mark,
                    areas: Vec::new(),
                },
                Question {
                    text: "Multi".into(),
                    kind: QuestionKind::Multiple,
                    areas: Vec::new(),
                },
                Question {
                    text: "Digit".into(),
                    kind: QuestionKind::Digit,
                    areas: Vec::new(),
                },
            ],
        };
        let sheets = [AnswerSheet {
            scans: vec![Some(ScanAnswers {
                name: "1.jpg".into(),
                answers: Some(vec![vec![1, 2], vec![1, 3], vec![4, 9]]),
            })],
            needs_check: false,
        }];
        let file = write_result(&[page], &sheets, false);
        let sheet = Archive::open(&file)
            .unwrap()
            .read("xl/worksheets/sheet1.xml")
            .unwrap();
        // C3 is Single (TO_CHECK = 1), D3 is Multi (NORMAL = 0), E3 is Digit (TO_CHECK = 1)
        assert!(sheet.contains(r#"<c r="C3" s="1" t="s">"#), "{sheet}");
        assert!(sheet.contains(r#"<c r="D3" s="0" t="s">"#), "{sheet}");
        assert!(sheet.contains(r#"<c r="E3" s="1" t="s">"#), "{sheet}");
    }

    #[test]
    fn answer_sheets_to_check_are_highlighted() {
        let page = Page {
            questions: vec![Question {
                text: "Q".into(),
                kind: QuestionKind::Mark,
                areas: Vec::new(),
            }],
        };
        let scan = ScanAnswers {
            name: "1.jpg".into(),
            answers: Some(vec![vec![1]]),
        };
        let sheets = [true, false].map(|needs_check| AnswerSheet {
            scans: vec![Some(scan.clone()), None],
            needs_check,
        });
        let file = write_result(&[page.clone(), page], &sheets, false);
        let sheet = Archive::open(&file)
            .unwrap()
            .read("xl/worksheets/sheet1.xml")
            .unwrap();
        // The file (B) and the missing page (D)
        assert!(sheet.contains(r#"<c r="B3" s="1" t="s">"#), "{sheet}");
        assert!(sheet.contains(r#"<c r="D3" s="1"/>"#), "{sheet}");
        assert!(sheet.contains(r#"<c r="B4" s="0" t="s">"#), "{sheet}");
        assert!(!sheet.contains(r#"r="D4""#), "{sheet}");
    }
}
