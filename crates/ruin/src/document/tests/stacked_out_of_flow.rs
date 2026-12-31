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
        // Nothing clips it but the box it's placed against, though it fades with what does.
        ("overflow: hidden; width: 5px".into(), [0, 0]),
        ("opacity: 0.5; overflow: hidden; width: 5px".into(), [128, 128]),
        ("opacity: 0; overflow: hidden".into(), [255, 255]),
        ("opacity: 0.5; columns: 2".into(), [128, 128]),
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
fn a_box_fades_with_every_box_it_is_in() {
    let cases = [
        // The one that clips, and the one around it, which draws the box.
        ("opacity: 0.5", "opacity: 0.5; overflow: hidden", 191),
        // Around the faded one, which could draw it, one that clips.
        ("overflow: hidden; height: 5px", "opacity: 0.5", 128),
        ("overflow: hidden; height: 5px; opacity: 0.5", "opacity: 0.5", 191),
        (
            "overflow: scroll; height: 5px; opacity: 0.5",
            "opacity: 0.5; columns: 3",
            191,
        ),
    ];
    for (outer, inner, want) in cases {
        for (own, want) in [("", want), ("; opacity: 0.5", 255 - (255 - want) / 2)] {
            let html = format!(
                "<html><head><style>body {{ margin: 0; background: white }} #o {{ {outer} }} #i {{ {inner} }}
                 #a {{ position: absolute; left: 10px; top: 10px }} #a {{ width: 40px; height: 40px{own} }}
                 #z {{ position: relative; z-index: 3; width: 40px; height: 40px; background: black }}</style></head><body>
                 <div id=\"o\"><div id=\"i\"><b id=\"a\"><div id=\"z\"></div></b></div></div></body></html>"
            );
            let mut doc = Document::from_html("nested.html", &html);
            doc.update(VP);
            let got = red(&mut doc, 20, 40);
            assert!(got.abs_diff(want) <= 1, "{inner} in {outer}{own}: {got}, not {want}");
        }
    }
}

#[test]
fn a_box_fades_in_and_out_with_the_box_it_is_in() {
    for css in [
        "",
        "; overflow: hidden",
        "; overflow: hidden; isolation: isolate",
        "; columns: 2",
    ] {
        for own in ["", "opacity: 0.5"] {
            let mut doc = page(
                &format!("opacity: 0 }} #s {{ transition: opacity 1s linear{css}"),
                "absolute",
            );
            let s = doc.element_by_id("s").unwrap();
            let a = doc.element_by_id("a").unwrap();
            doc.set_attr(a, "style", Some(own));
            doc.update(VP);
            let full = if own.is_empty() { 255.0 } else { 127.5 };
            for (start, on) in [(0.0, false), (2.0, true)] {
                doc.set_time(start);
                doc.set_class(s, "on", on);
                doc.update(VP);
                for part in [0.25, 0.5, 1.5] {
                    doc.set_time(start + part);
                    doc.update(VP);
                    let shown = if on { 1.0 - part } else { part }.clamp(0.0, 1.0) as f32;
                    let (got, want) = (red(&mut doc, 20, 40), 255.0 - full * shown);
                    assert!(
                        (f32::from(got) - want).abs() <= 2.0,
                        "{css} {own} on: {on} at {part}: {got}, not {want}"
                    );
                    let frame = doc.current().unwrap().clone();
                    assert_eq!(
                        frame.display_list,
                        doc.frame(VP).display_list,
                        "{css} {own} on: {on} at {part}"
                    );
                }
            }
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
        "opacity: 0; overflow: hidden",
        "opacity: 0.5; overflow: hidden; transition: opacity 1s linear",
        "opacity: 0.5; columns: 2",
        "animation: f 1s linear both; overflow: scroll",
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
        doc.set_attr(s, "style", Some("overflow: visible"));
        check(&mut doc, "not clipping");
        doc.set_attr(s, "style", Some("overflow: hidden; opacity: 0.2"));
        check(&mut doc, "clipping, faded more");
        doc.remove(a).unwrap();
        check(&mut doc, "taken out");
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
        [128, 128, 255]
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

#[test]
fn a_box_placed_against_the_page_lets_one_below_the_page_under_it() {
    // Only `fixed`, or a `z-index`, makes the black box a stacking context, which the white one stays in.
    for (css, over) in [
        ("position: absolute", false),
        ("position: absolute; z-index: 0", true),
        ("position: fixed", true),
    ] {
        let html = format!(
            "<html><head><style>body {{ margin: 0; background: white }} #a, #b {{ width: 50px; height: 50px }}
             #a {{ {css}; background: black }} #b {{ position: absolute; background: white; z-index: -1 }}</style></head>
             <body><p style=\"margin: 0\">x</p><div id=\"a\"><div id=\"b\"></div></div></body></html>"
        );
        let mut doc = Document::from_html("under.html", &html);
        let b = doc.element_by_id("b").unwrap();
        for (style, white) in [
            ("", over),
            ("z-index: 0", true),
            ("z-index: -1", over),
            ("z-index: 1", true),
        ] {
            doc.set_attr(b, "style", Some(style));
            doc.update(VP);
            let frame = doc.current().unwrap().clone();
            assert_eq!(frame.display_list, doc.frame(VP).display_list, "{css}, then {style}");
            assert_eq!(red(&mut doc, 10, 40) == 255, white, "{css}, then {style}");
        }
    }
}
