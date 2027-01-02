//! What shows many things: trees, lists, tables and logs.

use std::cmp::Ordering;

use ruin::document::Key;
use ruin::im::{self, Selected, TreeNode};
use ruin::widgets::{Level, TableVars, TreeView, ui};

use super::{CValues, Part, Row, Step, Values, columns, has, str};
use crate::immediate::{RuinBuild, RuinUi};
use crate::immediate_collections::*;
use crate::immediate_layout::*;
use crate::immediate_widgets::*;

const ITEMS: [&str; 3] = ["Ash", "Birch", "Cedar"];

/// The table's rows.
const FILES: [(&str, u32); 4] = [("main.rs", 40), ("app.rs", 12), ("zoo.rs", 7), ("lib.rs", 90)];

fn by_name(a: &(&str, u32), b: &(&str, u32)) -> Ordering {
    a.0.cmp(b.0)
}

/// The rows' indices in the order `sort` shows them, for the front ends whose app sorts.
fn sorted(sort: im::Sort) -> Vec<usize> {
    let mut order: Vec<usize> = (0..FILES.len()).collect();
    if sort.column.is_some() {
        order.sort_by(|&a, &b| sort.order(by_name(&FILES[a], &FILES[b])));
    }
    order
}

fn c_sorted(sort: RuinSort) -> Vec<usize> {
    sorted(im::Sort {
        column: (sort.column != RUIN_NO_SELECTION).then_some(sort.column),
        descending: sort.descending,
    })
}

fn cell(row: usize, column: usize) -> String {
    match column {
        0 => FILES[row].0.to_owned(),
        _ => FILES[row].1.to_string(),
    }
}

fn im_table(ui: &mut im::Ui<'_>, v: &mut Values) {
    let mut cols = columns(v.widths);
    let order = sorted(v.sort);
    // Immediate mode's rows are the ones shown, so the app keeps which of its own is chosen.
    let mut shown = v.row.and_then(|r| order.iter().position(|&o| o == r));
    ui.table(
        "files",
        &mut cols,
        &mut v.sort,
        FILES.len(),
        &mut shown,
        |ui, row, col| {
            ui.text(cell(order[row], col));
        },
    );
    v.row = shown.map(|s| order[s]);
    v.widths = [cols[0].width, cols[1].width];
}

unsafe extern "C" fn c_cell(ui: *mut RuinUi, row: usize, column: usize, data: *mut std::ffi::c_void) {
    // SAFETY: the table below passes the CValues it was given, which it only reads meanwhile.
    unsafe {
        let order = c_sorted((*data.cast::<CValues>()).sort);
        ruin_ui_text(ui, str(&cell(order[row], column)));
    }
}

/// The flags' indices in the order `sort` shows them.
fn sorted_flags(sort: im::Sort, flags: &[bool]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..flags.len()).collect();
    if sort.column.is_some() {
        order.sort_by(|&a, &b| sort.order(flags[a].cmp(&flags[b])));
    }
    order
}

fn lit(on: bool) -> &'static str {
    if on { "lit" } else { "dark" }
}

fn im_table_of_widgets(ui: &mut im::Ui<'_>, v: &mut Values) {
    let mut cols = columns(v.widths);
    let order = sorted_flags(v.sort, &v.flags);
    let mut shown = v.row.and_then(|r| order.iter().position(|&o| o == r));
    let flags = &mut v.flags;
    ui.table(
        "lamps",
        &mut cols,
        &mut v.sort,
        order.len(),
        &mut shown,
        |ui, row, col| match col {
            0 => _ = ui.checkbox("On", &mut flags[order[row]]),
            _ => _ = ui.text(lit(flags[order[row]])),
        },
    );
    v.row = shown.map(|s| order[s]);
    v.widths = [cols[0].width, cols[1].width];
}

fn c_flag_order(v: &CValues) -> Vec<usize> {
    let sort = im::Sort {
        column: (v.sort.column != RUIN_NO_SELECTION).then_some(v.sort.column),
        descending: v.sort.descending,
    };
    sorted_flags(sort, &v.flags[..v.flag_count])
}

