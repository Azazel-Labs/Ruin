//! The four front ends as the tests drive them: each with a page of its own, its values, and what it shows.

use std::fmt::Write;

use ruin::components::{PropsView, Sort};
use ruin::document::{Button, Document, Input, KeyEvent, NodeId, Pointer, User, Viewport};
use ruin::{im, widgets};

use super::{BuildC, BuildIm, BuildWidgets, CValues, LAYOUT, Step, Values, Vars, str};
use crate::document::{RuinDocument, handle_of, ruin_document_free, ruin_document_from_html};
use crate::ffi::{RUIN_CHANGED, RUIN_OK};
use crate::immediate::{RuinIm, ruin_im_frame, ruin_im_free, ruin_im_new};
use crate::immediate_captions::*;
use crate::immediate_collections::{RUIN_NO_SELECTION, RuinSort};
use crate::immediate_props::RuinPropsView;
use crate::immediate_toasts::{
    RUIN_TOAST_LEVEL_ERROR, RuinToasts, ruin_toasts_free, ruin_toasts_new, ruin_toasts_show, ruin_toasts_show_with,
};
use crate::strings::{ruin_string_free, ruin_string_new};

const PAGE: &str = r#"<html><head><style>body { margin: 0 }</style></head><body><div id="ui"></div></body></html>"#;

/// What moves on its own stands still, and what fills the room it's given has some.
const STILL: &str = ".ru-root * { transition: none } .ru-log, .ru-table { height: 120px; flex: none } \
                     .ru-dock, .ru-root > .ru-split { height: 300px; flex: none }";

/// The frames drawn after each thing the user does: enough for a popup to be placed, a list to be measured and a
/// focus asked for in one frame to come in the next.
const SETTLE: u32 = 5;

/// A front end with one control built in it.
pub(super) trait Side {
    fn name(&self) -> &'static str;
    fn doc(&mut self) -> &mut Document;
    /// Handles the input and builds the next frame, as a program's loop does. The page is updated after it.
    fn frame(&mut self);
    fn values(&self) -> Values;
}

pub(super) struct SideIm {
    doc: Document,
    cx: im::Context,
    values: Values,
    build: BuildIm,
}

impl SideIm {
    pub(super) fn new(build: BuildIm) -> SideIm {
        let mut doc = Document::from_html("parity.html", PAGE);
        let root = doc.element_by_id("ui").unwrap();
        let cx = im::Context::mount(&mut doc, root).unwrap();
        doc.set_stylesheet("still", STILL);
        SideIm {
            doc,
            cx,
            values: Values::default(),
            build,
        }
    }
}

impl Side for SideIm {
    fn name(&self) -> &'static str {
        "ruin::im"
    }

    fn doc(&mut self) -> &mut Document {
        &mut self.doc
    }

    fn frame(&mut self) {
        let (build, values) = (self.build, &mut self.values);
        self.cx.frame(&mut self.doc, |ui| build(ui, values));
        assert!(self.cx.problems().is_empty(), "{:?}", self.cx.problems());
    }

    fn values(&self) -> Values {
        self.values.clone()
    }
}

pub(super) struct SideWidgets {
    name: &'static str,
    doc: Document,
    ui: widgets::Ui,
    vars: Vars,
}

impl SideWidgets {
    pub(super) fn new(name: &'static str, build: BuildWidgets) -> SideWidgets {
        let mut doc = Document::from_html("parity.html", PAGE);
        let root = doc.element_by_id("ui").unwrap();
        let mut ui = widgets::Ui::mount(&mut doc, root).unwrap();
        doc.set_stylesheet("still", STILL);
        let vars = Vars::new(&ui);
        build(&mut ui, &mut doc, root, &vars);
        SideWidgets { name, doc, ui, vars }
    }
}

impl Side for SideWidgets {
    fn name(&self) -> &'static str {
        self.name
    }

    fn doc(&mut self) -> &mut Document {
        &mut self.doc
    }

    fn frame(&mut self) {
        self.ui.update(&mut self.doc);
    }

    fn values(&self) -> Values {
        self.vars.values()
    }
}

pub(super) struct SideC {
    doc: *mut RuinDocument,
    im: *mut RuinIm,
    values: Box<CValues>,
    build: BuildC,
}

