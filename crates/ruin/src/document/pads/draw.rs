//! Ruin's drawings of a gamepad's buttons, keys and the mouse, made as SVG. They're drawn here from scratch, with no
//! maker's artwork or logo: see Notices.md.
//!
//! All are 32 high, on a dark body with a light rim, so they show on a dark page and on a light one.

use std::fmt::Write as _;

use super::PadKind;
use super::pictures::HOME;
use crate::document::words::Words;

const BODY: &str = "#24272d";
const RIM: &str = "#8a919e";
const INK: &str = "#ffffff";
/// The parts of a pad or a mouse that aren't meant.
const DIM: &str = "#5b626e";
/// What's printed on a key.
const PRINT: &str = "#1d2026";

/// The four ways an arm or an arrow goes: up, right, down and left.
const WAYS: [(f32, f32); 4] = [(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)];

/// The keys of a label: `Shift+Tab`'s are two, and `+`'s is itself.
pub(super) fn caps(label: &str) -> Vec<&str> {
    let keys: Vec<&str> = label.split('+').map(str::trim).collect();
    if keys.iter().any(|k| k.is_empty()) {
        vec![label]
    } else {
        keys
    }
}

/// A key's name, said.
pub(super) fn spoken(key: &str, words: &Words) -> String {
    let name = match key {
        "ArrowUp" => "Up arrow",
        "ArrowDown" => "Down arrow",
        "ArrowLeft" => "Left arrow",
        "ArrowRight" => "Right arrow",
        "PageUp" => "Page Up",
        "PageDown" => "Page Down",
        _ => key,
    };
    words.said(name).unwrap_or(name).to_owned()
}

/// What's printed on a key.
fn printed(key: &str) -> &str {
    match key {
        "Escape" => "Esc",
        "PageUp" => "PgUp",
        "PageDown" => "PgDn",
        "Control" => "Ctrl",
        "Delete" => "Del",
        "Insert" => "Ins",
        _ => key,
    }
}

/// How wide `text` is about, as wide as its font size is 1: in Inter's bold.
fn width(text: &str) -> f32 {
    let one = |c: char| match c {
        'i' | 'j' | 'l' | 'I' | '.' | ',' | '\'' | '!' | '|' | ':' | ';' => 0.3,
        'f' | 't' | 'r' | ' ' | '-' | '(' | ')' | '[' | ']' | '/' => 0.42,
        'm' | 'w' | 'M' | 'W' | '@' | '%' => 0.93,
        c if c.is_ascii_uppercase() => 0.7,
        c if c.is_ascii() => 0.6,
        _ => 1.0,
    };
    text.chars().map(one).sum()
}

/// `label` in the middle of (`x`, `y`), its capitals `size` × 0.73 high.
fn text(x: f32, y: f32, size: f32, color: &str, label: &str) -> String {
    let mut safe = String::new();
    for c in label.chars() {
        match c {
            '<' => safe.push_str("&lt;"),
            '>' => safe.push_str("&gt;"),
            '&' => safe.push_str("&amp;"),
            c if c.is_control() => {}
            c => safe.push(c),
        }
    }
    let y = y + size * 0.364;
    format!(
        "<text x=\"{x:.2}\" y=\"{y:.2}\" font-family=\"Inter\" font-weight=\"700\" font-size=\"{size}\" \
         text-anchor=\"middle\" fill=\"{color}\">{safe}</text>"
    )
}

fn svg(width: f32, inside: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width:.2}\" height=\"32\" \
         viewBox=\"0 0 {width:.2} 32\">{inside}</svg>"
    )
}

/// Lines, with round ends.
fn lines(d: &str, color: &str, width: f32) -> String {
    format!(
        "<path d=\"{d}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"{width}\" stroke-linecap=\"round\" \
         stroke-linejoin=\"round\"/>"
    )
}

fn filled(d: &str, color: &str) -> String {
    format!("<path d=\"{d}\" fill=\"{color}\"/>")
}

/// A shape of a pad's body, with its rim.
fn body(d: &str) -> String {
    format!("<path d=\"{d}\" fill=\"{BODY}\" stroke=\"{RIM}\" stroke-width=\"1.5\"/>")
}

fn circle(x: f32, y: f32, r: f32, color: &str) -> String {
    format!("<circle cx=\"{x}\" cy=\"{y}\" r=\"{r}\" fill=\"{color}\"/>")
}

