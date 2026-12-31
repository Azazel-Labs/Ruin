//! Take it apart: a captured frame as a stack of see-through sheets in 3D, one for each part of the page, holding the
//! pixels that part changed. Pulled apart they show how the page is built up from back to front; laid flat they are the
//! page again. A sheet opens into those it's made of, down to single steps.

use std::ops::Range;
use std::sync::Arc;

use super::legend;
use super::watch::Opened;
use super::words;
use crate::document::image::Image;
use crate::document::{Document, EventKind, Key, NodeId, Rect};
use crate::paint::heat::heat;
use crate::widgets::{Reply, Ui, Var, percent, ui};

/// The most sheets in the stack: the cheapest neighbors share one.
const SHEETS: usize = 14;
/// The widest a sheet's picture is, in pixels: it's seen small.
const WIDEST: u32 = 960;
/// How the stack stands at first: turned about the x and z axes, in degrees, and how far apart its sheets are.
const TURN: (f32, f32) = (58.0, -32.0);
const SPREAD: f32 = 60.0;
/// How far a pixel of a drag turns it, and an arrow key, in degrees.
const BY_PIXEL: f32 = 0.3;
const BY_KEY: f32 = 5.0;
/// The scene's width for its height.
const SCENE: f32 = 1.6;

/// Neighboring steps that go on one sheet.
#[derive(Clone, Debug, PartialEq)]
struct Group {
    /// The costliest part's or step's in it, and what that costs.
    name: String,
    most: f64,
    /// How many others are with it.
    more: usize,
    steps: Range<usize>,
    cost: f64,
}

/// What the steps in `range` go on: a sheet for each part of the page in it, or for each step where there's one part.
fn groups(o: &Opened, range: Range<usize>) -> Vec<Group> {
    let cost = |r: Range<usize>| -> f64 { o.steps[r].iter().map(|s| s.cost).sum() };
    let one = |name: String, steps: Range<usize>| Group {
        name,
        most: cost(steps.clone()),
        more: 0,
        cost: cost(steps.clone()),
        steps,
    };
    let within = |p: &&words::Part| range.start <= p.from && p.to <= range.end;
    let parts: Vec<Group> = o
        .parts
        .iter()
        .filter(within)
        .map(|p| one(p.name.clone(), p.from..p.to))
        .collect();
    let mut out = match parts.len() {
        0 | 1 => range
            .map(|i| one(words::name(&o.capture, &o.steps[i]), i..i + 1))
            .collect(),
        _ => parts,
    };
    while out.len() > SHEETS {
        let pair = |i: &usize| out[*i].cost + out[*i + 1].cost;
        let least = (0..out.len() - 1).min_by(|a, b| pair(a).total_cmp(&pair(b)));
        let i = least.expect("there are more than one");
        let b = out.remove(i + 1);
        let a = &mut out[i];
        a.more += b.more + 1;
        a.cost += b.cost;
        a.steps.end = b.steps.end;
        if b.most > a.most {
            (a.name, a.most) = (b.name, b.most);
        }
    }
    out
}

/// The pixels a group changed: where they are in the frame, and their colors after it, straight-alpha RGBA.
struct Cut {
    rect: [u32; 4],
    size: (u32, u32),
    pixels: Vec<u8>,
}

/// What `after` has that `before` hasn't, both `w` pixels wide, averaged over squares `k` pixels wide.
fn cut(before: &[u8], after: &[u8], w: u32, k: u32) -> Option<Cut> {
    let (b, a) = (before.as_chunks::<4>().0, after.as_chunks::<4>().0);
    let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
    let rows = b.chunks_exact(w as usize).zip(a.chunks_exact(w as usize));
    for (y, (b, a)) in rows.clone().enumerate() {
        let differs = |x: &usize| b[*x] != a[*x];
        let Some(first) = (0..w as usize).find(differs) else {
            continue;
        };
        let last = (first..w as usize).rev().find(differs).unwrap_or(first);
        (x0, x1) = (x0.min(first as u32), x1.max(last as u32 + 1));
        (y0, y1) = (y0.min(y as u32), y as u32 + 1);
    }
    if y1 == 0 {
        return None;
    }
    (x0, y0) = (x0 / k * k, y0 / k * k);
    let size = ((x1 - x0).div_ceil(k), (y1 - y0).div_ceil(k));
    // Sums of each square's colors times their alpha, and of its alphas.
    let mut sums = vec![[0u32; 4]; (size.0 * size.1) as usize];
    for (y, (b, a)) in rows.enumerate().take(y1 as usize).skip(y0 as usize) {
        for x in x0..x1 {
            let (b, a) = (b[x as usize], a[x as usize]);
            if a != b {
                let s = &mut sums[(((y as u32 - y0) / k) * size.0 + (x - x0) / k) as usize];
                let alpha = u32::from(a[3]);
                for c in 0..3 {
                    s[c] += u32::from(a[c]) * alpha;
                }
                s[3] += alpha;
            }
        }
    }
    let average = |s: [u32; 4]| match s[3] {
        0 => [0; 4],
        n => [s[0] / n, s[1] / n, s[2] / n, n / (k * k)].map(|v| v as u8),
    };
    Some(Cut {
        rect: [x0, y0, x1, y1],
        size,
        pixels: sums.into_iter().flat_map(average).collect(),
    })
}

