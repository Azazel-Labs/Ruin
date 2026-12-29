//! What to change in a frame to make it cheaper, a card each: what the update worked out again, what the renderer's
//! findings say ([`FrameCapture::findings`]), and the few steps that most of the painting goes to.

use crate::document::{CapturedDeclaration, CapturedElement, NodeId};
use crate::reflector::frame::watch::Opened;
use crate::reflector::frame::words;
use crate::render::capture::{Finding, FindingKind, FrameCapture, NONE};
use ruin_css::sort::Sort as _;

/// The most cards shown: the rest cost little beside them.
const MOST: usize = 8;
/// A step's share of the painting that gets it a card.
const SHARE: f64 = 0.2;
/// Texts measured, boxes laid out and elements restyled in one update that are many.
const TEXTS: u32 = 20;
const BOXES: u32 = 60;
const STYLES: u32 = 200;
/// As many, when working them out took most of a slow update.
const SOME_STYLES: u32 = 20;
/// The seconds an update takes from which the stage that took most of them gets a card.
const SLOW: f64 = 0.002;

/// A change to try on the live page: a declaration for the element's own `style`.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Change {
    pub node: u64,
    pub property: &'static str,
    pub value: &'static str,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Card {
    /// What it's about, and how much of it: `painting`, `34%`.
    pub part: &'static str,
    pub share: String,
    pub title: String,
    pub why: String,
    /// The declaration to change, with where it's written.
    pub css: String,
    pub change: Option<Change>,
    /// The draws and elements to show on the picture.
    pub draws: Vec<u32>,
    pub elements: Vec<u32>,
}

pub(super) fn of(o: &Opened) -> Vec<Card> {
    let c = &o.capture;
    let mut cards = Vec::new();
    cards.extend(worked_out(c));
    let measured = !cards.is_empty();
    if !measured {
        cards.extend(stage(c));
    }
    let whole = c.table.cost();
    // Painting's cards, by what they cost.
    let mut painting: Vec<(f64, Card)> = Vec::new();
    for f in c.findings() {
        match f.kind {
            FindingKind::TextReshaped if measured => {}
            FindingKind::FullRebuild | FindingKind::TextReshaped => cards.push(of_finding(c, &f, whole)),
            _ => painting.push((f.gpu, of_finding(c, &f, whole))),
        }
    }
    for (cost, card) in costly(o, whole, SHARE) {
        let told = |other: &Card| match (&other.change, &card.change) {
            (Some(a), Some(b)) => a.node == b.node && a.property == b.property,
            _ => false,
        };
        if !painting.iter().any(|(_, other)| told(other)) {
            painting.push((cost, card));
        }
    }
    painting.order_by(|a, b| b.0.total_cmp(&a.0));
    cards.extend(painting.into_iter().map(|(_, card)| card));
    cards.truncate(MOST);
    if cards.is_empty() {
        cards.extend(most(o, whole));
    }
    for card in &mut cards {
        // Names are marked as code for a terminal and a report.
        card.title = card.title.replace('`', "");
        card.why = card.why.replace('`', "");
    }
    cards
}

/// The step that takes the most of the painting, when nothing stands out.
fn most(o: &Opened, whole: f64) -> Option<Card> {
    let all = costly(o, whole, 0.0);
    let (_, mut card) = all.into_iter().max_by(|a, b| a.0.total_cmp(&b.0))?;
    card.why = format!(
        "Nothing stands out in this frame: no step takes a fifth of the painting. This one takes the most. {}",
        card.why
    );
    Some(card)
}

/// The stage that took most of a slow update, when little was worked out again in it.
fn stage(c: &FrameCapture) -> Option<Card> {
    let r = c.page.record()?;
    let t = &r.timings;
    let total = t.total.as_secs_f64();
    let stages = [
        (
            t.style,
            "Working out styles",
            "Few elements changed, so this is likely work that's done once, the first time a rule is needed. Record the \
             same again: if it's slow every time, look for selectors that many elements match, such as `:has()`.",
        ),
        (
            t.animate,
            "Moving the animations on",
            "Every animation that runs takes some of each frame. Stop those that can't be seen.",
        ),
        (
            t.layout,
            "Laying boxes out",
            "Little moved, but much was measured to know it. A fixed size on the box that changes keeps the rest of the \
             page out of it.",
        ),
        (
            t.paint,
            "Listing what to draw",
            "What to draw was listed anew for a large part of the page. Changes of color, opacity and transform need the \
             least of it.",
        ),
    ];
    let (time, title, why) = stages.into_iter().max_by_key(|s| s.0)?;
    let slow = total >= SLOW && time.as_secs_f64() >= 0.5 * total;
    slow.then(|| Card {
        part: "before painting",
        title: format!(
            "{title} took {} of this moment",
            words::percent(time.as_secs_f64(), total)
        ),
        why: why.to_owned(),
        elements: c.page.causes.iter().map(|(e, _)| *e).collect(),
        ..Card::default()
    })
}

