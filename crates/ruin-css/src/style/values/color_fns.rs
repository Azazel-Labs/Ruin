//! CSS Color 4 and 5's color functions: `rgb()`, `hsl()`, `hwb()`, `lab()`, `lch()`, `oklab()`, `oklch()`,
//! `color()` and `color-mix()`, in their modern and legacy forms, with `none`, math on channels and relative
//! colors (`oklch(from var(--brand) calc(l + 0.1) c h)`). Each is converted to sRGB as it's parsed, gamut
//! mapped the way CSS does.

use super::color_spaces::{Space, convert, to_srgb_gamut};
use super::*;

/// A channel's value, or `None` for `none` (a missing channel).
type Channel = Option<f64>;

/// What a function's channels are, as numbers: their spaces, and what 100% of each is.
struct Form {
    space: Space,
    /// 100% of each channel and of alpha.
    percent: [f64; 3],
    /// Which channel is a hue (an angle), if one is.
    hue: Option<usize>,
}

fn form(name: &str) -> Option<Form> {
    let f = |space, percent, hue| Some(Form { space, percent, hue });
    match name {
        "rgb" | "rgba" => f(Space::Srgb, [255.0; 3], None),
        "hsl" | "hsla" => f(Space::Hsl, [0.0, 100.0, 100.0], Some(0)),
        "hwb" => f(Space::Hwb, [0.0, 100.0, 100.0], Some(0)),
        "lab" => f(Space::Lab, [100.0, 125.0, 125.0], None),
        "lch" => f(Space::Lch, [100.0, 150.0, 0.0], Some(2)),
        "oklab" => f(Space::Oklab, [1.0, 0.4, 0.4], None),
        "oklch" => f(Space::Oklch, [1.0, 0.4, 0.0], Some(2)),
        _ => None,
    }
}

/// A color function's color, after its name (lowercase) and with its arguments; `None` if it isn't one, or
/// doesn't parse.
pub(crate) fn color_function(name: &str, args: &mut Input<'_, '_>) -> Option<Color> {
    match name {
        "color" => color_space_function(args),
        "color-mix" => color_mix(args),
        "alpha" => alpha_function(args),
        "contrast-color" => {
            let c = origin_color(args)?;
            args.at_end().then(|| contrast_color(c))
        }
        _ => {
            let form = form(name)?;
            channels_function(&form, args)
        }
    }
}

/// The channels of a function in `form`, and its alpha, as numbers in its space.
fn channels_function(form: &Form, args: &mut Input<'_, '_>) -> Option<Color> {
    // `rgb()`'s channels run to 255, `color(srgb)`'s to 1.
    let scale = if form.space == Space::Srgb { 255.0 } else { 1.0 };
    let origin = relative_origin(args, form.space)?.map(|mut o| {
        o.channels = o.channels.map(|c| c * scale);
        o
    });
    let names = form.space.channels();
    let mut values: [Channel; 3] = [None; 3];
    let mut alpha: Channel = Some(1.0);
    let mut commas = false;
    // Which channels are percentages.
    let mut percent = [false; 3];
    for (i, v) in values.iter_mut().enumerate() {
        if i > 0 && args.eat(Tok::Comma) != commas {
            // Every channel is after a comma, or none is.
            if i > 1 {
                return None;
            }
            commas = true;
        }
        let start = args.pos;
        let refs = Refs {
            names,
            origin: origin.as_ref(),
            percent: form.percent[i],
            hue: form.hue == Some(i),
        };
        *v = channel(args, &refs)?;
        percent[i] = args.toks[start..args.pos]
            .iter()
            .any(|t| matches!(t.tok, Tok::Percentage(_)));
    }
    let ends = if commas {
        args.eat(Tok::Comma)
    } else {
        args.eat(Tok::Delim('/'))
    };
    if ends {
        let refs = Refs {
            names,
            origin: origin.as_ref(),
            percent: 1.0,
            hue: false,
        };
        alpha = channel(args, &refs)?;
    } else if let Some(o) = &origin {
        alpha = Some(o.alpha);
    }
    if !args.at_end() {
        return None;
    }
    // The legacy comma form is `rgb()`'s and `hsl()`'s alone. It takes no `none` and no relative origin, and doesn't
    // mix numbers with percentages.
    if commas {
        let kinds = match form.space {
            Space::Srgb => percent == [percent[0]; 3],
            Space::Hsl => percent == [false, true, true],
            _ => false,
        };
        if !kinds || origin.is_some() || values.iter().any(Option::is_none) || alpha.is_none() {
            return None;
        }
    }
    let color = finish(form.space, values.map(|v| v.map(|v| v / scale)), alpha);
    Some(match form.space {
        // sRGB's older forms are 8 bits a channel, whatever they're written in: `rgb(0% 50% 0%)` is `green`.
        Space::Srgb | Space::Hsl | Space::Hwb if origin.is_none() => {
            let whole = |v: f32| (v * 255.0).round() / 255.0;
            Color::rgba(whole(color.r), whole(color.g), whole(color.b), color.a)
        }
        _ => color,
    })
}

