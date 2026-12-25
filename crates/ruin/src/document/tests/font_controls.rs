//! Variable fonts' axes, `@font-face`'s descriptors and what CSS says of a font beyond its family, size and weight,
//! drawn in a font whose rectangles say where on its axes it is (`fonts/axes`), and against what Chrome draws.

use super::*;

const FONT: &[u8] = include_bytes!("../../../fonts/axes/Axes.ttf");
const CASES: &str = include_str!("../../../fonts/axes/cases.txt");

fn document(descriptors: &str, style: &str, text: &str) -> Document {
    let html = format!(
        "<style>@font-face {{ font-family: F; src: url(axes.ttf); {descriptors} }}
        @font-face {{ font-family: G; src: url(plain.ttf) }}
        @font-face {{ font-family: H; src: url(axes.ttf) }}
        @font-face {{ font-family: I; src: url(inter.ttf) }}
        body {{ margin: 0 }}
        #t {{ position: absolute; left: 100px; top: 150px; font: 100px F; white-space: pre; {style} }}
        </style><div id='t'>{text}</div>"
    );
    let mut doc = Document::from_html("axes.html", &html);
    doc.load_fonts_with(|name| {
        Ok(match name {
            "plain.ttf" => PLAIN_FONT,
            "inter.ttf" => crate::text::INTER,
            _ => FONT,
        }
        .to_vec())
    });
    doc
}

fn viewport() -> Viewport {
    Viewport {
        width: 600.0,
        height: 500.0,
        auto_height: false,
    }
}

/// The size of the text's box, the edges of its ink from the box's top left corner, and how much ink there is.
#[derive(Debug)]
struct Drawn {
    size: [f32; 2],
    edges: Option<[f32; 4]>,
    ink: f32,
}

fn drawn(doc: &mut Document) -> Drawn {
    let frame = doc.frame(viewport());
    let r = frame.layout.box_of(doc.element_by_id("t").unwrap()).unwrap().rect;
    let image = doc.render(&frame, 1.0);
    let mut edges: Option<[f32; 4]> = None;
    let mut ink = 0.0;
    for (i, p) in image.pixels.as_chunks::<4>().0.iter().enumerate() {
        // Black text on nothing.
        let v = f32::from(p[3]) / 255.0;
        ink += v;
        if v < 0.5 {
            continue;
        }
        let (x, y) = ((i as u32 % image.width) as f32, (i as u32 / image.width) as f32);
        let e = edges.get_or_insert([f32::MAX, f32::MAX, 0.0, 0.0]);
        *e = [e[0].min(x), e[1].min(y), e[2].max(x + 1.0), e[3].max(y + 1.0)];
    }
    Drawn {
        size: [r.w, r.h],
        edges: edges.map(|[a, b, c, d]| [a - r.x, b - r.y, c - r.x, d - r.y]),
        ink,
    }
}

/// A box is within a tenth of a pixel wide and one high, as Chrome's lines are whole pixels, ink within a pixel, and as
/// much of it as an edge's worth of rounding allows.
fn agrees(ruin: &Drawn, chrome: &[f32]) -> bool {
    let size = (ruin.size[0] - chrome[0]).abs() < 0.1 && (ruin.size[1] - chrome[1]).abs() < 1.0;
    let Some(edges) = ruin.edges else {
        return size && chrome[2..6].iter().all(|v| v.is_infinite());
    };
    let near = edges.iter().zip(&chrome[2..6]).all(|(a, b)| (a - b).abs() <= 1.01);
    size && near && (ruin.ink - chrome[6]).abs() <= chrome[6].max(200.0) * 0.05
}

