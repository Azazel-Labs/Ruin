//! The names and icons pinned to the map, and the legend's lists of them. Each is an element of the page; which show
//! depends on how far off the map is seen from, and those that show make room for each other
//! ([`Document::rank_pin3d`]).

use ruin::document::Document;
use ruin::dom::NodeId;

use super::land::{P, dist};
use super::nav::{Route, spoken};
use super::places::{PLACES, REGIONS, SORTS};
use super::plan::{CITY, Kind, QUARTERS};
use super::regions::climate;
use super::tiles::World;
use super::view::Look;

/// Something pinned: from how near and how far off it shows, and how it ranks among the others.
struct Label {
    node: NodeId,
    at: P,
    shows: [f32; 2],
    rank: i32,
    room: f32,
    /// How high over the ground it stands, once the ground has risen.
    up: f32,
    /// Which part of it is on its point: 0.5 its middle, less than 0 a point over it.
    top: f32,
    /// The kind of place it's an icon for.
    sort: Option<usize>,
    /// Whether it was shown last.
    shown: Option<bool>,
}

/// A row of the legend: its element, its two buttons.
struct Row {
    row: NodeId,
    pick: NodeId,
    eye: NodeId,
    on: bool,
}

pub struct Labels {
    pins: Vec<Label>,
    /// The icons, a place each.
    icons: Vec<NodeId>,
    rows: Vec<Row>,
    list: Option<NodeId>,
    /// The kind whose places are listed, and the list's buttons with the place of each.
    open: Option<usize>,
    listed: Vec<(NodeId, usize)>,
    picked: Option<usize>,
}

