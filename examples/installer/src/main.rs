//! An installer's page: an ordinary user's program, on the whole screen where Linux has no desktop, and in a window
//! where there is one. What it can't do itself it asks of `installer-worker`, which runs as root.

use std::sync::mpsc::{Receiver, Sender};

use installer::asks::{self, Heard};
use installer::work::{Disk, News, Plan};
use ruin::window::{AppFrame, FrameFn, KeyboardNames, Kms, Options, RepaintHandle, run_app};
use ruin::{Document, EventKind, FocusFrom, User};

const PAGE: &str = include_str!("../page.html");
const LAYOUTS: [(&str, &str); 6] = [
    ("us", "English (United States)"),
    ("gb", "English (United Kingdom)"),
    ("de", "Deutsch"),
    ("fr", "Français"),
    ("es", "Español"),
    ("se", "Svenska"),
];
/// The steps, in order, by their sections' ids.
const STEPS: [&str; 6] = ["keyboard", "disk", "you", "check", "install", "done"];

struct Installer {
    step: usize,
    layout: usize,
    disks: Vec<Disk>,
    ask: Sender<Plan>,
    news: Receiver<Heard>,
}

fn main() -> Result<(), String> {
    let repaint = RepaintHandle::new();
    let (ask, news) = asks::connect(repaint.clone());
    let doc = Document::from_html("installer.html", PAGE);
    let options = Options {
        title: Some("Install Harbor".into()),
        size: (1024.0, 680.0),
        // It draws when something changes, and otherwise sleeps.
        event_driven: true,
        repaint: Some(repaint),
        kms: Kms {
            keyboard: KeyboardNames::layout(LAYOUTS[0].0),
            ..Kms::default()
        },
        ..Options::default()
    };
    run_app(
        "installer",
        doc,
        options,
        Box::new(move |doc, _| -> FrameFn {
            let mut installer = Installer {
                step: 0,
                layout: 0,
                disks: Vec::new(),
                ask,
                news,
            };
            doc.set_event_log(true);
            installer.go(doc, 0);
            Box::new(move |doc, frame| installer.frame(doc, frame))
        }),
    )
}

/// Puts text in an element, which may have none yet.
fn say(doc: &mut Document, id: &str, text: &str) {
    let Some(node) = doc.element_by_id(id) else { return };
    if doc.tree().children(node).next().is_some() {
        doc.set_text(node, text);
    } else if let Err(e) = doc.create_text(node, None, text) {
        eprintln!("{e}");
    }
}

fn typed(doc: &Document, id: &str) -> String {
    let field = doc.element_by_id(id).and_then(|n| doc.value(n));
    field.unwrap_or_default().trim().to_owned()
}

fn is_checked(doc: &Document, id: &str) -> bool {
    doc.element_by_id(id).and_then(|n| doc.checked(n)).unwrap_or(false)
}

impl Installer {
    fn frame(&mut self, doc: &mut Document, frame: &mut AppFrame<'_>) {
        while let Ok(heard) = self.news.try_recv() {
            self.hear(doc, heard);
        }
        for event in doc.events().to_vec() {
            let id = doc.attr(event.node, "id").unwrap_or_default().to_owned();
            match event.kind {
                EventKind::Activated => match id.split_once('-') {
                    Some(("next", "done")) => frame.close(),
                    Some(("next", _)) => self.next(doc),
                    Some(("back", _)) => self.go(doc, self.step - 1),
                    _ => {}
                },
                // Enter in a field goes on, as the button does.
                EventKind::Submitted => self.next(doc),
                EventKind::Edited if id.starts_with("layout-") => self.pick_layout(doc, frame),
                _ => {}
            }
        }
    }

    fn pick_layout(&mut self, doc: &mut Document, frame: &mut AppFrame<'_>) {
        let picked = LAYOUTS
            .iter()
            .position(|(l, _)| is_checked(doc, &format!("layout-{l}")));
        let Some(picked) = picked.filter(|p| *p != self.layout) else {
            return;
        };
        let changed = frame.set_keyboard_names(&KeyboardNames::layout(LAYOUTS[picked].0));
        let why = changed.result().err();
        if why.is_none() {
            self.layout = picked;
        }
        say(doc, "keyboard-error", &why.unwrap_or_default());
    }