/// What the update worked out again before any painting, when it was much.
fn worked_out(c: &FrameCapture) -> Option<Card> {
    let r = c.page.record()?;
    let mut causes: Vec<String> = Vec::new();
    let mut elements: Vec<u32> = Vec::new();
    // Those with the most in them first: the change that moved much is likely one of theirs. The pointer's come after,
    // from the element it's on outward, as they're noted for everything around it too.
    let holds = |e: u32| {
        let Some(at) = c.page.elements.get(e as usize) else {
            return 0;
        };
        let inside = |other: &&CapturedElement| words::inside(&other.path, &at.path);
        c.page.elements.iter().filter(inside).count()
    };
    let mut began: Vec<&(u32, String)> = c.page.causes.iter().collect();
    began.sort_by_cached_key(|(e, words)| {
        let pointer = words.starts_with("hover");
        let holds = holds(*e) as i64;
        (pointer, if pointer { holds } else { -holds })
    });
    for (e, words) in began {
        if let Some(element) = c.page.elements.get(*e as usize) {
            elements.push(*e);
            let line = format!("{words} on `{}`", element.label);
            if causes.len() < 2 && !causes.contains(&line) {
                causes.push(line);
            }
        }
    }
    let (style, layout, total) = (r.timings.style, r.timings.layout, r.timings.total);
    // A browser has only the update's whole time, which leaves it to the counts.
    let by_time = total.as_secs_f64() >= SLOW && style > 2 * layout;
    let laid_out = r.texts >= TEXTS || r.relaid >= BOXES;
    let part_of = |time: std::time::Duration| match time.is_zero() || total.is_zero() {
        true => String::new(),
        false => format!(
            "{} of the update",
            words::percent(time.as_secs_f64(), total.as_secs_f64())
        ),
    };
    let (share, title, why) = if laid_out && !by_time {
        let what = match (r.relaid, r.texts) {
            (boxes, 0) => format!("laying out {} boxes", words::count(boxes.into())),
            (0, texts) => format!("measuring {} texts", words::count(texts.into())),
            (boxes, texts) => format!(
                "laying out {} boxes and measuring {} texts",
                words::count(boxes.into()),
                words::count(texts.into())
            ),
        };
        (
            part_of(layout),
            format!("Stop {what} for this"),
            "A change of size moves everything that depends on it. Change only opacity, visibility, transform or colors, \
             which need no layout, or give the box a fixed size so that what's around it stays put.",
        )
    } else if r.restyled >= STYLES || laid_out && r.restyled >= SOME_STYLES {
        (
            part_of(style),
            format!(
                "Stop working out the styles of {} elements for this",
                words::count(r.restyled.into())
            ),
            "The change was made high in the page, or under a selector that many elements match. Make it on the element \
             that looks different.",
        )
    } else {
        return None;
    };
    let why = match causes.is_empty() {
        true => why.to_owned(),
        false => format!("It began when {}. {why}", causes.join(", and ")),
    };
    Some(Card {
        part: "before painting",
        share,
        title,
        why,
        elements,
        ..Card::default()
    })
}

