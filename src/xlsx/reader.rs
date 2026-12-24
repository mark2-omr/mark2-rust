//! Reads the values of the cells of a spreadsheet.

use quick_xml::{
    Reader, XmlVersion,
    escape::resolve_predefined_entity,
    events::{BytesStart, Event},
};

use super::{archive::Archive, parse_escape};
use crate::layout::Cell;

/// The number of columns that a sheet can have
const MAX_COLUMNS: usize = 16_384;
const MAX_ROWS: usize = 1_048_576;

/// Returns the rows of the first sheet, up to the last cell with a value in each of them.
pub fn read_first_sheet(file: &[u8]) -> Option<Vec<Vec<Cell>>> {
    let archive = Archive::open(file)?;
    let workbook = relationships(&archive, "")?
        .into_iter()
        .find(|part| part.is("officeDocument"))?
        .path;
    let parts = relationships(&archive, &workbook)?;

    let sheets = sheet_ids(&archive.read(&workbook)?)?;
    let sheet = sheets.iter().find_map(|id| {
        parts
            .iter()
            .find(|part| part.id == *id && part.is("worksheet"))
    })?;
    let strings = match parts.iter().find(|part| part.is("sharedStrings")) {
        Some(part) => read_strings(&archive.read(&part.path)?)?,
        None => Vec::new(),
    };
    read_rows(&archive.read(&sheet.path)?, &strings)
}

/// A part of the spreadsheet that another part refers to
struct Relationship {
    id: String,
    kind: String,
    path: String,
}

impl Relationship {
    fn is(&self, kind: &str) -> bool {
        // The beginning of the type depends on the variant of the format
        self.kind.rsplit('/').next() == Some(kind)
    }
}

/// Reads what a part refers to, or what the whole spreadsheet does when no path is given.
fn relationships(archive: &Archive, path: &str) -> Option<Vec<Relationship>> {
    let (folder, name) = path.rsplit_once('/').unwrap_or(("", path));
    let xml = archive.read(join(folder, &format!("_rels/{name}.rels")).as_str())?;

    let mut relationships = Vec::new();
    let mut reader = Reader::from_str(&xml);
    loop {
        match reader.read_event().ok()? {
            Event::Start(element) | Event::Empty(element)
                if element.local_name().as_ref() == "Relationship" =>
            {
                relationships.push(Relationship {
                    id: attribute(&element, "Id")?,
                    kind: attribute(&element, "Type")?,
                    path: join(folder, &attribute(&element, "Target")?),
                });
            }
            Event::Eof => return Some(relationships),
            _ => {}
        }
    }
}

/// Resolves a path that is relative to a folder.
fn join(folder: &str, path: &str) -> String {
    let base = if path.starts_with('/') { "" } else { folder };
    let mut names = Vec::new();
    for name in base.split('/').chain(path.split('/')) {
        match name {
            "" | "." => {}
            ".." => {
                names.pop();
            }
            _ => names.push(name),
        }
    }
    names.join("/")
}

/// Returns the relationship IDs of the sheets in their order.
fn sheet_ids(xml: &str) -> Option<Vec<String>> {
    let mut ids = Vec::new();
    let mut reader = Reader::from_str(xml);
    loop {
        match reader.read_event().ok()? {
            Event::Start(element) | Event::Empty(element)
                if element.local_name().as_ref() == "sheet" =>
            {
                ids.push(attribute(&element, "id")?);
            }
            Event::Eof => return Some(ids),
            _ => {}
        }
    }
}

fn read_strings(xml: &str) -> Option<Vec<String>> {
    let mut strings = Vec::new();
    let mut reader = Reader::from_str(xml);
    loop {
        match reader.read_event().ok()? {
            Event::Start(element) if element.local_name().as_ref() == "si" => {
                strings.push(read_text(&mut reader, "si")?);
            }
            Event::Empty(element) if element.local_name().as_ref() == "si" => {
                strings.push(String::new())
            }
            Event::Eof => return Some(strings),
            _ => {}
        }
    }
}

/// Reads the text up to the end of an element, which can be in several parts with their own format.
fn read_text(reader: &mut Reader<&[u8]>, end: &str) -> Option<String> {
    let mut text = String::new();
    let mut is_text = false;
    let mut is_phonetic = false;
    loop {
        match reader.read_event().ok()? {
            Event::Start(element) => match element.local_name().as_ref() {
                "t" => is_text = true,
                // The reading of kanji, which Japanese Excel saves with the text
                "rPh" => is_phonetic = true,
                _ => {}
            },
            Event::End(element) => match element.local_name().as_ref() {
                "t" => is_text = false,
                "rPh" => is_phonetic = false,
                name if name == end => return Some(unescape(&text)),
                _ => {}
            },
            Event::Eof => return None,
            event if is_text && !is_phonetic => push_content(&mut text, &event)?,
            _ => {}
        }
    }
}

