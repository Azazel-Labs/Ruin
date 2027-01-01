//! Cooking a page that's open, for a game's build.

use super::*;
use crate::cook;

impl Document {
    /// Cooks the page, for a game's build: what parsing it and its style sheets gave, as bytes. Given to
    /// [`Document::from_cooked`] or [`PageFiles::open_cooked`] by the same build of Ruin ([`cook::BUILD`]), they open the
    /// page without parsing it.
    ///
    /// Load the page's files first, as the game will. Then its style sheets are cooked too, and its
    /// [diagnostics](Document::diagnostics) are all that opening it in the game would say, a missing picture's among them,
    /// for the build to report. The page is cooked as it was opened: what changed on it since isn't in it.
    ///
    /// ```
    /// use std::sync::Arc;
    /// use ruin::{PageFiles, cook::Cooked};
    /// # let read = |path: &str| match path {
    /// #     "ui/hud.html" => Ok(br#"<link rel="stylesheet" href="hud.css"><p id="score">0</p>"#.to_vec()),
    /// #     "ui/hud.css" => Ok(b"#score { font-size: 40px }".to_vec()),
    /// #     _ => Err("no such file".to_string()),
    /// # };
    ///
    /// // When the game is built.
    /// let (page, _) = PageFiles::open("ui/hud.html", read)?;
    /// assert!(page.diagnostics().is_empty());
    /// let bytes = page.cook();
    ///
    /// // In the game, with the page and its files as they are. They're parsed when another build of Ruin cooked them.
    /// let cooked = Cooked::read(bytes).ok().map(Arc::new);
    /// let (page, _) = PageFiles::open_cooked("ui/hud.html", cooked.as_ref(), read)?;
    /// # assert_eq!(cooked.unwrap().used(), (2, 2));
    /// # Ok::<(), String>(())
    /// ```
    pub fn cook(&self) -> Vec<u8> {
        profiling::scope!("ruin cook");
        let page = self.sources.get(self.page);
        let sheet = |address: &str| -> Result<String, String> {
            if let Some((_, source)) = self.imports.component_sources.iter().find(|(href, _)| href == address) {
                return Ok(self.sources.get(*source).text.to_string());
            }
            let at = |i: &SheetInfo| i.place.address().is_some_and(|a| &**a == address);
            let found = self.sheets.iter().zip(&self.sheet_info).find(|(_, info)| at(info));
            let (sheet, _) = found.ok_or("it isn't loaded")?;
            Ok(self.sources.get(sheet.source).text.to_string())
        };
        cook::page(&page.name, &page.text, sheet).bytes
    }

    /// Whether the page's markup was read from what was cooked of it ([`Document::from_cooked`]), rather than parsed.
    pub fn was_cooked(&self) -> bool {
        self.imports.was_cooked
    }
}