/// A circle with a rim.
fn cap(y: f32, r: f32, color: &str) -> String {
    format!("<circle cx=\"16\" cy=\"{y}\" r=\"{r}\" fill=\"{color}\" stroke=\"{RIM}\" stroke-width=\"1.5\"/>")
}

/// A round button, with `inside` on it.
fn disc(inside: &str) -> String {
    svg(32.0, &(cap(16.0, 14.75, BODY) + inside))
}

/// A triangle pointing one of the [`WAYS`] from its middle at (`x`, `y`), `r` from there to its point.
fn arrow(x: f32, y: f32, r: f32, way: usize, color: &str) -> String {
    let (dx, dy) = WAYS[way];
    let point = |along: f32, across: f32| (x + dx * along - dy * across, y + dy * along + dx * across);
    let (a, b, c) = (point(r, 0.0), point(-r * 0.6, r), point(-r * 0.6, -r));
    let d = format!("M{:.2} {:.2}L{:.2} {:.2}L{:.2} {:.2}Z", a.0, a.1, b.0, b.1, c.0, c.1);
    filled(&d, color)
}

/// Which of the [`WAYS`] a name says.
fn way(name: &str) -> Option<usize> {
    ["up", "right", "down", "left"]
        .iter()
        .position(|w| name.eq_ignore_ascii_case(w))
}

/// What's on a face button.
pub(super) enum Face {
    /// A letter, and its color.
    Letter(&'static str, &'static str),
    Cross,
    Circle,
    Square,
    Triangle,
    /// Nothing known: which of the four it is, from the bottom one, then right, left and top.
    Place(usize),
}

pub(super) fn face(kind: PadKind, part: &str) -> Option<Face> {
    let at = ["south", "east", "west", "north"].iter().position(|p| *p == part)?;
    Some(match kind {
        PadKind::Xbox => {
            let (letter, color) = [("A", "#7ed35b"), ("B", "#ff6a5e"), ("X", "#5fb0ff"), ("Y", "#ffcf3f")][at];
            Face::Letter(letter, color)
        }
        PadKind::PlayStation => [Face::Cross, Face::Circle, Face::Square, Face::Triangle]
            .into_iter()
            .nth(at)?,
        PadKind::Switch => Face::Letter(["B", "A", "Y", "X"][at], INK),
        PadKind::SteamDeck => Face::Letter(["A", "B", "X", "Y"][at], INK),
        PadKind::Generic => Face::Place(at),
    })
}

/// What's printed on a bumper or a trigger.
pub(super) fn shoulder(kind: PadKind, part: &str) -> Option<&'static str> {
    let at = ["left-bumper", "right-bumper", "left-trigger", "right-trigger"]
        .iter()
        .position(|p| *p == part)?;
    Some(match kind {
        PadKind::Xbox => ["LB", "RB", "LT", "RT"][at],
        PadKind::Switch => ["L", "R", "ZL", "ZR"][at],
        _ => ["L1", "R1", "L2", "R2"][at],
    })
}

/// A bumper, a bar, or a trigger, which stands taller: each rounder at its outer side, as on the pad.
fn shoulder_with(part: &str, label: &str) -> String {
    let (d, y) = match part {
        "left-bumper" => (
            "M14 5.75H33A4 4 0 0 1 37 9.75V22.25A4 4 0 0 1 33 26.25H5A4 4 0 0 1 1 22.25V18.75A13 13 0 0 1 14 5.75Z",
            16.0,
        ),
        "right-bumper" => (
            "M24 5.75H5A4 4 0 0 0 1 9.75V22.25A4 4 0 0 0 5 26.25H33A4 4 0 0 0 37 22.25V18.75A13 13 0 0 0 24 5.75Z",
            16.0,
        ),
        "left-trigger" => (
            "M17 1H30A4 4 0 0 1 34 5V27A4 4 0 0 1 30 31H8A4 4 0 0 1 4 27V14A13 13 0 0 1 17 1Z",
            18.0,
        ),
        _ => (
            "M21 1H8A4 4 0 0 0 4 5V27A4 4 0 0 0 8 31H30A4 4 0 0 0 34 27V14A13 13 0 0 0 21 1Z",
            18.0,
        ),
    };
    svg(38.0, &(body(d) + &fitted(19.0, y, 16.5, 25.0, label)))
}

/// `label` in white in the middle of (`x`, `y`), `size` or as much smaller as fits it in `room`.
fn fitted(x: f32, y: f32, size: f32, room: f32, label: &str) -> String {
    match label {
        "" => String::new(),
        _ => text(x, y, size.min(room / width(label)), INK, label),
    }
}

