//! Layer effects (`ef`): Gaussian blur, drop shadow, fill, tint, tritone and stroke, drawn as ThorVG draws them, through
//! the filters (`Cmd::PushFilter`) and masks a page's elements use. A layer's effects run over what it draws,
//! inside its masks.

use super::*;
use crate::paint::filter::{FilterStep, shadow_matrix};

/// A blurriness as a Gaussian's standard deviation, as ThorVG takes it.
const BLUR_TO_SIGMA: f32 = 0.3;

/// Luminance from straight or premultiplied color (Rec. 709).
const LUMA: [f32; 3] = [0.2126, 0.7152, 0.0722];

/// One effect, its parameters by their place in the effect's list.
#[derive(Clone, Debug)]
pub(crate) enum Effect {
    /// Blurriness.
    Blur(Option<Prop>),
    /// Color, opacity (0 to 255), direction (degrees clockwise from up), distance, softness, and whether only
    /// the shadow shows.
    Shadow([Option<Prop>; 6]),
    /// Color and opacity (0 to 1).
    Fill([Option<Prop>; 2]),
    /// The colors black and white map to, and how much (0 to 100).
    Tint([Option<Prop>; 3]),
    /// The colors white, middle gray and black map to, and how much of the color as it was is mixed back
    /// (0 to 100).
    Tritone([Option<Prop>; 4]),
    /// The layer's masks drawn as a stroke, which the layer shows through.
    Stroke(Box<StrokeFx>),
}

/// A stroke effect: which mask (from 1) or all of them, the color the layer turns, the brush size, the opacity
/// (0 to 1), and the stretch drawn, in percent.
#[derive(Clone, Debug)]
pub(crate) struct StrokeFx {
    mask: Option<Prop>,
    all: Option<Prop>,
    color: Option<Prop>,
    size: Option<Prop>,
    opacity: Option<Prop>,
    start: Option<Prop>,
    end: Option<Prop>,
}

/// A layer's effects, leaving out those turned off and expression controls, which draw nothing.
pub(crate) fn effects(v: &Value, w: &mut Warnings) -> Vec<Effect> {
    let mut out = Vec::new();
    for e in v.items() {
        let e = w.obj(e, &EFFECT);
        if e.flag("en") == Some(false) {
            continue;
        }
        let Some(ty) = e.num("ty") else {
            w.add("effects without a type (`ty`) aren't drawn");
            continue;
        };
        let params = e.at("ef").items();
        let mut p = |i: usize| {
            params.get(i).and_then(|x| {
                let x = w.obj(x, &EFFECT_VALUE);
                x.prop("v", w)
            })
        };
        let set = |p: &Option<Prop>| p.as_ref().is_some_and(|p| p.animated() || p.get(0.0, 0.0) != 0.0);
        match ty as i64 {
            // Slider, angle, color, point, checkbox, group and dropdown controls: values for expressions.
            0..=7 => {}
            29 => {
                let (blur, dims, edges) = (p(0), p(1), p(2));
                if dims.as_ref().is_some_and(|d| d.animated() || d.get(0.0, 1.0) != 1.0) {
                    w.add("blurs in one direction are drawn in both");
                }
                if set(&edges) {
                    w.add("a blur's repeated edge pixels aren't drawn");
                }
                out.push(Effect::Blur(blur));
            }
            25 => out.push(Effect::Shadow([p(0), p(1), p(2), p(3), p(4), p(5)])),
            21 => {
                let (mask, all, color, invert, h, v, opacity) = (p(0), p(1), p(2), p(3), p(4), p(5), p(6));
                if set(&mask) || set(&all) || set(&invert) || set(&h) || set(&v) {
                    w.add("fill effects fill the whole layer, without masks, inverting or feathering");
                }
                out.push(Effect::Fill([color, opacity]));
            }
            20 => out.push(Effect::Tint([p(0), p(1), p(2)])),
            22 => {
                let (mask, all, _, color, size, _, opacity, start, end) =
                    (p(0), p(1), p(2), p(3), p(4), p(5), p(6), p(7), p(8));
                w.add("stroke effects draw with a hard round brush, revealing the layer");
                out.push(Effect::Stroke(Box::new(StrokeFx {
                    mask,
                    all,
                    color,
                    size,
                    opacity,
                    start,
                    end,
                })));
            }
            23 => out.push(Effect::Tritone([p(0), p(1), p(2), p(3)])),
            _ => w.add("effects other than blur, drop shadow, fill, tint, tritone and stroke aren't drawn"),
        }
    }
    out
}

/// How large `world` draws, as ThorVG scales blurs: the length of its first row.
fn scale(world: &Transform) -> f32 {
    world[0].hypot(world[2])
}