unsafe extern "C" fn c_lamp(ui: *mut RuinUi, row: usize, column: usize, data: *mut std::ffi::c_void) {
    // SAFETY: the table below passes the CValues it was given, which nothing else uses meanwhile.
    unsafe {
        let v = data.cast::<CValues>();
        let at = c_flag_order(&*v)[row];
        if column == 0 {
            ruin_ui_checkbox(ui, str("On"), &raw mut (*v).flags[at]);
        } else {
            ruin_ui_text(ui, str(lit((*v).flags[at])));
        }
    }
}

/// What a tree's item with nothing under it builds.
extern "C" fn leaf(_: *mut RuinUi, _: *mut std::ffi::c_void) {}

const LINES: [(Level, &str); 3] = [
    (Level::Info, "Started"),
    (Level::Warn, "The disk is nearly full"),
    (Level::Error, "Couldn't save"),
];

pub(super) fn rows() -> Vec<Row> {
    let mut rows = vec![tree()];
    rows.extend(boxes());
    rows
}

fn tree() -> Row {
    Row {
        name: "Tree view (selection, keys, lazy children)",
        about: "arrows, Home and End; children are built only while open",
        next: "choosing several",
        parts: vec![Part {
            what: "tree view",
            im: has(&["tree_view", "tree_item"], |ui, v| {
                ui.tree_view("scene", |ui| {
                    let world = ui.tree_item("World", Selected::when(v.row == Some(0)), TreeNode::Branch, |ui| {
                        if ui
                            .tree_item("Sun", Selected::when(v.row == Some(1)), TreeNode::Leaf, |_| {})
                            .clicked()
                        {
                            v.row = Some(1);
                        }
                    });
                    if world.clicked() {
                        v.row = Some(0);
                    }
                    if ui
                        .tree_item("Crates", Selected::when(v.row == Some(2)), TreeNode::Leaf, |_| {})
                        .clicked()
                    {
                        v.row = Some(2);
                    }
                });
            }),
            widgets: has(&["tree_view", "tree_item"], |ui, doc, at, v| {
                let tree: TreeView<usize> = ui.tree_view(doc, at, &v.row);
                ui.tree_item(doc, &tree, "World", 0, Some(&v.open), |ui, doc, tree| {
                    ui.tree_item(doc, tree, "Sun", 1, None, |_, _, _| {});
                });
                ui.tree_item(doc, &tree, "Crates", 2, None, |_, _, _| {});
            }),
            markup: has(&["tree_view", "tree_item"], |ui, doc, at, v| {
                let open = &v.open;
                ui! { ui, doc, at; [open]
                    tree_view(v.row) {
                        tree_item("World", 0, open) { tree_item("Sun", 1) }
                        tree_item("Crates", 2)
                    }
                };
            }),
            c: has(
                &["tree_view", "tree_item"],
                c!(|ui, v| {
                    ruin_ui_tree_view(
                        ui,
                        str("scene"),
                        Some(c!(|ui, v| {
                            let world = ruin_ui_tree_item(
                                ui,
                                str("World"),
                                u32::from((*v).row == 0),
                                RUIN_TREE_NODE_BRANCH,
                                Some(c!(|ui, v| {
                                    let sun: RuinBuild = Some(leaf);
                                    if ruin_ui_tree_item(
                                        ui,
                                        str("Sun"),
                                        u32::from((*v).row == 1),
                                        RUIN_TREE_NODE_LEAF,
                                        sun,
                                        v.cast(),
                                    )
                                    .clicked
                                    {
                                        (*v).row = 1;
                                    }
                                })),
                                v.cast(),
                            );
                            if world.clicked {
                                (*v).row = 0;
                            }
                            let none: RuinBuild = Some(leaf);
                            if ruin_ui_tree_item(
                                ui,
                                str("Crates"),
                                u32::from((*v).row == 2),
                                RUIN_TREE_NODE_LEAF,
                                none,
                                v.cast(),
                            )
                            .clicked
                            {
                                (*v).row = 2;
                            }
                        })),
                        v.cast(),
                    );
                }),
            ),
            steps: &[
                Step::Click("Crates"),
                Step::Key(Key::Up),
                Step::Key(Key::Right),
                Step::Key(Key::Down),
                Step::Key(Key::End),
                Step::Key(Key::Home),
                Step::Key(Key::Left),
                Step::Click(".ru-arrow"),
            ],
        }],
    }
}

