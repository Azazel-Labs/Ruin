//! Ruin's components: the markup of a button, a checkbox, a slider, a window and the rest, and the default theme
//! that styles them, shared by every way of building a page.
//!
//! A component is a plain element with an `ru-` class (`ru-button`, `ru-window`, `ru-slider`...) and parts at
//! known places in it: where its label's text goes, where its children go, what moves with its value. `ruin::im`
//! builds its widgets from them, a widget toolkit builds its own from them, and a page can write the same markup
//! by hand, so one theme ([`THEME`]) styles all three, and one rule of the page's restyles them all.
//!
//! ```
//! use ruin::components::{BUTTON, Kit};
//! use ruin::document::Document;
//!
//! let mut doc = Document::from_html("app.html", "<body><div id=ui></div></body>");
//! let ui = doc.element_by_id("ui").unwrap();
//! let mut kit = Kit::new(&mut doc, ui).unwrap();
//! let save = kit.insert(&mut doc, ui, None, &BUTTON).unwrap();
//! doc.set_text(save.label.unwrap(), "Save");
//! ```
//!
//! # Styles
//!
//! The theme is dark, with rounded corners and quick hover transitions. Its colors are custom properties on the
//! element with [`ROOT_CLASS`] (`--ru-accent`, `--ru-panel` and the rest), so a page recolors every component
//! inside by setting them there. States are classes the builder turns on: `on` for a checked checkbox or radio,
//! `open` for an open section. [`set_flavor`] puts another [`Flavor`] over it, some of them light.

use crate::document::{Document, EditError, NodeId, Template};

mod behavior;
#[cfg(feature = "browser")]
pub mod browser;
mod captions;
mod color;
// The menus need some of it without a front end.
#[cfg_attr(not(any(feature = "im", feature = "widgets")), allow(dead_code))]
pub(crate) mod combo;
mod controls;
#[cfg(any(feature = "im", feature = "widgets"))]
mod countdown;
pub mod dock;
mod flavor;
pub mod icons;
mod lists;
pub mod menu;
#[cfg(any(feature = "im", feature = "widgets"))]
mod modal;
mod place;
mod props;
mod resize;
#[cfg_attr(not(any(feature = "im", feature = "widgets")), allow(dead_code))]
pub(crate) mod slider;
mod spin;
#[cfg(test)]
mod spin_tests;
mod toasts;

pub use behavior::{
    DRAG_THRESHOLD, DragSpec, FLYOUT_HOVER_FRAMES, FLYOUT_LEAVE_FRAMES, FLYOUT_SLIDE_FRAMES, Level, MIN_PANE,
    SEARCH_FROM, TOOLTIP_FRAMES, TreeMove, TreeRow, contains_folded, split_fraction, split_percent, tree_key,
};
pub use captions::{Caption, CaptionId, CaptionSize, Captions};
#[cfg(any(feature = "im", feature = "widgets"))]
pub(crate) use captions::{CaptionsDrawn, write_caption};
pub use color::{
    Hex, hsv_kept, hsv_of, parse_hex, rgb_of, write_alpha_fill, write_chip, write_css, write_hex, write_square_style,
    write_square_thumb, write_strip_thumb,
};
pub use controls::*;
pub use flavor::{FLAVOR_NAME, Flavor, set_flavor};
pub use lists::{
    Column, MIN_COLUMN, Sort, column_width, list_key, select_click, write_cell_style, write_column_widths,
};
#[cfg(any(feature = "im", feature = "widgets"))]
pub(crate) use modal::{name_modal, show_modal};
pub use place::{PopupSide, place_popup, set_icon};
#[cfg(feature = "im")]
pub(crate) use props::NO_MATCH;
#[cfg(any(feature = "im", feature = "widgets"))]
pub(crate) use props::disable_controls;
#[cfg(feature = "widgets")]
pub(crate) use props::props_gutter;
pub use props::{PropsView, filter_props, props_split, stripe_props, write_props_style};
pub use resize::{Edge, resize_rect};
pub use spin::{SpinControl, SpinSpec};
pub use toasts::{TOAST_SECONDS, Toast, ToastId, Toasts};
#[cfg(any(feature = "im", feature = "widgets"))]
pub(crate) use toasts::{ToastClock, write_toast};

/// The default theme: dark, with rounded corners and quick hover transitions. [`Kit::new`] adds it to the page as
/// the style sheet named [`THEME_NAME`]; replace it with [`Document::set_stylesheet`] under that name.
pub const THEME: &str = include_str!("theme.css");

/// The name [`Kit::new`] adds [`THEME`] under.
pub const THEME_NAME: &str = "ruin-components";

