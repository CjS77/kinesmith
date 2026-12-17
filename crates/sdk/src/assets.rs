//! The `assets/` folder beside a chronicle: a `file`, a `terminal` and an actor's `avatar` each name a path in it (chronicle §1.1, §1.3).

use std::{
    collections::HashMap,
    fs,
    io::{self, ErrorKind},
    path::{Component, Path, PathBuf},
};

/// The `assets/` folder beside a chronicle. Each method puts a file in it and returns the path a chronicle writes for that file, such
/// as `assets/report.pdf`.
///
/// A file whose name is taken by another gets a suffix, `report-2.pdf`, so no file is overwritten. Adding the same source twice
/// returns the first copy's path.
///
/// ```no_run
/// use kinesmith_sdk::{Assets, File};
///
/// # fn main() -> std::io::Result<()> {
/// let mut assets = Assets::beside("hello.chronicle.jsonl");
/// let path = assets.add("report.pdf")?;
/// let file = File::new("sam", path, "application/pdf");
/// # Ok(())
/// # }
/// ```
#[derive(Debug)]
pub struct Assets {
    folder: PathBuf,
    added: HashMap<PathBuf, String>,
}

impl Assets {
    /// The `assets/` folder beside the chronicle at `chronicle_path`. Nothing is created until a file is added.
    pub fn beside(chronicle_path: impl AsRef<Path>) -> Self {
        let folder = chronicle_path.as_ref().parent().unwrap_or(Path::new("")).join("assets");
        Self {
            folder,
            added: HashMap::new(),
        }
    }

    /// Copies `src` into `assets/` under its own name, or a suffixed one if that is taken, and returns the path to write.
    pub fn add(&mut self, src: impl AsRef<Path>) -> io::Result<String> {
        let source = fs::canonicalize(src)?;
        if let Some(path) = self.added.get(&source) {
            return Ok(path.clone());
        }
        let name = self.free_name(file_name(&source)?)?;
        fs::copy(&source, self.folder.join(&name))?;
        let path = format!("assets/{name}");
        self.added.insert(source, path.clone());
        Ok(path)
    }

    /// Copies `src` to `relative` inside `assets/`, such as `turn-2/report.pdf`, replacing any file there, and returns the path to
    /// write. Refuses a `relative` that would leave `assets/`.
    pub fn add_as(&mut self, src: impl AsRef<Path>, relative: impl AsRef<Path>) -> io::Result<String> {
        let relative = relative.as_ref();
        let parts = inside_parts(relative)?;
        let target = self.folder.join(relative);
        fs::create_dir_all(target.parent().unwrap_or(&self.folder))?;
        fs::copy(src, target)?;
        Ok(format!("assets/{}", parts.join("/")))
    }

    /// Writes `bytes` into `assets/` as `name`, or a suffixed name if that is taken, and returns the path to write.
    pub fn add_bytes(&mut self, name: &str, bytes: &[u8]) -> io::Result<String> {
        let name = self.free_name(file_name(Path::new(name))?)?;
        fs::write(self.folder.join(&name), bytes)?;
        Ok(format!("assets/{name}"))
    }

    /// Creates the folder, then finds the first of `name`, `name-2`, `name-3`, ... that no file in it has.
    fn free_name(&self, name: &str) -> io::Result<String> {
        fs::create_dir_all(&self.folder)?;
        let free = (1..)
            .map(|n| suffixed(name, n))
            .find(|candidate| !self.folder.join(candidate).exists());
        Ok(free.expect("some suffix is free"))
    }
}

/// `report.pdf` as the `n`th file of that name: `report.pdf`, then `report-2.pdf`, `report-3.pdf`, ...
fn suffixed(name: &str, n: usize) -> String {
    match (n, name.rsplit_once('.')) {
        (1, _) => name.to_string(),
        (_, Some((stem, ext))) if !stem.is_empty() => format!("{stem}-{n}.{ext}"),
        _ => format!("{name}-{n}"),
    }
}