/// What the retained table keeps its state in.
fn table_vars(v: &super::Vars) -> TableVars {
    TableVars {
        columns: v.columns.clone(),
        sort: v.sort.clone(),
        selected: v.row.clone(),
    }
}

fn table_of_widgets() -> Part {
    Part {
        what: "table of widgets",
        im: has(&["table"], im_table_of_widgets),
        widgets: has(&["table_with"], |ui, doc, at, v| {
            ui.table_with(
                doc,
                at,
                &v.flags,
                &table_vars(v),
                |ui, doc, at, on, col| match col {
                    0 => _ = ui.checkbox(doc, at, "On", &on),
                    _ => _ = ui.text(doc, at, move || lit(on.get())),
                },
                |a, b, _| a.cmp(b),
            );
        }),
        markup: has(&["table_with"], |ui, doc, at, v| {
            let vars = table_vars(v);
            ui! { ui, doc, at; []
                table_with(v.flags, vars, |a, b, _| a.cmp(b)) { |on, col|
                    if col == 0 { checkbox("On", on) }
                    if col == 1 { text(lit(on.get())) }
                }
            };
        }),
        c: has(
            &["table"],
            c!(|ui, v| {
                let order = c_flag_order(&*v);
                let mut shown = order.iter().position(|&o| o == (*v).row).unwrap_or(RUIN_NO_SELECTION);
                let mut cols = [("Name", true), ("Size", false)].map(|(name, sortable)| RuinColumn {
                    name: str(name),
                    width: 0.0,
                    sortable,
                });
                cols[0].width = (*v).widths[0];
                cols[1].width = (*v).widths[1];
                ruin_ui_table(
                    ui,
                    str("lamps"),
                    cols.as_mut_ptr(),
                    cols.len(),
                    &raw mut (*v).sort,
                    order.len(),
                    &raw mut shown,
                    Some(c_lamp),
                    v.cast(),
                );
                (*v).row = order.get(shown).copied().unwrap_or(RUIN_NO_SELECTION);
                (*v).widths = [cols[0].width, cols[1].width];
            }),
        ),
        steps: &[
            Step::Click(".ru-check:2"),
            Step::Click("dark"),
            Step::Click("Name"),
            Step::Click("Name"),
        ],
    }
}