/// `color(<space> c1 c2 c3 [/ alpha])`, or its relative form.
fn color_space_function(args: &mut Input<'_, '_>) -> Option<Color> {
    let save = args.pos;
    let has_from = args.eat_ident("from");
    args.pos = save;
    // `color(from <color> <space> ...)`: the space comes after the origin.
    let (space, origin) = if has_from {
        args.eat_ident("from");
        let origin_color = origin_color(args)?;
        let space = Space::named(&lowercase(args.ident()?)).filter(|s| s.in_color_function())?;
        (space, Some(Origin::of(origin_color, space)))
    } else {
        let space = Space::named(&lowercase(args.ident()?)).filter(|s| s.in_color_function())?;
        (space, None)
    };
    let names = match space {
        Space::XyzD50 | Space::XyzD65 => ["x", "y", "z"],
        _ => ["r", "g", "b"],
    };
    let mut values: [Channel; 3] = [None; 3];
    for v in &mut values {
        let refs = Refs {
            names,
            origin: origin.as_ref(),
            percent: 1.0,
            hue: false,
        };
        *v = channel(args, &refs)?;
    }
    let mut alpha = origin.as_ref().map_or(Some(1.0), |o| Some(o.alpha));
    if args.eat(Tok::Delim('/')) {
        let refs = Refs {
            names,
            origin: origin.as_ref(),
            percent: 1.0,
            hue: false,
        };
        alpha = channel(args, &refs)?;
    }
    args.at_end().then(|| finish(space, values, alpha))
}

/// `alpha(from <color> / <alpha>)`: the origin with another alpha, which can refer to the origin's as `alpha`.
fn alpha_function(args: &mut Input<'_, '_>) -> Option<Color> {
    if !args.eat_ident("from") {
        return None;
    }
    let c = origin_color(args)?;
    if !args.eat(Tok::Delim('/')) {
        return None;
    }
    let origin = Origin::of(c, Space::Srgb);
    let refs = Refs {
        names: ["", "", ""],
        origin: Some(&origin),
        percent: 1.0,
        hue: false,
    };
    let alpha = channel(args, &refs)?;
    args.at_end()
        .then(|| Color::rgba(c.r, c.g, c.b, alpha.unwrap_or(0.0).clamp(0.0, 1.0) as f32))
}

