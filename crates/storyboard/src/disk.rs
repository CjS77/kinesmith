//! Checks the files a storyboard names against what is on disk: every one exists, and every page a `pages` scene shows is within its
//! PDF.
//!
//! Reading the disk is kept to [`FilesOnDisk::survey`]; the check itself, [`file_faults`], only reads what the survey found.

use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

use lopdf::Document;

use crate::{
    Storyboard, StoryboardFault,
    scene::{Pages, SceneKind},
};

/// What is on disk of the files a storyboard names: which of them exist, and how many pages has each PDF a `pages` scene shows. Paths are
/// joined to the storyboard's folder.
#[derive(Debug, Default)]
pub struct FilesOnDisk {
    found: BTreeSet<PathBuf>,
    /// The page count of each such PDF that exists; `None` when it exists but its pages can't be counted.
    page_counts: BTreeMap<PathBuf, Option<u32>>,
}

impl FilesOnDisk {
    /// Looks on disk for every file `storyboard` names, and counts the pages of each PDF a `pages` scene shows.
    pub fn survey(storyboard: &Storyboard) -> Self {
        let found = named_files(storyboard)
            .map(|named| storyboard.folder().join(named.path))
            .filter(|path| path.exists())
            .collect();
        let page_counts = shown_pdfs(storyboard)
            .map(|file| storyboard.folder().join(file))
            .filter(|path| path.exists())
            .map(|path| {
                let count = Document::load_metadata(&path).ok().map(|metadata| metadata.page_count);
                (path, count)
            })
            .collect();
        Self { found, page_counts }
    }

    /// How many pages the PDF at `path`, as written in `storyboard`, has; `None` when it wasn't counted.
    pub(crate) fn page_count(&self, storyboard: &Storyboard, path: &Path) -> Option<u32> {
        self.page_counts.get(&storyboard.folder().join(path)).copied().flatten()
    }
}

/// Every fault in the files `storyboard` names, by what `files` found on disk.
pub(crate) fn file_faults(storyboard: &Storyboard, files: &FilesOnDisk) -> Vec<StoryboardFault> {
    missing_files(storyboard, files)
        .chain(uncountable_pdfs(storyboard, files))
        .chain(pages_past_the_end(storyboard, files))
        .collect()
}

fn missing_files<'a>(storyboard: &'a Storyboard, files: &'a FilesOnDisk) -> impl Iterator<Item = StoryboardFault> + 'a {
    named_files(storyboard).filter_map(|named| {
        let path = storyboard.folder().join(named.path);
        (!files.found.contains(&path)).then(|| named.fault(&format!("`{}`: no file at {}", named.field, path.display())))
    })
}

fn uncountable_pdfs<'a>(storyboard: &'a Storyboard, files: &'a FilesOnDisk) -> impl Iterator<Item = StoryboardFault> + 'a {
    storyboard.scenes().iter().enumerate().filter_map(|(index, scene)| {
        let SceneKind::Pages(pages) = &scene.kind else { return None };
        let path = storyboard.folder().join(pages.file()?);
        let message = format!("`file`: can't count the pages of {}", path.display());
        (files.page_counts.get(&path) == Some(&None)).then(|| StoryboardFault::in_scene(index + 1, Some("pages"), &message))
    })
}

fn pages_past_the_end<'a>(storyboard: &'a Storyboard, files: &'a FilesOnDisk) -> impl Iterator<Item = StoryboardFault> + 'a {
    picked_pdfs(storyboard)
        .filter_map(|(number, pages, file)| {
            let path = storyboard.folder().join(file);
            files
                .page_counts
                .get(&path)
                .copied()
                .flatten()
                .map(|count| (number, pages, path, count))
        })
        .flat_map(|(number, pages, path, count)| {
            pages.pages().iter().filter(move |page| page.get() > count).map(move |page| {
                let message = format!(
                    "`pages`: page {page} is past the end of {}, which has {count} pages",
                    path.display()
                );
                StoryboardFault::in_scene(number, Some("pages"), &message)
            })
        })
}

/// The PDF of each `pages` scene that has one, as written.
fn shown_pdfs(storyboard: &Storyboard) -> impl Iterator<Item = &PathBuf> {
    storyboard.scenes().iter().filter_map(|scene| match &scene.kind {
        SceneKind::Pages(pages) => pages.file(),
        _ => None,
    })
}

/// Each `pages` scene that picks pages from a PDF, with its 1-based number and the PDF's path as written.
fn picked_pdfs(storyboard: &Storyboard) -> impl Iterator<Item = (usize, &Pages, &Path)> {
    storyboard
        .scenes()
        .iter()
        .enumerate()
        .filter_map(|(index, scene)| match &scene.kind {
            SceneKind::Pages(pages) if !pages.pages().is_empty() => pages.file().map(|file| (index + 1, pages, file.as_path())),
            _ => None,
        })
}

/// A path a storyboard names, with where it is named.
struct NamedFile<'a> {
    place: Place,
    field: &'static str,
    path: &'a Path,
}

