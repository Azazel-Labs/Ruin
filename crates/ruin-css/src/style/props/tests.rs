use super::*;
use crate::style::token::tokenize;

mod backgrounds;
mod decor;
mod font_details;
mod font_features;
mod image;
mod image_set;
mod math;
mod mathml;
mod motion;
mod multicol;
mod ruby;
mod rules;
mod shapes;
mod skipping;
mod standard;
mod text;
mod text_box;
mod text_spacing;

fn parse_str(name: &str, value: &str) -> Result<Vec<Decl>, DeclError> {
    parse(name, &tokenize(value))
}

#[test]
fn table_names_are_unique_and_lowercase() {
    let mut names: Vec<_> = PROPERTIES.iter().map(|p| p.name).collect();
    assert!(
        names
            .iter()
            .all(|n| n.bytes().all(|b| b.is_ascii_lowercase() || b == b'-'))
    );
    names.sort();
    let n = names.len();
    names.dedup();
    assert_eq!(n, names.len());
}

#[test]
fn every_supported_property_parses_something() {
    let samples: &[(&str, &str)] = &[
        ("all", "initial"),
        ("corner-shape", "bevel"),
        ("corner-top-left-shape", "bevel"),
        ("corner-top-right-shape", "bevel"),
        ("corner-bottom-right-shape", "bevel"),
        ("corner-bottom-left-shape", "bevel"),
        ("corner-top-shape", "bevel"),
        ("corner-right-shape", "bevel"),
        ("corner-bottom-shape", "bevel"),
        ("corner-left-shape", "bevel"),
        ("corner-start-start-shape", "bevel"),
        ("corner-start-end-shape", "bevel"),
        ("corner-end-start-shape", "bevel"),
        ("corner-end-end-shape", "bevel"),
        ("corner-block-start-shape", "bevel"),
        ("corner-block-end-shape", "bevel"),
        ("corner-inline-start-shape", "bevel"),
        ("corner-inline-end-shape", "bevel"),
        ("quotes", "auto"),
        ("list-style-type", "decimal"),
        ("list-style-position", "outside"),
        ("list-style-image", "url(marker.png)"),
        ("list-style", "inside decimal url(marker.png)"),
        ("counter-reset", "a 1"),
        ("counter-increment", "a 2"),
        ("counter-set", "a 3"),
        ("-webkit-text-fill-color", "red"),
        ("-webkit-text-stroke", "thin red"),
        ("-webkit-text-stroke-width", "1px"),
        ("-webkit-text-stroke-color", "blue"),
        ("nav-left", "#target"),
        ("nav-down", "#target"),
        ("nav-right", "#target"),
        ("nav-up", "#target"),
        ("inset", "0"),
        ("shape-outside", "circle(20%) padding-box"),
        ("shape-margin", "5%"),
        ("shape-image-threshold", "50%"),
        ("image-tint", "currentColor"),
        ("border-image", "url(f.png) 8 fill / 4px round"),
        ("border-image-source", "none"),
        ("border-image-slice", "10% 4"),
        ("border-image-width", "auto 2"),
        ("border-image-outset", "1 2px"),
        ("border-image-repeat", "space"),
        ("animation-play-state", "paused"),
        ("aspect-ratio", "16 / 9"),
        ("aspect-ratio", "auto 16 / 9"),
        ("aspect-ratio", "2 auto"),
        ("aspect-ratio", "0 / 1"),
        ("flex-flow", "column wrap"),
        ("grid-auto-flow", "row dense"),
        ("border-style", "solid"),
        ("border-color", "red"),
        ("border-width", "1px"),
        ("font-family", "\"Inter\", sans-serif"),
        ("cursor", "pointer"),
        ("touch-action", "pan-y pinch-zoom"),
        ("window-drag", "move"),
        ("app-region", "no-drag"),
        ("-webkit-app-region", "drag"),
        ("-ruin-spatial-navigation-contain", "contain"),
        ("scrollbar-width", "thin"),
        ("scrollbar-color", "#888 transparent"),
        ("background", "red"),
        ("box-shadow", "none"),
        ("position", "absolute"),
        ("box-sizing", "border-box"),
        ("overflow", "hidden"),
        ("overflow-x", "hidden"),
        ("overflow-y", "hidden"),
        ("flex-direction", "column"),
        ("flex-wrap", "wrap"),
        ("font-style", "italic"),
        ("white-space", "nowrap"),
        ("visibility", "hidden"),
        ("object-fit", "cover"),
        ("object-position", "right 20%"),
        ("image-rendering", "pixelated"),
        ("fill-rule", "evenodd"),
        ("clip-rule", "evenodd"),
        ("clip-path", "circle(50%)"),
        ("mask-type", "alpha"),
        ("stroke-linecap", "round"),
        ("text-anchor", "middle"),
        ("dominant-baseline", "central"),
        ("baseline-source", "last"),
        ("stroke-linejoin", "bevel"),
        ("transform", "rotate(45deg)"),
        ("transform-origin", "left top"),
        ("perspective", "800px"),
        ("-ruin-spatial", "page"),
        ("-ruin-box-rendering", "crisp-edges"),
        ("perspective-origin", "left top"),
        ("backface-visibility", "hidden"),
        ("transform-style", "preserve-3d"),
        ("transform-box", "fill-box"),
        ("offset-path", "ray(45deg)"),
        ("offset-rotate", "reverse 10deg"),
        ("offset", "path('M0 0 H10') 50% auto"),
        ("text-overflow", "ellipsis"),
        ("block-ellipsis", "ellipsis"),
        ("continue", "collapse"),
        ("-webkit-box-orient", "vertical"),
        ("background-repeat", "no-repeat"),
        ("background-clip", "text"),
        ("background-origin", "content-box"),
        ("background-attachment", "fixed"),
        ("mask-repeat", "no-repeat"),
        ("mask-origin", "content-box"),
        ("mask-clip", "no-clip"),
        ("mask-mode", "luminance"),
        ("mask-composite", "add"),
        ("position-visibility", "no-overflow anchors-visible"),
        ("writing-mode", "vertical-rl"),
        ("text-orientation", "upright"),
        ("ruby-position", "under"),
        ("ruby-merge", "merge"),
        ("white-space-collapse", "preserve"),
        ("text-wrap-mode", "nowrap"),
        ("print-color-adjust", "exact"),
        ("color-scheme", "light dark"),
        ("animation-composition", "add"),
        ("animation-timeline", "scroll()"),
        ("animation-range", "entry 10% exit"),
        ("animation-range-start", "cover 10%"),
        ("animation-range-end", "contain"),
        ("scroll-timeline", "--a x"),
        ("scroll-timeline-name", "--a"),
        ("scroll-timeline-axis", "inline"),
        ("view-timeline", "--a y 10px"),
        ("view-timeline-name", "--a"),
        ("view-timeline-axis", "inline"),
        ("view-timeline-inset", "10% auto"),
        ("timeline-scope", "--a"),
        ("animation-trigger", "--a play pause"),
        ("timeline-trigger", "--a view() contain / cover"),
        ("timeline-trigger-name", "--a"),
        ("timeline-trigger-source", "view()"),
        ("timeline-trigger-activation-range", "entry 10% exit"),
        ("timeline-trigger-activation-range-start", "cover 10%"),
        ("timeline-trigger-activation-range-end", "contain"),
        ("timeline-trigger-active-range", "auto"),
        ("timeline-trigger-active-range-start", "cover 10%"),
        ("timeline-trigger-active-range-end", "contain"),
        ("timeline-trigger-range", "entry 10% exit / cover"),
        ("event-trigger", "--a click() / click()"),
        ("event-trigger-name", "--a"),
        ("event-trigger-source", "pointerdown()"),
        ("trigger-scope", "--a"),
        ("text-box", "trim-both cap alphabetic"),
        ("text-box-trim", "trim-start"),
        ("appearance", "host(brass-lever)"),
        ("text-box-edge", "ex alphabetic"),
        ("text-emphasis-position", "under left"),
        ("border-collapse", "collapse"),
        ("caption-side", "bottom"),
        ("empty-cells", "hide"),
        ("rule-overlap", "column-over-row"),
        ("column-rule-style", "solid, repeat(auto, dashed), double"),
        ("row-rule", "1px solid red, repeat(2, blue)"),
        ("rule-inset", "1px 10% / overlap-join"),
        ("field-sizing", "content"),
        ("scrollbar-gutter", "stable both-edges"),
        ("will-change", "transform, opacity"),
    ];
    for p in PROPERTIES.iter().filter(|p| p.status == Status::Supported) {
        let value = samples.iter().find(|(n, _)| *n == p.name).map(|(_, v)| *v);
        let candidates: Vec<&str> = match value {
            Some(v) => vec![v],
            None => vec![
                "0",
                "1",
                "auto",
                "red",
                "none",
                "normal",
                "1 / 3",
                "solid",
                "1px solid red",
                "center",
                "1s",
                "ease",
                "ltr",
            ],
        };
        assert!(
            candidates.iter().any(|v| parse_str(p.name, v).is_ok()),
            "{} accepts none of {candidates:?}",
            p.name
        );
        for value in candidates {
            let css = format!("@supports ({}:{value}) {{div {{width:1px}}}}", p.name);
            let sheet = crate::style::sheet::parse_sheet(
                &css,
                crate::dom::SourceId(0),
                0,
                crate::style::sheet::Origin::Author,
                &mut crate::dom::Atoms::default(),
                &mut Vec::new(),
            );
            assert_eq!(sheet.rules.len() == 1, parse_str(p.name, value).is_ok(), "{css}");
            if let Ok(expected) = parse_str(p.name, value) {
                let escaped = escaped_spelling(value);
                assert_eq!(parse_str(p.name, &escaped), Ok(expected), "{}: {escaped}", p.name);
            }
        }
    }
}

