use super::*;
use crate::style::token::tokenize;

fn with<T>(s: &str, f: impl FnOnce(&mut Input<'_, '_>) -> Option<T>) -> Option<T> {
    let toks = tokenize(s);
    let mut i = Input::new(&toks);
    let v = f(&mut i)?;
    i.at_end().then_some(v)
}

#[test]
fn named_colors_are_sorted() {
    assert!(NAMED_COLORS.windows(2).all(|w| w[0].0 < w[1].0));
    assert_eq!(NAMED_COLORS.len(), 148);
}

#[test]
fn colors() {
    let c = |s| with(s, |i| i.color());
    assert_eq!(c("#f00"), Some(ColorValue::Color(Color::rgba(1.0, 0.0, 0.0, 1.0))));
    assert_eq!(
        c("#00ff0080").map(|c| c.resolve(Color::BLACK).to_hex()),
        Some("#00ff0080".into())
    );
    assert_eq!(c("rgb(255, 0, 0)"), c("red"));
    assert_eq!(c("rgb(255 0 0 / 50%)"), c("rgba(255,0,0,0.5)"));
    assert_eq!(c("hsl(120 100% 50%)"), c("lime"));
    assert_eq!(c("currentColor"), Some(ColorValue::CurrentColor));
    assert_eq!(c("nope"), None);
}

fn linear(angle: f32) -> GradientKind {
    GradientKind::Linear {
        // An angle that's one of the sides', here, was written as that side.
        keyword: angle % 90.0 == 0.0,
        angle,
        to_corner: false,
    }
}