/// The filter steps `effects` run through at frame `f`, for a layer drawn through `world`; empty when none
/// changes anything. An animated effect keeps its step while it changes nothing, so that its frames draw as many
/// commands and repaint in place.
pub(crate) fn steps(effects: &[Effect], f: f32, world: &Transform) -> Vec<FilterStep> {
    let animated = |p: &Option<Prop>| p.as_ref().is_some_and(Prop::animated);
    let mut out = Vec::new();
    for e in effects {
        match e {
            Effect::Blur(blur) => {
                let sigma = opt(blur, f, 0.0) * BLUR_TO_SIGMA * scale(world);
                if sigma > 0.0 || animated(blur) {
                    out.push(FilterStep::Blur(sigma.max(0.0)));
                }
            }
            Effect::Shadow([c, o, angle, distance, soft, only]) => {
                let alpha = (opt(o, f, 0.0) / 255.0).clamp(0.0, 1.0);
                if alpha <= 0.0 && !animated(o) {
                    continue;
                }
                let (a, d) = (opt(angle, f, 0.0).to_radians(), opt(distance, f, 0.0));
                let [x, y] = [d * a.sin(), -d * a.cos()];
                let offset = [world[0] * x + world[2] * y, world[1] * x + world[3] * y];
                let sigma = opt(soft, f, 0.0).max(0.0) * BLUR_TO_SIGMA * scale(world);
                let color = color(c, f, 1.0).with_alpha(alpha);
                out.push(if opt(only, f, 0.0) != 0.0 {
                    FilterStep::ShadowOnly { offset, sigma, color }
                } else {
                    FilterStep::Shadow { offset, sigma, color }
                });
            }
            Effect::Fill([c, o]) => {
                let alpha = opt(o, f, 1.0).clamp(0.0, 1.0);
                out.push(FilterStep::Matrix(shadow_matrix(color(c, f, 1.0).with_alpha(alpha))));
            }
            Effect::Tint([black, white, amount]) => {
                let t = (opt(amount, f, 100.0) / 100.0).clamp(0.0, 1.0);
                if t > 0.0 || animated(amount) {
                    out.push(FilterStep::Matrix(tint(color(black, f, 1.0), color(white, f, 1.0), t)));
                }
            }
            Effect::Tritone([bright, midtone, dark, back]) => {
                // All of the color as it was mixed back changes nothing.
                let blend = (opt(back, f, 0.0) / 100.0).clamp(0.0, 1.0);
                if blend < 1.0 || animated(back) {
                    out.push(FilterStep::Tritone {
                        dark: color(dark, f, 1.0),
                        midtone: color(midtone, f, 1.0),
                        bright: color(bright, f, 1.0),
                        blend,
                    });
                }
            }
            Effect::Stroke(s) => {
                // The layer turns the stroke's color, unless that's white.
                let c = color(&s.color, f, 1.0);
                if [c.r, c.g, c.b] != [1.0, 1.0, 1.0] {
                    out.push(FilterStep::Matrix(shadow_matrix(c.with_alpha(1.0))));
                }
            }
        }
    }
    out
}

/// A tint's matrix over premultiplied color: black to `black`, white to `white`, by luminance, mixed `t` of
/// the way from the color as it was.
fn tint(black: Color, white: Color, t: f32) -> [f32; 16] {
    let mut m = [0.0; 16];
    for (r, (b, w)) in [(black.r, white.r), (black.g, white.g), (black.b, white.b)]
        .into_iter()
        .enumerate()
    {
        for (c, l) in LUMA.iter().enumerate() {
            m[r * 4 + c] = t * (w - b) * l + if r == c { 1.0 - t } else { 0.0 };
        }
        m[r * 4 + 3] = t * b;
    }
    m[15] = 1.0;
    m
}

/// The last stroke effect, which masks the layer in place of its masks.
pub(crate) fn stroke(effects: &[Effect]) -> Option<&StrokeFx> {
    effects.iter().rev().find_map(|e| match e {
        Effect::Stroke(s) => Some(&**s),
        _ => None,
    })
}

/// Draws the mask a stroke effect makes of `masks` at frame `f` through `world` and opens what it masks, as a
/// [`Cmd::PushMask`] the caller pops; returns false, drawing nothing, when it names no mask the layer has, which
/// then keeps its masks.
pub(crate) fn push_stroke(
    s: &StrokeFx,
    masks: &[Mask],
    f: f32,
    world: &Transform,
    out: &mut Vec<Cmd>,
    sc: &mut Scratch,
) -> bool {
    let which = if opt(&s.all, f, 0.0) != 0.0 {
        0..masks.len()
    } else {
        // Masks count from one.
        match usize::try_from(opt(&s.mask, f, 0.0) as i64 - 1) {
            Ok(i) if i < masks.len() => i..i + 1,
            _ => return false,
        }
    };
    let work = &mut sc.work;
    for m in &masks[which] {
        let path = new_path(&mut work.paths, |b| m.shape.build(f, false, b));
        sc.geoms.push(Geom {
            path,
            xform: IDENTITY,
            merge: None,
        });
    }
    let (a, b) = (opt(&s.start, f, 0.0), opt(&s.end, f, 100.0));
    trim(&mut sc.geoms, world, (a, b, 0.0), false, work);
    let path = new_path(&mut work.paths, |b| {
        for g in &sc.geoms {
            append(b, &g.path, &IDENTITY);
        }
    });
    for g in sc.geoms.drain(..) {
        recycle(&mut work.paths, g.path);
    }
    let alpha = opt(&s.opacity, f, 1.0).clamp(0.0, 1.0);
    out.push(Cmd::PushMask {
        luminance: false,
        inverted: false,
    });
    out.push(Cmd::Path {
        path,
        transform: *world,
        style: PathStyle::Stroke(Stroke {
            // ThorVG's brush is twice the size across.
            width: 2.0 * opt(&s.size, f, 0.0).max(0.0),
            cap: LineCap::Round,
            join: LineJoin::Round,
            ..Stroke::default()
        }),
        brush: Brush::Solid(Color::WHITE.with_alpha(alpha)),
    });
    out.push(Cmd::MaskContent);
    true
}
