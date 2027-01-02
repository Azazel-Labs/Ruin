//! Text animators, an After Effects extension Lottie 1.0.1 leaves out: each a range selector, which picks a share
//! of each glyph by its place in the text, and the properties it moves that share of the way to (an offset, scale
//! and turn, opacity, fill and stroke colors, a stroke width, extra tracking and line spacing), applied glyph by
//! glyph as ThorVG applies them.

use super::*;

/// A text animator (`a` of a text layer's text): what it selects and what it changes.
#[derive(Clone, Debug)]
pub(crate) struct Animator {
    start: Option<Prop>,
    end: Option<Prop>,
    offset: Option<Prop>,
    amount: Option<Prop>,
    max_ease: Option<Prop>,
    min_ease: Option<Prop>,
    smoothness: Option<Prop>,
    /// What a glyph's place counts: 1 characters, 2 characters but spaces, 3 words, 4 lines.
    based: u8,
    /// 1 square, 2 ramp up, 3 ramp down, 4 triangle, 5 round, 6 smooth.
    shape: u8,
    /// Whether start, end and offset count places rather than percent of the text.
    by_index: bool,
    position: Option<Prop>,
    scale: Option<Prop>,
    rotation: Option<Prop>,
    opacity: Option<Prop>,
    fill: Option<Prop>,
    fill_opacity: Option<Prop>,
    stroke: Option<Prop>,
    stroke_width: Option<Prop>,
    stroke_opacity: Option<Prop>,
    tracking: Option<Prop>,
    line_spacing: Option<Prop>,
}

/// The text animators of a text layer's `a`, naming what they ask that isn't drawn.
pub(crate) fn animators(v: &Value, w: &mut Warnings) -> Vec<Animator> {
    let mut out = Vec::new();
    for a in v.items() {
        let a = w.obj(a, &TEXT_ANIMATOR);
        let s = a.obj("s", &TEXT_SELECTOR, w);
        let p = a.obj("a", &TEXT_STYLE, w);
        if s.flag("t") == Some(true) {
            w.add("expression text selectors aren't run: their range is drawn as a range selector");
        }
        if s.flag("rn") == Some(true) {
            w.add("randomized text selectors are drawn in order");
        }
        for (key, what) in [
            ("a", "anchor points"),
            ("sk", "skews"),
            ("sa", "skews"),
            ("rx", "turns in 3D"),
            ("ry", "turns in 3D"),
            ("fh", "hues"),
            ("fs", "saturations"),
            ("fb", "brightnesses"),
            ("bl", "blurs"),
        ] {
            if p.get(key).is_some() {
                w.add(&format!("text animators' {what} aren't drawn"));
            }
        }
        let based = s.int("b").unwrap_or(1).clamp(1, 4) as u8;
        out.push(Animator {
            start: s.prop("s", w),
            end: s.prop("e", w),
            offset: s.prop("o", w),
            amount: s.prop("a", w),
            max_ease: s.prop("xe", w),
            min_ease: s.prop("ne", w),
            smoothness: s.prop("sm", w),
            based,
            shape: s.int("sh").unwrap_or(1).clamp(1, 6) as u8,
            by_index: s.int("r") == Some(2),
            position: p.prop("p", w),
            scale: p.prop("s", w),
            rotation: p.prop("r", w),
            opacity: p.prop("o", w),
            fill: p.prop("fc", w),
            fill_opacity: p.prop("fo", w),
            stroke: p.prop("sc", w),
            stroke_width: p.prop("sw", w),
            stroke_opacity: p.prop("so", w),
            tracking: p.prop("t", w),
            line_spacing: p.prop("ls", w),
        });
    }
    out
}

/// A glyph's place in its text, each way a selector can count it.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Place {
    /// Bytes of the text set before it (line breaks, and spaces a line wraps at, left out).
    pub(crate) index: usize,
    /// Spaces set before it, and lines before its own.
    pub(crate) spaces: usize,
    pub(crate) line: usize,
    /// The text's length in bytes.
    pub(crate) total: usize,
}

/// What a text's animators do to one glyph, at frame `f`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Moved {
    /// Moved by, in the layer's units, scaled by and turned by (degrees, clockwise) about its origin.
    pub(crate) offset: [f32; 2],
    pub(crate) scale: [f32; 2],
    pub(crate) turn: f32,
    pub(crate) opacity: f32,
    pub(crate) fill: Option<Color>,
    pub(crate) stroke: Option<Color>,
    /// Its stroke's width, when an animator sets one.
    pub(crate) stroke_width: Option<f32>,
    /// Tracking added before it and after, at size 100, and line spacing its line takes, in the layer's units.
    pub(crate) tracking: f32,
    pub(crate) line_spacing: f32,
}

