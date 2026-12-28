//! `ruin inspect` on a page compiled ahead of time. The device ([`ruin_small::inspect`]) sends numbers alone, over a serial
//! port or TCP, and this has the page: it keeps a copy of it, in Ruin, as the device has it, and answers `ruin inspect`
//! on this computer with two pages:
//!
//! - `screen`: the device's own pixels, what it drew again and why, how long that took, and the boxes that aren't where
//!   Ruin puts them.
//! - `page`: the copy, whose elements, styles and cascade are the device's too. How long that takes to update and draw is
//!   the computer's.
//!
//! [`ruin_small::inspect`]: ../ruin_small/inspect/index.html
pub mod wire;

use ruin::image::Image;
use ruin::remote::{Device, Link, PageFrame};
use ruin::{Damage, Document, FocusFrom, NodeId, User, Viewport};
use ruin_small_bake::{Format, original, sum};
use std::collections::VecDeque;
use std::sync::Arc;
use wire::{Told, pixels};

/// How far a box may be from where Ruin puts it, in pixels. Letters are on whole pixels on some devices, so a line of them
/// is a few pixels longer or shorter there.
const NEAR: f32 = 4.0;
/// How much of what's different is listed, and how many of the last times the device drew.
const LISTED: usize = 12;
const DREW: usize = 6;

