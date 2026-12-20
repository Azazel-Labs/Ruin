use super::*;
use crate::paint::Paint;
use crate::style::{
    computed::DecorationThickness,
    values::{Color, Length},
};

fn fills(doc: &Document, color: u32) -> Vec<Rect> {
    doc.current()
        .unwrap()
        .display_list
        .flattened()
        .cmds
        .iter()
        .filter_map(|cmd| match cmd {
            Cmd::Fill {
                shape,
                paint: Paint::Solid(c),
                ..
            } if *c == Color::from_hex(color) => Some(shape.rect),
            _ => None,
        })
        .collect()
}

#[test]
fn thickness_syntax_matches_browser_except_documented_new_draft_width_keywords() {
    use crate::style::{props::parse, token::tokenize};
    let oracle = include_str!("../../../../../docs/fixtures/decoration-thickness-oracle.txt");
    let mut checked = 0;
    for row in oracle.lines().filter(|r| r.starts_with("value|")) {
        let cols: Vec<_> = row.split('|').collect();
        let supported = parse("text-decoration-thickness", &tokenize(cols[1])).is_ok();
        let draft_width = matches!(cols[1], "thin" | "medium" | "thick");
        assert_eq!(supported, cols[2] == "true" || draft_width, "{row}");
        checked += 1;
    }
    assert_eq!(checked, 13);
}

#[test]
fn originating_thickness_survives_descendants_and_independent_decoration_lines() {
    let mut doc = Document::from_html(
        "thickness.html",
        "<style>body{margin:0}#a{font-size:20px;text-decoration:underline red 10%;text-decoration-skip-ink:none}#b{font-size:40px;text-decoration:overline blue;text-decoration-thickness:inherit}#c{font-size:10px;text-decoration-thickness:50px}</style><div id='a'>base <span id='b'>large <i id='c'>small</i></span></div>",
    );
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert!(fills(&doc, 0xff0000).iter().all(|r| r.h == 2.0));
    assert_eq!(fills(&doc, 0xff0000).len(), 3);
    assert_eq!(fills(&doc, 0x0000ff).len(), 2);
    assert!(fills(&doc, 0x0000ff).iter().all(|r| r.h == 4.0));
    let b = doc.element_by_id("b").unwrap();
    let c = doc.element_by_id("c").unwrap();
    let styles = &doc.current().unwrap().styles;
    assert!(Arc::ptr_eq(
        styles.get(b).unwrap().decorations.overline.as_ref().unwrap(),
        styles.get(c).unwrap().decorations.overline.as_ref().unwrap()
    ));
    // A descendant's explicit thickness cannot resize an ancestor's decoration.
    step(&mut doc, |d| {
        d.set_attr(c, "style", Some("text-decoration-thickness:100px"));
    });
    assert!(fills(&doc, 0x0000ff).iter().all(|r| r.h == 4.0));
    // All lines from one declaration share a single immutable record.
    step(&mut doc, |d| {
        d.set_attr(
            b,
            "style",
            Some("text-decoration:underline overline line-through blue 7px"),
        );
    });
    let ds = &doc.current().unwrap().styles.get(b).unwrap().decorations;
    assert!(Arc::ptr_eq(
        ds.underline.as_ref().unwrap(),
        ds.overline.as_ref().unwrap()
    ));
    assert!(Arc::ptr_eq(
        ds.underline.as_ref().unwrap(),
        ds.line_through.as_ref().unwrap()
    ));
    assert!(fills(&doc, 0x0000ff).iter().all(|r| r.h == 7.0));
}