/// `contrast-color()`'s answer for a background of `c`: white or black, whichever has the higher WCAG 2.1
/// contrast ratio with it (white when they tie). Alpha is left out: the color is taken as a solid background.
pub(crate) fn contrast_color(c: Color) -> Color {
    let linear = |v: f32| {
        let v = f64::from(v.clamp(0.0, 1.0));
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let l = 0.2126 * linear(c.r) + 0.7152 * linear(c.g) + 0.0722 * linear(c.b);
    if 1.05 / (l + 0.05) >= (l + 0.05) / 0.05 {
        Color::WHITE
    } else {
        Color::BLACK
    }
}

/// A relative color's origin, converted to `space`: `from <color>` if that's next.
fn relative_origin(args: &mut Input<'_, '_>, space: Space) -> Option<Option<Origin>> {
    if !args.eat_ident("from") {
        return Some(None);
    }
    let c = origin_color(args)?;
    Some(Some(Origin::of(c, space)))
}

/// The color after `from`. (`currentcolor` isn't known as a value is parsed, so isn't an origin yet.)
fn origin_color(args: &mut Input<'_, '_>) -> Option<Color> {
    match args.color()? {
        ColorValue::Color(c) => Some(c),
        ColorValue::CurrentColor => None,
    }
}

/// A relative color's origin, in the space of the function it's in.
struct Origin {
    channels: [f64; 3],
    alpha: f64,
}

impl Origin {
    fn of(c: Color, space: Space) -> Origin {
        let mut channels = convert(Space::Srgb, space, [c.r as f64, c.g as f64, c.b as f64]);
        if let Some(h) = space.hue()
            && channels[h].is_nan()
        {
            channels[h] = 0.0;
        }
        Origin {
            channels,
            alpha: c.a as f64,
        }
    }
}

/// What a channel's value refers to: the origin's channels by name, and what 100% is.
struct Refs<'o> {
    names: [&'static str; 3],
    origin: Option<&'o Origin>,
    percent: f64,
    hue: bool,
}

impl Refs<'_> {
    fn named(&self, name: &str) -> Option<f64> {
        let o = self.origin?;
        if name == "alpha" {
            return Some(o.alpha);
        }
        self.names.iter().position(|n| *n == name).map(|i| o.channels[i])
    }
}

/// One channel: `none`, a number, a percentage, an angle (for a hue), an origin's channel, or math on them.
fn channel(args: &mut Input<'_, '_>, refs: &Refs<'_>) -> Option<Channel> {
    if args.eat_ident("none") {
        return Some(None);
    }
    let v = match args.peek()? {
        Tok::Function(f) if is_math(&lowercase(f)) => {
            args.pos += 1;
            let mut inner = args.args()?;
            let v = math_function(&lowercase(f), &mut inner, refs)?;
            inner.at_end().then_some(v)?
        }
        _ => operand(args, refs)?,
    };
    v.is_finite().then_some(Some(v))
}

fn is_math(f: &str) -> bool {
    matches!(f, "calc" | "min" | "max" | "clamp" | "abs" | "sign" | "round")
}

/// A math function's value, after its name and with its arguments.
fn math_function(f: &str, args: &mut Input<'_, '_>, refs: &Refs<'_>) -> Option<f64> {
    let list = |args: &mut Input<'_, '_>| -> Option<Vec<f64>> {
        let mut out = vec![sum(args, refs)?];
        while args.eat(Tok::Comma) {
            out.push(sum(args, refs)?);
        }
        Some(out)
    };
    Some(match f {
        "calc" => sum(args, refs)?,
        "min" => list(args)?.into_iter().fold(f64::INFINITY, f64::min),
        "max" => list(args)?.into_iter().fold(f64::NEG_INFINITY, f64::max),
        "clamp" => match list(args)?.as_slice() {
            [lo, v, hi] => v.min(*hi).max(*lo),
            _ => return None,
        },
        "abs" => sum(args, refs)?.abs(),
        "sign" => sum(args, refs)?.signum(),
        "round" => match list(args)?.as_slice() {
            [v] => v.round(),
            [v, step] if *step != 0.0 => (v / step).round() * step,
            _ => return None,
        },
        _ => return None,
    })
}