    fn picked_disk(&self, doc: &Document) -> Option<&Disk> {
        self.disks.iter().find(|d| is_checked(doc, &d.id))
    }

    fn plan(&self, doc: &Document) -> Plan {
        Plan {
            disk: self.picked_disk(doc).map(|d| d.id.clone()).unwrap_or_default(),
            layout: LAYOUTS[self.layout].0.into(),
            name: typed(doc, "name"),
            user: typed(doc, "user"),
            password: typed(doc, "password"),
        }
    }

    /// Goes on, if the step is filled in.
    fn next(&mut self, doc: &mut Document) {
        let plan = self.plan(doc);
        match STEPS[self.step] {
            "disk" => {
                let error = if plan.disk.is_empty() { "Pick a disk first." } else { "" };
                say(doc, "disk-error", error);
                if !error.is_empty() {
                    return;
                }
            }
            "you" => {
                let checked = plan.check_you();
                say(doc, "you-error", checked.as_ref().err().map_or("", String::as_str));
                if checked.is_err() {
                    return;
                }
                let disk = self.picked_disk(doc).map(|d| format!("{}, {}", d.name, d.size));
                say(doc, "check-keyboard", LAYOUTS[self.layout].1);
                say(doc, "check-disk", &disk.unwrap_or_default());
                say(doc, "check-name", &plan.name);
                say(doc, "check-user", &plan.user);
            }
            "check" => _ = self.ask.send(plan),
            "install" | "done" => return,
            _ => {}
        }
        self.go(doc, self.step + 1);
    }

    /// Shows a step, with the focus on what's first to do there.
    fn go(&mut self, doc: &mut Document, to: usize) {
        self.step = to;
        for (i, step) in STEPS.iter().enumerate() {
            if let Some(section) = doc.element_by_id(step) {
                doc.set_class(section, "open", i == to);
            }
            if let Some(mark) = doc.element_by_id(&format!("at-{step}")) {
                doc.set_class(mark, "now", i == to);
                doc.set_class(mark, "past", i < to);
            }
        }
        let first = match STEPS[to] {
            "disk" => self.disks.first().map_or("next-disk".into(), |d| d.id.clone()),
            "you" => "name".into(),
            "check" => "back-check".into(),
            "done" => "next-done".into(),
            _ => return,
        };
        let first = doc.element_by_id(&first);
        doc.focus(User::FIRST, first, FocusFrom::Script);
    }

    fn hear(&mut self, doc: &mut Document, heard: Heard) {
        let news = match heard {
            Heard::Root => {
                say(
                    doc,
                    "about",
                    "A sample. A second program, with root's rights, does the work, and it installs nothing.",
                );
                return;
            }
            Heard::News(news) => news,
        };
        match news {
            News::Disk(disk) => {
                if let Some(disks) = doc.element_by_id("disks") {
                    let first = if self.disks.is_empty() { " checked" } else { "" };
                    let html = format!(
                        "<label class=\"choice\"><input type=\"radio\" name=\"disk\" id=\"{}\"{first}><span>{}<small>{}</small></span></label>",
                        escape(&disk.id),
                        escape(&disk.name),
                        escape(&disk.size)
                    );
                    if let Err(e) = doc.insert_html(disks, None, &html) {
                        eprintln!("{e}");
                    }
                }
                self.disks.push(disk);
            }
            News::Step(percent, what) => {
                if let Some(fill) = doc.element_by_id("fill") {
                    doc.set_attr(fill, "style", Some(&format!("width: {percent}%")));
                }
                say(doc, "doing", &what);
                say(doc, "percent", &format!("{percent}%"));
            }
            News::Done => self.go(doc, STEPS.len() - 1),
            News::Failed(why) => say(doc, "install-error", &why),
        }
    }
}

/// `text` as it's written in HTML: the worker's words, which aren't markup.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;")
}
