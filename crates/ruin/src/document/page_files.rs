//! A page's files, read by the host in its own way: a game's packed files, an engine's assets, the web.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use crate::cook::Cooked;
#[cfg(all(feature = "window-software", feature = "derive"))]
use crate::document::Diagnostic;
use crate::document::Document;
use crate::document::data_address::{self, data_address};
use crate::paint::image::Image;

/// The files a page names, including component templates, style sheets, animations, images and fonts, for a host that reads files in
/// its own way: from an archive, through an engine's assets, over the web.
///
/// [`PageFiles::open`] opens a page with everything it links to from one function that reads a file. A host that reads
/// them in its own time asks what the page is waiting for with [`PageFiles::wanted`] and hands each over with
/// [`PageFiles::give`], in any order; the page can be shown meanwhile. Ask again until there's nothing, as a sheet
/// names images and fonts of its own, and again after a change to the page that may name a new file.
///
/// Files are found beside the page, wherever it is: a page at `ui/hud.html` that names `../fonts/a.ttf` asks for
/// `fonts/a.ttf`, and one at `res://ui/hud.html` for `res://fonts/a.ttf`.
///
/// ```
/// use std::collections::HashMap;
/// use ruin::PageFiles;
///
/// // A game's packed files.
/// let mut pack: HashMap<&str, &[u8]> = HashMap::new();
/// pack.insert("ui/hud.html", br#"<link rel="stylesheet" href="hud.css"><p id="score">0</p>"#);
/// pack.insert("ui/hud.css", b"#score { font-size: 40px }");
/// let read = |path: &str| pack.get(path).map(|f| f.to_vec()).ok_or("no such file".to_string());
///
/// let (doc, files) = PageFiles::open("ui/hud.html", read)?;
/// assert!(doc.diagnostics().is_empty());
/// assert!(files.paths().eq(["ui/hud.html", "ui/hud.css"]));
///
/// // While the game is made: open the page again when a file of it changed, and keep what the player did on it.
/// if files.changed(read) {
///     let (mut again, files) = PageFiles::open("ui/hud.html", read)?;
///     again.keep_state_from(&doc);
/// }
/// # Ok::<(), String>(())
/// ```
#[derive(Clone, Debug)]
pub struct PageFiles {
    /// The page's path.
    page: String,
    asked: Vec<Asked>,
    /// The style sheets that came, or why they couldn't, by what the page calls them: linked once all it waits for are
    /// here, so that they cascade in the page's order.
    sheets: Vec<(String, Result<String, String>)>,
    /// The page, and each file that came or couldn't be had, as it was.
    read: Vec<Read>,
}

/// What a page names a file for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Components,
    Sheet,
    Animation,
    Image,
    Font,
}

/// A file the page asked for.
#[derive(Clone, Debug)]
struct Asked {
    kind: Kind,
    /// What the page calls it.
    src: String,
    path: String,
    /// It came, or couldn't be had.
    answered: bool,
}

#[derive(Clone, Debug)]
struct Read {
    path: String,
    was: Was,
}

/// What a file was, to tell whether it's still that.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Was {
    /// Bytes with this hash.
    Bytes(u64),
    /// It couldn't be had.
    Missing,
    /// An image that came decoded.
    Decoded,
}

/// A file as it's given.
enum File<'a> {
    Bytes(&'a [u8]),
    Image(Arc<Image>),
}

impl PageFiles {
    /// The files of `doc`, just made of the page at `path`: beside it is where they're looked for.
    pub fn new(path: &str, doc: &Document) -> PageFiles {
        let page = Read {
            path: path.to_owned(),
            was: Was::of(doc.sources.get(doc.page).text.as_bytes()),
        };
        PageFiles {
            page: path.to_owned(),
            asked: Vec::new(),
            sheets: Vec::new(),
            read: vec![page],
        }
    }

