//! Parsers for the values properties share: times, easings, shapes, positions, alignment, lines.

use super::*;

/// A comma-separated list, none of it empty.
pub(crate) fn comma_list<T>(
    i: &mut Input<'_, '_>,
    item: impl Fn(&mut Input<'_, '_>) -> Option<T>,
) -> Result<Arc<[T]>, Option<DeclError>> {
    comma_list_err(i, |i| item(i).ok_or(None))
}

/// [`comma_list`] with an item that can say why it's wrong.
pub(crate) fn comma_list_err<T>(
    i: &mut Input<'_, '_>,
    item: impl Fn(&mut Input<'_, '_>) -> Result<T, Option<DeclError>>,
) -> Result<Arc<[T]>, Option<DeclError>> {
    if i.ends_in_comma() {
        return Err(None);
    }
    let mut out = Vec::new();
    while !i.at_end() {
        let mut part = i.until_comma();
        out.push(item(&mut part)?);
        if !part.at_end() {
            return Err(None);
        }
    }
    if out.is_empty() {
        return Err(None);
    }
    Ok(out.into())
}

/// A `<time>` in seconds: `s` or `ms` (a bare number isn't one, not even 0), or a math function of times.
pub(crate) fn time(i: &mut Input<'_, '_>) -> Option<f32> {
    i.time()
}

/// A `<time>` that can't be negative: a negative one doesn't parse, but a math function's is clamped to 0.
pub(crate) fn duration(i: &mut Input<'_, '_>) -> Option<f32> {
    let math = i.at_math();
    let t = i.time()?;
    match t >= 0.0 {
        true => Some(t),
        false => math.then_some(0.0),
    }
}

/// A `transition-property` name other than `none`: one Ruin animates, or one it doesn't (reported, see
/// [`crate::style::sheet`]). The CSS-wide keywords aren't names.
pub(crate) fn transition_property(name: &str) -> Option<TransitionProperty> {
    let decoded = crate::style::token::name_value(name);
    if decoded.starts_with("--") && decoded.len() > 2 {
        return Some(TransitionProperty::Custom(Arc::from(decoded)));
    }
    let name = lowercase(name);
    if matches!(
        name.as_ref(),
        "initial" | "inherit" | "unset" | "revert" | "revert-layer" | "revert-rule" | "default"
    ) {
        return None;
    }
    Some(match name.as_ref() {
        "all" => TransitionProperty::All,
        "font-size" => TransitionProperty::FontSize,
        "display" => TransitionProperty::Display,
        "visibility" => TransitionProperty::Visibility,
        n if !Animatable::shorthand(n).is_empty() => TransitionProperty::Many(Arc::from(Animatable::shorthand(n))),
        n => match Animatable::from_name(n) {
            Some(a) => TransitionProperty::One(a),
            None => TransitionProperty::Other(Arc::from(n)),
        },
    })
}

/// An easing function.
pub(crate) fn easing(i: &mut Input<'_, '_>) -> Result<Easing, Option<DeclError>> {
    match i.peek().ok_or(None)? {
        Tok::Ident(s) => {
            let e = Easing::named(&lowercase(s)).ok_or(None)?;
            i.next();
            Ok(e)
        }
        Tok::Function(f) => {
            let f = lowercase(f);
            i.next();
            let mut a = i.args().ok_or(None)?;
            let e = match f.as_ref() {
                "cubic-bezier" => {
                    let mut v = [0.0; 4];
                    for (k, slot) in v.iter_mut().enumerate() {
                        if k > 0 && !a.eat(Tok::Comma) {
                            return Err(None);
                        }
                        *slot = a.number().ok_or(None)?;
                    }
                    if !(0.0..=1.0).contains(&v[0]) || !(0.0..=1.0).contains(&v[2]) {
                        return Err(None);
                    }
                    Easing::CubicBezier(v)
                }
                "steps" => {
                    let n = a.integer().filter(|n| *n >= 1).ok_or(None)?;
                    let position = if a.eat(Tok::Comma) {
                        match a.ident().map(lowercase).as_deref() {
                            Some("jump-start" | "start") => StepPosition::Start,
                            Some("jump-end" | "end") => StepPosition::End,
                            Some("jump-none") => StepPosition::None,
                            Some("jump-both") => StepPosition::Both,
                            _ => return Err(None),
                        }
                    } else {
                        StepPosition::End
                    };
                    if position == StepPosition::None && n < 2 {
                        return Err(None);
                    }
                    Easing::Steps(n as u32, position)
                }
                "linear" => linear_easing(&mut a).ok_or(None)?,
                _ => return Err(None),
            };
            if !a.at_end() {
                return Err(None);
            }
            Ok(e)
        }
        _ => Err(None),
    }
}

