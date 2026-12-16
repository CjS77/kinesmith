//! Page pictures: turns a PDF's pages into PNG files, page pictures, so the player draws only pictures, never PDFs.
//!
//! This is the anti-corruption layer in front of pdftoppm (poppler, GPL): kinesmith runs the installed program and never links it.
//! The rest of kinesmith asks for a PDF's pages and gets files; pdftoppm's command line and output stay in here.

use std::{
    fmt, io,
    num::NonZeroU32,
    path::{Path, PathBuf},
    process::{Command, Output},
};

/// The length, in pixels, of a page picture's longer side: a page shown at up to twice the stage's height is still sharp in a 2x frame.
pub const LONGER_SIDE_PX: u32 = 4320;

/// Why a PDF's pages could not be made into page pictures. It names the PDF, never pdftoppm's own output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PagePicturesError {
    /// pdftoppm is not installed, so no page of the PDF could be made into a picture.
    PdftoppmMissing { pdf: PathBuf },
    /// pdftoppm ran but did not make the PDF's page into a picture.
    PdftoppmFailed { pdf: PathBuf, page: NonZeroU32 },
}

impl fmt::Display for PagePicturesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PdftoppmMissing { pdf } => write!(f, "can't make page pictures of {}: pdftoppm is not installed", pdf.display()),
            Self::PdftoppmFailed { pdf, page } => write!(f, "can't make a picture of page {page} of {}", pdf.display()),
        }
    }
}

impl std::error::Error for PagePicturesError {}

/// Makes a page picture of each of `pages` of `pdf` in `folder`, and returns their paths in the order of `pages`.
pub fn make_page_pictures(pdf: &Path, pages: &[NonZeroU32], folder: &Path) -> Result<Vec<PathBuf>, PagePicturesError> {
    pages.iter().map(|&page| make_page_picture(pdf, page, folder)).collect()
}

/// The file a page's picture is written to: `page-<n>.png`, named by its page number.
pub fn page_picture_path(folder: &Path, page: NonZeroU32) -> PathBuf {
    folder.join(format!("page-{page}.png"))
}

fn make_page_picture(pdf: &Path, page: NonZeroU32, folder: &Path) -> Result<PathBuf, PagePicturesError> {
    let picture = page_picture_path(folder, page);
    let output = pdftoppm_command(pdf, page, &picture).output();
    read_outcome(output, pdf, page).map(|()| picture)
}

/// pdftoppm, told to write one page as a PNG scaled to the settled longer side. `-singlefile` stops it adding its own page number,
/// so it writes exactly `picture`, which it names by adding `.png` to the prefix it is given.
fn pdftoppm_command(pdf: &Path, page: NonZeroU32, picture: &Path) -> Command {
    let mut command = Command::new("pdftoppm");
    command
        .args(["-png", "-singlefile", "-scale-to", &LONGER_SIDE_PX.to_string()])
        .args(["-f", &page.to_string(), "-l", &page.to_string()])
        .arg(pdf)
        .arg(picture.with_extension(""));
    command
}

/// Translates how pdftoppm ended into this crate's terms, dropping whatever pdftoppm printed.
fn read_outcome(output: io::Result<Output>, pdf: &Path, page: NonZeroU32) -> Result<(), PagePicturesError> {
    match output {
        Ok(output) if output.status.success() => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Err(PagePicturesError::PdftoppmMissing { pdf: pdf.to_path_buf() }),
        _ => Err(PagePicturesError::PdftoppmFailed {
            pdf: pdf.to_path_buf(),
            page,
        }),
    }
}