    /// Opens the page at `path` with everything it links to, each file from `read`, which returns a file's bytes from
    /// its path or why it can't.
    ///
    /// # Errors
    ///
    /// When the page itself can't be read. Another file that can't is one of the page's
    /// [diagnostics](Document::diagnostics), where it's named.
    pub fn open(
        path: &str,
        read: impl FnMut(&str) -> Result<Vec<u8>, String>,
    ) -> Result<(Document, PageFiles), String> {
        PageFiles::open_cooked(path, None, read)
    }

    /// [`PageFiles::open`], reading what `cooked` has of the page rather than parse it ([`Document::from_cooked`]).
    ///
    /// # Errors
    ///
    /// As [`PageFiles::open`]'s.
    pub fn open_cooked(
        path: &str,
        cooked: Option<&Arc<Cooked>>,
        mut read: impl FnMut(&str) -> Result<Vec<u8>, String>,
    ) -> Result<(Document, PageFiles), String> {
        let html = String::from_utf8(read(path)?).map_err(|_| NOT_TEXT.to_owned())?;
        let mut doc = Document::from_cooked(path, &html, cooked);
        let mut files = PageFiles::new(path, &doc);
        files.load(&mut doc, read);
        Ok((doc, files))
    }

    /// Reads all that `doc` is waiting for from `read`, and what those name in turn: after it's made, or after a change
    /// that may name a new file.
    pub fn load(&mut self, doc: &mut Document, mut read: impl FnMut(&str) -> Result<Vec<u8>, String>) {
        // It ends: a file is asked for once.
        loop {
            let wanted = self.wanted(doc);
            if wanted.is_empty() {
                return;
            }
            for path in wanted {
                match read(&path) {
                    Ok(bytes) => self.give(doc, &path, Ok(&bytes)),
                    Err(why) => self.give(doc, &path, Err(why)),
                }
            }
        }
    }

    /// The paths of the files that `doc` names and hasn't asked for yet, each once. Each is to be answered with
    /// [`PageFiles::give`]. It looks over the page, so ask after something changed, not every frame.
    pub fn wanted(&mut self, doc: &mut Document) -> Vec<String> {
        // A sheet that's here already may be linked again.
        self.link_sheets(doc);
        let named = [
            (Kind::Components, doc.wanted_components()),
            (Kind::Sheet, doc.wanted_stylesheets()),
            (Kind::Animation, doc.wanted_animations()),
            (Kind::Image, doc.wanted_images()),
            (Kind::Font, doc.wanted_fonts()),
        ];
        let mut wanted: Vec<String> = Vec::new();
        let mut written: Vec<String> = Vec::new();
        for (kind, srcs) in named {
            for src in srcs {
                if self.asked.iter().any(|a| a.kind == kind && a.src == src) {
                    continue;
                }
                let (path, list) = match data_address::is(&src) {
                    true => (src.clone(), &mut written),
                    false => (beside(&self.page, &src), &mut wanted),
                };
                if !list.contains(&path) {
                    list.push(path.clone());
                }
                self.asked.push(Asked {
                    kind,
                    src,
                    path,
                    answered: false,
                });
            }
        }
        // What's written into the page is read here, and may name files in turn.
        for address in &written {
            match data_address(address) {
                Some(Ok(bytes)) => self.give(doc, address, Ok(&bytes)),
                Some(Err(why)) => self.give(doc, address, Err(why)),
                None => {}
            }
        }
        if !written.is_empty() {
            for path in self.wanted(doc) {
                if !wanted.contains(&path) {
                    wanted.push(path);
                }
            }
        }
        wanted
    }

    /// Whether the page asked for the file at `path` and it wasn't given yet.
    pub fn waits_for(&self, path: &str) -> bool {
        self.asked.iter().any(|a| a.path == path && !a.answered)
    }

    /// Gives `doc` the file at `path`, or why it couldn't be had, for all that the page waits for it for. One it can't
    /// have or use is one of its diagnostics, where it names it. A file it doesn't wait for changes nothing.
    pub fn give(&mut self, doc: &mut Document, path: &str, bytes: Result<&[u8], String>) {
        self.take(doc, path, bytes.map(File::Bytes));
    }

