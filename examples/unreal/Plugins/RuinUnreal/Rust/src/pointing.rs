//! Whether a page in the world has something where the pointer is, or lets it through to what's behind the page.

use ruin::style::computed::{PointerEvents, Visibility};
use ruin::{Document, NodeId};

/// See `URuinView::pointer_meets`.
pub(crate) fn meets(doc: &Document, x: f32, y: f32) -> bool {
    // Before its first frame nobody can tell.
    let Some(frame) = doc.current() else { return true };
    let root = |n: NodeId| {
        let tag = doc.tree().element(n).map(|e| doc.atoms().name(e.tag));
        matches!(tag, Some("html" | "body"))
    };
    if doc.hit_test(x, y).is_some_and(|n| !root(n)) {
        return true;
    }
    // The page itself is there as far as it's painted: its root's background, or its body's, covers all of it.
    let tree = doc.tree();
    let roots = |under: NodeId| tree.children(under).filter(|&n| root(n));
    let painted = |n: NodeId| {
        frame.styles.get(n).is_some_and(|s| {
            s.pointer_events != PointerEvents::None
                && s.visibility == Visibility::Visible
                && (s.background_image.is_some() || s.background_color.resolve(s.color).a > 0.0)
        })
    };
    // A page may leave out either tag.
    roots(tree.root()).any(|n| painted(n) || roots(n).any(painted))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ruin::Viewport;

    fn page(html: &str) -> Document {
        let mut doc = Document::from_html("hud", html);
        doc.update(Viewport {
            width: 400.0,
            height: 300.0,
            auto_height: false,
        });
        doc
    }

    const HUD: &str = r#"<style>
        body { margin: 0 } div { position: absolute; width: 100px; height: 100px }
        #frame { left: 0; width: 400px; height: 300px; pointer-events: none }
        #button { left: 50px; top: 50px; pointer-events: auto } #off { left: 200px; visibility: hidden }
        </style><div id="frame"><div id="button">Go</div><div id="off"></div></div>"#;

    #[test]
    fn whats_see_through_lets_the_pointer_by() {
        let doc = page(HUD);
        assert!(meets(&doc, 100.0, 100.0));
        assert!(!meets(&doc, 20.0, 20.0), "its frame says pointer-events: none");
        assert!(!meets(&doc, 210.0, 20.0), "it isn't visible");
        assert!(!meets(&doc, 390.0, 290.0));
    }

    #[test]
    fn a_page_with_a_background_is_there_all_over() {
        let with = |style: &str| format!("<html><head><style>{style}</style></head><body>{HUD}</body></html>");
        assert!(meets(&page(r#"<body style="background: red"></body>"#), 390.0, 290.0));
        for style in [
            "body { background: #123 }",
            "html { background: linear-gradient(red, blue) }",
            "body { background: currentColor }",
        ] {
            assert!(meets(&page(&with(style)), 390.0, 290.0), "{style}");
        }
        for style in [
            "body { background: transparent }",
            "body { background: #123; pointer-events: none }",
        ] {
            assert!(!meets(&page(&with(style)), 390.0, 290.0), "{style}");
        }
    }

    #[test]
    fn a_page_thats_never_been_laid_out_takes_the_pointer() {
        assert!(meets(&Document::from_html("hud", HUD), 20.0, 20.0));
    }
}