/// The class of the element components are put in: it holds the theme's colors and font.
pub const ROOT_CLASS: &str = "ru-root";

/// The page's `<body>`, made if there isn't one: where a UI that is the whole page goes. With [`ROOT_CLASS`] on
/// it, [`THEME`] fills the view with it, in the theme's colors.
pub fn body(doc: &mut Document) -> NodeId {
    if let Some(b) = doc.body() {
        return b;
    }
    let root = doc.tree().root();
    let html = doc.tree().children(root).find(|&n| doc.tree().element(n).is_some());
    doc.create_element(html.unwrap_or(root), None, "body", &[])
        .expect("a body goes in any page");
    doc.body().expect("a body was just made")
}

/// A component: its markup, one element and what's in it, and where its parts are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Component {
    /// What it's called, as `ruin spec` and diagnostics name it.
    pub name: &'static str,
    /// Its markup. Text a builder replaces is `_`.
    pub markup: &'static str,
    pub parts: Parts,
}

/// Where a component's parts are, each as the child indices from its element down (empty: the element itself).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Parts {
    /// The text node its label is drawn with.
    pub label: Option<&'static [u8]>,
    /// The element its children go in (a container's), or its text field.
    pub body: Option<&'static [u8]>,
    /// The text node its value is drawn with.
    pub value: Option<&'static [u8]>,
    /// What draws its amount: a slider's or progress bar's fill, a plot's line.
    pub fill: Option<&'static [u8]>,
    /// What moves with a slider's value.
    pub rail: Option<&'static [u8]>,
    /// The part a press on is the component's to act on: a slider's track, a window's title bar, a collapsing
    /// section's header.
    pub handle: Option<&'static [u8]>,
    /// Its icon: a tool's or a tree row's glyph, a vector field's axis color.
    pub icon: Option<&'static [u8]>,
}

const SELF: &[u8] = &[];
pub(crate) const NONE: Parts = Parts {
    label: None,
    body: None,
    value: None,
    fill: None,
    rail: None,
    handle: None,
    icon: None,
};

/// A paragraph of text.
pub const TEXT: Component = Component {
    name: "text",
    markup: r#"<p class="ru-text">_</p>"#,
    parts: Parts {
        label: Some(&[0]),
        ..NONE
    },
};

/// A button.
pub const BUTTON: Component = Component {
    name: "button",
    markup: r#"<button class="ru-button">_</button>"#,
    parts: Parts {
        label: Some(&[0]),
        ..NONE
    },
};

/// A checkbox: a button with a box, checked with the class `on`.
pub const CHECKBOX: Component = Component {
    name: "checkbox",
    markup: r#"<button class="ru-check"><span class="ru-box"></span><span class="ru-label">_</span></button>"#,
    parts: Parts {
        label: Some(&[1, 0]),
        ..NONE
    },
};

/// A radio button: a button with a round box, chosen with the class `on`.
pub const RADIO: Component = Component {
    name: "radio",
    markup: r#"<button class="ru-radio"><span class="ru-box"></span><span class="ru-label">_</span></button>"#,
    parts: Parts {
        label: Some(&[1, 0]),
        ..NONE
    },
};

/// A slider: a track with a fill and a knob on a rail, each moved with a `transform: translateX(..%)`, and the
/// value's text on the track. The track takes the focus, and has `navkeys="app"`: the arrow keys, Page Up and Down,
/// Home and End come to its builder, which sets its `aria-valuenow`, `aria-valuemin` and `aria-valuemax`.
pub const SLIDER: Component = Component {
    name: "slider",
    markup: concat!(
        r#"<div class="ru-slider"><div class="ru-track" role="slider" tabindex="0" navkeys="app"><div class="ru-fill"></div>"#,
        r#"<div class="ru-rail"><div class="ru-knob"></div></div><span class="ru-value">_</span></div>"#,
        r#"<span class="ru-label">_</span></div>"#
    ),
    parts: Parts {
        label: Some(&[1, 0]),
        value: Some(&[0, 2, 0]),
        fill: Some(&[0, 0]),
        rail: Some(&[0, 1]),
        handle: Some(&[0]),
        ..NONE
    },
};

/// A progress bar: a track with a fill and the value's text.
pub const PROGRESS: Component = Component {
    name: "progress",
    markup: r#"<div class="ru-progress"><div class="ru-track"><div class="ru-fill"></div><span class="ru-value">_</span></div></div>"#,
    parts: Parts {
        value: Some(&[0, 1, 0]),
        fill: Some(&[0, 0]),
        ..NONE
    },
};

