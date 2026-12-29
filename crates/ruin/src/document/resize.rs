//! `resize`: the corner a user drags to resize a scroll container or a text area. As in browsers, it writes the size
//! into the element's `style` attribute, so it's there to read and to keep.

use super::*;
use crate::layout::BoxLayout;
use crate::style::computed::{BoxSizing, TextDirection};

/// The least a user can make a box, across and down: its corner has to stay there to drag back.
const LEAST: f32 = 15.0;

impl Document {
    /// Element `node`'s style, box, and how far it's drawn from where it's laid out.
    fn placed_box(&self, node: NodeId) -> Option<(&ComputedStyle, &BoxLayout, (f32, f32))> {
        let (frame, _) = self.current.as_ref()?;
        let b = frame.layout.box_of(node)?;
        let r = self.element_rect(node)?;
        Some((frame.styles.get(node)?, b, (r.x - b.rect.x, r.y - b.rect.y)))
    }

    /// The element whose resizing corner is at `at`, page coordinates: `origin`, or the innermost it's in. With what to
    /// add to where the pointer goes, across (away from where its lines start) and down, for the size it makes the
    /// border box. That's the size it had and how far the pointer went, wherever its layout moves the box meanwhile.
    pub(crate) fn grip_at(&self, origin: Option<NodeId>, at: (f32, f32)) -> Option<(NodeId, (f32, f32))> {
        let origin = origin?;
        std::iter::once(origin)
            .chain(self.tree.ancestors(origin))
            .find_map(|n| {
                let (style, b, by) = self.placed_box(n)?;
                let grip = crate::paint::resize_grip(b.padding_box(), style)?;
                if !grip.contains(at.0 - by.0, at.1 - by.1) {
                    return None;
                }
                Some((n, (b.rect.w - outward(style) * at.0, b.rect.h - at.1)))
            })
    }

    /// What the pointer at `at`, on `node`, shows over a resizing corner.
    pub(crate) fn resize_cursor(&self, node: NodeId, at: (f32, f32)) -> Option<&'static str> {
        let (n, _) = self.grip_at(Some(node), at)?;
        let (style, ..) = self.placed_box(n)?;
        Some(
            match (style.resize.axes(style.writing_mode.is_vertical()), style.direction) {
                ([true, true], TextDirection::Ltr) => "nwse-resize",
                ([true, true], TextDirection::Rtl) => "nesw-resize",
                ([true, false], _) => "ew-resize",
                _ => "ns-resize",
            },
        )
    }

    /// Resizes `node` along the axes its `resize` lets, its corner taken with `from` ([`Document::grip_at`]) and the
    /// pointer at `to` now, page coordinates.
    pub(crate) fn drag_corner(&mut self, node: NodeId, from: (f32, f32), to: (f32, f32)) {
        let Some((style, b, _)) = self.placed_box(node) else {
            return;
        };
        let r = b.rect;
        let (width, height) = (from.0 + outward(style) * to.0, from.1 + to.1);
        let [across, down] = style.resize.axes(style.writing_mode.is_vertical());
        let (border, content) = (r, b.content_box());
        let around = match style.box_sizing {
            BoxSizing::ContentBox => (border.w - content.w, border.h - content.h),
            BoxSizing::BorderBox => (0.0, 0.0),
        };
        let fit = |size: f32, now: f32, inside: f32, around: f32| {
            let least = (now - inside + LEAST).max(LEAST);
            (size.max(least) - around).max(0.0).round()
        };
        let mut set = Vec::new();
        let padding = b.padding_box();
        if across {
            set.push(("width", fit(width, border.w, padding.w, around.0)));
        }
        if down {
            set.push(("height", fit(height, border.h, padding.h, around.1)));
        }
        for (name, px) in set {
            let set = self.set_style(node, name, Some(&format!("{px}px")));
            debug_assert!(!set.failed(), "{set:?}");
        }
    }
}

