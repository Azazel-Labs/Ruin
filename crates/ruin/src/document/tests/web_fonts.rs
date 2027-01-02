//! `@font-face` rules' fonts, read through the host: each face draws its family's text, a file that can't be read
//! leaves the next, and a rule none of whose files loads is an error.

use super::*;

const AHEM: &[u8] = include_bytes!("../../../../../conform/fonts/Ahem.ttf");
const SUBSET: &[u8] = include_bytes!("../../../fonts/InterSubset.woff2");

fn width(doc: &Document, id: &str) -> f32 {
    let node = doc.element_by_id(id).unwrap();
    doc.current().unwrap().layout.box_of(node).unwrap().rect.w
}

#[test]
fn a_broken_woff_leaves_the_next_source_and_a_valid_one_takes_precedence() {
    let html = r#"<html><head><style>
        @font-face { font-family: First; src: url(first.woff) format('woff'), url(second.ttf) }
        span { display: inline-block; font: 20px First }
    </style></head><body><span id="text">Face</span></body></html>"#;
    let mut doc = Document::from_html("woff.html", html);
    doc.update(viewport());
    assert_eq!(doc.wanted_fonts(), ["first.woff"]);
    let mut read = Vec::new();
    doc.load_fonts_with(|url| {
        read.push(url.to_owned());
        Ok(if url == "first.woff" {
            b"wOFF".to_vec()
        } else {
            AHEM.to_vec()
        })
    });
    assert_eq!(read, ["first.woff", "second.ttf"]);
    step(&mut doc, |_| {});
    assert_eq!(width(&doc, "text"), 80.0);
    let mut first = Document::from_html("woff.html", html);
    first.update(viewport());
    first
        .load_font("first.woff", include_bytes!("../../../fonts/InterSubset.woff"))
        .unwrap();
    assert!(first.wanted_fonts().is_empty());
    step(&mut first, |_| {});
    assert!(width(&first, "text") < 80.0);
    let mut original = Document::from_html("woff.html", html);
    original
        .load_font("first.woff", include_bytes!("../../../fonts/InterSubset.ttf"))
        .unwrap();
    original.update(viewport());
    assert_eq!(width(&first, "text"), width(&original, "text"));
}

#[test]
fn a_font_face_draws_its_familys_text_from_the_first_file_that_loads() {
    let html = r#"<html><head><style>
        @font-face { font-family: Box; src: url(gone.woff2) format("woff2"), url("fonts/ahem.ttf") }
        body { margin: 0; font-size: 10px }
        span { display: inline-block }
        #box { font-family: Box, sans-serif }
    </style></head><body><span id="box">xxxx</span> <span id="plain" style="font-family: sans-serif">xxxx</span></body></html>"#;
    let mut doc = Document::from_html("faces.html", html);
    assert_eq!(doc.wanted_fonts(), ["gone.woff2"]);
    step(&mut doc, |_| {});
    let before = width(&doc, "box");
    assert_eq!(before, width(&doc, "plain"), "drawn in the next font while it loads");
    let mut read = Vec::new();
    doc.load_fonts_with(|src| {
        read.push(src.to_string());
        match src {
            "fonts/ahem.ttf" => Ok(AHEM.to_vec()),
            _ => Err("not here".into()),
        }
    });
    assert_eq!(read, ["gone.woff2", "fonts/ahem.ttf"]);
    assert!(doc.wanted_fonts().is_empty());
    assert!(
        doc.diagnostics().is_empty(),
        "the next file loaded: {:?}",
        doc.diagnostics()
    );
    step(&mut doc, |_| {});
    assert_eq!(width(&doc, "box"), 40.0, "Ahem's glyphs are 1em squares");
    assert_eq!(width(&doc, "plain"), before);
}

#[test]
fn a_woff2_face_for_some_characters_draws_those_and_the_next_font_the_rest() {
    let html = r#"<html><head><style>
        @font-face { font-family: Part; src: url(part.woff2) format("woff2"); unicode-range: U+41 }
        p { font-family: Part, sans-serif }
    </style></head><body><p>AB</p></body></html>"#;
    let mut doc = Document::from_html("faces.html", html);
    doc.load_fonts_with(|_| Ok(SUBSET.to_vec()));
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    step(&mut doc, |_| {});
    let list = &doc.current().unwrap().display_list;
    let fonts: Vec<_> = list
        .cmds
        .iter()
        .filter_map(|c| match c {
            Cmd::Glyphs { font, .. } => Some(*font),
            _ => None,
        })
        .collect();
    assert_eq!(fonts.len(), 2, "A from the face, B from the built-in");
    assert_ne!(fonts[0], fonts[1]);
    assert!(list.glyphs.iter().all(|g| g.glyph != 0));
}

