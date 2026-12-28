//! Absolute resolution values fold at parse time. Typed arithmetic keeps numbers and resolutions distinct.
use crate::style::token::{Tok, lowercase};
use crate::style::values::Input;

#[derive(Clone, Copy)]
struct Value {
    number: f32,
    power: i8,
}

/// A `<resolution>` in dppx, or `infinite`: 0 for one that isn't a number.
pub(crate) fn parse(input: &mut Input<'_, '_>) -> Option<f32> {
    if input.eat_ident("infinite") {
        return Some(f32::INFINITY);
    }
    let value = atom(input, 0)?;
    (value.power == 1).then(|| {
        if value.number.is_nan() {
            0.0
        } else {
            value.number.clamp(-f32::MAX, f32::MAX)
        }
    })
}

fn atom(input: &mut Input<'_, '_>, depth: u8) -> Option<Value> {
    if depth > 32 {
        return None;
    }
    let value = match input.next()? {
        Tok::Number(number) => Value { number, power: 0 },
        Tok::Ident(name) if depth > 0 => Value {
            number: match lowercase(name).as_str() {
                "infinity" => f32::INFINITY,
                "-infinity" => f32::NEG_INFINITY,
                "nan" => f32::NAN,
                "e" => std::f32::consts::E,
                "pi" => std::f32::consts::PI,
                _ => return None,
            },
            power: 0,
        },
        Tok::Dimension(number, unit) => {
            let factor = match lowercase(unit).as_str() {
                "dppx" | "x" => 1.0,
                "dpi" => 1.0 / 96.0,
                "dpcm" => 2.54 / 96.0,
                _ => return None,
            };
            Value {
                number: number * factor,
                power: 1,
            }
        }
        Tok::Function(name) => {
            let mut args = input.args()?;
            let name = lowercase(name);
            let first = sum(&mut args, depth + 1)?;
            match name.as_str() {
                "calc" if args.at_end() => first,
                "min" | "max" => {
                    let mut value = first;
                    while args.eat(Tok::Comma) {
                        let rhs = sum(&mut args, depth + 1)?;
                        if value.power != rhs.power {
                            return None;
                        }
                        value.number = if value.number.is_nan() || rhs.number.is_nan() {
                            f32::NAN
                        } else if name == "min" {
                            value.number.min(rhs.number)
                        } else {
                            value.number.max(rhs.number)
                        };
                    }
                    if !args.at_end() {
                        return None;
                    }
                    value
                }
                "clamp" => {
                    if !args.eat(Tok::Comma) {
                        return None;
                    }
                    let middle = sum(&mut args, depth + 1)?;
                    if !args.eat(Tok::Comma) {
                        return None;
                    }
                    let last = sum(&mut args, depth + 1)?;
                    if !args.at_end() || first.power != middle.power || first.power != last.power {
                        return None;
                    }
                    Value {
                        number: if first.number.is_nan() || middle.number.is_nan() || last.number.is_nan() {
                            f32::NAN
                        } else {
                            middle.number.min(last.number).max(first.number)
                        },
                        power: first.power,
                    }
                }
                _ => return None,
            }
        }
        Tok::LParen if depth > 0 => {
            let mut inner = input.args()?;
            let value = sum(&mut inner, depth + 1)?;
            if !inner.at_end() {
                return None;
            }
            value
        }
        _ => return None,
    };
    Some(value)
}

fn product(input: &mut Input<'_, '_>, depth: u8) -> Option<Value> {
    let mut value = atom(input, depth)?;
    while let Some(Tok::Delim(op @ ('*' | '/'))) = input.peek() {
        input.next();
        let rhs = atom(input, depth)?;
        if op == '*' {
            value.power = value.power.checked_add(rhs.power)?;
            value.number *= rhs.number;
        } else {
            value.power = value.power.checked_sub(rhs.power)?;
            value.number /= rhs.number;
        }
    }
    Some(value)
}

fn sum(input: &mut Input<'_, '_>, depth: u8) -> Option<Value> {
    let mut value = product(input, depth)?;
    while let Some(Tok::Delim(op @ ('+' | '-'))) = input.peek() {
        // CSS requires whitespace on both sides of binary + and -.
        if input.pos == 0
            || input.toks[input.pos - 1].tok != Tok::Whitespace
            || input.toks.get(input.pos + 1).is_none_or(|t| t.tok != Tok::Whitespace)
        {
            return None;
        }
        input.next();
        let rhs = product(input, depth)?;
        if value.power != rhs.power {
            return None;
        }
        value.number = if op == '+' {
            value.number + rhs.number
        } else {
            value.number - rhs.number
        };
    }
    Some(value)
}
