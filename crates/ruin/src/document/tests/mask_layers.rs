//! A mask's longhands, on one layer: `mask-position`, `mask-size`, `mask-repeat`, `mask-origin`, `mask-clip`,
//! `mask-mode` and `mask-composite`, and the `mask` shorthand that sets them.

use super::*;

const VP: Viewport = Viewport {
    width: 160.0,
    height: 120.0,
    auto_height: false,
};

/// A 100 by 100 blue div at the page's corner, with `style` on it, on white.
fn page(style: &str) -> String {
    format!(
        r#"<html><head><style>body{{margin:0;background:white}}</style></head><body id="body">
        <svg width="0" height="0" style="position:absolute"><mask id="black"><rect width="200" height="200" fill="black"/></mask></svg>
        <div id="d" style="width:100px;height:100px;background:blue;{style}"></div></body></html>"#
    )
}

fn blue(doc: &mut Document, x: u32, y: u32) -> bool {
    doc.update(VP);
    let frame = doc.current().unwrap().clone();
    let image = doc.render(&frame, 1.0);
    let i = 4 * (y * image.width + x) as usize;
    let [r, g, b] = [image.pixels[i], image.pixels[i + 1], image.pixels[i + 2]];
    r < 40 && g < 40 && b > 200
}

fn open(style: &str) -> Document {
    let doc = Document::from_html("a.html", &page(style));
    assert_eq!(doc.diagnostics(), &[], "{style}");
    doc
}

#[test]
fn a_mask_is_sized_placed_and_repeated_as_a_background_is() {
    let mut doc = open("mask: linear-gradient(black, black) center / 50px 50px no-repeat");
    assert!(blue(&mut doc, 50, 50));
    assert!(!blue(&mut doc, 10, 10));
    assert!(!blue(&mut doc, 80, 50));
    // It's hit where it shows, and what's under it elsewhere.
    assert_eq!(doc.hit_test(50.0, 50.0), doc.element_by_id("d"));
    assert_eq!(doc.hit_test(10.0, 10.0), doc.element_by_id("body"));
    let mut doc = open("mask-image: linear-gradient(to right, black 50%, transparent 50%); mask-size: 20px 20px");
    assert!(blue(&mut doc, 5, 50) && !blue(&mut doc, 15, 50) && blue(&mut doc, 25, 50));
    assert_eq!(doc.hit_test(15.0, 50.0), doc.element_by_id("body"));
    let mut doc = open("mask: linear-gradient(black, black) 0 0 / 20px 20px repeat-x");
    assert!(blue(&mut doc, 90, 10) && !blue(&mut doc, 90, 30));
}

#[test]
fn mask_origin_and_clip_pick_the_box_its_placed_in_and_cut_to() {
    let mut doc = open("padding:20px;width:60px;height:60px;mask:linear-gradient(black, black) content-box");
    assert!(blue(&mut doc, 50, 50));
    assert!(!blue(&mut doc, 10, 10), "the padding is cut away");
    // Placed in the content box but cut to the border box, a tile that doesn't repeat stops at the first.
    let mut doc = open(
        "padding:20px;width:60px;height:60px;mask:linear-gradient(black, black) 0 0 / 10px 10px no-repeat content-box border-box",
    );
    assert!(blue(&mut doc, 25, 25) && !blue(&mut doc, 35, 25) && !blue(&mut doc, 10, 10));
}

#[test]
fn mask_mode_masks_by_luminance_or_alpha() {
    let gradient = "linear-gradient(to right, white 50%, black 50%)";
    let mut doc = open(&format!("mask-image: {gradient}"));
    assert!(
        blue(&mut doc, 25, 50) && blue(&mut doc, 75, 50),
        "by its alpha: both opaque"
    );
    let mut doc = open(&format!("mask: {gradient} luminance"));
    assert!(blue(&mut doc, 25, 50) && !blue(&mut doc, 75, 50));
    assert_eq!(doc.hit_test(75.0, 50.0), doc.element_by_id("body"));
    // An svg mask of a black rect hides everything by its luminance, and nothing by its alpha.
    let mut doc = open("mask: url(#black)");
    assert!(!blue(&mut doc, 50, 50));
    let mut doc = open("mask: url(#black) alpha");
    assert!(blue(&mut doc, 50, 50));
}

#[test]
fn changes_to_the_mask_layer_draw_as_fresh_frames() {
    let mut doc = open("mask-image: linear-gradient(black, black)");
    doc.update(VP);
    let d = doc.element_by_id("d").unwrap();
    for (style, inside, outside) in [
        (
            "mask-image: linear-gradient(black, black); mask-size: 30px 30px; mask-repeat: no-repeat",
            (10, 10),
            (50, 50),
        ),
        (
            "mask-image: linear-gradient(black, black); mask-size: 30px 30px; mask-repeat: no-repeat; mask-position: right bottom",
            (90, 90),
            (10, 10),
        ),
        (
            "mask-image: linear-gradient(to right, white 50%, black 50%); mask-mode: luminance",
            (25, 50),
            (75, 50),
        ),
    ] {
        assert!(
            doc.set_attr(
                d,
                "style",
                Some(&format!("width:100px;height:100px;background:blue;{style}"))
            )
            .changed()
        );
        doc.update(VP);
        let live = doc.current().unwrap().display_list.clone();
        assert_eq!(live, doc.frame(VP).display_list, "{style}");
        assert!(blue(&mut doc, inside.0, inside.1), "{style}");
        assert!(!blue(&mut doc, outside.0, outside.1), "{style}");
    }
}

#[test]
fn mask_values_are_checked() {
    for good in [
        "mask: linear-gradient(black, white) center / 10px repeat-x padding-box content-box subtract luminance",
        "mask: none",
        "mask: url(#black) no-repeat border-box no-clip",
        "mask-composite: exclude",
        "mask-clip: no-clip",
        "mask-origin: view-box",
        "mask-mode: match-source",
        "mask-size: 10px, 20px",
        "mask-image: none, none",
        "mask: linear-gradient(black, white), linear-gradient(black, white)",
    ] {
        open(good);
    }
    for bad in [
        "mask-size: 10px,",
        "mask: linear-gradient(black, white), red",
        "mask-origin: no-clip",
        "mask-mode: luminance alpha",
        "mask: url(#black) url(#black)",
        "mask-repeat: sideways",
    ] {
        let doc = Document::from_html(
            "a.html",
            &format!("<html><head><style>div{{{bad}}}</style></head><body></body></html>"),
        );
        assert!(!doc.diagnostics().is_empty(), "{bad}");
    }
}
