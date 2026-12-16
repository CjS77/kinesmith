//! Page pictures of UA-1's `report-v1.pdf`, made by the installed pdftoppm.

use std::{
    fs,
    num::NonZeroU32,
    path::{Path, PathBuf},
};

use kinesmith_page_pictures::{LONGER_SIDE_PX, PagePicturesError, make_page_pictures, page_picture_path};

fn report_v1() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/ua-1-report/assets/report-v1.pdf")
}

/// A fresh, empty folder for one test's pictures, inside the build's own temporary folder.
fn fresh_folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    folder
}

fn page(number: u32) -> NonZeroU32 {
    NonZeroU32::new(number).unwrap()
}

/// A PNG's width and height, from its IHDR chunk: big-endian, at bytes 16..20 and 20..24.
fn png_size(path: &Path) -> (u32, u32) {
    let bytes = fs::read(path).unwrap();
    let read_u32 = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
    assert_eq!(&bytes[12..16], b"IHDR", "{} is not a PNG", path.display());
    (read_u32(16), read_u32(20))
}

#[test]
fn each_page_becomes_a_picture_named_by_its_page_number_with_the_settled_longer_side() {
    let folder = fresh_folder("two-pages");
    let pictures = make_page_pictures(&report_v1(), &[page(1), page(2)], &folder).unwrap();
    assert_eq!(
        pictures,
        vec![page_picture_path(&folder, page(1)), page_picture_path(&folder, page(2))]
    );
    assert_eq!(pictures[0], folder.join("page-1.png"));
    pictures.iter().for_each(|picture| {
        let (width, height) = png_size(picture);
        assert_eq!(width.max(height), LONGER_SIDE_PX, "{}", picture.display());
    });
}

#[test]
fn a_pdf_that_does_not_exist_gives_this_crates_error_naming_it() {
    let folder = fresh_folder("missing-pdf");
    let pdf = folder.join("no-such-report.pdf");
    let error = make_page_pictures(&pdf, &[page(1)], &folder).unwrap_err();
    assert_eq!(
        error,
        PagePicturesError::PdftoppmFailed {
            pdf: pdf.clone(),
            page: page(1)
        }
    );
    assert!(error.to_string().contains("no-such-report.pdf"));
}
