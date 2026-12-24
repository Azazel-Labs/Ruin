//! A game's server browser: 250,000 servers in a `VirtualList`, styled by the page's CSS. The list keeps a
//! screenful of rows and reuses them as it scrolls, so a fling through the whole list rewrites a row or two a
//! frame, however long it is. Rows are placed with `Document::set_translate`, and each server's player bar
//! is too, so neither restyles nor lays out anything. Type to search, pick a region, hide full servers, and
//! click a heading to sort by it (again to turn it around): each answers in one pass over the list, and the
//! rows in view are bound again. A few servers' player counts change every frame, as a live browser's would,
//! and only the rows showing them are touched. Click a row to pick it.

use std::fmt::Write as _;

use ruin::{Document, EventCursor, EventKind, NodeId, VirtualList};

const SERVERS: u32 = 250_000;
const REGIONS: [&str; 5] = ["EU", "NA", "ASIA", "OCE", "SA"];
/// Where each region's pings start and how far they spread, in milliseconds, as seen from Europe.
const PINGS: [(u32, u32); 5] = [(12, 40), (88, 60), (180, 90), (260, 70), (190, 80)];
const MODES: [&str; 6] = ["Conquest", "Duel", "Raid", "Siege", "Payload", "Survival"];
const SIZES: [u32; 4] = [16, 32, 64, 100];
const MAPS: [&str; 12] = [
    "Ashen Reach",
    "Gull's Rest",
    "Frostgate",
    "Sunreach",
    "Hollow Pines",
    "Mirefield",
    "Duskport",
    "Thornwall",
    "Highmere",
    "Saltglass",
    "Emberfall",
    "Tidewater",
];
const WORDS: [&str; 16] = [
    "Amber", "Basalt", "Cedar", "Dune", "Ember", "Fjord", "Glacier", "Harbor", "Iron", "Juniper", "Kestrel", "Lumen",
    "Moss", "Nova", "Onyx", "Pine",
];
const PLACES: [&str; 8] = ["Keep", "Hold", "Watch", "Reach", "Haven", "Forge", "Crossing", "Spire"];

/// How tall a row is in a wide window, and in one as narrow as a phone's (`NARROW` pixels at most), as the style
/// sheet has it.
const ROWS: [f32; 2] = [38.0, 54.0];
const NARROW: f32 = 600.0;

/// What a column sorts by.
#[derive(Clone, Copy, PartialEq)]
enum Key {
    Name,
    Mode,
    Map,
    Players,
    Ping,
}

const HEADINGS: [(&str, Key); 5] = [
    ("s-name", Key::Name),
    ("s-mode", Key::Mode),
    ("s-map", Key::Map),
    ("s-players", Key::Players),
    ("s-ping", Key::Ping),
];

struct Server {
    name: String,
    region: u8,
    mode: u8,
    map: u8,
    players: u32,
    size: u32,
    ping: u32,
    locked: bool,
}

/// A well-mixed number for server `i` and `salt`, so the made-up servers look random but are the same every run.
fn mix(i: u32, salt: u32) -> u32 {
    let mut x = i.wrapping_mul(0x9E37_79B9) ^ salt.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^ (x >> 15)
}

fn server(i: u32) -> Server {
    let region = (mix(i, 1) % 5) as u8;
    let size = SIZES[(mix(i, 2) % 4) as usize];
    // Most servers are busy, some full, a few empty.
    let fill = mix(i, 3) % 100;
    let players = if fill < 18 {
        size
    } else if fill < 26 {
        0
    } else {
        size * fill / 100
    };
    let (base, spread) = PINGS[region as usize];
    Server {
        name: format!(
            "[{}] {} {} #{}",
            REGIONS[region as usize],
            WORDS[(mix(i, 4) % 16) as usize],
            PLACES[(mix(i, 5) % 8) as usize],
            1 + mix(i, 6) % 9_999
        ),
        region,
        mode: (mix(i, 7) % 6) as u8,
        map: (mix(i, 8) % 12) as u8,
        players,
        size,
        ping: base + mix(i, 9) % spread,
        locked: mix(i, 10).is_multiple_of(10),
    }
}

/// A number with its thousands grouped: 250,000.
fn grouped(out: &mut String, n: usize) {
    let digits = n.to_string();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
}

