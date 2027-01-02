// Edit drafts by key, then commit the whole selection as one undoable step.
use std::ops::Range;

use ruin::bind::Var;
use ruin::collections::{Axis, Edit, Edits};
use ruin::commands::{Command, Scope, Shortcut, State};
use ruin::history::History;
use ruin::pages::{Pages, Request};
use ruin::widgets::{Grid, Ui, draft_field};

use ruin::{Document, NodeId, User};

const N: usize = 100_000;
const PLAYER: User = User::FIRST;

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

// The desktop window reads chunks on a worker. A playground can return a
// batch on the following frame using the same request and reply tokens.
pub(crate) type Fetch = Box<dyn FnMut(Vec<Request>, bool) -> Vec<(Request, Vec<usize>)>>;

pub(crate) fn usage_counts(request: &Request, descending: bool) -> Vec<usize> {
    request.range().map(|index| asset_id(index, descending) % 53).collect()
}

struct Usage {
    cache: Var<Pages<usize>>,
    requested: Range<usize>,
    fetch: Fetch,
}

impl Usage {
    fn new(ui: &Ui, fetch: Fetch) -> Self {
        Self {
            cache: ui.var(Pages::new(N, 32)),
            requested: 0..0,
            fetch,
        }
    }

    fn reset(&mut self) {
        self.requested = 0..0;
        self.cache.update(|p| p.reset(N));
    }

    fn refresh(&mut self, window: Range<usize>, descending: bool) {
        let requests = if window == self.requested {
            Vec::new()
        } else {
            self.requested = window.clone();
            self.cache.update(|p| p.request(window))
        };
        for (request, counts) in (self.fetch)(requests, descending) {
            self.cache.update(|p| p.finish(request, Ok(counts)));
        }
    }
}

type Drafts = Var<Edits<usize, String>>;
type Assets = Grid<usize, &'static str>;

pub(crate) struct Library {
    headings: Vec<NodeId>,
    width: f32,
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
    pub(crate) fn new(doc: &mut Document, fetch: Fetch) -> Self {
        let mut ui = Ui::new(doc);
        doc.set_stylesheet("library", include_str!("../widgets/library.css"));
        let root = ui.root();
        let main = ui.element(doc, root, r#"<div class="library"></div>"#);
        let title = ui.element(doc, main, r#"<div class="title"></div>"#);
        ui.static_text(doc, title, "Asset library");
        let status = ui.var(String::from("Edit a name or Shift-click to select a range."));
        let names = ui.var((0..N).map(name).collect::<Vec<_>>());
        let drafts = ui.var(Edits::default());
        let usage = Usage::new(&ui, fetch);
        let columns = Axis::new([("ID", 112.), ("Name", 382.), ("Used in", 178.), ("Status", 192.)]).unwrap();
        let grid = Grid::new(&ui, order(false), columns);
        let (selection, pending) = (grid.selection.clone(), drafts.clone());
        let summary = ui.element(doc, title, r#"<span class="summary"></span>"#);
        ui.bind_text(doc, summary, move || {
            let selected = selection.with(|s| s.iter().len());
            let drafts = pending.with(|d| d.iter().len());
            let unit = if drafts == 1 { "draft" } else { "drafts" };
            format!("100,000 assets     /     {selected} selected     /     {drafts} {unit}")
        });
        toolbar(&mut ui, doc, main);
        let head = ui.element(doc, main, r#"<div class="head"></div>"#);
        let mut headings = Vec::new();
        grid.columns.with(|cols| {
            for (i, &label) in cols.keys().iter().enumerate() {
                let h = ui.element(doc, head, "<div></div>");
                doc.set_attr(h, "style", Some(&format!("width:{}px", cols.size(i).unwrap())));
                ui.static_text(doc, h, label);
                headings.push(h);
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
            headings,
            width: 0.,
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

    // Keep headers and virtualized cells aligned as the source pane resizes.
    fn fit_columns(&mut self, doc: &mut Document) {
        let Some(rect) = doc.element_rect(self.scroll) else {
            return;
        };
        if self.width == rect.w {
            return;
        }
        self.width = rect.w;
        let width = (rect.w - 12.).max(240.);
        let id = (width * 0.16).clamp(68., 112.);
        let usage = if width >= 405. {
            (width * 0.21).clamp(92., 178.)
        } else {
            0.
        };
        let status = if width >= 520. { (width * 0.2).min(192.) } else { 0. };
        let sizes = [
            ("ID", id),
            ("Name", width - id - usage - status),
            ("Used in", usage),
            ("Status", status),
        ];
        for (&heading, (_, size)) in self.headings.iter().zip(sizes) {
            let style = if size == 0. {
                "display:none".into()
            } else {
                format!("width:{size}px")
            };
            doc.set_attr(heading, "style", Some(&style));
        }
        self.grid
            .columns
            .set(Axis::new(sizes.into_iter().filter(|(_, size)| *size > 0.)).unwrap());
    }

    pub(crate) fn frame(&mut self, doc: &mut Document) {
        self.fit_columns(doc);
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