/// The place nearest to `p`, and how far off it is.
pub fn nearest(p: P) -> Option<(usize, f32)> {
    (0..PLACES.len())
        .map(|k| (k, dist(PLACES[k].at, p)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// The district `at` is in, or else the nearest stretch of country or water.
pub fn district(world: &World, at: P) -> &'static str {
    if let Some(q) = world.quarter_at(at) {
        return QUARTERS[q].name;
    }
    // The marsh's channels are the marsh's.
    let sea = world.land.shore(at) < 0.0 && climate(at).fen < 0.5;
    (REGIONS.iter())
        .filter(|r| r.2 != "city-name" && r.2.starts_with("water") == sea)
        .min_by(|a, b| dist(a.1, at).total_cmp(&dist(b.1, at)))
        .map_or("Saltmere", |r| r.0)
}

/// What kind of ground `at` is.
pub fn ground(world: &World, at: P) -> &'static str {
    let h = world.land.height(at);
    match world.quarter_at(at) {
        Some(q) if q >= CITY => "Town",
        Some(q) if QUARTERS[q].kind == Kind::Park => "City park",
        Some(_) => "City of Saltmere",
        None if world.land.shore(at) < 0.0 && climate(at).fen < 0.5 => "Open water",
        None => climate(at).name(h),
    }
}

/// Near `at`, a point for a district's name that isn't on top of a place's icon.
fn clear_of_places(at: P) -> P {
    // A name is wide and low, so it's what's beside it that counts.
    let room = |p: P| {
        (PLACES.iter())
            .map(|k| ((k.at[0] - p[0]) * 0.4).hypot(k.at[1] - p[1]))
            .fold(9.0, f32::min)
    };
    let away = [0.0, 6.0, -6.0, 11.0, -11.0, 16.0, -16.0].map(|z| [at[0], at[1] + z]);
    let most = away.into_iter().map(room).fold(0.0, f32::max);
    away.into_iter().find(|&p| room(p) > most - 1.0).unwrap_or(at)
}

fn escaped(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;")
}

/// Fills in the list of the route's turns: the first few, and the last.
pub fn steps(doc: &mut Document, route: &Route) {
    let Some(list) = doc.element_by_id("steps") else { return };
    clear(doc, list);
    let (n, most) = (route.turns.len(), 6);
    let mut html = String::new();
    let mut last = 0.0;
    for (k, t) in route.turns.iter().enumerate() {
        if n > most && (most - 1..n - 1).contains(&k) {
            if k == most - 1 {
                html += &format!(
                    "<li><i class=\"turn ahead\"></i><span>{} more turns</span></li>",
                    n - most
                );
            }
            last = t.at;
            continue;
        }
        html += &format!(
            "<li><i class=\"turn {}\"></i><span>{} {}</span><em>{}</em></li>",
            t.what.class(),
            t.what.words(),
            escaped(&t.onto),
            spoken(t.at - last)
        );
        last = t.at;
    }
    let _ = doc.insert_html(list, None, &html);
}

/// Takes all of `node`'s children away.
fn clear(doc: &mut Document, node: NodeId) {
    let old: Vec<NodeId> = doc.tree().children(node).collect();
    for n in old {
        let _ = doc.remove(n);
    }
}

impl Labels {
    /// Puts the names and icons on `map`, and the legend's rows on the page.
    pub fn new(doc: &mut Document, map: Option<NodeId>, world: &World, car: P) -> Labels {
        let mut labels = Labels {
            pins: Vec::new(),
            icons: Vec::new(),
            rows: Vec::new(),
            list: doc.element_by_id("places"),
            open: None,
            listed: Vec::new(),
            picked: None,
        };
        let Some(map) = map else { return labels };
        let mut add = |doc: &mut Document, html: String, at: P, shows: [f32; 2], rank: i32, room: f32| {
            let made = doc.insert_html(map, None, &html).unwrap_or_default();
            if let Some(&node) = made.first() {
                labels.pins.push(Label {
                    node,
                    at,
                    shows,
                    rank,
                    room,
                    up: 0.0,
                    top: 0.5,
                    sort: None,
                    shown: None,
                });
            }
        };
        for (name, at, class) in REGIONS {
            let (shows, rank) = match class {
                "city-name" => ([760.0, 9e3], 900),
                "region" => ([260.0, 2600.0], 40),
                "water small" => ([0.0, 900.0], 42),
                _ => ([0.0, 9e3], 41),
            };
            add(
                doc,
                format!("<span class=\"name {class}\">{name}</span>"),
                at,
                shows,
                rank,
                6.0,
            );
        }
        for (i, q) in QUARTERS.iter().enumerate() {
            let (class, shows, rank) = if i < CITY {
                ("quarter", [90.0, 760.0], 60)
            } else {
                ("town", [70.0, 2600.0], 62 + (q.reach > 20.0) as i32)
            };
            let at = if i < CITY { clear_of_places(q.at) } else { q.at };
            add(
                doc,
                format!("<span class=\"name {class}\">{}</span>", q.name),
                at,
                shows,
                rank,
                4.0,
            );
        }
        for (k, p) in PLACES.iter().enumerate() {
            let sort = &SORTS[p.sort];
            let name = escaped(p.name);
            let html = format!(
                "<button class=\"blip {}\" id=\"place-{k}\" tabindex=\"-1\" title=\"{name}\" aria-label=\"{name}\"><i></i></button>",
                sort.class
            );
            // Icons rank over names: a name can go anywhere, a place is where it is.
            add(doc, html, p.at, [0.0, sort.far], 200 - p.sort as i32 * 10, -3.0);
        }
        let first = labels.pins.len().saturating_sub(PLACES.len());
        for (label, p) in labels.pins[first..].iter_mut().zip(&PLACES) {
            label.sort = Some(p.sort);
            // One on a bridge stands on its deck.
            let deck = (world.roads.spans.iter().flat_map(|s| &s.points))
                .filter(|b| dist([b[0], b[2]], p.at) < 3.0)
                .map(|b| b[1] - world.land.height(p.at).max(0.0))
                .fold(0.0, f32::max);
            label.up = 1.2 + deck;
            labels.icons.push(label.node);
        }
        // A town's name is under it, clear of the icon of what's in its middle.
        for (label, _) in labels.pins[REGIONS.len()..first].iter_mut().zip(&QUARTERS).skip(CITY) {
            label.top = -0.7;
        }
        // The legend, a row a kind, with how many there are.
        let Some(sorts) = doc.element_by_id("sorts") else {
            return labels;
        };
        for (k, s) in SORTS.iter().enumerate() {
            let count = PLACES.iter().filter(|p| p.sort == k).count();
            let html = format!(
                "<div class=\"sort {}\"><button class=\"pick\" id=\"sort-{k}\"><s><i></i></s><span>{}</span><em>{count}</em></button>\
                 <button class=\"eye\" id=\"eye-{k}\" aria-label=\"Show or hide {}\"><i></i></button></div>",
                s.class, s.name, s.name
            );
            let made = doc.insert_html(sorts, None, &html).unwrap_or_default();
            let Some(&row) = made.first() else { continue };
            let buttons: Vec<NodeId> = doc
                .tree()
                .children(row)
                .filter(|&n| doc.tree().element(n).is_some())
                .collect();
            if let [pick, eye] = buttons[..] {
                labels.rows.push(Row {
                    row,
                    pick,
                    eye,
                    on: true,
                });
            }
        }
        let _ = car;
        labels
    }

    /// The place `node` is the icon of, or is listed for.
    pub fn place(&self, node: NodeId) -> Option<usize> {
        (self.icons.iter().position(|&n| n == node)).or_else(|| self.listed.iter().find(|l| l.0 == node).map(|l| l.1))
    }

    /// Whether `node` is in the list.
    pub fn listed(&self, node: NodeId) -> bool {
        self.listed.iter().any(|l| l.0 == node)
    }

    /// Does what pressing `node` does in the legend. Whether it's part of it.
    pub fn activated(&mut self, doc: &mut Document, node: NodeId, car: P) -> bool {
        if let Some(k) = self.rows.iter().position(|r| r.eye == node) {
            let row = &mut self.rows[k];
            row.on = !row.on;
            doc.set_class(row.row, "off", !row.on);
            return true;
        }
        let Some(k) = self.rows.iter().position(|r| r.pick == node) else {
            return false;
        };
        self.open = if self.open == Some(k) { None } else { Some(k) };
        for (i, r) in self.rows.iter().enumerate() {
            doc.set_class(r.row, "open", self.open == Some(i));
        }
        self.fill(doc, car);
        true
    }

    /// Lists the open kind's places, the nearest to the car first.
    fn fill(&mut self, doc: &mut Document, car: P) {
        self.listed.clear();
        let Some(list) = self.list else { return };
        clear(doc, list);
        doc.set_class(list, "on", self.open.is_some());
        let Some(open) = self.open else { return };
        let mut places: Vec<usize> = (0..PLACES.len()).filter(|&k| PLACES[k].sort == open).collect();
        places.sort_by(|&a, &b| dist(PLACES[a].at, car).total_cmp(&dist(PLACES[b].at, car)));
        for k in places {
            let p = &PLACES[k];
            let html = format!(
                "<button id=\"listed-{k}\"{}>{}<span>{}</span></button>",
                if self.picked == Some(k) {
                    " class=\"picked\""
                } else {
                    ""
                },
                escaped(p.name),
                spoken(dist(p.at, car))
            );
            if let Some(&n) = doc.insert_html(list, None, &html).unwrap_or_default().first() {
                self.listed.push((n, k));
            }
        }
    }

    /// Marks place `picked` on the map and in the list.
    pub fn pick(&mut self, doc: &mut Document, picked: Option<usize>) {
        self.picked = picked;
        for (k, &n) in self.icons.iter().enumerate() {
            doc.set_class(n, "picked", picked == Some(k));
        }
        for &(n, k) in &self.listed {
            doc.set_class(n, "picked", picked == Some(k));
        }
        for p in &mut self.pins {
            p.shown = None;
        }
    }

    /// Pins them all where they are on the world, risen by `rise`, and shows those that `look` is near enough for.
    pub fn place_all(&mut self, doc: &mut Document, map: NodeId, world: &World, look: &Look, rise: f32, driving: bool) {
        let icon = self.pins.len() - self.icons.len();
        for (i, l) in self.pins.iter_mut().enumerate() {
            let picked = self.picked.is_some_and(|k| i == icon + k);
            let on = l.sort.is_none_or(|s| self.rows.get(s).is_none_or(|r| r.on));
            let near = (l.shows[0]..l.shows[1]).contains(&look.far);
            // Driving, only what's picked is in the way of the road.
            let shown = picked || (on && near && !driving);
            if l.shown != Some(shown) {
                l.shown = Some(shown);
                doc.set_class(l.node, "gone", !shown);
                let rank = if picked { 1000 } else { l.rank };
                doc.rank_pin3d(l.node, shown.then_some(rank), l.room);
            }
            let high = (world.land.height(l.at).max(0.0) + l.up) * rise;
            doc.pin3d(l.node, map, [l.at[0], high, l.at[1]], (0.5, l.top));
        }
    }
}
