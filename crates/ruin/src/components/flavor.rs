//! Flavors: style sheets that set the theme's tokens again (its colors, type, sizes and radii), and a few rules
//! where a token isn't enough, so switching a page's look is swapping one style sheet.

use crate::document::Document;

use crate::components::{THEME_NAME, THEME_SHEET};
use crate::style::CompiledSheet;

/// The name [`set_flavor`] adds a flavor's style sheet under, after [`THEME`](crate::components::THEME).
pub const FLAVOR_NAME: &str = "ruin-flavor";

/// A look for the components: a style sheet over [`THEME`](crate::components::THEME), set with [`set_flavor`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Flavor {
    /// The theme as it is: dark, rounded, with quick hover transitions. For overlays and demos.
    #[default]
    Base,
    /// Dark and dense, for game editors and tools: neutral grays that leave a scene's colors alone, small type,
    /// 20 px rows, square corners, subtle borders, one blue accent and no transitions.
    Editor,
    /// [`Flavor::Editor`] on light grays.
    EditorLight,
    /// Light and roomy, for desktop apps: larger type, 32 px rows, soft corners, thicker focus rings.
    App,
    /// [`Flavor::App`] on dark blue-grays.
    AppDark,
    /// A game's menus and overlays: a see-through page, translucent panels, large bold type, 40 px rows for a
    /// controller's focus, and a thick amber focus ring.
    Hud,
}

impl Flavor {
    /// Every flavor, in the order a switcher lists them.
    pub const ALL: [Flavor; 6] = [
        Flavor::Base,
        Flavor::Editor,
        Flavor::EditorLight,
        Flavor::App,
        Flavor::AppDark,
        Flavor::Hud,
    ];

    /// Its name, as a switcher shows it and [`Flavor::from_name`] reads it: `base`, `editor`, `editor-light`,
    /// `app`, `app-dark` or `hud`.
    pub fn name(self) -> &'static str {
        match self {
            Flavor::Base => "base",
            Flavor::Editor => "editor",
            Flavor::EditorLight => "editor-light",
            Flavor::App => "app",
            Flavor::AppDark => "app-dark",
            Flavor::Hud => "hud",
        }
    }

    /// The flavor named `name`.
    pub fn from_name(name: &str) -> Option<Flavor> {
        Flavor::ALL.into_iter().find(|f| f.name() == name)
    }

    /// Its style sheet: empty for [`Flavor::Base`], whose tokens are [`THEME`](crate::components::THEME)'s own.
    pub fn css(self) -> &'static str {
        self.sheet().text()
    }

    /// [`Flavor::css`] as it was parsed when Ruin was compiled.
    fn sheet(self) -> &'static CompiledSheet {
        match self {
            Flavor::Base => crate::css!(""),
            Flavor::Editor => crate::include_css!("flavors/editor.css"),
            Flavor::EditorLight => crate::include_css!("flavors/editor-light.css"),
            Flavor::App => crate::include_css!("flavors/app.css"),
            Flavor::AppDark => crate::include_css!("flavors/app-dark.css"),
            Flavor::Hud => crate::include_css!("flavors/hud.css"),
        }
    }

    /// Whether its text is light on dark.
    pub fn is_dark(self) -> bool {
        !matches!(self, Flavor::EditorLight | Flavor::App)
    }
}

/// Gives the page's components `flavor`'s look: its style sheet, under [`FLAVOR_NAME`], replacing the last
/// flavor's. [`THEME`](crate::components::THEME) is added first if the page doesn't have it yet, so the flavor comes
/// after it and wins.
pub fn set_flavor(doc: &mut Document, flavor: Flavor) {
    if !doc.has_stylesheet(THEME_NAME) {
        doc.set_stylesheet(THEME_NAME, THEME_SHEET);
    }
    doc.set_stylesheet(FLAVOR_NAME, flavor.sheet());
}