/// The browser's markup: the list holds one row, the template the `VirtualList` copies.
const PAGE: &str = r#"<div class="browser">
  <header>
    <h1>FIND A MATCH</h1>
    <span class="online"><i></i><b id="online">1,284,503</b> players online</span>
  </header>
  <div class="tools">
    <input id="search" placeholder="Search servers and maps">
    <div class="regions">
      <button class="region on" id="r-all">All</button><button class="region" id="r-0">EU</button><button class="region" id="r-1">NA</button><button class="region" id="r-2">Asia</button><button class="region" id="r-3">OCE</button><button class="region" id="r-4">SA</button>
    </div>
    <label class="check"><input type="checkbox" id="hide-full"> Hide full</label>
  </div>
  <div class="body">
    <div class="table">
      <div class="head">
        <button id="s-name">Server</button><button id="s-mode">Mode</button><button id="s-map">Map</button><button id="s-players">Players</button><button id="s-ping" class="sorted">Ping</button>
      </div>
      <div class="list" id="list">
        <div class="row"><span class="name"><i class="lock"></i><span>Server</span></span><span class="mode">Mode</span><span class="map">Map</span><span class="players"><span class="bar"><i class="fill"></i></span><span>0/0</span></span><span class="ping"><i class="sig"></i><span>0</span></span></div>
      </div>
      <footer><span id="count">250,000 servers</span><span class="hint">Click a heading to sort, again to turn it around</span></footer>
    </div>
    <aside class="details">
      <div class="art" id="art"><span id="d-mode">Conquest</span></div>
      <h2 id="d-name">Server</h2>
      <p id="d-map">Map</p>
      <div class="facts">
        <div><small>Players</small><b id="d-players">0/0</b></div>
        <div><small>Ping</small><b id="d-ping">0 ms</b></div>
        <div><small>Region</small><b id="d-region">EU</b></div>
      </div>
      <button class="join" id="join">JOIN</button>
    </aside>
  </div>
</div>"#;

const CSS: &str = r#"
body { margin: 0; height: 100vh; font-family: sans-serif; color: oklch(95% 0.01 250);
  background: radial-gradient(ellipse at 80% 0%, oklch(28% 0.06 250), transparent 60%), oklch(14% 0.02 255) }
.browser { height: 100%; display: flex; flex-direction: column; gap: 14px; padding: 20px 24px; box-sizing: border-box }
header { display: flex; align-items: baseline; gap: 18px }
h1 { margin: 0; font-size: 20px; letter-spacing: 5px }
.online { font-size: 13px; color: oklch(72% 0.03 250); font-variant-numeric: tabular-nums }
.online b { color: oklch(85% 0.15 150); margin-right: 4px }
.online i { display: inline-block; width: 8px; height: 8px; margin-right: 8px; border-radius: 50%;
  background: oklch(80% 0.18 150); animation: live 1.6s ease-in-out infinite alternate }
@keyframes live { to { opacity: 0.3 } }
.tools { display: flex; gap: 12px; align-items: center }
input#search { width: 260px; height: 34px; padding: 0 12px; border-radius: 8px; font-size: 13px; color: inherit;
  background: oklch(20% 0.02 255); border: 1px solid oklch(100% 0 0 / 0.12); transition: border-color 150ms }
input#search:hover { border-color: oklch(100% 0 0 / 0.25) }
input#search:focus { border-color: oklch(72% 0.14 240) }
.regions { display: flex; padding: 3px; gap: 2px; border-radius: 9px; background: oklch(20% 0.02 255) }
.region { height: 28px; padding: 0 12px; border: 0; border-radius: 6px; font-size: 12px; color: oklch(72% 0.03 250);
  background: transparent; transition: background-color 150ms, color 150ms }
.region:hover { color: oklch(95% 0.01 250); background: oklch(100% 0 0 / 0.06) }
.region.on { color: oklch(18% 0.03 250); background: oklch(82% 0.12 230) }
.check { display: flex; align-items: center; gap: 8px; font-size: 13px; color: oklch(80% 0.02 250) }
.body { flex: 1; min-height: 0; display: flex; gap: 16px }
.table { flex: 1; min-width: 0; display: flex; flex-direction: column; border-radius: 12px; overflow: hidden;
  background: oklch(18% 0.02 255); border: 1px solid oklch(100% 0 0 / 0.08) }
.head, .row { display: grid; grid-template-columns: minmax(0, 2.4fr) minmax(0, 1fr) minmax(0, 1.2fr) 150px 80px; align-items: center }
.head { padding: 0 8px; border-bottom: 1px solid oklch(100% 0 0 / 0.08) }
.head button { height: 34px; padding: 0 10px; border: 0; justify-content: flex-start; font-size: 11px; letter-spacing: 1.5px;
  font-weight: bold; color: oklch(65% 0.03 250); background: transparent; transition: color 150ms }
