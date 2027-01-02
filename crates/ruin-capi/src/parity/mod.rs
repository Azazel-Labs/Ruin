//! Ruin's front ends, held to the same controls: immediate mode (`ruin::im`), the retained widgets
//! (`ruin::widgets`), `ui!`'s markup, and C.
//!
//! [`rows::all`] lists every control with what builds it in each. The tests here build each one every way, put it
//! through the same clicks, drags and keys, and fail unless all of them show the same page, tell a screen reader the
//! same, and leave the same values. A front end without a control says why ([`no`]), and a front end's function that
//! no control lists, and [`names`] doesn't explain, fails too: so nothing new comes to one front end alone unnoticed.
//!
//! The table in docs/design.md is written from the same list. After changing it, run
//! `RUIN_PARITY_WRITE=1 cargo test -p ruin-capi parity` and commit the document.

/// A C program's callback that builds with `ui` what `v`, its [`CValues`], holds.
macro_rules! c {
    (|$ui:ident, $v:ident| $body:block) => {{
        unsafe extern "C" fn build($ui: *mut crate::immediate::RuinUi, $v: *mut std::ffi::c_void) {
            let $v = $v.cast::<super::CValues>();
            // SAFETY: the tests hand every callback the builder of the frame and the page's own CValues, which
            // nothing else uses during it.
            unsafe { $body }
        }
        build
    }};
}

mod basic;
mod docs;
mod frames;
mod lists;
mod menus;
mod messages;
mod names;
mod props;
mod rows;
mod sides;
mod tools;

use std::ffi::c_void;
use std::fmt::Write;

use ruin::components::dock::DockLayout;
use ruin::components::{Caption, CaptionSize, Captions, Level, PropsView, Sort, Toast, Toasts};
use ruin::document::{Document, NodeId};
use ruin::widgets::Var;
use ruin::{im, widgets};

use crate::immediate::RuinUi;
use crate::immediate_captions::RuinCaptions;
use crate::immediate_toasts::RuinToasts;
use crate::strings::RuinString;
use sides::{Side, SideC, SideIm, SideWidgets};

/// A line of the table: a control, or a few that are one idea.
struct Row {
    name: &'static str,
    /// What there is to say of it, in Markdown.
    about: &'static str,
    /// What's still to come to all the front ends.
    next: &'static str,
    parts: Vec<Part>,
}

/// One control, or one thing a control does, built the same in each front end.
struct Part {
    what: &'static str,
    im: Way<BuildIm>,
    widgets: Way<BuildWidgets>,
    /// `ui!`, by the names it has for widgets.
    markup: Way<BuildWidgets>,
    c: Way<BuildC>,
    steps: &'static [Step],
}

type BuildIm = fn(&mut im::Ui<'_>, &mut Values);
type BuildWidgets = fn(&mut widgets::Ui, &mut Document, NodeId, &Vars);
type BuildC = unsafe extern "C" fn(*mut RuinUi, *mut c_void);

/// How a front end builds a control.
enum Way<F> {
    /// With these functions, as the builder does.
    Has(&'static [&'static str], F),
    /// Not at all, because of this.
    No(&'static str),
}

/// A front end has the control, in `names`.
const fn has<F>(names: &'static [&'static str], build: F) -> Way<F> {
    Way::Has(names, build)
}

/// A front end doesn't have the control, and `why` that is right, or what it waits for.
const fn no<F>(why: &'static str) -> Way<F> {
    Way::No(why)
}

