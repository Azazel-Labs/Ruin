//! Pages that are hard to draw right, for a renderer to be compared on.

use crate::document::{Document, User, Viewport};
use crate::dom::NodeId;

/// A page to compare a renderer's drawing of with the CPU's: as it opens, then after each of its [`steps`](TestPage::steps).
/// [`PAGES`] has them all.
///
/// ```
/// use ruin::test::{Drawing, PAGES};
/// # let draw = |doc: &mut ruin::Document| {
/// #     let frame = doc.current().unwrap().clone();
/// #     doc.render(&frame, 1.0)
/// # };
///
/// for page in PAGES {
///     let mut doc = page.open();
///     // The page as it opens, then after each step.
///     for i in 0..=page.steps.len() {
///         let step = i.checked_sub(1).map_or("as it opens", |i| page.steps[i].change(&mut doc));
///         doc.update(page.viewport());
///         let frame = doc.current().unwrap().clone();
///         let cpu = doc.render(&frame, 1.0);
///         // Your renderer's: draw the document's frame as it always does, and read the pixels back.
///         let drawn = draw(&mut doc);
///         let compared = Drawing::from(&drawn).compare(&cpu);
///         assert!(compared.matches(), "{}, {step}: {compared}", page.name);
///     }
/// }
/// ```
#[derive(Debug)]
#[non_exhaustive]
pub struct TestPage {
    pub name: &'static str,
    pub html: &'static str,
    /// The width it's laid out in, in CSS pixels, and the height: as high as what's in it when `None`.
    pub width: f32,
    pub height: Option<f32>,
    /// The files of its pictures, by the names the page has for them. [`TestPage::open`] loads them.
    pub pictures: &'static [(&'static str, &'static [u8])],
    /// Changes to make one after another, a frame for each: small ones, which a renderer draws by patching what the GPU
    /// holds.
    pub steps: &'static [Step],
}

/// A change to a [`TestPage`].
#[derive(Debug)]
pub struct Step {
    pub name: &'static str,
    change: fn(&mut Document),
}

impl TestPage {
    pub fn open(&self) -> Document {
        let mut doc = Document::from_html(&format!("{}.html", self.name), self.html);
        for (src, file) in self.pictures {
            doc.load_image(src, file)
                .unwrap_or_else(|e| panic!("{src} is a picture Ruin reads: {e}"));
        }
        doc
    }

    pub fn viewport(&self) -> Viewport {
        Viewport {
            width: self.width,
            height: self.height.unwrap_or(300.0),
            auto_height: self.height.is_none(),
        }
    }
}

impl Step {
    /// Makes the change to `doc`, its page's document, and returns the step's name.
    pub fn change(&self, doc: &mut Document) -> &'static str {
        (self.change)(doc);
        self.name
    }
}

/// Every page a renderer is compared on.
pub const PAGES: &[TestPage] = &[
    // Text, gradients, borders, shadows, opacity, clips and transforms.
    TestPage {
        name: "features",
        html: include_str!("pages/features.html"),
        width: 900.0,
        height: None,
        pictures: &[],
        steps: &[],
    },
    // Blurs, drop shadows and color matrices, under clips, transforms and opacity, nested.
    TestPage {
        name: "filters",
        html: include_str!("pages/filters.html"),
        width: 460.0,
        height: None,
        pictures: &[],
        steps: &[],
    },
    // Blurs, a saturate, an invert and a drop shadow of what's under them, turned, faded and clipped.
    TestPage {
        name: "backdrops",
        html: include_str!("pages/backdrops.html"),
        width: 460.0,
        height: None,
        pictures: &[],
        steps: &[],
    },
    // Each step patches or splices what the GPU holds.
    TestPage {
        name: "changes",
        html: include_str!("pages/changes.html"),
        width: 240.0,
        height: Some(200.0),
        pictures: &[],
        steps: &[
            step("hover", |d| hover(d, Some("a"))),
            step("glass-invert", |d| class(d, "g", "inv", true)),
            step("gray", |d| class(d, "f", "gray", true)),
            step("tilt", |d| class(d, "t", "on", true)),
            step("dim", |d| class(d, "l", "dim", true)),
            step("cut-text", |d| text(d, "c", "WWWWWWW")),
            step("number", |d| text(d, "n", "2")),
            step("leave", |d| hover(d, None)),
            step("blur", |d| class(d, "f", "gray", false)),
            step("untilt", |d| class(d, "t", "on", false)),
            step("glass-blur", |d| class(d, "g", "inv", false)),
        ],
    },
    // Shapes whose masks need more layers of the glyph atlas than one, once they're shown: what was drawn from the
    // first before is still there.
    TestPage {
        name: "growing",
        html: include_str!("pages/growing.html"),
        width: 800.0,
        height: Some(600.0),
        pictures: &[],
        steps: &[
            step("more", |d| class(d, "all", "on", true)),
            step("fewer", |d| class(d, "all", "on", false)),
        ],
    },
    // A GIF, red for half a second and then green for good, everywhere one can be. Its frames replace one another in
    // what the GPU holds.
    TestPage {
        name: "film",
        html: include_str!("pages/film.html"),
        width: 240.0,
        height: Some(100.0),
        pictures: &[("film.gif", include_bytes!("pages/film.gif"))],
        steps: &[
            step("next-frame", |d| d.set_time(0.5)),
            step("back-to-the-first", |d| d.set_time(0.0)),
        ],
    },
];

const fn step(name: &'static str, change: fn(&mut Document)) -> Step {
    Step { name, change }
}

fn element(doc: &Document, id: &str) -> NodeId {
    doc.element_by_id(id)
        .unwrap_or_else(|| panic!("a step is for its own page, which has a #{id}"))
}

fn hover(doc: &mut Document, id: Option<&str>) {
    let node = id.map(|id| element(doc, id));
    doc.set_hovered(User::FIRST, node);
}

fn class(doc: &mut Document, id: &str, class: &str, on: bool) {
    let node = element(doc, id);
    doc.set_class(node, class, on);
}

/// Changes the text in element `id`: the text itself, as a game's own would, not the element's children.
fn text(doc: &mut Document, id: &str, to: &str) {
    let node = element(doc, id);
    let node = doc.tree().children(node).next().unwrap_or(node);
    doc.set_text(node, to);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Damage;
    use crate::document::Severity;

    #[test]
    fn every_page_opens_clean_and_every_step_changes_it() {
        for page in PAGES {
            let mut doc = page.open();
            assert_eq!(doc.update(page.viewport()), Damage::Full);
            for step in page.steps {
                let name = step.change(&mut doc);
                assert_ne!(doc.update(page.viewport()), Damage::None, "{}, {name}", page.name);
            }
            let errors: Vec<_> = doc.diagnostics();
            let errors: Vec<_> = errors.into_iter().filter(|d| d.severity == Severity::Error).collect();
            assert!(errors.is_empty(), "{}", doc.render_diagnostics(&errors));
        }
    }
}
