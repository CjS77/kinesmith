//! The site `kinesmith preview` and `kinesmith render` open the player on: the player, a checked storyboard's three documents, its files
//! and its page pictures, served on a local web server.

use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs::{self, File},
    iter,
    num::NonZeroU32,
    path::{Path, PathBuf},
    process,
};

use kinesmith_chronicle::Chronicle;
use kinesmith_page_pictures::{make_page_pictures, page_picture_path};
use kinesmith_running_order::{Length, RunningOrder, RunningOrderFault};
use kinesmith_speech::estimated_clip_length;
use kinesmith_storyboard::{FilesOnDisk, Storyboard, scene::SceneKind, shown_pages, storyboard_json};
use tiny_http::{Header, Request, Response, Server};

/// The player's folder, found in the source tree this binary was built from.
const PLAYER: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../player");

/// What the site serves: the player's files, the chronicle and its assets, the storyboard's folder and the page pictures from disk, and the
/// storyboard JSON and running order JSON built in memory.
pub struct Site {
    player: PathBuf,
    chronicle: PathBuf,
    assets: PathBuf,
    storyboard_folder: PathBuf,
    page_pictures: PagePictures,
    storyboard_json: String,
    running_order_json: String,
    length: Length,
}

/// A response body: a file to send, or a document built in memory, with its content type.
enum Body {
    File(PathBuf),
    Document(String),
}

impl Site {
    /// Builds the documents for a checked storyboard and the `files` it names: the running order from each narrated scene's stand-in clip
    /// length, and the storyboard JSON. The site serves `page_pictures` beside them.
    ///
    /// # Errors
    /// The running order's faults.
    pub fn build(
        storyboard: &Storyboard,
        chronicle: &Chronicle,
        files: &FilesOnDisk,
        page_pictures: PagePictures,
    ) -> Result<Self, Vec<RunningOrderFault>> {
        let clips: Vec<_> = storyboard
            .scenes()
            .iter()
            .map(|scene| scene.narration.as_ref().map(estimated_clip_length))
            .collect();
        let running_order = RunningOrder::new(chronicle, storyboard, &clips)?;
        let chronicle_path = storyboard.chronicle().to_path_buf();
        Ok(Self {
            player: PathBuf::from(PLAYER),
            assets: chronicle_path.parent().unwrap_or(Path::new("")).join("assets"),
            chronicle: chronicle_path,
            storyboard_folder: storyboard.folder().to_path_buf(),
            page_pictures,
            storyboard_json: storyboard_json(storyboard, chronicle, files).to_string(),
            running_order_json: running_order.to_json().to_string(),
            length: running_order.length(),
        })
    }

    /// The print's length, from the running order.
    pub fn length(&self) -> Length {
        self.length
    }

    /// The player's built scripts, which the site serves under `/dist/`.
    pub fn player_dist(&self) -> PathBuf {
        self.player.join("dist")
    }

    /// Why the player can't be opened when its scripts aren't built.
    pub fn player_not_built(&self) -> String {
        format!(
            "{}: the player is not built; run `npm run build` in {}",
            self.player_dist().display(),
            self.player.display()
        )
    }

    /// What answers a request for `path`: one of the served files or documents, or `None` for anything else.
    fn body(&self, path: &str) -> Option<Body> {
        match path {
            "/" => Some(Body::File(self.player.join("index.html"))),
            "/src/look.css" => Some(Body::File(self.player.join("src/look.css"))),
            "/chronicle.jsonl" => Some(Body::File(self.chronicle.clone())),
            "/storyboard.json" => Some(Body::Document(self.storyboard_json.clone())),
            "/running-order.json" => Some(Body::Document(self.running_order_json.clone())),
            _ => self.folder_file(path).map(Body::File),
        }
    }

    /// A file inside one of the served folders, for a path starting with that folder's prefix, or a page picture.
    fn folder_file(&self, path: &str) -> Option<PathBuf> {
        if let Some(picture) = path.strip_prefix("/page-pictures/") {
            return self.page_pictures.file(picture);
        }
        [
            ("/dist/", self.player.join("dist")),
            ("/fonts/", self.player.join("fonts")),
            ("/assets/", self.assets.clone()),
            ("/storyboard/", self.storyboard_folder.clone()),
        ]
        .into_iter()
        .find_map(|(prefix, folder)| path.strip_prefix(prefix).map(|rest| (folder, rest)))
        .and_then(|(folder, rest)| file_inside(&folder, rest))
    }
}

/// The page pictures made before the site is served, in a fresh temporary folder: a folder for each PDF, found by the PDF's path as the
/// storyboard JSON writes it.
pub struct PagePictures {
    folders: BTreeMap<String, PathBuf>,
}

