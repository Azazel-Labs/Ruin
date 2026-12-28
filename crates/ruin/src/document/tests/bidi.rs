use super::*;

#[test]
fn direction_changes_relayout_inherited_text_and_match_fresh_pixels() {
    let html = "<style>body{margin:0;background:white} #host{width:180px} p{margin:0} .rtl{direction:rtl} .left{text-align:left}</style><div id='host'><p>123!</p><p>אבג 123! abc</p><button>123!</button></div>";
    let mut doc = Document::from_html("bidi.html", html);
    let host = doc.element_by_id("host").unwrap();
    let mut previous = None;
    let mut renderer = crate::paint::cpu::Renderer::new();
    for rtl in [false, true, false, true] {
        let damage = step(&mut doc, |d| {
            d.set_class(host, "rtl", rtl);
        });
        let frame = doc.current().unwrap().clone();
        let image = doc.render(&frame, 1.0);
        let changed = match &damage {
            Damage::Paint(ranges) => Some(ranges.as_slice()),
            Damage::None => Some(&[][..]),
            _ => None,
        };
        assert_eq!(renderer.render(&frame.display_list, doc.engine_mut(), changed), &image);
        if let Some(previous) = previous {
            assert_ne!(image, previous, "base direction changes visible punctuation placement");
        }
        previous = Some(image);
        assert!(doc.diagnostics().is_empty());
    }
    for value in ["rtl", "ltr", "rtl"] {
        step(&mut doc, |d| {
            d.set_class(host, "rtl", false);
            d.set_attr(host, "dir", Some(value));
            d.set_class(host, "left", true);
        });
    }
}
