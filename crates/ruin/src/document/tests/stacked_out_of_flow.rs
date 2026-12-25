//! Absolute and fixed boxes in a stacking context that they aren't placed against: a faded, clipped, masked or blended
//! box draws them, so they fade, or are cut, with it.

use super::*;

const VP: Viewport = Viewport {
    width: 100.0,
    height: 100.0,
    auto_height: false,
};

/// A black square at 10, 10, placed against the page, in `#s`, 60 by 60, with style `css`.
fn page(css: &str, position: &str) -> Document {
    let html = format!(
        "<html><head><style>body {{ margin: 0; background: white }} #s {{ width: 60px; height: 60px }} #s.on {{ {css} }}
         #a {{ position: {position}; left: 10px; top: 10px; width: 40px; height: 40px; background: black }}</style></head><body>
         <div id=\"s\" class=\"on\"><p style=\"margin: 0\"><b id=\"a\"></b></p></div></body></html>"
    );
    let doc = Document::from_html("stacked.html", &html);
    assert!(doc.diagnostics().is_empty(), "{css}: {:?}", doc.diagnostics());
    doc
}

/// The red of the pixel at `x`, `y` in `doc`'s frame now.
fn red(doc: &mut Document, x: usize, y: usize) -> u8 {
    let frame = doc.current().unwrap().clone();
    let image = doc.render(&frame, 1.0);
    image.pixels[4 * (y * image.width as usize + x)]
}

#[test]
fn a_box_fades_and_is_cut_with_the_stacking_context_it_is_in() {
    let half = "linear-gradient(90deg, #000 30px, transparent 30px)";
    // What's at 20, 20 and 40, 20, as Chrome draws it.
    let cases = [
        ("opacity: 0".to_string(), [255, 255]),
        ("opacity: 0.5".into(), [128, 128]),
        ("opacity: 0.999".into(), [0, 0]),
        ("clip-path: inset(0 30px 0 0)".into(), [0, 255]),
        (format!("mask-image: {half}"), [0, 255]),
        ("mix-blend-mode: difference".into(), [255, 255]),
        ("isolation: isolate".into(), [0, 0]),
        ("filter: opacity(0.5)".into(), [128, 128]),
        ("opacity: 0.5; clip-path: inset(0 30px 0 0)".into(), [128, 255]),
        // Nothing clips it but the box it's placed against.
        ("overflow: hidden; width: 5px".into(), [0, 0]),
    ];
    for position in ["absolute", "fixed"] {
        for (css, want) in &cases {
            let mut doc = page(css, position);
            doc.update(VP);
            let got = [red(&mut doc, 20, 20), red(&mut doc, 40, 20)];
            let off = got.iter().zip(want).map(|(a, b)| a.abs_diff(*b)).max().unwrap();
            assert!(off <= 1, "{position} in {css}: {got:?}, not {want:?}");
        }
    }
}

#[test]
fn a_box_in_a_faded_inline_element_fades_with_it() {
    let html = "<html><head><style>body { margin: 0; background: white } span { opacity: 0 }
        #a { position: absolute; left: 10px; top: 10px; width: 40px; height: 40px; background: black }</style></head><body>
        <div>Some <span>faded <b id=\"a\"></b></span> text</div></body></html>";
    let mut doc = Document::from_html("inline.html", html);
    doc.update(VP);
    assert_eq!(red(&mut doc, 20, 40), 255);
}

#[test]
fn changes_to_the_stacking_context_draw_as_a_fresh_frame_does() {
    for css in [
        "opacity: 0",
        "opacity: 0.5",
        "opacity: 0.5; transition: opacity 1s linear",
        "clip-path: inset(0 30px 0 0)",
        "animation: f 1s linear both",
        "opacity: 0.5; overflow: hidden",
    ] {
        let mut doc = page(&format!("{css}}} @keyframes f {{ from {{ opacity: 0 }}"), "absolute");
        let s = doc.element_by_id("s").unwrap();
        let a = doc.element_by_id("a").unwrap();
        let check = |doc: &mut Document, what: &str| {
            doc.update(VP);
            let frame = doc.current().unwrap().clone();
            let fresh = doc.frame(VP);
            assert_eq!(frame.display_list, fresh.display_list, "{css}: {what}");
        };
        check(&mut doc, "at first");
        for (time, on) in [(0.1, false), (0.3, false), (0.5, true), (0.8, true), (2.0, true)] {
            doc.set_time(time);
            doc.set_class(s, "on", on);
            check(&mut doc, &format!("on: {on} at {time}"));
        }
        for style in [
            "background: red",
            "left: 20px",
            "display: none",
            "",
            "opacity: 0.3",
            "z-index: -1",
        ] {
            doc.set_attr(a, "style", Some(style));
            check(&mut doc, style);
        }
        doc.set_attr(s, "style", Some("background: #ccc"));
        check(&mut doc, "a background");
        doc.set_attr(s, "style", Some("margin-left: 5px"));
        check(&mut doc, "moved");
    }
}

#[test]
fn a_box_keeps_its_place_when_what_draws_it_scrolls_or_clips() {
    // The faded box scrolls, so the square, which doesn't scroll with it, is drawn outside it.
    let html = "<html><head><style>body { margin: 0; background: white } #s { width: 60px; height: 20px; overflow: auto; opacity: 0.5 }
        #tall { height: 200px } #a { position: absolute; left: 10px; top: 10px; width: 40px; height: 40px; background: black }
        </style></head><body><div id=\"s\"><div id=\"tall\"><b id=\"a\"></b></div></div></body></html>";
    let mut doc = Document::from_html("scrolled.html", html);
    doc.update(VP);
    let s = doc.element_by_id("s").unwrap();
    doc.scroll_to(s, (0.0, 30.0));
    doc.update(VP);
    assert_eq!(
        [red(&mut doc, 20, 12), red(&mut doc, 20, 45), red(&mut doc, 20, 55)],
        [0, 0, 255]
    );
}

#[test]
fn clicks_miss_what_a_clip_path_cuts_from_a_box_placed_outside_it() {
    let mut doc = page("clip-path: inset(0 30px 0 0)", "absolute");
    doc.update(VP);
    let a = doc.element_by_id("a");
    assert_eq!(doc.hit_test(20.0, 20.0), a);
    assert_ne!(doc.hit_test(40.0, 20.0), a);
}