/// Parse the unordered number/percentage groups before canonicalizing once at style construction.
fn linear_easing(input: &mut Input<'_, '_>) -> Option<Easing> {
    if input.ends_in_comma() {
        return None;
    }
    let mut stops = Vec::new();
    while !input.at_end() {
        let mut group = input.until_comma();
        let mut output = None;
        let mut positions = [None; 2];
        let mut count = 0;
        let mut percentages_ended = false;
        while !group.at_end() {
            let (percentage, value) = if group.at_math() {
                crate::style::calc::number_or_percentage(&mut group)?
            } else {
                match group.next()? {
                    Tok::Number(v) => (false, v),
                    Tok::Percentage(v) => (true, v),
                    _ => return None,
                }
            };
            if !percentage && output.is_none() {
                output = Some(value);
                percentages_ended = count > 0;
            } else if percentage && count < 2 && !percentages_ended {
                positions[count] = Some(value / 100.0);
                count += 1;
            } else {
                return None;
            }
        }
        let output = output?;
        if count == 0 {
            stops.push((output, None));
        } else {
            stops.extend(positions[..count].iter().map(|&x| (output, x)));
        }
    }
    crate::style::transition::LinearEasing::new(&stops).map(Easing::Linear)
}

/// Whether `s` is a CSS-wide keyword, which isn't a name.
pub(crate) fn is_wide_keyword(s: &str) -> bool {
    matches!(
        lowercase(s).as_ref(),
        "initial" | "inherit" | "unset" | "revert" | "revert-layer" | "revert-rule" | "default"
    )
}

/// An `animation-name` entry: `None` for `none`. The CSS-wide keywords aren't names.
pub(crate) fn animation_name(i: &mut Input<'_, '_>) -> Option<Option<Arc<str>>> {
    match i.next()? {
        Tok::Str(s) => Some(Some(Arc::from(unescape(s)))),
        Tok::Ident(s) => match lowercase(s).as_ref() {
            "none" => Some(None),
            "initial" | "inherit" | "unset" | "revert" | "revert-layer" | "revert-rule" | "default" => None,
            _ => Some(Some(Arc::from(crate::style::token::name_value(s)))),
        },
        _ => None,
    }
}

/// An `animation-iteration-count` entry: `infinite` or a number, not negative.
pub(crate) fn iteration_count(i: &mut Input<'_, '_>) -> Option<f32> {
    if i.eat_ident("infinite") {
        return Some(f32::INFINITY);
    }
    i.number().filter(|n| *n >= 0.0)
}

/// An `animation-play-state` entry: whether it's `paused`.
pub(crate) fn play_state(i: &mut Input<'_, '_>) -> Option<bool> {
    match lowercase(i.ident()?).as_ref() {
        "running" => Some(false),
        "paused" => Some(true),
        _ => None,
    }
}

/// The `animation` shorthand: per entry, a name, a duration, an easing, a delay, a count, a direction, a fill and
/// a play state, in any order, the first time the duration. A keyword is taken as a direction, fill or state
/// before it's taken as the name, as CSS has it.
pub(crate) fn animation_shorthand(i: &mut Input<'_, '_>) -> Result<Animations, Option<DeclError>> {
    type Entry = (Option<Arc<str>>, f32, Easing, f32, f32, Direction, Fill, bool);
    let entries: Arc<[Entry]> = comma_list_err(i, |i| {
        let (mut name, mut times, mut ease) = (None, Vec::new(), None);
        let (mut count, mut direction, mut fill, mut paused) = (None, None, None, None);
        while !i.at_end() {
            let math = i.at_math();
            if let Some(t) = time(i) {
                if times.len() == 2 {
                    return Err(None);
                }
                // The first is the duration: a math function's below 0 is 0.
                times.push(if math && times.is_empty() { t.max(0.0) } else { t });
                continue;
            }
            if count.is_none()
                && let Some(n) = match i.peek() {
                    Some(Tok::Number(_)) => i.number(),
                    Some(Tok::Ident(s)) if crate::style::token::name_eq(s, "infinite") => iteration_count(i),
                    _ => None,
                }
            {
                if n < 0.0 {
                    return Err(None);
                }
                count = Some(n);
                continue;
            }
            let is_easing = match i.peek() {
                Some(Tok::Function(_)) => true,
                Some(Tok::Ident(s)) => Easing::named(&lowercase(s)).is_some(),
                _ => false,
            };
            if is_easing && ease.is_none() {
                ease = Some(easing(i)?);
                continue;
            }
            if let Some(Tok::Ident(s)) = i.peek() {
                let s = lowercase(s);
                if direction.is_none()
                    && let Some(d) = Direction::named(&s)
                {
                    i.next();
                    direction = Some(d);
                    continue;
                }
                if fill.is_none()
                    && s != "none"
                    && let Some(f) = Fill::named(&s)
                {
                    i.next();
                    fill = Some(f);
                    continue;
                }
                if paused.is_none() && matches!(s.as_ref(), "running" | "paused") {
                    paused = play_state(i);
                    continue;
                }
            }
            if name.is_some() {
                return Err(None);
            }
            name = Some(animation_name(i).ok_or(None)?);
        }
        let duration = times.first().copied().unwrap_or(0.0);
        if duration < 0.0 {
            return Err(None);
        }
        Ok((
            name.flatten(),
            duration,
            ease.unwrap_or(Easing::EASE),
            times.get(1).copied().unwrap_or(0.0),
            count.unwrap_or(1.0),
            direction.unwrap_or_default(),
            fill.unwrap_or_default(),
            paused.unwrap_or(false),
        ))
    })?;
    Ok(Animations {
        name: entries.iter().map(|e| e.0.clone()).collect(),
        duration: entries.iter().map(|e| e.1).collect(),
        easing: entries.iter().map(|e| e.2.clone()).collect(),
        delay: entries.iter().map(|e| e.3).collect(),
        iterations: entries.iter().map(|e| e.4).collect(),
        direction: entries.iter().map(|e| e.5).collect(),
        fill: entries.iter().map(|e| e.6).collect(),
        paused: entries.iter().map(|e| e.7).collect(),
        ..Animations::initial()
    })
}

