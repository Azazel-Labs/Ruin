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

    /// The element whose resizing corner is at `at`, page coordinates: `origin`, or the innermost it's in. With how far
    /// `at` is from the corner of its border box, across and down.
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
                let r = b.rect;
                let side = match style.direction {
                    TextDirection::Ltr => r.right(),
                    TextDirection::Rtl => r.x,
                };
                Some((n, (at.0 - by.0 - side, at.1 - by.1 - r.bottom())))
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

    /// Takes the corner of `node` that resizes it to `to`, page coordinates, along the axes its `resize` lets.
    pub(crate) fn drag_corner(&mut self, node: NodeId, to: (f32, f32)) {
        let Some((style, b, by)) = self.placed_box(node) else {
            return;
        };
        let r = b.rect;
        let width = match style.direction {
            TextDirection::Ltr => to.0 - by.0 - r.x,
            TextDirection::Rtl => r.right() - (to.0 - by.0),
        };
        let height = to.1 - by.1 - r.y;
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
        let mut css = without(
            self.attr(node, "style").unwrap_or(""),
            &set.iter().map(|&(name, _)| name).collect::<Vec<_>>(),
        );
        for (name, px) in set {
            if !css.is_empty() {
                css.push(' ');
            }
            css.push_str(&format!("{name}: {px}px;"));
        }
        self.set_attr(node, "style", Some(&css));
    }
}

/// Declarations `css` without those of properties `names`, each ended by its semicolon.
fn without(css: &str, names: &[&str]) -> String {
    let mut out = String::new();
    for declaration in declarations(css) {
        let name = declaration.split(':').next().unwrap_or("").trim();
        if declaration.trim().is_empty() || names.iter().any(|n| name.eq_ignore_ascii_case(n)) {
            continue;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(declaration.trim());
        out.push(';');
    }
    out
}

/// The declarations of a `style` attribute: what's between its semicolons, but for those in strings and brackets.
fn declarations(css: &str) -> Vec<&str> {
    let (mut out, mut from, mut depth) = (Vec::new(), 0, 0u32);
    let (mut quote, mut escaped) = (None, false);
    for (at, c) in css.char_indices() {
        if std::mem::take(&mut escaped) {
            continue;
        }
        match (quote, c) {
            (_, '\\') => escaped = true,
            (Some(q), _) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, '(' | '[' | '{') => depth += 1,
            (None, ')' | ']' | '}') => depth = depth.saturating_sub(1),
            (None, ';') if depth == 0 => {
                out.push(&css[from..at]);
                from = at + 1;
            }
            _ => {}
        }
    }
    out.push(&css[from..]);
    out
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
            assert!(doc.attr(a, "style").unwrap().starts_with("color: red;"));
        }
        // Not so small that the corner is gone.
        let mut doc = page("resize: both");
        drag(&mut doc, (88.0, 58.0), (-50.0, -50.0));
        let r = doc.element_rect(doc.element_by_id("a").unwrap()).unwrap();
        assert_eq!((r.w, r.h), (15.0, 15.0));
    }

    #[test]
    fn declarations_are_split_where_css_splits_them() {
        let css = r#"width: 3px; background: url("a;b"); --x: f(1; 2) ; height:4px"#;
        assert_eq!(
            without(css, &["width", "height"]),
            r#"background: url("a;b"); --x: f(1; 2);"#
        );
    }
}