#[test]
fn flex_wrap_balance_parses() {
    let wrap = |v: &str| parse_str("flex-wrap", v);
    assert_eq!(wrap("balance").unwrap(), [Decl::FlexWrap(FlexWrap::Balance)]);
    assert_eq!(wrap("wrap balance").unwrap(), [Decl::FlexWrap(FlexWrap::Balance)]);
    assert_eq!(
        wrap("balance wrap-reverse").unwrap(),
        [Decl::FlexWrap(FlexWrap::BalanceReverse)]
    );
    assert_eq!(wrap("wrap-reverse").unwrap(), [Decl::FlexWrap(FlexWrap::WrapReverse)]);
    assert_eq!(wrap("nowrap").unwrap(), [Decl::FlexWrap(FlexWrap::NoWrap)]);
    for bad in ["nowrap balance", "balance balance", "wrap wrap-reverse", "no-wrap"] {
        assert!(wrap(bad).is_err(), "{bad}");
    }
    assert_eq!(
        parse_str("flex-flow", "column balance").unwrap(),
        [
            Decl::FlexDirection(FlexDirection::Column),
            Decl::FlexWrap(FlexWrap::Balance)
        ]
    );
    assert_eq!(parse_str("flex-line-count", "3").unwrap(), [Decl::FlexLineCount(3)]);
    for bad in ["0", "1.5", "-2", "auto"] {
        assert!(parse_str("flex-line-count", bad).is_err(), "{bad}");
    }
}

#[test]
fn alignment_safety_parses() {
    fn a<T>(keyword: T, safety: AlignSafety) -> Option<Aligned<T>> {
        Some(Aligned { keyword, safety })
    }
    assert_eq!(
        parse_str("justify-content", "safe end").unwrap(),
        [Decl::JustifyContent(a(ContentAlign::End, AlignSafety::Safe))]
    );
    assert_eq!(
        parse_str("align-items", "unsafe center").unwrap(),
        [Decl::AlignItems(a(ItemAlign::Center, AlignSafety::Unsafe))]
    );
    assert_eq!(
        parse_str("justify-self", "SAFE self-end").unwrap(),
        [Decl::JustifySelf(a(ItemAlign::SelfEnd, AlignSafety::Safe))]
    );
    assert_eq!(
        parse_str("align-self", "self-start").unwrap(),
        [Decl::AlignSelf(a(ItemAlign::SelfStart, AlignSafety::Default))]
    );
    assert_eq!(
        parse_str("place-content", "center safe end").unwrap(),
        [
            Decl::AlignContent(a(ContentAlign::Center, AlignSafety::Default)),
            Decl::JustifyContent(a(ContentAlign::End, AlignSafety::Safe)),
        ]
    );
    // Only a positional alignment can be safe.
    for (name, value) in [
        ("justify-content", "safe space-between"),
        ("align-content", "unsafe stretch"),
        ("align-items", "safe baseline"),
        ("align-self", "safe auto"),
        ("align-items", "safe normal"),
        ("justify-self", "unsafe normal"),
        ("justify-content", "safe"),
        ("justify-content", "end safe"),
    ] {
        assert!(parse_str(name, value).is_err(), "{name}: {value}");
    }
}

/// `first` and `last` go on either side of `baseline`, in the properties that take it.
#[test]
fn left_and_right_are_only_for_justification() {
    for part in ["items", "self", "content"] {
        for side in ["left", "RIGHT", "safe right", "unsafe left"] {
            assert!(parse_str(&format!("align-{part}"), side).is_err());
            assert!(parse_str(&format!("justify-{part}"), side).is_ok());
            let shorthand = format!("place-{part}");
            assert!(parse_str(&shorthand, side).is_err());
            assert!(parse_str(&shorthand, &format!("center {side}")).is_ok());
        }
    }
}

#[test]
fn normal_self_alignment_is_distinct_from_auto() {
    let normal = Some(Aligned {
        keyword: ItemAlign::Normal,
        safety: AlignSafety::Default,
    });
    for (value, a, j) in [
        ("normal", normal, normal),
        ("auto normal", None, normal),
        ("normal auto", normal, None),
    ] {
        assert_eq!(
            parse_str("place-self", value).unwrap(),
            [Decl::AlignSelf(a), Decl::JustifySelf(j)]
        );
    }
}