/// A labeled text field: its body is the `input`.
pub const FIELD: Component = Component {
    name: "field",
    markup: r#"<div class="ru-field"><input class="ru-input"><span class="ru-label">_</span></div>"#,
    parts: Parts {
        label: Some(&[1, 0]),
        body: Some(&[0]),
        ..NONE
    },
};

/// A labeled multiline text field: its body is the `textarea`.
/// The theme gives it four control rows of height; override `.ru-textarea` to resize it.
pub const TEXTAREA: Component = Component {
    name: "textarea",
    markup: r#"<div class="ru-field"><textarea class="ru-input ru-textarea"></textarea><span class="ru-label">_</span></div>"#,
    parts: Parts {
        label: Some(&[1, 0]),
        body: Some(&[0]),
        ..NONE
    },
};

/// A line between things.
pub const SEPARATOR: Component = Component {
    name: "separator",
    markup: r#"<div class="ru-sep"></div>"#,
    parts: NONE,
};

/// Empty space, its height set on it.
pub const SPACE: Component = Component {
    name: "space",
    markup: r#"<div class="ru-space"></div>"#,
    parts: NONE,
};

/// Children side by side.
pub const ROW: Component = Component {
    name: "row",
    markup: r#"<div class="ru-row"></div>"#,
    parts: Parts {
        body: Some(SELF),
        ..NONE
    },
};

/// Children in a grid, its columns set on it.
pub const GRID: Component = Component {
    name: "grid",
    markup: r#"<div class="ru-grid"></div>"#,
    parts: Parts {
        body: Some(SELF),
        ..NONE
    },
};

/// Children one under another.
pub const GROUP: Component = Component {
    name: "group",
    markup: r#"<div class="ru-group"></div>"#,
    parts: Parts {
        body: Some(SELF),
        ..NONE
    },
};

/// A window: a title bar to drag it by and a body.
pub const WINDOW: Component = Component {
    name: "window",
    markup: r#"<section class="ru-window"><header class="ru-title">_</header><div class="ru-body"></div></section>"#,
    parts: Parts {
        label: Some(&[0, 0]),
        body: Some(&[1]),
        handle: Some(&[0]),
        ..NONE
    },
};

/// A modal window: a title, a body and a button that closes it, over a page that waits for it
/// ([`Document::show_modal`]). The button comes last, so that what's in the body gets the focus first.
pub const MODAL: Component = Component {
    name: "modal",
    markup: concat!(
        r#"<dialog class="ru-modal"><div class="ru-title">_</div><div class="ru-body"></div>"#,
        r#"<button type="button" class="ru-close" aria-label="Close"><svg viewBox="0 0 16 16" aria-hidden="true">"#,
        r#"<path d="M4.5 4.5l7 7M11.5 4.5l-7 7"/></svg></button></dialog>"#
    ),
    parts: Parts {
        label: Some(&[0, 0]),
        body: Some(&[1]),
        handle: Some(&[2]),
        ..NONE
    },
};

/// A collapsing section: a header that opens it, and its content, shown with the class `open`.
pub const COLLAPSE: Component = Component {
    name: "collapse",
    markup: concat!(
        r#"<div class="ru-collapse"><button class="ru-head"><span class="ru-arrow"></span>"#,
        r#"<span class="ru-label">_</span></button><div class="ru-content"></div></div>"#
    ),
    parts: COLLAPSE_PARTS,
};

/// A tree node: a collapsing section, indented.
pub const TREE: Component = Component {
    name: "tree",
    markup: concat!(
        r#"<div class="ru-collapse ru-tree"><button class="ru-head"><span class="ru-arrow"></span>"#,
        r#"<span class="ru-label">_</span></button><div class="ru-content"></div></div>"#
    ),
    parts: COLLAPSE_PARTS,
};

const COLLAPSE_PARTS: Parts = Parts {
    label: Some(&[0, 1, 0]),
    body: Some(&[1]),
    handle: Some(&[0]),
    ..NONE
};

/// A line plot: an svg polyline whose points are set on it, and a label.
pub const PLOT: Component = Component {
    name: "plot",
    markup: concat!(
        r#"<div class="ru-plot"><svg class="ru-chart" viewBox="0 0 100 32" preserveAspectRatio="none">"#,
        r#"<polyline points=""></polyline></svg><span class="ru-label">_</span></div>"#
    ),
    parts: Parts {
        label: Some(&[1, 0]),
        fill: Some(&[0, 0]),
        ..NONE
    },
};

/// Markup of the page's own, inserted into it.
pub const HTML: Component = Component {
    name: "html",
    markup: r#"<div class="ru-html"></div>"#,
    parts: Parts {
        body: Some(SELF),
        ..NONE
    },
};