/// Where in a storyboard a file is named: a scene, by its 1-based number and kind, or a music cue, by its 1-based number.
#[derive(Clone, Copy)]
enum Place {
    Scene(usize, &'static str),
    MusicCue(usize),
}

impl NamedFile<'_> {
    fn fault(&self, message: &str) -> StoryboardFault {
        match self.place {
            Place::Scene(number, kind) => StoryboardFault::in_scene(number, Some(kind), message),
            Place::MusicCue(number) => StoryboardFault::new(format!("music cue {number}: {message}")),
        }
    }
}

/// Every path `storyboard` names, other than its chronicle: the scenes' in order, then the music cues'.
fn named_files(storyboard: &Storyboard) -> impl Iterator<Item = NamedFile<'_>> {
    let scenes = storyboard.scenes().iter().enumerate().flat_map(|(index, scene)| {
        scene_files(&scene.kind).into_iter().map(move |(kind, field, path)| NamedFile {
            place: Place::Scene(index + 1, kind),
            field,
            path,
        })
    });
    let music = storyboard.music().iter().enumerate().map(|(index, cue)| NamedFile {
        place: Place::MusicCue(index + 1),
        field: "file",
        path: &cue.file,
    });
    scenes.chain(music)
}

/// The paths a scene of this `kind` names, each with the scene kind's name and the field that names it.
fn scene_files(kind: &SceneKind) -> Vec<(&'static str, &'static str, &Path)> {
    match kind {
        SceneKind::Pages(pages) => pages
            .file()
            .map(|file| ("file", file))
            .into_iter()
            .chain(pages.before().map(|before| ("before", before)))
            .chain(pages.images().iter().map(|image| ("images", image)))
            .map(|(field, path)| ("pages", field, path.as_path()))
            .collect(),
        SceneKind::Terminal(terminal) => vec![("terminal", "file", terminal.file.as_path())],
        SceneKind::Still(still) => vec![("still", "file", still.file.as_path())],
        SceneKind::Chat(_) | SceneKind::Mail(_) | SceneKind::Card(_) => vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOP: &str = "kinesmith = 1\nchronicle = \"ua-1.chronicle.jsonl\"\nlayout = \"16:9\"\n";

    /// The faults of a storyboard in the UA-1 example's folder, whose `assets` hold two two-page PDFs.
    fn faults(scenes: &str) -> Vec<String> {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/ua-1-report");
        let storyboard = Storyboard::parse(&format!("{TOP}{scenes}"), &folder).expect("the storyboard parses");
        let files = FilesOnDisk::survey(&storyboard);
        file_faults(&storyboard, &files)
            .into_iter()
            .map(|fault| fault.message.replace(&format!("{}/", folder.display()), ""))
            .collect()
    }

    fn pages(fields: &str) -> String {
        format!("[[scene]]\nkind = \"pages\"\nseconds = 1\n{fields}")
    }

    #[test]
    fn files_that_exist_and_pages_within_the_pdf_pass() {
        let scenes = pages("file = \"assets/report-v2.pdf\"\npages = [1, 2]\nbefore = \"assets/report-v1.pdf\"\n");
        assert_eq!(faults(&scenes), Vec::<String>::new());
    }

    #[test]
    fn refuses_a_missing_file() {
        assert_eq!(
            faults(&pages("file = \"assets/gone.pdf\"\n")),
            ["scene 1 (pages): `file`: no file at assets/gone.pdf"]
        );
    }

    #[test]
    fn refuses_a_missing_before() {
        assert_eq!(
            faults(&pages("file = \"assets/report-v2.pdf\"\nbefore = \"assets/report-v0.pdf\"\n")),
            ["scene 1 (pages): `before`: no file at assets/report-v0.pdf"]
        );
    }

    #[test]
    fn refuses_a_missing_image() {
        assert_eq!(
            faults(&pages("images = [\"src/photos/counter.jpg\", \"src/photos/garden.jpg\"]\n")),
            ["scene 1 (pages): `images`: no file at src/photos/garden.jpg"]
        );
    }

    #[test]
    fn refuses_a_missing_still_terminal_and_music_file() {
        let scenes = "[[scene]]\nkind = \"still\"\nfile = \"a.png\"\nseconds = 1\n[[scene]]\nkind = \"terminal\"\nfile = \"a.cast\"\n";
        let music = "[[music]]\nfile = \"a.mp3\"\nfrom = \"start\"\nto = \"end\"\ndirection = \"quiet\"\n";
        assert_eq!(
            faults(&format!("{scenes}{music}")),
            [
                "scene 1 (still): `file`: no file at a.png",
                "scene 2 (terminal): `file`: no file at a.cast",
                "music cue 1: `file`: no file at a.mp3",
            ]
        );
    }

    #[test]
    fn refuses_a_page_past_the_end_of_the_pdf() {
        assert_eq!(
            faults(&pages("file = \"assets/report-v1.pdf\"\npages = [2, 3]\n")),
            ["scene 1 (pages): `pages`: page 3 is past the end of assets/report-v1.pdf, which has 2 pages"]
        );
    }

    #[test]
    fn refuses_a_file_whose_pages_cant_be_counted() {
        assert_eq!(
            faults(&pages("file = \"ua-1.chronicle.jsonl\"\npages = [1]\n")),
            ["scene 1 (pages): `file`: can't count the pages of ua-1.chronicle.jsonl"]
        );
    }
}