#[test]
fn first_and_last_baselines_parse() {
    fn a<T>(keyword: T, safety: AlignSafety) -> Option<Aligned<T>> {
        Some(Aligned { keyword, safety })
    }
    for (name, value, keyword) in [
        ("align-items", "baseline", ItemAlign::Baseline),
        ("align-items", "first baseline", ItemAlign::Baseline),
        ("align-self", "baseline first", ItemAlign::Baseline),
        ("align-self", "LAST baseline", ItemAlign::LastBaseline),
        ("justify-items", "last baseline", ItemAlign::LastBaseline),
        ("justify-self", "baseline last", ItemAlign::LastBaseline),
    ] {
        let align = a(keyword, AlignSafety::Default);
        let want = match name {
            "align-items" => Decl::AlignItems(align),
            "align-self" => Decl::AlignSelf(align),
            "justify-items" => Decl::JustifyItems(align),
            _ => Decl::JustifySelf(align),
        };
        assert_eq!(parse_str(name, value).unwrap(), [want], "{name}: {value}");
    }
    // Without others to share it with, a baseline is the start or the end. Along the lines there's only the start.
    assert_eq!(
        parse_str("align-content", "last baseline").unwrap(),
        [Decl::AlignContent(a(ContentAlign::End, AlignSafety::Safe))]
    );
    assert_eq!(
        parse_str("place-content", "last baseline").unwrap(),
        [
            Decl::AlignContent(a(ContentAlign::End, AlignSafety::Safe)),
            Decl::JustifyContent(a(ContentAlign::Start, AlignSafety::Default)),
        ]
    );
    assert_eq!(
        parse_str("vertical-align", "last middle").unwrap(),
        [
            Decl::VerticalAlign(VerticalAlign::Middle),
            Decl::BaselineSource(BaselineSource::Last),
        ]
    );
    for (name, value) in [
        ("align-items", "last"),
        ("align-items", "first last baseline"),
        ("align-self", "last center"),
        ("align-self", "baseline first last"),
        ("justify-content", "baseline"),
        ("justify-content", "last baseline"),
        ("place-content", "center baseline"),
        ("baseline-source", "last first"),
        ("vertical-align", "first last"),
        ("vertical-align", "auto"),
    ] {
        assert!(parse_str(name, value).is_err(), "{name}: {value}");
    }
}

#[test]
fn border_styles_parse() {
    let styles = [
        ("dotted", BorderStyle::Dotted),
        ("double", BorderStyle::Double),
        ("groove", BorderStyle::Groove),
        ("ridge", BorderStyle::Ridge),
        ("inset", BorderStyle::Inset),
        ("outset", BorderStyle::Outset),
    ];
    for (name, style) in styles {
        assert_eq!(
            parse_str("border-top-style", name).unwrap(),
            [Decl::BorderStyle(0, style)]
        );
        assert_eq!(parse_str("outline-style", name).unwrap(), [Decl::OutlineStyle(style)]);
    }
    let border = parse_str("border", "3px RIDGE red").unwrap();
    assert!(
        (0..4).all(|i| border.contains(&Decl::BorderStyle(i, BorderStyle::Ridge))),
        "{border:?}"
    );
}

#[test]
fn outline_parses() {
    let red = ColorValue::Color(Color::from_hex(0xff0000));
    assert_eq!(
        parse_str("outline", "red 2px dashed").unwrap(),
        [
            Decl::OutlineWidth(Length::Px(2.0)),
            Decl::OutlineStyle(BorderStyle::Dashed),
            Decl::OutlineColor(red)
        ]
    );
    assert_eq!(
        parse_str("outline", "none").unwrap(),
        [
            Decl::OutlineWidth(Length::Px(3.0)),
            Decl::OutlineStyle(BorderStyle::None),
            Decl::OutlineColor(ColorValue::CurrentColor)
        ]
    );
    assert_eq!(
        parse_str("outline", "auto").unwrap()[1],
        Decl::OutlineStyle(BorderStyle::Solid)
    );
    assert_eq!(
        parse_str("outline-color", "auto").unwrap(),
        [Decl::OutlineColor(ColorValue::CurrentColor)]
    );
    assert_eq!(
        parse_str("outline-offset", "-2px").unwrap(),
        [Decl::OutlineOffset(Length::Px(-2.0))]
    );
    for (name, value) in [
        ("outline", "2px 3px"),
        ("outline", "solid dashed"),
        ("outline-style", "hidden"),
        ("outline-width", "50%"),
    ] {
        assert!(
            matches!(parse_str(name, value), Err(DeclError::Invalid { .. })),
            "{name}: {value}"
        );
    }
    assert!(matches!(
        parse_str("outline-color", "invert"),
        Err(DeclError::UnsupportedValue { .. })
    ));
}

#[test]
fn line_height_takes_math_of_lengths_and_numbers() {
    let lh = |v| parse_str("line-height", v).unwrap().remove(0);
    assert_eq!(
        lh("calc(20px - 2px)"),
        Decl::LineHeight(LineHeightValue::Length(Length::Px(18.0)))
    );
    assert_eq!(lh("calc(1 + 0.5)"), Decl::LineHeight(LineHeightValue::Number(1.5)));
    assert!(matches!(
        lh("calc(1em + 2px)"),
        Decl::LineHeight(LineHeightValue::Length(Length::Calc(_)))
    ));
}

#[test]
fn font_shorthand_expands() {
    let family = |s| parse_str("font-family", s).unwrap().remove(0);
    assert_eq!(
        parse_str("font", "bold 14px/1.5 Inter, sans-serif").unwrap()[..5],
        [
            Decl::FontStyle(FontStyle::Normal),
            Decl::FontWeight(FontWeightValue::Absolute(700)),
            Decl::FontSize(FontSizeValue::Length(Length::Px(14.0))),
            Decl::LineHeight(LineHeightValue::Number(1.5)),
            family("Inter, sans-serif"),
        ]
    );
    assert_eq!(
        parse_str("font", "600 italic 1.25em \"Fira Code\"").unwrap()[..5],
        [
            Decl::FontStyle(FontStyle::Italic),
            Decl::FontWeight(FontWeightValue::Absolute(600)),
            Decl::FontSize(FontSizeValue::Length(Length::Em(1.25))),
            Decl::LineHeight(LineHeightValue::Normal),
            family("\"Fira Code\""),
        ]
    );
    assert_eq!(
        parse_str("font", "normal normal normal normal small serif").unwrap()[2],
        Decl::FontSize(FontSizeValue::Px(13.0))
    );
    assert_eq!(
        parse_str("font", "0 serif").unwrap()[2],
        Decl::FontSize(FontSizeValue::Length(Length::Px(0.0)))
    );
    for v in [
        "14px",
        "bold serif",
        "italic italic 12px serif",
        "bold 12px/ serif",
        "1001 12px serif",
        "x 12px serif",
    ] {
        assert!(matches!(parse_str("font", v), Err(DeclError::Invalid { .. })), "{v}");
    }
    assert!(matches!(
        parse_str("font", "caption"),
        Err(DeclError::UnsupportedValue { .. })
    ));
}

#[test]
fn shorthands_expand() {
    let d = parse_str("margin", "1px auto").unwrap();
    assert_eq!(d[1], Decl::Margin(1, LengthAuto::Auto));
    assert_eq!(d[2], Decl::Margin(2, LengthAuto::Length(Length::Px(1.0))));
    let d = parse_str("border", "2px dashed #000").unwrap();
    assert_eq!(d.len(), 12);
    let d = parse_str("flex", "1").unwrap();
    assert_eq!(
        d,
        [
            Decl::FlexGrow(1.0),
            Decl::FlexShrink(1.0),
            Decl::FlexBasis(Size::Length(Length::Percent(0.0)))
        ]
    );
    assert_eq!(parse_str("flex", "content").unwrap()[2], Decl::FlexBasis(Size::Content));
    assert_eq!(
        parse_str("flex-basis", "content").unwrap(),
        [Decl::FlexBasis(Size::Content)]
    );
    assert!(parse_str("width", "content").is_err());
    assert_eq!(
        parse_str("border-top-left-radius", "4px").unwrap(),
        [Decl::BorderRadius(0, [Length::Px(4.0); 2])]
    );
    assert_eq!(parse_str("border-left-color", "red").unwrap().len(), 1);
}