/// The `transition` shorthand: per entry, a property (or `none`, alone), a duration, an easing and a delay, in
/// any order, the first time the duration.
pub(crate) fn transition_shorthand(i: &mut Input<'_, '_>) -> Result<Transitions, Option<DeclError>> {
    let entries = comma_list_err(i, |i| {
        let (mut property, mut times, mut ease, mut behavior) = (None, Vec::new(), None, None);
        while !i.at_end() {
            let math = i.at_math();
            if let Some(t) = time(i) {
                if times.len() == 2 {
                    return Err(None);
                }
                // The first is the duration: a math function's below 0 is 0.
                times.push(if math && times.is_empty() { t.max(0.0) } else { t });
                continue;
            }
            let is_easing = match i.peek() {
                Some(Tok::Function(_)) => true,
                Some(Tok::Ident(s)) => Easing::named(&lowercase(s)).is_some(),
                _ => false,
            };
            if is_easing && ease.is_none() {
                ease = Some(easing(i)?);
                continue;
            }
            let name = i.ident().ok_or(None)?;
            if behavior.is_none()
                && let Some(value) = TransitionBehavior::named(&lowercase(name))
            {
                behavior = Some(value);
                continue;
            }
            if property.is_some() {
                return Err(None);
            }
            property = Some(if crate::style::token::name_eq(name, "none") {
                None
            } else {
                Some(transition_property(name).ok_or(None)?)
            });
        }
        let duration = times.first().copied().unwrap_or(0.0);
        if duration < 0.0 {
            return Err(None);
        }
        Ok((
            property.unwrap_or(Some(TransitionProperty::All)),
            duration,
            times.get(1).copied().unwrap_or(0.0),
            ease.unwrap_or(Easing::EASE),
            behavior.unwrap_or_default(),
        ))
    })?;
    // `none` only on its own.
    if entries.len() > 1 && entries.iter().any(|e| e.0.is_none()) {
        return Err(None);
    }
    Ok(Transitions {
        property: entries.iter().filter_map(|e| e.0.clone()).collect(),
        duration: entries.iter().map(|e| e.1).collect(),
        delay: entries.iter().map(|e| e.2).collect(),
        easing: entries.iter().map(|e| e.3.clone()).collect(),
        behavior: entries.iter().map(|e| e.4).collect(),
    })
}

pub(crate) fn side(name: &str) -> usize {
    match name {
        "top" => 0,
        "right" => 1,
        "bottom" => 2,
        _ => 3,
    }
}

/// The longhands of `marker`, in the order [`crate::style::computed::SvgPaint::markers`] keeps them.
pub(crate) const MARKERS: [&str; 3] = ["marker-start", "marker-mid", "marker-end"];

/// A `marker-*` value: `none`, or the id of the svg `marker` its `url(#id)` names.
pub(crate) fn marker_ref(i: &mut Input<'_, '_>) -> Result<Option<Arc<str>>, Option<DeclError>> {
    if i.eat_ident("none") {
        return Ok(None);
    }
    let url = take_url(i).ok_or(None)??;
    let id = url.strip_prefix('#').ok_or(Some(DeclError::UnsupportedValue {
        reason: "a marker's url() names an svg marker element by #id",
    }))?;
    Ok(Some(id.into()))
}

/// A `url()`, unquoted or quoted, if one is next: the address it names, or `Err` when it's malformed.
pub(crate) fn take_url<'a>(i: &mut Input<'_, 'a>) -> Option<Result<std::borrow::Cow<'a, str>, Option<DeclError>>> {
    match i.peek()? {
        Tok::Url(s) => {
            i.next();
            Some(Ok(crate::style::address::here(crate::style::token::name_value(s))))
        }
        Tok::Function(f) if crate::style::token::name_eq(f, "url") => {
            i.next();
            let Some(mut a) = i.args() else {
                return Some(Err(None));
            };
            Some(match a.next() {
                Some(Tok::Str(s)) if a.at_end() => Ok(crate::style::address::here(unescape(s).into())),
                _ => Err(None),
            })
        }
        _ => None,
    }
}