fn boxes() -> Vec<Row> {
    vec![
        Row {
            name: "List box (single, multiple)",
            about: "a click, Ctrl and Shift clicks, arrows, Home and End (Shift extends)",
            next: "building only the rows in view of a long list",
            parts: vec![
                Part {
                    what: "list box",
                    im: has(&["list_box"], |ui, v| {
                        ui.list_box("Tree", &mut v.at, &ITEMS);
                    }),
                    widgets: has(&["list_box"], |ui, doc, at, v| {
                        ui.list_box(doc, at, "Tree", &v.at, &ITEMS);
                    }),
                    markup: has(&["list_box"], |ui, doc, at, v| {
                        ui! { ui, doc, at; [] list_box("Tree", v.at, ITEMS) };
                    }),
                    c: has(
                        &["list_box"],
                        c!(|ui, v| {
                            let items = ITEMS.map(str);
                            ruin_ui_list_box(ui, str("Tree"), &raw mut (*v).at, items.as_ptr(), items.len());
                        }),
                    ),
                    steps: &[Step::Click("Ash"), Step::Key(Key::Down), Step::Key(Key::End)],
                },
                Part {
                    what: "list box of several",
                    im: has(&["list_box_multi"], |ui, v| {
                        ui.list_box_multi("Trees", &mut v.flags, &ITEMS);
                    }),
                    widgets: has(&["list_box_multi"], |ui, doc, at, v| {
                        ui.list_box_multi(doc, at, "Trees", &v.flags, &ITEMS);
                    }),
                    markup: has(&["list_box_multi"], |ui, doc, at, v| {
                        ui! { ui, doc, at; [] list_box_multi("Trees", v.flags, ITEMS) };
                    }),
                    c: has(
                        &["list_box_multi"],
                        c!(|ui, v| {
                            let items = ITEMS.map(str);
                            let flags = (&raw mut (*v).flags).cast();
                            ruin_ui_list_box_multi(ui, str("Trees"), flags, items.as_ptr(), items.len());
                        }),
                    ),
                    steps: &[
                        Step::Click("Birch"),
                        Step::CtrlClick("Cedar"),
                        Step::Click("Ash"),
                        Step::ShiftClick("Cedar"),
                        Step::Key(Key::Home),
                        Step::ShiftKey(Key::Down),
                    ],
                },
            ],
        },
        Row {
            name: "Table (resizable, sortable, virtual rows)",
            about: "a heading's click sorts, its edge sizes its column, a press chooses a row; only the rows in view \
                    are built, and a cell holds any widgets. In im and C the app sorts; `ruin::widgets` sorts by a \
                    compare function, and `table` there is the quick one for text",
            next: "keys through the rows",
            parts: vec![
                Part {
                    what: "table",
                    im: has(&["table"], im_table),
                    widgets: has(&["table"], |ui, doc, at, v| {
                        let rows = ui.var(FILES.to_vec());
                        let vars = table_vars(v);
                        ui.table(
                            doc,
                            at,
                            &rows,
                            &vars,
                            |f, col, out| match col {
                                0 => out.push_str(f.0),
                                _ => out.push_str(&f.1.to_string()),
                            },
                            |a, b, _| by_name(a, b),
                        );
                    }),
                    markup: has(&["table"], |ui, doc, at, v| {
                        let (rows, vars) = (ui.var(FILES.to_vec()), table_vars(v));
                        ui! { ui, doc, at; []
                            table(
                                rows,
                                vars,
                                |f, col, out| match col {
                                    0 => out.push_str(f.0),
                                    _ => out.push_str(&f.1.to_string()),
                                },
                                |a, b, _| by_name(a, b),
                            )
                        };
                    }),
                    c: has(
                        &["table"],
                        c!(|ui, v| {
                            let order = c_sorted((*v).sort);
                            let mut shown = order.iter().position(|&o| o == (*v).row).unwrap_or(RUIN_NO_SELECTION);
                            let mut cols = [("Name", true), ("Size", false)].map(|(name, sortable)| RuinColumn {
                                name: str(name),
                                width: 0.0,
                                sortable,
                            });
                            cols[0].width = (*v).widths[0];
                            cols[1].width = (*v).widths[1];
                            ruin_ui_table(
                                ui,
                                str("files"),
                                cols.as_mut_ptr(),
                                cols.len(),
                                &raw mut (*v).sort,
                                FILES.len(),
                                &raw mut shown,
                                Some(c_cell),
                                v.cast(),
                            );
                            (*v).row = order.get(shown).copied().unwrap_or(RUIN_NO_SELECTION);
                            (*v).widths = [cols[0].width, cols[1].width];
                        }),
                    ),
                    steps: &[
                        Step::Click("Name"),
                        Step::Click("app.rs"),
                        Step::Click("Name"),
                        Step::Drag(".ru-grip", 25.0, 0.0),
                        Step::Click("90"),
                    ],
                },
                table_of_widgets(),
            ],
        },
        Row {
            name: "Log, console",
            about: "only the lines in view are built, and it keeps to the end",
            next: "filtering by level",
            parts: vec![Part {
                what: "log",
                im: has(&["log"], |ui, _| {
                    ui.log("log", &LINES, |l| *l);
                }),
                widgets: has(&["log"], |ui, doc, at, _| {
                    let lines = ui.var(LINES.to_vec());
                    ui.log(doc, at, &lines, |l, out| {
                        out.push_str(l.1);
                        l.0
                    });
                }),
                markup: has(&["log"], |ui, doc, at, _| {
                    let lines = ui.var(LINES.to_vec());
                    ui! { ui, doc, at; []
                        log(lines, |l, out| {
                            out.push_str(l.1);
                            l.0
                        })
                    };
                }),
                c: has(
                    &["log"],
                    c!(|ui, _v| {
                        let levels = [RUIN_LOG_INFO, RUIN_LOG_WARN, RUIN_LOG_ERROR];
                        let mut lines = levels.map(|level| RuinLogLine { level, text: str("") });
                        for (line, (_, text)) in lines.iter_mut().zip(LINES) {
                            line.text = str(text);
                        }
                        ruin_ui_log(ui, str("log"), lines.as_ptr(), lines.len());
                    }),
                ),
                steps: &[],
            }],
        },
    ]
}