    /// Gives `doc` the image at `path`, as [`PageFiles::give`] does, already decoded: several pages can share it.
    /// [`PageFiles::changed`] can't tell when its file changes.
    pub fn give_image(&mut self, doc: &mut Document, path: &str, image: Arc<Image>) {
        self.take(doc, path, Ok(File::Image(image)));
    }

    /// The page, then the files that it asked for and that were given or couldn't be had: what to watch to open it again
    /// when one changes.
    pub fn paths(&self) -> impl Iterator<Item = &str> {
        self.read.iter().map(|r| &*r.path)
    }

    /// The page, component files and style sheets of [`PageFiles::paths`], often changed together.
    pub fn texts(&self) -> impl Iterator<Item = &str> {
        self.paths().enumerate().filter_map(|(i, path)| {
            let sheet = |a: &Asked| matches!(a.kind, Kind::Sheet | Kind::Components) && a.path == path;
            (i == 0 || self.asked.iter().any(sheet)).then_some(path)
        })
    }

    /// Whether any of the page's files changed since it was given, for a host to open the page again. `read` is as
    /// [`PageFiles::open`]'s, and reads every file: a host that can tell when a file was changed asks that of
    /// [`PageFiles::paths`] instead.
    pub fn changed(&self, mut read: impl FnMut(&str) -> Result<Vec<u8>, String>) -> bool {
        self.paths().any(|p| read(p).is_ok_and(|bytes| self.differs(p, &bytes)))
    }

    /// Whether `bytes` aren't what the page's file at `path` had when it was given. A file that's empty now isn't said to
    /// be: an editor that's writing it may leave it so for a moment.
    pub fn differs(&self, path: &str, bytes: &[u8]) -> bool {
        let read = self.read.iter().find(|r| r.path == path);
        !bytes.is_empty() && read.is_some_and(|r| r.was != Was::Decoded && r.was != Was::of(bytes))
    }

    fn take(&mut self, doc: &mut Document, path: &str, file: Result<File<'_>, String>) {
        let mut taken = false;
        for asked in &mut self.asked {
            if asked.answered || asked.path != path {
                continue;
            }
            (asked.answered, taken) = (true, true);
            let src = &*asked.src;
            let bytes = match &file {
                Ok(File::Bytes(bytes)) => Ok(*bytes),
                Ok(File::Image(image)) if asked.kind == Kind::Image => {
                    doc.set_image(src, Arc::clone(image));
                    continue;
                }
                Ok(File::Image(_)) => Err("it's an image".to_owned()),
                Err(why) => Err(why.clone()),
            };
            let text = |bytes| std::str::from_utf8(bytes).map_err(|_| NOT_TEXT.to_owned());
            match asked.kind {
                Kind::Components => {
                    let file = bytes.and_then(text).map(|s| (path.to_owned(), s.to_owned()));
                    doc.component_file(src, file);
                }
                Kind::Sheet => {
                    let css = bytes.and_then(text).map(str::to_owned);
                    self.sheets.push((src.to_owned(), css));
                }
                Kind::Animation => {
                    let loaded = bytes.and_then(text).and_then(|json| doc.load_animation(src, json));
                    if let Err(why) = loaded {
                        doc.animation_failed(src, &why);
                    }
                }
                Kind::Image => {
                    let loaded = bytes.and_then(|b| doc.load_image(src, b).map_err(|e| e.to_string()));
                    if let Err(why) = loaded {
                        doc.image_failed(src, &why);
                    }
                }
                Kind::Font => {
                    if let Err(why) = bytes.and_then(|b| doc.load_font(src, b)) {
                        doc.font_failed(src, why);
                    }
                }
            }
        }
        if !taken {
            return;
        }
        let was = match &file {
            Ok(File::Bytes(bytes)) => Was::of(bytes),
            Ok(File::Image(_)) => Was::Decoded,
            Err(_) => Was::Missing,
        };
        match self.read.iter_mut().find(|r| r.path == path) {
            Some(read) => read.was = was,
            // No file to watch.
            None if data_address::is(path) => {}
            None => self.read.push(Read {
                path: path.to_owned(),
                was,
            }),
        }
        self.link_sheets(doc);
    }