/// An `<opacity-value>`: a number or a percentage, from 0 to 1.
pub(crate) fn opacity_value(i: &mut Input<'_, '_>) -> Option<f32> {
    let v = match i.peek()? {
        _ if i.at_math() => match crate::style::calc::number_or_percentage(i)? {
            (true, p) => p / 100.0,
            (false, v) => v,
        },
        Tok::Number(v) => {
            i.next();
            v
        }
        Tok::Percentage(p) => {
            i.next();
            p / 100.0
        }
        _ => return None,
    };
    Some(v.clamp(0.0, 1.0))
}

/// A `clip-path` value.
pub(crate) fn clip_path(i: &mut Input<'_, '_>) -> Option<ClipPathValue> {
    if i.eat_ident("none") {
        return Some(ClipPathValue::None);
    }
    if let Some(url) = take_url(i) {
        return Some(ClipPathValue::Url(url.ok()?.strip_prefix('#')?.into()));
    }
    let (mut shape, mut place) = (None, None);
    while !i.at_end() {
        if place.is_none()
            && let Some(b) = shapes::geometry_box(i)
        {
            place = Some(b);
        } else if shape.is_none() {
            shape = Some(basic_shape(i)?);
        } else {
            return None;
        }
    }
    match (shape, place) {
        (Some(shape), _) => Some(ClipPathValue::Shape(Arc::new(shape), place.unwrap_or_default())),
        (None, Some(place)) => Some(ClipPathValue::Box(place)),
        (None, None) => None,
    }
}

/// A basic shape's radius, if one is next.
pub(crate) fn shape_radius(i: &mut Input<'_, '_>) -> Option<ShapeRadius> {
    if i.eat_ident("closest-side") {
        return Some(ShapeRadius::ClosestSide);
    }
    if i.eat_ident("farthest-side") {
        return Some(ShapeRadius::FarthestSide);
    }
    if i.eat_ident("closest-corner") {
        return Some(ShapeRadius::ClosestCorner);
    }
    if i.eat_ident("farthest-corner") {
        return Some(ShapeRadius::FarthestCorner);
    }
    if matches!(i.peek(), Some(Tok::Dimension(v, _) | Tok::Percentage(v) | Tok::Number(v)) if v < 0.0) {
        return None;
    }
    i.length().map(ShapeRadius::Length)
}

/// A basic shape's `at <position>`, centered without one; `None` when what follows `at` isn't a position.
pub(crate) fn at_position(i: &mut Input<'_, '_>) -> Option<(Length, Length)> {
    if !i.eat_ident("at") {
        return Some((Length::Percent(50.0), Length::Percent(50.0)));
    }
    position(i)
}

pub(crate) use crate::style::position::{background_position, position};

/// One background layer's `background-size`, if one is next.
pub(crate) fn bg_size(i: &mut Input<'_, '_>) -> Option<BgSize> {
    if i.eat_ident("cover") {
        return Some(BgSize::Cover);
    }
    if i.eat_ident("contain") {
        return Some(BgSize::Contain);
    }
    // A side: `Some(None)` for auto, `None` when neither is next.
    fn side(i: &mut Input<'_, '_>) -> Option<Option<Length>> {
        if i.eat_ident("auto") {
            return Some(None);
        }
        if matches!(i.peek(), Some(Tok::Dimension(v, _) | Tok::Percentage(v) | Tok::Number(v)) if v < 0.0) {
            return None;
        }
        i.length().map(Some)
    }
    let w = side(i)?;
    Some(BgSize::Size(w, side(i).flatten()))
}

/// One background layer's `background-repeat`, x then y, if one is next.
pub(crate) fn bg_repeat(i: &mut Input<'_, '_>) -> Option<[BgRepeat; 2]> {
    if i.eat_ident("repeat-x") {
        return Some([BgRepeat::Repeat, BgRepeat::NoRepeat]);
    }
    if i.eat_ident("repeat-y") {
        return Some([BgRepeat::NoRepeat, BgRepeat::Repeat]);
    }
    fn one(i: &mut Input<'_, '_>) -> Option<BgRepeat> {
        let Some(Tok::Ident(s)) = i.peek() else {
            return None;
        };
        let r = match lowercase(s).as_str() {
            "repeat" => BgRepeat::Repeat,
            "no-repeat" => BgRepeat::NoRepeat,
            "round" => BgRepeat::Round,
            "space" => BgRepeat::Space,
            _ => return None,
        };
        i.next();
        Some(r)
    }
    let x = one(i)?;
    Some([x, one(i).unwrap_or(x)])
}

/// A list of background layers' values, `None` when every one is the initial value.
pub(crate) fn layer_list<T: PartialEq>(list: Vec<T>, initial: T) -> Option<Arc<[T]>> {
    list.iter().any(|v| *v != initial).then(|| list.into())
}

/// A path's leading `nonzero,` or `evenodd,`.
pub(crate) fn shape_rule(i: &mut Input<'_, '_>) -> Option<FillRule> {
    let rule = if i.eat_ident("evenodd") {
        FillRule::EvenOdd
    } else if i.eat_ident("nonzero") {
        FillRule::NonZero
    } else {
        return Some(FillRule::NonZero);
    };
    i.eat(Tok::Comma).then_some(rule)
}

