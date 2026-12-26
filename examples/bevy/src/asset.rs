//! HTML files as Bevy assets, read with everything they link to.

use std::collections::HashMap;
use std::sync::Mutex;

use bevy::asset::io::Reader;
use bevy::asset::{AssetLoader, LoadContext};
use bevy::prelude::*;
use ruin::Document;

/// An HTML page and the style sheets, images, animations and fonts it links to: what [`crate::RuinPage::load`] takes.
///
/// Changing any of those files makes it anew, when Bevy watches its assets (its `file_watcher` feature), and the pages
/// that show it keep what the player did on them: scrolling, focus, what they typed.
#[derive(Asset, TypePath)]
pub struct RuinHtml {
    name: String,
    html: String,
    files: Files,
    /// The document the loader made to find what the page links to, its images decoded: the first page made takes it.
    first: Mutex<Option<Document>>,
}

/// A file's contents by the address the page names it with, or why it couldn't be read.
type Read<T> = HashMap<String, Result<T, String>>;

#[derive(Default)]
struct Files {
    sheets: Read<(String, String)>,
    animations: Read<String>,
    images: Read<Vec<u8>>,
    fonts: Read<Vec<u8>>,
}

fn found<T: Clone>(files: &Read<T>, address: &str) -> Result<T, String> {
    files
        .get(address)
        .cloned()
        .unwrap_or_else(|| Err("it wasn't loaded with the page".to_owned()))
}

impl RuinHtml {
    /// A document of the page, with its files.
    pub fn document(&self) -> Document {
        let first = self.first.lock().ok().and_then(|mut d| d.take());
        first.unwrap_or_else(|| {
            let mut doc = crate::page::document(&self.name, &self.html);
            doc.load_links_with(|href| found(&self.files.sheets, href));
            doc.load_animations_with(|src| found(&self.files.animations, src));
            doc.load_images_with(|src| found(&self.files.images, src));
            doc.load_fonts_with(|src| found(&self.files.fonts, src));
            doc
        })
    }
}

/// Loads `.html` files as [`RuinHtml`].
#[derive(Default, TypePath)]
pub struct RuinHtmlLoader;

impl AssetLoader for RuinHtmlLoader {
    type Asset = RuinHtml;
    type Settings = ();
    type Error = BevyError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &(),
        context: &mut LoadContext<'_>,
    ) -> Result<RuinHtml, BevyError> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        let html = String::from_utf8(bytes)?;
        let name = context.path().to_string();
        let mut files = Files::default();
        let mut doc = crate::page::document(&name, &html);

        for href in doc.wanted_stylesheets() {
            let sheet = read_text(context, &href).await.map(|css| (near(context, &href), css));
            files.sheets.insert(href, sheet);
        }
        doc.load_links_with(|href| found(&files.sheets, href));

        for src in animations(&doc) {
            let json = read_text(context, &src).await;
            files.animations.insert(src, json);
        }
        doc.load_animations_with(|src| found(&files.animations, src));

        // After the animations, which name image files too.
        for src in doc.wanted_images() {
            let image = read(context, &src).await;
            files.images.insert(src, image);
        }
        doc.load_images_with(|src| found(&files.images, src));

        // A font file that can't be read makes the next one of its rule wanted.
        loop {
            let wanted = doc.wanted_fonts();
            if wanted.is_empty() {
                break;
            }
            for src in wanted {
                let font = read(context, &src).await;
                let loaded = font.clone().and_then(|bytes| doc.load_font(&src, &bytes));
                if let Err(why) = loaded {
                    doc.font_failed(&src, why);
                }
                files.fonts.insert(src, font);
            }
        }

        report(&doc);
        Ok(RuinHtml {
            name,
            html,
            files,
            first: Mutex::new(Some(doc)),
        })
    }

    fn extensions(&self) -> &[&str] {
        &["html"]
    }
}

/// The animation files the page's `lottie` elements play.
fn animations(doc: &Document) -> Vec<String> {
    let mut srcs: Vec<String> = Vec::new();
    for node in doc.tree().descendants(doc.tree().root()) {
        let lottie = doc
            .tree()
            .element(node)
            .is_some_and(|e| doc.atoms().name(e.tag) == "lottie");
        if let Some(src) = doc.attr(node, "src").filter(|_| lottie)
            && !srcs.iter().any(|s| s == src)
        {
            srcs.push(src.to_owned());
        }
    }
    srcs
}

/// The asset path of `address`, as the page at `context`'s path names it.
fn near(context: &LoadContext<'_>, address: &str) -> String {
    match context.path().resolve_embed_str(address) {
        Ok(path) => path.to_string(),
        Err(_) => address.to_owned(),
    }
}

async fn read(context: &mut LoadContext<'_>, address: &str) -> Result<Vec<u8>, String> {
    let path = context.path().resolve_embed_str(address).map_err(|e| e.to_string())?;
    context.read_asset_bytes(path).await.map_err(|e| e.to_string())
}

async fn read_text(context: &mut LoadContext<'_>, address: &str) -> Result<String, String> {
    String::from_utf8(read(context, address).await?).map_err(|_| "it isn't UTF-8".to_owned())
}

/// Logs what's wrong with a page, as `ruin check` prints it.
pub(crate) fn report(doc: &Document) {
    let found = doc.diagnostics();
    if !found.is_empty() {
        warn!("{}", doc.render_diagnostics(&found));
    }
}
