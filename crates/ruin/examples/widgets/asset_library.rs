//! An asset editor. Sort while typing, follow the selection, then apply several drafts as one step.
//!
//! cargo run -p ruin --example asset_library --features widgets,window-software
//! cargo test -p ruin --example asset_library --features widgets,window-software

use std::ops::Range;
use std::sync::mpsc::{self, Receiver, Sender};

use ruin::bind::Var;
use ruin::collections::{Axis, Edit, Edits};
use ruin::commands::{Command, Scope, Shortcut, State};
use ruin::history::History;
use ruin::pages::{Pages, Request};
use ruin::widgets::{Grid, Ui, draft_field};
use ruin::window::{Options, RepaintHandle, run_app};
use ruin::{Document, NodeId, User};

const N: usize = 100_000;
const PLAYER: User = User::FIRST;
const SIZE: (f32, f32) = (940.0, 660.0);

fn main() -> Result<(), String> {
    let wake = RepaintHandle::new();
    let options = Options {
        size: SIZE,
        repaint: Some(wake.clone()),
        event_driven: true,
        ..Options::default()
    };
    run_app(
        "Asset library",
        Document::new(),
        options,
        Box::new(move |doc, _| {
            let mut library = Library::new(doc, wake.clone());
            let mut size = None;
            Box::new(move |doc, frame| {
                library.frame(doc);
                // A grid measures the previous layout. Request its first measured
                // window after opening and after each resize, then sleep when idle.
                if size != Some(frame.size()) {
                    size = Some(frame.size());
                    wake.request();
                }
            })
        }),
    )
}

fn asset_id(index: usize, descending: bool) -> usize {
    if descending { N - index - 1 } else { index }
}

fn order(descending: bool) -> Axis<usize> {
    Axis::new((0..N).map(|i| (asset_id(i, descending), 42.0))).unwrap()
}

fn name(id: usize) -> String {
    let material = ["Maple", "Birch", "Walnut", "Oak", "Pine"][id % 5];
    let object = ["armchair", "desk", "lamp", "stool", "shelf", "table", "bench"][id % 7];
    format!("{material} {object} {:02}", id / 35 + 1)
}

// Names are local. The usage column is fetched separately on a worker, just for the
// visible rows. A database client could read each range using the same sort order.
struct Usage {
    cache: Var<Pages<usize>>,
    requested: Range<usize>,
    tx: Sender<(Request, bool)>,
    rx: Receiver<(Request, Vec<usize>)>,
}

impl Usage {
    fn new(ui: &Ui, wake: RepaintHandle) -> Self {
        let (tx, jobs) = mpsc::channel::<(Request, bool)>();
        let (done, rx) = mpsc::channel();
        std::thread::spawn(move || {
            for (request, descending) in jobs {
                let counts = request.range().map(|index| asset_id(index, descending) % 53).collect();
                if done.send((request, counts)).is_err() {
                    break;
                }
                wake.request();
            }
        });
        Self {
            cache: ui.var(Pages::new(N, 32)),
            requested: 0..0,
            tx,
            rx,
        }
    }

    fn reset(&mut self) {
        self.requested = 0..0;
        self.cache.update(|p| p.reset(N));
    }

    fn refresh(&mut self, window: Range<usize>, descending: bool) {
        if window != self.requested {
            self.requested = window.clone();
            for request in self.cache.update(|p| p.request(window)) {
                self.tx.send((request, descending)).unwrap();
            }
        }
        for (request, counts) in self.rx.try_iter() {
            self.cache.update(|p| p.finish(request, Ok(counts)));
        }
    }
}

type Drafts = Var<Edits<usize, String>>;
type Assets = Grid<usize, &'static str>;

struct Library {
    ui: Ui,
    grid: Assets,
    scroll: NodeId,
    names: Var<Vec<String>>,
    drafts: Drafts,
    usage: Usage,
    descending: bool,
    history: History<(usize, Edit<String>)>,
    status: Var<String>,
}