/// The last part of `path`, as text.
fn file_name(path: &Path) -> io::Result<&str> {
    path.file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| invalid(format!("{} has no file name in UTF-8", path.display())))
}

/// The parts of `relative` as text, refusing a path that is empty, absolute, has `.` or `..`, or is not UTF-8.
fn inside_parts(relative: &Path) -> io::Result<Vec<&str>> {
    let parts: Option<Vec<&str>> = relative
        .components()
        .map(|c| match c {
            Component::Normal(part) => part.to_str(),
            _ => None,
        })
        .collect();
    parts
        .filter(|parts| !parts.is_empty())
        .ok_or_else(|| invalid(format!("{} must be a relative path inside assets/", relative.display())))
}

fn invalid(message: String) -> io::Error {
    io::Error::new(ErrorKind::InvalidInput, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh folder for one test, holding a source folder `src/`.
    fn scratch(test: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("kinesmith-sdk-assets-{}-{test}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(folder.join("src")).unwrap();
        folder
    }

    fn source(folder: &Path, relative: &str, text: &str) -> PathBuf {
        let path = folder.join("src").join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        path
    }

    #[test]
    fn a_file_is_copied_and_its_path_returned() {
        let folder = scratch("copied");
        let mut assets = Assets::beside(folder.join("a.chronicle.jsonl"));
        let path = assets.add(source(&folder, "report.pdf", "pdf")).unwrap();
        assert_eq!(path, "assets/report.pdf");
        assert_eq!(fs::read_to_string(folder.join(&path)).unwrap(), "pdf");
    }

    #[test]
    fn two_sources_with_the_same_name_get_two_paths() {
        let folder = scratch("same-name");
        let mut assets = Assets::beside(folder.join("a.chronicle.jsonl"));
        let first = assets.add(source(&folder, "one/report.pdf", "1")).unwrap();
        let second = assets.add(source(&folder, "two/report.pdf", "2")).unwrap();
        assert_eq!((first.as_str(), second.as_str()), ("assets/report.pdf", "assets/report-2.pdf"));
        assert_eq!(fs::read_to_string(folder.join(&second)).unwrap(), "2");
    }

    #[test]
    fn adding_the_same_source_twice_copies_once() {
        let folder = scratch("twice");
        let mut assets = Assets::beside(folder.join("a.chronicle.jsonl"));
        let src = source(&folder, "report.pdf", "pdf");
        let first = assets.add(&src).unwrap();
        assert_eq!(assets.add(&src).unwrap(), first);
        assert_eq!(fs::read_dir(folder.join("assets")).unwrap().count(), 1);
    }

    #[test]
    fn add_as_keeps_the_recorders_layout() {
        let folder = scratch("add-as");
        let mut assets = Assets::beside(folder.join("a.chronicle.jsonl"));
        let path = assets.add_as(source(&folder, "report.pdf", "pdf"), "turn-2/report.pdf").unwrap();
        assert_eq!(path, "assets/turn-2/report.pdf");
        assert!(folder.join(path).is_file());
    }

    #[test]
    fn add_as_refuses_a_path_leaving_assets() {
        let folder = scratch("leaves");
        let mut assets = Assets::beside(folder.join("a.chronicle.jsonl"));
        let refusal = assets.add_as(source(&folder, "report.pdf", "pdf"), "../x").unwrap_err();
        assert_eq!(refusal.kind(), ErrorKind::InvalidInput);
        assert!(!folder.join("x").exists());
    }

    #[test]
    fn bytes_with_a_taken_name_get_a_suffix() {
        let folder = scratch("bytes");
        let mut assets = Assets::beside(folder.join("a.chronicle.jsonl"));
        assert_eq!(assets.add_bytes("notes", b"1").unwrap(), "assets/notes");
        assert_eq!(assets.add_bytes("notes", b"2").unwrap(), "assets/notes-2");
        assert_eq!(fs::read_to_string(folder.join("assets/notes-2")).unwrap(), "2");
    }
}
