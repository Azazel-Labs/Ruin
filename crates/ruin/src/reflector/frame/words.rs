//! A frame's steps in plain words: what kind of paint each is and why it costs what it does, for someone who hasn't
//! read how a renderer works.

use std::ops::Range;

use crate::paint::{Cmd, Paint};
use crate::render::capture::{FrameCapture, FrameStep, NONE};

/// What `step` paints, in a word or two, and what that takes.
pub(super) fn kind(c: &FrameCapture, step: &FrameStep) -> (&'static str, &'static str) {
    if step.cmd == NONE {
        return ("page color", "The color under the whole page.");
    }
    let Some(cmd) = c.page.list.list.cmds.get(step.cmd as usize) else {
        return ("nothing", "");
    };
    match cmd {
        Cmd::Fill { paint, .. } => match paint {
            Paint::Solid(_) => ("flat color", "A flat color, the cheapest thing to paint."),
            Paint::Linear { .. } => (
                "gradient",
                "A gradient. Its color is worked out again for every pixel, so it costs more than a flat color.",
            ),
            Paint::Radial { .. } => (
                "round gradient",
                "A round gradient. Its color is worked out again for every pixel, so it costs more than a flat color.",
            ),
            Paint::Conic { .. } => (
                "conic gradient",
                "A gradient that sweeps around a center. For each pixel, it's the most expensive kind of gradient.",
            ),
        },
        Cmd::Border { .. } => ("border", "A border. Only its edge is shaded."),
        Cmd::Shadow { .. } | Cmd::AnimatedShadow(_) => (
            "shadow",
            "A soft shadow. It's shaded over its whole box, with the part that what comes next hides.",
        ),
        Cmd::InsetShadow { .. } => (
            "inner shadow",
            "A shadow inside the edge. The whole shape is shaded, though only its rim changes.",
        ),
        Cmd::SeamUnderlay(_) => ("edge", "Fills the seam between a box and its shadow."),
        Cmd::Glyphs { .. } => ("text", "Letters, copied from a sheet of ready-made ones."),
        Cmd::Path { .. } => (
            "shape",
            "A drawn shape, copied from a sheet that it was drawn into once.",
        ),
        Cmd::Image { .. } => (
            "picture",
            "A picture, read once or more for every pixel that it covers.",
        ),
        Cmd::Host { .. } => (
            "canvas",
            "A picture that the app draws itself. What it costs the app isn't known here.",
        ),
        Cmd::Effect { .. } => (
            "effect",
            "An effect with drawing code of its own. What it costs isn't known here.",
        ),
        Cmd::Backdrop { .. } => (
            "frosted glass",
            "Frosted glass. What's behind is copied, made smaller, blurred in several passes and put back.",
        ),
        Cmd::PushFilter(_) | Cmd::PopFilter => (
            "filter",
            "A filter. Everything in the group was drawn on a sheet of its own, which is filtered and put on the page.",
        ),
        Cmd::PushMask { .. } | Cmd::MaskContent | Cmd::PopMask => (
            "mask",
            "A mask. Everything in the group was drawn on a sheet of its own, and only what the mask leaves is put on \
             the page.",
        ),
        Cmd::PushLayer { .. } | Cmd::PopLayer | Cmd::PushOpacity { .. } | Cmd::PopOpacity => (
            "layer",
            "A layer. Everything in the group was drawn on a sheet of its own, which is now put on the page whole.",
        ),
        _ => (
            "group",
            "Everything in the group was drawn on a sheet of its own, which is now put on the page.",
        ),
    }
}

/// The step's element, `div#hud.panel`, or what stands for it.
pub(super) fn who(c: &FrameCapture, step: &FrameStep) -> String {
    match step.element.and_then(|e| c.page.elements.get(e as usize)) {
        Some(e) => e.label.clone(),
        None => "the page".to_owned(),
    }
}

/// A share of the whole, as `12%`.
pub(super) fn percent(part: f64, whole: f64) -> String {
    let p = if whole > 0.0 { 100.0 * part / whole } else { 0.0 };
    match p {
        p if p >= 10.0 => format!("{p:.0}%"),
        p if p >= 0.1 => format!("{p:.1}%"),
        p if p > 0.0 => "under 0.1%".to_owned(),
        _ => "0%".to_owned(),
    }
}

/// A count, with its thousands apart: `1,234,567`.
pub(super) fn count(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(d);
    }
    out
}

/// A part of the frame: steps next to each other that paint one part of the page.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Part {
    pub name: String,
    /// Its steps, from the first to before the last.
    pub from: usize,
    pub to: usize,
}

/// How much of a frame's cost a part of the page may take, from 0 to 1, before the parts inside it are told apart.
const MOST: f64 = 0.25;

/// The parts of the page that the frame paints one after another, by the elements that hold them: a part that takes
/// much of the frame is told as the parts inside it.
pub(super) fn parts(c: &FrameCapture, steps: &[FrameStep]) -> Vec<Part> {
    let path = |s: &FrameStep| -> Vec<&str> {
        let e = s.element.and_then(|e| c.page.elements.get(e as usize));
        e.map_or(Vec::new(), |e| e.path.split(" > ").collect())
    };
    let paths: Vec<Vec<&str>> = steps.iter().map(path).collect();
    let cost: f64 = steps.iter().map(|s| s.cost).sum();
    let mut found = Vec::new();
    split(&paths, steps, cost * MOST, 0..steps.len(), 1, &mut found);
    found
}

