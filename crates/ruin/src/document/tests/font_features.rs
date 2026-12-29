use super::*;
use crate::text::FontFeatures;

fn drawn_runs(doc: &Document) -> Vec<Vec<(u32, f32, f32)>> {
    let list = &doc.current().unwrap().display_list;
    list.cmds
        .iter()
        .filter_map(|cmd| match cmd {
            Cmd::Glyphs { glyphs, .. } => {
                let run = list.run(*glyphs);
                let first = run.first()?;
                Some(run.iter().map(|g| (g.glyph, g.x - first.x, g.y - first.y)).collect())
            }
            _ => None,
        })
        .collect()
}

#[test]
fn each_feature_property_reaches_html_and_svg_drawing() {
    type Settings<'a> = &'a [([u8; 4], u32)];
    let cases: &[(&str, Settings<'_>)] = &[
        ("font-feature-settings:'ss01'", &[(*b"ss01", 1)]),
        ("font-kerning:none", &[(*b"kern", 0)]),
        ("font-variant-ligatures:no-contextual", &[(*b"calt", 0)]),
        (
            "font-variant-caps:all-small-caps;font-synthesis:none",
            &[(*b"smcp", 1), (*b"c2sc", 1)],
        ),
        ("font-variant-position:super", &[(*b"sups", 1)]),
        ("font-variant-numeric:slashed-zero", &[(*b"zero", 1)]),
        (
            "font-variant-east-asian:jis04 full-width ruby",
            &[(*b"jp04", 1), (*b"fwid", 1), (*b"ruby", 1)],
        ),
        ("font-variant-alternates:historical-forms", &[(*b"hist", 1)]),
        ("font-variant:sub tabular-nums", &[(*b"subs", 1), (*b"tnum", 1)]),
        ("font:small-caps 24px sans-serif;font-synthesis:none", &[(*b"smcp", 1)]),
    ];
    for &(css, settings) in cases {
        let html = format!(
            r#"<style>body {{margin:0;font-size:24px}} p {{margin:0}} .features {{{css}}}</style>
            <body><p class="features">AV 0123 -></p>
            <svg width="400" height="50"><text class="features" x="0" y="30">AV 0123 -&gt;</text></svg></body>"#
        );
        let mut doc = Document::from_html("features", &html);
        doc.update(viewport());
        assert!(doc.diagnostics().is_empty(), "{css}: {:?}", doc.diagnostics());
        let frame = doc.current().unwrap();
        let features = &frame.layout.texts[0].content.runs[0].features;
        assert_eq!(*features, FontFeatures::new(settings.iter().copied()), "{css}");
        let runs = drawn_runs(&doc);
        assert_eq!(runs.len(), 2, "{css}");
        assert_eq!(runs[0], runs[1], "HTML and SVG: {css}");
        assert_eq!(runs[0].len(), frame.layout.texts[0].paragraph.glyphs.len());
        for (drawn, shaped) in runs[0].iter().zip(&frame.layout.texts[0].paragraph.glyphs) {
            assert_eq!(drawn.0, shaped.glyph, "{css}");
        }
    }
}

#[test]
fn inherited_features_override_variants_and_update_like_a_fresh_frame() {
    let html = r#"<style>body{margin:0;font-size:24px} p{margin:0}
        .features{font-variant-numeric:slashed-zero;font-kerning:none}
        </style><body id="parent" class="features"><p id="p"><span>AV 0000</span></p>
        <svg width="300" height="40"><text x="0" y="30"><tspan>AV 0000</tspan></text></svg></body>"#;
    let mut doc = Document::from_html("features", html);
    doc.update(viewport());
    let parent = doc.element_by_id("parent").unwrap();
    let original = drawn_runs(&doc);
    assert_eq!(original[0], original[1]);
    for css in [
        "font-feature-settings:'zero' 0, 'kern' 1",
        "font-feature-settings:'ss01' 1; font-variant:normal; font-kerning:normal",
        "font-feature-settings:normal",
        "font:24px sans-serif",
        "font-variant:none",
        "font-variant:normal; font-kerning:none",
    ] {
        step(&mut doc, |d| {
            d.set_attr(parent, "style", Some(css));
        });
        let runs = drawn_runs(&doc);
        assert_eq!(runs[0], runs[1], "{css}");
        if css.starts_with("font-feature-settings:'zero' 0") {
            assert_ne!(runs[0], original[0]);
        }
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    }
    step(&mut doc, |d| {
        d.set_attr(parent, "style", None);
    });
    assert_eq!(drawn_runs(&doc), original);
}

/// The features of an element's text.
fn features_of(doc: &mut Document, node: NodeId) -> FontFeatures {
    let style = doc.current().unwrap().styles.get(node).unwrap().clone();
    let font = doc.engine.choose_for(&style).font;
    crate::layout::font_features(&style, &doc.engine, font)
}

#[test]
fn feature_cascade_inheritance_wide_keywords_and_font_resets() {
    let mut doc = Document::from_html(
        "cascade",
        r#"<style>
        @layer base, override;
        @layer base { #p {font-variant:super tabular-nums; font-feature-settings:'zero';font-kerning:none} }
        @layer override { #p {font-variant:normal;font-feature-settings:normal;font-kerning:normal}
            #p {font-variant:revert-layer;font-feature-settings:revert-layer;font-kerning:revert-layer} }
        #inherit {font:inherit} #unset {font:unset} #initial {font:initial}
        #reset {font:16px sans-serif}
        </style><div id="p"><span id="inherit">0</span><span id="unset">0</span><span id="initial">0</span><span id="reset">0</span></div>"#,
    );
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let expected = FontFeatures::new([(*b"sups", 1), (*b"tnum", 1), (*b"zero", 1), (*b"kern", 0)]);
    for (id, features) in [
        ("p", &expected),
        ("inherit", &expected),
        ("unset", &expected),
        ("initial", &FontFeatures::default()),
        ("reset", &FontFeatures::default()),
    ] {
        let node = doc.element_by_id(id).unwrap();
        assert_eq!(features_of(&mut doc, node), *features, "{id}");
    }
}

#[test]
fn feature_updates_match_serial_and_worker_layout() {
    let rows = (0..200).map(|i| format!("<p>AV 000 {i}</p>")).collect::<String>();
    let html = format!("<style>p{{margin:0}}</style><main id='root'>{rows}</main>");
    let mut serial = Document::from_html("features", &html);
    serial.set_jobs(Pool::serial());
    let mut workers = Document::from_html("features", &html);
    workers.set_jobs(Pool::new(crate::jobs::Scoped(4)));
    for css in [
        "font-feature-settings:'zero';font-kerning:none",
        "font-feature-settings:'ss01'",
        "font-feature-settings:normal",
    ] {
        for doc in [&mut serial, &mut workers] {
            let root = doc.element_by_id("root").unwrap();
            step(doc, |d| {
                d.set_attr(root, "style", Some(css));
            });
        }
        assert_eq!(
            serial.current().unwrap().display_list,
            workers.current().unwrap().display_list,
            "{css}"
        );
    }
}