.head button:hover { color: oklch(95% 0.01 250) }
.head .sorted { color: oklch(82% 0.12 230) }
.head .sorted::after { content: "▲"; margin-left: 6px; font-size: 9px }
.head .sorted.down::after { content: "▼" }
.list { flex: 1; min-height: 0; overflow-y: auto; padding: 0 8px; scrollbar-width: thin;
  scrollbar-color: oklch(45% 0.04 250) transparent }
.row { height: 38px; padding: 0 0; border-radius: 7px; font-size: 13px; color: oklch(88% 0.01 250);
  transition: background-color 120ms }
.row > span { padding: 0 10px; overflow: hidden; white-space: nowrap; text-overflow: ellipsis }
.row:hover { background: oklch(100% 0 0 / 0.05) }
.row.picked { background: oklch(72% 0.14 240 / 0.22); color: oklch(98% 0.01 250) }
.row.full { color: oklch(60% 0.02 250) }
.name { display: flex; align-items: center; gap: 8px }
.lock { flex: none; width: 10px; height: 8px; margin-top: 3px; border-radius: 2px; background: oklch(80% 0.12 80); visibility: hidden }
.lock::before { content: ""; display: block; width: 6px; height: 5px; margin: -5px 0 0 1px; border: 1.5px solid oklch(80% 0.12 80);
  border-bottom: 0; border-radius: 4px 4px 0 0 }
.row.locked .lock { visibility: visible }
.mode, .map { color: oklch(72% 0.03 250) }
.players { display: flex; align-items: center; gap: 10px; font-variant-numeric: tabular-nums }
.bar { position: relative; flex: none; width: 56px; height: 5px; border-radius: 3px; overflow: hidden; background: oklch(100% 0 0 / 0.08) }
.fill { position: absolute; left: 0; top: 0; width: 56px; height: 5px; border-radius: 3px; background: oklch(78% 0.13 200) }
.row.full .fill { background: oklch(70% 0.15 30) }
.ping { display: flex; align-items: center; gap: 8px; font-variant-numeric: tabular-nums }
.sig { width: 8px; height: 8px; border-radius: 50%; background: oklch(80% 0.18 150) }
.row.ok .sig { background: oklch(82% 0.15 90) }
.row.bad .sig { background: oklch(68% 0.18 25) }
footer { display: flex; justify-content: space-between; padding: 9px 18px; font-size: 12px; color: oklch(65% 0.03 250);
  border-top: 1px solid oklch(100% 0 0 / 0.08); font-variant-numeric: tabular-nums }
.details { width: 250px; flex: none; display: flex; flex-direction: column; gap: 10px; padding: 14px; border-radius: 12px;
  background: oklch(18% 0.02 255); border: 1px solid oklch(100% 0 0 / 0.08) }
.art { height: 120px; border-radius: 9px; display: flex; align-items: flex-end; padding: 10px; font-size: 11px; font-weight: bold;
  letter-spacing: 2px; text-transform: uppercase;
  background: linear-gradient(160deg, var(--a, oklch(45% 0.12 250)), var(--b, oklch(22% 0.06 270))) }
.art.m0 { --a: oklch(55% 0.14 250); --b: oklch(24% 0.07 270) }
.art.m1 { --a: oklch(60% 0.16 20); --b: oklch(24% 0.08 10) }
.art.m2 { --a: oklch(55% 0.16 300); --b: oklch(22% 0.08 290) }
.art.m3 { --a: oklch(62% 0.12 70); --b: oklch(26% 0.06 50) }
.art.m4 { --a: oklch(60% 0.13 170); --b: oklch(24% 0.06 190) }
.art.m5 { --a: oklch(58% 0.1 130); --b: oklch(22% 0.05 150) }
h2 { margin: 4px 0 0; font-size: 16px }
.details p { margin: 0; font-size: 13px; color: oklch(70% 0.03 250) }
.facts { display: grid; grid-template-columns: 1fr 1fr 1fr; gap: 6px; margin-top: 4px }
.facts div { padding: 8px; border-radius: 8px; background: oklch(100% 0 0 / 0.04) }
.facts small { display: block; font-size: 10px; color: oklch(65% 0.03 250) }
.facts b { font-size: 14px; font-variant-numeric: tabular-nums }
.join { width: 100%; margin-top: auto; height: 40px; justify-content: center; border: 0; border-radius: 9px; font-size: 14px; font-weight: bold;
  letter-spacing: 3px; color: oklch(20% 0.04 150); background: oklch(80% 0.17 150); transition: background-color 150ms }