/// Tells apart what's `depth` levels down in the steps of `range`, and more levels down in what costs over `most`.
fn split(
    paths: &[Vec<&str>],
    steps: &[FrameStep],
    most: f64,
    range: Range<usize>,
    depth: usize,
    found: &mut Vec<Part>,
) {
    let head = |i: usize| &paths[i][..paths[i].len().min(depth)];
    let mut from = range.start;
    while from < range.end {
        let to = (from..range.end).find(|&i| head(i) != head(from)).unwrap_or(range.end);
        let cost: f64 = steps[from..to].iter().map(|s| s.cost).sum();
        if cost > most && (from..to).any(|i| paths[i].len() > depth) {
            split(paths, steps, most, from..to, depth + 1, found);
        } else {
            found.push(Part {
                name: head(from).last().map_or("the page", |n| *n).to_owned(),
                from,
                to,
            });
        }
        from = to;
    }
}

/// The start of the names of the properties that say how `step` looks, to pick its element's declarations by.
fn properties(c: &FrameCapture, step: &FrameStep) -> &'static [&'static str] {
    match c.page.list.list.cmds.get(step.cmd as usize) {
        Some(Cmd::Fill { .. }) => &["background", "-ruin-box-rendering"],
        Some(Cmd::Border { .. }) => &["border", "outline", "-ruin-box-rendering"],
        Some(Cmd::Shadow { .. } | Cmd::AnimatedShadow(_) | Cmd::InsetShadow { .. } | Cmd::SeamUnderlay(_)) => {
            &["box-shadow"]
        }
        Some(Cmd::Glyphs { .. }) => &["color", "text-"],
        Some(Cmd::Path { .. }) => &["color", "clip-path", "fill", "stroke"],
        Some(Cmd::Image { .. }) => &["background", "border-image", "image-rendering"],
        Some(Cmd::Backdrop { .. }) => &["backdrop-filter"],
        Some(Cmd::PushFilter(_) | Cmd::PopFilter) => &["filter"],
        Some(Cmd::PushMask { .. } | Cmd::MaskContent | Cmd::PopMask) => &["mask"],
        Some(Cmd::PushLayer { .. } | Cmd::PopLayer | Cmd::PushOpacity { .. } | Cmd::PopOpacity) => {
            &["opacity", "mix-blend-mode", "isolation"]
        }
        _ => &[],
    }
}

/// The CSS that makes `step` look as it does, a declaration to a line with where it's written. Empty when the capture
/// has none (without the `inspect` feature) or nothing of the page's own styles it.
pub(super) fn css(c: &FrameCapture, step: &FrameStep) -> String {
    let Some(e) = step.element.and_then(|e| c.page.elements.get(e as usize)) else {
        return String::new();
    };
    let names = properties(c, step);
    let mut lines: Vec<String> = Vec::new();
    for d in &e.declarations {
        let line = format!("{}  {}", d.text, site(&d.site));
        if names.iter().any(|n| d.property.starts_with(n)) && !lines.contains(&line) {
            lines.push(line);
        }
    }
    lines.join("\n")
}

/// Whether the element at `path` is the one at `of`, or in it.
pub(super) fn inside(path: &str, of: &str) -> bool {
    path.strip_prefix(of)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with(" > "))
}

/// Where a declaration is, without the folders its sheet is in: `hud.css:35:3`.
pub(super) fn site(site: &str) -> &str {
    site.rsplit(['/', '\\']).next().unwrap_or(site)
}

/// `step` in a few words: `gradient of div#hud.panel`.
pub(super) fn name(c: &FrameCapture, step: &FrameStep) -> String {
    match step.cmd {
        NONE => "page color".to_owned(),
        _ => format!("{} of {}", kind(c, step).0, who(c, step)),
    }
}

/// How many pixels `step` shaded, and how many of the picture's it `changed`.
pub(super) fn pixels(c: &FrameCapture, step: &FrameStep, changed: u64) -> String {
    let draws = || step.draws.iter().filter_map(|&d| c.table.draws.get(d as usize));
    if draws().any(|d| d.source != NONE) {
        return "What's in it was painted by the steps before, which already show it as it is on the page.".to_owned();
    }
    if step.cmd == NONE {
        return format!("Shaded {} pixels.", count(step.fragments));
    }
    if step.fragments == 0 {
        return match draws().next() {
            Some(_) => "The renderer leaves it out: it costs nothing.".to_owned(),
            None => String::new(),
        };
    }
    if changed >= step.fragments {
        return format!("Shaded {} pixels, and changed them all.", count(changed));
    }
    let mut out = format!(
        "Shaded {} pixels, and changed {} of the picture's.",
        count(step.fragments),
        count(changed)
    );
    let useful = changed as f64 / step.fragments as f64;
    if useful < 0.35 && step.fragments > 5000 {
        out += &format!(" {:.0}% of the work changed nothing.", 100.0 * (1.0 - useful));
    }
    out
}