/// `cut`'s picture; for a `share` of the painting, in its color.
fn picture(cut: &Cut, share: Option<f64>) -> Option<Image> {
    let mut pixels = cut.pixels.clone();
    if let Some(share) = share {
        let color = heat(legend::of_share(share));
        for p in pixels.as_chunks_mut::<4>().0 {
            let gray = 0.3 * f32::from(p[0]) + 0.59 * f32::from(p[1]) + 0.11 * f32::from(p[2]);
            for c in 0..3 {
                p[c] = (0.85 * f32::from(color[c]) + 0.15 * gray) as u8;
            }
        }
    }
    Image::from_rgba8(cut.size.0, cut.size.1, pixels).ok()
}

/// A sheet as the stack and the list show it.
#[derive(Clone, Debug, PartialEq)]
struct Sheet {
    /// Unlike any other's before it, and its place from the back.
    key: u64,
    order: usize,
    /// Its picture's name, and where that is on the sheet. Empty when it changed nothing.
    src: String,
    place: String,
    /// How high it is in the stack, in sheets from the middle.
    height: f32,
    name: String,
    share: String,
    meter: f64,
    color: String,
    steps: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Ask {
    /// Into the sheet, or back out.
    Open(usize),
    Back,
    Flat,
    /// To watch the sheet's step.
    Watch(usize),
}

pub(super) struct Apart {
    ask: Var<Option<Ask>>,
    turn: Var<(f32, f32)>,
    spread: Var<f32>,
    by_cost: Var<bool>,
    chosen: Var<Option<usize>>,
    sheets: Var<Vec<Sheet>>,
    /// Them again, the front one first.
    listed: Var<Vec<Sheet>>,
    title: Var<String>,
    inside: Var<bool>,
    /// The rig's place in the scene, for the page's shape.
    rig: Var<String>,
    /// The steps of each sheet opened, one in the other.
    opened: Vec<(String, Range<usize>)>,
    groups: Vec<Group>,
    cuts: Vec<Option<Cut>>,
    /// Whether the sheets are cut, and which colors their pictures are in.
    cut: bool,
    drawn: Option<bool>,
    made: u64,
}

impl Apart {
    pub fn mount(ui: &mut Ui, panel: &mut Document, root: NodeId) -> Apart {
        let ask = ui.var(None::<Ask>);
        let turn = ui.var(TURN);
        let spread = ui.var(SPREAD);
        let by_cost = ui.var(false);
        let chosen = ui.var(None::<usize>);
        let sheets = ui.var(Vec::<Sheet>::new());
        let listed = ui.var(Vec::<Sheet>::new());
        let title = ui.var(String::new());
        let inside = ui.var(false);
        let rig = ui.var(String::new());
        let held = ui.var(false);
        ui! { ui, panel, root; [sheets]
            all @ div.rf-watch(class:none = sheets.with(Vec::is_empty)) {}
        }
        let root = all;
        ui! { ui, panel, root; [ask, spread, by_cost]
            div.rf-bar {
                button.ru-button.rf-mode(class:on = !by_cost.get(), title = "Each part as it looks") { "Picture" } => by_cost.set(false)
                button.ru-button.rf-mode(class:on = by_cost.get(), title = "Each part in the color of what it costs") { "Cost" } => by_cost.set(true)
                button.ru-button { text("{}", if spread.get() > 0.0 { "Flatten" } else { "Pull apart" }) } => ask.set(Some(Ask::Flat))
                slider("Spread", spread, 0.0..=100.0)
            }
        }
        ui! { ui, panel, root; [sheets, chosen, turn, spread, rig, held]
            scene @ div.rf-scene(
                class:held = held.get(), tabindex = "0", role = "img",
                aria-label = "The frame's parts, stacked from back to front. The arrow keys turn them.",
            ) {
                div.rf-eye {
                    div.rf-rig(style = format!(
                        "{}; transform: rotateX({:.1}deg) rotateZ({:.1}deg)", rig.get(), turn.get().0, turn.get().1
                    )) {
                        for s in sheets by s.key {
                            div.rf-sheet(
                                class:on = chosen.get() == Some(s.get().order),
                                class:dim = chosen.get().is_some_and(|c| c != s.get().order),
                                // The spread is in hundredths, and the rig about half the scene's width.
                                style = format!("transform: translateZ({:.3}cqw)", s.get().height * spread.get() * 0.076),
                            ) {
                                img(class:none = s.get().src.is_empty(), src = s.get().src, style = s.get().place)
                                span.rf-sheet-name { text("{}", s.get().name) }
                            }
                        }
                    }
                }
            }
        }
        ui! { ui, panel, root;
            div.rf-src { "Drag to turn it. Each sheet holds the pixels that part of the page changed, from the back to the front." }
        }
        ui! { ui, panel, root; [by_cost]
            scale @ div.rf-coats(class:none = !by_cost.get()) {}
        }
        legend::shares(ui, panel, scale);
        ui! { ui, panel, root; [ask, listed, chosen, title, inside]
            div.rf-bar {
                span.rf-name { text("{}", title.get()) }
                button.ru-button(class:none = !inside.get(), title = "Out of this sheet, to the one it's in") { "Back" } => ask.set(Some(Ask::Back))
            }
            for s in listed by s.key {
                div.rf-sheet-row {
                    button.rf-event.ru-button.rf-layer(class:on = chosen.get() == Some(s.get().order)) {
                        div.rf-thumb { img(class:none = s.get().src.is_empty(), src = s.get().src, style = s.get().place) }
                        div.rf-sheet-words {
                            span.rf-name { text("{}", s.get().name) }
                            div.rf-meter { div.rf-meter-fill(style = format!("width: {}; background: {}", percent((100.0 * s.get().meter) as f32), s.get().color)) {} }
                        }
                        span.rf-src { text("{}", s.get().share) }
                    } => {
                        let order = s.peek().order;
                        chosen.update(|c| *c = if *c == Some(order) { None } else { Some(order) });
                    }
                    button.ru-button.rf-into { text("{}", match s.get().steps { 1 => "Watch this step".to_owned(), n => format!("Open its {n} steps") }) }
                        => ask.set(Some(match s.peek().steps { 1 => Ask::Watch(s.peek().order), _ => Ask::Open(s.peek().order) }))
                }
            }
        }
        let (turns, hold) = (turn.clone(), held.clone());
        let mut grab = None::<([f32; 2], (f32, f32))>;
        ui.on(scene, move |_, e| {
            let (x, z) = turns.peek();
            let (dx, dz) = match e.kind {
                EventKind::Press { x: px, y: py } => {
                    grab = Some(([px, py], (x, z)));
                    hold.set(true);
                    return Reply::Handled;
                }
                EventKind::Drag { x: px, y: py } => {
                    let Some((from, (x, z))) = grab else {
                        return Reply::Unhandled;
                    };
                    turns.set(turned(x - (py - from[1]) * BY_PIXEL, z - (px - from[0]) * BY_PIXEL));
                    return Reply::Handled;
                }
                EventKind::Release => {
                    grab = None;
                    hold.set(false);
                    return Reply::Handled;
                }
                EventKind::Key { key: Key::Left, .. } => (0.0, BY_KEY),
                EventKind::Key { key: Key::Right, .. } => (0.0, -BY_KEY),
                EventKind::Key { key: Key::Up, .. } => (BY_KEY, 0.0),
                EventKind::Key { key: Key::Down, .. } => (-BY_KEY, 0.0),
                _ => return Reply::Unhandled,
            };
            turns.set(turned(x + dx, z + dz));
            Reply::Handled
        });
        Apart {
            ask,
            turn,
            spread,
            by_cost,
            chosen,
            sheets,
            listed,
            title,
            inside,
            rig,
            opened: Vec::new(),
            groups: Vec::new(),
            cuts: Vec::new(),
            cut: false,
            drawn: None,
            made: 0,
        }
    }

