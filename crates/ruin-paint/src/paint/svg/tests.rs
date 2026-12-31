use super::bounds::STROKED;
use super::*;

/// Groups in each other, each clipped to a box of what's in it, round many uses of one path: it's stroked once for them
/// all, and not again when the page is drawn anew.
#[test]
fn a_path_is_stroked_once_for_the_boxes_around_it() {
    let page = |clip: &str, groups: usize, uses: usize| {
        format!(
            "<svg width='80' height='80'><defs><path id='p' stroke='red' stroke-width='4' d='M9 9q9 20 30 9'/></defs>{}{}{}</svg>",
            format!("<g clip-path='{clip}'>").repeat(groups),
            "<use href='#p'/>".repeat(uses),
            "</g>".repeat(groups),
        )
    };
    let stroked = |body: &str| {
        // On one thread, as it's counted there.
        crate::jobs::with_room_for(100, || {
            let before = STROKED.get();
            crate::paint::tests::draw_on(body, "", (80.0, 80.0).into());
            STROKED.get() - before
        })
    };
    for clip in ["circle()", "stroke-box", "circle() margin-box"] {
        assert_eq!(stroked(&page(clip, 1, 1)), 1, "{clip}");
        assert_eq!(stroked(&page(clip, 20, 30)), 1, "{clip}");
    }
    // Only a box with strokes needs them.
    for clip in ["circle() fill-box", "content-box", "circle() view-box", "none"] {
        assert_eq!(stroked(&page(clip, 20, 30)), 0, "{clip}");
    }
}

#[test]
fn view_boxes_fit_as_asked() {
    let content = Rect::new(10.0, 20.0, 200.0, 100.0);
    // Meet: scaled by the smaller ratio, centered.
    let t = viewport_transform(content, Some([0.0, 0.0, 10.0, 10.0]), Some(([0.5, 0.5], false)));
    assert_eq!(t, [10.0, 0.0, 0.0, 10.0, 60.0, 20.0]);
    // Slice: the larger, aligned to the start.
    let t = viewport_transform(content, Some([0.0, 0.0, 10.0, 10.0]), Some(([0.0, 0.0], true)));
    assert_eq!(t, [20.0, 0.0, 0.0, 20.0, 10.0, 20.0]);
    let t = viewport_transform(content, Some([5.0, 5.0, 10.0, 10.0]), None);
    assert_eq!(t, [20.0, 0.0, 0.0, 10.0, -90.0, -30.0]);
    assert_eq!(fit("xMaxYMin slice"), Some(Some(([1.0, 0.0], true))));
    assert_eq!(fit("xMidYMax"), Some(Some(([0.5, 1.0], false))));
    assert_eq!(fit("none"), Some(None));
    assert_eq!(fit("xMidYMad"), None);
}

#[test]
fn text_positions_take_the_first_of_a_list() {
    let p = parse(
        "text",
        &[("x", "10 20 30"), ("dx", "3,4"), ("y", "50%")],
        0,
        [100.0, 80.0],
        Geo::default(),
    );
    assert_eq!(p.role, Role::Text);
    assert_eq!(p.placed, [Some(10.0), Some(40.0)]);
    assert_eq!(p.shift, [3.0, 0.0]);
    let t = parse("tspan", &[], 0, [100.0, 80.0], Geo::default());
    assert_eq!((t.role, t.placed), (Role::Other, [None, None]));
}

#[test]
fn attributes_parse_into_shapes() {
    let p = parse(
        "rect",
        &[
            ("width", "50%"),
            ("height", "10"),
            ("fill", "currentColor"),
            ("stroke", "none"),
        ],
        0,
        [40.0, 40.0],
        Geo {
            radii: [Some(2.0), None],
            ..Geo::default()
        },
    );
    assert_eq!(p.role, Role::Shape);
    assert!(!p.path.unwrap().is_empty());
    let g = parse(
        "g",
        &[("opacity", "50%"), ("transform", "translate(3)"), ("fill", "bogus")],
        0,
        [1.0, 1.0],
        Geo::default(),
    );
    assert_eq!(g.transform.unwrap()[4], 3.0);
}