/// One to four values expanded to top, right, bottom, left.
pub(crate) fn four<'t, 'a, T: Copy>(
    i: &mut Input<'t, 'a>,
    mut one: impl FnMut(&mut Input<'t, 'a>) -> Option<T>,
) -> Result<[T; 4], Option<DeclError>> {
    let mut v = Vec::with_capacity(4);
    while v.len() < 4 && !i.at_end() {
        v.push(one(i).ok_or(None)?);
    }
    Ok(match v[..] {
        [a] => [a, a, a, a],
        [a, b] => [a, b, a, b],
        [a, b, c] => [a, b, c, b],
        [a, b, c, d] => [a, b, c, d],
        _ => return Err(None),
    })
}

/// One to four lengths, as many as there are before something else, for the sides or corners as CSS spreads them;
/// `negative` says whether they may be below 0.
pub(crate) fn up_to_four(i: &mut Input<'_, '_>, negative: bool) -> Option<[Length; 4]> {
    let mut v = Vec::with_capacity(4);
    while v.len() < 4 {
        let math = i.at_math();
        let Some(l) = i.length() else { break };
        v.push(if negative { l } else { l.at_least_zero(math)? });
    }
    Some(match v[..] {
        [a] => [a, a, a, a],
        [a, b] => [a, b, a, b],
        [a, b, c] => [a, b, c, b],
        [a, b, c, d] => [a, b, c, d],
        _ => return None,
    })
}

/// `border-radius`'s value, and `inset()`'s after `round`: each corner's radii, across and down. Those down come after
/// a `/`, and are as those across without one.
pub(crate) fn corner_pairs(i: &mut Input<'_, '_>) -> Option<[[Length; 2]; 4]> {
    let across = up_to_four(i, false)?;
    let down = if i.eat(Tok::Delim('/')) {
        up_to_four(i, false)?
    } else {
        across
    };
    Some(std::array::from_fn(|k| [across[k], down[k]]))
}

/// A length in SVG's user units: a CSS length, or a bare number of pixels.
pub(crate) fn user_length(i: &mut Input<'_, '_>) -> Option<Length> {
    match i.peek()? {
        Tok::Number(v) => {
            i.next();
            Some(Length::Px(v))
        }
        _ => i.length(),
    }
}

/// A side of `scroll-padding`: `auto` (`None`), or a length or percentage that isn't negative.
pub(crate) fn scroll_padding(i: &mut Input<'_, '_>) -> Option<Option<Length>> {
    if i.eat_ident("auto") {
        Some(None)
    } else {
        non_negative(i).map(Some)
    }
}

/// A side of `scroll-margin`: a length, with no percentages.
pub(crate) fn scroll_margin(i: &mut Input<'_, '_>) -> Option<Length> {
    i.length().filter(|l| !matches!(l, Length::Percent(_)))
}

/// A length that can't be negative. A negative one doesn't parse, but a math function's is clamped to 0, as CSS
/// has it (when it's known only at layout, by `max(0, ...)`).
pub(crate) fn non_negative(i: &mut Input<'_, '_>) -> Option<Length> {
    i.length_at_least_zero()
}

pub(crate) fn overflow(i: &mut Input<'_, '_>) -> Result<Overflow, Option<DeclError>> {
    match i.ident().map(lowercase).as_deref() {
        Some("visible") => Ok(Overflow::Visible),
        Some("hidden") => Ok(Overflow::Hidden),
        Some("clip") => Ok(Overflow::Clip),
        Some("scroll") => Ok(Overflow::Scroll),
        Some("auto") => Ok(Overflow::Auto),
        _ => Err(None),
    }
}

pub(crate) fn overscroll(i: &mut Input<'_, '_>) -> Result<OverscrollBehavior, Option<DeclError>> {
    match i.ident().map(lowercase).as_deref() {
        Some("auto") => Ok(OverscrollBehavior::Auto),
        Some("contain") => Ok(OverscrollBehavior::Contain),
        Some("none") => Ok(OverscrollBehavior::None),
        _ => Err(None),
    }
}

pub(crate) fn flex_direction(i: &mut Input<'_, '_>) -> Result<FlexDirection, Option<DeclError>> {
    match i.ident().map(lowercase).as_deref() {
        Some("row") => Ok(FlexDirection::Row),
        Some("row-reverse") => Ok(FlexDirection::RowReverse),
        Some("column") => Ok(FlexDirection::Column),
        Some("column-reverse") => Ok(FlexDirection::ColumnReverse),
        _ => Err(None),
    }
}

/// `nowrap`, or `wrap` or `wrap-reverse` and `balance` in either order (each at most once, at least one of them).
pub(crate) fn flex_wrap(i: &mut Input<'_, '_>) -> Result<FlexWrap, Option<DeclError>> {
    let (mut wrap, mut balance) = (None, false);
    while let Some(Tok::Ident(s)) = i.peek() {
        match lowercase(s).as_ref() {
            "nowrap" if wrap.is_none() && !balance => {
                i.next();
                return Ok(FlexWrap::NoWrap);
            }
            "wrap" if wrap.is_none() => wrap = Some(FlexWrap::Wrap),
            "wrap-reverse" if wrap.is_none() => wrap = Some(FlexWrap::WrapReverse),
            "balance" if !balance => balance = true,
            _ => break,
        }
        i.next();
    }
    match (wrap, balance) {
        (Some(FlexWrap::WrapReverse), true) => Ok(FlexWrap::BalanceReverse),
        (_, true) => Ok(FlexWrap::Balance),
        (Some(w), false) => Ok(w),
        (None, false) => Err(None),
    }
}