    /// The capture is another one: its sheets are cut when they're next shown.
    pub fn open(&mut self) {
        self.opened.clear();
        self.ask.set(None);
        self.recut();
    }

    fn recut(&mut self) {
        self.chosen.set(None);
        self.cut = false;
        self.drawn = None;
    }

    /// Takes in the controls and brings the sheets up to date with `o`, while they're shown. Returns whether anything
    /// shown changed, and the step to go and watch.
    pub fn step(&mut self, panel: &mut Document, o: &mut Opened) -> (bool, Option<usize>) {
        let mut watch = None;
        let ask = self.ask.peek();
        if let Some(ask) = ask {
            self.ask.set(None);
            match ask {
                Ask::Open(i) => {
                    if let Some(g) = self.groups.get(i) {
                        self.opened.push((g.name.clone(), g.steps.clone()));
                        self.recut();
                    }
                }
                Ask::Back => {
                    self.opened.pop();
                    self.recut();
                }
                Ask::Flat => {
                    let flat = self.spread.peek() > 0.0;
                    self.spread.set(if flat { 0.0 } else { SPREAD });
                    self.turn.set(if flat { (0.0, 0.0) } else { TURN });
                }
                Ask::Watch(i) => watch = self.groups.get(i).map(|g| g.steps.start),
            }
        }
        let by_cost = self.by_cost.peek();
        let stale = !self.cut || self.drawn != Some(by_cost);
        if !self.cut {
            self.take_apart(o);
        }
        if stale {
            self.draw(panel, o, by_cost);
        }
        (stale || ask.is_some(), watch)
    }

