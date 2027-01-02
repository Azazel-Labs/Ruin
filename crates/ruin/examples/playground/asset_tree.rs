// Expand folders to build just their visible branches. Rename a few assets,
// collapse a folder, save all edits, then undo the batch and open it again.
use ruin::bind::Var;
use ruin::collections::{Axis, Edit, Edits, Tree};
use ruin::history::History;
use ruin::widgets::{Grid, Ui, draft_field};
use ruin::{Document, NodeId};

const GROUPS: [&str; 4] = ["Characters", "Levels", "Materials", "Props"];
const KINDS: [[&str; 8]; 4] = [
    [
        "Heroes",
        "Merchants",
        "Guards",
        "Pilots",
        "Creatures",
        "Rivals",
        "Animals",
        "Crowds",
    ],
    [
        "Harbor", "Forest", "Caves", "Market", "Quarry", "Outpost", "River", "Village",
    ],
    ["Timber", "Iron", "Stone", "Glass", "Cloth", "Paper", "Clay", "Leather"],
    [
        "Tools",
        "Weapons",
        "Books",
        "Crates",
        "Barrels",
        "Furniture",
        "Lanterns",
        "Signs",
    ],
];
const DEPTH: usize = 10_000;
const COUNT: usize = 2_048;
const PER_FOLDER: usize = COUNT / 8;

#[derive(Clone, Copy, Debug, Hash, Eq, PartialEq)]
enum Key {
    Parent(usize),
    Group(usize),
    Folder(usize),
    Asset(usize),
}

fn rows(tree: &Tree<Key>, deep: bool) -> Axis<Key> {
    let roots: Vec<_> = if deep {
        vec![Key::Parent(1)]
    } else {
        (0..GROUPS.len()).map(Key::Group).collect()
    };
    let order = tree
        .rows(roots, |key| {
            let (start, count, make): (usize, usize, fn(usize) -> Key) = match *key {
                Key::Parent(DEPTH) => (0, GROUPS.len(), Key::Group),
                Key::Parent(i) => (i + 1, 1, Key::Parent),
                Key::Group(i) => (i * 8, 8, Key::Folder),
                Key::Folder(i) => (i * PER_FOLDER, PER_FOLDER, Key::Asset),
                Key::Asset(_) => (0, 0, Key::Asset),
            };
            (start..start + count).map(make)
        })
        .unwrap();
    Axis::new(
        order
            .into_iter()
            .map(|r| (r.key, if matches!(r.key, Key::Asset(_)) { 36. } else { 42. })),
    )
    .unwrap()
}

type Names = Var<Vec<String>>;
type Drafts = Var<Edits<usize, String>>;
type Steps = Var<History<(usize, Edit<String>)>>;

fn save_all(model: &Names, pending: &Drafts, history: &Steps) -> String {
    let changes = pending.update(|edits| model.with(|m| edits.commit_all(|id| m.get(*id))));
    let Ok(changes) = changes else {
        return "A saved name changed. Discard drafts to reload it.".into();
    };
    let count = changes.len();
    history.update(|steps| {
        steps.begin("Rename assets");
        model.update(|m| {
            for (id, edit) in changes {
                if edit.before != edit.after {
                    m[id] = edit.after.clone();
                    steps.record("Rename", (id, edit));
                }
            }
        });
        steps.commit();
    });
    let unit = if count == 1 { "edit" } else { "edits" };
    format!("Saved {count} {unit} in this session.")
}

