//! `random()`: a number between two others that's chosen once and stays chosen. As `sibling-index()`'s are, a
//! declaration with one is kept as written, and each element's cascade puts its number in place of its key.
//!
//! Which number is worked out, not drawn: from the name a value is shared by, the property and the element, whichever
//! of them its first argument names. So it's the same after every restyle, in a fresh frame, and each time the page
//! opens, with nothing to remember.

use super::Ty;
use crate::dom::{Diagnostic, SourceId, Span};
use crate::style::sheet::components;
use crate::style::token::{Tok, Token, name_eq, name_value, tokenize};
use crate::style::values::Input;

/// Which of the values that could be shared a `random()` shares.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Key {
    /// Its `--name`, which says what shares it whatever else does.
    name: Option<String>,
    /// Each element has its own (`element-scoped`, and `auto`).
    pub(crate) element: bool,
    /// Each property has its own (`property-scoped`), and each `random()` in it (`property-index-scoped`, `auto`).
    property: bool,
    index: bool,
    /// What a browser writes in place of those two in a value it computed (`ua-width-1`), as a page made from one has.
    computed: Option<String>,
    /// The author's own, from 0 to 1 (`fixed 0.5`).
    fixed: Option<f32>,
}

const AUTO: Key = Key {
    name: None,
    element: true,
    property: true,
    index: true,
    computed: None,
    fixed: None,
};

/// What a `random()` is in: hashes of the property and the element, and how many came before it in the value.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Place {
    pub(crate) property: u64,
    pub(crate) element: u64,
    pub(crate) index: u32,
}

impl Key {
    /// Reads what's before a `random()`'s first comma, `toks`; `None` when that's no key.
    fn parse(toks: &[Token<'_>]) -> Option<Key> {
        let mut key = Key::default();
        let words = toks.iter().filter(|t| t.tok != Tok::Whitespace);
        let first = words.clone().next()?;
        if matches!(first.tok, Tok::Ident(w) if name_eq(w, "auto")) {
            return (words.count() == 1).then_some(AUTO);
        }
        if matches!(first.tok, Tok::Ident(w) if name_eq(w, "fixed")) {
            let at = toks.iter().position(|t| t.tok == first.tok)?;
            let mut input = Input::new(&toks[at + 1..]);
            let n = input.number()?;
            key.fixed = Some(n).filter(|n| input.at_end() && (0.0..=1.0).contains(n));
            return key.fixed.is_some().then_some(key);
        }
        for t in words {
            let Tok::Ident(w) = t.tok else { return None };
            let was = key.clone();
            if crate::style::function::dashed(w) {
                key.name = Some(name_value(w).into_owned());
                was.name.is_none().then_some(())?;
            } else if name_eq(w, "element-scoped") {
                key.element = true;
                (!was.element).then_some(())?;
            } else if name_eq(w, "property-scoped") || name_eq(w, "property-index-scoped") {
                key.property = true;
                key.index = name_eq(w, "property-index-scoped");
                (!was.property && was.computed.is_none()).then_some(())?;
            } else if w.get(..3).is_some_and(|start| start.eq_ignore_ascii_case("ua-")) {
                key.computed = Some(w.to_owned());
                (!was.property && was.computed.is_none()).then_some(())?;
            } else {
                return None;
            }
        }
        Some(key)
    }

    /// Its number, from 0 up to 1 but not 1.
    fn base(&self, at: Place) -> f64 {
        if let Some(n) = self.fixed {
            return f64::from(below_one(n));
        }
        let mut h = hash(self.name.as_deref().unwrap_or_default());
        for (on, part) in [
            (
                self.computed.is_some(),
                hash(self.computed.as_deref().unwrap_or_default()),
            ),
            (self.property, at.property),
            (self.index, u64::from(at.index) + 1),
            (self.element, at.element),
        ] {
            h = mix(h ^ if on { mix(part) } else { 0 });
        }
        (h >> 44) as f64 / f64::from(STEPS)
    }
}

/// How many numbers there are from 0 to 1: 20 bits, which `f32` holds with room to spare.
const STEPS: u32 = 1 << 20;

/// `n`, or the greatest below 1.
fn below_one(n: f32) -> f32 {
    n.min((STEPS - 1) as f32 / STEPS as f32)
}

/// Spreads `x`'s bits over all of them (SplitMix64's last step), so that elements one after another get numbers that
/// look nothing alike.
fn mix(x: u64) -> u64 {
    let x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

/// The same on every machine, as a page's look is.
pub(crate) fn hash(text: &str) -> u64 {
    mix(text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
    }))
}

