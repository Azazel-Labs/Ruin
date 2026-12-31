//! `-ruin-box-rendering`: the edges of boxes on whole pixels of the screen, or where layout has them.

use super::random_changes::unlike_fresh;
use super::*;

const CSS: &str = "body { margin: 0; -ruin-box-rendering: crisp-edges }";

/// A page of `css` and `body`, with crisp edges, on a screen of `dppx` device pixels per CSS pixel.
fn open(css: &str, body: &str, dppx: f32) -> Document {
    let html = format!("<html><head><style>{CSS} {css}</style></head><body id='body'>{body}</body></html>");
    let mut doc = Document::from_html("crisp.html", &html);
    doc.set_media_resolution(MediaResolution::dppx(dppx).unwrap());
    doc.update(viewport());
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    doc
}

/// The colors in the picture of `doc` on white at `dppx`, each with how many pixels have it.
fn colors(doc: &mut Document, dppx: f32) -> std::collections::BTreeMap<[u8; 4], usize> {
    let image = doc.render_on_white(&doc.current().unwrap().clone(), dppx);
    let mut all = std::collections::BTreeMap::new();
    for p in image.pixels.chunks(4) {
        *all.entry([p[0], p[1], p[2], p[3]]).or_insert(0) += 1;
    }
    all
}

const WHITE: [u8; 4] = [255; 4];
const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];
const SCREENS: [f32; 5] = [1.0, 1.25, 1.5, 2.0, 3.0];

/// Every kind of box: blocks, one in a group of its own, inline boxes, a table with its borders apart and one with them
/// collapsed, outlines, rules between columns, a replaced box, and one that's clipped.
const KINDS: &str = "<div class='b'></div><div class='b'><div class='b'></div><div class='b'></div></div>
    <p style='margin: 1.3px; font-size: 10.3px; color: transparent'><span class='i'>one</span> <span class='i'>two</span></p>
    <table style='border-spacing: 1.7px'><tr><td class='b'></td><td class='b'></td></tr></table>
    <table style='border-collapse: collapse'><tr><td class='b'></td><td class='b'></td></tr></table>
    <div style='outline: 1.6px solid #f00; outline-offset: 1.3px; width: 20.2px; height: 9.7px; margin: 5.4px'></div>
    <div style='columns: 2; column-gap: 7.3px; column-rule: 1.4px solid #f00; width: 55.5px'><div class='b'></div><div
      class='b'></div></div>
    <canvas width='9' height='7' class='b'></canvas>
    <div class='b' style='overflow: hidden'><div class='b' style='width: 90.7px'></div></div>";
