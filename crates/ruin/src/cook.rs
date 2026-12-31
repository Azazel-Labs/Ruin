//! Pages cooked ahead of time: what parsing a page and its style sheets gives, kept as bytes, so that opening the page
//! doesn't parse it.
//!
//! A game's build does it. Ruin's plugins for Unreal, Unity and Godot do on their own when the game is packaged. For
//! others there's [`folder`] (the command `ruin cook` runs it), which puts `menu.html.cooked` beside each `menu.html`, where
//! [`Document::open`] finds it; [`Document::cook`], which gives the bytes to keep as you like; and the macro `ruin::page!`, for
//! a page that's in the program.
//!
//! The page looks the same either way, and its text stays the truth: what's cooked is read only for that very text, and by
//! the very build of Ruin that cooked it ([`BUILD`]). Anything else is parsed. So a page can change while it's made, and a fix
//! to Ruin's parser leaves nothing old in use. Nothing is ever cooked by itself while a program runs.

use ruin_css::sort::Sort as _;
use std::io;
use std::path::{Path, PathBuf};

#[doc(hidden)]
pub use ruin_css::cook::own;
pub use ruin_css::cook::{BUILD, Cooked, NotCooked, Page, beside, page};

use crate::{Document, Severity};

/// A page that [`folder`] cooked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CookedFile {
    pub page: PathBuf,
    /// What it was cooked to.
    pub cooked: PathBuf,
    /// Its problems and its files', each with its file and line as `ruin check` prints it, or nothing.
    pub problems: String,
    /// Whether any of them is an error.
    pub has_errors: bool,
}

/// Cooks every page (`.html`) in `from`, a folder with those in it or one page. Each goes into `to`, a folder, under the
/// path it has in `from`, or beside the page without one. A page with problems is cooked all the same.
///
/// A game's build script can do it, for pages that go along as files:
///
/// ```no_run
/// // build.rs, with ruin among the build-dependencies.
/// println!("cargo::rerun-if-changed=assets/ui");
/// for page in ruin::cook::folder("assets/ui", None)? {
///     for line in page.problems.lines() {
///         println!("cargo::warning={line}");
///     }
/// }
/// # Ok::<(), std::io::Error>(())
/// ```
///
/// # Errors
///
/// When a folder or a page can't be read, or what's cooked can't be written.
pub fn folder(from: impl AsRef<Path>, to: Option<&Path>) -> io::Result<Vec<CookedFile>> {
    let from = from.as_ref();
    let mut pages = Vec::new();
    let root = if from.is_dir() {
        find(from, &mut pages)?;
        from
    } else {
        pages.push(from.to_owned());
        from.parent().unwrap_or(Path::new(""))
    };
    pages.order();
    let cook = |page: PathBuf| {
        let doc = Document::open(&page)?;
        let mut cooked = match to {
            Some(to) => to.join(page.strip_prefix(root).unwrap_or(&page)),
            None => page.clone(),
        }
        .into_os_string();
        cooked.push(".cooked");
        let cooked = PathBuf::from(cooked);
        if let Some(dir) = cooked.parent().filter(|_| to.is_some()) {
            std::fs::create_dir_all(dir)?;
        }
        let bytes = doc.cook();
        // The same again isn't written, so that what watches the folder sees nothing.
        if !std::fs::read(&cooked).is_ok_and(|was| was == bytes) {
            std::fs::write(&cooked, bytes)?;
        }
        let found = doc.diagnostics();
        Ok(CookedFile {
            page,
            cooked,
            problems: if found.is_empty() {
                String::new()
            } else {
                doc.render_diagnostics(&found)
            },
            has_errors: found.iter().any(|d| d.severity == Severity::Error),
        })
    };
    pages.into_iter().map(cook).collect()
}

/// The page that `ruin::page!` put in the program, with its style sheets by the addresses it calls them.
#[cfg(feature = "components")]
#[doc(hidden)]
pub fn embedded(name: &str, html: &'static str, sheets: &[(&str, &'static str)], cooked: &'static [u8]) -> Document {
    let cooked = Cooked::read(cooked).ok().map(std::sync::Arc::new);
    let mut doc = Document::from_cooked(name, html, cooked.as_ref());
    doc.load_links_with(|href| {
        let sheet = sheets.iter().find(|(address, _)| *address == href);
        let (_, css) = sheet.ok_or("it isn't in the program")?;
        Ok((href.to_owned(), (*css).to_owned()))
    });
    doc
}

fn find(dir: &Path, pages: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            find(&path, pages)?;
        } else if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("html")) {
            pages.push(path);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_of_pages_is_cooked_and_opened_from_that() {
        let dir = std::env::temp_dir().join(format!("ruin-cook-{}", std::process::id()));
        let page = dir.join("ui/shop.html");
        std::fs::create_dir_all(dir.join("ui")).unwrap();
        std::fs::write(&page, "<link rel=stylesheet href=../all.css>\n<p>Shop</p>").unwrap();
        std::fs::write(dir.join("all.css"), "p { width: 40px;\n heigth: 1px }").unwrap();
        assert!(!Document::open(&page).unwrap().was_cooked());

        let made = folder(&dir, None).unwrap();
        assert_eq!((made.len(), made[0].has_errors), (1, true));
        assert_eq!(made[0].cooked, dir.join("ui/shop.html.cooked"));
        assert!(made[0].problems.contains("all.css:2:2"), "{}", made[0].problems);
        assert!(Document::open(&page).unwrap().was_cooked());

        let out = dir.join("out");
        let away = folder(&dir, Some(&out)).unwrap();
        assert_eq!(away[0].cooked, out.join("ui/shop.html.cooked"));
        assert_eq!(
            std::fs::read(&away[0].cooked).unwrap(),
            std::fs::read(&made[0].cooked).unwrap()
        );

        std::fs::write(&page, "<p>Sold out</p>").unwrap();
        assert!(!Document::open(&page).unwrap().was_cooked(), "it changed since");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