    /// Cuts the sheets of the steps looked into.
    fn take_apart(&mut self, o: &mut Opened) {
        profiling::scope!("ruin take a frame apart");
        let range = self.opened.last().map_or(0..o.steps.len(), |(_, r)| r.clone());
        self.groups = groups(o, range);
        let (w, h) = o.capture.size;
        let k = w.div_ceil(WIDEST).max(1);
        // The page's color is there before the first step, which it is: that one changes it all from nothing.
        let mut before = vec![0; w as usize * h as usize * 4];
        self.cuts.clear();
        for g in &self.groups {
            if g.steps.start > 0 {
                before.copy_from_slice(o.pixels_after(g.steps.start - 1));
            }
            self.cuts.push(cut(&before, o.pixels_after(g.steps.end - 1), w, k));
        }
        self.cut = true;
        let shape = w.max(1) as f32 / h.max(1) as f32;
        // About half the scene, whichever way the page is longer.
        let width = 54.0f32.min(60.0 * shape / SCENE);
        let height = width * SCENE / shape;
        self.rig.set(format!(
            "left: {:.2}%; top: {:.2}%; width: {width:.2}%; height: {height:.2}%",
            (100.0 - width) / 2.0,
            // The lowest sheet's name is under it.
            (100.0 - height) / 2.0 - 4.0
        ));
        self.inside.set(!self.opened.is_empty());
        self.title.set(match self.opened.last() {
            Some((name, _)) => format!("{name}, front to back"),
            None => "Front to back".to_owned(),
        });
    }

    /// Shows the sheets cut, in their own colors or in those of what they cost.
    fn draw(&mut self, panel: &mut Document, o: &Opened, by_cost: bool) {
        for s in self.sheets.peek() {
            if !s.src.is_empty() {
                panel.remove_image(&s.src);
            }
        }
        let (w, h) = (o.capture.size.0.max(1) as f32, o.capture.size.1.max(1) as f32);
        let n = self.groups.len();
        let apart = (8.0 / n.max(1) as f32).min(1.0);
        let k = o.capture.size.0.div_ceil(WIDEST).max(1);
        let mut sheets = Vec::with_capacity(n);
        for (order, (g, cut)) in self.groups.iter().zip(&self.cuts).enumerate() {
            self.made += 1;
            let share = if o.cost > 0.0 { g.cost / o.cost } else { 0.0 };
            let image = cut.as_ref().and_then(|c| picture(c, by_cost.then_some(share)));
            let mut src = String::new();
            let mut place = String::new();
            if let (Some(image), Some(c)) = (image, cut) {
                src = format!("ruin-sheet:{}", self.made);
                panel.set_image(&src, Arc::new(image));
                place = format!(
                    "left: {:.3}%; top: {:.3}%; width: {:.3}%; height: {:.3}%",
                    100.0 * c.rect[0] as f32 / w,
                    100.0 * c.rect[1] as f32 / h,
                    100.0 * (c.size.0 * k) as f32 / w,
                    100.0 * (c.size.1 * k) as f32 / h
                );
            }
            sheets.push(Sheet {
                key: self.made,
                order,
                src,
                place,
                height: (order as f32 - (n as f32 - 1.0) / 2.0) * apart,
                name: match g.more {
                    0 => g.name.clone(),
                    more => format!("{} and {more} more", g.name),
                },
                share: words::percent(g.cost, o.cost),
                meter: share,
                color: legend::share_color(share),
                steps: g.steps.len(),
            });
        }
        self.listed.set(sheets.iter().rev().cloned().collect());
        self.sheets.set(sheets);
        self.drawn = Some(by_cost);
    }

