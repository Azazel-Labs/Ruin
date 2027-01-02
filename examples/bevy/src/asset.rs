//! HTML files as Bevy assets, read with everything they link to.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use bevy::asset::io::Reader;
use bevy::asset::{AssetLoader, LoadContext};
use bevy::prelude::*;
use ruin::cook::{self, Cooked};
use ruin::{Document, PageFiles};

/// An HTML page and the style sheets, images, animations and fonts it links to: what [`crate::RuinPage::load`] takes.
///
/// Changing any of those files makes it anew, when Bevy watches its assets (its `file_watcher` feature), and the pages
/// that show it keep what the player did on them: scrolling, focus, what they typed.
#[derive(Asset, TypePath)]
pub struct RuinHtml {
    name: String,
    html: String,
    files: Files,
    /// What `ruin cook` made of it, when that's beside it.
    cooked: Option<Arc<Cooked>>,
    /// The document the loader made to find what the page links to, its images decoded: the first page made takes it.
    first: Mutex<Option<Document>>,
}

/// What's in each file the page links to, by its asset path, or why it couldn't be read.
type Files = HashMap<String, Result<Vec<u8>, String>>;

impl RuinHtml {
    /// A document of the page, with its files.
    pub fn document(&self) -> Document {
        let first = self.first.lock().ok().and_then(|mut d| d.take());
        first.unwrap_or_else(|| {
            let mut doc = crate::page::document(&self.name, &self.html, self.cooked.as_ref());
            PageFiles::new(&self.name, &doc).load(&mut doc, |path| {
                let file = self.files.get(path).cloned();
                file.unwrap_or_else(|| Err("it wasn't loaded with the page".to_owned()))
            });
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
        let cooked = cooked(context, &name).await;
        let mut doc = crate::page::document(&name, &html, cooked.as_ref());
        let mut linked = PageFiles::new(&name, &doc);
        let mut files = Files::default();
        // A style sheet names files of its own, and so on until there are no more.
        loop {
            let wanted = linked.wanted(&mut doc);
            if wanted.is_empty() {
                break;
            }
            for path in wanted {
                let bytes = read(context, &path).await;
                linked.give(&mut doc, &path, bytes.as_deref().map_err(String::clone));
                files.insert(path, bytes);
            }
        }

        report(&doc);
        Ok(RuinHtml {
            name,
            html,
            files,
            cooked,
            first: Mutex::new(Some(doc)),
        })
    }

    fn extensions(&self) -> &[&str] {
        &["html"]
    }
}

/// Reads the asset at `path`, from its source's root: a page's files are found beside it already.
async fn read(context: &mut LoadContext<'_>, path: &str) -> Result<Vec<u8>, String> {
    let from_root = match path.contains("://") {
        true => path.to_owned(),
        false => format!("/{}", path.trim_start_matches('/')),
    };
    let path = context
        .path()
        .resolve_embed_str(&from_root)
        .map_err(|e| e.to_string())?;
    context.read_asset_bytes(path).await.map_err(|e| e.to_string())
}

/// What `ruin cook` made of the page called `name`. Another build of Ruin's isn't used.
async fn cooked(context: &mut LoadContext<'_>, name: &str) -> Option<Arc<Cooked>> {
    // On the web each file that isn't there is a request, and an error in the browser's console.
    if cfg!(target_family = "wasm") {
        return None;
    }
    let bytes = read(context, &cook::beside(name)).await.ok()?;
    match Cooked::read(bytes) {
        Ok(cooked) => Some(Arc::new(cooked)),
        Err(why) => {
            warn!("{name} is parsed, though it's cooked: {why}. Run `ruin cook` again");
            None
        }
    }
}

/// Logs what's wrong with a page, as `ruin check` prints it.
pub(crate) fn report(doc: &Document) {
    let found = doc.diagnostics();
    if !found.is_empty() {
        warn!("{}", doc.render_diagnostics(&found));
    }
}