    /// Links the style sheets the page waits for once every one is here.
    fn link_sheets(&mut self, doc: &mut Document) {
        // Again for what those import: each time round links or imports some, and a page has only so many.
        loop {
            let wanted = doc.wanted_stylesheets();
            let here = |href: &String| self.sheets.iter().any(|(s, _)| s == href);
            if wanted.is_empty() || !wanted.iter().all(here) {
                return;
            }
            doc.load_wanted(|href| {
                let (_, css) = self
                    .sheets
                    .iter()
                    .find(|(s, _)| s == href)
                    .expect("every sheet is here");
                css.clone().map(|css| (beside(&self.page, href), css))
            });
        }
    }
}

const NOT_TEXT: &str = "it isn't UTF-8 text";

impl Was {
    fn of(bytes: &[u8]) -> Was {
        let mut hasher = DefaultHasher::new();
        bytes.hash(&mut hasher);
        Was::Bytes(hasher.finish())
    }
}

/// Reads the files that a page opened from disk names after it was opened, such as the picture of a bound
/// `src="{{item.icon}}"`.
#[cfg(all(feature = "window-software", feature = "derive"))]
pub(crate) struct Later(PageFiles);

#[cfg(all(feature = "window-software", feature = "derive"))]
impl Later {
    /// For `doc`, which [`Document::open`] has just opened.
    pub(crate) fn new(doc: &mut Document) -> Later {
        let mut files = PageFiles::new(&doc.sources.get(doc.page).name.clone(), doc);
        // What `open` couldn't read, it said.
        files.wanted(doc);
        Later(files)
    }

    /// Reads those that edits named since the last time, from the page's folder and those in it, and returns what's wrong
    /// with them.
    pub(crate) fn load(&mut self, doc: &mut Document) -> Vec<Diagnostic> {
        if !std::mem::take(&mut doc.named_file) {
            return Vec::new();
        }
        let known = doc.parse_diagnostics.len();
        let folder = beside(&self.0.page, "-").trim_end_matches('-').to_owned();
        self.0.load(doc, |path| {
            if !is_in(&folder, path) {
                return Err("only files in the page's folder, or one in that, are read once the page is open".into());
            }
            std::fs::read(path).map_err(|e| e.to_string())
        });
        doc.parse_diagnostics[known..].to_vec()
    }
}

/// Whether `path`, from [`beside`], is of a file in `folder` or a folder in it. `folder` ends with its `/`, if it has one.
#[cfg(all(feature = "window-software", feature = "derive"))]
fn is_in(folder: &str, path: &str) -> bool {
    path.strip_prefix(folder).is_some_and(|rest| {
        // Windows leaves out dots and spaces at the end of a name.
        let plain = |part: &str| !part.trim_matches(['.', ' ']).is_empty();
        !rest.contains(':') && rest.split(['/', '\\']).all(plain)
    })
}

/// The path of the file that the page at `page` calls `address`.
fn beside(page: &str, address: &str) -> String {
    // `https:`, `res:` or `data:`; one letter is a drive.
    let scheme = address.split_once(':').is_some_and(|(name, _)| {
        !name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"+.-".contains(&b))
    });
    if scheme || address.starts_with('/') {
        return address.to_owned();
    }
    let mut parts: Vec<&str> = page.split(['/', '\\']).collect();
    parts.pop();
    for part in address.split('/') {
        match part {
            "." | "" => {}
            ".." if parts.last().is_some_and(|p| !matches!(*p, ".." | "." | "")) => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    parts.join("/")
}

#[cfg(test)]
mod tests;
