//! CSS Shapes' `shape()`: a path of commands whose lengths and percentages are of a reference box, which SVG's path
//! data can't have. In a box of a known size it's path data like any other ([`ShapePath::resolve`]).

use crate::style::path::PathNumbers;
use crate::style::values::{Length, LengthCtx};

/// A point or an offset, across and down: percentages are of the reference box's width and height.
pub type Pair = (Length, Length);

/// `shape()`: where it starts, then its commands.
#[derive(Clone, Debug, PartialEq)]
pub struct ShapePath {
    pub from: Pair,
    pub commands: Vec<ShapeCommand>,
}

/// Where a command ends: `to` a point of the reference box, or `by` an offset from where the command starts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct End {
    pub by: bool,
    pub at: Pair,
}

/// What a curve's control point is measured from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlFrom {
    /// The reference box's top left.
    Origin,
    /// Where the command starts.
    Start,
    /// Where the command ends.
    End,
}

/// A curve's control point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Control {
    pub from: ControlFrom,
    pub at: Pair,
}

/// An arc's radii.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ArcRadii {
    /// One for both ways, whose percentages are of the reference box's diagonal over the square root of 2, as a
    /// circle's are.
    Circle(Length),
    /// Across and down.
    Ellipse(Pair),
}

/// One command of `shape()`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ShapeCommand {
    Move(End),
    Line(End),
    HLine {
        by: bool,
        x: Length,
    },
    VLine {
        by: bool,
        y: Length,
    },
    /// Quadratic with one control point, cubic with two.
    Curve {
        end: End,
        first: Control,
        second: Option<Control>,
    },
    /// A curve that goes on as the one before it went: cubic with a control point, quadratic without.
    Smooth {
        end: End,
        control: Option<Control>,
    },
    Arc {
        end: End,
        radii: ArcRadii,
        clockwise: bool,
        large: bool,
        /// Degrees.
        rotate: f32,
    },
    Close,
}

/// What of the reference box a length's percentages are of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    Width,
    Height,
    /// Its diagonal, over the square root of 2.
    Diagonal,
}

impl Axis {
    /// How long it is in a reference box `w` by `h`.
    pub fn of(self, w: f32, h: f32) -> f32 {
        match self {
            Axis::Width => w,
            Axis::Height => h,
            Axis::Diagonal => w.hypot(h) / std::f32::consts::SQRT_2,
        }
    }
}

impl ShapePath {
    /// The same commands with each of their lengths, in order, as `f` makes it.
    pub fn map(&self, mut f: impl FnMut(Length, Axis) -> Length) -> ShapePath {
        fn pair(f: &mut impl FnMut(Length, Axis) -> Length, p: Pair) -> Pair {
            let x = f(p.0, Axis::Width);
            (x, f(p.1, Axis::Height))
        }
        fn end(f: &mut impl FnMut(Length, Axis) -> Length, e: End) -> End {
            End { at: pair(f, e.at), ..e }
        }
        fn control(f: &mut impl FnMut(Length, Axis) -> Length, c: Control) -> Control {
            Control { at: pair(f, c.at), ..c }
        }
        let f = &mut f;
        ShapePath {
            from: pair(f, self.from),
            commands: self
                .commands
                .iter()
                .map(|&c| match c {
                    ShapeCommand::Move(e) => ShapeCommand::Move(end(f, e)),
                    ShapeCommand::Line(e) => ShapeCommand::Line(end(f, e)),
                    ShapeCommand::HLine { by, x } => ShapeCommand::HLine {
                        by,
                        x: f(x, Axis::Width),
                    },
                    ShapeCommand::VLine { by, y } => ShapeCommand::VLine {
                        by,
                        y: f(y, Axis::Height),
                    },
                    ShapeCommand::Curve { end: e, first, second } => ShapeCommand::Curve {
                        end: end(f, e),
                        first: control(f, first),
                        second: second.map(|c| control(f, c)),
                    },
                    ShapeCommand::Smooth { end: e, control: c } => ShapeCommand::Smooth {
                        end: end(f, e),
                        control: c.map(|c| control(f, c)),
                    },
                    ShapeCommand::Arc {
                        end: e,
                        radii,
                        clockwise,
                        large,
                        rotate,
                    } => ShapeCommand::Arc {
                        end: end(f, e),
                        radii: match radii {
                            ArcRadii::Circle(r) => ArcRadii::Circle(f(r, Axis::Diagonal)),
                            ArcRadii::Ellipse(r) => ArcRadii::Ellipse(pair(f, r)),
                        },
                        clockwise,
                        large,
                        rotate,
                    },
                    ShapeCommand::Close => ShapeCommand::Close,
                })
                .collect(),
        }
    }

    /// Its path data in a reference box `w` by `h`, in pixels from the box's top left.
    pub fn resolve(&self, w: f32, h: f32, ctx: &LengthCtx) -> PathNumbers {
        let point = |p: Pair| [p.0.resolve(w, ctx), p.1.resolve(h, ctx)];
        let offset = |p: Pair, [x, y]: [f32; 2]| {
            let [dx, dy] = point(p);
            [x + dx, y + dy]
        };
        let mut start = point(self.from);
        let mut at = start;
        let mut out = PathNumbers {
            commands: vec![b'M'],
            numbers: start.to_vec(),
        };
        for &c in &self.commands {
            let from = at;
            let mut end = |e: End| {
                at = offset(e.at, if e.by { from } else { [0.0; 2] });
                at
            };
            let place = |c: Control, end: [f32; 2]| {
                offset(
                    c.at,
                    match c.from {
                        ControlFrom::Origin => [0.0; 2],
                        ControlFrom::Start => from,
                        ControlFrom::End => end,
                    },
                )
            };
            let mut push = |command: u8, numbers: &[[f32; 2]]| {
                out.commands.push(command);
                out.numbers.extend(numbers.as_flattened());
            };
            match c {
                ShapeCommand::Move(e) => {
                    start = end(e);
                    push(b'M', &[start]);
                }
                ShapeCommand::Line(e) => push(b'L', &[end(e)]),
                ShapeCommand::HLine { by, x } => {
                    at[0] = x.resolve(w, ctx) + if by { from[0] } else { 0.0 };
                    push(b'L', &[at]);
                }
                ShapeCommand::VLine { by, y } => {
                    at[1] = y.resolve(h, ctx) + if by { from[1] } else { 0.0 };
                    push(b'L', &[at]);
                }
                ShapeCommand::Curve { end: e, first, second } => {
                    let to = end(e);
                    match second {
                        Some(second) => push(b'C', &[place(first, to), place(second, to), to]),
                        None => push(b'Q', &[place(first, to), to]),
                    }
                }
                ShapeCommand::Smooth { end: e, control } => {
                    let to = end(e);
                    match control {
                        Some(c) => push(b'S', &[place(c, to), to]),
                        None => push(b'T', &[to]),
                    }
                }
                ShapeCommand::Arc {
                    end: e,
                    radii,
                    clockwise,
                    large,
                    rotate,
                } => {
                    let [rx, ry] = match radii {
                        ArcRadii::Circle(r) => [r.resolve(Axis::Diagonal.of(w, h), ctx); 2],
                        ArcRadii::Ellipse(r) => point(r),
                    }
                    .map(|r| r.max(0.0));
                    let flag = |f: bool| f32::from(u8::from(f));
                    let [x, y] = end(e);
                    out.commands.push(b'A');
                    out.numbers.extend([rx, ry, rotate, flag(large), flag(clockwise), x, y]);
                }
                ShapeCommand::Close => {
                    push(b'Z', &[]);
                    at = start;
                }
            }
        }
        out
    }
}