#[test]
fn dash_arrays_take_commas_or_spaces() {
    let px = Length::Px;
    assert_eq!(
        parse_str("stroke-dasharray", "4, 2 1em").unwrap(),
        [Decl::StrokeDasharray(Arc::from([px(4.0), px(2.0), Length::Em(1.0)]))]
    );
    assert_eq!(
        parse_str("stroke-dasharray", "none").unwrap(),
        [Decl::StrokeDasharray(Arc::from([]))]
    );
    assert!(parse_str("stroke-dasharray", "-1 2").is_err());
    assert!(parse_str("stroke-dasharray", "1 red").is_err());
    assert_eq!(
        parse_str("stroke-dashoffset", "-3").unwrap(),
        [Decl::StrokeDashoffset(px(-3.0))]
    );
}

#[test]
fn svg_paints_name_gradients() {
    let url = |id: &str, fallback| {
        Decl::Fill(Box::new(SvgFill::Url {
            id: id.into(),
            fallback,
        }))
    };
    assert_eq!(parse_str("fill", "url(#sky)").unwrap(), [url("sky", None)]);
    assert_eq!(parse_str("fill", "url(\"#sky\") none").unwrap(), [url("sky", None)]);
    assert_eq!(
        parse_str("fill", "url(#sky) #ff0000").unwrap(),
        [url("sky", Some(ColorValue::Color(Color::from_hex(0xff0000))))]
    );
    assert_eq!(
        parse_str("stroke", "none").unwrap(),
        [Decl::Stroke(Box::new(SvgFill::None))]
    );
    assert!(parse_str("fill", "url(sky)").is_err());
    assert!(parse_str("fill", "url(#sky) red blue").is_err());
    assert_eq!(parse_str("stop-opacity", "40%").unwrap(), [Decl::StopOpacity(0.4)]);
    assert_eq!(
        parse_str("stop-color", "currentColor").unwrap(),
        [Decl::StopColor(ColorValue::CurrentColor)]
    );
}

#[test]
fn masks_take_urls_and_gradients() {
    assert_eq!(
        parse_str("mask", "url(#fade)").unwrap()[0],
        Decl::MaskImage(Some([MaskImage::Element("fade".into())].into()))
    );
    // The shorthand resets the layer's longhands it doesn't set.
    let all = parse_str(
        "mask",
        "url(#fade) 10px 20px / cover round padding-box no-clip exclude alpha",
    )
    .unwrap();
    assert_eq!(
        all[1..],
        [
            Decl::MaskPosition(Some([(Length::Px(10.0), Length::Px(20.0))].into())),
            Decl::MaskSize(Some([BgSize::Cover].into())),
            Decl::MaskRepeat(Some([[BgRepeat::Round; 2]].into())),
            Decl::MaskOrigin(Some([MaskBox::Padding].into())),
            Decl::MaskClip(Some([MaskBox::NoClip].into())),
            Decl::MaskMode(Some([MaskMode::Alpha].into())),
            Decl::MaskComposite(Some([MaskComposite::Exclude].into())),
        ]
    );
    assert_eq!(parse_str("mask", "none").unwrap().len(), 8);
    assert!(matches!(
        &parse_str("mask-position", "left, right").unwrap()[..],
        [Decl::MaskPosition(Some(l))] if l.len() == 2
    ));
    for none in ["none", "none, none"] {
        assert_eq!(parse_str("mask-image", none).unwrap(), [Decl::MaskImage(None)]);
    }
    // Several layers, each a file, a gradient or an svg mask, and `none` between them.
    let of = |css: &str| match &parse_str("mask", css).unwrap()[..] {
        [Decl::MaskImage(Some(l)), ..] => l.to_vec(),
        d => panic!("{d:?}"),
    };
    let layers = of("url(icon.svg#part) intersect, none, linear-gradient(red, blue) content-box, url(#m)");
    let file = MaskImage::Image(BgImage::Url("icon.svg#part".into()));
    assert_eq!((&layers[0], &layers[1]), (&file, &MaskImage::None));
    assert!(matches!(&layers[2], MaskImage::Image(BgImage::Gradient(_))));
    assert_eq!(layers[3], MaskImage::Element("m".into()));
    assert!(matches!(
        of("image-set('a.png' 1x, 'b.png' 2x)")[..],
        [MaskImage::Image(BgImage::Set(_))]
    ));
    assert!(matches!(
        &parse_str("mask-image", "linear-gradient(black, transparent)").unwrap()[..],
        [Decl::MaskImage(Some(l))] if matches!(l[..], [MaskImage::Image(BgImage::Gradient(_))])
    ));
    assert_eq!(
        parse_str("mask-type", "alpha").unwrap(),
        [Decl::MaskType(MaskType::Alpha)]
    );
    for bad in [
        "red",
        "url()",
        "none,",
        "url(a.png) url(b.png)",
        "linear-gradient(red, blue),, none",
    ] {
        assert!(parse_str("mask", bad).is_err(), "{bad}");
    }
}

#[test]
fn clip_paths_take_urls_and_shapes() {
    let shape = |v: &str| match &parse_str("clip-path", v).unwrap()[..] {
        [Decl::ClipPath(ClipPathValue::Shape(s, GeometryBox::Border))] => (**s).clone(),
        other => panic!("{v}: {other:?}"),
    };
    assert_eq!(
        parse_str("clip-path", "url(#round)").unwrap(),
        [Decl::ClipPath(ClipPathValue::Url("round".into()))]
    );
    assert_eq!(
        parse_str("clip-path", "none").unwrap(),
        [Decl::ClipPath(ClipPathValue::None)]
    );
    let (px, pc) = (Length::Px, Length::Percent);
    assert_eq!(
        shape("inset(10px 20% round 4px)"),
        BasicShape::Inset {
            insets: [px(10.0), pc(20.0), px(10.0), pc(20.0)],
            radii: [[px(4.0); 2]; 4]
        }
    );
    assert_eq!(
        shape("circle()"),
        BasicShape::Circle {
            radius: ShapeRadius::ClosestSide,
            at: (pc(50.0), pc(50.0))
        }
    );
    assert_eq!(
        shape("circle(40px at right 10px)"),
        BasicShape::Circle {
            radius: ShapeRadius::Length(px(40.0)),
            at: (pc(100.0), px(10.0))
        }
    );
    assert_eq!(
        shape("ellipse(farthest-side 30% at top)"),
        BasicShape::Ellipse {
            rx: ShapeRadius::FarthestSide,
            ry: ShapeRadius::Length(pc(30.0)),
            at: (pc(50.0), pc(0.0))
        }
    );
    assert_eq!(
        shape("polygon(evenodd, 0 0, 100% 0, 50% 100%)"),
        BasicShape::Polygon {
            rule: FillRule::EvenOdd,
            round: px(0.0),
            points: Arc::from([(px(0.0), px(0.0)), (pc(100.0), px(0.0)), (pc(50.0), pc(100.0))])
        }
    );
    assert_eq!(
        shape("path('M0 0 L10 0 L5 10 Z')"),
        BasicShape::Path {
            rule: FillRule::NonZero,
            d: "M0 0 L10 0 L5 10 Z".into()
        }
    );
    for bad in [
        "circle(-1px)",
        "polygon(0 0,)",
        "inset()",
        "url(round)",
        "star(5)",
        "circle(1px at nowhere)",
    ] {
        assert!(parse_str("clip-path", bad).is_err(), "{bad}");
    }
}

