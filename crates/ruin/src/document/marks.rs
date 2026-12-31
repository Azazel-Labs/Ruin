//! Checkboxes and radio buttons whose mark can't be seen, so that checking one changes nothing: a page's rule for
//! `input`, meant for its text fields, gave them a background their mark is lost on. `ruin check` warns of them.

use crate::document::access::lint::{backing, contrast, over};
use crate::document::controls::Kind;
use crate::document::{Document, Frame, Viewport};
use crate::dom::diag::Diagnostic;
use crate::dom::{ElementState, NodeId, SourceId, Span};
use crate::style::computed::{BorderStyle, Visibility};
use crate::style::values::Color;

/// The least a mark's color has to stand out from what's behind it, as WCAG's contrast ratio: under this, the two look
/// the same but to someone who knows it's there. (Marks that are easy to see have 3 or more.)
const SEEN: f32 = 2.0;
/// The least size of a mark, on its longer side, in CSS pixels. Smaller, a checkbox's is the corner of its two borders.
const MARK: f32 = 3.0;

/// Why a mark can't be seen.
enum Unseen {
    /// Its color, what's behind it, and their contrast.
    Color(Color, Color, f32),
    /// It's this wide and high, in a control this wide and high.
    Size([f32; 2], [f32; 2]),
}

impl Document {
    /// Warnings (`unseen-mark`) for the checkboxes and radio buttons that show nothing when they're checked: their mark
    /// is too close to the color behind it, or has no room. Those alike get one warning, at the first. Each is judged
    /// as it's checked, whether it is or not, on the page laid out for `viewport`.
    ///
    /// One that shows it another way isn't reported: with a background, a shadow or a border width of its own when
    /// checked. Nor is one the page or the app draws: with its mark hidden, or a `::before`, a picture, or an
    /// `appearance: host()`. For a check, not for each frame: it lays the page out twice, and the next
    /// [`Document::update`] restyles every checkbox and radio button.
    pub fn mark_lints(&mut self, viewport: Viewport) -> Vec<Diagnostic> {
        let marks = self.marks();
        if marks.is_empty() {
            return Vec::new();
        }
        let was: Vec<bool> = (marks.iter())
            .map(|&(n, ..)| self.tree.node(n).state.contains(ElementState::CHECKED))
            .collect();
        let mut checked = |on: bool| {
            for &(n, ..) in &marks {
                self.set_state(n, ElementState::CHECKED, on);
            }
            self.frame(viewport)
        };
        let (off, on) = (checked(false), checked(true));
        for (&(n, ..), was) in marks.iter().zip(was) {
            self.set_state(n, ElementState::CHECKED, was);
        }

        // Each warning's text, where the first is, how many are alike, and its help.
        let mut found: Vec<(String, (SourceId, Span), usize, String)> = Vec::new();
        for (node, kind, mark) in marks {
            let n = self.tree.node(node);
            // Ruin's own have no place to point at.
            let (Some(source), Some(why)) = (n.source, self.unseen(&off, &on, node, mark)) else {
                continue;
            };
            let (name, paint) = match kind {
                Kind::Radio => ("radio button", "background-color"),
                _ => ("checkbox", "border-color"),
            };
            let (message, help) = match why {
                Unseen::Color(mark, back, ratio) => (
                    format!(
                        "this {name} looks the same when it's checked: its mark is {} on {} (a contrast of {ratio:.1}:1)",
                        mark.to_hex(),
                        back.to_hex()
                    ),
                    format!(
                        "leave it out of the rule that gives it that background, as `input:not([type=\"checkbox\"], \
                         [type=\"radio\"], [type=\"range\"])` does, or give its `::checkmark` a `{paint}` that stands out"
                    ),
                ),
                Unseen::Size([w, h], [cw, ch]) => (
                    format!(
                        "this {name} looks the same when it's checked: its mark is {w:.0}x{h:.0} px, as the {name} is \
                         {cw:.0}x{ch:.0} px with its borders"
                    ),
                    "give it more `width` and `height`, or thinner borders".into(),
                ),
            };
            match found.iter_mut().find(|(m, ..)| *m == message) {
                Some((_, _, alike, _)) => *alike += 1,
                None => found.push((message, (source, n.span), 0, help)),
            }
        }
        (found.into_iter())
            .map(|(message, (source, span), alike, help)| {
                let message = match alike {
                    0 => message,
                    1 => format!("{message}, and so does another"),
                    n => format!("{message}, and so do {n} others"),
                };
                Diagnostic::warning("unseen-mark", source, span, message).with_help(help)
            })
            .collect()
    }