#[test]
fn gradients() {
    let g = |s: &str| {
        let toks = tokenize(s);
        let mut i = Input::new(&toks);
        let Some(Tok::Function(name)) = i.next() else {
            return None;
        };
        gradient(name, &mut i.args()?)
    };
    let lin = g("linear-gradient(to right, red, blue 80%)").unwrap();
    assert_eq!(lin.kind, linear(90.0));
    assert_eq!(lin.stops[1].position, Some(Length::Percent(80.0)));
    assert_eq!(g("linear-gradient(red, blue)").unwrap().kind, linear(180.0));
    let rad = g("radial-gradient(circle at top left, white, black)").unwrap();
    assert!(matches!(
        rad.kind,
        GradientKind::Radial {
            circle: true,
            center: (Length::Percent(0.0), Length::Percent(0.0)),
            ..
        }
    ));
    assert_eq!(g("radial-gradient(white, black)").unwrap().stops.len(), 2);
    assert!(!rad.repeating);
    let rep = g("repeating-linear-gradient(45deg, red 0 4px, blue 4px 8px)").unwrap();
    assert!(rep.repeating && rep.kind == linear(45.0) && rep.stops.len() == 4);
    assert!(
        g("REPEATING-RADIAL-GRADIENT(circle, red, blue 10px)")
            .unwrap()
            .repeating
    );
    assert!(g("repeating-conic-gradient(red, blue)").unwrap().repeating);
    // One color is a gradient of that color.
    assert_eq!(g("conic-gradient(red)").unwrap().stops.len(), 2);
    // A conic stop may be a math function of percentages or angles (a dial filled to `--turn`), never a length.
    let dial = g("conic-gradient(from 225deg, red calc(0.700 * 75%), blue 0)").unwrap();
    assert_eq!(dial.stops[0].position, Some(Length::Percent(52.5)));
    let turned = g("conic-gradient(red calc(45deg * 2), blue)").unwrap();
    assert_eq!(turned.stops[0].position, Some(Length::Percent(25.0)));
    assert!(g("conic-gradient(red calc(10px + 5%), blue)").is_none());
    assert_eq!(g("linear-gradient(red 30%)").unwrap().stops.len(), 2);
    assert!(g("linear-gradient(to right)").is_none());
    assert!(g("linear-gradient(to left left, red, blue)").is_none());
    // Explicit sizes: a circle's one length, an ellipse's two lengths or percentages, in either order with the
    // shape, the shape implied by how many.
    let radial = |s: &str| match g(s).map(|g| g.kind) {
        Some(GradientKind::Radial { circle, size, center }) => Some((circle, size, center)),
        _ => None,
    };
    let px = Length::Px;
    let pc = Length::Percent;
    assert_eq!(
        radial("radial-gradient(ellipse 70% 45% at 50% 30%, red, blue)"),
        Some((false, RadialSize::Radii(pc(70.0), pc(45.0)), (pc(50.0), pc(30.0))))
    );
    assert_eq!(
        radial("radial-gradient(400px 200px at 10px 20px, red, blue)"),
        Some((false, RadialSize::Radii(px(400.0), px(200.0)), (px(10.0), px(20.0))))
    );
    assert_eq!(
        radial("radial-gradient(circle 120px, red, blue)"),
        Some((true, RadialSize::Radii(px(120.0), px(120.0)), (pc(50.0), pc(50.0))))
    );
    assert_eq!(
        radial("radial-gradient(120px circle at center, red, blue)").map(|r| (r.0, r.1)),
        Some((true, RadialSize::Radii(px(120.0), px(120.0))))
    );
    assert_eq!(
        radial("radial-gradient(3em, red, blue)").map(|r| (r.0, r.1)),
        Some((true, RadialSize::Radii(Length::Em(3.0), Length::Em(3.0))))
    );
    assert_eq!(
        radial("radial-gradient(10px 0 ellipse, red, blue)").map(|r| r.1),
        Some(RadialSize::Radii(px(10.0), px(0.0)))
    );
    assert_eq!(
        radial("radial-gradient(farthest-side circle, red, blue)").map(|r| (r.0, r.1)),
        Some((true, RadialSize::FarthestSide))
    );
    let rep = g("repeating-radial-gradient(circle 20px at 0 0, red 0 4px, blue 4px 8px)").unwrap();
    assert!(
        rep.repeating
            && matches!(
                rep.kind,
                GradientKind::Radial {
                    size: RadialSize::Radii(..),
                    ..
                }
            )
    );
    for bad in [
        // A circle's size is one length, not a percentage; an ellipse's is two.
        "radial-gradient(circle 50%, red, blue)",
        "radial-gradient(circle 10px 20px, red, blue)",
        "radial-gradient(ellipse 10px, red, blue)",
        "radial-gradient(50%, red, blue)",
        "radial-gradient(10px 20px 30px, red, blue)",
        // Not negative; one size only.
        "radial-gradient(-10px, red, blue)",
        "radial-gradient(10px -20px, red, blue)",
        "radial-gradient(circle closest-side 10px, red, blue)",
        "radial-gradient(closest-side farthest-side, red, blue)",
        "radial-gradient(circle circle, red, blue)",
        "radial-gradient(10px red, blue)",
    ] {
        assert!(g(bad).is_none(), "{bad}");
    }
}

#[test]
fn shadows_and_tracks() {
    let s = with("0 2px 4px rgba(0,0,0,.2), inset 0 0 0 1px red", shadows).unwrap();
    assert_eq!(s.len(), 2);
    assert!(s[1].inset);
    assert_eq!(s[0].blur, Length::Px(4.0));
    let s = with("1px 2px red, blue 0 0 3px", text_shadows).unwrap();
    assert_eq!((s.len(), s[1].blur, s[1].spread), (2, Length::Px(3.0), Length::ZERO));
    for v in ["inset 1px 1px", "1px 1px 1px 1px", "1px"] {
        assert!(with(v, text_shadows).is_none(), "{v}");
    }
    let t = with("200px repeat(auto-fill, minmax(100px, 1fr)) auto", track_list).unwrap();
    assert_eq!(t.len(), 3);
    assert_eq!(
        t[1],
        Track::Repeat(
            Repeat::AutoFill,
            vec![Track::Single(TrackSize::MinMax(
                Breadth::Length(Length::Px(100.0)),
                Breadth::Fr(1.0)
            ))]
        )
    );
    assert_eq!(with("span 2", grid_line), Some(GridLine::Span(2)));
}