.join:hover { background: oklch(86% 0.17 150) }
@media (min-width: 601px) and (max-width: 820px) { .details, .regions .region:nth-child(n+5) { display: none } }
/* A phone on its side: the list takes the height there is. */
@media (max-height: 480px) {
  .browser { gap: 10px; padding: 10px 12px }
  header, footer, .art { display: none }
}
/* A phone upright: each server has two lines (`ROWS` tall), and the one picked is a bar under the list. */
@media (max-width: 600px) {
  .browser { gap: 10px; padding: 14px 12px }
  header { justify-content: space-between; gap: 8px }
  h1 { font-size: 15px; letter-spacing: 3px; white-space: nowrap }
  .online { font-size: 12px; white-space: nowrap }
  .tools { flex-wrap: wrap; gap: 10px 12px }
  input#search { flex: 1; width: 0; height: 40px }
  .regions { order: 1; width: 100%; box-sizing: border-box }
  .region { flex: 1; height: 34px; padding: 0; justify-content: center }
  .body { flex-direction: column; gap: 10px }
  .table { min-height: 0 }
  .head { display: flex; justify-content: space-between; padding: 0 4px }
  .head button { height: 40px; padding: 0 8px; letter-spacing: 0.5px }
  .list { padding: 0 4px }
  .row { height: 54px; grid-template-columns: auto minmax(0, 1fr) 76px 66px; grid-template-rows: 22px 18px; align-content: center }
  .row > .name { grid-area: 1 / 1 / 2 / 3; padding: 0 0 0 8px; font-size: 14px }
  .name > span { min-width: 0; overflow: hidden; text-overflow: ellipsis }
  .row > .mode { grid-area: 2 / 1; padding: 0 0 0 26px; font-size: 12px }
  .row > .map { grid-area: 2 / 2; padding: 0 0 0 3px; font-size: 12px }
  .map::before { content: "· " }
  .row > .players { grid-area: 1 / 3 / 3 / 4; padding: 0 8px 0 0; flex-direction: column-reverse; align-items: flex-end; gap: 6px }
  .row > .ping { grid-area: 1 / 4 / 3 / 5; padding: 0 0 0 8px }
  .hint, .art, .facts { display: none }
  .details { width: auto; display: grid; grid-template-columns: minmax(0, 1fr) 104px; gap: 2px 12px; padding: 10px 12px }
  h2 { margin: 0; overflow: hidden; white-space: nowrap; text-overflow: ellipsis }
  .join { grid-area: 1 / 2 / 3 / 3; height: 44px; margin: 0 }
}
"#;

pub struct ServersDemo {
    servers: Vec<Server>,
    /// The servers shown, as indices into `servers`: those the filters let through, in the sort's order.
    shown: Vec<u32>,
    list: Option<VirtualList>,
    cursor: EventCursor,
    query: String,
    region: Option<u8>,
    hide_full: bool,
    sort: Key,
    down: bool,
    picked: Option<u32>,
    /// What changed since the list was last filled: the filters, or the sort.
    dirty: bool,
    /// The last whole tenth of a second the live counts moved at.
    tick: u64,
    online: u32,
    text: String,
    body: NodeId,
    list_node: NodeId,
    /// The sorting headings and the region buttons, with what each picks.
    headings: Vec<(NodeId, Key)>,
    regions: Vec<(NodeId, Option<u8>)>,
    search: NodeId,
    hide: NodeId,
    count: NodeId,
}

fn id(doc: &Document, id: &str) -> NodeId {
    doc.element_by_id(id).unwrap_or_else(|| panic!("the browser has #{id}"))
}

/// The first element under `node` with class `class`.
fn find(doc: &mut Document, node: NodeId, class: &str) -> Option<NodeId> {
    let class = doc.class(class).ok()?;
    let tree = doc.tree();
    tree.descendants(node)
        .find(|&n| tree.element(n).is_some() && doc.has_class_id(n, class).unwrap_or(false))
}