fn toolbar(ui: &mut Ui, doc: &mut Document, parent: NodeId) {
    let bar = ui.element(doc, parent, r#"<div class="bar"></div>"#);
    for (id, label, shortcut) in [
        ("apply", "Apply edits", Some(Shortcut::primary("s"))),
        ("discard", "Discard", None),
        ("undo", "Undo", Some(Shortcut::primary("z"))),
        ("redo", "Redo", Some(Shortcut::primary("z").shift())),
        ("tag", "Tag selection", Some(Shortcut::primary("g"))),
        ("sort", "Reverse order", None),
        ("locate", "Find selection", None),
    ] {
        let mut command = Command::new(id, label);
        if let Some(key) = shortcut {
            command = command.shortcut(key);
        }
        doc.register_command(command).unwrap();
        let button = ui.element(doc, bar, "<button></button>");
        doc.set_attr(button, "id", Some(id));
        doc.bind_command(button, id).unwrap();
    }
}

impl Library {
    fn new(doc: &mut Document, wake: RepaintHandle) -> Self {
        let mut ui = Ui::new(doc);
        doc.set_stylesheet("library", include_str!("library.css"));
        let root = ui.root();
        let main = ui.element(doc, root, r#"<div class="library"></div>"#);
        let title = ui.element(doc, main, r#"<div class="title"></div>"#);
        ui.static_text(doc, title, "Asset library");
        let status = ui.var(String::from("Edit a name or Shift-click to select a range."));
        let names = ui.var((0..N).map(name).collect::<Vec<_>>());
        let drafts = ui.var(Edits::default());
        let usage = Usage::new(&ui, wake);
        let columns = Axis::new([("ID", 112.), ("Name", 382.), ("Used in", 178.), ("Status", 192.)]).unwrap();
        let grid = Grid::new(&ui, order(false), columns);
        let (selection, pending) = (grid.selection.clone(), drafts.clone());
        let summary = ui.element(doc, title, r#"<span class="summary"></span>"#);
        ui.bind_text(doc, summary, move || {
            format!(
                "100,000 assets     /     {} selected     /     {} drafts",
                selection.with(|s| s.iter().len()),
                pending.with(|d| d.iter().len())
            )
        });
        toolbar(&mut ui, doc, main);
        let head = ui.element(doc, main, r#"<div class="head"></div>"#);
        grid.columns.with(|cols| {
            for (i, &label) in cols.keys().iter().enumerate() {
                let h = ui.element(doc, head, "<div></div>");
                doc.set_attr(h, "style", Some(&format!("width:{}px", cols.size(i).unwrap())));
                ui.static_text(doc, h, label);
            }
        });
        let scroll = mount(
            &mut ui,
            doc,
            main,
            &grid,
            names.clone(),
            drafts.clone(),
            usage.cache.clone(),
        );
        let message = status.clone();
        let info = ui.element(doc, main, r#"<div class="status"></div>"#);
        ui.bind_text(doc, info, move || message.get());
        let mut app = Self {
            ui,
            grid,
            scroll,
            names,
            drafts,
            usage,
            descending: false,
            history: History::default(),
            status,
        };
        app.frame(doc);
        app
    }

    fn frame(&mut self, doc: &mut Document) {
        self.ui.update(doc);
        for call in doc.take_commands() {
            match call.command.as_ref() {
                "apply" => self.apply(),
                "discard" => {
                    self.drafts.update(|d| *d = Edits::default());
                    self.status.set("Drafts discarded.".into());
                }
                "undo" => {
                    self.names
                        .update(|names| self.history.undo(|(id, edit)| names[*id] = edit.before.clone()));
                    self.status.set("Undid the last batch.".into());
                }
                "redo" => {
                    self.names
                        .update(|names| self.history.redo(|(id, edit)| names[*id] = edit.after.clone()));
                    self.status.set("Reapplied the batch.".into());
                }
                "tag" => self.tag(),
                "sort" => {
                    self.descending = !self.descending;
                    self.grid.rows.update(|rows| *rows = order(self.descending));
                    self.usage.reset();
                    self.status
                        .set("Reversed order. Use Find selection to follow your asset.".into());
                }
                "locate" => self.locate(doc),
                _ => unreachable!(),
            }
        }
        self.usage
            .refresh(self.grid.window.with(|w| w.rows.clone()), self.descending);
        let chosen = self.grid.selection.with(|s| s.iter().len() > 0);
        let pending = self.drafts.with(|d| d.iter().len() > 0);
        for (id, enabled) in [
            ("apply", pending),
            ("discard", pending),
            ("undo", self.history.can_undo()),
            ("redo", self.history.can_redo()),
            ("tag", chosen),
            ("locate", chosen),
        ] {
            let state = if enabled { State::Enabled } else { State::Disabled };
            doc.set_command_state(id, Scope::Application, state);
        }
        doc.sync_commands(PLAYER);
        self.ui.update(doc);
    }

    fn locate(&self, doc: &mut Document) {
        let selected = self.grid.selection.with(|s| {
            s.current()
                .filter(|key| s.contains(key))
                .or_else(|| s.iter().next())
                .copied()
        });
        if let Some(key) = selected {
            let y = self.grid.rows.with(|rows| rows.offset(rows.index(&key).unwrap()));
            doc.scroll_to(self.scroll, (0., y));
        }
    }

    fn tag(&self) {
        self.names.with(|names| {
            self.grid.selection.with(|s| {
                self.drafts.update(|d| {
                    for &key in s.iter() {
                        let edit = d.begin(key, names[key].clone());
                        if !edit.after.starts_with("[Review] ") {
                            let tagged = format!("[Review] {}", edit.after);
                            d.update(&key, tagged).unwrap();
                        }
                    }
                })
            })
        });
        self.status
            .set("Tagged the selection for review. Apply edits to commit the batch.".into());
    }

    fn apply(&mut self) {
        let changes = self
            .names
            .with(|names| self.drafts.update(|d| d.commit_all(|key| names.get(*key))));
        let mut batch: Vec<_> = match changes {
            Ok(map) => map.into_iter().filter(|(_, e)| e.before != e.after).collect(),
            Err((id, _)) => {
                self.status.set(format!(
                    "Asset {id} changed. No edits applied. Review or discard the drafts."
                ));
                return;
            }
        };
        batch.sort_by_key(|(id, _)| *id);
        let count = batch.len();
        self.history.begin("Rename assets");
        self.names.update(|names| {
            for (id, edit) in batch {
                names[id] = edit.after.clone();
                self.history.record("Rename", (id, edit));
            }
        });
        self.history.commit();
        self.status.set(format!("Applied {count} changes together."));
    }
}

fn mount(
    ui: &mut Ui,
    doc: &mut Document,
    parent: NodeId,
    grid: &Assets,
    names: Var<Vec<String>>,
    drafts: Drafts,
    counts: Var<Pages<usize>>,
) -> NodeId {
    let rows = grid.rows.clone();
    grid.mount(ui, doc, parent, move |ui, doc, cell, key, column| match column {
        "ID" => {
            ui.static_text(doc, cell, &format!("#{key:05}"));
        }
        "Name" => {
            let names = names.clone();
            let field = draft_field(ui, doc, cell, "", key, &drafts, move || {
                names.with(|n| n.get(key).cloned())
            });
            let input = doc.tree().descendants(field).find(|&n| doc.value(n).is_some()).unwrap();
            doc.set_attr(input, "id", Some(&format!("name-{key}")));
            doc.set_attr(input, "aria-label", Some(&format!("Name of asset {key}")));
        }
        "Used in" => {
            let (rows, counts) = (rows.clone(), counts.clone());
            ui.text(doc, cell, move || {
                let index = rows.with(|r| r.index(&key).unwrap());
                counts.with(|c| match c.get(index) {
                    Some(1) => "1 scene".into(),
                    Some(n) => format!("{n} scenes"),
                    None => "Loading".into(),
                })
            });
        }
        "Status" => {
            let (drafts, names) = (drafts.clone(), names.clone());
            ui.text(doc, cell, move || {
                drafts.with(|d| match d.get(&key) {
                    None => "Saved",
                    Some(e) if names.with(|n| n[key] != e.before) => "Conflict",
                    Some(_) => "Draft",
                })
            });
        }
        _ => unreachable!(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ruin::{FocusFrom, Input, KeyEvent, Modifiers, Viewport};

    fn settle(app: &mut Library, doc: &mut Document) {
        for _ in 0..3 {
            app.frame(doc);
            doc.update(Viewport {
                width: SIZE.0,
                height: SIZE.1,
                auto_height: false,
            });
        }
        let diagnostics = doc.diagnostics();
        assert!(diagnostics.is_empty(), "{}", doc.render_diagnostics(&diagnostics));
    }

    fn key(doc: &mut Document, key: &str, code: &str, mods: Modifiers) {
        for event in [KeyEvent::down(key, code), KeyEvent::up(key, code)] {
            doc.input(PLAYER, Input::Key(event.with_mods(mods)));
        }
    }

    fn button(app: &mut Library, doc: &mut Document, id: &str) {
        let node = doc.element_by_id(id).unwrap();
        doc.focus(PLAYER, Some(node), FocusFrom::Keyboard).unwrap();
        key(doc, "Enter", "Enter", Modifiers::NONE);
        settle(app, doc);
    }

    fn snapshot(doc: &mut Document) {
        let Some(path) = std::env::var_os("RUIN_LIBRARY_PNG") else {
            return;
        };
        let frame = doc.current().unwrap().clone();
        let image = doc.render(&frame, 1.0);
        let mut encoder = png::Encoder::new(std::fs::File::create(path).unwrap(), image.width, image.height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.write_header().unwrap().write_image_data(&image.pixels).unwrap();
    }

    #[test]
    fn sort_recycle_and_undo_an_edit_without_renaming_the_wrong_asset() {
        let mut doc = Document::new();
        let mut app = Library::new(&mut doc, RepaintHandle::new());
        settle(&mut app, &mut doc);
        let primary = if cfg!(target_vendor = "apple") {
            Modifiers::META
        } else {
            Modifiers::CTRL
        };
        let id = 52_341;
        app.grid.selection.update(|s| s.select(id));
        settle(&mut app, &mut doc);
        button(&mut app, &mut doc, "locate");
        let field = doc.element_by_id("name-52341").unwrap();
        doc.focus(PLAYER, Some(field), FocusFrom::Keyboard).unwrap();
        doc.select_all(PLAYER);
        doc.input(PLAYER, Input::Text("Reading lamp"));
        settle(&mut app, &mut doc);
        button(&mut app, &mut doc, "sort");
        assert!(doc.element_by_id("name-52341").is_none());
        button(&mut app, &mut doc, "locate");
        let field = doc.element_by_id("name-52341").unwrap();
        assert_eq!(doc.value(field), Some("Reading lamp"));
        app.grid.selection.update(|s| s.toggle(id - 1));
        button(&mut app, &mut doc, "tag");
        snapshot(&mut doc);
        key(&mut doc, "s", "KeyS", primary);
        settle(&mut app, &mut doc);
        app.names.with(|names| {
            assert_eq!(names[id], "[Review] Reading lamp");
            assert!(names[id - 1].starts_with("[Review] "));
            assert_eq!(names[N - id - 1], name(N - id - 1));
        });

        // The local text step has priority over the whole application batch.
        doc.focus(PLAYER, Some(field), FocusFrom::Keyboard).unwrap();
        doc.select_all(PLAYER);
        doc.input(PLAYER, Input::Text("Mistake"));
        settle(&mut app, &mut doc);
        key(&mut doc, "z", "KeyZ", primary);
        settle(&mut app, &mut doc);
        assert_eq!(doc.value(field), Some("[Review] Reading lamp"));
        assert!(app.history.can_undo());
        if doc.command_view(PLAYER, "discard").unwrap().state.enabled() {
            button(&mut app, &mut doc, "discard");
        }
        button(&mut app, &mut doc, "undo");
        app.names.with(|names| {
            assert_eq!(names[id], name(id));
            assert_eq!(names[id - 1], name(id - 1));
        });
        assert!(!app.history.can_undo());
        key(&mut doc, "z", "KeyZ", primary.with_shift(true));
        settle(&mut app, &mut doc);
        app.names.with(|names| assert_eq!(names[id], "[Review] Reading lamp"));
    }
}