#[test]
fn line_names() {
    let names = |n: &[&str]| Track::Names(n.iter().map(|&s| Arc::from(s)).collect());
    let t = with(
        "[full-start] 1fr [main-start main] repeat(2, [col] 10px) [full-end]",
        track_list,
    )
    .unwrap();
    assert_eq!(t.len(), 5);
    assert_eq!(t[0], names(&["full-start"]));
    assert_eq!(t[2], names(&["main-start", "main"]));
    let Track::Repeat(Repeat::Count(2), inner) = &t[3] else {
        panic!("{:?}", t[3])
    };
    assert_eq!(inner[0], names(&["col"]));
    assert_eq!(with("[a] 1fr [] 1fr", track_list).map(|t| t.len()), Some(4));
    for v in [
        "[a] [b] 1fr",
        "[a]",
        "[span] 1fr",
        "[a 1fr",
        "1fr [auto]",
        "repeat(2, [a])",
    ] {
        assert!(with(v, track_list).is_none(), "{v}");
    }
}

#[test]
fn named_grid_lines() {
    let named = |name: &str, index, span| {
        Some(GridLine::Named(Arc::new(NamedLine {
            name: Arc::from(name),
            index,
            span,
        })))
    };
    assert_eq!(with("side", grid_line), named("side", 0, false));
    assert_eq!(with("2 side", grid_line), named("side", 2, false));
    assert_eq!(with("side -1", grid_line), named("side", -1, false));
    assert_eq!(with("span side", grid_line), named("side", 0, true));
    assert_eq!(with("span 2 side", grid_line), named("side", 2, true));
    assert_eq!(with("3 span", grid_line), Some(GridLine::Span(3)));
    assert_eq!(with("-2", grid_line), Some(GridLine::Line(-2)));
    for v in [
        "span",
        "0",
        "span -1",
        "span 0 a",
        "a b",
        "span span 1",
        "1 2",
        "1.5",
        "0 a",
        "inherit",
    ] {
        assert!(with(v, grid_line).is_none(), "{v}");
    }
    assert!(with("side", grid_line).unwrap().ident().is_some());
    assert!(with("2 side", grid_line).unwrap().ident().is_none());
}

#[test]
fn grid_template_areas() {
    let a = area_rows(&["head head", "side main", "side ."]).unwrap();
    assert_eq!((a.rows, a.columns), (3, 2));
    let find = |n: &str| {
        a.areas
            .iter()
            .find(|a| &*a.name == n)
            .map(|a| (a.row_start, a.row_end, a.column_start, a.column_end))
    };
    assert_eq!(find("head"), Some((1, 2, 1, 3)));
    assert_eq!(find("side"), Some((2, 4, 1, 2)));
    assert_eq!(find("main"), Some((2, 3, 2, 3)));
    assert_eq!(a.areas.len(), 3);
    let a = area_rows(&["a...b", " a  ...  b "]).unwrap();
    assert_eq!((a.rows, a.columns), (2, 3));
    for rows in [
        &["a b", "a"][..],
        &["a b a"],
        &["a a", "b a"],
        &["a a", "a b"],
        &["a b", "b a"],
        &["a #"],
        &[""],
        &["a b c", "a b c", "c c c"],
    ] {
        assert!(area_rows(rows).is_none(), "{rows:?}");
    }
    assert!(with("none", grid_areas).unwrap().is_none());
    assert!(with("'a b' 'c d'", grid_areas).unwrap().is_some());
    assert!(with("'a b' 1px", grid_areas).is_none());
}