impl ServersDemo {
    pub fn new(doc: &mut Document) -> ServersDemo {
        doc.set_event_log(true);
        doc.set_stylesheet("servers.css", CSS);
        let body = ruin::components::body(doc);
        doc.insert_html(body, None, PAGE).expect("the body takes markup");
        let servers: Vec<Server> = (0..SERVERS).map(server).collect();
        ServersDemo {
            shown: Vec::new(),
            list: None,
            cursor: EventCursor::default(),
            query: String::new(),
            region: None,
            hide_full: false,
            sort: Key::Ping,
            down: false,
            picked: None,
            dirty: true,
            tick: 0,
            online: servers.iter().map(|s| s.players).sum(),
            servers,
            text: String::new(),
            body,
            list_node: id(doc, "list"),
            headings: HEADINGS.iter().map(|&(h, key)| (id(doc, h), key)).collect(),
            regions: std::iter::once((id(doc, "r-all"), None))
                .chain((0..REGIONS.len() as u8).map(|r| (id(doc, &format!("r-{r}")), Some(r))))
                .collect(),
            search: id(doc, "search"),
            hide: id(doc, "hide-full"),
            count: id(doc, "count"),
        }
    }

    /// Lists the servers the filters let through, in the sort's order, and says how many there are.
    fn refill(&mut self, doc: &mut Document) {
        let query = self.query.to_lowercase();
        let servers = &self.servers;
        self.shown.clear();
        self.shown.extend((0..servers.len() as u32).filter(|&i| {
            let s = &servers[i as usize];
            self.region.is_none_or(|r| s.region == r)
                && !(self.hide_full && s.players >= s.size)
                && (query.is_empty()
                    || s.name.to_lowercase().contains(&query)
                    || MAPS[s.map as usize].to_lowercase().contains(&query))
        }));
        match self.sort {
            Key::Name => self
                .shown
                .sort_by(|&a, &b| servers[a as usize].name.cmp(&servers[b as usize].name)),
            Key::Mode => self.shown.sort_by_key(|&i| servers[i as usize].mode),
            Key::Map => self.shown.sort_by_key(|&i| MAPS[servers[i as usize].map as usize]),
            Key::Players => self
                .shown
                .sort_by_key(|&i| std::cmp::Reverse(servers[i as usize].players)),
            Key::Ping => self.shown.sort_by_key(|&i| servers[i as usize].ping),
        }
        if self.down {
            self.shown.reverse();
        }
        self.text.clear();
        grouped(&mut self.text, self.shown.len());
        self.text
            .push_str(if self.shown.len() == 1 { " server" } else { " servers" });
        if self.shown.len() < self.servers.len() {
            self.text.push_str(" of ");
            grouped(&mut self.text, self.servers.len());
        }
        doc.set_text(self.count, &self.text);
        if let Some(list) = &mut self.list {
            list.set_count(doc, self.shown.len());
            list.refresh();
            list.scroll_to_item(doc, 0);
        }
    }

    /// Shows server `i` in the panel beside the list.
    fn show(&mut self, doc: &mut Document, i: u32) {
        let s = &self.servers[i as usize];
        doc.set_text(id(doc, "d-name"), &s.name);
        let map = format!(
            "{} · {}",
            MAPS[s.map as usize],
            if s.locked { "password" } else { "open to all" }
        );
        doc.set_text(id(doc, "d-map"), &map);
        doc.set_text(id(doc, "d-mode"), MODES[s.mode as usize]);
        doc.set_text(id(doc, "d-players"), &format!("{}/{}", s.players, s.size));
        doc.set_text(id(doc, "d-ping"), &format!("{} ms", s.ping));
        doc.set_text(id(doc, "d-region"), REGIONS[s.region as usize]);
        let art = id(doc, "art");
        for m in 0..MODES.len() {
            doc.set_class(art, &format!("m{m}"), m == s.mode as usize);
        }
    }

