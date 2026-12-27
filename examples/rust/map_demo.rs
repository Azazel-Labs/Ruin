//! The world map's app: it paints the continent of Aldermere into the page's svg from its zones' outlines, keeps
//! the map's markers over their places, and turns the pointer into the map's hover, zoom and card.
//!
//! The zones are rings of shared corners, so two zones meet on one line. Every edge is roughened the same way
//! from both sides by a seeded midpoint displacement: a coast more, a border less. What grows on each zone (its
//! forest, fields, fen pools, dunes, mountains, pines or lava) is scattered inside its outline, clear of its
//! edges; fog covers the parts the player hasn't been to, clear of the places they know. The svg is written
//! once; after that, hovering, opening a zone and lighting a quest's area only switch classes.
//!
//! The map zooms with a transform on its box, eased toward the view that fits the open zone (or the continent)
//! into the room the page leaves it: beside the quest log or, held upright on a phone, above it. The markers
//! (towns, flight masters, dungeons, the party) are markup the app moves over their places each frame with
//! `Document::set_translate`, so they keep their size and nothing is laid out again.

use std::fmt::Write as _;

use ruin::{Document, EventCursor, EventKind, NodeId, User};

#[path = "map_paint.rs"]
mod paint;
#[path = "map_world.rs"]
mod world;

use paint::{Shape, paint, uses};
use world::*;

const STAR: &str = r#"<svg viewBox="0 0 14 14"><path d="M7 1L8.8 5.2L13 5.6L9.8 8.4L10.8 12.8L7 10.5L3.2 12.8L4.2 8.4L1 5.6L5.2 5.2Z" fill="currentColor"/></svg>"#;
const WING: &str = r#"<svg viewBox="0 0 14 14"><path d="M1 10C4 4.5 8 3 13 3C10.5 5 9.5 7.5 7.5 10C6.5 8 4 8 1 10Z" fill="currentColor"/></svg>"#;
const ARCH: &str = r#"<svg viewBox="0 0 14 14"><path d="M2 13L2 6.5A5 5 0 0 1 12 6.5L12 13L9 13L9 7.5A2 2 0 0 0 5 7.5L5 13Z" fill="currentColor"/></svg>"#;
const HOUSE: &str = r#"<svg viewBox="0 0 14 14"><path d="M1 7L7 1.5L13 7L11.5 7L11.5 12.5L2.5 12.5L2.5 7Z" fill="currentColor"/></svg>"#;
const BAG: &str = r#"<svg viewBox="0 0 14 14"><path d="M3 5.5L11 5.5L12.5 12.5L1.5 12.5Z" fill="currentColor"/><path d="M5 5.5L5 4A2 2 0 0 1 9 4L9 5.5" fill="none" stroke="currentColor" stroke-width="1.4"/></svg>"#;
const STONE: &str =
    r#"<svg viewBox="0 0 14 14"><path d="M3.5 13L3.5 5.5A3.5 3.5 0 0 1 10.5 5.5L10.5 13Z" fill="currentColor"/></svg>"#;
const ARROW: &str = r#"<svg class="arrow" viewBox="0 0 20 24"><path d="M10 1L19 22L10 17L1 22Z" fill="oklch(97% 0.03 90)" stroke="oklch(25% 0.04 60)" stroke-width="1.6" stroke-linejoin="round"/></svg>"#;

/// A marker of the map: where it is, and the zone it shows in alone, if it's shown only there.
struct Pin {
    node: Option<NodeId>,
    at: [f32; 2],
    only: Option<usize>,
}

/// Where each marker is, and the zone it shows in alone, if it's shown only there.
type Places = Vec<([f32; 2], Option<usize>)>;