/// `a + b - c ...`.
fn sum(args: &mut Input<'_, '_>, refs: &Refs<'_>) -> Option<f64> {
    let mut v = product(args, refs)?;
    loop {
        if args.eat(Tok::Delim('+')) {
            v += product(args, refs)?;
        } else if args.eat(Tok::Delim('-')) {
            v -= product(args, refs)?;
        } else {
            return Some(v);
        }
    }
}

/// `a * b / c ...`.
fn product(args: &mut Input<'_, '_>, refs: &Refs<'_>) -> Option<f64> {
    let mut v = factor(args, refs)?;
    loop {
        if args.eat(Tok::Delim('*')) {
            v *= factor(args, refs)?;
        } else if args.eat(Tok::Delim('/')) {
            v /= factor(args, refs)?;
        } else {
            return Some(v);
        }
    }
}

fn factor(args: &mut Input<'_, '_>, refs: &Refs<'_>) -> Option<f64> {
    match args.peek()? {
        Tok::LParen => {
            args.pos += 1;
            let v = sum(args, refs)?;
            args.eat(Tok::RParen).then_some(v)
        }
        Tok::Function(f) if is_math(&lowercase(f)) => {
            args.pos += 1;
            let mut inner = args.args()?;
            let v = math_function(&lowercase(f), &mut inner, refs)?;
            inner.at_end().then_some(v)
        }
        _ => operand(args, refs),
    }
}

/// A number, percentage, angle or name, as the channel's number.
fn operand(args: &mut Input<'_, '_>, refs: &Refs<'_>) -> Option<f64> {
    let v = match args.peek()? {
        Tok::Number(v) => v as f64,
        Tok::Percentage(p) => p as f64 / 100.0 * refs.percent,
        Tok::Dimension(..) if refs.hue => return args.angle().map(f64::from),
        Tok::Ident(name) => match lowercase(name).as_str() {
            "pi" => std::f64::consts::PI,
            "e" => std::f64::consts::E,
            name => refs.named(name)?,
        },
        _ => return None,
    };
    args.pos += 1;
    Some(v)
}

/// The color with `values` and `alpha` in `space`, as sRGB within its gamut: missing channels are zero.
fn finish(space: Space, values: [Channel; 3], alpha: Channel) -> Color {
    let mut c = values.map(|v| v.unwrap_or(0.0));
    match space {
        // Lightness is 0 to 100 (or 1), saturation and whiteness not below 0, chroma not below 0.
        Space::Hsl => c[1] = c[1].max(0.0),
        Space::Lab => c[0] = c[0].clamp(0.0, 100.0),
        Space::Lch => (c[0], c[1]) = (c[0].clamp(0.0, 100.0), c[1].max(0.0)),
        Space::Oklab => c[0] = c[0].clamp(0.0, 1.0),
        Space::Oklch => (c[0], c[1]) = (c[0].clamp(0.0, 1.0), c[1].max(0.0)),
        _ => {}
    }
    // Legacy rgb() and hsl() clip in sRGB, as browsers have always drawn them.
    let rgb = match space {
        Space::Srgb => c.map(|v| v.clamp(0.0, 1.0)),
        Space::Hsl | Space::Hwb => convert(space, Space::Srgb, c).map(|v| v.clamp(0.0, 1.0)),
        _ => to_srgb_gamut(space, c),
    }
    .map(tidy);
    Color::rgba(
        rgb[0] as f32,
        rgb[1] as f32,
        rgb[2] as f32,
        alpha.unwrap_or(0.0).clamp(0.0, 1.0) as f32,
    )
}

/// Whether the color `color` starts with is in one of sRGB's older forms (a name, `#rgb`, `rgb()`, `hsl()`, `hwb()`,
/// none of them from another color), which gradients mix in sRGB as they always have.
pub(crate) fn older_form(color: &Input<'_, '_>) -> bool {
    let mut color = color.clone();
    !matches!(color.next(), Some(Tok::Function(f)) if color.eat_ident("from") || matches!(
        lowercase(f).as_str(),
        "color" | "color-mix" | "lab" | "lch" | "oklab" | "oklch"
    ))
}