impl SideC {
    pub(super) fn new(build: BuildC) -> SideC {
        // SAFETY: the page and the texts are readable for the lengths given, and the handles are freed in drop.
        unsafe {
            let doc = ruin_document_from_html(str(PAGE));
            let root = handle_of((*doc).doc.element_by_id("ui").unwrap());
            let im = ruin_im_new(doc, root);
            assert!(!im.is_null());
            (*doc).doc.set_stylesheet("still", STILL);
            let v = Values::default();
            let text = |s: &str| ruin_string_new(str(s));
            let values = Box::new(CValues {
                on: v.on,
                choice: v.choice,
                amount: v.amount,
                number: v.number,
                at: v.at,
                text: text(&v.text),
                two: v.two,
                three: v.three,
                four: v.four,
                flags: std::array::from_fn(|i| v.flags.get(i).copied().unwrap_or_default()),
                flag_count: v.flags.len(),
                clicks: v.clicks,
                row: RUIN_NO_SELECTION,
                sort: RuinSort {
                    column: RUIN_NO_SELECTION,
                    descending: false,
                },
                widths: v.widths,
                view: RuinPropsView {
                    split: 0.0,
                    modified_only: false,
                    filter: ruin_string_new(str("")),
                },
                layout: text(LAYOUT),
                toasts: c_toasts(),
                captions: c_captions(),
            });
            SideC { doc, im, values, build }
        }
    }
}

/// The toasts of [`Values`], as C makes them.
unsafe fn c_toasts() -> *mut RuinToasts {
    let t = ruin_toasts_new();
    // SAFETY: the list was just made, and the texts are readable for the lengths given.
    unsafe {
        assert_eq!(ruin_toasts_show(t, str("Saved")), RUIN_OK);
        let null = std::ptr::null_mut();
        let stays = ruin_toasts_show_with(t, str("No signal"), RUIN_TOAST_LEVEL_ERROR, f64::INFINITY, null);
        assert_eq!(stays, RUIN_OK);
    }
    t
}

/// The captions of [`Values`], as C makes them.
unsafe fn c_captions() -> *mut RuinCaptions {
    let c = ruin_captions_new();
    // SAFETY: the list was just made, and the texts are readable for the lengths given.
    unsafe {
        assert_eq!(ruin_captions_set_size(c, RUIN_CAPTION_SIZE_LARGE), RUIN_CHANGED);
        assert_eq!(ruin_captions_set_background(c, 0.5), RUIN_CHANGED);
        assert_eq!(ruin_captions_show(c, str("Mara"), str("Run!")), RUIN_OK);
        let null = std::ptr::null_mut();
        let stays = ruin_captions_show_for(c, str(""), str("[wind howls]"), f64::INFINITY, null);
        assert_eq!(stays, RUIN_OK);
    }
    c
}

impl Drop for SideC {
    fn drop(&mut self) {
        // SAFETY: new made these, and nothing uses them after.
        unsafe {
            ruin_im_free(self.im);
            ruin_document_free(self.doc);
            ruin_string_free(self.values.text);
            ruin_string_free(self.values.view.filter);
            ruin_string_free(self.values.layout);
            ruin_toasts_free(self.values.toasts);
            ruin_captions_free(self.values.captions);
        }
    }
}

impl Side for SideC {
    fn name(&self) -> &'static str {
        "C"
    }

    fn doc(&mut self) -> &mut Document {
        // SAFETY: the document lives as long as self, which is borrowed for as long as the result.
        unsafe { &mut (*self.doc).doc }
    }

    fn frame(&mut self) {
        let values: *mut CValues = &raw mut *self.values;
        // SAFETY: the handles are live, and every builder takes its data as the CValues this is.
        let status = unsafe { ruin_im_frame(self.im, self.doc, Some(self.build), values.cast()) };
        assert_eq!(status, RUIN_OK);
    }

    fn values(&self) -> Values {
        let v = &self.values;
        let index = |i: usize| (i != RUIN_NO_SELECTION).then_some(i);
        // SAFETY: the strings live as long as self, and nothing else uses them now.
        let text = |s: *mut crate::strings::RuinString| unsafe { (*s).value.clone() };
        Values {
            on: v.on,
            choice: v.choice,
            amount: v.amount,
            number: v.number,
            at: v.at,
            text: text(v.text),
            two: v.two,
            three: v.three,
            four: v.four,
            flags: v.flags[..v.flag_count].to_vec(),
            clicks: v.clicks,
            row: index(v.row),
            sort: Sort {
                column: index(v.sort.column),
                descending: v.sort.descending,
            },
            widths: v.widths,
            view: PropsView {
                split: Some(v.view.split).filter(|&s| s > 0.0),
                modified_only: v.view.modified_only,
                filter: text(v.view.filter),
            },
            layout: text(v.layout).parse().unwrap(),
            // SAFETY: as the strings.
            toasts: unsafe { (*v.toasts).value.clone() },
            // SAFETY: as the strings.
            captions: unsafe { (*v.captions).value.clone() },
        }
    }
}