/// The markers as markup, each with its id `pin-{index}`, and where each is.
fn markers(shapes: &[Shape]) -> (String, Places) {
    let mut html = String::new();
    let mut pins = Vec::new();
    let mut add = |html: &mut String, at: [f32; 2], only: Option<usize>, class: &str, inner: &str| {
        let _ = write!(
            html,
            r#"<div class="pin {class}" id="pin-{}">{inner}</div>"#,
            pins.len()
        );
        pins.push((at, only));
    };
    for zone in &ZONES {
        let (class, _, _) = difficulty(zone.levels.0, zone.levels.1);
        let lost = if zone.explored == 0 { " lost" } else { "" };
        let inner = format!(
            r#"<div class="zl {class}{lost}"><b>{}</b><small>{}–{}</small></div>"#,
            zone.name.to_uppercase(),
            zone.levels.0,
            zone.levels.1
        );
        add(&mut html, zone.label, None, "c", &inner);
    }
    for (k, spot) in SPOTS.iter().enumerate() {
        let (class, icon) = match spot.kind {
            Kind::Area => {
                let inner = format!(r#"<div class="sub">{}</div>"#, spot.name.to_uppercase());
                add(&mut html, spot.at, Some(spot.zone), "z", &inner);
                continue;
            }
            Kind::Inn => ("inn", HOUSE),
            Kind::Vendor => ("vendor", BAG),
            Kind::Grave => ("grave", STONE),
            Kind::Giver => ("giver", "!"),
        };
        let what = match spot.kind {
            Kind::Inn => "INN",
            Kind::Vendor => "VENDOR",
            Kind::Grave => "GRAVEYARD",
            _ => "QUEST",
        };
        let inner = format!(
            r#"<div class="i" id="spot-{k}">{icon}</div><div class="tip"><small>{what}</small><b>{}</b><p>{}</p></div>"#,
            spot.name, spot.note
        );
        add(&mut html, spot.at, Some(spot.zone), &format!("z {class}"), &inner);
    }
    for town in &TOWNS {
        let zone = &ZONES[town.zone];
        if town.capital {
            let inner = format!(
                r#"<div class="i">{STAR}</div><div class="town">{}</div><div class="tip"><small>CAPITAL · {}</small><b>{}</b><p>Seat of the Wardens: bank, trainers, auction house and the portal hall.</p></div>"#,
                town.name.to_uppercase(),
                zone.name.to_uppercase(),
                town.name
            );
            add(&mut html, town.at, None, "capital", &inner);
        } else if zone.explored > 0 {
            let inner = format!(r#"<div class="i"></div><div class="town">{}</div>"#, town.name);
            add(&mut html, town.at, Some(town.zone), "z village", &inner);
        }
        if let Some(found) = town.flight {
            let (class, note) = if found {
                ("flight", "Flight master: fly to any route you've found.")
            } else {
                ("flight unknown", "Not found yet: travel there to open this route.")
            };
            let inner = format!(
                r#"<div class="i">{WING}</div><div class="tip"><small>FLIGHT · {}</small><b>{}</b><p>{note}</p></div>"#,
                zone.name.to_uppercase(),
                town.name
            );
            let at = town.at;
            add(
                &mut html,
                [at[0] + FLIGHT_OFFSET[0], at[1] + FLIGHT_OFFSET[1]],
                None,
                class,
                &inner,
            );
        }
    }
    for d in &DUNGEONS {
        let (class, _, _) = difficulty(d.levels.0, d.levels.1);
        let (kind, size) = if d.raid {
            ("dungeon raid", "RAID · 20 PLAYERS")
        } else {
            ("dungeon", "DUNGEON · 5 PLAYERS")
        };
        let inner = format!(
            r#"<div class="i">{ARCH}</div><div class="tip {class}"><small>{size}</small><b>{}</b><p>{}</p><em>Levels {}–{}</em></div>"#,
            d.name, d.note, d.levels.0, d.levels.1
        );
        add(&mut html, d.at, None, kind, &inner);
    }
    for (name, class, at, color) in PARTY {
        let place = shapes
            .iter()
            .position(|s| s.contains(at))
            .map_or("At sea", |k| ZONES[k].name);
        let inner = format!(
            r#"<div class="i"></div><div class="tip"><small>PARTY · LEVEL {LEVEL} {}</small><b>{name}</b><p>{place}</p></div>"#,
            class.to_uppercase()
        );
        add(&mut html, at, None, &format!(r#"party" style="--p: {color}"#), &inner);
    }
    add(
        &mut html,
        PLAYER,
        None,
        "you",
        &format!(r#"<div class="look"><div class="cone"></div>{ARROW}</div>"#),
    );
    (html, pins)
}

/// Where zone `zone` is on the map, or all of them are.
fn land(shapes: &[Shape], zone: Option<usize>) -> [f32; 4] {
    if let Some(k) = zone {
        return shapes[k].bounds;
    }
    shapes.iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, s| {
        [
            b[0].min(s.bounds[0]),
            b[1].min(s.bounds[1]),
            b[2].max(s.bounds[2]),
            b[3].max(s.bounds[3]),
        ]
    })
}

/// [`land`] of the map as it's painted, for a test to look where it's drawn.
#[cfg(test)]
#[allow(dead_code)]
pub(crate) fn painted_land(zone: Option<usize>) -> [f32; 4] {
    let uses = uses();
    let shapes: Vec<Shape> = ZONES.iter().map(|z| Shape::of(z, &uses)).collect();
    land(&shapes, zone)
}

/// How the map is placed: moved by `x`, `y` and zoomed by `z` about its corner.
#[derive(Clone, Copy, PartialEq, Debug)]
struct View {
    x: f32,
    y: f32,
    z: f32,
}

/// Where the window has room for the map, clear of the header, the quest log and the footer.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Room {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    /// How wide the markers' tips are there, from the marker.
    tip: f32,
}

struct Press {
    x: f32,
    y: f32,
    on_map: bool,
    /// The zone pressed on.
    zone: Option<usize>,
    moved: bool,
}

pub struct MapDemo {
    screen: Option<NodeId>,
    map: Option<NodeId>,
    card: Option<NodeId>,
    card_text: [Option<NodeId>; 6],
    title: [Option<NodeId>; 4],
    cursor_at: Option<NodeId>,
    you_at: Option<NodeId>,
    /// The quest log's panel, which the map fits beside or above, and the header, which it fits below.
    log: Option<NodeId>,
    head: Option<NodeId>,
    back: Option<NodeId>,
    /// Each zone's ground, which the pointer picks it by.
    land: Vec<Option<NodeId>>,
    hot: Vec<Option<NodeId>>,
    shade: Vec<Option<NodeId>>,
    areas: Vec<Option<NodeId>>,
    quests: Vec<Option<NodeId>>,
    pins: Vec<Pin>,
    shapes: Vec<Shape>,
    events: EventCursor,
    /// The zone the map is in, if it's in one.
    zone: Option<usize>,
    /// The zone under the pointer, and the quest whose row it's on.
    hovered: Option<usize>,
    lit: Option<usize>,
    view: Option<View>,
    shown: Option<View>,
    /// The window's size the view was last fitted to.
    fitted: Option<(f32, f32)>,
    /// The view and the room the markers' tips were last turned for.
    turned: Option<(View, Room)>,
    press: Option<Press>,
    wheel: f32,
    last: f64,
}

impl MapDemo {
    pub fn new(doc: &mut Document) -> MapDemo {
        doc.set_event_log(true);
        let uses = uses();
        let shapes: Vec<Shape> = ZONES.iter().map(|z| Shape::of(z, &uses)).collect();
        let id = |doc: &Document, s: &str| doc.element_by_id(s);
        if let Some(art) = id(doc, "art") {
            let _ = doc.insert_html(art, None, &paint(&shapes, &uses));
        }
        let (html, at) = markers(&shapes);
        if let Some(pins) = id(doc, "pins") {
            let _ = doc.insert_html(pins, None, &html);
        }
        if let Some(log) = id(doc, "log") {
            let mut rows = String::new();
            for (k, q) in QUESTS.iter().enumerate() {
                let (class, _, _) = difficulty(q.level, q.level);
                let _ = write!(
                    rows,
                    r#"<button class="quest {class}" id="q-{k}"><i>{}</i><span><b>{}</b><small>{}</small><em>{}: {}/{}</em><div class="bar"><div style="width: {}%"></div></div></span></button>"#,
                    q.level,
                    q.title,
                    ZONES[q.zone].name.to_uppercase(),
                    q.goal,
                    q.done,
                    q.need,
                    q.done * 100 / q.need
                );
            }
            let _ = doc.insert_html(log, None, &rows);
        }
        let explored = ZONES.iter().map(|z| z.explored).sum::<u32>() / ZONES.len() as u32;
        if let Some(n) = id(doc, "explored") {
            doc.set_text(n, &format!("{explored}%"));
        }
        if let Some(n) = id(doc, "explored-bar") {
            let _ = doc.set_style(n, "width", Some(&format!("{explored}%")));
        }
        if let Some(n) = id(doc, "log-count") {
            doc.set_text(n, &format!("{} / 25", QUESTS.len()));
        }
        let mut demo = MapDemo {
            screen: id(doc, "screen"),
            map: id(doc, "map"),
            card: id(doc, "card"),
            card_text: [
                "card-side",
                "card-name",
                "card-levels",
                "card-explored",
                "card-quests",
                "card-dungeon",
            ]
            .map(|s| id(doc, s)),
            title: ["title", "where", "side", "crumb"].map(|s| id(doc, s)),
            cursor_at: id(doc, "cursor-at"),
            you_at: id(doc, "you-at"),
            log: id(doc, "quest-log"),
            head: id(doc, "head"),
            back: id(doc, "back"),
            land: (0..ZONES.len()).map(|k| id(doc, &format!("land-{k}"))).collect(),
            hot: (0..ZONES.len()).map(|k| id(doc, &format!("hot-{k}"))).collect(),
            shade: (0..ZONES.len()).map(|k| id(doc, &format!("shade-{k}"))).collect(),
            areas: (0..QUESTS.len()).map(|k| id(doc, &format!("qa-{k}"))).collect(),
            quests: (0..QUESTS.len()).map(|k| id(doc, &format!("q-{k}"))).collect(),
            pins: at
                .into_iter()
                .enumerate()
                .map(|(k, (at, only))| Pin {
                    node: id(doc, &format!("pin-{k}")),
                    at,
                    only,
                })
                .collect(),
            shapes,
            events: EventCursor::default(),
            zone: None,
            hovered: None,
            lit: None,
            view: None,
            shown: None,
            fitted: None,
            turned: None,
            press: None,
            wheel: 0.0,
            last: 0.0,
        };
        demo.open(doc, None);
        demo
    }

    /// The zone whose ground is `n`: what the pointer is over, hit where its outline is drawn.
    fn zone_of(&self, n: Option<NodeId>) -> Option<usize> {
        n.and_then(|n| self.land.iter().position(|l| *l == Some(n)))
    }

    /// The point of the map under page point (`x`, `y`), as the map is shown now.
    fn on_map(&self, x: f32, y: f32) -> Option<[f32; 2]> {
        let v = self.shown?;
        Some([(x - v.x) / v.z, (y - v.y) / v.z])
    }

    /// Whether node `n` is the map or in it.
    fn in_map(&self, doc: &Document, n: NodeId) -> bool {
        self.map
            .is_some_and(|m| n == m || doc.tree().ancestors(n).any(|a| a == m))
    }

    /// The room for the map in a window `w` by `h`.
    fn room(&self, doc: &Document, w: f32, h: f32) -> Room {
        let rect = |n: Option<NodeId>| n.and_then(|n| doc.element_rect(n));
        let head = rect(self.head).map_or(84.0, |r| r.y + r.h);
        let beside = |right: f32| Room {
            x: 40.0,
            y: head.min(84.0),
            w: (right - 56.0).max(100.0),
            h: (h - head.min(84.0) - 44.0).max(100.0),
            tip: 246.0,
        };
        let above = |bottom: f32| Room {
            x: 10.0,
            y: head + 10.0,
            w: (w - 20.0).max(100.0),
            h: (bottom - head - 20.0).max(100.0),
            tip: 186.0,
        };
        match rect(self.log) {
            // A log that starts in the window's left half goes across it, with the map above.
            Some(log) if log.x < w / 2.0 && log.w > w / 2.0 => above(log.y),
            Some(log) => beside(log.x),
            // The page doesn't show it: for a zone with no quests, on a phone.
            None if w < h => above(h - 38.0),
            None => beside(w),
        }
    }

    /// The view that fits the open zone, or the continent, in `room`.
    fn fit(&self, room: Room) -> View {
        let b = match self.zone {
            Some(k) => {
                let [x0, y0, x1, y1] = land(&self.shapes, Some(k));
                [x0 - 26.0, y0 - 26.0, x1 + 26.0, y1 + 26.0]
            }
            None => land(&self.shapes, None),
        };
        let (bw, bh) = (b[2] - b[0], b[3] - b[1]);
        let z = (room.w / bw).min(room.h / bh).min(DEEPEST);
        View {
            x: room.x + (room.w - bw * z) / 2.0 - b[0] * z,
            y: room.y + (room.h - bh * z) / 2.0 - b[1] * z,
            z,
        }
    }

    /// Turns the markers' tips to the side of theirs with room for them once the map is at `view`.
    fn turn(&mut self, doc: &mut Document, view: View, room: Room) {
        if self.turned.replace((view, room)) == Some((view, room)) {
            return;
        }
        for pin in &self.pins {
            if let Some(n) = pin.node {
                let x = pin.at[0] * view.z + view.x;
                let right = room.x + room.w;
                doc.set_class(n, "left", x + room.tip > right && (x > room.tip || x > right / 2.0));
            }
        }
    }

    /// Opens zone `zone`, or the continent: the header, the shades, the markers and the quest areas follow.
    fn open(&mut self, doc: &mut Document, zone: Option<usize>) {
        self.zone = zone;
        if let Some(n) = self.screen {
            doc.set_class(n, "zoned", zone.is_some());
        }
        for (k, n) in self.shade.iter().enumerate() {
            if let Some(n) = *n {
                doc.set_class(n, "on", zone.is_some_and(|z| z != k));
            }
        }
        for (k, n) in self.areas.iter().enumerate() {
            if let Some(n) = *n {
                doc.set_class(n, "here", zone == Some(QUESTS[k].zone));
            }
        }
        for (k, n) in self.quests.iter().enumerate() {
            if let Some(n) = *n {
                doc.set_class(n, "here", zone == Some(QUESTS[k].zone));
            }
        }
        for pin in &self.pins {
            if let (Some(n), Some(only)) = (pin.node, pin.only) {
                doc.set_class(n, "here", zone == Some(only));
            }
        }
        let [title, place, side, crumb] = self.title;
        let (name, line, rule, class) = match zone {
            Some(k) => {
                let z = &ZONES[k];
                let (class, word, _) = difficulty(z.levels.0, z.levels.1);
                (
                    z.name,
                    format!("Levels {}–{} · {word}", z.levels.0, z.levels.1),
                    z.side,
                    class,
                )
            }
            None => (
                "Aldermere",
                "The continent".to_string(),
                "Chapter II: The Long Winter",
                "",
            ),
        };
        let texts = [
            (title, name.to_uppercase()),
            (place, line),
            (side, rule.to_string()),
            (crumb, name.to_uppercase()),
        ];
        for (n, text) in texts {
            if let Some(n) = n {
                doc.set_text(n, &text);
            }
        }
        if let Some(n) = place {
            for c in ["trivial", "easy", "even", "hard", "deadly"] {
                doc.set_class(n, c, c == class);
            }
        }
        if let Some(n) = self.you_at {
            // In a zone, the player's coordinates are the zone's, and only in it.
            let here = self.zone.is_none_or(|k| self.shapes[k].contains(PLAYER));
            let text = if here { self.coords(PLAYER) } else { "—".to_string() };
            doc.set_text(n, &text);
        }
    }

    /// Point `p` in the coordinates the map shows: 0 to 100 across the open zone, or the continent.
    fn coords(&self, p: [f32; 2]) -> String {
        let [x0, y0, x1, y1] = match self.zone {
            Some(k) => self.shapes[k].bounds,
            None => [0.0, 0.0, SIZE[0], SIZE[1]],
        };
        let (u, v) = ((p[0] - x0) / (x1 - x0) * 100.0, (p[1] - y0) / (y1 - y0) * 100.0);
        format!("{u:.1}, {v:.1}")
    }

    fn input(&mut self, doc: &mut Document) {
        let events = self.events.read(doc).to_vec();
        for e in events {
            if e.user != User::FIRST {
                continue;
            }
            match e.kind {
                EventKind::Press { x, y } => {
                    let on_map = self.in_map(doc, e.node);
                    self.press = Some(Press {
                        x,
                        y,
                        on_map,
                        zone: self.zone_of(Some(e.node)),
                        moved: false,
                    });
                }
                EventKind::Drag { x, y } => {
                    if let Some(p) = &mut self.press {
                        p.moved |= (x - p.x).hypot(y - p.y) > SLOP;
                    }
                }
                EventKind::Release => {
                    let Some(p) = self.press.take() else { continue };
                    if !p.on_map || p.moved {
                        continue;
                    }
                    match (self.zone, p.zone) {
                        (_, Some(k)) if self.zone != Some(k) => self.open(doc, Some(k)),
                        (Some(_), None) => self.open(doc, None),
                        _ => {}
                    }
                }
                EventKind::Wheel { dy, .. } => {
                    self.wheel += dy;
                    if self.wheel <= -NOTCH {
                        self.wheel = 0.0;
                        if self.zone.is_none()
                            && let Some(k) = self.zone_of(Some(e.node))
                        {
                            self.open(doc, Some(k));
                        }
                    } else if self.wheel >= NOTCH {
                        self.wheel = 0.0;
                        if self.zone.is_some() {
                            self.open(doc, None);
                        }
                    }
                }
                EventKind::ContextMenu { .. } => {
                    if self.zone.is_some() {
                        self.open(doc, None);
                    }
                }
                EventKind::Activated => {
                    if Some(e.node) == self.back {
                        self.open(doc, None);
                    } else if let Some(k) = self.quests.iter().position(|n| *n == Some(e.node)) {
                        self.open(doc, Some(QUESTS[k].zone));
                    }
                }
                _ => {}
            }
        }
    }

    /// The zone under the pointer lights up with its card beside the pointer; the quest row under it lights its
    /// area; the cursor's coordinates follow it.
    fn hover(&mut self, doc: &mut Document, w: f32, h: f32) {
        let pointer = doc.pointer(User::FIRST);
        let over = doc.hovered(User::FIRST);
        let on_map = over.is_some_and(|n| self.in_map(doc, n));
        let at = pointer
            .filter(|_| on_map)
            .and_then(|p| Some((p.x, p.y, self.on_map(p.x, p.y)?)));
        let zone = self
            .zone_of(over.filter(|_| at.is_some()))
            .filter(|k| Some(*k) != self.zone);
        if zone != self.hovered {
            for k in [self.hovered, zone].into_iter().flatten() {
                if let Some(n) = self.hot[k] {
                    doc.set_class(n, "on", Some(k) == zone);
                }
            }
            self.hovered = zone;
            if let Some(k) = zone {
                self.card(doc, k);
            }
            if let Some(n) = self.card {
                doc.set_class(n, "on", zone.is_some());
            }
        }
        if let (Some(n), Some((x, y, _)), Some(_)) = (self.card, at, zone) {
            let (cw, ch) = (260.0, 170.0);
            let (cx, cy) = if x + 24.0 + cw <= w {
                (x + 24.0, y + 18.0)
            } else if x - 24.0 - cw >= 0.0 {
                (x - 24.0 - cw, y + 18.0)
            } else {
                // No room beside it, on a phone: above the finger, or below it.
                let above = y - 40.0 - ch;
                ((w - cw) / 2.0, if above >= 10.0 { above } else { y + 40.0 })
            };
            let cy = cy.min(h - ch - 50.0).max(10.0);
            doc.set_translate(n, Some((cx, cy)));
        }
        if let Some(n) = self.cursor_at {
            let text = at.map_or_else(|| "—".to_string(), |(_, _, p)| self.coords(p));
            doc.set_text(n, &text);
        }
        let row = over.and_then(|n| {
            self.quests
                .iter()
                .position(|q| q.is_some_and(|q| n == q || doc.tree().ancestors(n).any(|a| a == q)))
        });
        if row != self.lit {
            for k in [self.lit, row].into_iter().flatten() {
                if let Some(n) = self.areas[k] {
                    doc.set_class(n, "lit", Some(k) == row);
                }
            }
            self.lit = row;
        }
    }

    /// Fills the card with zone `k`'s name, levels and what the player has there.
    fn card(&self, doc: &mut Document, k: usize) {
        let z = &ZONES[k];
        let (class, word, _) = difficulty(z.levels.0, z.levels.1);
        let quests = QUESTS.iter().filter(|q| q.zone == k).count();
        let dungeon = DUNGEONS.iter().find(|d| d.zone == k).map_or("None".to_string(), |d| {
            format!("{} ({}–{})", d.name, d.levels.0, d.levels.1)
        });
        let explored = if z.explored == 0 {
            "Undiscovered".to_string()
        } else {
            format!("{}%", z.explored)
        };
        let texts = [
            z.side.to_uppercase(),
            z.name.to_string(),
            format!("Levels {}–{} · {word}", z.levels.0, z.levels.1),
            explored,
            quests.to_string(),
            dungeon,
        ];
        for (n, text) in self.card_text.iter().zip(texts) {
            if let Some(n) = *n {
                doc.set_text(n, &text);
            }
        }
        if let Some(n) = self.card_text[2] {
            for c in ["trivial", "easy", "even", "hard", "deadly"] {
                doc.set_class(n, c, c == class);
            }
        }
        if let Some(n) = doc.element_by_id("card-bar") {
            let _ = doc.set_style(n, "width", Some(&format!("{}%", z.explored)));
        }
    }
}

impl crate::samples::App for MapDemo {
    fn frame(&mut self, doc: &mut Document, time: f64) {
        let dt = (time - self.last).clamp(0.0, 0.1) as f32;
        self.last = time;
        self.input(doc);
        // Placed once the page is laid out: fitted to a guess first, it would ease from there to where it fits.
        let Some(screen) = self.screen.and_then(|n| doc.element_rect(n)) else {
            return;
        };
        let (w, h) = (screen.w, screen.h);
        let room = self.room(doc, w, h);
        let goal = self.fit(room);
        self.turn(doc, goal, room);
        // The map eases toward its view; a new window size snaps it there.
        let resized = self.fitted.replace((w, h)).is_some_and(|was| was != (w, h));
        let k = 1.0 - (-dt * 7.0).exp();
        let now = match self.view {
            Some(v) if !resized && dt > 0.0 => {
                let ease = |a: f32, b: f32| a + (b - a) * k;
                let v = View {
                    x: ease(v.x, goal.x),
                    y: ease(v.y, goal.y),
                    z: ease(v.z, goal.z),
                };
                if (v.x - goal.x).abs() < 0.2 && (v.y - goal.y).abs() < 0.2 && (v.z - goal.z).abs() < 0.0005 {
                    goal
                } else {
                    v
                }
            }
            Some(v) if !resized => v,
            _ => goal,
        };
        self.view = Some(now);
        if self.shown != Some(now) {
            if let Some(map) = self.map {
                let style = format!(
                    "transform: translate({:.2}px, {:.2}px) scale({:.4})",
                    now.x, now.y, now.z
                );
                doc.set_attr(map, "style", Some(&style));
                doc.set_class(map, "near", goal.z > NEAR);
            }
            for pin in &self.pins {
                if let Some(n) = pin.node {
                    doc.set_translate(n, Some((pin.at[0] * now.z + now.x, pin.at[1] * now.z + now.y)));
                }
            }
            self.shown = Some(now);
        }
        self.hover(doc, w, h);
    }
}
