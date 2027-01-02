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

/// What a page asked for, and when it's to be looked at for more.
pub(crate) struct PageFiles {
    /// By the addresses the page calls them, which the browser knows: they aren't beside anything.
    files: ruin::PageFiles,
    /// The page may name files it didn't when it was last looked at.
    look: bool,
    /// The page changed since it was last looked at, at `looked` on its clock.
    changed: bool,
    looked: f64,
}

impl PageFiles {
    /// The files of `doc`, a page just made.
    pub(crate) fn new(doc: &ruin::Document) -> PageFiles {
        PageFiles {
            files: ruin::PageFiles::new("", doc),
            look: true,
            changed: false,
            looked: 0.0,
        }
    }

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
    /// Takes the file `src`, for whatever the page waits for it for. One it can't use is an error where it's named, as
    /// one that couldn't be had is.
    fn take_file(&mut self, src: &str, file: &File) {
        let files = &mut self.files.files;
        match file {
            File::Bytes(bytes) => files.give(&mut self.doc, src, Ok(bytes)),
            File::Image(image) => files.give_image(&mut self.doc, src, Arc::clone(image)),
            File::Missing(why) => files.give(&mut self.doc, src, Err(why.clone())),
        }
        // A sheet names images and fonts, an animation images, and a rule its next font once one fails.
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
        self.kept.retain(|src, _| page.files.files.paths().any(|p| p == src));
    }

    /// Gives `page` the files kept that it newly names, and notes the rest to be fetched.
    fn look(&mut self, page: &mut Page) {
        // What a file brings (a sheet's images, say) is looked for in turn. It ends: a page asks for a file once.
        while std::mem::take(&mut page.files.look) {
            for src in page.files.files.wanted(&mut page.doc) {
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
        if !page.files.files.waits_for(src) {
            return;
        }
        let file = match bytes {
            Ok(bytes) => decoded(bytes),
            Err(why) => File::Missing(why),
        };
        page.take_file(src, &file);
        self.kept.insert(src.to_string(), file);
    }
}

/// A file as it's kept: an image decoded, for pages to share, and anything else as it came. So is an image that needs more
/// than its pixels, for [`ruin::Document::load_image`] to read: an SVG file, drawn as shapes, and a texture of several
/// frames, which has a warning.
fn decoded(bytes: Vec<u8>) -> File {
    let svg = bytes.trim_ascii_start().starts_with(b"<") || bytes.starts_with(b"\xef\xbb\xbf");
    match (!svg).then(|| Image::decode(&bytes)) {
        Some(Ok(image)) if !image.is_animated() || image.animation().is_some() => File::Image(Arc::new(image)),
        _ => File::Bytes(bytes),
    }
}

#[cfg(test)]
pub(crate) mod tests;
