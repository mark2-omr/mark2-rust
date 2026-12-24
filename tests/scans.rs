//! The recognition of whole files, with the samples of Mark2.

use mark2::{
    image::Image,
    layout::{self, Page},
    recognition::{RecognitionError, Thresholds, recognize},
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
    }
}

#[test]
fn page_on_its_side_is_an_error() {
    let image = &Image::decode(&fixture("image_001.jpg")).unwrap();
    let columns = (0..image.width).map(|x| {
        let rows = (0..image.height).rev();
        rows.map(move |y| image.row(y)[x * image.channels])
    });
    let turned = Image {
        width: image.height,
        height: image.width,
        channels: 1,
        pixels: columns.flatten().collect(),
    };
    let result = recognize(&turned, &sample_page(), THRESHOLDS);
    assert_eq!(result.err(), Some(RecognitionError::NoSquare));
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