fn of_finding(c: &FrameCapture, f: &Finding, whole: f64) -> Card {
    // What's covered comes first of its two, and is what to change.
    let about = f.elements.first().copied();
    let found = about.and_then(|e| {
        let (starts, clip): (&[&str], _) = match f.kind {
            FindingKind::IdleClip => (&["overflow", "clip-path"], true),
            FindingKind::Covered => (&["background"], false),
            FindingKind::UnchangedLayer => (&["mix-blend-mode", "isolation", "opacity", "filter"], false),
            FindingKind::TransparentGradient => (&["background"], false),
            FindingKind::HugeShadow => (&["box-shadow"], false),
            _ => return None,
        };
        let d = declared(c, e, starts)?;
        let change = match d.property.as_str() {
            p if clip && p.starts_with("overflow") => ("overflow", "visible"),
            "clip-path" => ("clip-path", "none"),
            "mix-blend-mode" => ("mix-blend-mode", "normal"),
            "isolation" => ("isolation", "auto"),
            "opacity" => ("opacity", "1"),
            "filter" => ("filter", "none"),
            "box-shadow" => ("box-shadow", "none"),
            _ if f.kind == FindingKind::Covered => ("background", "none"),
            _ => ("background-image", "none"),
        };
        Some((d, change_of(c, e, change)))
    });
    Card {
        part: match f.kind {
            FindingKind::FullRebuild | FindingKind::TextReshaped => "before painting",
            _ => "painting",
        },
        share: match f.gpu > 0.0 {
            true => format!("up to {} of the painting", words::percent(f.gpu, whole)),
            false => String::new(),
        },
        title: f.title.clone(),
        why: f.detail.clone(),
        css: found.as_ref().map_or(String::new(), |(d, _)| written(d)),
        change: found.and_then(|(_, change)| change),
        draws: f.draws.clone(),
        elements: f.elements.clone(),
    }
}

/// The steps that take `share` of the painting or more, those of one kind for one element together.
fn costly(o: &Opened, whole: f64, share: f64) -> Vec<(f64, Card)> {
    let c = &o.capture;
    struct Group {
        element: u32,
        kind: &'static str,
        cost: f64,
        first: usize,
        draws: Vec<u32>,
    }
    let mut groups: Vec<Group> = Vec::new();
    for (i, s) in o.steps.iter().enumerate() {
        let Some(element) = s.element.filter(|_| s.cmd != NONE && s.cost > 0.0) else {
            continue;
        };
        let kind = words::kind(c, s).0;
        match groups.iter_mut().find(|g| g.element == element && g.kind == kind) {
            Some(g) => {
                g.cost += s.cost;
                g.draws.extend(&s.draws);
            }
            None => groups.push(Group {
                element,
                kind,
                cost: s.cost,
                first: i,
                draws: s.draws.clone(),
            }),
        }
    }
    groups.retain(|g| whole > 0.0 && g.cost >= whole * share);
    let card = |g: Group| {
        let step = &o.steps[g.first];
        let starts: &[&str] = match g.kind {
            "gradient" | "round gradient" | "conic gradient" => &["background"],
            "shadow" | "inner shadow" => &["box-shadow"],
            "frosted glass" => &["backdrop-filter"],
            "filter" => &["filter"],
            "mask" => &["mask"],
            _ => &[],
        };
        let d = declared(c, g.element, starts);
        let change = d.and_then(|d| match d.property.as_str() {
            "box-shadow" => Some(("box-shadow", "none")),
            "backdrop-filter" => Some(("backdrop-filter", "none")),
            "filter" => Some(("filter", "none")),
            "mask" | "mask-image" => Some(("mask", "none")),
            "background" | "background-image" => Some(("background-image", "none")),
            _ => None,
        });
        let who = &c.page.elements[g.element as usize].label;
        let share = words::percent(g.cost, whole);
        let card = Card {
            part: "painting",
            title: format!("The {} of `{who}` is {share} of the painting", g.kind),
            share: String::new(),
            why: format!("{} Make it smaller, or do without it.", words::kind(c, step).1),
            css: d.map_or_else(|| words::css(c, step), written),
            change: change.and_then(|change| change_of(c, g.element, change)),
            draws: g.draws,
            elements: vec![g.element],
        };
        (g.cost, card)
    };
    groups.into_iter().map(card).collect()
}

/// The element's declaration of a property that starts with one of `starts`.
fn declared<'c>(c: &'c FrameCapture, element: u32, starts: &[&str]) -> Option<&'c CapturedDeclaration> {
    let e = c.page.elements.get(element as usize)?;
    e.declarations
        .iter()
        .find(|d| starts.iter().any(|s| d.property.starts_with(s)))
}

fn written(d: &CapturedDeclaration) -> String {
    format!("{}\n{}", d.text, words::site(&d.site))
}

fn change_of(c: &FrameCapture, element: u32, (property, value): (&'static str, &'static str)) -> Option<Change> {
    let node = c.page.elements.get(element as usize)?.node;
    // A file's elements aren't the page's: there's nothing to try it on.
    NodeId::from_bits(node)?;
    Some(Change { node, property, value })
}