#[test]
fn subgrid_takes_names_alone() {
    let names = |n: &[&str]| Track::Names(n.iter().map(|&s| Arc::from(s)).collect());
    assert_eq!(with("subgrid", track_list), Some(vec![Track::Subgrid]));
    assert_eq!(
        with("subgrid [a] [] repeat(2, [b c]) repeat(auto-fill, [d] [e])", track_list),
        Some(vec![
            Track::Subgrid,
            names(&["a"]),
            names(&[]),
            Track::Repeat(Repeat::Count(2), vec![names(&["b", "c"])]),
            Track::Repeat(Repeat::AutoFill, vec![names(&["d"]), names(&["e"])]),
        ])
    );
    for v in [
        "subgrid 10px",
        "[a] subgrid",
        "10px subgrid",
        "subgrid subgrid",
        "subgrid repeat(2, 10px)",
        "subgrid repeat(2, [a] 10px)",
        "subgrid repeat(auto-fit, [a])",
        "subgrid repeat(auto-fill, [a]) repeat(auto-fill, [b])",
        "subgrid repeat(0, [a])",
        "subgrid [span]",
        "repeat(2, subgrid)",
    ] {
        assert!(with(v, track_list).is_none(), "{v}");
    }
    let t = with("subgrid [a] / 100px", grid_template).unwrap();
    assert_eq!((t.rows.len(), t.columns.len()), (2, 1));
    assert!(with("'a' / subgrid", grid_template).is_none());
}

#[test]
fn grid_template_shorthand() {
    let t = with("100px 1fr / [a] 200px", grid_template).unwrap();
    assert_eq!((t.rows.len(), t.columns.len(), t.areas), (2, 2, None));
    let GridTemplate { rows, columns, areas } = with(
        "[top] 'head head' 60px [mid] [body] 'side main' / 200px 1fr",
        grid_template,
    )
    .unwrap();
    let names = |n: &[&str]| Track::Names(n.iter().map(|&s| Arc::from(s)).collect());
    let px = |v| Track::Single(TrackSize::single(Breadth::Length(Length::Px(v))));
    let auto = Track::Single(TrackSize::single(Breadth::Auto));
    assert_eq!(rows, vec![names(&["top"]), px(60.0), names(&["mid", "body"]), auto]);
    assert_eq!(columns.len(), 2);
    assert_eq!(areas.map(|a| (a.rows, a.columns)), Some((2, 2)));
    assert!(with("none", grid_template).is_some());
    for v in [
        "'a' / repeat(auto-fill, 10px)",
        "'a b' 'c' / 1fr",
        "60px 'a'",
        "'a' 1px 2px",
    ] {
        assert!(with(v, grid_template).is_none(), "{v}");
    }
}

#[test]
fn filter_lists() {
    let f = |s| with(s, filters).map(|v| v.to_vec());
    assert_eq!(f("none"), Some(vec![]));
    assert_eq!(
        f("blur(2px) grayscale(50%) hue-rotate(0.5turn)"),
        Some(vec![
            FilterFn::Blur(Length::Px(2.0)),
            FilterFn::Grayscale(0.5),
            FilterFn::HueRotate(180.0)
        ])
    );
    // Amounts default to 1 and some cap there; a blur and a turn default to none.
    assert_eq!(
        f("invert() opacity(3) brightness(150%) blur() hue-rotate()"),
        Some(vec![
            FilterFn::Invert(1.0),
            FilterFn::Opacity(1.0),
            FilterFn::Brightness(1.5),
            FilterFn::Blur(Length::Px(0.0)),
            FilterFn::HueRotate(0.0),
        ])
    );
    let shadow = |s| match f(s)?.as_slice() {
        [FilterFn::DropShadow(s)] => Some(*s),
        _ => None,
    };
    let s = shadow("drop-shadow(1px 2px 3px red)").unwrap();
    assert_eq!((s.x, s.y, s.blur), (Length::Px(1.0), Length::Px(2.0), Length::Px(3.0)));
    assert_eq!(s.color, ColorValue::Color(Color::rgba(1.0, 0.0, 0.0, 1.0)));
    let s = shadow("drop-shadow(1px 2px)").unwrap();
    assert_eq!((s.blur, s.color), (Length::Px(0.0), ColorValue::CurrentColor));
    for bad in [
        "blur(-1px)",
        "blur(10%)",
        "saturate(-1)",
        "none blur(1px)",
        "glow(1)",
        "drop-shadow(1px)",
        "",
    ] {
        assert_eq!(f(bad), None, "{bad}");
    }
}

/// The color `s` parses to, as sRGB channels and alpha.
fn rgba(s: &str) -> Option<[f32; 4]> {
    match with(s, |i| i.color())? {
        ColorValue::Color(c) => Some([c.r, c.g, c.b, c.a]),
        ColorValue::CurrentColor => None,
    }
}