/// What `animators` do at frame `f` to the glyph at `place`, filled `fill` and stroked `stroke` by its document;
/// `None` when none selects it.
pub(crate) fn animate(
    animators: &[Animator],
    f: f32,
    place: Place,
    fill: Option<Color>,
    stroke: Option<Color>,
) -> Option<Moved> {
    let mut m = Moved {
        offset: [0.0; 2],
        scale: [1.0; 2],
        turn: 0.0,
        opacity: 1.0,
        fill,
        stroke,
        stroke_width: None,
        tracking: 0.0,
        line_spacing: 0.0,
    };
    let mut any = false;
    let (mut fill_opacity, mut stroke_opacity) = (1.0f32, 1.0f32);
    for a in animators {
        let at = match a.based {
            2 => place.index.saturating_sub(place.spaces),
            3 => place.line + place.spaces,
            4 => place.line,
            _ => place.index,
        };
        let k = a.factor(f, place.total as f32, at as f32);
        if k == 0.0 {
            continue;
        }
        any = true;
        let p = opt2(&a.position, f, [0.0; 2]);
        m.offset = [m.offset[0] + k * p[0], m.offset[1] + k * p[1]];
        let s = opt2(&a.scale, f, [100.0; 2]);
        m.scale = [
            m.scale[0] * (k * (s[0] / 100.0 - 1.0) + 1.0),
            m.scale[1] * (k * (s[1] / 100.0 - 1.0) + 1.0),
        ];
        m.turn += k * opt(&a.rotation, f, 0.0);
        let toward = |from: f32, p: &Option<Prop>| from - k * (from - opt(p, f, 100.0) / 100.0);
        m.opacity = toward(m.opacity, &a.opacity);
        fill_opacity = toward(fill_opacity, &a.fill_opacity);
        stroke_opacity = toward(stroke_opacity, &a.stroke_opacity);
        let black = Color::rgba(0.0, 0.0, 0.0, 1.0);
        if let (Some(c), Some(_)) = (m.fill, &a.fill) {
            m.fill = Some(lerp(c, color(&a.fill, f, 1.0), k));
        }
        if a.stroke.is_some() {
            m.stroke = Some(lerp(m.stroke.unwrap_or(black), color(&a.stroke, f, 1.0), k));
        }
        if a.stroke_width.is_some() {
            m.stroke_width = Some(k * opt(&a.stroke_width, f, 0.0));
            m.stroke.get_or_insert(black);
        }
        m.tracking += k * opt(&a.tracking, f, 0.0);
        m.line_spacing = m.line_spacing.max(k * opt(&a.line_spacing, f, 0.0));
    }
    if !any {
        return None;
    }
    m.fill = m.fill.map(|c| c.with_alpha(c.a * fill_opacity));
    m.stroke = m.stroke.map(|c| c.with_alpha(c.a * stroke_opacity));
    Some(m)
}

/// Straight color `a` a share `k` of the way to `b`.
fn lerp(a: Color, b: Color, k: f32) -> Color {
    let l = |x: f32, y: f32| x + (y - x) * k;
    Color::rgba(l(a.r, b.r), l(a.g, b.g), l(a.b, b.b), a.a)
}

