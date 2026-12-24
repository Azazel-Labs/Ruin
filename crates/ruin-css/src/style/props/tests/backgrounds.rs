use super::*;

fn styled(css: &[(&str, &str)], parent: &ComputedStyle) -> ComputedStyle {
    let mut s = ComputedStyle::default();
    for (name, value) in css {
        for d in parse_str(name, value).unwrap_or_else(|e| panic!("{name}: {value}: {e:?}")) {
            apply(&mut s, &d, parent, Root::default(), (800.0, 600.0));
        }
    }
    s
}

#[test]
fn layer_keywords_parse_as_lists() {
    let clip = |l: &[BgClip]| Decl::BackgroundClip(Some(l.into()));
    assert_eq!(
        parse_str("background-clip", "text, Padding-Box").unwrap(),
        [clip(&[BgClip::Text, BgClip::PaddingBox])]
    );
    assert_eq!(
        parse_str("background-clip", "border-box").unwrap(),
        [Decl::BackgroundClip(None)]
    );
    assert_eq!(
        parse_str("background-origin", "content-box, border-box").unwrap(),
        [Decl::BackgroundOrigin(Some(
            [BgBox::ContentBox, BgBox::BorderBox].into()
        ))]
    );
    assert_eq!(
        parse_str("background-attachment", "scroll, fixed, local").unwrap(),
        [Decl::BackgroundAttachment(Some(
            [BgAttachment::Scroll, BgAttachment::Fixed, BgAttachment::Local].into()
        ))]
    );
    assert_eq!(
        parse_str("background-blend-mode", "multiply, normal").unwrap(),
        [Decl::BackgroundBlendMode(Some(
            [BlendMode::Multiply, BlendMode::Normal].into()
        ))]
    );
    for (name, bad) in [
        ("background-clip", "text text"),
        ("background-clip", "text,"),
        ("background-origin", "text"),
        ("background-attachment", "sticky"),
        ("background-blend-mode", "plus-lighter"),
        ("background-position-x", "top"),
        ("background-position-y", "left 10px"),
        ("background-position-x", "left right"),
        ("background-position-x", "10px 10px"),
    ] {
        assert!(parse_str(name, bad).is_err(), "{name}: {bad}");
    }
}

#[test]
fn position_axes_take_edge_offsets() {
    let x = |l: &[Length]| Decl::BackgroundPositionX(Some(l.into()));
    assert_eq!(
        parse_str("background-position-x", "center, 10px, right").unwrap(),
        [x(&[Length::Percent(50.0), Length::Px(10.0), Length::Percent(100.0)])]
    );
    assert_eq!(
        parse_str("background-position-x", "left").unwrap(),
        [Decl::BackgroundPositionX(None)]
    );
    let [Decl::BackgroundPositionY(Some(l))] = &parse_str("background-position-y", "bottom 10px").unwrap()[..] else {
        panic!()
    };
    // 100% - 10px.
    assert_eq!(
        l[0].resolve(
            50.0,
            &ComputedStyle::default().length_ctx(Root::default(), (800.0, 600.0))
        ),
        40.0
    );
}

#[test]
fn position_axes_keep_the_other_and_repeat_to_both_lists() {
    let root = ComputedStyle::default();
    let s = styled(
        &[
            ("background-position", "1px 2px, 3px 4px"),
            ("background-position-x", "10px, 20px, 30px"),
        ],
        &root,
    );
    let at = s.background_position.as_deref().unwrap();
    // Two y values against three x values: six layers before both repeat.
    assert_eq!(at.len(), 6);
    for (k, &(x, y)) in at.iter().enumerate() {
        assert_eq!(x, Length::Px([10.0, 20.0, 30.0][k % 3]));
        assert_eq!(y, Length::Px([2.0, 4.0][k % 2]));
    }
    // Setting both back to the initial value is the initial list.
    let s = styled(
        &[
            ("background-position-y", "5px"),
            ("background-position-y", "top"),
            ("background-position-x", "0%"),
        ],
        &root,
    );
    assert_eq!(s.background_position, None);
    // The shorthand position sets both, and `-y: inherit` takes the parent's y alone.
    let parent = styled(&[("background-position", "7px 8px")], &root);
    let s = styled(
        &[("background-position", "1px 2px"), ("background-position-y", "inherit")],
        &parent,
    );
    assert_eq!(
        s.background_position.as_deref(),
        Some(&[(Length::Px(1.0), Length::Px(8.0))][..])
    );
}

#[test]
fn the_shorthand_takes_boxes_and_attachment_per_layer() {
    let root = ComputedStyle::default();
    let s = styled(
        &[
            ("background-blend-mode", "multiply"),
            (
                "background",
                "url(a) content-box fixed, linear-gradient(red, blue) border-box padding-box local",
            ),
        ],
        &root,
    );
    let l = s.background_layers.as_deref();
    assert_eq!(BackgroundLayers::origin(l, 0), BgBox::ContentBox);
    assert_eq!(BackgroundLayers::clip(l, 0), BgClip::ContentBox);
    assert_eq!(BackgroundLayers::attachment(l, 0), BgAttachment::Fixed);
    assert_eq!(BackgroundLayers::origin(l, 1), BgBox::BorderBox);
    assert_eq!(BackgroundLayers::clip(l, 1), BgClip::PaddingBox);
    assert_eq!(BackgroundLayers::attachment(l, 1), BgAttachment::Local);
    // The shorthand doesn't reset the blend mode.
    assert_eq!(BackgroundLayers::blend(l, 0), BlendMode::Multiply);
    // A color with no image is clipped as its one layer says; `text` is only a clip.
    let s = styled(&[("background", "red text")], &root);
    let l = s.background_layers.as_deref();
    assert_eq!(BackgroundLayers::clip(l, 0), BgClip::Text);
    assert_eq!(BackgroundLayers::origin(l, 0), BgBox::PaddingBox);
    // A last layer with a color and no image has its entry after the images' (the color's clip).
    let s = styled(&[("background", "url(a), red padding-box")], &root);
    let clip = s.background_layers.as_deref().and_then(|l| l.clip.as_deref());
    assert_eq!(clip, Some(&[BgClip::BorderBox, BgClip::PaddingBox][..]));
    let s = styled(&[("background", "url(a), red")], &root);
    assert_eq!(s.background_layers, None);
    // A plain shorthand resets them all to initial.
    let s = styled(&[("background-clip", "text"), ("background", "red")], &root);
    assert_eq!(s.background_layers, None);
    for bad in [
        "red text text",
        "red fixed local",
        "red border-box padding-box content-box",
    ] {
        assert!(parse_str("background", bad).is_err(), "{bad}");
    }
}

#[test]
fn layer_keywords_inherit_one_at_a_time() {
    let root = ComputedStyle::default();
    let parent = styled(
        &[("background-clip", "text"), ("background-attachment", "fixed")],
        &root,
    );
    let s = styled(
        &[("background-clip", "inherit"), ("background-origin", "border-box")],
        &parent,
    );
    let l = s.background_layers.as_deref();
    assert_eq!(BackgroundLayers::clip(l, 0), BgClip::Text);
    assert_eq!(BackgroundLayers::origin(l, 0), BgBox::BorderBox);
    assert_eq!(BackgroundLayers::attachment(l, 0), BgAttachment::Scroll);
    let s = styled(&[("background-clip", "text"), ("background-clip", "initial")], &parent);
    assert_eq!(s.background_layers, None);
}