fn tools(ui: &mut Ui, doc: &mut Document, root: NodeId, names: &Names, drafts: &Drafts) -> NodeId {
    let bar = ui.element(doc, root, r#"<div class="tree-tools"></div>"#);
    let steps = ui.var(History::default());
    let message = ui.var("Rename an asset, close its folder and save.".to_string());
    let (model, edits, history, info) = (names.clone(), drafts.clone(), steps.clone(), message.clone());
    let save = ui.button(doc, bar, "Save all", move |_| {
        info.set(save_all(&model, &edits, &history))
    });
    doc.set_attr(save, "id", Some("save"));
    for (id, label) in [("undo", "Undo"), ("redo", "Redo")] {
        let (model, history, info) = (names.clone(), steps.clone(), message.clone());
        let button = ui.button(doc, bar, label, move |_| {
            history.update(|steps| {
                model.update(|m| {
                    if id == "undo" {
                        steps.undo(|(i, edit)| m[*i] = edit.before.clone());
                        info.set("Undid the last batch.".into());
                    } else {
                        steps.redo(|(i, edit)| m[*i] = edit.after.clone());
                        info.set("Reapplied the batch.".into());
                    }
                })
            });
        });
        doc.set_attr(button, "id", Some(id));
        let history = steps.clone();
        ui.bind_attr(doc, button, "disabled", move || {
            history.with(|h| {
                let enabled = if id == "undo" { h.can_undo() } else { h.can_redo() };
                (!enabled).then_some("")
            })
        });
    }
    let (edits, info) = (drafts.clone(), message.clone());
    let discard = ui.button(doc, bar, "Discard", move |_| {
        edits.update(|d| *d = Edits::default());
        info.set("Discarded all drafts.".into());
    });
    for button in [save, discard] {
        let edits = drafts.clone();
        ui.bind_attr(doc, button, "disabled", move || {
            edits.with(|d| (d.iter().len() == 0).then_some(""))
        });
    }
    let edits = drafts.clone();
    let status = ui.element(doc, root, r#"<div class="tree-status"></div>"#);
    ui.bind_text(doc, status, move || {
        let n = edits.with(|d| d.iter().len());
        format!("{n} pending   /   {}", message.get())
    });
    bar
}

// Add the long path only on request. Numbering the ancestors keeps the
// editable column usable even when indentation would be wider than the view.
fn depth_switch(ui: &mut Ui, doc: &mut Document, bar: NodeId, open: Var<Tree<Key>>) -> Var<bool> {
    let deep = ui.var(false);
    let mode = deep.clone();
    let button = ui.button(doc, bar, "", move |_| {
        let enter = !mode.get();
        if enter {
            open.update(|tree| {
                for i in 1..=DEPTH {
                    if !tree.is_open(&Key::Parent(i)) {
                        tree.toggle(Key::Parent(i));
                    }
                }
            });
        }
        mode.set(enter);
    });
    doc.set_attr(button, "id", Some("depth"));
    let mode = deep.clone();
    ui.bind_text(doc, button, move || {
        if mode.get() {
            "Back to root"
        } else {
            "Go 10,000 levels deep"
        }
    });
    deep
}

pub(crate) struct AssetTree {
    ui: Ui,
    grid: Grid<Key, &'static str>,
    scroll: NodeId,
    deep: Var<bool>,
    showing_deep: bool,
    width: f32,
}

fn columns(width: f32) -> Axis<&'static str> {
    let left = (width * 0.4).clamp(124., 230.);
    Axis::new([("id", left), ("name", (width - left - 12.).max(128.))]).unwrap()
}

impl AssetTree {
    pub(crate) fn new(doc: &mut Document) -> Self {
        let mut ui = Ui::new(doc);
        let root = ui.root();
        doc.set_stylesheet(
            "assets",
            r#"
            body.ru-root { background: #10151d; color: #e4edf5; font-size: 14px; }
            .tree { padding: 18px; }
            .tree-title { font-size: 23px; font-weight: 700; }
            .tree-tools { display: flex; flex-wrap: wrap; gap: 6px; padding: 12px 0; }
            .tree-tools .ru-button { height: 32px; }
            #save { background: #72dfce; color: #082223; }
            .tree-status { margin-bottom: 12px; font-size: 13px; color: #b2c3db; }
            .ru-grid { height: max(180px, calc(100vh - 165px)); background: #161f2b; }
            .ru-grid-cell { display: flex; align-items: center; padding: 0 8px; box-sizing: border-box;
                border-bottom: 1px solid #253246; color: #adbed4; }
            .ru-grid-cell.on { background-color: #204047; }
            .ru-grid-cell .ru-button { width: 100%; height: 30px; text-align: left; }
            .ru-grid-cell .nested { margin-left: 12px; }
            .ru-grid-cell .ru-field { width: 100%; }
            .ru-grid-cell .ru-label { display: none; }
            .ru-grid-cell .ru-input { height: 28px; font-size: 14px; }
            .draft input { border-color: #e6b348; }
            .conflict input { border-color: #e06060; }
            @media (max-width: 480px) {
                .tree { padding: 10px; }
                .tree-tools .ru-button, .ru-grid-cell .ru-button { padding: 0 6px; font-size: 12px; }
                .ru-grid-cell { padding: 0 4px; }
            }
        "#,
        );
        let panel = ui.element(doc, root, r#"<div class="tree"></div>"#);
        let title = ui.element(doc, panel, r#"<div class="tree-title"></div>"#);
        ui.static_text(doc, title, "Asset tree");
        let names = ui.var((0..GROUPS.len() * COUNT).map(|id| format!("Asset {id}")).collect());
        let pending = ui.var(Edits::default());
        let bar = tools(&mut ui, doc, panel, &names, &pending);
        let mut tree = Tree::default();
        tree.toggle(Key::Group(0));
        tree.toggle(Key::Folder(0));
        let grid = Grid::new(&ui, rows(&tree, false), columns(460.));
        let open = ui.var(tree);
        let deep = depth_switch(&mut ui, doc, bar, open.clone());
        let (groups, axis, mode) = (open.clone(), grid.rows.clone(), deep.clone());
        ui.effect(doc, move |_| axis.set(groups.with(|tree| rows(tree, mode.get()))));
        let scroll = grid.mount(&mut ui, doc, panel, move |ui, doc, at, key, column| {
            match (key, column) {
                (Key::Asset(id), "id") => {
                    ui.static_text(doc, at, &format!("     #{id:04}"));
                }
                (Key::Asset(id), _) => {
                    let model = names.clone();
                    let field = draft_field(ui, doc, at, "", id, &pending, move || {
                        model.with(|m| m.get(id).cloned())
                    });
                    let input = doc.tree().descendants(field).find(|&n| doc.value(n).is_some()).unwrap();
                    doc.set_attr(input, "aria-label", Some(&format!("Asset {id} name")));
                    doc.set_attr(input, "id", Some(&format!("name-{id}")));
                }
                (_, "id") => {
                    let (label, id) = match key {
                        Key::Parent(i) => (format!("Level {i}"), format!("level-{i}")),
                        Key::Group(i) => (GROUPS[i].to_string(), GROUPS[i].to_lowercase()),
                        Key::Folder(i) => (KINDS[i / 8][i % 8].to_string(), format!("folder-{i}")),
                        Key::Asset(_) => unreachable!(),
                    };
                    let groups = open.clone();
                    let button = ui.button(doc, at, "", move |_| {
                        groups.update(|tree| tree.toggle(key));
                    });
                    doc.set_attr(button, "id", Some(&id));
                    doc.set_class(button, "nested", matches!(key, Key::Folder(_)));
                    let groups = open.clone();
                    ui.bind_text(doc, button, move || {
                        let sign = if groups.with(|t| t.is_open(&key)) { "−" } else { "+" };
                        format!("{sign}  {label}")
                    });
                    let groups = open.clone();
                    ui.bind_attr(doc, button, "aria-expanded", move || {
                        Some(groups.with(|t| t.is_open(&key)))
                    });
                }
                (Key::Parent(i), _) => {
                    ui.static_text(doc, at, if i == DEPTH { "4 asset groups" } else { "1 subfolder" });
                }
                (Key::Group(_), _) => {
                    ui.static_text(doc, at, "8 folders");
                }
                (Key::Folder(_), _) => {
                    ui.static_text(doc, at, "256 assets");
                }
            }
        });
        Self {
            ui,
            grid,
            scroll,
            deep,
            showing_deep: false,
            width: 0.,
        }
    }

    pub(crate) fn update(&mut self, doc: &mut Document) {
        if let Some(r) = doc.element_rect(self.scroll)
            && self.width != r.w
        {
            self.width = r.w;
            self.grid.columns.set(columns(r.w));
        }
        // Scroll after the preceding frame has laid out the new extent.
        let deep = self.deep.get();
        if self.showing_deep != deep {
            self.showing_deep = deep;
            let y = if deep {
                self.grid.rows.with(|axis| axis.offset(DEPTH - 3))
            } else {
                0.
            };
            doc.scroll_to(self.scroll, (0., y));
        }
        self.ui.update(doc);
    }
}