/// Whether `s` is `want` to within `tolerance` on each channel.
#[track_caller]
fn near(s: &str, want: [f32; 4], tolerance: f32) {
    let got = rgba(s).unwrap_or_else(|| panic!("{s} doesn't parse"));
    assert!(
        got.iter().zip(want).all(|(g, w)| (g - w).abs() <= tolerance),
        "{s}: {got:?}, want {want:?}"
    );
}

#[test]
fn srgbs_older_forms_are_8_bits_a_channel() {
    let green = rgba("green").unwrap();
    for same in [
        "rgb(0%, 50%, 0%)",
        "rgb(0% 50% 0%)",
        "rgb(0 127.5 0)",
        "hsl(120, 100%, 25%)",
        "hwb(120 0% 50%)",
    ] {
        near(same, green, 0.0);
    }
    // Its alpha isn't, and neither is a color made of another.
    near("rgb(0 128 0 / 0.3)", [green[0], green[1], green[2], 0.3], 0.0);
    near("rgb(from red calc(r / 2) g b)", [0.5, 0.0, 0.0, 1.0], 1e-6);
}

#[test]
fn css_color_4_spaces_land_on_srgb() {
    let red = [1.0, 0.0, 0.0, 1.0];
    let byte = 1.5 / 255.0;
    near("oklch(62.8% 0.2577 29.23)", red, byte);
    near("oklch(0.628 0.2577 29.23deg)", red, byte);
    near("oklab(0.628 0.2249 0.1258)", red, byte);
    near("lab(54.29% 80.8 69.89)", red, byte);
    near("lch(54.29 106.84 40.85)", red, byte);
    near("hwb(120 0% 0%)", [0.0, 1.0, 0.0, 1.0], 1e-6);
    let half = 128.0 / 255.0;
    near("hwb(0 50% 50%)", [half, half, half, 1.0], 1e-6);
    near("color(srgb 1 0.5 0)", [1.0, 0.5, 0.0, 1.0], 1e-6);
    near("color(srgb-linear 1 0 0 / 0.25)", [1.0, 0.0, 0.0, 0.25], 1e-6);
    near("color(xyz-d65 0.4124 0.2126 0.0193)", red, byte);
    near("oklch(70% 0.1 200 / 40%)", [0.2518, 0.6942, 0.7171, 0.4], 1e-3);
    near("rgb(100% 0% 0%)", red, 0.0);
    near("hsl(120deg 100% 50%)", [0.0, 1.0, 0.0, 1.0], 0.0);
    near("rgb(255 0 0 / none)", [1.0, 0.0, 0.0, 0.0], 0.0);
    near("oklch(none none none)", [0.0, 0.0, 0.0, 1.0], 1e-6);
}

#[test]
fn colors_outside_srgb_are_gamut_mapped() {
    // Display P3's red is redder than sRGB's: mapped by chroma, it stays a red of about the same lightness.
    let [r, g, b, a] = rgba("color(display-p3 1 0 0)").unwrap();
    assert!(r > 0.95 && g < 0.2 && b < 0.2 && a == 1.0, "{r} {g} {b}");
    // Lightness past white is white, and below black is black.
    near("oklch(120% 0.3 120)", [1.0, 1.0, 1.0, 1.0], 0.0);
    near("lab(-10 0 0)", [0.0, 0.0, 0.0, 1.0], 1e-6);
    for s in [
        "oklch(0.7 0.4 150)",
        "lch(50 230 300)",
        "color(rec2020 0 1 0)",
        "color(prophoto-rgb 0 0 1)",
    ] {
        let c = rgba(s).unwrap();
        assert!(c.iter().all(|v| (0.0..=1.0).contains(v)), "{s}: {c:?}");
    }
}