/// A `safe` or `unsafe` before a positional alignment, consumed, if one is next.
pub(crate) fn align_safety(i: &mut Input<'_, '_>) -> AlignSafety {
    if i.eat_ident("safe") {
        AlignSafety::Safe
    } else if i.eat_ident("unsafe") {
        AlignSafety::Unsafe
    } else {
        AlignSafety::Default
    }
}

/// The `first` or `last` of a baseline, consumed, if one is next: whether it's the last.
pub(crate) fn baseline_end(i: &mut Input<'_, '_>) -> Option<bool> {
    if i.eat_ident("first") {
        Some(false)
    } else {
        i.eat_ident("last").then_some(true)
    }
}

/// [`baseline_end`], as `vertical-align` has it for `baseline-source`.
pub(crate) fn baseline_source(i: &mut Input<'_, '_>) -> Option<BaselineSource> {
    baseline_end(i).map(|last| {
        if last {
            BaselineSource::Last
        } else {
            BaselineSource::First
        }
    })
}

/// `[first | last]? && baseline`, consumed, if that's next: whether it's the last.
fn baseline_position(i: &mut Input<'_, '_>) -> Result<Option<bool>, Option<DeclError>> {
    match baseline_end(i) {
        Some(last) if i.eat_ident("baseline") => Ok(Some(last)),
        Some(_) => Err(None),
        None if i.eat_ident("baseline") => Ok(Some(baseline_end(i).unwrap_or(false))),
        None => Ok(None),
    }
}

/// The two properties in a `place-*` shorthand. Only `justify-*` accepts physical left and right.
#[derive(Clone, Copy)]
pub(crate) enum Alignment {
    Align,
    Justify,
}

/// `justify-content`, or `align-content`, which takes `baselines` too. What's in a box shares no baseline with what's in the
/// others of its row, so those are what the standard has of a box with none to share it with: `start`, and `safe end`.
pub(crate) fn content_align(
    i: &mut Input<'_, '_>,
    property: Alignment,
) -> Result<Option<Aligned<ContentAlign>>, Option<DeclError>> {
    if matches!(property, Alignment::Align)
        && let Some(last) = baseline_position(i)?
    {
        return Ok(Some(match last {
            false => Aligned {
                keyword: ContentAlign::Start,
                safety: AlignSafety::Default,
            },
            true => Aligned {
                keyword: ContentAlign::End,
                safety: AlignSafety::Safe,
            },
        }));
    }
    let safety = align_safety(i);
    let positional = |keyword| Ok(Some(Aligned { keyword, safety }));
    let distributed = |keyword| match safety {
        AlignSafety::Default => Ok(Some(Aligned { keyword, safety })),
        _ => Err(None),
    };
    match i.ident().map(lowercase).as_deref() {
        Some("normal") if safety == AlignSafety::Default => Ok(None),
        Some("left" | "right") if matches!(property, Alignment::Align) => Err(None),
        Some("start" | "left") => positional(ContentAlign::Start),
        Some("end" | "right") => positional(ContentAlign::End),
        Some("flex-start" | "flow-start") => positional(ContentAlign::FlexStart),
        Some("flex-end" | "flow-end") => positional(ContentAlign::FlexEnd),
        Some("center") => positional(ContentAlign::Center),
        Some("stretch") => distributed(ContentAlign::Stretch),
        Some("space-between") => distributed(ContentAlign::SpaceBetween),
        Some("space-around") => distributed(ContentAlign::SpaceAround),
        Some("space-evenly") => distributed(ContentAlign::SpaceEvenly),
        _ => Err(None),
    }
}

/// A flex basis: a size, or `content`.
pub(crate) fn flex_basis(i: &mut Input<'_, '_>) -> Option<Size> {
    if i.eat_ident("content") {
        return Some(Size::Content);
    }
    i.preferred_size()
}

pub(crate) fn item_align(
    i: &mut Input<'_, '_>,
    property: Alignment,
) -> Result<Option<Aligned<ItemAlign>>, Option<DeclError>> {
    if let Some(last) = baseline_position(i)? {
        return Ok(Some(Aligned {
            keyword: if last {
                ItemAlign::LastBaseline
            } else {
                ItemAlign::Baseline
            },
            safety: AlignSafety::Default,
        }));
    }
    let safety = align_safety(i);
    let positional = |keyword| Ok(Some(Aligned { keyword, safety }));
    let plain = |keyword| match safety {
        AlignSafety::Default => Ok(Some(Aligned { keyword, safety })),
        _ => Err(None),
    };
    match i.ident().map(lowercase).as_deref() {
        Some("normal") if safety == AlignSafety::Default => Ok(None),
        Some("left" | "right") if matches!(property, Alignment::Align) => Err(None),
        Some("start" | "left") => positional(ItemAlign::Start),
        Some("end" | "right") => positional(ItemAlign::End),
        Some("self-start") => positional(ItemAlign::SelfStart),
        Some("self-end") => positional(ItemAlign::SelfEnd),
        Some("flex-start" | "flow-start") => positional(ItemAlign::FlexStart),
        Some("flex-end" | "flow-end") => positional(ItemAlign::FlexEnd),
        Some("center") => positional(ItemAlign::Center),
        Some("stretch") => plain(ItemAlign::Stretch),
        _ => Err(None),
    }
}

