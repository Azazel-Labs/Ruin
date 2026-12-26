//! The files a page names (style sheets, animations, images and fonts), which come after it does: the page is shown at
//! once, says which files it wants ([`crate::Session::files_to_fetch`]), and takes each as the browser fetches it
//! ([`crate::Session::file_fetched`]). Until then an image isn't drawn and text is in its next font, as in a browser.
//!
//! A file's bytes say what it is, whatever its name: an image in any format [`ruin::Image::decode`] reads, KTX2 with a
//! GPU's blocks among them, so what a site serves can change without a change here.

use std::collections::HashMap;
use std::sync::Arc;

use ruin::image::Image;

use crate::Page;

/// The least time between two looks at which files a page names once something changed, in seconds: a look walks the
/// page, and what changes every frame rarely names a new file.
const LOOK_EVERY: f64 = 0.25;

/// What a page names a file for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Sheet,
    Animation,
    Image,
    Font,
}

/// A file a page asked for.
struct Asked {
    kind: Kind,
    src: String,
    /// It came, or couldn't be had.
    answered: bool,
}

/// What a page asked for, and what it's still to ask.
pub(crate) struct PageFiles {
    asked: Vec<Asked>,
    /// The style sheets that came, or why they couldn't: linked once all the page waits for are here, so they cascade
    /// in the page's order.
    sheets: Vec<(String, Result<String, String>)>,
    /// The page may name files it didn't when it was last looked at.
    look: bool,
    /// The page changed since it was last looked at, at `looked` on its clock.
    changed: bool,
    looked: f64,
}

impl Default for PageFiles {
    fn default() -> PageFiles {
        PageFiles {
            asked: Vec::new(),
            sheets: Vec::new(),
            look: true,
            changed: false,
            looked: 0.0,
        }
    }
}

impl PageFiles {
    /// The page changed, and may name more files: it's looked at again in a while (see [`LOOK_EVERY`]).
    pub(crate) fn page_changed(&mut self) {
        self.changed = true;
    }

    /// A frame at `time` on the page's clock.
    pub(crate) fn tick(&mut self, time: f64) {
        if self.changed && (time - self.looked).abs() >= LOOK_EVERY {
            self.changed = false;
            self.looked = time;
            self.look = true;
        }
    }
}

/// A fetched file, or why there's none, as pages take it.
pub(crate) enum File {
    Bytes(Vec<u8>),
    /// An image, decoded once for every page that shows it.
    Image(Arc<Image>),
    Missing(String),
}

impl Page {
    /// The files the page names that it hasn't asked for yet, each once.
    fn wanted_files(&mut self) -> Vec<String> {
        if !std::mem::take(&mut self.files.look) {
            return Vec::new();
        }
        let named = [
            (Kind::Sheet, self.doc.wanted_stylesheets()),
            (Kind::Animation, self.doc.wanted_animations()),
            (Kind::Image, self.doc.wanted_images()),
            (Kind::Font, self.doc.wanted_fonts()),
        ];
        let mut wanted: Vec<String> = Vec::new();
        for (kind, srcs) in named {
            for src in srcs {
                if self.files.asked.iter().any(|a| a.kind == kind && a.src == src) {
                    continue;
                }
                if !wanted.contains(&src) {
                    wanted.push(src.clone());
                }
                self.files.asked.push(Asked {
                    kind,
                    src,
                    answered: false,
                });
            }
        }
        // A sheet that's here already may be linked again.
        self.link_sheets();
        wanted
    }

    /// Whether the page asked for `src` as an image and waits for it.
    fn waits_for_image(&self, src: &str) -> bool {
        let mut asked = self.files.asked.iter();
        asked.any(|a| a.kind == Kind::Image && a.src == src && !a.answered)
    }

