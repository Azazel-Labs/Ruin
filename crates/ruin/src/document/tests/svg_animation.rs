//! CSS animations and geometry of the shapes inside an svg: their transforms, opacity, dashes, centers and radii,
//! drawn at the clock's time.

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
fn css_sizes_a_rect() {
    let to = |k: f64| {
        format!(
            r#"<rect id="r" x="10" y="10" width="{}" height="{}" fill="red"/>"#,
            20.0 + 30.0 * k,
            30.0 * k
        )
    };
    matches_still(
        "@keyframes grow{from{width:20px;height:0}to{width:50px;height:50%}} rect{animation:grow 1s linear both}",
        r#"<rect x="10" y="10" width="20" height="10" fill="red"/>"#,
        |t| to(t.min(1.0)),
    );
    // A rule wins over the attribute, `auto` leaves it, and each change draws as a fresh frame does.
    let mut doc = Document::from_html("a.html", &page(".w{width:50px} .h{height:50%}", &to(0.0)));
    let rect = doc.element_by_id("r").unwrap();
    for (class, k) in [("w h", 1.0), ("", 0.0), ("h w", 1.0)] {
        step(&mut doc, |d| _ = d.set_attr(rect, "class", Some(class)));
        let mut s = Document::from_html("s.html", &page("", &to(k)));
        let (live, still) = (doc.frame(VP), s.frame(VP));
        assert!(doc.render(&live, 1.0).pixels == s.render(&still, 1.0).pixels, "{class}");
    }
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
fn svg_transform_attributes_share_the_computed_origin_and_reference_box() {
    for (css, origin) in [
        ("", "20 15"),
        ("", "20% 25%"),
        ("", "15pt 11.25pt"),
        ("rect{transform-box:fill-box}", "center"),
        ("rect{transform-box:fill-box}", "10"),
        ("rect{transform-origin:20px 15px}", "0 0"),
    ] {
        matches_still(
            css,
            &format!(
                r#"<rect x="10" y="10" width="15pt" height="7.5pt" fill="green" transform="scale(2)" transform-origin="{origin}"/>"#
            ),
            |_| r#"<rect x="0" y="5" width="40" height="20" fill="green"/>"#.into(),
        );
    }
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

#[test]
fn css_sets_a_shapes_geometry_over_its_attributes() {
    matches_still(
        "circle{cx:70px;cy:20px;r:15px} ellipse{rx:10px} rect{x:10%;y:50%;ry:4px}",
        r#"<circle cx="10" cy="10" r="5" fill="red"/><ellipse cx="20" cy="40" ry="6" fill="blue"/>
           <rect width="30" height="20" fill="green"/>"#,
        |_| {
            r#"<circle cx="70" cy="20" r="15" fill="red"/><ellipse cx="20" cy="40" rx="10" ry="6" fill="blue"/>
               <rect x="10" y="30" width="30" height="20" rx="4" ry="4" fill="green"/>"#
                .into()
        },
    );
}

#[test]
fn a_circles_radius_grows_with_a_keyframe_animation() {
    matches_still(
        "@keyframes grow{from{r:5px}to{r:25px}} circle{animation:grow 1s linear both}",
        r#"<circle cx="50" cy="30" r="2" fill="black"/>"#,
        |t| {
            format!(
                r#"<circle cx="50" cy="30" r="{}" fill="black"/>"#,
                5.0 + 20.0 * t.min(1.0)
            )
        },
    );
}

#[test]
fn a_rects_position_and_corners_animate_in_percentages_of_the_viewport() {
    matches_still(
        "@keyframes go{from{x:0%;rx:0px}to{x:50%;rx:5px}} rect{animation:go 1s linear both}",
        r#"<rect y="10" width="30" height="20" fill="purple"/>"#,
        |t| {
            let k = t.min(1.0);
            format!(
                r#"<rect x="{}" y="10" width="30" height="20" rx="{}" fill="purple"/>"#,
                50.0 * k,
                5.0 * k
            )
        },
    );
}

#[test]
fn a_shape_moves_with_a_transition_of_its_center() {
    let mut doc = Document::from_html(
        "a.html",
        &page(
            "circle{transition:cx 1s linear} .moved{cx:80px}",
            r#"<circle id="c" cx="20" cy="30" r="10"/>"#,
        ),
    );
    doc.set_time(0.0);
    doc.update(VP);
    let c = doc.element_by_id("c").unwrap();
    doc.set_attr(c, "class", Some("moved"));
    doc.update(VP);
    for time in [0.25, 0.5, 1.0, 1.5] {
        doc.set_time(time);
        doc.update(VP);
        let live = doc.current().unwrap().clone();
        assert_eq!(live.display_list, doc.frame(VP).display_list, "fresh at {time}");
        let cx = 20.0 + 60.0 * time.min(1.0);
        let mut s = Document::from_html("s.html", &page("", &format!(r#"<circle cx="{cx}" cy="30" r="10"/>"#)));
        let frame = s.frame(VP);
        let (a, b) = (doc.render(&live, 1.0), s.render(&frame, 1.0));
        let worst = a.pixels.iter().zip(&b.pixels).map(|(x, y)| x.abs_diff(*y)).max();
        assert!(worst <= Some(2), "at {time}: off by {worst:?}");
        assert_eq!(doc.hit_test(cx as f32, 30.0), Some(c), "hit at {time}");
    }
}

#[test]
fn a_changed_geometry_attribute_or_style_redraws_its_svg() {
    let mut doc = Document::from_html("a.html", &page("", r#"<circle id="c" cx="20" cy="30" r="10"/>"#));
    doc.frame(VP);
    let c = doc.element_by_id("c").unwrap();
    for (name, value) in [("r", "20"), ("cx", "60"), ("style", "cx: 30px; r: 5%")] {
        doc.set_attr(c, name, Some(value));
        doc.update(VP);
        let live = doc.current().unwrap().display_list.clone();
        assert_eq!(live, doc.frame(VP).display_list, "after {name}");
    }
    // 5% of the viewport's diagonal over the square root of 2: 5% of about 82.5.
    assert_eq!(doc.hit_test(30.0 + 3.5, 30.0), Some(c));
    assert_ne!(doc.hit_test(30.0 + 5.0, 30.0), Some(c));
}

/// The clock set back into an animation that ended, as a seek bar does, draws a shape or a group where it was then at
/// once, not an update later, and so does an animation played again.
#[test]
fn a_shape_is_drawn_at_once_when_the_clock_is_set_back() {
    let css = "@keyframes go{to{transform:translateX(60px)}} .go{animation:go 1s linear}";
    for shape in [
        r#"<rect class="go" id="s" width="20" height="10" fill="red"/>"#,
        r#"<g class="go" id="s"><rect width="20" height="10" fill="red"/></g>"#,
    ] {
        let mut doc = Document::from_html("a.html", &page(css, shape));
        doc.frame(VP);
        for time in [0.0, 0.5, 1.5, 0.3, 0.6, 2.0, 1.0, 0.9] {
            doc.set_time(time);
            doc.update(VP);
            let live = doc.current().unwrap().clone();
            assert_eq!(live.display_list, doc.frame(VP).display_list, "at {time}: {shape}");
        }
        doc.set_time(3.0);
        doc.update(VP);
        let s = doc.element_by_id("s").unwrap();
        doc.restart_animations(s);
        doc.update(VP);
        doc.set_time(3.5);
        doc.update(VP);
        let live = doc.current().unwrap().clone();
        assert_eq!(live.display_list, doc.frame(VP).display_list, "played again: {shape}");
    }
}

#[test]
fn svg_patterns_tile_before_the_shapes_transform_and_clip_to_its_edges() {
    // A translated grid starts before the shape. Its red tile fills beyond each tile's own right edge.
    matches_still(
        "",
        r##"<defs><pattern id="p" patternUnits="userSpaceOnUse" width="20" height="10" patternTransform="translate(5 0)">
            <rect x="10" width="60" height="10" fill="red"/>
            </pattern></defs>
            <rect x="2" y="4" width="36" height="20" transform="matrix(2 0 0 1 0 0)" fill="url(#p)"/>"##,
        |_| {
            r#"<rect x="4" y="4" width="6" height="20" fill="red"/>
               <rect x="30" y="4" width="20" height="20" fill="red"/>
               <rect x="70" y="4" width="6" height="20" fill="red"/>"#
                .into()
        },
    );
}

#[test]
fn svg_patterns_resolve_their_tiles_and_contents_independently() {
    for (attrs, width, height) in [
        ("", "10", "40"),
        (r#"patternContentUnits="objectBoundingBox""#, "0.25", "1"),
        (r#"viewBox="0 0 2 4""#, "1", "4"),
        (r#"viewBox="0 0 2 4" patternContentUnits="objectBoundingBox""#, "1", "4"),
    ] {
        matches_still(
            "",
            &format!(
                r##"<pattern id="p" width="50%" height="1" {attrs}>
                <rect width="{width}" height="{height}" fill="green"/>
                </pattern><rect x="10" y="8" width="40" height="40" fill="url(#p)"/>"##
            ),
            |_| {
                r#"<rect x="10" y="8" width="10" height="40" fill="green"/>
                   <rect x="30" y="8" width="10" height="40" fill="green"/>"#
                    .into()
            },
        );
    }
}

#[test]
fn empty_or_excessive_svg_patterns_are_bounded() {
    for width in ["0", "-2", "0.00000001"] {
        matches_still(
            "",
            &format!(
                r##"<pattern id="p" width="{width}" height="1">
                <rect width="50" height="40" fill="red"/></pattern>
                <rect width="40" height="40" fill="url(#p) blue"/>"##
            ),
            |_| String::new(),
        );
    }
}

#[test]
fn svg_pattern_cycles_use_the_invalid_paints_fallback_and_leave_other_tiles_alone() {
    for target in ["a", "b"] {
        let shapes = format!(
            r##"<defs>
            <pattern id="a" width="1" height="1"><rect width="20" height="20" fill="url(#{target}) green"/></pattern>
            <pattern id="b" width="1" height="1"><rect width="20" height="20" fill="url(#a) blue"/></pattern>
            </defs>
            <rect width="20" height="20" fill="url(#a)"/>
            <rect x="30" width="20" height="20" fill="url(#a)"/>"##
        );
        let color = if target == "a" { "green" } else { "blue" };
        matches_still("", &shapes, |_| {
            format!(
                r#"<rect width="20" height="20" fill="{color}"/><rect x="30" width="20" height="20" fill="{color}"/>"#
            )
        });
    }
}

#[test]
fn svg_patterns_stop_at_the_reference_depth_and_leave_the_next_shape_visible() {
    let mut shapes = String::new();
    for depth in 0..24 {
        shapes.push_str(&format!(
            r##"<pattern id="p{depth}" width="1" height="1">
            <rect width="20" height="20" fill="url(#p{})"/></pattern>"##,
            depth + 1
        ));
    }
    shapes.push_str(
        r##"<pattern id="p24" width="1" height="1"><rect width="20" height="20" fill="red"/></pattern>
        <rect width="20" height="20" fill="url(#p0)"/>
        <rect x="30" width="20" height="20" fill="url(#p24)"/>"##,
    );
    matches_still("", &shapes, |_| {
        r#"<rect x="30" width="20" height="20" fill="red"/>"#.into()
    });
}

#[test]
fn svg_patterns_preflight_the_whole_grid_and_clear_discarded_clips_between_updates() {
    let shapes = r##"<pattern id="p" width="1" height="1"><g><rect width="40" height="40" fill="red"/></g></pattern>
        <rect width="40" height="40" fill="url(#p)"/><rect x="50" width="10" height="10" fill="green"/>"##;
    let mut doc = Document::from_html("grid.html", &page("", shapes));
    let p = doc.element_by_id("p").unwrap();
    doc.update(VP);
    for (width, shown) in [
        ("0.004", false), // 250 by 250 tiles would run out of elements before the last row.
        ("0.005", false), // A group and its child already take three visits per tile.
        ("1e-39", false),
        ("1e39%", false),
        ("1px%", false),
        ("0", false),
        ("0.5", true),
    ] {
        doc.set_attr(p, "width", Some(width));
        doc.set_attr(p, "height", Some(width));
        doc.update(VP);
        let live = doc.current().unwrap().clone();
        assert!(live.display_list.cmds.len() < 50, "{width}");
        assert_eq!(live.display_list, doc.frame(VP).display_list, "{width}");
        let expected = if shown {
            r#"<rect width="40" height="40" fill="red"/><rect x="50" width="10" height="10" fill="green"/>"#
        } else {
            r#"<rect x="50" width="10" height="10" fill="green"/>"#
        };
        let mut reference = Document::from_html("ref.html", &page("", expected));
        let frame = reference.frame(VP);
        assert!(
            doc.render(&live, 1.0).pixels == reference.render(&frame, 1.0).pixels,
            "{width}"
        );
    }
}