/// Every component, in the order [`Kit`] keeps their templates.
pub const CATALOG: &[Component] = &[
    TEXT, BUTTON, CHECKBOX, RADIO, SLIDER, PROGRESS, FIELD, SEPARATOR, SPACE, ROW, GRID, GROUP, WINDOW, COLLAPSE, TREE,
    PLOT, HTML, TEXTAREA, MODAL,
];

/// The node at `path` from `node`: child indices, one per level down.
pub fn part(doc: &Document, node: NodeId, path: &[u8]) -> Option<NodeId> {
    let tree = doc.tree();
    path.iter().try_fold(node, |n, &i| tree.children(n).nth(usize::from(i)))
}

/// A component put into the page, and its parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Made {
    pub node: NodeId,
    pub label: Option<NodeId>,
    pub body: Option<NodeId>,
    pub value: Option<NodeId>,
    pub fill: Option<NodeId>,
    pub rail: Option<NodeId>,
    pub handle: Option<NodeId>,
    pub icon: Option<NodeId>,
}

impl Made {
    /// `node`, a copy of `component`, and its parts.
    pub fn find(doc: &Document, node: NodeId, component: &Component) -> Made {
        let p = &component.parts;
        let at = |path: Option<&[u8]>| path.and_then(|path| part(doc, node, path));
        Made {
            node,
            label: at(p.label),
            body: at(p.body),
            value: at(p.value),
            fill: at(p.fill),
            rail: at(p.rail),
            handle: at(p.handle),
            icon: at(p.icon),
        }
    }
}

/// The components' templates, parsed once into a document, to put copies of into it.
#[derive(Debug)]
pub struct Kit {
    /// [`CATALOG`]'s templates, in its order.
    catalog: Vec<Template>,
    /// Templates of components not in the catalog, by markup.
    others: Vec<(&'static str, Template)>,
}

impl Kit {
    /// Parses the catalog's templates into `doc`, adds [`THEME`] to it, and puts [`ROOT_CLASS`] on `root`, the
    /// element the components will go in.
    pub fn new(doc: &mut Document, root: NodeId) -> Result<Kit, EditError> {
        if doc.tree().element(root).is_none() {
            return Err(EditError::Stale);
        }
        doc.set_class(root, ROOT_CLASS, true);
        doc.set_built_in_stylesheet(THEME_NAME, THEME);
        let catalog = CATALOG
            .iter()
            .map(|c| doc.template(c.markup))
            .collect::<Result<_, _>>()?;
        Ok(Kit {
            catalog,
            others: Vec::new(),
        })
    }

    /// `component`'s template: the catalog's, or one parsed the first time it's asked for.
    pub fn template(&mut self, doc: &mut Document, component: &Component) -> Result<Template, EditError> {
        if let Some(i) = CATALOG.iter().position(|c| c == component) {
            return Ok(self.catalog[i]);
        }
        if let Some(&(_, t)) = self.others.iter().find(|(m, _)| *m == component.markup) {
            return Ok(t);
        }
        let t = doc.template(component.markup)?;
        self.others.push((component.markup, t));
        Ok(t)
    }

    /// Puts a copy of `component` into `parent`, before its child `before` (`None`: after its last child), and
    /// returns it with its parts.
    pub fn insert(
        &mut self,
        doc: &mut Document,
        parent: NodeId,
        before: Option<NodeId>,
        component: &Component,
    ) -> Result<Made, EditError> {
        let template = self.template(doc, component)?;
        let node = doc.insert_template(parent, before, &template)?;
        say_own_words(doc, node, component);
        Ok(Made::find(doc, node, component))
    }
}

/// The words in the components' own markup: by component, where the element is, its attribute, and the word.
pub(crate) const OWN_WORDS: &[(&Component, &[u8], &str, &str)] = &[
    (&SEARCH, &[1], "placeholder", "Search"),
    (&DOCK_CLOSE, &[], "title", "Close"),
    (&DOCK_PIN, &[], "title", "Auto-hide"),
    (&PROP_RESET, &[], "title", "Reset to default"),
    (&PROP_REMOVE, &[], "title", "Remove"),
    (&TOAST, &[1], "aria-label", "Close"),
];

/// Puts what `component`'s own markup says, in `node`, a copy of it, in the page's language.
pub(crate) fn say_own_words(doc: &mut Document, node: NodeId, component: &Component) {
    for &(of, path, attr, word) in OWN_WORDS {
        if of.name == component.name
            && let Some(n) = part(doc, node, path)
        {
            doc.set_attr_word(n, attr, word);
        }
    }
}

#[cfg(test)]
mod tests;