#[test]
fn transforms_parse_in_order() {
    use TransformFn::*;
    let d = parse_str(
        "transform",
        "translate(10px, 50%) rotate(0.25turn) scale(2) skewX(10deg)",
    )
    .unwrap();
    let Decl::Transform(t) = &d[0] else { panic!() };
    assert_eq!(
        t[..],
        [
            Translate(Length::Px(10.0), Length::Percent(50.0)),
            Rotate(90.0),
            Scale(2.0, 2.0),
            Skew(10.0, 0.0)
        ]
    );
    let d = parse_str("transform", "matrix(1, 0, 0, 1, 5, 6) translateY(3px) scaleX(50%)").unwrap();
    let Decl::Transform(t) = &d[0] else { panic!() };
    assert_eq!(
        t[..],
        [
            Matrix([1.0, 0.0, 0.0, 1.0, 5.0, 6.0]),
            Translate(Length::ZERO, Length::Px(3.0)),
            Scale(0.5, 1.0)
        ]
    );
    assert_eq!(
        parse_str("transform", "none").unwrap(),
        [Decl::Transform(Arc::from([]))]
    );
    for bad in [
        "rotate(10px)",
        "translate(1px, 2px, 3px)",
        "scale()",
        "rotate(10deg) red",
        "translateZ(10%)",
        "perspective(-10px)",
        "rotate3d(1, 0, 0)",
        "matrix3d(1, 0, 0, 1)",
    ] {
        assert!(parse_str("transform", bad).is_err(), "{bad}");
    }
    let d = parse_str(
        "transform",
        "perspective(500px) rotateY(30deg) translate3d(1px, 2px, 3px) rotate3d(0, 0, -1, 10deg) scaleZ(2) perspective(none)",
    )
    .unwrap();
    let Decl::Transform(t) = &d[0] else { panic!() };
    assert_eq!(
        t[..],
        [
            Perspective(Some(Length::Px(500.0))),
            Rotate3d(0.0, 1.0, 0.0, 30.0),
            Translate(Length::Px(1.0), Length::Px(2.0)),
            TranslateZ(Length::Px(3.0)),
            Rotate(-10.0),
            ScaleZ(2.0),
            Perspective(None),
        ]
    );
    let d = parse_str("transform", "matrix3d(1,0,0,0, 0,1,0,0, 0,0,1,-0.002, 0,0,0,1)").unwrap();
    let Decl::Transform(t) = &d[0] else { panic!() };
    assert!(matches!(t[0], Matrix3d(m) if m[11] == -0.002));
    assert_eq!(parse_str("perspective", "none").unwrap(), [Decl::Perspective(None)]);
    assert_eq!(
        parse_str("transform-style", "preserve-3d").unwrap(),
        [Decl::TransformStyle(TransformStyle::Preserve3d)]
    );
    assert_eq!(
        parse_str("transform-style", "flat").unwrap(),
        [Decl::TransformStyle(TransformStyle::Flat)]
    );
    assert!(parse_str("transform-style", "3d").is_err());
    assert!(parse_str("perspective", "50%").is_err() && parse_str("perspective", "-1px").is_err());
    assert_eq!(
        parse_str("perspective-origin", "right 10px").unwrap(),
        [Decl::PerspectiveOrigin(Length::Percent(100.0), Length::Px(10.0))]
    );
    let origin = |v| parse_str("transform-origin", v).unwrap();
    assert_eq!(
        origin("top left"),
        [Decl::TransformOrigin(Length::Percent(0.0), Length::Percent(0.0))]
    );
    assert_eq!(
        origin("right"),
        [Decl::TransformOrigin(Length::Percent(100.0), Length::Percent(50.0))]
    );
    assert_eq!(
        origin("center bottom"),
        [Decl::TransformOrigin(Length::Percent(50.0), Length::Percent(100.0))]
    );
    assert_eq!(
        origin("4px 25%"),
        [Decl::TransformOrigin(Length::Px(4.0), Length::Percent(25.0))]
    );
}

#[test]
fn repeating_and_conic_gradients_parse() {
    let first = |name, v| match &parse_str(name, v).unwrap()[0] {
        Decl::BackgroundImage(Some(g)) => match &g[0] {
            BgImage::Gradient(g) => g.clone(),
            url => panic!("{url:?}"),
        },
        Decl::MaskImage(Some(l)) => match &l[0] {
            MaskImage::Image(BgImage::Gradient(g)) => g.clone(),
            other => panic!("{other:?}"),
        },
        other => panic!("{name}: {other:?}"),
    };
    for name in ["background", "background-image", "mask-image"] {
        assert!(
            first(name, "repeating-linear-gradient(red 0 4px, blue 4px 8px)").repeating,
            "{name}"
        );
        let g = first(name, "conic-gradient(red, blue)");
        assert_eq!(
            (g.kind, g.repeating),
            (
                GradientKind::Conic {
                    from: 0.0,
                    center: (Length::Percent(50.0), Length::Percent(50.0))
                },
                false
            ),
            "{name}"
        );
        assert!(first(name, "repeating-conic-gradient(red 0 10deg, blue 10deg 20deg)").repeating);
    }
    // From an angle, at a position; stops at angles and percentages, all percentages of a turn.
    let g = first(
        "background",
        "conic-gradient(from 0.25turn at 10px top, red 90deg, blue 50% 75%, green)",
    );
    assert_eq!(
        g.kind,
        GradientKind::Conic {
            from: 90.0,
            center: (Length::Px(10.0), Length::Percent(0.0))
        }
    );
    let at: Vec<_> = g.stops.iter().map(|s| s.position).collect();
    let pc = |v| Some(Length::Percent(v));
    assert_eq!(at, [pc(25.0), pc(50.0), pc(75.0), None]);
    for v in [
        "conic-gradient(red 10px, blue)",
        "conic-gradient(from 10px, red, blue)",
        "conic-gradient(at left left left, red, blue)",
        "conic-gradient(from 10deg red, blue)",
    ] {
        assert!(parse_str("background-image", v).is_err(), "{v}");
    }
}

#[test]
fn backgrounds_take_image_urls() {
    let urls = |name, v| match &parse_str(name, v).unwrap()[0] {
        Decl::BackgroundImage(Some(l)) => l
            .iter()
            .map(|g| match g {
                BgImage::Url(u) => u.to_string(),
                BgImage::Gradient(_) => "gradient".into(),
                BgImage::Set(_) => "set".into(),
            })
            .collect::<Vec<_>>(),
        other => panic!("{other:?}"),
    };
    assert_eq!(urls("background-image", "url(a.png)"), ["a.png"]);
    assert_eq!(urls("background-image", "URL( 'b c.png' )"), ["b c.png"]);
    assert_eq!(
        urls(
            "background",
            "url(icons/a.png) center / 10px no-repeat, linear-gradient(red, blue) red"
        ),
        ["icons/a.png", "gradient"]
    );
    let d = parse_str("background", "no-repeat url(\"x.png\") 5px 6px").unwrap();
    assert_eq!(d[4], Decl::BackgroundRepeat(Some([[BgRepeat::NoRepeat; 2]].into())));
    for bad in [
        "url()",
        "url(a b)",
        "url(a.png) url(b.png)",
        "url(\"a\" \"b\")",
        "url(a.png) red",
    ] {
        assert!(parse_str("background-image", bad).is_err(), "{bad}");
    }
    assert!(parse_str("background", "url(a.png) url(b.png)").is_err());
}