    /// Takes the file `src`, for whatever the page waits for it for. One it can't use is an error where it's named, as
    /// one that couldn't be had is.
    fn take_file(&mut self, src: &str, file: &File) {
        for i in 0..self.files.asked.len() {
            let asked = &mut self.files.asked[i];
            if asked.answered || asked.src != src {
                continue;
            }
            asked.answered = true;
            // A sheet names images and fonts, an animation images, and a rule its next font once one fails.
            self.files.look = true;
            let kind = asked.kind;
            let bytes = match file {
                File::Bytes(bytes) => Ok(&bytes[..]),
                File::Missing(why) => Err(why.clone()),
                File::Image(image) if kind == Kind::Image => {
                    self.doc.set_image(src, Arc::clone(image));
                    continue;
                }
                File::Image(_) => Err("it's an image".into()),
            };
            let text = |bytes| std::str::from_utf8(bytes).map_err(|_| "it isn't text".to_string());
            match kind {
                Kind::Sheet => {
                    let css = bytes.and_then(text).map(str::to_string);
                    self.files.sheets.push((src.to_string(), css));
                }
                Kind::Animation => {
                    let loaded = bytes.and_then(text).and_then(|json| self.doc.load_animation(src, json));
                    if let Err(why) = loaded {
                        self.doc.animation_failed(src, &why);
                    }
                }
                Kind::Image => {
                    let loaded = bytes.and_then(|b| self.doc.load_image(src, b).map_err(|e| e.to_string()));
                    if let Err(why) = loaded {
                        self.doc.image_failed(src, &why);
                    }
                }
                Kind::Font => {
                    if let Err(why) = bytes.and_then(|b| self.doc.load_font(src, b)) {
                        self.doc.font_failed(src, why);
                    }
                }
            }
        }
        self.link_sheets();
    }

    /// Links the style sheets the page waits for once every one is here.
    fn link_sheets(&mut self) {
        let sheets = &self.files.sheets;
        let wanted = self.doc.wanted_stylesheets();
        if wanted.is_empty() || !wanted.iter().all(|href| sheets.iter().any(|(s, _)| s == href)) {
            return;
        }
        self.doc.load_links_with(|href| {
            let (_, css) = sheets.iter().find(|(s, _)| s == href).expect("every sheet is here");
            css.clone().map(|css| (href.to_string(), css))
        });
        self.files.look = true;
    }
}

/// The files the page shown names, kept for the page loaded next, which is mostly the same one with its markup edited:
/// it has them from its first frame, and its images aren't decoded again.
#[derive(Default)]
pub(crate) struct SessionFiles {
    kept: HashMap<String, File>,
    /// Those to fetch that the browser hasn't been told of yet.
    fetch: Vec<String>,
}

impl SessionFiles {
    /// A page just loaded: gives it the files kept that it names, and lets the rest go.
    pub(crate) fn page_loaded(&mut self, page: &mut Page) {
        self.fetch.clear();
        self.look(page);
        self.kept
            .retain(|src, _| page.files.asked.iter().any(|a| a.src == *src));
    }

    /// Gives `page` the files kept that it newly names, and notes the rest to be fetched.
    fn look(&mut self, page: &mut Page) {
        // What a file brings (a sheet's images, say) is looked for in turn. It ends: a page asks for a file once.
        while page.files.look {
            for src in page.wanted_files() {
                match self.kept.get(&src) {
                    Some(file) => page.take_file(&src, file),
                    None => self.fetch.push(src),
                }
            }
        }
    }

    /// The files `page` newly names, for the browser to fetch.
    pub(crate) fn files_to_fetch(&mut self, page: &mut Page) -> Vec<String> {
        self.look(page);
        std::mem::take(&mut self.fetch)
    }

    /// Gives `page` the file `src`, or why it couldn't be had, and keeps it. One the page doesn't wait for (asked for
    /// by a page since gone) is dropped.
    pub(crate) fn fetched(&mut self, page: &mut Page, src: &str, bytes: Result<Vec<u8>, String>) {
        if !page.files.asked.iter().any(|a| a.src == src && !a.answered) {
            return;
        }
        let file = match bytes {
            Ok(bytes) if page.waits_for_image(src) => decoded(bytes),
            Ok(bytes) => File::Bytes(bytes),
            Err(why) => File::Missing(why),
        };
        page.take_file(src, &file);
        self.kept.insert(src.to_string(), file);
    }
}

/// An image file decoded, for pages to share. One that needs more than its pixels stays bytes for
/// [`ruin::Document::load_image`] to read: an SVG file, drawn as shapes, an animation, which has a warning, and what
/// isn't an image, which has an error.
fn decoded(bytes: Vec<u8>) -> File {
    let svg = bytes.trim_ascii_start().starts_with(b"<") || bytes.starts_with(b"\xef\xbb\xbf");
    match (!svg).then(|| Image::decode(&bytes)) {
        Some(Ok(image)) if !image.is_animated() => File::Image(Arc::new(image)),
        _ => File::Bytes(bytes),
    }
}

#[cfg(test)]
pub(crate) mod tests;
