//! The margins of blocks that meet.

use super::*;

/// `max-height` cuts a box short of what's in it, so the margin under what's in it isn't at the box's bottom edge, and
/// what's below doesn't move for it. One that leaves the box as high as it was changes nothing.
#[test]
fn a_margin_past_a_maximum_height_stays_in_its_box() {
    let html = "<html><body style='margin: 0'><div id='box'><div style='height: 50px; margin-bottom: 30px'></div></div>\
        <div id='below' style='height: 10px'></div></body></html>";
    let mut doc = Document::from_html("margins.html", html);
    step(&mut doc, |_| {});
    let (cut, below) = (doc.element_by_id("box").unwrap(), doc.element_by_id("below").unwrap());
    let y = |d: &Document| d.current().unwrap().layout.box_of(below).unwrap().rect.y;
    assert_eq!(y(&doc), 80.0);
    for (limit, at) in [
        ("40px", 40.0),
        ("50px", 80.0),
        ("100px", 80.0),
        ("none", 80.0),
        ("20px", 20.0),
    ] {
        step(&mut doc, |d| d.set_style(cut, "max-height", Some(limit)).unwrap());
        assert_eq!(y(&doc), at, "max-height: {limit}");
    }
}
