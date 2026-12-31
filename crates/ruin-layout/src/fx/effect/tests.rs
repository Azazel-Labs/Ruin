
use super::*;
use crate::fx::Fill;

fn ctx() -> LengthCtx {
    LengthCtx {
        font_size: 10.0,
        line_height: 12.0,
        root_font_size: 16.0,
        root_line_height: 20.0,
        viewport: (200.0, 100.0),
        container: (200.0, 100.0),
        units: crate::style::values::FontUnits::DEFAULT,
        root_units: crate::style::values::FontUnits::DEFAULT,
    }
}

#[test]
fn inputs_read_numbers_lengths_and_colors() {
    let red = Color::rgba(1.0, 0.0, 0.0, 1.0);
    let n = Param::number("n", 1.0);
    let l = Param::length("l", 1.0);
    let c = Param::color("c", Color::WHITE);
    assert_eq!(n.parse(" 2.5 ", &ctx(), red), Some(Value::Number(2.5)));
    assert_eq!(n.parse("calc(1 / 4)", &ctx(), red), Some(Value::Number(0.25)));
    assert_eq!(n.parse("2px", &ctx(), red), None);
    assert_eq!(n.parse("2 3", &ctx(), red), None);
    assert_eq!(l.parse("12px", &ctx(), red), Some(Value::Number(12.0)));
    assert_eq!(l.parse("1.5em", &ctx(), red), Some(Value::Number(15.0)));
    assert_eq!(l.parse("10vw", &ctx(), red), Some(Value::Number(20.0)));
    assert_eq!(l.parse("7", &ctx(), red), Some(Value::Number(7.0)));
    assert_eq!(l.parse("gold", &ctx(), red), None);
    assert_eq!(c.parse("currentcolor", &ctx(), red), Some(Value::Color(red)));
    assert_eq!(
        c.parse("#00ff00", &ctx(), red),
        Some(Value::Color(Color::rgba(0.0, 1.0, 0.0, 1.0)))
    );
    assert_eq!(c.parse("12px", &ctx(), red), None);
}

struct Dot;

impl Effect for Dot {
    fn params(&self) -> Vec<Param> {
        vec![Param::length("size", 3.0), Param::color("color", Color::WHITE)]
    }

    fn reach(&self, inputs: &Inputs<'_>) -> f32 {
        inputs.number("size")
    }

    fn paint(&self, fx: &mut Fx, frame: &Frame<'_>) {
        let r = frame.shape.rect;
        fx.disc(
            [r.x, r.y],
            frame.inputs.number("size"),
            &Fill::new(frame.inputs.color("color")),
        );
    }
}

/// Reach is never negative, nor past finite: a page can't make bounds that aren't.
struct Wild;

impl Effect for Wild {
    fn params(&self) -> Vec<Param> {
        vec![Param::number("k", -1.0)]
    }

    fn reach(&self, inputs: &Inputs<'_>) -> f32 {
        inputs.number("k")
    }