/// `color-mix(in <space> [<hue> hue]?, <color> <percentage>?, <color> <percentage>?)`, as CSS Color 5 mixes:
/// in premultiplied alpha, hues the way asked, alpha scaled down when the percentages add up to less than 100%.
fn color_mix(args: &mut Input<'_, '_>) -> Option<Color> {
    let mixing = Mixing::parse(args)?;
    let item = |args: &mut Input<'_, '_>| -> Option<(Color, Option<f64>)> {
        if !args.eat(Tok::Comma) {
            return None;
        }
        let pct = |args: &mut Input<'_, '_>| match args.peek() {
            Some(Tok::Percentage(p)) => {
                args.pos += 1;
                Some(p as f64 / 100.0)
            }
            Some(Tok::Function(f)) if is_math(&lowercase(f)) => math_percentage(args),
            _ => None,
        };
        let before = pct(args);
        let c = origin_color(args)?;
        let after = if before.is_none() { pct(args) } else { None };
        Some((c, before.or(after)))
    };
    let (a, pa) = item(args)?;
    let (b, pb) = item(args)?;
    if !args.at_end() {
        return None;
    }
    let (p1, p2) = match (pa, pb) {
        (None, None) => (0.5, 0.5),
        (Some(p), None) => (p, 1.0 - p),
        (None, Some(p)) => (1.0 - p, p),
        (Some(p), Some(q)) => (p, q),
    };
    if !(0.0..=1.0).contains(&p1) || !(0.0..=1.0).contains(&p2) {
        return None;
    }
    let total = p1 + p2;
    if total <= 0.0 {
        return None;
    }
    let (w1, w2) = (p1 / total, p2 / total);
    let c = mixing.mix([(a, w1), (b, w2)]);
    Some(c.with_alpha((f64::from(c.a) * total.min(1.0)) as f32))
}

/// A math function that works out to a percentage, next, as a fraction within 0 and 1, which CSS holds the result of one
/// to where a plain percentage beyond them is invalid. Takes nothing when it isn't one: a number, or the two added.
fn math_percentage(args: &mut Input<'_, '_>) -> Option<f64> {
    let start = args.pos;
    // A percentage is as many times more as `100%` stands for, where a number stays and the two added do neither.
    let mut at = |percent: f64| {
        args.pos = start;
        let refs = Refs {
            names: [""; 3],
            origin: None,
            percent,
            hue: false,
        };
        channel(args, &refs).flatten()
    };
    let (one, two) = (at(1.0), at(2.0));
    let written = args.toks[start..args.pos].iter();
    let found = written.clone().any(|t| matches!(t.tok, Tok::Percentage(_)));
    match (one, two) {
        (Some(one), Some(two)) if found && (two - 2.0 * one).abs() < 1e-9 => Some(one.clamp(0.0, 1.0)),
        _ => {
            args.pos = start;
            None
        }
    }
}

/// A color interpolation method: the space `color-mix()` or a gradient mixes in, and the way it goes from one hue
/// to another when the space has one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mixing {
    pub space: Space,
    pub hue: Hue,
}

impl Mixing {
    /// What colors not all written in sRGB's older forms are mixed in when nothing else is asked for.
    pub const OKLAB: Mixing = Mixing {
        space: Space::Oklab,
        hue: Hue::Shorter,
    };