#[test]
fn what_picks_and_tunes_a_font_can_change_on_a_live_page() {
    let html = r#"<html><head><style>
        @font-face { font-family: Var; src: url(var.ttf) }
        @font-face { font-family: Flat; src: url(flat.ttf); font-weight: 400; font-style: normal }
        @font-face { font-family: Flat; src: url(wide.ttf); font-weight: 400; font-style: normal; font-width: 150% }
        span { display: inline-block }
        #var { font-family: Var } #flat { font-family: Flat }
        .axes #var { font-variation-settings: "wght" 900 }
        .bold { font-weight: 700 }
        .plain { font-synthesis: none }
        .wide { font-width: 140% }
        .lean { font-style: oblique 20deg }
        .big { font-size: 40px }
    </style></head><body><p id="p"><span id="var">AoA</span> <span id="flat">AoA</span></p></body></html>"#;
    let mut doc = Document::from_html("faces.html", html);
    doc.load_fonts_with(|src| {
        Ok(match src {
            "wide.ttf" => AHEM.to_vec(),
            _ => crate::text::font_file(SUBSET).unwrap().into_owned(),
        })
    });
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    step(&mut doc, |_| {});
    let p = doc.element_by_id("p").unwrap();
    let (var, flat) = (width(&doc, "var"), width(&doc, "flat"));
    let mut with = |class: &str| {
        step(&mut doc, |doc| {
            doc.set_attr(p, "class", Some(class));
        });
        (width(&doc, "var"), width(&doc, "flat"))
    };
    assert!(with("axes").0 > var, "heavier letters are wider");
    let bold = with("bold");
    assert_eq!(
        (bold.0 > var, bold.1),
        (true, flat),
        "made bold keeps the letters' room"
    );
    assert_eq!(with("bold plain"), (bold.0, flat));
    assert_eq!(with("wide"), (var, 48.0), "the wide face's 1em squares");
    with("lean");
    with("lean big bold");
    assert_eq!(with(""), (var, flat));
}

#[test]
fn a_font_s_size_and_lines_can_be_adjusted_on_a_live_page() {
    let html = r#"<html><head><style>
        @font-face { font-family: Own; src: url(ahem.ttf) }
        @font-face { font-family: Half; src: url(ahem.ttf); size-adjust: 50% }
        @font-face { font-family: Tall; src: url(ahem.ttf); ascent-override: 200%; descent-override: 50% }
        body { font-size: 10px }
        div { display: inline-block; font-family: Own; vertical-align: top }
        #half { font-family: Half } #tall { font-family: Tall }
        #units { display: block; width: 3ex; height: 2em; padding: 0 }
        .twice { font-size-adjust: 1.6 }
        .kept { font-size-adjust: cap-height from-font }
        .none { font-size-adjust: 0 }
        .off div { font-size-adjust: initial }
        .big { font-size: 40px }
    </style></head><body id="b"><div id="own">XX</div><div id="half">XX</div><div id="tall">XX</div>
        <div id="units">X</div></body></html>"#;
    let mut doc = Document::from_html("faces.html", html);
    doc.load_fonts_with(|_| Ok(AHEM.to_vec()));
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    step(&mut doc, |_| {});
    let body = doc.element_by_id("b").unwrap();
    let mut with = |class: &str| {
        step(&mut doc, |doc| {
            doc.set_attr(body, "class", Some(class));
        });
        let size = |id: &str| {
            let node = doc.element_by_id(id).unwrap();
            let r = doc.current().unwrap().layout.box_of(node).unwrap().rect;
            [r.w, r.h].map(|v| (v * 10.0).round() / 10.0)
        };
        ["own", "half", "tall", "units"].map(size)
    };
    // Ahem's letters are squares of an em, eight tenths of it over the baseline; an `x` is as tall as that.
    let plain = [[20.0, 10.0], [10.0, 5.0], [20.0, 25.0], [24.0, 20.0]];
    assert_eq!(with(""), plain);
    assert_eq!(with("twice"), [[40.0, 20.0], [40.0, 20.0], [40.0, 50.0], [48.0, 20.0]]);
    // The body's own font isn't Ahem: its capitals' height is what's inherited.
    let kept = with("kept");
    assert!(kept[0][0] < 20.0 && kept[0] == kept[1], "{kept:?}");
    assert_eq!(with("none")[0], [0.0, 0.0]);
    assert_eq!(with("twice off"), plain);
    with("twice big");
    assert_eq!(with(""), plain);
}

