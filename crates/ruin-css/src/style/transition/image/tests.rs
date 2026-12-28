use super::*;
use crate::style::props::{self, Decl};
use crate::style::token::tokenize;
use crate::style::values::Root;

fn ctx() -> LengthCtx {
    LengthCtx {
        font_size: 10.0,
        line_height: 12.0,
        root_font_size: Root::default().font_size,
        root_line_height: 0.0,
        viewport: (800.0, 600.0),
        container: (800.0, 600.0),
        units: crate::style::values::FontUnits::DEFAULT,
        root_units: crate::style::values::FontUnits::DEFAULT,
    }
}

fn images(css: &str) -> Arc<ImagesValue> {
    let decls = props::parse("background-image", &tokenize(css)).unwrap();
    let Decl::BackgroundImage(v) = &decls[0] else { panic!() };
    Arc::new(ImagesValue::of(v, Color::BLACK, &ctx()))
}

/// The one gradient there is `e` of the way from `a` to `b`, in a box `w` by `h`.
fn between(a: &str, b: &str, e: f32, (w, h): (f32, f32)) -> Gradient {
    let v = images(a).mix(&images(b), e);
    let [layer] = v.layers() else { panic!("{v:?}") };
    let [one] = &layer[..] else { panic!("{v:?}") };
    let ImageValue::Gradient(g) = &one.image else {
        panic!("{v:?}")
    };
    g.resolve(w, h, one.weight)
}

fn stops(g: &Gradient) -> Vec<(f32, [u8; 4])> {
    let stop = |s: &GradientStop| {
        let Some(Length::Percent(p)) = s.position else {
            panic!("{s:?}")
        };
        let c = s.color.resolve(Color::BLACK);
        (p, [c.r, c.g, c.b, c.a].map(|v| (v * 255.0).round() as u8))
    };
    g.stops.iter().map(stop).collect()
}

fn angle(g: &Gradient) -> f32 {
    let GradientKind::Linear { angle, .. } = g.kind else {
        panic!("{g:?}")
    };
    angle.rem_euclid(360.0)
}

#[test]
fn stops_mix_in_place_and_color() {
    let g = between(
        "linear-gradient(90deg, red, blue)",
        "linear-gradient(90deg, blue 50%, rgb(0 0 255 / 0))",
        0.5,
        (100.0, 50.0),
    );
    // Premultiplied: a color fades out as itself.
    assert_eq!(stops(&g), [(25.0, [128, 0, 128, 255]), (100.0, [0, 0, 255, 128])]);
    // A stop without a place is between its neighbors, and pixels mix with parts of the line.
    let g = between(
        "linear-gradient(90deg, red, red, red)",
        "linear-gradient(90deg, red 10px, red 20px, red 40px)",
        0.5,
        (200.0, 50.0),
    );
    assert_eq!(
        stops(&g).iter().map(|s| (s.0 * 10.0).round()).collect::<Vec<_>>(),
        [25.0, 300.0, 600.0]
    );
}

#[test]
fn directions_turn_as_they_were_written() {
    let at = |a: &str, b: &str, e: f32| {
        angle(&between(
            &format!("linear-gradient({a}, red, blue)"),
            &format!("linear-gradient({b}, red, blue)"),
            e,
            (100.0, 100.0),
        ))
    };
    assert_eq!(at("0deg", "270deg", 0.5), 135.0);
    assert_eq!(at("0deg", "720deg", 0.25), 180.0);
    // Between sides and corners, the short way.
    assert_eq!(at("to left", "to top", 0.5), 315.0);
    assert_eq!(at("to top", "to left", 0.5), 315.0);
    assert!((at("to top left", "to right", 1.0 / 3.0) - 0.0).abs() < 1e-3);
    assert_eq!(at("to bottom", "to right", 0.5), 135.0);
    // A corner's direction is the box's: in one twice as wide as tall, nearer to straight up.
    let g = between(
        "linear-gradient(to top right, red, blue)",
        "linear-gradient(0deg, red, blue)",
        0.5,
        (200.0, 100.0),
    );
    assert!((angle(&g) - 0.5 * 0.5f32.atan().to_degrees()).abs() < 1e-3);
    // The ends are what was written.
    let g = between(
        "linear-gradient(to top right, red, blue)",
        "linear-gradient(0deg, red, blue)",
        0.0,
        (200.0, 100.0),
    );
    assert!(matches!(
        g.kind,
        GradientKind::Linear {
            to_corner: true,
            angle: 45.0,
            ..
        }
    ));
}

#[test]
fn a_radial_gradient_goes_between_a_keyword_and_a_length() {
    let g = between(
        "radial-gradient(circle closest-side at 25% 50%, red, blue)",
        "radial-gradient(circle 40px at 75px 50%, red, blue)",
        0.5,
        (100.0, 80.0),
    );
    assert_eq!(
        g.kind,
        GradientKind::Radial {
            circle: false,
            size: RadialSize::Radii(Length::Px(32.5), Length::Px(32.5)),
            center: (Length::Px(50.0), Length::Px(40.0)),
        }
    );
}

#[test]
fn repeating_gradients_match_stop_for_stop_forever() {
    let g = between(
        "repeating-linear-gradient(90deg, red 0px, blue 10px)",
        "repeating-linear-gradient(90deg, red 0px, lime 10px, blue 20px)",
        0.0001,
        (100.0, 10.0),
    );
    // Three copies of two, two of three.
    assert!(g.repeating);
    let places: Vec<f32> = stops(&g).iter().map(|s| s.0.round()).collect();
    assert_eq!(places, [0.0, 10.0, 10.0, 20.0, 20.0, 30.0]);
}