#[test]
fn backgrounds_take_image_layers_and_a_color() {
    let red = Decl::BackgroundColor(ColorValue::Color(Color::from_hex(0xff0000)));
    let layers = |d: &Decl| match d {
        Decl::BackgroundImage(Some(l)) => l
            .iter()
            .map(|g| matches!(g, BgImage::Gradient(g) if g.repeating))
            .collect::<Vec<_>>(),
        Decl::BackgroundImage(None) => vec![],
        other => panic!("{other:?}"),
    };
    for v in ["linear-gradient(red, blue), red", "linear-gradient(red, blue) red"] {
        let d = parse_str("background", v).unwrap();
        assert_eq!(layers(&d[0]), [false], "{v}");
        assert_eq!(d[1], red, "{v}");
    }
    let d = parse_str("background", "linear-gradient(red, blue)").unwrap();
    assert_eq!(d[1], Decl::BackgroundColor(ColorValue::Color(Color::TRANSPARENT)));
    // Layers keep their order, the first on top.
    let v = "repeating-linear-gradient(red 0 2px, blue 2px 4px), radial-gradient(red, blue), linear-gradient(red, blue) red";
    let d = parse_str("background", v).unwrap();
    assert_eq!(layers(&d[0]), [true, false, false]);
    assert_eq!(d[1], red);
    let d = parse_str(
        "background-image",
        "linear-gradient(red, blue), repeating-radial-gradient(red, blue 4px)",
    )
    .unwrap();
    assert_eq!((d.len(), layers(&d[0])), (1, vec![false, true]));
    let d = parse_str("background", "red").unwrap();
    assert_eq!((layers(&d[0]), &d[1]), (vec![], &red));
    for (name, v) in [
        ("background", "red, linear-gradient(red, blue)"),
        ("background", "linear-gradient(red, blue),"),
        ("background", "linear-gradient(red, blue), , red"),
        ("background", "linear-gradient(red, blue) linear-gradient(red, blue)"),
        ("background-image", "linear-gradient(red, blue), red"),
        ("background-image", "red"),
        ("background-color", "none"),
        ("background-color", "linear-gradient(red, blue)"),
    ] {
        assert!(
            matches!(parse_str(name, v), Err(DeclError::Invalid { .. })),
            "{name}: {v}"
        );
    }
}

/// Background layers' positions, sizes and repeats, as longhands and in the shorthand, where each layer has
/// its own; lists of only initial values are `None`.
#[test]
fn background_layers_take_positions_sizes_and_repeats() {
    use BgRepeat::{NoRepeat, Repeat, Round, Space};
    let (px, pc) = (Length::Px, Length::Percent);
    let one = |name, v| match parse_str(name, v).unwrap()[..] {
        [ref d] => d.clone(),
        ref d => panic!("{d:?}"),
    };
    let at = |l: &[(Length, Length)]| Decl::BackgroundPosition(Some(l.into()));
    assert_eq!(
        one("background-position", "right bottom"),
        at(&[(pc(100.0), pc(100.0))])
    );
    assert_eq!(one("background-position", "bottom left"), at(&[(pc(0.0), pc(100.0))]));
    assert_eq!(one("background-position", "10px"), at(&[(px(10.0), pc(50.0))]));
    assert_eq!(
        one("background-position", "center 25%, 5px 6px"),
        at(&[(pc(50.0), pc(25.0)), (px(5.0), px(6.0))])
    );
    assert_eq!(one("background-position", "0% 0%"), Decl::BackgroundPosition(None));
    let size = |l: &[BgSize]| Decl::BackgroundSize(Some(l.into()));
    assert_eq!(
        one("background-size", "10px"),
        size(&[BgSize::Size(Some(px(10.0)), None)])
    );
    assert_eq!(
        one("background-size", "auto 50%, cover, contain"),
        size(&[BgSize::Size(None, Some(pc(50.0))), BgSize::Cover, BgSize::Contain])
    );
    assert_eq!(one("background-size", "auto auto"), Decl::BackgroundSize(None));
    let rep = |l: &[[BgRepeat; 2]]| Decl::BackgroundRepeat(Some(l.into()));
    assert_eq!(one("background-repeat", "repeat-x"), rep(&[[Repeat, NoRepeat]]));
    assert_eq!(
        one("background-repeat", "repeat-y, round, no-repeat repeat"),
        rep(&[[NoRepeat, Repeat], [Round, Round], [NoRepeat, Repeat]])
    );
    assert_eq!(one("background-repeat", "repeat repeat"), Decl::BackgroundRepeat(None));

    // The shorthand: each layer's in any order, the size after the position.
    let d = parse_str(
        "background",
        "linear-gradient(red, blue) center / 10px 20px no-repeat, repeat-x 5px 6px radial-gradient(red, blue) red",
    )
    .unwrap();
    assert_eq!(
        d[1..],
        [
            Decl::BackgroundColor(ColorValue::Color(Color::from_hex(0xff0000))),
            at(&[(pc(50.0), pc(50.0)), (px(5.0), px(6.0))]),
            size(&[BgSize::Size(Some(px(10.0)), Some(px(20.0))), BgSize::AUTO]),
            rep(&[[NoRepeat, NoRepeat], [Repeat, NoRepeat]]),
            Decl::BackgroundOrigin(None),
            Decl::BackgroundClip(None),
            Decl::BackgroundAttachment(None),
        ]
    );
    // A plain one resets them.
    let d = parse_str("background", "linear-gradient(red, blue)").unwrap();
    assert_eq!(
        d[2..],
        [
            Decl::BackgroundPosition(None),
            Decl::BackgroundSize(None),
            Decl::BackgroundRepeat(None),
            Decl::BackgroundOrigin(None),
            Decl::BackgroundClip(None),
            Decl::BackgroundAttachment(None),
        ]
    );
    for (name, v) in [
        ("background-position", "left left"),
        ("background-position", "10px,"),
        ("background-position", "red"),
        ("background-size", "-1px"),
        ("background-size", "1px 2px 3px"),
        ("background-repeat", "repeat-x repeat"),
        ("background", "linear-gradient(red, blue) / 10px"),
        ("background", "linear-gradient(red, blue) left / 10px top"),
        ("background", "linear-gradient(red, blue) no-repeat repeat-x"),
        ("background-image", "linear-gradient(red, blue) center"),
    ] {
        assert!(
            matches!(parse_str(name, v), Err(DeclError::Invalid { .. })),
            "{name}: {v}"
        );
    }
    assert_eq!(one("background-repeat", "space"), rep(&[[Space, Space]]));
    assert_eq!(
        one("background-repeat", "space round, no-repeat space"),
        rep(&[[Space, Round], [NoRepeat, Space]])
    );
    assert!(parse_str("background", "linear-gradient(red, blue) space").is_ok());
}

