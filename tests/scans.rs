//! The recognition of whole files, with the samples of Mark2.

use mark2::{
    image::Image,
    layout::{self, Page},
    recognition::{RecognitionError, Thresholds, recognize, turn_upright},
    scan::Scan,
    xlsx,
};

const THRESHOLDS: Thresholds = Thresholds {
    color: 0.1,
    area: 0.4,
};

fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(path).unwrap()
}

fn sample_page() -> Page {
    let rows = xlsx::read_first_sheet(&fixture("layout.xlsx")).unwrap();
    layout::from_spreadsheet(&rows).unwrap().remove(0)
}

#[test]
fn samples_are_recognized() {
    let page = sample_page();
    for (name, answers) in [
        ("image_001.jpg", [4, 1, 1, 2, 5, 1, 1]),
        ("image_002.jpg", [2, 3, 6, 6, 1, 2, 2]),
        ("image_003.jpg", [6, 2, 5, 1, 6, 2, 1]),
    ] {
        let scan = Scan::recognize(&fixture(name), &page, THRESHOLDS);
        let answers = answers.map(|answer| vec![answer]).to_vec();
        assert_eq!(scan.answers(), Some(&answers), "{name}");
        // The layout of these sheets is from before there were page numbers
        assert_eq!(scan.page_number(), Some(1), "{name}");
    }
}

#[test]
fn turned_pages_are_turned_upright() {
    let page = sample_page();
    let decode = || Image::decode(&fixture("image_001.jpg")).unwrap();
    let original = decode();
    let on_its_side = decode().turned_right();
    let result = recognize(&on_its_side, &page, THRESHOLDS);
    assert_eq!(result.err(), Some(RecognitionError::NoSquare));

    for turned in [
        decode(),
        on_its_side,
        decode().turned_around(),
        decode().turned_right().turned_around(),
    ] {
        let upright = turn_upright(turned);
        assert_eq!(
            (upright.width, upright.height),
            (original.width, original.height)
        );
        assert!(upright.pixels == original.pixels);
    }
}

#[test]
fn sample_on_its_side_is_recognized() {
    let directory = format!("{}/samples/ja", env!("CARGO_MANIFEST_DIR"));
    let read = |name: &str| std::fs::read(format!("{directory}/{name}")).unwrap();
    let rows = xlsx::read_first_sheet(&read("layout.xlsx")).unwrap();
    let page = layout::from_spreadsheet(&rows).unwrap().remove(0);

    let file = read("images/image_048.jpg");
    let scan = Scan::recognize(&file, &page, THRESHOLDS);
    let answers = [3, 6, 2, 6, 2, 5, 1, 7, 4].map(|answer| vec![answer]);
    assert_eq!(scan.answers(), Some(&answers.to_vec()));

    // The log image shows the page upright
    let (original, log_image) = (
        Image::decode(&file).unwrap(),
        Image::decode(&scan.log_image()).unwrap(),
    );
    assert_eq!(
        (log_image.width, log_image.height),
        (original.height, original.width)
    );
}

#[test]
fn log_image_shows_the_marks() {
    let (file, page) = (fixture("image_001.jpg"), sample_page());
    let original = Image::decode(&file).unwrap();
    let log_image = Image::decode(&Scan::recognize(&file, &page, THRESHOLDS).log_image()).unwrap();
    assert_eq!(
        (log_image.width, log_image.height, log_image.channels),
        (original.width, original.height, 3)
    );

    // The squares in the corners come first, and then the areas of the first question
    let overlays = recognize(&original, &page, THRESHOLDS).unwrap().overlays;
    for (index, overlay) in overlays[4..][..page.questions[0].areas.len()]
        .iter()
        .enumerate()
    {
        let (x, y) = (
            overlay.rect.left.midpoint(overlay.rect.right) as usize,
            overlay.rect.top.midpoint(overlay.rect.bottom) as usize,
        );
        let [red, green, blue] = log_image.row(y).as_chunks::<3>().0[x];
        let is_marked = index == 3;
        assert!(if is_marked { green > red } else { red > green });
        assert!(blue < red.max(green));
    }
}

#[test]
fn thumbnail_is_small() {
    let file = Scan::recognize(&fixture("image_001.jpg"), &sample_page(), THRESHOLDS).thumbnail();
    let thumbnail = Image::decode(&file).unwrap();
    assert_eq!((thumbnail.width, thumbnail.height), (320, 452));
    assert!(file.len() < 30_000);
}

#[test]
fn unreadable_file_is_an_error_with_a_thumbnail() {
    for file in [
        &b""[..],
        b"not an image",
        &fixture("layout.xlsx"),
        &fixture("image_001.jpg")[..100],
    ] {
        let scan = Scan::recognize(file, &sample_page(), THRESHOLDS);
        assert_eq!(scan.answers(), None);
        assert_eq!(scan.page_number(), None);
        let [red, green, blue] = Image::decode(&scan.log_image())
            .unwrap()
            .pixels
            .first_chunk()
            .copied()
            .unwrap();
        assert!(red > 90 && green == 0 && blue == 0);
        assert!(Image::decode(&scan.thumbnail()).is_some());
    }
}