/// A button of a shape with nothing on it but the page's own `label`, if it has one.
pub(super) fn blank(shape: &str, label: &str) -> String {
    match shape {
        "button" => disc(&fitted(16.0, 16.0, 20.0, 22.0, label)),
        "key" => keys(label),
        "mouse" => mouse("", label),
        shoulder => shoulder_with(shoulder, label),
    }
}

/// What's on a pad in a place.
pub(super) fn pad(kind: PadKind, part: &str) -> String {
    use PadKind::*;
    if let Some(face) = face(kind, part) {
        return disc(&match face {
            Face::Letter(letter, color) => text(16.0, 16.0, 20.0, color, letter),
            Face::Cross => lines("M10.5 10.5L21.5 21.5M21.5 10.5L10.5 21.5", "#8fb8ff", 2.6),
            Face::Circle => lines("M22.7 16A6.7 6.7 0 0 1 9.3 16A6.7 6.7 0 0 1 22.7 16Z", "#ff7b7b", 2.6),
            Face::Square => lines("M10.4 10.4H21.6V21.6H10.4Z", "#f29ad8", 2.6),
            Face::Triangle => lines("M16 8.6L23 20.4H9Z", "#5fe0b0", 2.6),
            Face::Place(at) => [(16.0, 23.4), (23.4, 16.0), (8.6, 16.0), (16.0, 8.6)]
                .into_iter()
                .enumerate()
                .map(|(k, (x, y))| match k == at {
                    true => circle(x, y, 4.4, INK),
                    false => circle(x, y, 3.0, DIM),
                })
                .collect(),
        });
    }
    if let Some(label) = shoulder(kind, part) {
        return shoulder_with(part, label);
    }
    match part {
        "select" => disc(&match kind {
            Switch => lines("M9.5 16H22.5", INK, 3.2),
            // Three short rays, as beside Create on a DualSense.
            PlayStation => lines("M16 20.5V10.5M10.8 21L7.6 13M21.2 21L24.4 13", INK, 2.4),
            // Two windows, one before the other.
            _ => lines("M13.5 9H23V17.5M9 14H18.5V22.5H9Z", INK, 2.2),
        }),
        "start" => disc(&match kind {
            Switch => lines("M9.5 16H22.5M16 9.5V22.5", INK, 3.2),
            _ => lines("M9.5 11H22.5M9.5 16H22.5M9.5 21H22.5", INK, 2.4),
        }),
        HOME => disc(&lines("M8.4 16.2L16 9.2L23.6 16.2M11 14.8V22.6H21V14.8", INK, 2.4)),
        "left-stick" | "right-stick" => {
            let mut inside = cap(16.0, 9.4, "#3a3f48");
            for (w, (dx, dy)) in WAYS.into_iter().enumerate() {
                inside += &arrow(16.0 + dx * 13.3, 16.0 + dy * 13.3, 2.4, w, RIM);
            }
            let label = if part.starts_with("left") { "L" } else { "R" };
            svg(32.0, &(inside + &text(16.0, 16.0, 14.0, INK, label)))
        }
        "left-stick-press" | "right-stick-press" => {
            let labels = match kind {
                Xbox => ["LS", "RS"],
                Switch => ["L", "R"],
                _ => ["L3", "R3"],
            };
            let label = labels[usize::from(part.starts_with("right"))];
            let inside = cap(19.5, 11.75, BODY) + &lines("M11.8 1.6L16 5.2L20.2 1.6", RIM, 2.2);
            svg(32.0, &(inside + &text(16.0, 19.5, 13.5, INK, label)))
        }
        _ => {
            // A d-pad, and the arm that's meant.
            let mut inside = body(
                "M12 1H20A2 2 0 0 1 22 3V10H29A2 2 0 0 1 31 12V20A2 2 0 0 1 29 22H22V29A2 2 0 0 1 20 31H12\
                 A2 2 0 0 1 10 29V22H3A2 2 0 0 1 1 20V12A2 2 0 0 1 3 10H10V3A2 2 0 0 1 12 1Z",
            );
            let meant = part.strip_prefix("dpad-").and_then(way);
            for (w, (dx, dy)) in WAYS.into_iter().enumerate() {
                let color = if meant.is_none_or(|m| m == w) { INK } else { DIM };
                let r = if meant == Some(w) { 4.4 } else { 3.0 };
                inside += &arrow(16.0 + dx * 9.6, 16.0 + dy * 9.6, r, w, color);
            }
            svg(32.0, &inside)
        }
    }
}