#[test]
fn what_does_not_mix_fades_or_switches() {
    let weights = |a: &str, b: &str, e: f32| -> Vec<Vec<f32>> {
        let v = images(a).mix(&images(b), e);
        v.layers()
            .iter()
            .map(|l| l.iter().map(|i| i.weight).collect())
            .collect()
    };
    let (linear, radial) = ("linear-gradient(red, blue)", "radial-gradient(red, blue)");
    for b in [
        radial,
        "url(a.png)",
        "repeating-linear-gradient(red, blue)",
        "linear-gradient(red, blue, lime)",
        "linear-gradient(in oklch, red, blue)",
    ] {
        assert_eq!(weights(linear, b, 0.25), [[0.75, 0.25]], "{b}");
        assert!(images(linear).interpolates(&images(b)));
    }
    // No image is an image of nothing.
    assert_eq!(weights("none", linear, 0.25), [[0.25]]);
    assert_eq!(weights("url(a.png)", "url(a.png), url(b.png)", 0.25), [[1.0], [0.25]]);
    // Lengths and percentages together switch halfway, but for a 0, which is either.
    let both = "linear-gradient(red 10px, blue 50%)";
    assert!(!images(linear).interpolates(&images(both)));
    assert_eq!(images(linear).mix(&images(both), 0.49), images(linear));
    assert_eq!(images(linear).mix(&images(both), 0.5), images(both));
    assert!(images(linear).interpolates(&images("linear-gradient(red 0, blue 50%)")));
}

#[test]
fn an_interrupted_fade_goes_on_from_what_shows() {
    let [a, b, c] = ["url(a.png)", "url(b.png)", "url(c.png)"].map(images);
    let half = a.mix(&b, 0.5);
    let of = |v: &ImagesValue| -> Vec<(f32, ImageValue)> {
        v.layers()[0].iter().map(|i| (i.weight, i.image.clone())).collect()
    };
    let url = |u: &str| ImageValue::Url(u.into(), 1.0);
    assert_eq!(
        of(&half.mix(&c, 0.5)),
        [(0.25, url("a.png")), (0.25, url("b.png")), (0.5, url("c.png"))]
    );
    // Back to the first.
    assert_eq!(of(&half.mix(&a, 0.5)), [(0.75, url("a.png")), (0.25, url("b.png"))]);
    // However often it's interrupted, few images are drawn, and they make one whole.
    let mut v = half;
    for k in 0..20 {
        v = v.mix(&images(&format!("url({k}.png)")), 0.3);
    }
    let last = of(&v);
    assert!(last.len() <= MOST_IMAGES);
    assert!((last.iter().map(|i| i.0).sum::<f32>() - 1.0).abs() < 1e-4);
}

#[test]
fn a_gradient_that_follows_the_mouse_keeps_few_of_the_places_it_was_at() {
    // As far as each interruption lets it go, a transition of 0.2 seconds at 60 frames each second.
    let step = 1.0 / 12.0;
    let place = |k: usize| (k * 7 % 293, k * 3 % 197);
    let at = |k| {
        images(&format!(
            "radial-gradient(circle at {}px {}px, red, blue)",
            place(k).0,
            place(k).1
        ))
    };
    let mut v = at(0);
    // Where its center is, and how far it reaches, with nothing let go of.
    let reach = |k: usize| {
        let (x, y) = place(k);
        (x.max(300 - x) as f32).hypot(y.max(200 - y) as f32)
    };
    let mut radius = reach(0);
    for k in 1..=1000 {
        v = v.mix(&at(k), step);
        radius += (reach(k) - radius) * step;
    }
    let [layer] = v.layers() else { panic!("{v:?}") };
    let ImageValue::Gradient(g) = &layer[0].image else {
        panic!("{v:?}")
    };
    let Line::Radial { extents, .. } = &g.line else {
        panic!("{g:?}")
    };
    assert_eq!(extents.len(), super::super::clip::MOST_PARTS);
    let all: f32 = extents.iter().map(|p| p.weight).sum();
    assert!((all - 1.0).abs() < 1e-3, "{all}");
    let GradientKind::Radial {
        size: RadialSize::Radii(Length::Px(r), _),
        ..
    } = g.resolve(300.0, 200.0, 1.0).kind
    else {
        panic!("{g:?}")
    };
    assert!((r - radius).abs() < 2.0, "{r} for {radius}");
}

#[test]
fn a_length_that_follows_the_mouse_keeps_few_of_the_ones_it_was() {
    let length = |k: usize| 7 * k % 293;
    let at = |k| {
        images(&format!(
            "radial-gradient(10px at min({}px, 50%) 0, red, blue)",
            length(k)
        ))
    };
    let mut v = at(0);
    let mut place = 0.0;
    for k in 1..=1000 {
        v = v.mix(&at(k), 1.0 / 12.0);
        place += (length(k).min(100) as f32 - place) / 12.0;
    }
    // Each it keeps is written out with its weight.
    assert!(format!("{v:?}").len() < 20_000, "{}", format!("{v:?}").len());
    let [layer] = v.layers() else { panic!("{v:?}") };
    let ImageValue::Gradient(g) = &layer[0].image else {
        panic!("{v:?}")
    };
    let GradientKind::Radial {
        center: (Length::Px(x), _),
        ..
    } = g.resolve(200.0, 200.0, 1.0).kind
    else {
        panic!("{g:?}")
    };
    assert!((x - place).abs() < 2.0, "{x} for {place}");
}