/// Which way across the page a box with `style` grows as its corner is dragged: 1 to the right, -1 to the left.
fn outward(style: &ComputedStyle) -> f32 {
    match style.direction {
        TextDirection::Ltr => 1.0,
        TextDirection::Rtl => -1.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::{Button, Input, Pointer};

    const VP: Viewport = Viewport {
        width: 300.0,
        height: 300.0,
        auto_height: false,
    };

    fn drag(doc: &mut Document, from: (f32, f32), to: (f32, f32)) {
        let button = Button::Primary;
        let at = |(x, y)| Pointer::mouse(x, y);
        doc.input(User::FIRST, Input::PointerMove(at(from)));
        doc.input(
            User::FIRST,
            Input::PointerDown {
                pointer: at(from),
                button,
            },
        );
        doc.input(User::FIRST, Input::PointerMove(at(to)));
        doc.update(VP);
        doc.input(
            User::FIRST,
            Input::PointerUp {
                pointer: at(to),
                button,
            },
        );
        doc.update(VP);
        let live = doc.current().unwrap().display_list.clone();
        assert_eq!(live, doc.frame(VP).display_list);
    }

    #[test]
    fn a_corner_resizes_what_its_resize_lets_it() {
        let page = |css: &str| {
            let html = format!(
                "<style>body {{ margin: 0 }} #a {{ overflow: auto; width: 100px; height: 60px; {css} }}</style>
                 <body><div id=\"a\" style=\"color: red; width: 90px\"><p>Some text</p></div></body>"
            );
            let mut doc = Document::from_html("resize.html", &html);
            assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
            doc.update(VP);
            doc
        };
        let cases = [
            ("resize: both", "nwse-resize", (120.0, 90.0)),
            (
                "resize: both; padding: 5px; box-sizing: border-box",
                "nwse-resize",
                (120.0, 90.0),
            ),
            (
                "resize: both; padding: 5px; border: 2px solid",
                "nwse-resize",
                (134.0, 104.0),
            ),
            ("resize: horizontal", "ew-resize", (120.0, 60.0)),
            ("resize: block", "ns-resize", (90.0, 90.0)),
            ("resize: both; max-width: 95px", "nwse-resize", (95.0, 90.0)),
            ("resize: both; overflow: hidden", "nwse-resize", (120.0, 90.0)),
            ("resize: none", "default", (90.0, 60.0)),
            ("resize: both; overflow: visible", "default", (90.0, 60.0)),
        ];
        for (css, cursor, want) in cases {
            let mut doc = page(css);
            let a = doc.element_by_id("a").unwrap();
            let r = doc.element_rect(a).unwrap();
            let from = (r.right() - 4.0, r.bottom() - 4.0);
            doc.input(User::FIRST, Input::PointerMove(Pointer::mouse(from.0, from.1)));
            let shown = doc.cursor(User::FIRST);
            assert_eq!(if shown == "text" { "default" } else { shown }, cursor, "{css}");
            drag(&mut doc, from, (from.0 + 30.0, from.1 + 30.0));
            let r = doc.element_rect(a).unwrap();
            assert_eq!((r.w, r.h), want, "{css}: {:?}", doc.attr(a, "style"));
            assert!(doc.attr(a, "style").unwrap().starts_with("color: red"));
        }
        // Not so small that the corner is gone.
        let mut doc = page("resize: both");
        drag(&mut doc, (88.0, 58.0), (-50.0, -50.0));
        let r = doc.element_rect(doc.element_by_id("a").unwrap()).unwrap();
        assert_eq!((r.w, r.h), (15.0, 15.0));
    }

    #[test]
    fn a_finger_takes_the_corner_too_and_nothing_is_clicked() {
        let mut doc = Document::from_html(
            "resize.html",
            "<style>body { margin: 0 } button { display: block; overflow: hidden; resize: both; width: 80px; height: 40px; direction: rtl; margin-left: 100px }
             b { display: block; height: 100px }</style><body><button id=a><b>Hold</b></button></body>",
        );
        doc.update(VP);
        let a = doc.element_by_id("a").unwrap();
        for (pointer, to) in [
            (Pointer::touch as fn(u64, f32, f32) -> Pointer, 110.0),
            (|_, x, y| Pointer::mouse(x, y), 140.0),
        ] {
            // Right to left, the corner is on the left, though it's the right side that moves here.
            let r = doc.element_rect(a).unwrap();
            let (button, at) = (Button::Primary, (r.x + 4.0, r.bottom() - 4.0));
            let pointer = |x: f32, y: f32| pointer(1, x, y);
            doc.input(
                User::FIRST,
                Input::PointerDown {
                    pointer: pointer(at.0, at.1),
                    button,
                },
            );
            for step in 1..=10 {
                let moved = pointer(at.0 - 3.0 * step as f32, at.1 + 2.0 * step as f32);
                doc.input(User::FIRST, Input::PointerMove(moved));
                doc.update(VP);
            }
            let up = doc.input(
                User::FIRST,
                Input::PointerUp {
                    pointer: pointer(at.0 - 30.0, at.1 + 20.0),
                    button,
                },
            );
            assert_eq!((up.taken, up.outcome), (true, KeyOutcome::Ignored));
            doc.update(VP);
            assert_eq!(doc.element_rect(a).unwrap().w, to);
        }
        assert_eq!(doc.element_rect(a).unwrap().h, 80.0);
    }

    #[test]
    fn a_corner_comes_and_goes_with_the_style() {
        let mut doc = Document::from_html(
            "resize.html",
            "<style>body { margin: 0 } div { width: 80px; height: 40px } #a { overflow: auto } #b { overflow: hidden }
             .on { resize: both }</style><body><div id=a><p>One</p></div><div id=b><p>Two</p></div></body>",
        );
        let same = |doc: &mut Document| {
            doc.update(VP);
            let live = doc.current().unwrap().display_list.clone();
            assert_eq!(live, doc.frame(VP).display_list);
            live.cmds.len()
        };
        let without = same(&mut doc);
        for id in ["a", "b"] {
            let n = doc.element_by_id(id).unwrap();
            doc.set_class(n, "on", true);
            assert!(same(&mut doc) >= without + 6, "{id} has six dots");
            doc.set_class(n, "on", false);
            assert_eq!(same(&mut doc), without, "{id}");
        }
    }

    #[test]
    fn a_text_field_and_a_generated_box_have_no_corner() {
        let cmds = |css: &str| {
            let html = format!(
                "<style>div::before {{ content: ''; display: block; height: 50px; overflow: hidden }} {css}</style>
                 <body><div></div><input style=\"height: 40px\"></body>"
            );
            Document::from_html("resize.html", &html)
                .frame(VP)
                .display_list
                .cmds
                .len()
        };
        assert_eq!(cmds("div::before, input { resize: both }"), cmds(""));
    }
}