/// A key or keys: light, as a keyboard's in print.
pub(super) fn keys(label: &str) -> String {
    match label {
        "Arrows" => return four([""; 4]),
        "WASD" => return four(["W", "D", "S", "A"]),
        _ => {}
    }
    let (mut x, mut inside) = (0.75, String::new());
    for (k, key) in caps(label).into_iter().enumerate() {
        if k > 0 {
            // Held together with the one before.
            let plus = format!("M{:.2} 16H{:.2}M{:.2} 12.5V19.5", x + 2.5, x + 9.5, x + 6.0);
            inside += &lines(&plus, RIM, 2.2);
            x += 12.0;
        }
        let way = key.strip_prefix("Arrow").and_then(way);
        let print = printed(key);
        let size = if print.chars().count() == 1 { 18.0 } else { 15.0 };
        let w = match way {
            Some(_) => 30.5,
            None => (width(print) * size + 16.0).max(30.5),
        };
        _ = write!(
            inside,
            "<rect x=\"{x:.2}\" y=\"0.75\" width=\"{w:.2}\" height=\"30.5\" rx=\"5\" fill=\"#a4abb8\" \
             stroke=\"#4d535e\" stroke-width=\"1.5\"/>\
             <rect x=\"{:.2}\" y=\"1.5\" width=\"{:.2}\" height=\"25.5\" rx=\"4\" fill=\"#f5f6f8\"/>",
            x + 0.75,
            w - 1.5,
        );
        let (cx, cy) = (x + w / 2.0, 14.2);
        inside += &match way {
            Some(way) => arrow(cx, cy, 6.2, way, PRINT),
            None => text(cx, cy, size, PRINT, print),
        };
        x += w;
    }
    svg(x + 0.75, &inside)
}

/// Four small keys as they sit under a hand, by [`WAYS`]; empty ones are the arrow keys.
fn four(labels: [&str; 4]) -> String {
    let mut inside = String::new();
    let places = [(16.5, 1.0), (31.5, 16.5), (16.5, 16.5), (1.5, 16.5)];
    for (k, (x, y)) in places.into_iter().enumerate() {
        _ = write!(
            inside,
            "<rect x=\"{x}\" y=\"{y}\" width=\"14\" height=\"14\" rx=\"3\" fill=\"#f5f6f8\" stroke=\"#4d535e\" \
             stroke-width=\"1.5\"/>"
        );
        let (x, y) = (x + 7.0, y + 7.0);
        inside += &match labels[k] {
            "" => arrow(x, y, 3.6, k, PRINT),
            label => text(x, y, 10.5, PRINT, label),
        };
    }
    svg(47.0, &inside)
}

/// The mouse, with the button that's meant lit, or `label` written on it.
pub(super) fn mouse(what: &str, label: &str) -> String {
    let lit = |on: bool| if on { INK } else { BODY };
    let mut inside = format!(
        "<rect x=\"5.5\" y=\"1\" width=\"21\" height=\"30\" rx=\"10.5\" fill=\"{BODY}\"/>\
         {}{}\
         <rect x=\"5.5\" y=\"1\" width=\"21\" height=\"30\" rx=\"10.5\" fill=\"none\" stroke=\"{RIM}\" \
         stroke-width=\"1.5\"/>",
        filled(
            "M15 1.6A10 10 0 0 0 6 11.5V13.5H15Z",
            lit(matches!(what, "left" | "click"))
        ),
        filled("M17 1.6A10 10 0 0 1 26 11.5V13.5H17Z", lit(what == "right")),
    );
    if what == "move" {
        for (w, (dx, dy)) in WAYS.into_iter().enumerate() {
            inside += &arrow(16.0 + dx * 6.0, 16.0 + dy * 7.0, 2.6, w, INK);
        }
        return svg(32.0, &inside);
    }
    let (y, h, color) = match what {
        "wheel" => (11.0, 8.0, INK),
        "middle" => (5.5, 8.5, INK),
        _ => (5.5, 8.5, RIM),
    };
    inside += &fitted(16.0, 21.5, 15.0, 16.0, label);
    if what == "wheel" {
        inside += &(arrow(16.0, 7.0, 3.0, 0, INK) + &arrow(16.0, 23.0, 3.0, 2, INK));
    }
    _ = write!(
        inside,
        "<rect x=\"14\" y=\"{y}\" width=\"4\" height=\"{h}\" rx=\"2\" fill=\"{color}\" stroke=\"{BODY}\" \
         stroke-width=\"1\"/>"
    );
    svg(32.0, &inside)
}