#[test]
fn fonts_are_drawn_as_chrome_draws_them() {
    let mut wrong = Vec::new();
    let mut seen = 0;
    for line in CASES.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
        let (asked, expected) = line.split_once("=>").unwrap();
        let differs = asked.starts_with('!');
        let mut parts = asked.trim_start_matches('!').split('|').map(str::trim);
        let (descriptors, style, text) = (parts.next().unwrap(), parts.next().unwrap(), parts.next().unwrap());
        let chrome: Vec<f32> = expected
            .split(|c: char| c == '|' || c.is_whitespace())
            .filter(|t| !t.is_empty())
            .map(|t| t.replace("Infinity", "inf").parse().unwrap())
            .collect();
        let mut doc = document(descriptors, style, text);
        let ruin = drawn(&mut doc);
        if !doc.diagnostics().is_empty() {
            wrong.push(format!("{asked}: {:?}", doc.diagnostics()));
        }
        if agrees(&ruin, &chrome) == differs {
            wrong.push(format!("{line}\n    Ruin: {ruin:?}"));
        }
        seen += 1;
    }
    assert!(seen > 90, "{seen} cases");
    assert!(wrong.is_empty(), "{} of {seen}:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn a_live_change_of_any_font_control_matches_a_fresh_frame() {
    let mut doc = document("", "", "<b>Ab</b> cd <i id='i'>e1</i>");
    doc.update(viewport());
    let t = doc.element_by_id("t").unwrap();
    let mut last = doc.current().unwrap().display_list.clone();
    for css in [
        "font-variation-settings: 'TALL' 50",
        "font-variation-settings: 'TALL' 100, 'wdth' 80",
        "font-stretch: condensed",
        "font-stretch: 180%",
        "font-optical-sizing: none",
        "font-size: 20px",
        "font-size: 40px; font-size-adjust: 0.8",
        "font-size: 40px; font-size-adjust: ch-width 0.4",
        "font-variant-caps: small-caps",
        "font-variant-caps: all-small-caps",
        "font-variant-caps: unicase",
        "font-variant-caps: small-caps; font-synthesis: none",
        "font-style: oblique 4deg",
        "font-style: italic",
        "",
    ] {
        step(&mut doc, |d| {
            d.set_attr(t, "style", Some(css));
        });
        assert!(doc.diagnostics().is_empty(), "{css}: {:?}", doc.diagnostics());
        let now = doc.current().unwrap().display_list.clone();
        assert_ne!(now.cmds.len() + now.glyphs.len(), 0);
        assert!(now != last, "{css} changes what's drawn");
        last = now;
    }
}

#[test]
fn text_edited_in_made_small_capitals_matches_a_fresh_frame() {
    let rows = |css: &str| {
        format!(
            "<style>p {{ margin: 0; {css} }}</style>{}",
            (0..6).map(|i| format!("<p id='p{i}'>1</p>")).collect::<String>()
        )
    };
    let mut doc = Document::from_html("caps.html", &rows("font-variant-caps: small-caps"));
    doc.update(viewport());
    for text in ["2", "ab", "aB c\u{301}", "ß", "", "Zz"] {
        step(&mut doc, |d| {
            for i in 0..6 {
                let p = d.element_by_id(&format!("p{i}")).unwrap();
                d.set_text(p, text);
            }
        });
        if text == "ß" {
            assert_eq!(doc.frame(viewport()).display_list.glyphs.len(), 12, "SS");
        }
    }
}

#[test]
fn a_mark_stays_with_the_letter_made_small() {
    let html = |t: &str| format!("<p id='p' style='font-variant-caps: small-caps'>{t}</p>");
    let mut doc = Document::from_html("caps.html", &html("e\u{301}X"));
    let frame = doc.frame(viewport());
    let content = &frame.layout.texts[0].content;
    assert_eq!(content.text.as_str(), "E\u{301}X");
    let sizes: Vec<_> = content.runs.iter().map(|r| (r.range.clone(), r.size)).collect();
    assert_eq!(sizes, [(0..3, 11.2), (3..4, 16.0)]);
}

const ALTERNATES: &str = include_str!("../../../fonts/axes/alternates.txt");
const MATCHING: &str = include_str!("../../../fonts/axes/matching.txt");
const PALETTES: &str = include_str!("../../../fonts/palettes/cases.txt");
const PALETTE_FONT: &[u8] = include_bytes!("../../../fonts/palettes/Palettes.ttf");

/// A page of `rules` with a letter in font `file`, `size` pixels.
fn ruled(file: &'static [u8], size: u32, rules: &str, style: &str) -> Document {
    let html = format!(
        "<style>@font-face {{ font-family: F; src: url(f.ttf) }}
        {rules}
        body {{ margin: 0 }}
        #t {{ position: absolute; left: 100px; top: 150px; font: {size}px F; {style} }}
        </style><div id='t'>a</div>"
    );
    let mut doc = Document::from_html("rules.html", &html);
    doc.load_fonts_with(|_| Ok(file.to_vec()));
    doc
}

/// Each case of `list`: its line, whether Ruin draws it otherwise, its rules and style, and what Chrome drew.
fn cases(list: &str) -> impl Iterator<Item = (&str, bool, &str, &str, &str)> {
    list.lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|line| {
            let (asked, expected) = line.split_once("=>").unwrap();
            let (rules, style) = asked.trim_start_matches('!').split_once('|').unwrap();
            (line, asked.starts_with('!'), rules, style, expected.trim())
        })
}