#[test]
fn letters_adjusted_to_any_size_say_how_big_they_are_drawn() {
    let page = |css: &str| {
        let html = format!(
            "<style>@font-face {{ font-family: Big; src: url(ahem.ttf); size-adjust: 99999% }}
             @font-face {{ font-family: Own; src: url(ahem.ttf) }} p {{ margin: 0; {css} }}</style><p id=p>w</p>"
        );
        let mut doc = Document::from_html("faces.html", &html);
        doc.load_fonts_with(|_| Ok(AHEM.to_vec()));
        doc.update(viewport());
        doc
    };
    let run = |doc: &Document| {
        let list = &doc.current().unwrap().display_list;
        let cmds = &mut list.cmds.iter();
        cmds.find_map(|c| match c {
            &Cmd::Glyphs { font, size, .. } => Some((font, size)),
            _ => None,
        })
        .unwrap()
    };
    let (own, _) = run(&page("font: 20px Own"));
    for (css, size) in [
        ("font: 20px Big", 19999.8),
        ("font: 100px Own; font-size-adjust: 1e38", 100_000.0),
        ("font: 20px Own; font-size-adjust: 1.6", 40.0),
    ] {
        let mut doc = page(css);
        let (font, drawn) = run(&doc);
        assert!((drawn / size - 1.0).abs() < 1e-3, "{css}: {drawn}");
        assert!(
            font == own || css.contains("Big"),
            "{css}: one font's letters, whatever its size"
        );
        // Drawn from its letters' fields, as text of that `font-size` is.
        let frame = doc.frame(Viewport {
            width: 60.0,
            height: 60.0,
            auto_height: false,
        });
        let image = doc.render(&frame, 1.0);
        assert!((image.width, image.height) == (60, 60), "{css}");
        // Changed in place, it's drawn as a page that starts so.
        let p = doc.element_by_id("p").unwrap();
        step(&mut doc, |doc| {
            doc.set_text(p, "xw");
        });
        step(&mut doc, |doc| {
            doc.set_attr(p, "style", Some("color: red"));
        });
        assert_eq!(run(&doc), (font, drawn), "{css}");
    }
}

#[test]
fn a_font_face_none_of_whose_files_loads_is_an_error() {
    let html = r#"<html><head><style>
        @font-face { font-family: Gone; src: url(a.ttf), url(b.woff2) }
        @font-face { font-family: Junk; src: url(junk.ttf) }
        p { font-family: Gone, Junk, sans-serif }
    </style></head><body><p>x</p></body></html>"#;
    let mut doc = Document::from_html("faces.html", html);
    doc.load_fonts_with(|src| match src {
        "junk.ttf" => Ok(b"not a font at all".to_vec()),
        _ => Err("not here".into()),
    });
    let messages: Vec<_> = doc.diagnostics().iter().map(|d| (d.code, d.message.clone())).collect();
    assert_eq!(messages.len(), 2, "{messages:?}");
    assert!(messages.iter().all(|(c, _)| *c == "missing-font"));
    let says = |family: &str, why: &str| messages.iter().any(|(_, m)| m.contains(family) && m.contains(why));
    assert!(says("`Gone`", "`a.ttf`: not here; `b.woff2`: not here"), "{messages:?}");
    assert!(says("`Junk`", "not a font file"), "{messages:?}");
    assert!(doc.wanted_fonts().is_empty(), "each tried once");
    step(&mut doc, |_| {});
}

#[test]
fn the_first_font_covering_space_sets_the_ex_and_line_height() {
    let html = r#"<style>
        @font-face { font-family: Part; src:url(part.ttf); unicode-range:U+0042; ascent-override: 200% }
        @font-face { font-family: Full; src:url(full.woff) }
        div { font: 24px Full; width:10ex }
        #mixed { font-family: Part, Full }
    </style><div id="mixed">A</div><div id="plain">A</div>"#;
    let mut doc = Document::from_html("metrics.html", html);
    doc.load_fonts_with(|src| {
        Ok(if src == "part.ttf" {
            AHEM.to_vec()
        } else {
            include_bytes!("../../../fonts/InterSubset.woff").to_vec()
        })
    });
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    step(&mut doc, |_| {});
    let size = |id| {
        let node = doc.element_by_id(id).unwrap();
        let r = doc.current().unwrap().layout.box_of(node).unwrap().rect;
        (r.w, r.h)
    };
    assert_eq!(size("mixed"), size("plain"));
}

#[test]
fn inline_boxes_keep_their_fraction_of_the_line_when_text_moves() {
    let mut doc = Document::from_html(
        "inline.html",
        r#"<style>
        body { margin: 0 }
        span { display: inline-block; font: 16px sans-serif }
    </style><div><span id="before"></span>i<span id="after">A</span></div>"#,
    );
    let before = doc.element_by_id("before").unwrap();
    let after = doc.element_by_id("after").unwrap();
    for x in [12.25, 13.75, 12.0, 12.5, 12.25] {
        step(&mut doc, |doc| {
            doc.set_attr(before, "style", Some(&format!("width:{x}px")))
        });
        let frame = doc.current().unwrap();
        let list = &frame.display_list;
        let (origin, g) = list
            .cmds
            .iter()
            .rev()
            .find_map(|c| match c {
                Cmd::Glyphs { origin, glyphs, .. } if glyphs.start < glyphs.end => {
                    Some((*origin, list.glyphs[glyphs.start as usize]))
                }
                _ => None,
            })
            .unwrap();
        let left = frame.layout.box_of(after).unwrap().rect.x;
        assert!(left > x);
        assert_eq!(origin[0].fract(), 0.0);
        assert_eq!(origin[0] + g.x, left);
    }
}