/// What the user does. An element is named by its text, or as `.class`, or `.class:1` for the second with it.
#[derive(Clone, Copy, Debug)]
enum Step {
    Click(&'static str),
    /// A click with Ctrl held, or with Shift.
    CtrlClick(&'static str),
    ShiftClick(&'static str),
    RightClick(&'static str),
    Hover(&'static str),
    /// Pressed, moved this far and let go.
    Drag(&'static str, f32, f32),
    Key(ruin::document::Key),
    ShiftKey(ruin::document::Key),
    Type(&'static str),
    /// Nothing, for this many frames.
    Wait(u32),
    /// The clock goes on by this much.
    Seconds(f64),
    /// One and then the other, compared after both: for what the first leaves different on purpose.
    Both(&'static Step, &'static Step),
}

/// What the controls edit: each uses what it needs of it, and all of it's compared after each step.
#[derive(Clone, Debug, PartialEq)]
struct Values {
    on: bool,
    choice: i32,
    amount: f32,
    number: f64,
    at: usize,
    text: String,
    two: [f32; 2],
    three: [f32; 3],
    four: [f32; 4],
    flags: Vec<bool>,
    clicks: u32,
    row: Option<usize>,
    sort: Sort,
    widths: [f32; 2],
    view: PropsView,
    layout: DockLayout,
    toasts: Toasts,
    captions: Captions,
}

impl Default for Values {
    fn default() -> Values {
        Values {
            on: false,
            choice: 2,
            amount: 0.5,
            number: 3.0,
            at: 1,
            text: "Ada".to_owned(),
            two: [1.0, 2.0],
            three: [0.2, 0.4, 0.6],
            four: [0.8, 0.6, 0.4, 1.0],
            flags: vec![true, false, false],
            clicks: 0,
            row: None,
            sort: Sort::default(),
            widths: [120.0, 90.0],
            view: PropsView::default(),
            layout: LAYOUT.parse().expect("a layout"),
            toasts: toasts(),
            captions: captions(),
        }
    }
}

/// The dock the values start with.
const LAYOUT: &str = "h0.5([A|B],[C])";

/// The toasts the values start with: one that goes by itself, and one that stays.
fn toasts() -> Toasts {
    let mut t = Toasts::new();
    t.show("Saved");
    t.show(Toast::new("No signal").level(Level::Error).stays());
    t
}

/// The captions the values start with: one that goes by itself, and one that stays, as a player set them.
fn captions() -> Captions {
    let mut c = Captions::new();
    c.set_size(CaptionSize::Large);
    c.set_background(0.5);
    c.show(Caption::new("Run!").speaker("Mara"));
    c.show(Caption::new("[wind howls]").stays());
    c
}

/// [`Values`], for the retained widgets to follow.
struct Vars {
    on: Var<bool>,
    choice: Var<i32>,
    amount: Var<f32>,
    number: Var<f64>,
    at: Var<usize>,
    text: Var<String>,
    two: Var<[f32; 2]>,
    three: Var<[f32; 3]>,
    four: Var<[f32; 4]>,
    flags: Var<Vec<bool>>,
    clicks: Var<u32>,
    row: Var<Option<usize>>,
    sort: Var<Sort>,
    columns: Var<Vec<widgets::Column>>,
    view: Var<PropsView>,
    layout: Var<DockLayout>,
    toasts: Var<Toasts>,
    captions: Var<Captions>,
    /// Whether what opens is open. Immediate mode keeps that itself, so it isn't compared but by what shows.
    open: Var<bool>,
}

impl Vars {
    fn new(ui: &widgets::Ui) -> Vars {
        let v = Values::default();
        Vars {
            on: ui.var(v.on),
            choice: ui.var(v.choice),
            amount: ui.var(v.amount),
            number: ui.var(v.number),
            at: ui.var(v.at),
            text: ui.var(v.text),
            two: ui.var(v.two),
            three: ui.var(v.three),
            four: ui.var(v.four),
            flags: ui.var(v.flags),
            clicks: ui.var(v.clicks),
            row: ui.var(v.row),
            sort: ui.var(v.sort),
            columns: ui.var(columns(v.widths)),
            view: ui.var(v.view),
            layout: ui.var(v.layout),
            toasts: ui.var(v.toasts),
            captions: ui.var(v.captions),
            open: ui.var(false),
        }
    }

    fn values(&self) -> Values {
        Values {
            on: self.on.peek(),
            choice: self.choice.peek(),
            amount: self.amount.peek(),
            number: self.number.peek(),
            at: self.at.peek(),
            text: self.text.peek(),
            two: self.two.peek(),
            three: self.three.peek(),
            four: self.four.peek(),
            flags: self.flags.peek(),
            clicks: self.clicks.peek(),
            row: self.row.peek(),
            sort: self.sort.peek(),
            widths: self.columns.with(|c| [c[0].width, c[1].width]),
            view: self.view.peek(),
            layout: self.layout.peek(),
            toasts: self.toasts.peek(),
            captions: self.captions.peek(),
        }
    }
}

/// `s`, as C passes it.
const fn str(s: &str) -> crate::ffi::RuinStr {
    crate::ffi::RuinStr {
        ptr: s.as_ptr().cast(),
        len: s.len(),
    }
}

/// The table's columns.
fn columns(widths: [f32; 2]) -> Vec<widgets::Column> {
    vec![
        widgets::Column::new("Name", widths[0]),
        widgets::Column::new("Size", widths[1]).unsorted(),
    ]
}

/// [`Values`], as a C program keeps them.
struct CValues {
    on: bool,
    choice: i32,
    amount: f32,
    number: f64,
    at: usize,
    text: *mut RuinString,
    two: [f32; 2],
    three: [f32; 3],
    four: [f32; 4],
    /// The first `flag_count` are in use.
    flags: [bool; 8],
    flag_count: usize,
    clicks: u32,
    row: usize,
    sort: crate::immediate_collections::RuinSort,
    widths: [f32; 2],
    view: crate::immediate_props::RuinPropsView,
    layout: *mut RuinString,
    toasts: *mut RuinToasts,
    captions: *mut RuinCaptions,
}

/// Controls to try, by what [`Part::what`] has in it, from `RUIN_PARITY_ONLY`: all of them unless it's set.
fn wanted(what: &str) -> bool {
    std::env::var("RUIN_PARITY_ONLY").map_or(true, |only| what.contains(&only))
}

#[test]
fn every_control_is_the_same_page_and_acts_the_same_in_each_front_end() {
    let mut wrong = String::new();
    for row in rows::all() {
        for part in row.parts.iter().filter(|p| wanted(p.what)) {
            if let Err(e) = compare(part) {
                _ = writeln!(wrong, "\n== {} / {}\n{e}", row.name, part.what);
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong}");
}

/// Builds `part` each way there is and takes all of them through its steps.
fn compare(part: &Part) -> Result<(), String> {
    let mut sides: Vec<Box<dyn Side>> = Vec::new();
    if let Way::Has(_, build) = part.im {
        sides.push(Box::new(SideIm::new(build)));
    }
    if let Way::Has(_, build) = part.widgets {
        sides.push(Box::new(SideWidgets::new("ruin::widgets", build)));
    }
    if let Way::Has(_, build) = part.markup {
        sides.push(Box::new(SideWidgets::new("ui!", build)));
    }
    if let Way::Has(_, build) = part.c {
        sides.push(Box::new(SideC::new(build)));
    }
    let Some((first, rest)) = sides.split_first_mut() else {
        return Ok(());
    };
    let mut wrong = String::new();
    let steps = std::iter::once(None).chain(part.steps.iter().map(Some));
    let mut last = String::new();
    for step in steps {
        let at = step.map_or("built".to_owned(), |s| format!("after {s:?}"));
        sides::take(first.as_mut(), step).map_err(|e| format!("{at}, {}: {e}", first.name()))?;
        let want = sides::state(first.as_mut());
        // A step that does nothing tests nothing.
        if step.is_some_and(|s| !matches!(s, Step::Wait(_) | Step::Hover(_) | Step::Seconds(_))) && want == last {
            _ = writeln!(wrong, "{at}, nothing changed");
        }
        for side in &mut *rest {
            if let Err(e) = sides::take(side.as_mut(), step) {
                return Err(format!("{wrong}{at}, {}: {e}", side.name()));
            }
            let got = sides::state(side.as_mut());
            if got != want {
                _ = writeln!(
                    wrong,
                    "{at}, {} isn't {}:\n{}",
                    side.name(),
                    first.name(),
                    diff(&want, &got)
                );
            }
        }
        if !wrong.is_empty() {
            return Err(wrong);
        }
        last = want;
    }
    Ok(())
}

/// The lines only one of the two has.
fn diff(want: &str, got: &str) -> String {
    let (want, got): (Vec<_>, Vec<_>) = (want.lines().collect(), got.lines().collect());
    let head = want.iter().zip(&got).take_while(|(a, b)| a == b).count();
    let (a, b) = (&want[head..], &got[head..]);
    let tail = a.iter().rev().zip(b.iter().rev()).take_while(|(a, b)| a == b).count();
    let mut out = String::new();
    for l in want[..head].iter().rev().take(2).rev() {
        _ = writeln!(out, "    {l}");
    }
    for l in a[..a.len() - tail].iter().take(14) {
        _ = writeln!(out, "  - {l}");
    }
    for l in b[..b.len() - tail].iter().take(14) {
        _ = writeln!(out, "  + {l}");
    }
    out
}