fn frames(side: &mut dyn Side, n: u32) {
    for _ in 0..n {
        side.frame();
        side.doc().update(Viewport {
            width: 640.0,
            height: 480.0,
            auto_height: false,
        });
    }
}

/// Does `step` on the page, or first builds it with none, and draws the frames that follow.
pub(super) fn take(side: &mut dyn Side, step: Option<&Step>) -> Result<(), String> {
    fn input(side: &mut dyn Side, input: Input<'_>) {
        side.doc().input(User::FIRST, input);
        frames(side, 1);
    }
    fn press(side: &mut dyn Side, on: &str, by: (f32, f32), button: Button) -> Result<(), String> {
        let (x, y) = middle(side.doc(), on)?;
        let mut pointer = Pointer::mouse(x, y);
        input(side, Input::PointerMove(pointer));
        input(side, Input::PointerDown { pointer, button });
        if by != (0.0, 0.0) {
            for part in [0.5, 1.0] {
                pointer = Pointer::mouse(x + by.0 * part, y + by.1 * part);
                input(side, Input::PointerMove(pointer));
            }
        }
        input(side, Input::PointerUp { pointer, button });
        // What the page moved under a pointer that rests is hovered once it moves ("Status" in design.md): until then
        // it's what was there, which immediate mode may have made into another row.
        frames(side, SETTLE);
        input(side, Input::PointerMove(pointer));
        Ok(())
    }
    /// A press with the key named held down.
    fn held(side: &mut dyn Side, on: &str, key: &str) -> Result<(), String> {
        input(side, Input::Key(KeyEvent::down(key, "")));
        let done = press(side, on, (0.0, 0.0), Button::Primary);
        input(side, Input::Key(KeyEvent::up(key, "")));
        done
    }
    fn key(side: &mut dyn Side, key: ruin::document::Key, shift: bool) {
        for down in [true, false] {
            input(side, Input::Nav { key, down, shift });
        }
    }
    match step {
        None => {}
        Some(&Step::Click(on)) => press(side, on, (0.0, 0.0), Button::Primary)?,
        Some(&Step::RightClick(on)) => press(side, on, (0.0, 0.0), Button::Secondary)?,
        Some(&Step::Drag(on, x, y)) => press(side, on, (x, y), Button::Primary)?,
        Some(&Step::CtrlClick(on)) => held(side, on, "Control")?,
        Some(&Step::ShiftClick(on)) => held(side, on, "Shift")?,
        Some(&Step::Hover(on)) => {
            let (x, y) = middle(side.doc(), on)?;
            input(side, Input::PointerMove(Pointer::mouse(x, y)));
        }
        Some(&Step::Key(k)) => key(side, k, false),
        Some(&Step::ShiftKey(k)) => key(side, k, true),
        Some(&Step::Type(text)) => input(side, Input::Text(text)),
        Some(&Step::Wait(n)) => frames(side, n),
        Some(&Step::Seconds(s)) => {
            let now = side.doc().time();
            side.doc().set_time(now + s);
        }
        Some(&Step::Both(a, b)) => {
            take(side, Some(a))?;
            take(side, Some(b))?;
        }
    }
    frames(side, SETTLE);
    Ok(())
}

/// The middle of the element named `on`, as [`Step`] says, among those shown.
fn middle(doc: &Document, on: &str) -> Result<(f32, f32), String> {
    let tree = doc.tree();
    let (class, nth) = match on.strip_prefix('.') {
        Some(c) => c
            .split_once(':')
            .map_or((Some(c), 0), |(c, n)| (Some(c), n.parse().unwrap())),
        None => (None, 0),
    };
    let atom = class.and_then(|c| doc.atoms().get(c));
    let is = |n: NodeId| match class {
        Some(_) => atom.is_some_and(|a| tree.element(n).is_some_and(|e| e.has_class(a))),
        None => tree.element(n).is_some() && own_text(doc, n) == on,
    };
    let mut found = tree.descendants(tree.root()).filter(|&n| is(n)).filter_map(|n| {
        let r = doc.drawn_rect(n).filter(|r| r.w > 0.0 && r.h > 0.0)?;
        Some((r.x + r.w * 0.5, r.y + r.h * 0.5))
    });
    found.nth(nth).ok_or_else(|| format!("nothing shown is {on:?}"))
}