#[test]
fn named_alternates_and_a_familys_nearest_faces_are_drawn_as_chrome_draws_them() {
    let mut wrong = Vec::new();
    for (line, differs, rules, style, chrome) in cases(ALTERNATES).chain(cases(MATCHING)) {
        let chrome: Vec<f32> = chrome
            .split(|c: char| c == '|' || c.is_whitespace())
            .filter_map(|t| t.parse().ok())
            .collect();
        let mut doc = ruled(FONT, 100, rules, style);
        let ruin = drawn(&mut doc);
        assert!(doc.diagnostics().is_empty(), "{line}: {:?}", doc.diagnostics());
        if agrees(&ruin, &chrome) == differs {
            wrong.push(format!("{line}\n    Ruin: {ruin:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The colors a letter's left and right halves are painted.
fn halves(doc: &mut Document) -> String {
    let frame = doc.frame(viewport());
    let mut image = doc.render(&frame, 1.0);
    image.over(crate::style::values::Color::WHITE);
    let hex = |x| {
        let [r, g, b, _] = image.pixel(x, 170);
        format!("#{r:02x}{g:02x}{b:02x}")
    };
    format!("{} {}", hex(110), hex(130))
}

#[test]
fn palettes_are_painted_as_chrome_paints_them() {
    let mut wrong = Vec::new();
    for (line, differs, rules, style, chrome) in cases(PALETTES) {
        let mut doc = ruled(PALETTE_FONT, 40, rules, style);
        let ruin = halves(&mut doc);
        let told = !doc.diagnostics().is_empty();
        assert_eq!(told, rules.contains("currentColor"), "{line}: {:?}", doc.diagnostics());
        if (ruin == chrome) == differs {
            wrong.push(format!("{line}\n    Ruin: {ruin}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_live_change_of_palette_or_alternates_matches_a_fresh_frame() {
    let rules = "@font-palette-values --a { font-family: F; base-palette: 1 }
        @font-palette-values --b { font-family: F; override-colors: 0 #102030 }
        @media (max-width: 500px) { @font-palette-values --a { font-family: F; base-palette: 2 } }";
    let mut doc = ruled(PALETTE_FONT, 40, rules, "");
    doc.update(viewport());
    let t = doc.element_by_id("t").unwrap();
    let mut pages = Vec::new();
    for css in [
        "font-palette: --a",
        "font-palette: --b",
        "font-palette: dark",
        "font-palette: light",
        "",
    ] {
        step(&mut doc, |d| {
            d.set_attr(t, "style", Some(css));
        });
        pages.push(halves(&mut doc));
    }
    assert_eq!(
        pages,
        [
            "#0000ff #ffff00",
            "#102030 #00ff00",
            "#0000ff #ffff00",
            "#800000 #000080",
            "#ff0000 #00ff00"
        ]
    );
    // A rule that comes into effect with the page's size changes what the name means.
    doc.set_attr(t, "style", Some("font-palette: --a"));
    doc.update(viewport());
    let narrow = Viewport {
        width: 400.0,
        ..viewport()
    };
    doc.update(narrow);
    let live = doc.current().unwrap().display_list.clone();
    assert_eq!(live, doc.frame(narrow).display_list);
    let mut image = doc.render(&doc.current().unwrap().clone(), 1.0);
    image.over(crate::style::values::Color::WHITE);
    assert_eq!(image.pixel(110, 170), [128, 0, 0, 255]);
}

const EMOJI: &str = include_str!("../../../fonts/emoji/cases.txt");
const EMOJI_FONT: &[u8] = include_bytes!("../../../fonts/emoji/Emoji.ttf");
const PLAIN_FONT: &[u8] = include_bytes!("../../../fonts/emoji/Plain.ttf");

/// `text` in the emoji font, in a color none of its emoji are.
fn emoji_page(style: &str, text: &str) -> Document {
    let html = format!(
        "<style>@font-face {{ font-family: E; src: url(e.ttf) }}
        @font-face {{ font-family: P; src: url(p.ttf) }}
        body {{ margin: 0 }}
        #t {{ position: absolute; left: 100px; top: 150px; font: 100px E; color: #f0f; {style} }}
        </style><div id='t'>{text}</div>"
    );
    let mut doc = Document::from_html("emoji.html", &html);
    doc.load_fonts_with(|name| Ok(if name == "p.ttf" { PLAIN_FONT } else { EMOJI_FONT }.to_vec()));
    doc.add_fallback_font(&FallbackFont::new(PLAIN_FONT.to_vec()));
    doc
}

#[test]
fn emoji_are_drawn_as_chrome_draws_them() {
    let mut wrong = Vec::new();
    for (line, differs, style, text, chrome) in cases(EMOJI) {
        let mut doc = emoji_page(style, text.trim());
        let frame = doc.frame(viewport());
        let mut counts = std::collections::BTreeMap::new();
        for [r, g, b, a] in doc.render(&frame, 1.0).pixels.as_chunks::<4>().0 {
            if *a == 255 {
                *counts
                    .entry(format!("#{:x}{:x}{:x}", r >> 4, g >> 4, b >> 4))
                    .or_insert(0) += 1;
            }
        }
        let ruin = counts.into_iter().max_by_key(|c| c.1).map_or("none".into(), |c| c.0);
        assert_eq!(!doc.diagnostics().is_empty(), style.contains("text emoji"), "{line}");
        if (ruin == chrome) == differs {
            wrong.push(format!("{line}\n    Ruin: {ruin}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_live_change_of_how_emoji_are_drawn_matches_a_fresh_frame() {
    let mut doc = emoji_page("", "1 \u{2764} <b>\u{1f600}</b>");
    doc.update(viewport());
    let t = doc.element_by_id("t").unwrap();
    let mut pages = Vec::new();
    for css in ["text", "emoji", "unicode", "text", "normal"] {
        step(&mut doc, |d| {
            d.set_attr(t, "style", Some(&format!("font-variant-emoji: {css}")));
        });
        let frame = doc.frame(viewport());
        pages.push(doc.render(&frame, 1.0).pixels);
    }
    assert!(pages.windows(2).all(|p| p[0] != p[1]));
    assert!(pages[0] == pages[3]);
}

/// An emoji is drawn in a color font the text doesn't name, in the palette it asks for.
#[test]
fn an_emoji_of_another_font_takes_the_palette() {
    let rule = "</style><style>@font-palette-values --a { font-family: E; override-colors: 0 #102030 }
        #t { font-palette: --a; font-family: sans-serif }";
    let mut doc = emoji_page(&format!("}} {rule} #t {{"), "\u{1f600}");
    let frame = doc.frame(viewport());
    let r = frame.layout.box_of(doc.element_by_id("t").unwrap()).unwrap().rect;
    let image = doc.render(&frame, 1.0);
    let [r, g, b, _] = image.pixel((r.x + r.w / 2.0) as u32, (r.y + r.h / 2.0) as u32);
    assert_eq!([r, g, b], [0x10, 0x20, 0x30], "{:?}", doc.diagnostics());
}

/// Typing a character its font lacks, and taking it out again, matches a page that had it, with the shortcuts for text
/// alone in its run.
#[test]
fn a_live_change_of_what_a_font_lacks_matches_a_fresh_frame() {
    let mut doc = document(
        "unicode-range: U+41, U+78",
        "font-family: F, G, I; font-size-adjust: from-font",
        "xx",
    );
    doc.update(viewport());
    let t = doc.element_by_id("t").unwrap();
    for typed in ["Ax", "A\u{26ab}n", "An", "\u{26ab}", "n\u{301}A", "x"] {
        step(&mut doc, |d| {
            d.set_text(t, typed);
        });
    }
}

#[test]
fn a_live_change_of_language_matches_a_fresh_frame() {
    let mut doc = document("", "font-family: I", "<b id='b'>\u{15f}</b> \u{163}");
    doc.update(viewport());
    let of = |d: &Document, id| d.element_by_id(id).unwrap();
    let (t, b) = (of(&doc, "t"), of(&doc, "b"));
    let glyphs = |d: &Document| -> Vec<u32> {
        let list = &d.current().unwrap().display_list;
        list.glyphs.iter().map(|g| g.glyph).collect()
    };
    let cedillas = glyphs(&doc);
    let mut set = |node, name, value, romanian: bool| {
        step(&mut doc, |d| {
            d.set_attr(node, name, value);
        });
        assert_eq!(glyphs(&doc) != cedillas, romanian, "{name} {value:?}");
    };
    set(t, "lang", Some("ro"), true);
    set(t, "lang", Some("en"), false);
    set(b, "lang", Some("ro-MD"), true);
    set(b, "style", Some("font-language-override: 'TRK'"), false);
    set(b, "style", None, true);
    set(b, "lang", None, false);
    set(t, "style", Some("font-language-override: 'ROM'"), true);
}