impl PagePictures {
    /// Makes the page pictures of every `pages` scene's `file`, and of its `before` for the same pages, each PDF once.
    ///
    /// # Errors
    /// Why the temporary folder could not be made, or the page-pictures error, such as pdftoppm missing.
    pub fn make(storyboard: &Storyboard, files: &FilesOnDisk) -> Result<Self, Box<dyn Error>> {
        let root = fresh_folder()?;
        let folders = pages_to_picture(storyboard, files)
            .into_iter()
            .enumerate()
            .map(|(index, (pdf, pages))| {
                let folder = root.join(index.to_string());
                fs::create_dir(&folder)?;
                make_page_pictures(&storyboard.folder().join(&pdf), &Vec::from_iter(pages), &folder)?;
                Ok((pdf.to_string_lossy().into_owned(), folder))
            })
            .collect::<Result<_, Box<dyn Error>>>()?;
        Ok(Self { folders })
    }

    /// The page picture for `<PDF path>/<page>.png`, if it was made.
    fn file(&self, path: &str) -> Option<PathBuf> {
        let (pdf, name) = path.rsplit_once('/')?;
        let page = name.strip_suffix(".png")?.parse().ok()?;
        let folder = self.folders.get(pdf)?;
        Some(page_picture_path(folder, page)).filter(|file| file.is_file())
    }
}

/// An empty folder of this process's own in the system's temporary folder.
fn fresh_folder() -> std::io::Result<PathBuf> {
    let folder = std::env::temp_dir().join(format!("kinesmith-page-pictures-{}", process::id()));
    if folder.exists() {
        fs::remove_dir_all(&folder)?;
    }
    fs::create_dir_all(&folder)?;
    Ok(folder)
}

/// Each PDF the `pages` scenes show or compare against, as written, with every page shown of it.
fn pages_to_picture(storyboard: &Storyboard, files: &FilesOnDisk) -> BTreeMap<PathBuf, BTreeSet<NonZeroU32>> {
    storyboard
        .scenes()
        .iter()
        .filter_map(|scene| match &scene.kind {
            SceneKind::Pages(pages) => pages.file().map(|file| (pages, file)),
            _ => None,
        })
        .flat_map(|(pages, file)| {
            let shown: BTreeSet<_> = shown_pages(pages, storyboard, files, file)
                .into_iter()
                .filter_map(NonZeroU32::new)
                .collect();
            iter::once(file).chain(pages.before()).map(move |pdf| (pdf.clone(), shown.clone()))
        })
        .fold(BTreeMap::new(), |mut pdfs, (pdf, shown)| {
            pdfs.entry(pdf).or_insert_with(BTreeSet::new).extend(shown);
            pdfs
        })
}

/// `relative` joined to `folder`, if that is a file that stays inside `folder` once `..` and links are resolved.
fn file_inside(folder: &Path, relative: &str) -> Option<PathBuf> {
    let folder = folder.canonicalize().ok()?;
    let file = folder.join(relative).canonicalize().ok()?;
    (file.starts_with(&folder) && file.is_file()).then_some(file)
}

/// A server listening on a free port of `127.0.0.1`, with that port.
///
/// # Errors
/// Why the server could not start.
pub fn listen() -> Result<(Server, u16), Box<dyn Error + Send + Sync>> {
    let server = Server::http("127.0.0.1:0")?;
    let port = server.server_addr().to_ip().map_or(0, |address| address.port());
    Ok((server, port))
}

/// Answers each request to `server` from `site`, until the process is stopped.
pub fn serve(site: &Site, server: &Server) {
    server.incoming_requests().for_each(|request| answer(site, request));
}

fn answer(site: &Site, request: Request) {
    let path = request.url().split('?').next().unwrap_or_default().to_owned();
    let sent = match site.body(&path) {
        Some(Body::Document(json)) => request.respond(Response::from_string(json).with_header(content_type("json"))),
        Some(Body::File(file)) => match File::open(&file) {
            Ok(opened) => request.respond(Response::from_file(opened).with_header(content_type(extension(&file)))),
            Err(_) => request.respond(Response::empty(404)),
        },
        None => request.respond(Response::empty(404)),
    };
    if let Err(e) = sent {
        eprintln!("{path}: {e}");
    }
}

fn extension(file: &Path) -> &str {
    file.extension().and_then(|extension| extension.to_str()).unwrap_or_default()
}

/// The `Content-Type` for a file ending: browsers load a module script or a stylesheet only with its own type.
fn content_type(extension: &str) -> Header {
    let value = match extension {
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript",
        "css" => "text/css",
        "json" => "application/json",
        "png" => "image/png",
        "woff2" => "font/woff2",
        _ => "application/octet-stream",
    };
    Header::from_bytes("Content-Type", value).expect("a content type is a valid header")
}