#[test]
fn explicit_inheritance_freezes_lengths_but_preserves_percentages_and_calc() {
    let mut doc = Document::from_html(
        "inherit.html",
        "<style>#a{font-size:20px;text-decoration-thickness:.2em}#b{font-size:40px;text-decoration:underline red;text-decoration-thickness:inherit}</style><div id='a'><span id='b'>sample</span></div>",
    );
    doc.update(viewport());
    let a = doc.element_by_id("a").unwrap();
    let b = doc.element_by_id("b").unwrap();
    assert_eq!(
        doc.current().unwrap().styles.get(b).unwrap().text_decoration_thickness,
        DecorationThickness::Length(Length::Px(4.0))
    );
    assert_eq!(fills(&doc, 0xff0000)[0].h, 4.0);
    for (value, expected) in [("20%", 8.0), ("calc(.1em + 10%)", 6.0), ("from-font", 2.0)] {
        step(&mut doc, |d| {
            d.set_attr(a, "style", Some(&format!("text-decoration-thickness:{value}")));
        });
        if value != "from-font" {
            assert_eq!(fills(&doc, 0xff0000)[0].h, expected);
        }
    }
    step(&mut doc, |d| {
        d.set_attr(b, "style", Some("text-decoration-thickness:initial"));
    });
    assert_eq!(
        doc.current().unwrap().styles.get(b).unwrap().text_decoration_thickness,
        DecorationThickness::Auto
    );
    step(&mut doc, |d| {
        d.set_attr(b, "style", Some("text-decoration-thickness:unset"));
    });
    assert_eq!(
        doc.current().unwrap().styles.get(b).unwrap().text_decoration_thickness,
        DecorationThickness::Auto
    );
}

#[test]
fn thickness_repaints_matches_fresh_frames_and_cpu_pixels() {
    let mut doc = Document::from_html(
        "pixels.html",
        "<style>body{margin:0;background:white}#a{font-size:20px;line-height:3;text-decoration:underline red 2px;width:150px}</style><div id='a'>sample</div>",
    );
    doc.update(viewport());
    let node = doc.element_by_id("a").unwrap();
    for (value, expected) in [
        ("8px", 8.0),
        ("20%", 4.0),
        ("calc(1px + 10%)", 3.0),
        ("0", 1.0),
        ("-8px", 1.0),
        ("thin", 1.0),
        ("thick", 5.0),
    ] {
        let damage = step(&mut doc, |d| {
            d.set_attr(node, "style", Some(&format!("text-decoration-thickness:{value}")));
        });
        assert!(matches!(damage, Damage::Paint(_) | Damage::None), "{damage:?}");
        let rect = fills(&doc, 0xff0000)[0];
        assert_eq!(rect.h, expected, "{value}");
        let frame = doc.current().unwrap().clone();
        let image = doc.render(&frame, 1.0);
        assert_eq!(
            image.pixel((rect.x + rect.w * 0.5) as u32, (rect.y + rect.h * 0.5) as u32),
            [255, 0, 0, 255]
        );
    }
}

#[test]
fn from_font_uses_the_originating_first_available_font_even_without_own_text() {
    let mut doc = Document::from_html(
        "font.html",
        "<style>#a{font-family:Inter;font-size:100px;text-decoration:underline red from-font}#b{font-size:10px;font-family:missing;font-weight:900}</style><div id='a'><span id='b'>small</span></div>",
    );
    doc.update(viewport());
    let a = doc.element_by_id("a").unwrap();
    let b = doc.element_by_id("b").unwrap();
    let original = fills(&doc, 0xff0000)[0].h;
    assert!(original > 1.0);
    step(&mut doc, |d| {
        d.set_attr(b, "style", Some("font-size:200px"));
    });
    assert_eq!(fills(&doc, 0xff0000)[0].h, original);
    step(&mut doc, |d| {
        d.set_attr(a, "style", Some("font-size:200px"));
    });
    assert!(fills(&doc, 0xff0000)[0].h > original);
}

#[test]
fn viewport_units_variables_and_shorthand_reset_refresh_live_thickness() {
    let mut doc = Document::from_html(
        "viewport.html",
        "<style>#a{--size:1vw;text-decoration:underline red var(--size)}</style><div id='a'>sample</div>",
    );
    doc.update(viewport());
    let node = doc.element_by_id("a").unwrap();
    assert_eq!(fills(&doc, 0xff0000)[0].h, 8.0);
    let narrow = Viewport {
        width: 400.0,
        ..viewport()
    };
    doc.update(narrow);
    assert_eq!(fills(&doc, 0xff0000)[0].h, 4.0);
    let live = doc.current().unwrap().display_list.clone();
    assert_eq!(live, doc.frame(narrow).display_list);
    step(&mut doc, |d| {
        d.set_attr(node, "style", Some("--size:6px"));
    });
    assert_eq!(fills(&doc, 0xff0000)[0].h, 6.0);
    step(&mut doc, |d| {
        d.set_attr(node, "style", Some("text-decoration:underline red"));
    });
    assert_eq!(
        doc.current()
            .unwrap()
            .styles
            .get(node)
            .unwrap()
            .text_decoration_thickness,
        DecorationThickness::Auto
    );
}
