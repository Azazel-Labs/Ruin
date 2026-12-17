//! CSS animations of the shapes inside an svg: their transforms, opacity and dashes, drawn at the clock's time.

use super::*;

const VP: Viewport = Viewport {
    width: 120.0,
    height: 80.0,
    auto_height: false,
};

/// The page with `css` and `shape` in a 100x60 svg.
fn page(css: &str, shape: &str) -> String {
    format!(
        r#"<html><head><style>body{{margin:0;background:white}} {css}</style></head><body>
        <svg width="100" height="60" viewBox="0 0 100 60">{shape}</svg></body></html>"#
    )
}

/// `animated` at each of `times`, updated from the time before, against `still` (the shape as it is at that time)
/// drawn from scratch: the same pixels, and the live frame the same as a fresh one.
fn matches_still(css: &str, animated: &str, still: impl Fn(f64) -> String) {
    let mut doc = Document::from_html("a.html", &page(css, animated));
    doc.frame(VP);
    for time in [0.0, 0.25, 0.5, 0.75, 1.0, 2.0] {
        doc.set_time(time);
        doc.update(VP);
        let live = doc.current().unwrap().clone();
        assert_eq!(live.display_list, doc.frame(VP).display_list, "fresh at {time}");
        let mut s = Document::from_html("s.html", &page("", &still(time)));
        let frame = s.frame(VP);
        let (a, b) = (doc.render(&live, 1.0), s.render(&frame, 1.0));
        let worst = a.pixels.iter().zip(&b.pixels).map(|(x, y)| x.abs_diff(*y)).max();
        assert!(worst <= Some(2), "at {time}: off by {worst:?}");
    }
}

#[test]
fn svg_shapes_move_with_css_transform_animations_about_their_origin() {
    matches_still(
        "@keyframes go{from{transform:translate(0,0) rotate(0deg)}to{transform:translate(40px,10px) rotate(90deg)}}
         rect{animation:go 1s linear both}",
        r#"<rect x="10" y="10" width="20" height="10" fill="red"/>"#,
        |t| {
            let k = t.min(1.0);
            format!(
                r#"<rect x="10" y="10" width="20" height="10" fill="red" transform="translate({} {}) rotate({})"/>"#,
                40.0 * k,
                10.0 * k,
                90.0 * k
            )
        },
    );
}

#[test]
fn a_css_transform_takes_the_place_of_the_attribute() {
    matches_still(
        "circle{transform:translate(30px,0)}",
        r#"<circle cx="20" cy="30" r="10" fill="blue" transform="translate(5 5)"/>"#,
        |_| r#"<circle cx="50" cy="30" r="10" fill="blue"/>"#.into(),
    );
}

#[test]
fn transform_origin_of_an_svg_shape_is_in_its_user_units() {
    matches_still(
        "rect{transform-origin:20px 15px;transform:scale(2)}",
        r#"<rect x="10" y="10" width="20" height="10" fill="green"/>"#,
        |_| r#"<rect x="0" y="5" width="40" height="20" fill="green"/>"#.into(),
    );
}

#[test]
fn svg_shapes_fade_with_opacity_animations() {
    matches_still(
        "@keyframes fade{from{opacity:1}to{opacity:0}} g{animation:fade 1s linear both}",
        r#"<g><rect x="10" y="10" width="40" height="30" fill="black"/></g>"#,
        |t| {
            format!(
                r#"<g opacity="{}"><rect x="10" y="10" width="40" height="30" fill="black"/></g>"#,
                1.0 - t.min(1.0)
            )
        },
    );
}

#[test]
fn a_line_draws_on_as_its_dash_offset_animates_along_its_path_length() {
    let line = |offset: f64| {
        format!(
            r#"<path pathLength="1" d="M10 30 L90 30" stroke="black" stroke-width="6" fill="none"
                stroke-dasharray="1" style="stroke-dashoffset:{offset}"/>"#
        )
    };
    matches_still(
        "@keyframes draw{from{stroke-dashoffset:1}} path{animation:draw 1s linear both}",
        r#"<path pathLength="1" d="M10 30 L90 30" stroke="black" stroke-width="6" fill="none" stroke-dasharray="1"/>"#,
        |t| line(1.0 - t.min(1.0)),
    );
}

#[test]
fn path_length_measures_dashes_along_the_shape() {
    // Half of a pathLength of 1 is half of the line's own 80 units.
    matches_still(
        "",
        r#"<path pathLength="1" d="M10 30 L90 30" stroke="black" stroke-width="6" fill="none"
            stroke-dasharray="0.5 1"/>"#,
        |_| r#"<path d="M10 30 L50 30" stroke="black" stroke-width="6" fill="none"/>"#.into(),
    );
}