    /// Where the chosen sheet's part is on the page, in its pixels.
    pub fn highlight(&self, scale: f32) -> Option<Rect> {
        let [x0, y0, x1, y1] = self
            .cuts
            .get(self.chosen.peek()?)?
            .as_ref()?
            .rect
            .map(|v| v as f32 / scale);
        Some(Rect {
            x: x0,
            y: y0,
            w: x1 - x0,
            h: y1 - y0,
        })
    }
}

/// A turn that keeps the stack seen from the front, and its numbers small.
fn turned(x: f32, z: f32) -> (f32, f32) {
    (x.clamp(0.0, 85.0), (z + 180.0).rem_euclid(360.0) - 180.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::{Button, Input, Pointer, User, Viewport};
    use crate::reflector::Reflector;
    use crate::reflector::frame::View;
    use crate::render::capture::FrameCapture;

    const PAGE: &str = r#"<style>body { margin: 0; background: #204060 } section { position: absolute; width: 40px; height: 30px }
        #back { left: 4px; top: 4px; background: #c03010 } #back i { position: absolute; left: 5px; top: 5px; width: 10px; height: 10px; background: #fff }
        #front { left: 20px; top: 20px; background: rgba(0, 200, 90, 0.5); border: 2px solid gold; border-radius: 6px }</style>
        <section id="back"><i></i></section><section id="front"></section>"#;

    fn capture(html: &str, scale: f32) -> FrameCapture {
        let v = Viewport {
            width: 96.0,
            height: 64.0,
            auto_height: false,
        };
        FrameCapture::next_frame(&mut Document::from_html("page.html", html), v, scale)
    }

    #[test]
    fn the_sheets_laid_flat_are_the_page() {
        for scale in [1.0, 2.0] {
            let mut o = Opened::new(capture(PAGE, scale));
            let w = o.capture.size.0;
            let mut flat = vec![0; (w * o.capture.size.1 * 4) as usize];
            let groups = groups(&o, 0..o.steps.len());
            assert!(groups.len() > 2, "{groups:?}");
            let mut before = flat.clone();
            for g in &groups {
                let after = o.pixels_after(g.steps.end - 1).to_vec();
                if let Some(c) = cut(&before, &after, w, 1) {
                    for (i, p) in c.pixels.as_chunks::<4>().0.iter().enumerate().filter(|(_, p)| p[3] > 0) {
                        let (x, y) = (c.rect[0] + i as u32 % c.size.0, c.rect[1] + i as u32 / c.size.0);
                        flat[((y * w + x) * 4) as usize..][..4].copy_from_slice(p);
                    }
                }
                before = after;
            }
            assert!(flat == o.pixels_after(o.steps.len() - 1), "at {scale}");
        }
    }

    #[test]
    fn a_sheet_seen_small_averages_its_pixels() {
        let before = [0; 6 * 4 * 4];
        let mut after = before;
        // Two of the four pixels of the square at (2, 2): one red, one blue.
        after[(2 * 6 + 2) * 4..][..4].copy_from_slice(&[200, 0, 0, 255]);
        after[(3 * 6 + 3) * 4..][..4].copy_from_slice(&[0, 0, 100, 255]);
        let c = cut(&before, &after, 6, 2).unwrap();
        assert_eq!((c.rect, c.size), ([2, 2, 4, 4], (1, 1)));
        assert_eq!(c.pixels, [100, 0, 50, 127]);
        assert!(cut(&before, &before, 6, 2).is_none());
    }

    #[test]
    fn a_page_of_many_parts_has_few_sheets_and_misses_no_step() {
        let many: String = (0..40)
            .map(|i| format!("<section style='position: absolute; left: {i}px; width: 9px; height: 9px; background: red'></section>"))
            .collect();
        let o = Opened::new(capture(&many, 1.0));
        let all = groups(&o, 0..o.steps.len());
        assert_eq!(all.len(), SHEETS);
        assert_eq!((all[0].steps.start, all[SHEETS - 1].steps.end), (0, o.steps.len()));
        assert!(all.windows(2).all(|w| w[0].steps.end == w[1].steps.start));
        assert!((all.iter().map(|g| g.cost).sum::<f64>() - o.cost).abs() < 1e-6 * o.cost);
    }

    #[test]
    fn a_sheet_is_chosen_opened_and_its_step_watched() {
        let mut panel = Document::from_html(
            "reflector.html",
            "<body><div id=panel style='height: 1800px'></div></body>",
        );
        let root = panel.element_by_id("panel").unwrap();
        let mut r = Reflector::mount(&mut panel, root).unwrap();
        assert!(r.show_section("Draw"));
        r.show_capture(capture(PAGE, 1.0));
        r.frame.view.set(View::Apart);
        let mut time = 0.0;
        let mut turn = |r: &mut Reflector, panel: &mut Document| {
            for _ in 0..2 {
                time += 1.0;
                panel.set_time(time);
                r.update(panel);
                panel.update(Viewport {
                    width: 400.0,
                    height: 1800.0,
                    auto_height: false,
                });
            }
        };
        let of = |panel: &Document, class: &str| -> Vec<NodeId> {
            let has = |&n: &NodeId| {
                let classes = panel.attr(n, "class").unwrap_or_default();
                classes.split(' ').any(|c| c == class)
            };
            let all = panel.tree().descendants(panel.tree().root());
            all.filter(has).collect()
        };
        let press = |panel: &mut Document, node: NodeId, to: [f32; 2]| {
            let at = panel.element_rect(node).unwrap();
            let from = Pointer::mouse(at.x + at.w / 2.0, at.y + at.h / 2.0);
            let end = Pointer::mouse(from.x + to[0], from.y + to[1]);
            let button = Button::Primary;
            panel.input(User::FIRST, Input::PointerMove(from));
            panel.input(User::FIRST, Input::PointerDown { pointer: from, button });
            panel.input(User::FIRST, Input::PointerMove(end));
            panel.input(User::FIRST, Input::PointerUp { pointer: end, button });
        };
        turn(&mut r, &mut panel);
        let sheets = of(&panel, "rf-sheet").len();
        let rows = of(&panel, "rf-layer");
        assert!(sheets > 2);
        // The front sheet is the list's first: `#front`, 44 by 34 with its border.
        press(&mut panel, rows[rows.len() - sheets], [0.0; 2]);
        turn(&mut r, &mut panel);
        assert_eq!(r.frame.apart.chosen.peek(), Some(sheets - 1));
        assert_eq!(of(&panel, "dim").len(), sheets - 1);
        let on = r.frame.highlight().unwrap();
        assert_eq!((on.x, on.y, on.w, on.h), (20.0, 20.0, 44.0, 34.0));
        // A drag turns the stack, and the keyboard does.
        let scene = of(&panel, "rf-scene")[0];
        press(&mut panel, scene, [20.0, -10.0]);
        turn(&mut r, &mut panel);
        let (x, z) = r.frame.apart.turn.peek();
        assert!(
            (x - TURN.0 - 3.0).abs() < 0.01 && (z - TURN.1 + 6.0).abs() < 0.01,
            "{x} {z}"
        );
        // Into it, back out, and in again to watch one of its steps.
        for back in [true, false] {
            let into = of(&panel, "rf-into")[0];
            press(&mut panel, into, [0.0; 2]);
            turn(&mut r, &mut panel);
            assert_eq!(r.frame.apart.opened.len(), 1);
            assert_eq!(r.frame.apart.groups.len(), 2, "its background and its border");
            if back {
                r.frame.apart.ask.set(Some(Ask::Back));
                turn(&mut r, &mut panel);
                assert_eq!(of(&panel, "rf-sheet").len(), sheets);
            }
        }
        let into = of(&panel, "rf-into")[0];
        press(&mut panel, into, [0.0; 2]);
        turn(&mut r, &mut panel);
        assert!(r.frame.view.peek() == View::Watch);
        assert_eq!(r.frame.watch.at.peek() + 1, r.capture().unwrap().steps().len());
    }
}