const REPORT: &str = r#"<html><head><style>
body { margin: 0; padding: 12px; background: #1a1d25; color: #e6e9ef; font: 13px/18px Inter; }
#frame { position: relative; }
#shot { display: block; width: 100%; height: 100%; }
#drawn { position: absolute; display: none; box-sizing: border-box; border: 2px solid #ff8a3d; }
p { margin: 10px 0 0; white-space: pre-line; }
</style></head><body><div id="frame"><img id="shot"><div id="drawn"></div></div>
<p id="now">Nothing was heard of the device yet.</p><p id="apart">-</p><p id="drew">-</p></body></html>"#;

struct Element {
    node: NodeId,
    /// Whether it's a text.
    text: bool,
    /// Its classes, and its second ones.
    classes: Option<String>,
    alt: Option<String>,
}

/// The device's page here, as far as it's been told of.
pub struct Twin {
    pub page: Document,
    pub report: Document,
    view: Viewport,
    size: (u32, u32),
    format: Format,
    sum: u32,
    elements: Vec<Element>,
    texts: Vec<(NodeId, String)>,
    list: Option<NodeId>,
    last: Option<Told>,
    shots: u32,
    /// The last times it drew, or its page changed, in words, the newest first.
    drew: VecDeque<String>,
    /// Whether the device drew something since its screen was last sent.
    stale: bool,
}

impl Twin {
    /// `html` is what the device's page was compiled from, for the same screen.
    pub fn new(html: &str, width: u32, height: u32, format: Format) -> Twin {
        let (page, nodes) = original(html, width, height, format);
        let elements: Vec<Element> = nodes
            .iter()
            .map(|&node| Element {
                node,
                text: page.tree().element(node).is_none(),
                classes: attr(&page, node, "class"),
                alt: attr(&page, node, "data-alt"),
            })
            .collect();
        let words = |n: NodeId| page.tree().node(n).text().unwrap_or_default().to_owned();
        let texts = elements.iter().filter(|e| e.text).map(|e| (e.node, words(e.node)));
        let texts = texts.collect();
        let mut report = Document::from_html("screen.html", REPORT);
        let frame = report.element_by_id("frame");
        let style = format!("width: {width}px; height: {height}px");
        report.set_attr(frame.expect("the report's own"), "style", Some(&style));
        Twin {
            view: Viewport {
                width: width as f32,
                height: height as f32,
                auto_height: false,
            },
            size: (width, height),
            format,
            sum: sum(html, width, height, format),
            elements,
            texts,
            list: page.element_by_id("list"),
            page,
            report,
            last: None,
            shots: 0,
            drew: VecDeque::new(),
            stale: true,
        }
    }

    /// Whether the screen is another than the one last sent.
    pub fn wants_screen(&self) -> bool {
        self.stale
    }

    /// Takes in what the device said.
    pub fn hear(&mut self, told: Told) -> Result<(), String> {
        if told.sum != self.sum || told.areas.len() != self.elements.len() {
            return Err(
                "the device has another page than this one: build it again, or give the page, size and format \
                        that it was built with"
                    .to_owned(),
            );
        }
        let why = self.changes(&told);
        self.copy(&told);
        self.stale |= told.drawn[0] < told.drawn[2];
        if let Some(screen) = &told.screen {
            let (w, h) = self.size;
            let rgba = pixels(screen, w, h, self.format).ok_or("the device's screen has another size or format")?;
            let image = Image::from_rgba8(w, h, rgba).map_err(|e| e.to_string())?;
            let before = format!("screen:{}", self.shots);
            self.shots += 1;
            let src = format!("screen:{}", self.shots);
            self.report.set_image(&src, Arc::new(image));
            let shot = self.report.element_by_id("shot").expect("the report's own");
            self.report.set_attr(shot, "src", Some(&src));
            self.report.remove_image(&before);
            self.stale = false;
        }
        self.tell(&told, &why);
        self.last = Some(told);
        Ok(())
    }

    /// Makes the copy's elements what the device's are.
    fn copy(&mut self, told: &Told) {
        for (e, &on) in self.elements.iter().zip(&told.alt) {
            if e.alt.is_some() {
                let classes = if on { &e.alt } else { &e.classes };
                self.page.set_attr(e.node, "class", classes.as_deref());
            }
        }
        for (i, (node, first)) in self.texts.iter().enumerate() {
            let now = told.texts.iter().find(|t| t.0 == i).map_or(first, |t| &t.1);
            self.page.set_text(*node, now);
        }
        let focus = told.focus.and_then(|i| self.elements.get(i)).map(|e| e.node);
        if self.page.focused(User::FIRST) != focus {
            self.page.focus(User::FIRST, focus, FocusFrom::Keyboard);
        }
        // What the focus scrolled is put where the device has it.
        let damage = self.page.update(self.view);
        self.page.give_back_damage(damage);
        if let Some(list) = self.list {
            self.page.scroll_to(list, (0.0, told.scroll as f32));
        }
        let damage = self.page.update(self.view);
        self.page.give_back_damage(damage);
    }

    /// Why the device drew again, as far as its page tells.
    fn changes(&self, told: &Told) -> Vec<String> {
        let Some(last) = &self.last else { return Vec::new() };
        let mut why = Vec::new();
        if told.focus != last.focus {
            let name = |i: Option<usize>| i.map_or("nothing".to_owned(), |i| self.name(i));
            why.push(format!(
                "The focus went from {} to {}.",
                name(last.focus),
                name(told.focus)
            ));
        }
        if told.scroll != last.scroll {
            why.push(format!("The list scrolled from {} to {}.", last.scroll, told.scroll));
        }
        for (i, (node, first)) in self.texts.iter().enumerate() {
            let of = |t: &Told| t.texts.iter().find(|t| t.0 == i).map_or(first.clone(), |t| t.1.clone());
            let (before, now) = (of(last), of(told));
            if before != now {
                let holder = self.page.tree().get(*node).and_then(|n| n.parent());
                let holder = holder.map(|n| self.page.selector(n)).unwrap_or_default();
                why.push(format!("The text of {holder} went from {before:?} to {now:?}."));
            }
        }
        let flips = self.elements.iter().enumerate().zip(told.alt.iter().zip(&last.alt));
        for ((i, _), (on, _)) in flips.filter(|(_, (now, before))| now != before) {
            let which = if *on { "second" } else { "first" };
            why.push(format!("{} has its {which} classes.", self.name(i)));
        }
        why
    }

    fn name(&self, i: usize) -> String {
        let Some(e) = self.elements.get(i) else {
            return String::new();
        };
        let name = self.page.selector(e.node);
        let tree = self.page.tree();
        let text = tree.children(e.node).find_map(|n| tree.node(n).text());
        // One with no id or class is known by its words.
        match text.filter(|t| !name.contains(['#', '.']) && !t.trim().is_empty()) {
            Some(text) => format!("{name} {:?}", text.trim()),
            None => name,
        }
    }

    /// The device's boxes that aren't where Ruin puts them, and both places.
    pub fn apart(&self, told: &Told) -> Vec<String> {
        let places = self.elements.iter().enumerate().zip(&told.areas);
        places
            .filter(|((_, e), _)| !e.text)
            .filter_map(|((i, e), area)| {
                let r = self.page.element_rect(e.node)?;
                let here = [r.x, r.y, r.x + r.w, r.y + r.h];
                let far = here.iter().zip(area).any(|(a, b)| (a - *b as f32).abs() > NEAR);
                far.then(|| {
                    let here = here.map(|v| v.round());
                    format!(
                        "{} is at {area:?} on the device, and at {here:?} in Ruin.",
                        self.name(i)
                    )
                })
            })
            .collect()
    }

    fn tell(&mut self, told: &Told, why: &[String]) {
        let [l, t, r, b] = told.drawn;
        let drew = l < r && t < b;
        if drew || !why.is_empty() {
            let (w, h) = (r - l, b - t);
            // The last one stays outlined.
            let style = drew.then(|| format!("display: block; left: {l}px; top: {t}px; width: {w}px; height: {h}px"));
            let part = self.report.element_by_id("drawn").expect("the report's own");
            self.report.set_attr(part, "style", style.as_deref());
            let drawn = if drew {
                format!("drew {w}x{h} at {l}, {t}")
            } else {
                "drew nothing".to_owned()
            };
            let mut said = format!(
                "Up to frame {}: {} frames, {} with a layout, {drawn}.",
                told.frame, told.frames, told.layouts
            );
            // All 0, the device has no clock.
            if told.took != [0; 3] {
                let [input, draw, all] = told.took.map(|v| v as f32 / 1000.0);
                said +=
                    &format!(" The longest took {all:.2} ms: input and layout {input:.2} at most, drawing {draw:.2}.");
            }
            for why in why.iter().take(LISTED) {
                said += "\n";
                said += why;
            }
            self.drew.push_front(said);
            self.drew.truncate(DREW);
            let all = self.drew.iter().map(String::as_str).collect::<Vec<_>>().join("\n\n");
            self.write("drew", &all);
        }
        self.write(
            "now",
            &format!("Frame {}. The orange box is what it drew last.", told.frame),
        );
        let apart = listed(&self.apart(told), "Every box is where Ruin puts it, within 4 pixels.");
        self.write("apart", &apart);
    }

    fn write(&mut self, id: &str, text: &str) {
        let node = self.report.element_by_id(id).expect("the report's own");
        self.report.set_text(node, text);
    }

    /// Answers `ruin inspect`: a few times a second at least.
    pub fn serve(&mut self, device: &mut Device) {
        let (w, _) = self.size;
        let room = Viewport {
            width: (w as f32 + 24.0).max(420.0),
            height: self.size.1 as f32 + 480.0,
            auto_height: false,
        };
        for (name, doc, view) in [("screen", &mut self.report, room), ("page", &mut self.page, self.view)] {
            let damage = doc.update(view);
            device.follow(name, doc, PageFrame::new(1.0).with_changed(damage != Damage::None));
            doc.give_back_damage(damage);
        }
        device.poll();
    }
}

/// The device's side of `ruin inspect`. What's tried on the copy wouldn't reach the device, so nothing can be.
pub fn device(name: &str, link: impl Link + 'static) -> Device {
    let mut device = Device::new(name, link);
    device.set_read_only(true);
    device
}

fn listed(lines: &[String], none: &str) -> String {
    if lines.is_empty() {
        return none.to_owned();
    }
    let mut all = lines[..lines.len().min(LISTED)].join("\n");
    if lines.len() > LISTED {
        all += &format!("\nAnd {} more.", lines.len() - LISTED);
    }
    all
}

fn attr(doc: &Document, node: NodeId, name: &str) -> Option<String> {
    let name = doc.atoms().get(name)?;
    Some(doc.tree().element(node)?.attr(name)?.value.as_str().to_string())
}