const KIND_CSS: &str = "div, p, table { margin-left: 3.37px } .b { width: 21.3px; height: 7.7px; margin-top: 2.6px;
      border: 1.3px solid #f00; padding: 1.45px; background: #00f; background-clip: padding-box }
    .b .b { width: 5.2px; height: 2.3px } .i { border: 1.2px solid #f00; padding: 0.7px; background: #00f }";

/// All of a crisp page's boxes are of whole pixels: nothing is a mix of two colors.
#[test]
fn every_kind_of_box_has_sharp_edges() {
    for dppx in SCREENS {
        let mut doc = open(KIND_CSS, KINDS, dppx);
        let all = colors(&mut doc, dppx);
        let mixed: Vec<_> = all.iter().filter(|(c, _)| ![WHITE, RED, BLUE].contains(c)).collect();
        assert!(mixed.is_empty(), "at {dppx}: {mixed:?}");
        assert!(all[&RED] > 100 && all[&BLUE] > 100, "at {dppx}: {all:?}");
    }
    // The same page without it has soft ones.
    let mut doc = open(&format!("{KIND_CSS} body {{ -ruin-box-rendering: auto }}"), KINDS, 1.0);
    assert!(colors(&mut doc, 1.0).len() > 3);
}

/// Boxes that touch where they're laid out touch where they're drawn, whatever pixels they come to.
#[test]
fn boxes_that_touch_leave_no_gap() {
    let rows = "<div class='r'><i></i><i></i><i></i><i></i><i></i><i></i><i></i></div>".repeat(9);
    let css = ".r { display: flex; width: 100.3px; height: 5.37px } i { flex: 1; background: #f00 }";
    for dppx in SCREENS {
        let mut doc = open(css, &rows, dppx);
        let image = doc.render_on_white(&doc.current().unwrap().clone(), dppx);
        let (w, h) = ((100.3 * dppx + 0.5) as u32, (5.37 * 9.0 * dppx + 0.5) as u32);
        for y in 0..h {
            for x in 0..w {
                assert_eq!(image.pixel(x, y), RED, "{x}, {y} at {dppx}");
            }
        }
        assert_eq!(image.pixel(w, 0), WHITE, "at {dppx}");
    }
}

/// A border is as many whole pixels as fit in its width, and at least one, and takes that much room.
#[test]
fn borders_are_whole_pixels_wide() {
    for (dppx, width, drawn) in [
        (1.0, 1.9, 1.0),
        (1.0, 0.2, 1.0),
        (1.0, 0.0, 0.0),
        (1.5, 1.0, 1.0 / 1.5),
        (2.0, 1.9, 1.5),
        (2.0, 1.5, 1.5),
    ] {
        let doc = open(&format!("#a {{ border: {width}px solid }}"), "<div id='a'></div>", dppx);
        let a = doc.element_by_id("a").unwrap();
        let laid = doc.current().unwrap().layout.box_of(a).unwrap();
        assert!(
            (laid.border[0] - drawn).abs() < 1e-5,
            "{width} at {dppx}: {:?}",
            laid.border
        );
        assert!(
            (laid.rect.h - 2.0 * drawn).abs() < 1e-5,
            "{width} at {dppx}: {:?}",
            laid.rect
        );
    }
}

/// It's inherited, one element can have it or go without, and what isn't a value of it is an error.
#[test]
fn one_element_can_choose() {
    let css = "body { -ruin-box-rendering: auto } div { width: 10.5px; height: 10px; background: #f00 }
        #b { -ruin-box-rendering: crisp-edges } #d { -ruin-box-rendering: auto }";
    let body = "<div id='a'></div><div id='b'><div id='c'></div><div id='d'></div></div>";
    let doc = open(css, body, 1.0);
    let crisp = |id: &str| {
        doc.current()
            .unwrap()
            .styles
            .get(doc.element_by_id(id).unwrap())
            .unwrap()
            .crisp_edges
    };
    assert_eq!(["a", "b", "c", "d"].map(crisp), [0.0, 1.0, 1.0, 0.0]);
    let mut doc = Document::from_html(
        "bad.html",
        "<style>p { -ruin-box-rendering: pixelated }</style><p>a</p>",
    );
    doc.update(viewport());
    assert_eq!(doc.diagnostics().len(), 1);
}

/// A window moved to a screen of other pixels, and an element that starts to be crisp, are drawn as on a fresh page.
#[test]
fn it_follows_the_screen_and_the_class() {
    let mut doc = open(&format!("{KIND_CSS} .soft {{ -ruin-box-rendering: auto }}"), KINDS, 1.0);
    for dppx in [1.5, 2.0, 1.25, 1.0] {
        doc.set_media_resolution(MediaResolution::dppx(dppx).unwrap());
        assert_eq!(unlike_fresh(&mut doc, viewport()), 0, "at {dppx}");
        let all = colors(&mut doc, dppx);
        assert_eq!(all.len(), 3, "at {dppx}: {all:?}");
        let body = doc.element_by_id("body").unwrap();
        for on in [true, false] {
            doc.set_class(body, "soft", on);
            assert_eq!(unlike_fresh(&mut doc, viewport()), 0, "at {dppx}, soft: {on}");
        }
    }
}

/// A box that moves by less than a pixel is drawn where it was, then a whole pixel on, with what's in it.
#[test]
fn what_moves_does_so_by_whole_pixels() {
    let css = "#a { position: absolute; top: 0; left: 4px; width: 20px; height: 10px; background: #f00; padding: 3px }
        #a div { height: 4px; background: #00f }";
    let mut doc = open(css, "<div id='a'><div></div><div></div></div>", 1.0);
    let a = doc.element_by_id("a").unwrap();
    let mut left = Vec::new();
    for at in ["4.2px", "4.4px", "4.6px", "5.3px"] {
        doc.set_style(a, "left", Some(at));
        assert_eq!(unlike_fresh(&mut doc, viewport()), 0, "{at}");
        let image = doc.render_on_white(&doc.current().unwrap().clone(), 1.0);
        let first = |c| (0..60).find(|&x| image.pixel(x, 5) == c).unwrap();
        left.push((first(RED), first(BLUE)));
    }
    assert_eq!(left, [(4, 7), (4, 7), (5, 8), (5, 8)]);
}
