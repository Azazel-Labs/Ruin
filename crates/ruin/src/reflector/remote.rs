//! The inspector on a page that runs somewhere else: the last frame captured there on the left, to point at, and the
//! inspector's sections on the right, for a host that shows them in a window of their own (`ruin inspect`).

use std::sync::Arc;

use crate::document::image::Image;
use crate::document::{CodeSite, Document, EventCursor, EventKind, NodeId, Rect, User};
use crate::reflector::{Reflector, sections, tidy_path};
use crate::remote::{Abilities, Change, DeviceInfo, PageInfo, PickBy, Refusal, Viewer, ViewerEvent, Watch};

mod told;
use told::Needs;

const HTML: &str = r#"<html><head><style>
html, body { margin:0; height:100%; background:#12141a; color:#e6e9ef; font-size:12px; }
body { display:flex; flex-direction:column; }
#bar { display:flex; align-items:center; gap:8px; flex:none; padding:6px 10px; background:#252a35;
    border-bottom:1px solid #2c3240; user-select:none; }
#app { font-size:13px; font-weight:600; white-space:nowrap; }
#system { color:#8b93a7; white-space:nowrap; }
#pages { display:flex; gap:4px; flex-wrap:wrap; }
#status { flex:1; min-width:0; text-align:right; color:#8b93a7; white-space:nowrap; overflow:hidden; text-overflow:ellipsis; }
#status.bad { color:#ef5a5a; }
button.act { font-size:11px; padding:3px 9px; border-radius:4px; border:1px solid #3a4152; background:#2f3543;
    color:#e6e9ef; cursor:pointer; white-space:nowrap; }
button.act:hover { border-color:#7c5cff; }
button.act.on { background:#7c5cff; border-color:#7c5cff; color:white; }
button.act.none { display:none; }
#main { flex:1; min-height:0; display:flex; }
#left { flex:1 1 0; min-width:0; display:flex; flex-direction:column; }
#try { display:flex; align-items:center; gap:8px; flex:none; padding:6px 10px; background:#1a1d25; border-top:1px solid #2c3240; }
#try.none { display:none; }
#target { font-weight:600; max-width:40%; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
#change { flex:1; min-width:0; padding:4px 8px; border-radius:4px; border:1px solid #3a4152; background:#0f1116; color:#e6e9ef;
    font-size:12px; }
#change:focus { border-color:#7c5cff; outline:none; }
#stage { flex:1; min-height:0; position:relative; overflow:hidden; background:#0c0d11; }
#frame { position:absolute; display:none; background:white; }
#shot { display:block; width:100%; height:100%; }
#mark { position:absolute; display:none; pointer-events:none; box-sizing:border-box; border:2px solid #48bdff;
    background:rgba(72,189,255,0.12); }
#empty { position:absolute; left:0; right:0; top:40%; text-align:center; color:#8b93a7; }
#side { flex:0 0 46%; min-width:360px; display:flex; flex-direction:column; background:#1a1d25; border-left:1px solid #3a4152;
    --ru-line-strong:#3a4152; --ru-accent:#7c5cff; --ru-accent-soft:rgba(124,92,255,0.35); }
#reflector { flex:1; min-height:0; }
</style></head><body>
<div id="bar"><span id="app">Ruin inspector</span><span id="system"></span><div id="pages"></div><span id="status"></span>
<button id="capture" class="act none" title="Capture the page's next frame">Capture frame</button></div>
<div id="main"><div id="left"><div id="stage"><div id="frame"><img id="shot"><div id="mark"></div></div><p id="empty"></p></div>
<div id="try" class="none"><span id="target"></span><input id="change" placeholder="Try opacity: 0.5, or .class, -.class, title=Hi">
<button id="undo" class="act" title="Put back what was changed in the page from here">Undo changes</button>
<button id="outline" class="act" title="Outline the picked element on the device's screen">Outline on device</button></div></div>
<div id="side"><div id="reflector"></div></div></div>
</body></html>"#;

/// Room left around the captured frame, in pixels.
const MARGIN: f32 = 12.0;

/// The inspector over a [`Viewer`]: it says what the viewer asks, and shows what comes in a document of its own.
///
/// ```no_run
/// use ruin::reflector::RemoteInspector;
/// use ruin::remote::{TcpLink, Viewer};
/// use ruin::window::{FrameFn, Options, run_app};
///
/// let link = TcpLink::connect("127.0.0.1:7878").unwrap();
/// let app = Box::new(|doc: &mut ruin::Document, _: &mut ruin::window::AppFrame<'_>| -> FrameFn {
///     let mut inspector = RemoteInspector::mount(doc, Viewer::new(link, None));
///     Box::new(move |doc, _| inspector.update(doc))
/// });
/// run_app("Inspector", RemoteInspector::document(), Options::default(), app).unwrap();
/// ```
pub struct RemoteInspector {
    viewer: Viewer,
    reflector: Reflector,
    parts: Parts,
    events: EventCursor,
    /// The page looked into: its number, and its name, which finds it again when the app starts anew.
    shown: Option<PageInfo>,
    /// The capture asked for, and the one shown: its picture's name and the page's size in CSS pixels.
    asked: Option<u32>,
    shot: Option<Shot>,
    shots: u32,
    /// What the device was last asked to go on sending, and the ask for the element at a point clicked.
    needs: Needs,
    picking: Option<u32>,
    /// While Pick is on, where on the page the pointer was last, and the ask for the element there.
    pointed: Option<(f32, f32)>,
    pointing: Option<u32>,
    /// Whether the element picked is still to be scrolled to in the outline.
    revealing: bool,
    /// Frames of the page the link was too slow to tell of.
    missed: u32,
    /// The change asked for, why the last couldn't be, and whether the picked element is outlined on the device.
    changing: Option<u32>,
    wrong: Option<String>,
    outlined: bool,
    ended: Option<RemoteEnd>,
    said: String,
    marked: Option<Rect>,
}

struct Shot {
    /// In CSS pixels.
    size: (f32, f32),
    src: String,
}

struct Parts {
    app: NodeId,
    system: NodeId,
    pages: NodeId,
    status: NodeId,
    capture: NodeId,
    stage: NodeId,
    frame: NodeId,
    shot: NodeId,
    mark: NodeId,
    empty: NodeId,
    /// What changes the picked element: its name, the field, and the buttons.
    try_it: NodeId,
    target: NodeId,
    change: NodeId,
    undo: NodeId,
    outline: NodeId,
}

/// Why a [`RemoteInspector`]'s link is over.
#[derive(Clone, Debug, PartialEq)]
pub enum RemoteEnd {
    /// The device won't talk to it.
    Refused(Refusal),
    /// The link ended, and why: the app may be back, for [`RemoteInspector::reconnect`].
    Closed(String),
}

impl std::fmt::Debug for RemoteInspector {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RemoteInspector")
            .field("viewer", &self.viewer)
            .field("ended", &self.ended)
            .finish_non_exhaustive()
    }
}

impl RemoteInspector {
    /// The document it's to be mounted in.
    pub fn document() -> Document {
        Document::from_html("ruin-remote.html", HTML)
    }

    /// Builds the inspector of what `viewer` hears into `doc`, which [`RemoteInspector::document`] made.
    pub fn mount(doc: &mut Document, viewer: Viewer) -> RemoteInspector {
        let part = |doc: &Document, id: &str| doc.element_by_id(id).expect("the remote inspector's own document");
        let root = part(doc, "reflector");
        let mut reflector = Reflector::mount(doc, root).expect("the inspector's root exists");
        reflector.show_section(sections::DRAW);
        let parts = Parts {
            app: part(doc, "app"),
            system: part(doc, "system"),
            pages: part(doc, "pages"),
            status: part(doc, "status"),
            capture: part(doc, "capture"),
            stage: part(doc, "stage"),
            frame: part(doc, "frame"),
            shot: part(doc, "shot"),
            mark: part(doc, "mark"),
            empty: part(doc, "empty"),
            try_it: part(doc, "try"),
            target: part(doc, "target"),
            change: part(doc, "change"),
            undo: part(doc, "undo"),
            outline: part(doc, "outline"),
        };
        let mut inspector = RemoteInspector {
            viewer,
            reflector,
            parts,
            events: EventCursor::default(),
            needs: Needs::default(),
            picking: None,
            pointed: None,
            pointing: None,
            revealing: false,
            missed: 0,
            changing: None,
            wrong: None,
            outlined: false,
            shown: None,
            asked: None,
            shot: None,
            shots: 0,
            ended: None,
            said: String::new(),
            marked: None,
        };
        inspector.say(doc, "Waiting for the device to answer.", false);
        inspector
    }

    /// The link's viewer, for what it knows of the device.
    pub fn viewer(&self) -> &Viewer {
        &self.viewer
    }

    /// The inspector's sections, to drive from code.
    pub fn reflector(&mut self) -> &mut Reflector {
        &mut self.reflector
    }

    /// The code or markup line clicked in the details since this was last asked, for the host to open in the developer's
    /// editor ([`crate::reflector::open_in_editor`]), or why it shouldn't be. The device named the file, and it isn't to be
    /// trusted with what runs here: only a file that's on this computer is given, found from the current directory.
    pub fn take_open_request(&mut self) -> Option<Result<CodeSite, String>> {
        self.reflector.take_open_request().map(file_here)
    }

    /// Why the link is over, once it is.
    pub fn ended(&self) -> Option<&RemoteEnd> {
        self.ended.as_ref()
    }

    /// Goes on with another link to the same app, after the last ended. What was captured stays.
    pub fn reconnect(&mut self, viewer: Viewer) {
        self.viewer = viewer;
        self.ended = None;
        self.asked = None;
        self.picking = None;
        self.pointing = None;
        self.changing = None;
        self.wrong = None;
        self.needs = Needs::default();
        self.reflector.page_gone();
    }

    /// Looks into the page called `name` once the app shows it, rather than its first.
    pub fn prefer_page(&mut self, name: &str) {
        self.shown = Some(PageInfo {
            id: 0,
            name: name.to_owned(),
            size: (0.0, 0.0),
            scale: 1.0,
        });
    }

    /// Asks for the page's next frame, as Capture frame does.
    pub fn capture(&mut self) {
        if let Some(page) = self.can(Abilities::CAPTURE) {
            self.asked = Some(self.viewer.capture(page));
        }
    }

    /// Tries `change` on the picked element, on the device, and captures the page again once it's done.
    pub fn change(&mut self, change: &Change) {
        if let (Some(page), Some(node)) = (self.can(Abilities::CHANGE), self.reflector.selected()) {
            self.changing = Some(self.viewer.change(page, node, change));
            self.wrong = None;
        }
    }

    /// Puts back what was changed in the page, but for what the app changed since.
    pub fn undo(&mut self) {
        if let Some(page) = self.can(Abilities::CHANGE) {
            self.changing = Some(self.viewer.undo(page));
            self.wrong = None;
        }
    }

    /// Outlines the picked element on the device's own screen too.
    pub fn set_outlined_on_device(&mut self, on: bool) -> crate::Change {
        crate::Change::set(&mut self.outlined, on)
    }

    /// The page looked into, when the device is there and can do `what`.
    fn can(&self, what: Abilities) -> Option<u32> {
        let can = self.ended.is_none() && self.viewer.device().is_some_and(|d| d.can.has(what));
        self.shown.as_ref().filter(|_| can).map(|p| p.id)
    }

    fn show(&mut self, doc: &mut Document, page: PageInfo) {
        let another = self.shown.as_ref().is_none_or(|s| s.name != page.name);
        self.shown = Some(page);
        self.show_pages(doc);
        if another {
            self.drop_shot(doc);
            self.reflector.page_gone();
        }
        self.missed = 0;
        self.needs = Needs::default();
        self.capture();
    }

    /// Takes in the document's input and what the device sent, and brings the document in step: once a frame, before
    /// its update.
    pub fn update(&mut self, doc: &mut Document) {
        self.input(doc);
        self.point(doc);
        for event in self.viewer.poll() {
            self.hear(doc, event);
        }
        self.reflector.update(doc);
        if self.reflector.take_capture_request() {
            self.capture();
        }
        self.revealing = self.revealing && !self.reflector.reveal(doc);
        self.watch();
        self.show_target(doc);
        self.place(doc);
        self.tell(doc);
    }

    /// Asks the device to go on sending what the sections shown need, when that's another than it was.
    fn watch(&mut self) {
        let mut needs = self.reflector.needs();
        needs.mark = self.outlined && needs.element.is_some();
        let Some(page) = self.can(Abilities::WATCH) else { return };
        if needs == self.needs {
            return;
        }
        self.viewer.watch(&Watch {
            page,
            frames: needs.cost.frames,
            costs: needs.cost.costs,
            elements: needs.elements,
            element: needs.element,
            mark: needs.mark,
            cascade: needs.cascade.clone(),
            motion: needs.motion,
            events: needs.events,
        });
        self.needs = Needs {
            cost: crate::reflector::cost::CostWatch {
                again: false,
                ..needs.cost
            },
            ..needs
        };
    }

    /// While Pick is on, asks which element is under the pointer over the captured frame, one ask at a time.
    fn point(&mut self, doc: &Document) {
        if !self.reflector.picking() {
            (self.pointed, self.pointing) = (None, None);
            return;
        }
        let Some(page) = self.can(Abilities::WATCH).filter(|_| self.pointing.is_none()) else {
            return;
        };
        let at = doc
            .pointer(User::FIRST)
            .filter(|_| {
                doc.hovered(User::FIRST)
                    .is_some_and(|n| doc.tree().is_inside(n, self.parts.frame))
            })
            .and_then(|p| self.on_page(doc, p.x, p.y));
        if at.is_none() || at == self.pointed {
            return;
        }
        self.pointed = at;
        if let Some((x, y)) = at
            && !self.reflector.hover_elsewhere(x, y)
        {
            self.pointing = Some(
                self.viewer
                    .pick(page, x, y, PickBy::when(self.reflector.picks_painted())),
            );
        }
    }

    fn input(&mut self, doc: &mut Document) {
        let events = self.events.read(doc).to_vec();
        for e in events {
            let tree = doc.tree();
            let on = |part: NodeId| tree.is_inside(e.node, part);
            match e.kind {
                EventKind::Activated if on(self.parts.capture) => self.capture(),
                EventKind::Activated if on(self.parts.pages) => {
                    let i = tree.children(self.parts.pages).position(|n| tree.is_inside(e.node, n));
                    if let Some(page) = i.and_then(|i| self.viewer.pages().get(i).cloned()) {
                        self.show(doc, page);
                    }
                }
                EventKind::Activated if on(self.parts.undo) => self.undo(),
                EventKind::Activated if on(self.parts.outline) => self.outlined = !self.outlined,
                EventKind::Submitted if e.node == self.parts.change => {
                    let text = doc.value(e.node).unwrap_or_default().to_owned();
                    if !text.trim().is_empty() {
                        self.change(&read_change(&text));
                    }
                }
                EventKind::Press { x, y } if on(self.parts.frame) => {
                    let Some((x, y)) = self.on_page(doc, x, y) else {
                        continue;
                    };
                    self.pointing = None;
                    if self.reflector.pick_elsewhere(x, y) {
                        continue;
                    }
                    if let Some(page) = self.can(Abilities::WATCH) {
                        self.picking = Some(
                            self.viewer
                                .pick(page, x, y, PickBy::when(self.reflector.picks_painted())),
                        );
                    }
                }
                _ => {}
            }
        }
    }

    /// Where on the page a point of the document is, over the captured frame.
    fn on_page(&self, doc: &Document, x: f32, y: f32) -> Option<(f32, f32)> {
        let shot = self.shot.as_ref()?;
        let r = doc.element_rect(self.parts.frame).filter(|r| r.w > 0.0 && r.h > 0.0)?;
        Some(((x - r.x) / r.w * shot.size.0, (y - r.y) / r.h * shot.size.1))
    }

    fn hear(&mut self, doc: &mut Document, event: ViewerEvent) {
        match event {
            ViewerEvent::Connected => {
                if let Some(DeviceInfo { app, system, ruin, .. }) = self.viewer.device() {
                    write(doc, self.parts.app, app);
                    write(doc, self.parts.system, &format!("{system} · Ruin {ruin}"));
                }
                self.find_page(doc, true);
            }
            ViewerEvent::Pages => self.find_page(doc, false),
            ViewerEvent::Captured { ask, capture, .. } => {
                // One asked for before another page was picked is that page's.
                if self.asked != Some(ask) {
                    return;
                }
                self.asked = None;
                let image = capture.render();
                let scale = capture.page.scale.max(f32::MIN_POSITIVE);
                let size = (image.width as f32 / scale, image.height as f32 / scale);
                self.drop_shot(doc);
                if let Ok(image) = Image::from_rgba8(image.width, image.height, image.pixels) {
                    self.shots += 1;
                    let src = format!("ruin-remote:{}", self.shots);
                    doc.set_image(&src, Arc::new(image));
                    doc.set_attr(self.parts.shot, "src", Some(&src));
                    self.shot = Some(Shot { size, src });
                }
                self.reflector.show_capture(*capture);
            }
            ViewerEvent::Frames { page, missed, reports } if self.is_shown(page) => {
                self.missed = self.missed.saturating_add(missed);
                self.reflector.show_frames(reports);
            }
            ViewerEvent::Elements {
                page,
                lines,
                problems,
                focused,
            } if self.is_shown(page) => self.reflector.show_elements(lines, problems, focused),
            ViewerEvent::Element { page, node, details } if self.is_shown(page) => {
                self.reflector.show_details(node, *details);
            }
            ViewerEvent::Cascade {
                page,
                node,
                text,
                links,
            } if self.is_shown(page) => self.reflector.show_cascade(node, text, links),
            ViewerEvent::Motion { page, node, text } if self.is_shown(page) => self.reflector.show_motion(node, text),
            ViewerEvent::Events { page, missed, events } if self.is_shown(page) => {
                self.reflector.show_events(missed, events);
            }
            ViewerEvent::Picked { ask, node, .. } if self.picking == Some(ask) => {
                self.picking = None;
                if let Some(node) = node {
                    self.reflector.picked(node);
                    self.revealing = true;
                }
            }
            ViewerEvent::Picked { ask, node, .. } if self.pointing == Some(ask) => {
                self.pointing = None;
                if let Some(node) = node.filter(|&n| self.reflector.selected() != Some(n)) {
                    self.reflector.picked(node);
                    self.revealing = true;
                }
            }
            ViewerEvent::Changed { ask, .. } if self.changing == Some(ask) => {
                self.changing = None;
                self.capture();
            }
            // Of a page looked at before, or of an ask that another came after.
            ViewerEvent::Changed { .. }
            | ViewerEvent::Frames { .. }
            | ViewerEvent::Elements { .. }
            | ViewerEvent::Element { .. }
            | ViewerEvent::Cascade { .. }
            | ViewerEvent::Motion { .. }
            | ViewerEvent::Events { .. }
            | ViewerEvent::Picked { .. } => {}
            ViewerEvent::Failed { ask, why } if self.changing == Some(ask) => {
                self.changing = None;
                self.wrong = Some(why);
            }
            ViewerEvent::Failed { ask, .. } if self.pointing == Some(ask) => self.pointing = None,
            ViewerEvent::Failed { ask, why } => {
                if self.asked == Some(ask) {
                    self.asked = None;
                    self.say(doc, &format!("Couldn't capture the frame: {why}."), true);
                }
            }
            ViewerEvent::Refused(why) => self.ended = Some(RemoteEnd::Refused(why)),
            ViewerEvent::Closed(why) => self.ended = Some(RemoteEnd::Closed(why)),
        }
    }

    /// Names the picked element beside the field that changes it, once the device said what it is.
    fn show_target(&mut self, doc: &mut Document) {
        // The frame above keeps its place as elements are picked.
        doc.set_class(self.parts.try_it, "none", self.can(Abilities::CHANGE).is_none());
        doc.set_class(self.parts.outline, "on", self.outlined);
        let target = self.reflector.selected_name();
        write(doc, self.parts.target, target.as_deref().unwrap_or("Nothing picked"));
    }

    fn is_shown(&self, page: u32) -> bool {
        self.shown.as_ref().is_some_and(|s| s.id == page)
    }

    /// Finds the page looked into among those the app shows now, by its name when the app is `new`, or takes the first.
    fn find_page(&mut self, doc: &mut Document, new: bool) {
        let pages = self.viewer.pages();
        let last = self.shown.as_ref();
        let same = pages.iter().find(|p| last.is_some_and(|l| p.name == l.name));
        let there = same.is_some();
        let Some(page) = same.or(pages.first()).cloned() else {
            self.shown = None;
            return self.show_pages(doc);
        };
        if there && !new {
            self.shown = Some(page);
            self.show_pages(doc);
        } else {
            self.show(doc, page);
        }
    }

    /// Writes the pages the app shows, a button each, when there's more than one to pick from.
    fn show_pages(&mut self, doc: &mut Document) {
        let old: Vec<NodeId> = doc.tree().children(self.parts.pages).collect();
        for n in old {
            _ = doc.remove(n);
        }
        let pages = self.viewer.pages();
        for page in pages.iter().filter(|_| pages.len() > 1) {
            let Ok(new) = doc.create_element(self.parts.pages, None, "button", &[("class", "act")]) else {
                return;
            };
            write(doc, new, &page.name);
            doc.set_class(new, "on", self.shown.as_ref().is_some_and(|s| s.id == page.id));
        }
        let can = self.shown.is_some() && self.viewer.device().is_some_and(|d| d.can.has(Abilities::CAPTURE));
        doc.set_class(self.parts.capture, "none", !can);
    }

    fn drop_shot(&mut self, doc: &mut Document) {
        if let Some(shot) = self.shot.take() {
            doc.set_attr(self.parts.shot, "src", None);
            doc.remove_image(&shot.src);
        }
    }

    /// Fits the captured frame into its side of the window, and outlines what's picked in it.
    fn place(&mut self, doc: &mut Document) {
        let stage = doc.element_rect(self.parts.stage).unwrap_or_default();
        let Some(shot) = &self.shot else {
            doc.set_attr(self.parts.frame, "style", None);
            return;
        };
        let (w, h) = (shot.size.0.max(1.0), shot.size.1.max(1.0));
        let room = ((stage.w - 2.0 * MARGIN) / w).min((stage.h - 2.0 * MARGIN) / h);
        // Its own size at most: a pixel of the page is a pixel here.
        let k = room.clamp(0.01, 1.0);
        let (x, y) = (((stage.w - w * k) / 2.0).round(), ((stage.h - h * k) / 2.0).round());
        let style = format!(
            "display:block;left:{x}px;top:{y}px;width:{}px;height:{}px",
            w * k,
            h * k
        );
        set_style(doc, self.parts.frame, &style);
        let mark = self.reflector.highlight_elsewhere();
        let mark = mark.map(|r| Rect::new(r.x * k, r.y * k, r.w * k, r.h * k));
        if mark != self.marked {
            self.marked = mark;
            let style = match mark {
                Some(r) => format!(
                    "display:block;left:{}px;top:{}px;width:{}px;height:{}px",
                    r.x, r.y, r.w, r.h
                ),
                None => "display:none".to_owned(),
            };
            set_style(doc, self.parts.mark, &style);
        }
    }

    /// Says how the link is doing.
    fn tell(&mut self, doc: &mut Document) {
        let megabytes = |n: usize| n as f64 / 1e6;
        let (said, bad) = match (&self.ended, self.viewer.progress(), self.asked) {
            (Some(RemoteEnd::Refused(why)), ..) => (format!("Not let in: {why}."), true),
            (Some(RemoteEnd::Closed(why)), ..) => (format!("Not connected: {why}."), true),
            (None, Some((here, all)), Some(_)) if all > 1 << 20 => (
                format!(
                    "Receiving the frame: {:.1} of {:.1} MB.",
                    megabytes(here),
                    megabytes(all)
                ),
                false,
            ),
            (None, ..) if self.wrong.is_some() => {
                let why = self.wrong.as_deref().unwrap_or_default();
                (format!("Not changed: {why}"), true)
            }
            (None, _, Some(_)) => ("Waiting for the page's next frame.".to_owned(), false),
            (None, _, None) if self.viewer.device().is_none() => return,
            (None, _, None) => match (&self.shown, &self.shot) {
                (None, _) => ("The app shows no pages.".to_owned(), false),
                (Some(p), Some(_)) => {
                    let mut said = format!("{} · {}x{} at {}x", p.name, p.size.0, p.size.1, p.scale);
                    if self.missed > 0 {
                        said += &format!(" · the link was too slow for {} frames", self.missed);
                    }
                    (said, false)
                }
                // What went wrong stays said.
                (Some(_), None) => return,
            },
        };
        self.say(doc, &said, bad);
    }

    fn say(&mut self, doc: &mut Document, what: &str, bad: bool) {
        if self.said != what {
            self.said = what.to_owned();
            write(doc, self.parts.status, what);
            doc.set_class(self.parts.status, "bad", bad);
        }
        let empty = if self.shot.is_some() { "" } else { what };
        write(doc, self.parts.empty, empty);
    }
}

/// What was typed to change the picked element: `.class` puts a class on it and `-.class` takes it off, `name=value` sets
/// an attribute, and anything else is declarations.
fn read_change(text: &str) -> Change {
    let text = text.trim();
    let class = |name: &str, on| Change::Class {
        name: name.to_owned(),
        on,
    };
    if let Some(name) = text.strip_prefix("-.") {
        return class(name, false);
    }
    if let Some(name) = text.strip_prefix('.') {
        return class(name, true);
    }
    match text.split_once('=') {
        // `background: url(a.png?b=c)` is a declaration.
        Some((name, value)) if !name.contains([':', '(', ' ']) => Change::Attr {
            name: name.to_owned(),
            value: Some(value.trim_matches('"').to_owned()),
        },
        _ => Change::Style(text.to_owned()),
    }
}

/// `site`, if its file is one to open here.
fn file_here(site: CodeSite) -> Result<CodeSite, String> {
    let file = tidy_path(&site.file);
    // An option of the editor's, or a file on another computer, which Windows would sign in to for a look.
    if file.starts_with('-') || file.starts_with("//") {
        return Err(format!("{file} isn't a file on this computer"));
    }
    if !std::path::Path::new(&file).is_file() {
        return Err(format!(
            "{file} isn't here: start the inspector in the folder the app was built in"
        ));
    }
    Ok(site)
}

/// Makes `text` all the text of `node`, an element of this document that holds nothing else.
fn write(doc: &mut Document, node: NodeId, text: &str) {
    if doc.tree().children(node).next().is_some() {
        doc.set_text(node, text);
    } else if !text.is_empty() {
        _ = doc.create_text(node, None, text);
    }
}

fn set_style(doc: &mut Document, node: NodeId, style: &str) {
    doc.set_attr(node, "style", Some(style));
}

#[cfg(test)]
mod tests;