/// `justify-self` or `align-self`: `auto`, an item alignment, or `anchor-center`.
pub(crate) fn self_align(
    i: &mut Input<'_, '_>,
    property: Alignment,
) -> Result<Option<Aligned<ItemAlign>>, Option<DeclError>> {
    if i.eat_ident("auto") {
        return Ok(None);
    }
    if i.eat_ident("anchor-center") {
        return Ok(Some(Aligned {
            keyword: ItemAlign::AnchorCenter,
            safety: AlignSafety::Default,
        }));
    }
    // For the container's item alignment None means normal. On the child it means auto,
    // which takes the container's value even when that value isn't normal.
    Ok(item_align(i, property)?.or(Some(Aligned {
        keyword: ItemAlign::Normal,
        safety: AlignSafety::Default,
    })))
}

/// A border style keyword, consumed, if one is next.
pub(crate) fn border_style_opt(i: &mut Input<'_, '_>) -> Result<Option<BorderStyle>, Option<DeclError>> {
    let Some(Tok::Ident(s)) = i.peek() else { return Ok(None) };
    let v = match lowercase(s).as_str() {
        "none" => BorderStyle::None,
        "hidden" => BorderStyle::Hidden,
        "solid" => BorderStyle::Solid,
        "dashed" => BorderStyle::Dashed,
        "double" => BorderStyle::Double,
        "groove" => BorderStyle::Groove,
        "ridge" => BorderStyle::Ridge,
        "inset" => BorderStyle::Inset,
        "outset" => BorderStyle::Outset,
        "dotted" => BorderStyle::Dotted,
        _ => return Ok(None),
    };
    i.next();
    Ok(Some(v))
}

/// An outline's style, if next: a border style, or `auto`, which Ruin draws solid.
pub(crate) fn outline_style_opt(i: &mut Input<'_, '_>) -> Result<Option<BorderStyle>, Option<DeclError>> {
    if i.eat_ident("auto") {
        return Ok(Some(BorderStyle::Solid));
    }
    if i.eat_ident("hidden") {
        return Err(None);
    }
    border_style_opt(i)
}

/// An outline's color, if next: a color, or `auto`, the current color.
pub(crate) fn outline_color_opt(i: &mut Input<'_, '_>) -> Result<Option<ColorValue>, Option<DeclError>> {
    if i.eat_ident("auto") {
        return Ok(Some(ColorValue::CurrentColor));
    }
    if let Some(Tok::Ident(v)) = i.peek()
        && lowercase(v) == "invert"
    {
        return Err(Some(DeclError::UnsupportedValue {
            reason: "Ruin doesn't invert what's behind an outline; name a color",
        }));
    }
    Ok(i.color())
}

/// `none`, or any of `underline`, `overline` and `line-through` once each, if next.
pub(crate) fn decoration_lines_opt(i: &mut Input<'_, '_>) -> Result<Option<DecorationLines>, Option<DeclError>> {
    if i.eat_ident("none") {
        return Ok(Some(DecorationLines::default()));
    }
    let mut lines = DecorationLines::default();
    let mut any = false;
    while let Some(Tok::Ident(s)) = i.peek() {
        let slot = match lowercase(s).as_str() {
            "underline" => &mut lines.underline,
            "overline" => &mut lines.overline,
            "line-through" => &mut lines.line_through,
            "blink" => {
                return Err(Some(DeclError::UnsupportedValue {
                    reason: "Ruin doesn't blink text",
                }));
            }
            _ => break,
        };
        if std::mem::replace(slot, true) {
            return Err(None);
        }
        any = true;
        i.next();
    }
    Ok(any.then_some(lines))
}

/// A `touch-action` value.
pub(crate) fn touch_action(i: &mut Input<'_, '_>) -> Result<TouchAction, Option<DeclError>> {
    if i.eat_ident("auto") {
        return Ok(TouchAction::AUTO);
    }
    if i.eat_ident("manipulation") {
        return Ok(TouchAction::AUTO);
    }
    if i.eat_ident("none") {
        return Ok(TouchAction::NONE);
    }
    let mut t = TouchAction::NONE;
    let mut any = false;
    while let Some(Tok::Ident(s)) = i.peek() {
        let slot = match lowercase(s).as_str() {
            "pan-x" => &mut t.pan_x,
            "pan-y" => &mut t.pan_y,
            "pinch-zoom" => &mut t.pinch_zoom,
            "pan-left" | "pan-right" | "pan-up" | "pan-down" => {
                return Err(Some(DeclError::UnsupportedValue {
                    reason: "Ruin lets a touch pan both ways along an axis or neither; use `pan-x` or `pan-y`",
                }));
            }
            _ => break,
        };
        if std::mem::replace(slot, true) {
            return Err(None);
        }
        any = true;
        i.next();
    }
    if any { Ok(t) } else { Err(None) }
}