/// Reads the content of an element that has no other elements in it.
fn read_content(reader: &mut Reader<&[u8]>) -> Option<String> {
    let mut content = String::new();
    loop {
        match reader.read_event().ok()? {
            Event::End(_) => return Some(content),
            Event::Eof => return None,
            event => push_content(&mut content, &event)?,
        }
    }
}

fn push_content(content: &mut String, event: &Event) -> Option<()> {
    match event {
        Event::Text(text) => content.push_str(&text.xml10_content()),
        Event::CData(text) => content.push_str(&text.xml10_content()),
        Event::GeneralRef(reference) => match reference.resolve_char_ref().ok()? {
            Some(character) => content.push(character),
            None => content.push_str(resolve_predefined_entity(reference)?),
        },
        _ => {}
    }
    Some(())
}

/// Replaces the escapes of characters that XML does not allow.
fn unescape(text: &str) -> String {
    let mut unescaped = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(position) = rest.find("_x") {
        let (before, escape) = rest.split_at(position);
        unescaped.push_str(before);
        let (character, length) = parse_escape(escape).unwrap_or(('_', 1));
        unescaped.push(character);
        rest = &escape[length..];
    }
    unescaped + rest
}

fn read_rows(xml: &str, strings: &[String]) -> Option<Vec<Vec<Cell>>> {
    let mut rows: Vec<Vec<Cell>> = Vec::new();
    let mut reader = Reader::from_str(xml);
    // The position of the next cell, for files that leave out the references
    let (mut row, mut column) = (0, 0);
    loop {
        match reader.read_event().ok()? {
            Event::Start(element) if element.local_name().as_ref() == "row" => {
                if let Some(number) = attribute(&element, "r") {
                    row = number.parse::<usize>().ok()?.checked_sub(1)?;
                }
                column = 0;
            }
            Event::End(element) if element.local_name().as_ref() == "row" => row += 1,
            // An empty element only has a format
            Event::Empty(element) if element.local_name().as_ref() == "row" => row += 1,
            Event::Empty(element) if element.local_name().as_ref() == "c" => {
                column = column_index(&element).unwrap_or(column) + 1;
            }
            Event::Start(element) if element.local_name().as_ref() == "c" => {
                column = column_index(&element).unwrap_or(column);
                let kind = attribute(&element, "t").unwrap_or_default();
                let value = read_cell(&mut reader, &kind, strings)?;
                if value != Cell::Empty {
                    if row >= MAX_ROWS || column >= MAX_COLUMNS {
                        return None;
                    }
                    if rows.len() <= row {
                        rows.resize_with(row + 1, Vec::new);
                    }
                    if rows[row].len() <= column {
                        rows[row].resize(column + 1, Cell::Empty);
                    }
                    rows[row][column] = value;
                }
                column += 1;
            }
            Event::Eof => return Some(rows),
            _ => {}
        }
    }
}

/// Reads the value of a cell. A formula is not calculated; the value saved in the file is used.
fn read_cell(reader: &mut Reader<&[u8]>, kind: &str, strings: &[String]) -> Option<Cell> {
    let mut cell = Cell::Empty;
    loop {
        match reader.read_event().ok()? {
            Event::Start(element) => match element.local_name().as_ref() {
                "v" => {
                    let content = read_content(reader)?;
                    cell = match kind {
                        "s" => {
                            Cell::Text(strings.get(content.trim().parse::<usize>().ok()?)?.clone())
                        }
                        "b" => Cell::Boolean(content.trim() == "1"),
                        "" | "n" => content.trim().parse().map_or(Cell::Empty, Cell::Number),
                        // The result of a formula, an error such as #N/A, or a date
                        _ => Cell::Text(unescape(&content)),
                    };
                }
                "is" => cell = Cell::Text(read_text(reader, "is")?),
                _ => {}
            },
            Event::End(element) if element.local_name().as_ref() == "c" => return Some(cell),
            Event::Eof => return None,
            _ => {}
        }
    }
}

/// Returns the column of a cell from its reference, such as 27 for AB3.
fn column_index(cell: &BytesStart) -> Option<usize> {
    let reference = attribute(cell, "r")?;
    let letters = reference.bytes().take_while(u8::is_ascii_alphabetic);
    let number = letters.fold(0_usize, |number, letter| {
        number
            .saturating_mul(26)
            .saturating_add(usize::from(letter.to_ascii_uppercase() - b'A') + 1)
    });
    number.checked_sub(1)
}

/// Returns an attribute, whatever the prefix of its name.
fn attribute(element: &BytesStart, name: &str) -> Option<String> {
    let attribute = element
        .attributes()
        .flatten()
        .find(|attribute| attribute.key.local_name().as_ref() == name)?;
    Some(
        attribute
            .normalized_value(XmlVersion::Implicit1_0)
            .ok()?
            .into_owned(),
    )
}