    /// Why nothing tells control `node`, whose mark is `mark`, in the frame `on` where it's checked from the one it has
    /// in `off`; `None` when something does, or the page means it so.
    fn unseen(&self, off: &Frame, on: &Frame, node: NodeId, mark: NodeId) -> Option<Unseen> {
        let (was, is) = (off.styles.get(node)?, on.styles.get(node)?);
        let m = on.styles.get(mark)?;
        let (control, b) = (on.layout.box_of(node)?, on.layout.box_of(mark)?);
        // Hidden by the page, which shows it in its own way (a swatch, a card around it).
        let hidden = is.visibility == Visibility::Hidden
            || m.visibility == Visibility::Hidden
            || is.opacity <= 0.0
            || m.opacity <= 0.0
            || control.rect.w < 1.0
            || control.rect.h < 1.0;
        let shown_otherwise = was.background_color != is.background_color
            || was.background_image != is.background_image
            || was.box_shadow != is.box_shadow
            || off.layout.box_of(node).is_some_and(|b| b.border != control.border);
        let drawn = is.host_look.is_some()
            || m.background_image.is_some()
            || [is, m].iter().any(|s| s.content.replacement().is_some())
            || m.border_image.is_some()
            || !m.box_shadow.is_empty()
            || [node, mark]
                .into_iter()
                .any(|n| self.tree.generated(n).iter().any(Option::is_some));
        if hidden || shown_otherwise || drawn {
            return None;
        }
        if b.rect.w.max(b.rect.h) < MARK {
            return Some(Unseen::Size([b.rect.w, b.rect.h], [control.rect.w, control.rect.h]));
        }
        let back = backing(&self.tree, &on.styles, node)?;
        let borders = (0..4)
            .filter(|&i| m.border_style[i] != BorderStyle::None && b.border[i] > 0.0)
            .map(|i| m.border_color[i]);
        // The part of it that stands out most.
        let (color, ratio) = (borders.chain([m.background_color]))
            .map(|c| c.resolve(m.color))
            .filter(|c| c.a > 0.0)
            .map(|c| over(c, back))
            .map(|c| (c, contrast(c, back)))
            .max_by(|(_, a), (_, b)| a.total_cmp(b))?;
        (ratio < SEEN).then_some(Unseen::Color(color, back, ratio))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIEWPORT: Viewport = Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    };

    const BOTH: &str = "<input type=checkbox><input type=radio name=a checked><input type=radio name=a>";

    fn lints(css: &str, body: &str) -> Vec<String> {
        let mut doc = Document::from_html("t.html", &format!("<style>{css}</style><body>{body}</body>"));
        let found = doc.mark_lints(VIEWPORT);
        assert!(found.iter().all(|d| d.code == "unseen-mark"));
        found.into_iter().map(|d| d.message).collect()
    }

    /// What an agent writes for its text fields, which reaches the checkboxes too.
    #[test]
    fn a_background_that_hides_the_marks_is_a_warning() {
        let dark = "body { accent-color: #ffcc33 } \
                    input { background: #1b1f2a; border: 1px solid #444; color: white; padding: 10px 12px }";
        assert_eq!(
            lints(dark, BOTH),
            [
                "this checkbox looks the same when it's checked: its mark is #000000 on #1b1f2a (a contrast of 1.3:1)",
                "this radio button looks the same when it's checked: its mark is #000000 on #1b1f2a (a contrast of 1.3:1), and \
                 so does another",
            ]
        );
        assert_eq!(lints("input { background: white }", BOTH).len(), 2, "white on white");
        // Through a background that isn't opaque.
        let clear = "body { background: #111; accent-color: #ffcc33 } input { background: rgba(255, 255, 255, 0.05) }";
        assert_eq!(lints(clear, BOTH).len(), 2);
    }

    #[test]
    fn a_mark_with_no_room_is_a_warning() {
        assert_eq!(
            lints(
                "input { border: 6px solid gray; background: black }",
                "<input type=radio>"
            ),
            [
                "this radio button looks the same when it's checked: its mark is 0x0 px, as the radio button is 13x13 px with its borders"
            ]
        );
    }

    #[test]
    fn marks_that_show_are_fine() {
        for css in [
            "",
            "input { padding: 10px 12px; font-size: 20px }",
            "input { accent-color: #ffcc33; border: 2px solid red }",
            "input { width: 24px; height: 24px }",
            // Its rule leaves them out, as the help says.
            "input:not([type=checkbox], [type=radio], [type=range]) { background: white }",
            // The page's own color for it.
            "input { background: #222 } ruin-check { border-color: white; background: white }",
        ] {
            assert_eq!(lints(css, BOTH), [""; 0], "{css}");
        }
    }

    #[test]
    fn what_shows_it_another_way_is_fine() {
        for css in [
            "input { background: white } input:checked { background: #eee }",
            "input { background: white } input:checked { box-shadow: 0 0 0 2px blue }",
            "input { background: white } input:checked { border-width: 4px }",
            "input { background: white } ruin-check { display: none }",
            "input { background: white } input > ruin-check { visibility: hidden }",
            "input { background: white } input:checked::before { content: 'x' }",
            "input { background: linear-gradient(white, blue) }",
            "input { background: white; appearance: host(lamp) }",
            "input { background: white; opacity: 0 }",
            "input { background: white; width: 0; height: 0; border: none }",
            "input { display: none; background: white }",
        ] {
            assert_eq!(lints(css, BOTH), [""; 0], "{css}");
        }
    }

    /// Judging them checked leaves the page as it was, and a live frame right.
    #[test]
    fn the_page_is_left_as_it_was() {
        let css =
            "input { background: white } input:checked { margin-left: 30px } input:checked::after { content: 'on' }";
        let mut doc = Document::from_html("t.html", &format!("<style>{css}</style><body>{BOTH}</body>"));
        let fresh = doc.frame(VIEWPORT).display_list;
        doc.update(VIEWPORT);
        doc.mark_lints(VIEWPORT);
        doc.update(VIEWPORT);
        assert_eq!(doc.current().unwrap().display_list, fresh);
        assert_eq!(doc.frame(VIEWPORT).display_list, fresh);
    }

    /// The samples, and each system's native look.
    #[test]
    fn the_examples_have_none() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|e| e != "html") {
                continue;
            }
            let native = path.ends_with("native.html");
            let platforms = crate::document::Platform::ALL.into_iter().map(Some).filter(|_| native);
            for platform in platforms.chain([None]) {
                let mut doc = Document::open(&path).unwrap();
                doc.set_platform(platform);
                let found = doc.mark_lints(VIEWPORT);
                assert!(
                    found.is_empty(),
                    "{} {platform:?}: {}",
                    path.display(),
                    doc.render_diagnostics(&found)
                );
            }
        }
    }
}