/// Which of `count` items a `random-item()` with the key `key` is, and whether that's the element's own: `None` when
/// it's no key. `place` is moved on past it.
pub(crate) fn item(key: &str, count: usize, place: &mut Place) -> Option<(usize, bool)> {
    let key = Key::parse(&tokenize(key))?;
    let at = (key.base(*place) * count as f64) as usize;
    place.index += 1;
    Some((at.min(count - 1), key.element))
}

/// Whether `text` calls `random()`.
pub(crate) fn uses(text: &str) -> bool {
    let b = text.as_bytes();
    (text.contains('\\') || b.windows(7).any(|w| w.eq_ignore_ascii_case(b"random(")))
        && tokenize(text).iter().any(|t| is_random(t.tok))
}

fn is_random(tok: Tok<'_>) -> bool {
    matches!(tok, Tok::Function(f) if name_eq(f, "random"))
}

/// A `random()`'s arguments, between `toks[open]` and its `)`: its key, and where its least, most and maybe step are.
fn arguments(toks: &[Token<'_>], ends: &[usize], open: usize) -> Option<(Key, Vec<(usize, usize)>)> {
    let mut parts = crate::style::function::split(toks, ends, open + 1, ends[open], Tok::Comma);
    let (a, b) = parts[0];
    // What starts with a word that's no number's is a key.
    let key = match crate::style::function::trim(&toks[a..b]).first()?.tok {
        Tok::Ident(w)
            if !["e", "pi", "infinity", "-infinity", "nan"]
                .iter()
                .any(|n| name_eq(w, n)) =>
        {
            parts.remove(0);
            Key::parse(&toks[a..b])?
        }
        _ => AUTO,
    };
    let given = |&(a, b): &(usize, usize)| !crate::style::function::trim(&toks[a..b]).is_empty();
    ((2..=3).contains(&parts.len()) && parts.iter().all(given)).then_some((key, parts))
}

/// How deep `random()`s may be in each other: as deep as math that comes to one value may nest.
const NESTED: usize = super::NESTING as usize;

/// Whether the tokens of a declaration's value have a `random()`, checking its arguments: `None` if they aren't right,
/// or nest too deep. One with a `var()` or the like in it is checked once that's known.
pub(crate) fn in_value(toks: &[Token<'_>], ends: &[usize]) -> Option<bool> {
    let mut found = false;
    // Where those end that the token is in.
    let mut open: Vec<usize> = Vec::new();
    for (i, t) in toks.iter().enumerate() {
        if is_random(t.tok) {
            found = true;
            while open.last().is_some_and(|&end| end < i) {
                open.pop();
            }
            open.push(ends[i]);
            (open.len() <= NESTED).then_some(())?;
            let substituted = toks[i + 1..ends[i]]
                .iter()
                .any(|t| matches!(t.tok, Tok::Function(f) if !super::is_math(f)));
            if !substituted {
                arguments(toks, ends, i)?;
            }
        }
    }
    Some(found)
}

/// `text` with each `random()`'s key the number it comes to (`random(fixed 0.5, 1px, 9px)`), which math can work out
/// ([`Parser::random`]). `None` if it has none, or one with arguments that aren't right, which is then no value of any
/// property. `place` is where the first is, and is moved on past them; `element` says whether one is the element's own.
pub(crate) fn replace(text: &str, place: &mut Place, element: &mut bool) -> Option<String> {
    if !uses(text) {
        return None;
    }
    let toks = tokenize(text);
    let ends = components::ends(&toks)?;
    in_value(&toks, &ends)?;
    let mut out = String::with_capacity(text.len() * 2);
    let mut last = 0;
    // One in another's arguments comes after it, and is numbered after it.
    for (i, t) in toks.iter().enumerate() {
        // What a key has in it is worked out with the key.
        if !is_random(t.tok) || (t.span.start as usize) < last {
            continue;
        }
        let (key, parts) = arguments(&toks, &ends, i)?;
        *element |= key.element;
        let base = key.base(*place);
        place.index += 1;
        out.push_str(&text[last..t.span.end as usize]);
        out.push_str(&format!("fixed {base}, "));
        last = toks[parts[0].0].span.start as usize;
    }
    out.push_str(&text[last..]);
    Some(out)
}

/// The number that's `base` of the way from `min` to `max`, 0 for `min` and close to 1 for `max`: one of the steps that
/// fit when there's a `step`, each as likely. NaN when one of them is, or `max` is infinite.
pub(super) fn pick(min: f64, max: f64, step: Option<f64>, base: f64) -> f64 {
    if min.is_nan() || max.is_nan() || step.is_some_and(f64::is_nan) {
        return f64::NAN;
    }
    if min.is_infinite() {
        return min;
    }
    let range = max.max(min) - min;
    if range.is_infinite() {
        return f64::NAN;
    }
    match step {
        // One that isn't more than none is as if there were none.
        Some(f64::INFINITY) => min,
        Some(step) if step > 0.0 => {
            // One that nearly fits does.
            let fit = ((range + step / 1000.0) / step).floor();
            (min + (base * (fit + 1.0)).floor() * step).min(max.max(min))
        }
        _ => min + base * range,
    }
}

impl super::Parser {
    /// A `random()`'s arguments, its key a number ([`replace`]).
    pub(super) fn random(&mut self, args: &mut Input<'_, '_>) -> Option<Ty> {
        let mut key = args.until_comma();
        if !key.eat_ident("fixed") {
            return None;
        }
        let base = key.number().filter(|n| (0.0..=1.0).contains(n))?;
        key.at_end().then_some(())?;
        let (n, ty) = self.same(args)?;
        (2..=3).contains(&n).then_some(())?;
        // After the others, so that one in the first of another's arguments needs no deeper a stack.
        self.push(super::Op::Num(below_one(base)));
        self.push(super::Op::Random(n == 3));
        Some(ty)
    }
}

/// Whether `decl` is kept as written for a `random()` in it.
pub(crate) fn pending(decl: &crate::style::props::Decl) -> bool {
    matches!(decl, crate::style::props::Decl::Pending { value, .. } if uses(value))
}

/// The warning for a `random()` where there's no element for it to be of: in `place`.
pub(crate) fn unsupported_in(source: SourceId, span: Span, place: &str) -> Diagnostic {
    Diagnostic::warning(
        "unsupported-value",
        source,
        span,
        format!("`random()` isn't supported in {place}; the declaration is ignored"),
    )
    .with_help(
        "register a custom property with @property, set it to `random()` on the element, and read it here with var()",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn place(property: &str, element: u64) -> Place {
        Place {
            property: hash(property),
            element,
            index: 0,
        }
    }

    fn base(key: &str, property: &str, element: u64) -> f64 {
        Key::parse(&tokenize(key)).unwrap().base(place(property, element))
    }

    #[test]
    fn keys_say_what_shares_a_number() {
        assert_eq!(base("--a", "width", 1), base("--a", "height", 2));
        assert_ne!(base("--a", "width", 1), base("--b", "width", 1));
        assert_eq!(base("element-scoped", "width", 1), base("element-scoped", "height", 1));
        assert_ne!(base("element-scoped", "width", 1), base("element-scoped", "width", 2));
        assert_eq!(base("property-scoped", "width", 1), base("property-scoped", "width", 2));
        assert_ne!(
            base("property-scoped", "width", 1),
            base("property-scoped", "height", 1)
        );
        assert_ne!(base("auto", "width", 1), base("auto", "width", 2));
        assert_ne!(base("auto", "width", 1), base("auto", "height", 1));
        assert_eq!(base("ua-a", "width", 1), base("ua-a", "height", 2));
        assert_ne!(base("ua-a", "width", 1), base("ua-b", "width", 1));
        assert_eq!(base("fixed 0.25", "width", 1), 0.25);
        assert!(base("fixed 1", "width", 1) < 1.0);
        for wrong in [
            "fixed",
            "fixed 2",
            "fixed 0.5 --a",
            "auto --a",
            "--a --b",
            "ua-a ua-b",
            "ua-a property-scoped",
            "element-scoped 1",
        ] {
            assert_eq!(Key::parse(&tokenize(wrong)), None, "{wrong}");
        }
    }

    /// Elements one after another get numbers spread evenly, with no pattern from one to the next.
    #[test]
    fn numbers_are_spread_evenly() {
        let numbers: Vec<f64> = (0..10_000).map(|n| base("auto", "width", n)).collect();
        let mut tenths = [0; 10];
        for n in &numbers {
            tenths[(n * 10.0) as usize] += 1;
        }
        assert!(tenths.iter().all(|n| (900..1100).contains(n)), "{tenths:?}");
        let mean = 0.5;
        let together: f64 = numbers.windows(2).map(|p| (p[0] - mean) * (p[1] - mean)).sum::<f64>() / 10_000.0;
        assert!(together.abs() < 0.005, "{together}");
    }
}