/// A decoration style, consumed, if one is next.
pub(crate) fn decoration_style_opt(i: &mut Input<'_, '_>) -> Option<DecorationStyle> {
    let Some(Tok::Ident(s)) = i.peek() else {
        return None;
    };
    let style = match lowercase(s).as_str() {
        "solid" => DecorationStyle::Solid,
        "double" => DecorationStyle::Double,
        "dotted" => DecorationStyle::Dotted,
        "dashed" => DecorationStyle::Dashed,
        "wavy" => DecorationStyle::Wavy,
        _ => return None,
    };
    i.next();
    Some(style)
}

pub(crate) fn decoration_thickness_opt(i: &mut Input<'_, '_>) -> Option<DecorationThickness> {
    if i.eat_ident("auto") {
        Some(DecorationThickness::Auto)
    } else if i.eat_ident("from-font") {
        Some(DecorationThickness::FromFont)
    } else if i.eat_ident("thin") {
        Some(DecorationThickness::Length(Length::Px(1.0)))
    } else if i.eat_ident("medium") {
        Some(DecorationThickness::Length(Length::Px(3.0)))
    } else if i.eat_ident("thick") {
        Some(DecorationThickness::Length(Length::Px(5.0)))
    } else {
        i.length().map(DecorationThickness::Length)
    }
}

/// A border's or an outline's width: a keyword, or a length that isn't negative, never a percentage.
pub(crate) fn line_width(i: &mut Input<'_, '_>) -> Option<Length> {
    for (name, px) in [("thin", 1.0), ("medium", 3.0), ("thick", 5.0)] {
        if i.eat_ident(name) {
            return Some(Length::Px(px));
        }
    }
    let save = i.pos;
    let l = non_negative(i).filter(|l| !l.has_percent());
    if l.is_none() {
        i.pos = save;
    }
    l
}

/// Text stroke keywords use 1, 3 and 5 forty-eighths of the element's em (as browsers do).
/// Relative widths compute before inheritance; percentages are not allowed, including in math.
pub(crate) fn text_stroke_width(i: &mut Input<'_, '_>) -> Option<Length> {
    for (name, width) in [("thin", 1.0), ("medium", 3.0), ("thick", 5.0)] {
        if i.eat_ident(name) {
            return Some(Length::Em(width / 48.0));
        }
    }
    let save = i.pos;
    let value = non_negative(i).filter(|l| !l.has_percent());
    // Even percentages that cancel still have a forbidden dimension in this grammar.
    let value = value.filter(|_| !i.toks[save..i.pos].iter().any(|t| matches!(t.tok, Tok::Percentage(_))));
    if value.is_none() {
        i.pos = save;
    }
    value
}

/// What a `grid` shorthand sets: all of a grid's tracks and how it's filled, with what it doesn't say initial.
pub(super) fn grid_parts(i: &mut Input<'_, '_>) -> Option<[Decl; 6]> {
    let g = grid(i)?;
    Some([
        Decl::GridTemplateRows(g.template.rows.into()),
        Decl::GridTemplateColumns(g.template.columns.into()),
        Decl::GridTemplateAreas(g.template.areas),
        Decl::GridAutoRows(g.auto_rows.into()),
        Decl::GridAutoColumns(g.auto_columns.into()),
        Decl::GridAutoFlow(auto_flow(g.by_column, g.dense)),
    ])
}

/// A `grid-auto-flow`: by column or by row, dense or not.
pub(super) fn auto_flow(by_column: bool, dense: bool) -> GridAutoFlow {
    match (by_column, dense) {
        (false, false) => GridAutoFlow::Row,
        (true, false) => GridAutoFlow::Column,
        (false, true) => GridAutoFlow::RowDense,
        (true, true) => GridAutoFlow::ColumnDense,
    }
}

/// A `will-change` value: `auto`, or a list of names, of which those that make the box a stacking context or a
/// containing block count.
pub(super) fn will_change(i: &mut Input<'_, '_>) -> Result<WillChange, Option<DeclError>> {
    let mut all = WillChange::default();
    if i.eat_ident("auto") {
        return Ok(all);
    }
    loop {
        let name = lowercase(i.ident().ok_or(None)?);
        let reserved = matches!(
            &*name,
            "auto"
                | "none"
                | "all"
                | "will-change"
                | "default"
                | "initial"
                | "inherit"
                | "unset"
                | "revert"
                | "revert-layer"
                | "revert-rule"
        );
        if reserved {
            return Err(None);
        }
        all.add(&name);
        if !i.eat(Tok::Comma) {
            return Ok(all);
        }
    }
}
