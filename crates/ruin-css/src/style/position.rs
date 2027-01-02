//! CSS physical positions, normalized once to offsets from the left/top. Backgrounds additionally allow
//! the three-component form. Lengths in the two-component form are positional, never reordered by keywords.
use crate::style::token::{Tok, lowercase};
use crate::style::values::{Input, Length};

#[derive(Clone, Copy)]
enum Part {
    Edge(usize, bool), // axis, far edge
    Center,
    Length(Length),
}
impl Part {
    fn read(input: &mut Input<'_, '_>) -> Option<Self> {
        if let Some(Tok::Ident(name)) = input.peek() {
            let part = match lowercase(name).as_str() {
                "left" => Self::Edge(0, false),
                "right" => Self::Edge(0, true),
                "top" => Self::Edge(1, false),
                "bottom" => Self::Edge(1, true),
                "center" => Self::Center,
                _ => return None,
            };
            input.next();
            return Some(part);
        }
        input.length().map(Self::Length)
    }
    fn value(self, axis: usize) -> Option<Length> {
        match self {
            Self::Length(l) => Some(l),
            Self::Center => Some(Length::Percent(50.0)),
            Self::Edge(a, end) if a == axis => Some(Length::Percent(if end { 100.0 } else { 0.0 })),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Form {
    Position,
    Background,
    Origin,
    SvgOrigin,
}

/// An origin has one or two components. Lengths keep their order, only keywords may swap axes.
pub(crate) fn origin(input: &mut Input<'_, '_>) -> Option<(Length, Length)> {
    parse(input, Form::Origin)
}

pub(crate) fn svg_origin(input: &mut Input<'_, '_>) -> Option<(Length, Length)> {
    parse(input, Form::SvgOrigin)
}

pub(crate) fn position(input: &mut Input<'_, '_>) -> Option<(Length, Length)> {
    parse(input, Form::Position)
}
pub(crate) fn background_position(input: &mut Input<'_, '_>) -> Option<(Length, Length)> {
    parse(input, Form::Background)
}

/// One axis of a background position (`background-position-x` on axis 0, `-y` on 1): `center`, or an edge of
/// that axis and an offset from it, or either alone.
pub(crate) fn background_position_axis(input: &mut Input<'_, '_>, axis: usize) -> Option<Length> {
    let mut scan = input.clone();
    let value = match Part::read(&mut scan)? {
        Part::Center => Length::Percent(50.0),
        Part::Length(l) => l,
        Part::Edge(a, end) if a == axis => {
            let mut next = scan.clone();
            let offset = match Part::read(&mut next) {
                Some(Part::Length(l)) => {
                    scan = next;
                    l
                }
                _ => Length::Percent(0.0),
            };
            if end {
                crate::style::calc::from_end(offset)?
            } else {
                offset
            }
        }
        Part::Edge(..) => return None,
    };
    *input = scan;
    Some(value)
}

fn parse(input: &mut Input<'_, '_>, form: Form) -> Option<(Length, Length)> {
    let mut scan = input.clone();
    let mut parts = [Part::Center; 4];
    let mut count = 0;
    loop {
        let mut next = scan.clone();
        let part = if form == Form::SvgOrigin
            && let Some(Tok::Number(n)) = next.peek()
        {
            next.next();
            Part::Length(Length::Px(n))
        } else if let Some(part) = Part::read(&mut next) {
            part
        } else {
            break;
        };
        if count == parts.len() {
            return None;
        }
        parts[count] = part;
        count += 1;
        scan = next;
    }
    let center = Length::Percent(50.0);
    let result = match &parts[..count] {
        [Part::Edge(1, end)] => (center, Length::Percent(if *end { 100.0 } else { 0.0 })),
        [one] => (one.value(0)?, center),
        [a, b] => {
            // Only keyword pairs may appear in either axis order.
            let normal = a.value(0).zip(b.value(1));
            if matches!(a, Part::Length(_)) || matches!(b, Part::Length(_)) {
                normal?
            } else {
                normal.or_else(|| b.value(0).zip(a.value(1)))?
            }
        }
        parts if matches!((form, count), (Form::Position, 4) | (Form::Background, 3 | 4)) => {
            let mut axes = [None, None];
            let mut centers = 0;
            let mut groups = 0;
            let mut i = 0;
            while i < parts.len() {
                groups += 1;
                match parts[i] {
                    Part::Edge(axis, end) => {
                        i += 1;
                        let offset = if let Some(Part::Length(l)) = parts.get(i) {
                            i += 1;
                            *l
                        } else {
                            Length::Percent(0.0)
                        };
                        let value = if end {
                            crate::style::calc::from_end(offset)?
                        } else {
                            offset
                        };
                        if axes[axis].replace(value).is_some() {
                            return None;
                        }
                    }
                    Part::Center => {
                        centers += 1;
                        i += 1;
                    }
                    Part::Length(_) => return None,
                }
            }
            if groups != 2 || centers > 1 {
                return None;
            }
            (axes[0].unwrap_or(center), axes[1].unwrap_or(center))
        }
        _ => return None,
    };
    *input = scan;
    Some(result)
}

#[cfg(test)]
mod tests;