/// Light `v` times SDR's white as a channel of an sRGB color, on along the curve past 1.
fn encoded(v: f32) -> f32 {
    if v <= 0.0031308 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

#[test]
fn color_goes_past_white() {
    near("color(srgb-linear 4 2 1)", [encoded(4.0), encoded(2.0), 1.0, 1.0], 1e-4);
    near("color(srgb 2 0.5 0)", [2.0, 0.5, 0.0, 1.0], 1e-3);
    near("color(rec2100-linear 1 1 1)", [1.0; 4], 1e-4);
    let four = encoded(4.0);
    near("color(rec2100-linear 4 4 4 / 0.5)", [four, four, four, 0.5], 1e-3);
    // BT.2408's reference white: 203 cd/m² is 58% of PQ's signal, and 75% of HLG's.
    near("color(rec2100-pq 0.5807 0.5807 0.5807)", [1.0; 4], 2e-3);
    near("color(rec2100-hlg 0.75 0.75 0.75)", [1.0; 4], 2e-3);
    // 1,000 cd/m² each: HLG's top, and 75.2% of PQ's.
    let top = encoded(1000.0 / 203.0);
    near("color(rec2100-hlg 1 1 1)", [top, top, top, 1.0], 1e-2);
    near("color(rec2100-pq 0.7518 0.7518 0.7518)", [top, top, top, 1.0], 1e-2);
    // A color four times as bright, as CSS writes one from another.
    let red = rgba("color(from #ff4020 srgb-linear calc(r * 4) calc(g * 4) calc(b * 4))").unwrap();
    let g = 4.0 * ((64.0f32 / 255.0 + 0.055) / 1.055).powf(2.4);
    assert!(
        (red[0] - encoded(4.0)).abs() < 1e-3 && (red[1] - encoded(g)).abs() < 1e-3,
        "{red:?}"
    );
    // Vivid isn't bright: a primary outside sRGB stays within it. Bright and vivid is that primary's sRGB, brighter.
    let p3 = rgba("color(display-p3 1 0 0)").unwrap();
    assert!(p3.iter().all(|v| *v <= 1.0), "{p3:?}");
    let bright = rgba("color(display-p3 2 0 0)").unwrap();
    assert!(bright[0] > 1.9 && bright.iter().all(|v| *v >= 0.0), "{bright:?}");
    // The other functions clip as they always have.
    near("rgb(600 300 0)", [1.0, 1.0, 0.0, 1.0], 0.0);
    // Mixed, it's past white as far as the mix is.
    near(
        "color-mix(in srgb-linear, color(srgb-linear 4 4 4), black)",
        [encoded(2.0), encoded(2.0), encoded(2.0), 1.0],
        1e-3,
    );
    assert_eq!(rgba("color-mix(in rec2100-pq, red, blue)"), None);
    assert_eq!(rgba("color(rec2100-linear 1 1)"), None);
}

#[test]
fn color_mix_mixes_in_the_space_asked() {
    near("color-mix(in srgb, red, blue)", [0.5, 0.0, 0.5, 1.0], 1e-6);
    near("color-mix(in srgb, red 25%, blue)", [0.25, 0.0, 0.75, 1.0], 1e-6);
    near("color-mix(in srgb, blue, 25% red)", [0.25, 0.0, 0.75, 1.0], 1e-6);
    near("color-mix(in srgb, red 30%, blue 30%)", [0.5, 0.0, 0.5, 0.6], 1e-6);
    // Premultiplied: a transparent color adds no color, only transparency.
    near("color-mix(in srgb, red, transparent)", [1.0, 0.0, 0.0, 0.5], 1e-6);
    near(
        "color-mix(in srgb-linear, black, white)",
        [0.735, 0.735, 0.735, 1.0],
        0.01,
    );
    near("color-mix(in oklch, red, red)", [1.0, 0.0, 0.0, 1.0], 1.5 / 255.0);
    // Hues go the shorter way unless asked: red (29°) and blue (264°) meet at magenta-ish, or the long way at green.
    let short = rgba("color-mix(in oklch, red, blue)").unwrap();
    let long = rgba("color-mix(in oklch longer hue, red, blue)").unwrap();
    assert!(short[2] > short[1] && long[1] > long[2], "{short:?} {long:?}");
    // White has no hue in HSL, so it takes red's: hsl(0 50% 75%).
    near("color-mix(in hsl, white, red)", [0.875, 0.625, 0.625, 1.0], 1e-6);
    assert_eq!(rgba("color-mix(red, blue)"), None);
    assert_eq!(rgba("color-mix(in srgb, red 120%, blue)"), None);
    assert_eq!(rgba("color-mix(in srgb, red 0%, blue 0%)"), None);
    assert_eq!(rgba("color-mix(in nowhere, red, blue)"), None);
}

#[test]
fn relative_colors_read_their_origin() {
    near("rgb(from red r g b / 50%)", [1.0, 0.0, 0.0, 0.5], 1e-6);
    near("rgb(from #336699 b g r)", [0.6, 0.4, 0.2, 1.0], 1e-6);
    near("hsl(from red calc(h + 120) s l)", [0.0, 1.0, 0.0, 1.0], 1e-6);
    near("oklch(from red l c h)", [1.0, 0.0, 0.0, 1.0], 1.5 / 255.0);
    near("oklch(from red l 0 h)", [0.4, 0.4, 0.4, 1.0], 0.2);
    near("color(from red srgb r g b / alpha)", [1.0, 0.0, 0.0, 1.0], 1e-6);
    near(
        "rgb(from rgb(10 20 30 / 0.5) calc(r * 2) g b)",
        [20.0 / 255.0, 20.0 / 255.0, 30.0 / 255.0, 0.5],
        1e-6,
    );
    assert_eq!(rgba("rgb(from currentcolor r g b)"), None);
    assert_eq!(rgba("rgb(from red x y z)"), None);
}

#[test]
fn malformed_color_functions_are_refused() {
    for s in [
        "oklch(1 2)",
        "oklch(1 2 3 4)",
        "color(foo 1 2 3)",
        "color(srgb 1 2)",
        "rgb(none, 0, 0)",
        "rgb(1 2 3,)",
        "hsl(120, 100%, 50% / 1)",
        "lab(50 0 0 / )",
        "oklch(calc(1 +) 0 0)",
    ] {
        assert_eq!(rgba(s), None, "{s}");
    }
}

#[test]
fn gradients_mix_in_the_space_asked_for() {
    let g = |s: &str| {
        let toks = tokenize(s);
        let mut i = Input::new(&toks);
        let Some(Tok::Function(name)) = i.next() else {
            return None;
        };
        gradient(name, &mut i.args()?)
    };
    let mixing = |s: &str| g(s).unwrap_or_else(|| panic!("{s}")).mixing;
    let lch = Some(Mixing {
        space: Space::Oklch,
        hue: Hue::Longer,
    });
    // Before or after the line or shape, or alone.
    for s in [
        "linear-gradient(in oklch longer hue, red, blue)",
        "linear-gradient(in oklch longer hue to right, red, blue)",
        "linear-gradient(45deg in oklch longer hue, red, blue)",
        "radial-gradient(circle at 10px 20px in oklch longer hue, red, blue)",
        "conic-gradient(in oklch longer hue from 20deg, red, blue)",
    ] {
        assert_eq!(mixing(s), lch, "{s}");
    }
    // sRGB's older forms mix in sRGB unless asked otherwise, and anything else in Oklab.
    assert_eq!(mixing("linear-gradient(red, #00f, rgb(0 0 0), hsl(0 0% 0%))"), None);
    assert_eq!(mixing("linear-gradient(in srgb, red, oklch(0.5 0.1 20))"), None);
    for s in [
        "linear-gradient(red, color(srgb 0 0 1))",
        "linear-gradient(red, rgb(from blue r g b))",
        "linear-gradient(red, lab(50 0 0))",
    ] {
        assert_eq!(mixing(s), Some(Mixing::OKLAB), "{s}");
    }
    for s in [
        "linear-gradient(in nowhere, red, blue)",
        "linear-gradient(in oklab longer hue, red, blue)",
        "linear-gradient(to right in oklab 45deg, red, blue)",
        "linear-gradient(in oklab red, blue)",
    ] {
        assert!(g(s).is_none(), "{s}");
    }
}