    fn paint(&self, _: &mut Fx, _: &Frame<'_>) {}
}

#[test]
fn registered_effects_read_their_own_properties_and_fall_back_to_defaults() {
    let mut effects = Effects::new();
    assert!(effects.is_empty());
    effects.register("dot", Dot);
    effects.register("wild", Wild);
    let dot = effects.get("dot").unwrap();
    assert_eq!(dot.property(0), "--dot-size");
    assert_eq!(dot.property(1), "--dot-color");
    // The size set, the color not.
    let call = dot.call(7, |i, property| {
        assert_eq!(property, dot.property(i));
        (i == 0).then_some(Value::Number(5.0))
    });
    assert_eq!(call.reach, 5.0);
    assert_eq!(call.inputs().number("size"), 5.0);
    assert_eq!(call.inputs().color("color"), Color::WHITE);
    let mut fx = Fx::new();
    call.paint(
        &mut fx,
        RRect::new(crate::layout::Rect::new(10.0, 10.0, 4.0, 4.0), [0.0; 4]),
        0.0,
    );
    assert_eq!(fx.len(), 1);
    assert_eq!(
        call.bounds(&RRect::new(crate::layout::Rect::new(10.0, 10.0, 4.0, 4.0), [0.0; 4])),
        [5.0, 5.0, 19.0, 19.0]
    );
    let wild = effects.get("wild").unwrap();
    assert_eq!(wild.call(0, |_, _| None).reach, 0.0);
    assert_eq!(wild.call(0, |_, _| Some(Value::Number(f32::INFINITY))).reach, 0.0);
    // Registering a name again replaces it; taking it away leaves the others.
    effects.register("dot", Wild);
    assert_eq!(effects.len(), 2);
    assert_eq!(effects.get("dot").unwrap().property(0), "--dot-k");
    assert!(effects.unregister("dot"));
    assert!(!effects.unregister("dot"));
    assert!(effects.get("dot").is_none() && effects.get("wild").is_some());
}

#[test]
fn ramped_calls_draw_their_inputs_on_the_way() {
    let mut effects = Effects::new();
    effects.register("dot", Dot);
    let dot = effects.get("dot").unwrap();
    let red = Color::rgba(1.0, 0.0, 0.0, 1.0);
    let plain = dot.call(7, |i, _| (i == 1).then_some(Value::Color(red)));
    assert_eq!(plain.reach, 3.0);
    let ramp = |from, start| Ramp {
        from,
        start,
        duration: 2.0,
        easing: Easing::LINEAR,
    };
    // Size from 9 at 1 s, color from transparent at 2 s; a ramp past the params is dropped.
    let call = plain.clone().ramped([
        (1, ramp(Value::Color(Color::TRANSPARENT), 2.0)),
        (0, ramp(Value::Number(9.0), 1.0)),
        (5, ramp(Value::Number(1.0), 0.0)),
    ]);
    assert_eq!(call.ramps().len(), 2);
    assert_eq!(call.ramps()[0].0, 0, "in order of param");
    assert_eq!(call.reach, 9.0, "the larger end");
    assert!(call != plain);
    let at = |t: f64| call.with_inputs_at(t, |i| (i.number("size"), i.color("color")));
    assert_eq!(at(0.0), (9.0, Color::TRANSPARENT), "before: where they start");
    assert_eq!(at(2.0).0, 6.0);
    assert_eq!(at(3.0).1, Color::rgba(1.0, 0.0, 0.0, 0.5), "premultiplied: red at half");
    assert_eq!(at(9.0), (3.0, red), "after: where they're headed");
    assert_eq!(call.inputs().number("size"), 3.0, "inputs are where they're headed");
    // What's drawn is what the inputs are at the time.
    let shape = RRect::new(
        crate::layout::Rect {
            x: 0.0,
            y: 0.0,
            w: 10.0,
            h: 10.0,
        },
        Default::default(),
    );
    let (mut a, mut b) = (Fx::new(), Fx::new());
    call.paint(&mut a, shape, 2.0);
    dot.call(7, |i, _| {
        Some([Value::Number(6.0), Value::Color(Color::TRANSPARENT)][i])
    })
    .paint(&mut b, shape, 2.0);
    assert_eq!(a.instances(), b.instances());
    assert_eq!(
        Value::Number(1.0).mix(Value::Color(red), 0.2),
        Value::Color(red),
        "kinds don't mix"
    );
    assert_eq!(ramp(Value::Number(0.0), 1.0).end(), 3.0);
    let now = Ramp {
        duration: 0.0,
        ..ramp(Value::Number(0.0), 1.0)
    };
    assert_eq!((now.progress(0.5), now.progress(1.0)), (0.0, 1.0));
}

#[test]
fn linear_input_ramps_keep_their_unanimated_values_outside_the_active_interval() {
    let curve = crate::style::transition::LinearEasing::new(&[(0.4, None), (0.4, None)]).unwrap();
    let ramp = Ramp {
        from: Value::Number(0.0),
        start: 1.0,
        duration: 1.0,
        easing: Easing::Linear(curve),
    };
    for (time, value) in [(0.0, 0.0), (1.0, 0.4), (1.5, 0.4), (2.0, 1.0)] {
        assert_eq!(ramp.at(Value::Number(1.0), time), Value::Number(value));
    }
}

#[test]
fn a_fade_scales_alpha_alone() {
    let mut fx = Fx::new();
    fx.disc([0.0, 0.0], 1.0, &Fill::new(Color::rgba(1.0, 0.5, 0.0, 1.0)));
    fx.disc([0.0, 0.0], 1.0, &Fill::new(Color::rgba(1.0, 0.5, 0.0, 1.0)));
    let before = fx.instances()[0].u;
    fx.fade(1, 0.5);
    assert_eq!(fx.instances()[0].u, before, "before `from`: untouched");
    let u = fx.instances()[1].u;
    assert_eq!(u[1] & 0x00ff_ffff, before[1] & 0x00ff_ffff);
    assert_eq!(u[1] >> 24, 128);
}