    /// `in <space> [<hue> hue]?`, next.
    pub(crate) fn parse(args: &mut Input<'_, '_>) -> Option<Mixing> {
        if !args.eat_ident("in") {
            return None;
        }
        let space = Space::named(&lowercase(args.ident()?))?;
        let mut hue = Hue::Shorter;
        if space.hue().is_some()
            && let Some(Tok::Ident(word)) = args.peek()
        {
            hue = match lowercase(word).as_str() {
                "shorter" => Hue::Shorter,
                "longer" => Hue::Longer,
                "increasing" => Hue::Increasing,
                "decreasing" => Hue::Decreasing,
                _ => return None,
            };
            args.pos += 1;
            if !args.eat_ident("hue") {
                return None;
            }
        }
        Some(Mixing { space, hue })
    }

    /// Two colors mixed, each with its weight (they add up to 1): in premultiplied alpha, but for hues.
    pub fn mix(self, [(a, w1), (b, w2)]: [(Color, f64); 2]) -> Color {
        let space = self.space;
        let channels = |c: Color| {
            let mut v = convert(Space::Srgb, space, [c.r as f64, c.g as f64, c.b as f64]);
            // An achromatic color has no hue: it takes the other's.
            if let Some(h) = space.hue() {
                let chroma = match space {
                    Space::Hsl | Space::Hwb => (c.r.max(c.g).max(c.b) - c.r.min(c.g).min(c.b)) as f64,
                    _ => v[1],
                };
                if chroma.abs() < 1e-4 || v[h].is_nan() {
                    v[h] = f64::NAN;
                }
            }
            v
        };
        let (mut ca, mut cb) = (channels(a), channels(b));
        if let Some(h) = space.hue() {
            match (ca[h].is_nan(), cb[h].is_nan()) {
                (true, false) => ca[h] = cb[h],
                (false, true) => cb[h] = ca[h],
                (true, true) => (ca[h], cb[h]) = (0.0, 0.0),
                _ => {}
            }
            (ca[h], cb[h]) = self.hue.fix(ca[h], cb[h]);
        }
        let (aa, ab) = (a.a as f64, b.a as f64);
        let alpha = aa * w1 + ab * w2;
        let mut out = [0.0; 3];
        for i in 0..3 {
            out[i] = if Some(i) == space.hue() {
                ca[i] * w1 + cb[i] * w2
            } else if alpha > 0.0 {
                (ca[i] * aa * w1 + cb[i] * ab * w2) / alpha
            } else {
                0.0
            };
        }
        if let Some(h) = space.hue() {
            out[h] = out[h].rem_euclid(360.0);
        }
        let rgb = match space {
            Space::Srgb => out.map(|v| v.clamp(0.0, 1.0)),
            _ => to_srgb_gamut(space, out),
        }
        .map(tidy);
        Color::rgba(
            rgb[0] as f32,
            rgb[1] as f32,
            rgb[2] as f32,
            alpha.clamp(0.0, 1.0) as f32,
        )
    }
}

/// A channel within rounding of 0 or 1 as exactly that, so `hsl(120 100% 50%)` is `#0f0` to the bit.
fn tidy(v: f64) -> f64 {
    const NEAR: f64 = 1e-9;
    if v.abs() < NEAR {
        0.0
    } else if (v - 1.0).abs() < NEAR {
        1.0
    } else {
        v
    }
}

/// How `color-mix()` or a gradient goes from one hue to another.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Hue {
    #[default]
    Shorter,
    Longer,
    Increasing,
    Decreasing,
}

impl Hue {
    /// The two hues, one moved by a turn so that going from the first to the second is the way asked.
    fn fix(self, mut a: f64, mut b: f64) -> (f64, f64) {
        let d = b - a;
        match self {
            Hue::Shorter if d > 180.0 => a += 360.0,
            Hue::Shorter if d < -180.0 => b += 360.0,
            Hue::Longer if d > 0.0 && d < 180.0 => a += 360.0,
            Hue::Longer if d > -180.0 && d <= 0.0 => b += 360.0,
            Hue::Increasing if b < a => b += 360.0,
            Hue::Decreasing if a < b => a += 360.0,
            _ => {}
        }
        (a, b)
    }
}