    fn input(&mut self, doc: &mut Document) {
        let events = self.cursor.read(doc).to_vec();
        for e in events {
            match e.kind {
                EventKind::Edited if e.node == self.search => {
                    self.query = doc.value(self.search).unwrap_or("").to_string();
                    self.dirty = true;
                }
                EventKind::Edited if e.node == self.hide => {
                    self.hide_full = doc.checked(self.hide).unwrap_or(false);
                    self.dirty = true;
                }
                EventKind::Activated => {
                    if let Some(&(_, key)) = self.headings.iter().find(|(n, _)| *n == e.node) {
                        self.down = self.sort == key && !self.down;
                        self.sort = key;
                        for &(node, k) in &self.headings {
                            doc.set_class(node, "sorted", k == key);
                            doc.set_class(node, "down", k == key && self.down);
                        }
                        self.dirty = true;
                    } else if let Some(&(_, region)) = self.regions.iter().find(|(n, _)| *n == e.node) {
                        self.region = region;
                        for &(node, r) in &self.regions {
                            doc.set_class(node, "on", r == region);
                        }
                        self.dirty = true;
                    }
                }
                EventKind::Press { .. } => {
                    let Some(list) = &self.list else { continue };
                    let Some(item) = list.item_at(doc, e.node) else {
                        continue;
                    };
                    let server = self.shown[item];
                    let old = self.picked.replace(server);
                    let list = self.list.as_mut().expect("checked above");
                    if let Some(at) = old.and_then(|o| self.shown.iter().position(|&s| s == o)) {
                        list.refresh_item(at);
                    }
                    list.refresh_item(item);
                    self.show(doc, server);
                }
                _ => {}
            }
        }
    }

    /// Moves a few servers' player counts, as a live browser's would, binding again only the rows showing them.
    fn live(&mut self, doc: &mut Document, time: f64) {
        let tick = (time * 10.0) as u64;
        if tick == self.tick {
            return;
        }
        self.tick = tick;
        // The servers in view, by row: only their rows are bound again.
        let in_view: Vec<(usize, u32)> = self.list.as_ref().map_or_else(Vec::new, |list| {
            list.rows()
                .iter()
                .filter_map(|row| list.item_at(doc, row.node))
                .map(|item| (item, self.shown[item]))
                .collect()
        });
        for k in 0..40u32 {
            let i = mix(tick as u32, k) % SERVERS;
            let s = &mut self.servers[i as usize];
            let before = s.players;
            s.players = if mix(tick as u32, k + 100).is_multiple_of(2) {
                (s.players + 1).min(s.size)
            } else {
                s.players.saturating_sub(1)
            };
            self.online = self.online + s.players - before;
            if let Some(list) = &mut self.list
                && let Some(&(item, _)) = in_view.iter().find(|&&(_, s)| s == i)
            {
                list.refresh_item(item);
            }
        }
        self.text.clear();
        grouped(&mut self.text, self.online as usize);
        doc.set_text(id(doc, "online"), &self.text);
    }
}

impl super::App for ServersDemo {
    fn frame(&mut self, doc: &mut Document, time: f64) {
        self.input(doc);
        if self.list.is_none() {
            // The list measures its row template in a laid-out frame: the first frame has none yet.
            if doc.current().is_none() {
                return;
            }
            match VirtualList::new(doc, self.list_node, 0) {
                Ok(list) => self.list = Some(list),
                Err(_) => return,
            }
        }
        if self.dirty {
            self.dirty = false;
            self.refill(doc);
            // The best server to begin with: the first in the list.
            if self.picked.is_none()
                && let Some(&first) = self.shown.first()
            {
                self.picked = Some(first);
                self.show(doc, first);
            }
        }
        self.live(doc, time);
        let width = doc.element_rect(self.body).map_or(f32::MAX, |r| r.w);
        let list = self.list.as_mut().expect("made above");
        list.set_row_height(doc, ROWS[usize::from(width <= NARROW)]);
        let Self {
            list,
            shown,
            servers,
            picked,
            text,
            ..
        } = self;
        let list = list.as_mut().expect("made above");
        list.sync(doc, |doc, row, item| {
            let i = shown[item];
            let s = &servers[i as usize];
            doc.set_text(row.texts[0], &s.name);
            doc.set_text(row.texts[1], MODES[s.mode as usize]);
            doc.set_text(row.texts[2], MAPS[s.map as usize]);
            text.clear();
            let _ = write!(text, "{}/{}", s.players, s.size);
            doc.set_text(row.texts[3], text);
            text.clear();
            let _ = write!(text, "{}", s.ping);
            doc.set_text(row.texts[4], text);
            doc.set_class(row.node, "picked", *picked == Some(i));
            doc.set_class(row.node, "full", s.players >= s.size);
            doc.set_class(row.node, "locked", s.locked);
            doc.set_class(row.node, "ok", (60..150).contains(&s.ping));
            doc.set_class(row.node, "bad", s.ping >= 150);
            // The bar's fill slides in from the left, placed rather than sized: nothing is laid out again.
            if let Some(fill) = find(doc, row.node, "fill") {
                let empty = 1.0 - s.players as f32 / s.size as f32;
                doc.set_translate(fill, Some((-56.0 * empty, 0.0)));
            }
        });
    }
}