#[test]
fn explains_what_it_refuses() {
    assert_eq!(
        parse_str("colr", "red"),
        Err(DeclError::Unknown {
            suggestion: Some("color")
        })
    );
    assert!(matches!(
        parse_str("box-decoration-break", "clone"),
        Err(DeclError::Unsupported { .. })
    ));
    assert!(matches!(
        parse_str("float", "inline-start"),
        Err(DeclError::UnsupportedValue { .. })
    ));
    assert!(matches!(
        parse_str("clear", "inline-end"),
        Err(DeclError::UnsupportedValue { .. })
    ));
    assert!(matches!(parse_str("float", "up"), Err(DeclError::Invalid { .. })));
    assert_eq!(
        parse_str("contain", "paint style"),
        Ok(vec![Decl::Contain(Contain {
            paint: true,
            style: true,
            ..Contain::default()
        })])
    );
    assert_eq!(
        parse_str("contain", "content"),
        Ok(vec![Decl::Contain(Contain {
            layout: true,
            paint: true,
            style: true,
            ..Contain::default()
        })])
    );
    assert_eq!(
        parse_str("contain", "layout size"),
        Ok(vec![Decl::Contain(Contain {
            layout: true,
            inline_size: true,
            block_size: true,
            ..Contain::default()
        })])
    );
    assert_eq!(
        parse_str("contain", "inline-size style"),
        Ok(vec![Decl::Contain(Contain {
            style: true,
            inline_size: true,
            ..Contain::default()
        })])
    );
    assert_eq!(
        parse_str("contain", "strict"),
        Ok(vec![Decl::Contain(Contain {
            layout: true,
            paint: true,
            style: true,
            inline_size: true,
            block_size: true,
        })])
    );
    assert!(matches!(
        parse_str("contain", "size inline-size"),
        Err(DeclError::Invalid { .. })
    ));
    assert!(matches!(
        parse_str("contain", "strict paint"),
        Err(DeclError::Invalid { .. })
    ));
    assert!(matches!(
        parse_str("contain", "layout layout"),
        Err(DeclError::Invalid { .. })
    ));
    assert!(matches!(
        parse_str("contain", "none paint"),
        Err(DeclError::Invalid { .. })
    ));
    assert_eq!(parse_str("z-index", "-3").unwrap(), [Decl::ZIndex(Some(-3))]);
    assert_eq!(parse_str("z-index", "auto").unwrap(), [Decl::ZIndex(None)]);
    assert!(parse_str("z-index", "1.5").is_err());
    assert_eq!(parse_str("order", "-2").unwrap(), [Decl::Order(-2)]);
    assert!(parse_str("order", "1.5").is_err());
    // An integer is written without a point or an exponent.
    for (property, value) in [
        ("z-index", "2.0"),
        ("order", "1e1"),
        ("line-clamp", "2.0"),
        ("grid-row", "1.0"),
    ] {
        assert!(parse_str(property, value).is_err(), "{property}: {value}");
    }
    assert_eq!(parse_str("order", "calc(3 / 2)").unwrap(), [Decl::Order(2)]);
    assert!(parse_str("order", "auto").is_err());
    assert_eq!(
        parse_str("position", "fixed").unwrap(),
        [Decl::Position(Position::Fixed)]
    );
    assert_eq!(
        parse_str("position", "static").unwrap(),
        [Decl::Position(Position::Static)]
    );
    assert_eq!(
        parse_str("display", "inline-block").unwrap(),
        [Decl::Display(Display::InlineBlock)]
    );
    assert_eq!(
        parse_str("display", "inline-flex").unwrap(),
        [Decl::Display(Display::InlineFlex)]
    );
    assert_eq!(
        parse_str("display", "inline-grid").unwrap(),
        [Decl::Display(Display::InlineGrid)]
    );
    assert_eq!(
        parse_str("display", "inline table").unwrap(),
        [Decl::Display(Display::InlineTable)]
    );
    assert_eq!(
        parse_str("display", "table block").unwrap(),
        [Decl::Display(Display::Table)]
    );
    assert!(matches!(
        parse_str("display", "table flow-root"),
        Err(DeclError::UnsupportedValue { .. })
    ));
    assert!(matches!(parse_str("width", "red"), Err(DeclError::Invalid { .. })));
    assert!(matches!(parse_str("padding", "-1px"), Err(DeclError::Invalid { .. })));
    assert!(matches!(
        parse_str("-webkit-box-flex", "1"),
        Err(DeclError::Unsupported { .. })
    ));
    for (name, value) in [
        ("-webkit-text-stroke", "thin red"),
        ("-webkit-text-stroke-width", "1px"),
        ("-webkit-text-stroke-color", "blue"),
    ] {
        assert!(parse_str(name, value).is_ok(), "{name}");
    }
}

#[test]
fn transitions() {
    use crate::style::transition::{Animatable as A, Easing as E, StepPosition as SP, TransitionProperty as TP};
    let t = parse_str("transition", "opacity 200ms ease-in, background-color .5s 1s, 0.1s").unwrap();
    assert_eq!(
        t,
        vec![
            Decl::TransitionProperty(Arc::from([TP::One(A::Opacity), TP::One(A::BackgroundColor), TP::All])),
            Decl::TransitionDuration(Arc::from([0.2, 0.5, 0.1])),
            Decl::TransitionDelay(Arc::from([0.0, 1.0, 0.0])),
            Decl::TransitionTimingFunction(Arc::from([E::EASE_IN, E::EASE, E::EASE])),
            Decl::TransitionBehavior(Arc::from([TransitionBehavior::Normal; 3])),
        ]
    );
    assert_eq!(
        parse_str("transition", "none").unwrap()[0],
        Decl::TransitionProperty(Arc::from([]))
    );
    assert_eq!(
        parse_str("transition", "1s steps(4, jump-start) border-top-color allow-discrete").unwrap()[3],
        Decl::TransitionTimingFunction(Arc::from([E::Steps(4, SP::Start)]))
    );
    assert_eq!(
        parse_str("transition-property", "letter-spacing, color").unwrap(),
        vec![Decl::TransitionProperty(Arc::from([
            TP::Other("letter-spacing".into()),
            TP::One(A::Color)
        ]))]
    );
    assert_eq!(
        parse_str("transition-property", "Font-Size").unwrap(),
        vec![Decl::TransitionProperty(Arc::from([TP::FontSize]))]
    );
    // Custom properties keep their case; `all` covers them.
    let t = parse_str("transition", "--Glow-Size 2s linear, opacity 1s").unwrap();
    assert_eq!(
        t[0],
        Decl::TransitionProperty(Arc::from([TP::Custom("--Glow-Size".into()), TP::One(A::Opacity)]))
    );
    let list = Transitions {
        property: Arc::from([TP::Custom("--Glow-Size".into()), TP::One(A::Opacity)]),
        duration: Arc::from([2.0, 1.0]),
        delay: Arc::from([0.0]),
        easing: Arc::from([E::LINEAR, E::EASE]),
        behavior: Arc::from([TransitionBehavior::Normal]),
    };
    assert_eq!(list.of_custom("--Glow-Size").map(|t| t.duration), Some(2.0));
    assert_eq!(list.of_custom("--glow-size"), None);
    assert_eq!(list.of(A::Opacity).map(|t| t.duration), Some(1.0));
    assert_eq!(
        Transitions {
            property: Arc::from([TP::All]),
            ..list
        }
        .of_custom("--x")
        .map(|t| t.duration),
        Some(2.0)
    );
    assert_eq!(
        parse_str("transition-timing-function", "cubic-bezier(0.1, -0.5, 0.9, 1.5)").unwrap(),
        vec![Decl::TransitionTimingFunction(Arc::from([E::CubicBezier([
            0.1, -0.5, 0.9, 1.5
        ])]))]
    );
    for (name, bad) in [
        ("transition", "none, opacity 1s"),
        ("transition", "opacity 1s 2s 3s"),
        ("transition", "opacity color 1s"),
        ("transition", "-1s"),
        ("transition", "opacity 1s,"),
        ("transition-duration", "0"),
        ("transition-duration", "-1s"),
        ("transition-delay", "1px"),
        ("transition-property", "opacity, none"),
        ("transition-property", "inherit, opacity"),
        ("transition-timing-function", "cubic-bezier(1.5, 0, 1, 1)"),
        ("transition-timing-function", "steps(0)"),
        ("transition-timing-function", "steps(1, jump-none)"),
        ("transition-timing-function", "bounce"),
    ] {
        assert!(
            matches!(parse_str(name, bad), Err(DeclError::Invalid { .. })),
            "{name}: {bad}"
        );
    }
    assert!(parse_str("transition-timing-function", "linear(0, 0.5 50%, 1)").is_ok());
}