impl Animator {
    /// How much of its change the glyph at place `at` of `total` takes at frame `f`, 0 to 1 times its amount.
    fn factor(&self, f: f32, total: f32, at: f32) -> f32 {
        let offset = opt(&self.offset, f, 0.0);
        let (mut start, mut end) = (opt(&self.start, f, 0.0) + offset, opt(&self.end, f, 100.0) + offset);
        if !self.by_index {
            if total <= 0.0 {
                return 0.0;
            }
            start *= total / 100.0;
            end *= total / 100.0;
        }
        let same = (end - start).abs() < 1e-6;
        let mut k = match self.shape {
            2 if same => f32::from(u8::from(at >= end)),
            2 => (0.5 + at - start) / (end - start),
            3 if same => f32::from(u8::from(at < end)),
            3 => 1.0 - (0.5 + at - start) / (end - start),
            4 if same => 0.0,
            4 => {
                let k = 2.0 * (0.5 + at - start) / (end - start);
                if k < 1.0 { k } else { 2.0 - k }
            }
            5 | 6 if same => 0.0,
            5 => {
                let half = 0.5 * (end - start);
                let t = (at + 0.5 - start).clamp(0.0, end - start) - half;
                (1.0 - t * t / (half * half)).max(0.0).sqrt()
            }
            6 => {
                let t = (at + 0.5 - start).clamp(0.0, end - start);
                0.5 * (1.0 + (std::f32::consts::PI * (1.0 + 2.0 * t / (end - start))).cos())
            }
            _ => {
                let smooth = opt(&self.smoothness, f, 100.0);
                if smooth == 0.0 {
                    f32::from(u8::from(at >= start.round_ties_even() && at < end.round_ties_even()))
                } else {
                    let mut k = 0.0;
                    if at >= start.floor() {
                        let d = at - start;
                        k = if d < 0.0 { end.min(1.0) + d } else { end - at };
                    }
                    let smooth = smooth / 100.0;
                    (k - (1.0 - smooth) * 0.5) / smooth
                }
            }
        };
        k = k.clamp(0.0, 1.0);
        let max_ease = opt(&self.max_ease, f, 0.0).clamp(-100.0, 100.0);
        let min_ease = opt(&self.min_ease, f, 0.0).clamp(-100.0, 100.0);
        if max_ease != 0.0 || min_ease != 0.0 {
            let (mut i, mut o) = ((1.0, 1.0), (0.0, 0.0));
            if max_ease > 0.0 {
                i.0 = 1.0 - max_ease / 100.0;
            } else {
                i.1 = 1.0 + max_ease / 100.0;
            }
            if min_ease > 0.0 {
                o.0 = min_ease / 100.0;
            } else {
                o.1 = -min_ease / 100.0;
            }
            k = ease(o, i, k).clamp(0.0, 1.0);
        }
        // As ThorVG has it, a selector without an amount changes nothing.
        k * opt(&self.amount, f, 0.0) / 100.0
    }
}

#[cfg(all(test, feature = "lottie"))]
mod tests {
    use super::*;

    fn animator(selector: &str, style: &str) -> (Vec<Animator>, Vec<String>) {
        let v = json::parse(&format!(r#"[{{"s":{{{selector}}},"a":{{{style}}}}}]"#)).unwrap();
        let mut w = Warnings::default();
        let a = animators(&v, &mut w);
        (a, w.list)
    }

    fn place(index: usize, total: usize) -> Place {
        Place {
            index,
            total,
            ..Place::default()
        }
    }

    #[test]
    fn selectors_pick_a_share_of_each_glyph() {
        let (a, w) = animator(r#""a":{"a":0,"k":100},"s":{"a":0,"k":0},"e":{"a":0,"k":50}"#, "");
        assert!(w.is_empty(), "{w:?}");
        let shares: Vec<f32> = (0..4).map(|i| a[0].factor(0.0, 4.0, i as f32)).collect();
        assert_eq!(shares, [1.0, 1.0, 0.0, 0.0]);
        // A ramp up across the text by index, and no amount changing nothing.
        let (a, _) = animator(
            r#""a":{"a":0,"k":50},"sh":2,"r":2,"s":{"a":0,"k":0},"e":{"a":0,"k":4}"#,
            "",
        );
        let shares: Vec<f32> = (0..4).map(|i| a[0].factor(0.0, 4.0, i as f32)).collect();
        assert_eq!(shares, [0.0625, 0.1875, 0.3125, 0.4375]);
        let (a, _) = animator("", "");
        assert_eq!(a[0].factor(0.0, 4.0, 0.0), 0.0);
    }

    #[test]
    fn selected_glyphs_move_turn_and_recolor() {
        let (a, w) = animator(
            r#""a":{"a":0,"k":100},"s":{"a":0,"k":0},"e":{"a":0,"k":50}"#,
            r#""p":{"a":0,"k":[0,-10]},"s":{"a":0,"k":[200,50]},"r":{"a":0,"k":30},"o":{"a":0,"k":50},
                "fc":{"a":0,"k":[0,0,1]},"t":{"a":0,"k":20},"sk":{"a":0,"k":10}"#,
        );
        assert_eq!(w, ["text animators' skews aren't drawn"]);
        let red = Some(Color::rgba(1.0, 0.0, 0.0, 1.0));
        let m = animate(&a, 0.0, place(0, 4), red, None).unwrap();
        assert_eq!(
            (m.offset, m.scale, m.turn, m.opacity, m.tracking),
            ([0.0, -10.0], [2.0, 0.5], 30.0, 0.5, 20.0)
        );
        assert_eq!(m.fill, Some(Color::rgba(0.0, 0.0, 1.0, 1.0)));
        assert_eq!(m.stroke, None);
        assert!(animate(&a, 0.0, place(2, 4), red, None).is_none());
    }
}