/// The text straight in element `n`.
fn own_text(doc: &Document, n: NodeId) -> String {
    let tree = doc.tree();
    let mut text = String::new();
    for c in tree.children(n) {
        text.push_str(tree.get(c).and_then(|c| c.text()).unwrap_or_default());
    }
    text.trim().to_owned()
}

/// Everything about the page that the front ends must agree on: the values, the elements shown (each one's tag,
/// classes, text and place), and what a screen reader is told.
pub(super) fn state(side: &mut dyn Side) -> String {
    let mut out = String::new();
    let mut values = side.values();
    // A layout's text is what C has of it: the options a program gives it in each frame aren't in it.
    let layout = std::mem::take(&mut values.layout);
    // Their ids are never the same twice.
    let toasts = std::mem::take(&mut values.toasts);
    let toasts: Vec<_> = toasts.iter().map(|(_, t)| t).collect();
    let captions = std::mem::take(&mut values.captions);
    let captions: Vec<_> = captions.iter().map(|(_, c)| c).collect();
    _ = writeln!(
        out,
        "{values:#?}\nlayout {layout}\ntoasts {toasts:?}\ncaptions {captions:?}"
    );
    let doc = side.doc();
    if let Some(s) = doc.selection(User::FIRST) {
        _ = writeln!(out, "selected {} to {}", s.anchor, s.caret);
    }
    let root = doc.element_by_id("ui").unwrap();
    // Popups are over the rest of the page, wherever in it a front end keeps them.
    let mut over = vec![root];
    let mut at = 0;
    while let Some(&n) = over.get(at) {
        shown(doc, n, 0, &mut over, &mut out);
        at += 1;
    }
    let mut access = doc.access_tree(User::FIRST).snapshot();
    if over[1..].iter().any(|&n| doc.drawn_rect(n).is_some()) {
        // For the same reason, by what's in it and not by where.
        let mut lines: Vec<_> = access.lines().collect();
        lines.sort_unstable();
        access = lines.join("\n");
    }
    if !out.contains("<div ru-td>") {
        return out + &access;
    }
    // The text in a cell, which immediate mode has a paragraph of.
    for l in access.lines().filter(|l| l.trim() != "- paragraph") {
        _ = writeln!(out, "{}", if l.trim().starts_with("- text") { l.trim() } else { l });
    }
    out
}

/// Whether `n` is straight in a table's cell.
fn in_cell(doc: &Document, n: NodeId) -> bool {
    let tree = doc.tree();
    let cell = doc.atoms().get("ru-td");
    let parent = tree.get(n).and_then(|n| n.parent()).and_then(|p| tree.element(p));
    cell.is_some_and(|c| parent.is_some_and(|p| p.has_class(c)))
}

/// Writes the elements shown in `n`: immediate mode doesn't build what's closed, which the widgets keep hidden.
fn shown(doc: &Document, n: NodeId, depth: usize, over: &mut Vec<NodeId>, out: &mut String) {
    let tree = doc.tree();
    let Some(e) = tree.element(n) else { return };
    let mut below = depth;
    if let Some(r) = doc.drawn_rect(n) {
        let mut classes: Vec<_> = e.classes.iter().map(|&c| doc.atoms().name(c)).collect();
        classes.sort_unstable();
        let mut tag = doc.atoms().name(e.tag);
        // The retained lists keep their rows in a plain element, and no space where there are no rows to stand for.
        let plain = classes.is_empty() && tag == "div" || classes == ["ru-space"] && r.h == 0.0;
        // A cell of theirs is a text; immediate mode's holds widgets, here one of text.
        match classes[..] {
            ["nolabel", "ru-td"] => _ = classes.remove(0),
            ["ru-label" | "ru-text"] if in_cell(doc, n) => (tag, classes) = ("text", Vec::new()),
            _ => {}
        }
        if plain {
            for c in tree.children(n) {
                shown(doc, c, depth, over, out);
            }
            return;
        }
        let round = |v: f32| (v * 10.0).round() / 10.0;
        _ = writeln!(
            out,
            "{:w$}<{} {}> {:?} at {} {}, {} x {}",
            "",
            tag,
            classes.join(" "),
            own_text(doc, n),
            round(r.x),
            round(r.y),
            round(r.w),
            round(r.h),
            w = depth * 2,
        );
        below += 1;
    }
    for c in tree.children(n) {
        let popup = doc.atoms().get("ru-popup");
        if popup.is_some_and(|p| tree.element(c).is_some_and(|e| e.has_class(p))) {
            over.push(c);
        } else {
            shown(doc, c, below, over, out);
        }
    }
}