#[test]
fn border_image_parses_its_parts_and_shorthand() {
    use crate::style::border_image::{ImageRepeat as R, ImageWidth as W, Outset as O, Slice as S};
    let url = |u: &str| Some(Box::new(BgImage::Url(u.into())));
    assert_eq!(
        parse_str("border-image-slice", "fill 10% 4").unwrap(),
        [Decl::BorderImageSlice(
            Box::new([S::Percent(10.0), S::Number(4.0), S::Percent(10.0), S::Number(4.0)]),
            true
        )]
    );
    assert_eq!(
        parse_str("border-image-slice", "1 2 3 fill").unwrap(),
        [Decl::BorderImageSlice(
            Box::new([S::Number(1.0), S::Number(2.0), S::Number(3.0), S::Number(2.0)]),
            true
        )]
    );
    assert_eq!(
        parse_str("border-image-width", "auto 2 10%").unwrap(),
        [Decl::BorderImageWidth([
            W::Auto,
            W::Number(2.0),
            W::Length(Length::Percent(10.0)),
            W::Number(2.0)
        ])]
    );
    assert_eq!(
        parse_str("border-image-repeat", "round").unwrap(),
        [Decl::BorderImageRepeat([R::Round; 2])]
    );
    // The shorthand sets all five, in any order, with widths and outsets after the slice.
    assert_eq!(
        parse_str("border-image", "round url(f.png) 8 fill / 4px / 2").unwrap(),
        [
            Decl::BorderImageSource(url("f.png")),
            Decl::BorderImageSlice(Box::new([S::Number(8.0); 4]), true),
            Decl::BorderImageWidth([W::Length(Length::Px(4.0)); 4]),
            Decl::BorderImageOutset([O::Number(2.0); 4]),
            Decl::BorderImageRepeat([R::Round; 2]),
        ]
    );
    let d = parse_str("border-image", "url('ui.png#xywh=0,0,24,24') 30% // 3px").unwrap();
    assert_eq!(d[0], Decl::BorderImageSource(url("ui.png#xywh=0,0,24,24")));
    assert_eq!(d[2], Decl::BorderImageWidth([W::Number(1.0); 4]));
    assert_eq!(d[3], Decl::BorderImageOutset([O::Length(Length::Px(3.0)); 4]));
    assert_eq!(d[4], Decl::BorderImageRepeat([R::Stretch; 2]));
    assert_eq!(
        parse_str("border-image", "none").unwrap()[0],
        Decl::BorderImageSource(None)
    );
    for bad in [
        "url(a.png) url(b.png)",
        "url(a.png) / 4px",
        "url(a.png) 8 /",
        "url(a.png) -1",
        "repeat stretch round",
        "url(a.png) 8 / -2px",
    ] {
        assert!(parse_str("border-image", bad).is_err(), "{bad}");
    }
    assert!(parse_str("border-image-outset", "10%").is_err());
    assert!(parse_str("border-image-slice", "1 2 3 4 5").is_err());
    assert_eq!(parse_str("image-tint", "none").unwrap(), [Decl::ImageTint(None)]);
    assert_eq!(
        parse_str("image-tint", "#f00").unwrap(),
        [Decl::ImageTint(Some(ColorValue::Color(Color::from_hex(0xff0000))))]
    );
}

/// Test helper: escape one code point in every name while preserving token boundaries.
fn escaped_spelling(css: &str) -> String {
    use crate::style::token::{Tok, tokenize};
    let mut result = String::new();
    let mut end = 0;
    for token in tokenize(css) {
        let start = token.span.start as usize;
        let at = match token.tok {
            Tok::Ident(_) | Tok::Function(_) => start,
            Tok::AtKeyword(_) | Tok::Hash(_) => start + 1,
            Tok::Dimension(_, unit) => token.span.end as usize - unit.len(),
            Tok::Url(_) => start,
            Tok::Str(s) if !s.is_empty() && !s.contains('\\') => start + 1,
            _ => continue,
        };
        let ch = css[at..].chars().next().unwrap();
        if ch == '\\' {
            continue;
        }
        result.push_str(&css[end..at]);
        result.push_str(&format!("\\{:x} ", u32::from(ch)));
        end = at + ch.len_utf8();
    }
    result.push_str(&css[end..]);
    result
}

#[test]
fn translate_rotate_and_scale_parse() {
    use TransformFn as T;
    let fns = |name: &str, value: &str| match parse_str(name, value).unwrap().as_slice() {
        [Decl::Translate(l) | Decl::Rotate(l) | Decl::Scale(l)] => l.to_vec(),
        other => panic!("{other:?}"),
    };
    assert_eq!(fns("translate", "10px"), [T::Translate(Length::Px(10.0), Length::ZERO)]);
    assert_eq!(
        fns("translate", "10% 2px 3px"),
        [
            T::Translate(Length::Percent(10.0), Length::Px(2.0)),
            T::TranslateZ(Length::Px(3.0))
        ]
    );
    assert!(parse_str("translate", "1px 2px 3%").is_err());
    assert_eq!(fns("rotate", "45deg"), [T::Rotate(45.0)]);
    assert_eq!(fns("rotate", "y 0.5turn"), [T::Rotate3d(0.0, 1.0, 0.0, 180.0)]);
    assert_eq!(fns("rotate", "90deg 0 0 -1"), [T::Rotate(-90.0)]);
    assert_eq!(fns("rotate", "1 1 0 10deg"), [T::Rotate3d(1.0, 1.0, 0.0, 10.0)]);
    for bad in ["x", "45deg 45deg", "x y 1deg", "1 2 3"] {
        assert!(parse_str("rotate", bad).is_err(), "{bad}");
    }
    assert_eq!(fns("scale", "2"), [T::Scale(2.0, 2.0)]);
    assert_eq!(fns("scale", "50% 2"), [T::Scale(0.5, 2.0)]);
    assert_eq!(fns("scale", "1 2 3"), [T::Scale(1.0, 2.0), T::ScaleZ(3.0)]);
    assert_eq!(fns("scale", "none"), []);
    assert!(parse_str("scale", "1 2 3 4").is_err());
}

/// CSS Tables' properties: their keywords, and a spacing of one length or two, never negative or a percentage.
#[test]
fn table_properties() {
    let px = Length::Px;
    assert_eq!(
        parse_str("border-collapse", "collapse").unwrap(),
        [Decl::BorderCollapse(true)]
    );
    assert_eq!(
        parse_str("border-spacing", "3px").unwrap(),
        [Decl::BorderSpacing(px(3.0), px(3.0))]
    );
    assert_eq!(
        parse_str("border-spacing", "0 5px").unwrap(),
        [Decl::BorderSpacing(px(0.0), px(5.0))]
    );
    for bad in ["-1px", "10%", "1px 2px 3px", "calc(1px + 2%)", "auto"] {
        assert!(
            matches!(parse_str("border-spacing", bad), Err(DeclError::Invalid { .. })),
            "{bad}"
        );
    }
    assert_eq!(
        parse_str("caption-side", "bottom").unwrap(),
        [Decl::CaptionSide(CaptionSide::Bottom)]
    );
    assert!(matches!(
        parse_str("caption-side", "left"),
        Err(DeclError::Invalid { .. })
    ));
    assert_eq!(parse_str("empty-cells", "hide").unwrap(), [Decl::EmptyCells(true)]);
    assert_eq!(parse_str("table-layout", "fixed").unwrap(), [Decl::TableLayout(true)]);
    assert_eq!(
        parse_str("visibility", "collapse").unwrap(),
        [Decl::Visibility(Visibility::Collapse)]
    );
}

#[test]
fn a_proposed_property_is_pointed_to_the_one_with_ruins_prefix() {
    for (name, ours) in [
        ("spatial", "-ruin-spatial"),
        ("spatial-navigation-contain", "-ruin-spatial-navigation-contain"),
    ] {
        let unknown = DeclError::Unknown { suggestion: Some(ours) };
        assert_eq!(parse_str(name, "none"), Err(unknown), "{name}");
    }
}
