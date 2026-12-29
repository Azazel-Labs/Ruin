//! What an app's window is laid out with: panes, panels, tabs, docks and bars.

use ruin::document::Key;
use ruin::im::{self, Selected};
use ruin::widgets::{DockHooks, PanelOptions, Var, ui};

use super::{CValues, Part, Row, Step, Values, has, str};
use crate::ffi::RuinStr;
use crate::immediate::RuinUi;
use crate::immediate_collections::RUIN_NO_SELECTION;
use crate::immediate_dock::*;
use crate::immediate_layout::*;
use crate::immediate_widgets::*;

/// The way to a folder, as deep as the value `at` says.
const PATH: [&str; 3] = ["Project", "Textures", "Rocks"];
const LABELS: [&str; 3] = ["Scene", "Game", "Assets"];
/// An icon that's text.
const ICON: &str = "+";

/// The docks' app in immediate mode: panels with their names in them, a menu item of its own, and a panel `A` that
/// doesn't close.
struct Panels<'a>(&'a mut u32);

impl<'d> im::DockApp<'d> for Panels<'_> {
    fn panel(&mut self, ui: &mut im::Ui<'d>, name: &str) {
        ui.text(name);
    }

    fn tab_menu(&mut self, ui: &mut im::Ui<'d>, _name: &str) {
        if ui.menu_item("Count", "").clicked() {
            *self.0 += 1;
        }
    }

    fn may_close(&mut self, name: &str) -> bool {
        name != "A"
    }
}

/// [`PATH`] as deep as `v` says, for the retained breadcrumbs to follow.
fn path_of(ui: &mut ruin::widgets::Ui, doc: &mut ruin::document::Document, v: &super::Vars) -> Var<Vec<String>> {
    let path = ui.var(Vec::new());
    let (p, at) = (path.clone(), v.at.clone());
    ui.effect(doc, move |_| {
        p.set(PATH[..=at.get()].iter().map(|&s| s.to_owned()).collect())
    });
    path
}

fn closable() -> PanelOptions {
    PanelOptions {
        closable: true,
        ..PanelOptions::default()
    }
}

fn im_dock_with(ui: &mut im::Ui<'_>, v: &mut Values) {
    v.layout.set_defaults(closable());
    ui.dock_with("dock", &mut v.layout, &mut Panels(&mut v.clicks));
}

unsafe extern "C" fn c_panel(ui: *mut RuinUi, name: RuinStr, _: *mut std::ffi::c_void) {
    // SAFETY: the dock passes the frame's builder and a readable name.
    unsafe {
        ruin_ui_text(ui, name);
    }
}

unsafe extern "C" fn c_tab_menu(ui: *mut RuinUi, _: RuinStr, data: *mut std::ffi::c_void) {
    // SAFETY: the dock passes the frame's builder and the CValues it was given.
    unsafe {
        if ruin_ui_menu_item(ui, str("Count"), str("")).clicked {
            (*data.cast::<CValues>()).clicks += 1;
        }
    }
}

unsafe extern "C" fn c_may_close(name: RuinStr, _: *mut std::ffi::c_void) -> bool {
    // SAFETY: the dock passes a readable name.
    unsafe { std::slice::from_raw_parts(name.ptr.cast::<u8>(), name.len) != b"A" }
}

/// The retained dock's: an item in tabs' menus, and a panel that doesn't close.
fn hooks(v: &super::Vars) -> DockHooks {
    let clicks = v.clicks.clone();
    DockHooks::new()
        .tab_menu(move |ui, doc, at, _| {
            let clicks = clicks.clone();
            ui.menu_item(doc, at, "Count", "", move |_| clicks.update(|c| *c += 1));
        })
        .may_close(|_, name| name != "A")
}

pub(super) fn rows() -> Vec<Row> {
    let mut rows = panes();
    rows.push(docks());
    rows.extend(bars());
    rows
}

fn panes() -> Vec<Row> {
    vec![
        Row {
            name: "Tabs",
            about: "",
            next: "",
            parts: vec![Part {
                what: "tabs",
                im: has(&["tabs"], |ui, v| {
                    ui.tabs("views", &LABELS, &mut v.at);
                }),
                widgets: has(&["tabs"], |ui, doc, at, v| {
                    ui.tabs(doc, at, &LABELS, &v.at);
                }),
                markup: has(&["tabs"], |ui, doc, at, v| {
                    ui! { ui, doc, at; [] tabs(LABELS, v.at) };
                }),
                c: has(
                    &["tabs"],
                    c!(|ui, v| {
                        let labels = LABELS.map(str);
                        ruin_ui_tabs(ui, str("views"), &raw mut (*v).at, labels.as_ptr(), labels.len());
                    }),
                ),
                steps: &[Step::Click("Assets"), Step::Click("Scene")],
            }],
        },
        Row {
            name: "Breadcrumbs",
            about: "the path to where someone is: a click goes back to a part of it",
            next: "",
            parts: vec![Part {
                what: "breadcrumbs",
                im: has(&["breadcrumbs"], |ui, v| {
                    if ui.button("Open").clicked() {
                        v.at = 2;
                    }
                    if let Some(i) = ui.breadcrumbs("Folder", &PATH[..=v.at]) {
                        v.at = i;
                    }
                }),
                widgets: has(&["breadcrumbs"], |ui, doc, at, v| {
                    let (open, to) = (v.at.clone(), v.at.clone());
                    ui.button(doc, at, "Open", move |_| open.set(2));
                    let path = path_of(ui, doc, v);
                    ui.breadcrumbs(doc, at, "Folder", &path, move |i| to.set(i));
                }),
                markup: has(&["breadcrumbs"], |ui, doc, at, v| {
                    let deep = v.at.clone();
                    let path = path_of(ui, doc, v);
                    ui! { ui, doc, at; [deep]
                        button("Open") => deep.set(2)
                        breadcrumbs("Folder", path, |i| deep.set(i))
                    };
                }),
                c: has(
                    &["breadcrumbs"],
                    c!(|ui, v| {
                        if ruin_ui_button(ui, str("Open")).clicked {
                            (*v).at = 2;
                        }
                        let path = PATH.map(str);
                        let mut clicked = 0;
                        ruin_ui_breadcrumbs(ui, str("Folder"), path.as_ptr(), (*v).at + 1, &raw mut clicked);
                        if clicked != RUIN_NO_SELECTION {
                            (*v).at = clicked;
                        }
                    }),
                ),
                steps: &[
                    Step::Click("Project"),
                    Step::Click("Open"),
                    // Here is no button.
                    Step::Click("Rocks"),
                    // By keyboard, the focus goes on from where they went back to.
                    Step::Key(Key::Tab),
                    Step::Key(Key::Tab),
                    Step::Key(Key::Tab),
                    Step::Key(Key::Enter),
                    Step::ShiftKey(Key::Tab),
                    Step::Key(Key::Enter),
                ],
            }],
        },
        Row {
            name: "Splitters",
            about: "",
            next: "",
            parts: vec![
                Part {
                    what: "side by side",
                    im: has(&["split_h", "pane"], |ui, v| {
                        ui.split_h("main", &mut v.amount, |ui| {
                            ui.pane(|ui| ui.text("Left"));
                            ui.pane(|ui| ui.text("Right"));
                        });
                    }),
                    widgets: has(&["split_h"], |ui, doc, at, v| {
                        let (left, right) = ui.split_h(doc, at, &v.amount);
                        ui.label(doc, left, "Left");
                        ui.label(doc, right, "Right");
                    }),
                    markup: has(&["split_h", "pane"], |ui, doc, at, v| {
                        ui! { ui, doc, at; []
                            split_h(v.amount) {
                                pane() { label("Left") }
                                pane() { label("Right") }
                            }
                        };
                    }),
                    c: has(
                        &["split_h", "pane"],
                        c!(|ui, v| {
                            ruin_ui_split_h(
                                ui,
                                str("main"),
                                &raw mut (*v).amount,
                                Some(c!(|ui, v| {
                                    ruin_ui_pane(
                                        ui,
                                        Some(c!(|ui, _v| {
                                            ruin_ui_text(ui, str("Left"));
                                        })),
                                        v.cast(),
                                    );
                                    ruin_ui_pane(
                                        ui,
                                        Some(c!(|ui, _v| {
                                            ruin_ui_text(ui, str("Right"));
                                        })),
                                        v.cast(),
                                    );
                                })),
                                v.cast(),
                            );
                        }),
                    ),
                    steps: &[Step::Drag(".ru-splitter", 50.0, 0.0)],
                },
                Part {
                    what: "one over the other",
                    im: has(&["split_v", "pane"], |ui, v| {
                        ui.split_v("main", &mut v.amount, |ui| {
                            ui.pane(|ui| ui.text("Top"));
                            ui.pane(|ui| ui.text("Bottom"));
                        });
                    }),
                    widgets: has(&["split_v"], |ui, doc, at, v| {
                        let (top, bottom) = ui.split_v(doc, at, &v.amount);
                        ui.label(doc, top, "Top");
                        ui.label(doc, bottom, "Bottom");
                    }),
                    markup: has(&["split_v", "pane"], |ui, doc, at, v| {
                        ui! { ui, doc, at; []
                            split_v(v.amount) {
                                pane() { label("Top") }
                                pane() { label("Bottom") }
                            }
                        };
                    }),
                    c: has(
                        &["split_v", "pane"],
                        c!(|ui, v| {
                            ruin_ui_split_v(
                                ui,
                                str("main"),
                                &raw mut (*v).amount,
                                Some(c!(|ui, v| {
                                    ruin_ui_pane(
                                        ui,
                                        Some(c!(|ui, _v| {
                                            ruin_ui_text(ui, str("Top"));
                                        })),
                                        v.cast(),
                                    );
                                    ruin_ui_pane(
                                        ui,
                                        Some(c!(|ui, _v| {
                                            ruin_ui_text(ui, str("Bottom"));
                                        })),
                                        v.cast(),
                                    );
                                })),
                                v.cast(),
                            );
                        }),
                    ),
                    steps: &[Step::Drag(".ru-splitter", 0.0, 40.0)],
                },
            ],
        },
        Row {
            name: "App frame, panel, pane",
            about: "",
            next: "",
            parts: vec![
                Part {
                    what: "app and panel",
                    im: has(&["app", "panel"], |ui, _| {
                        ui.app(|ui| ui.panel("Inspector", |ui| ui.text("Nothing chosen")));
                    }),
                    widgets: has(&["app", "panel"], |ui, doc, at, _| {
                        let app = ui.app(doc, at);
                        let body = ui.panel(doc, app, "Inspector");
                        ui.label(doc, body, "Nothing chosen");
                    }),
                    markup: has(&["app", "panel"], |ui, doc, at, _| {
                        ui! { ui, doc, at; [] app() { panel("Inspector") { label("Nothing chosen") } } };
                    }),
                    c: has(
                        &["app", "panel"],
                        c!(|ui, v| {
                            ruin_ui_app(
                                ui,
                                Some(c!(|ui, v| {
                                    ruin_ui_panel(
                                        ui,
                                        str("Inspector"),
                                        Some(c!(|ui, _v| {
                                            ruin_ui_text(ui, str("Nothing chosen"));
                                        })),
                                        v.cast(),
                                    );
                                })),
                                v.cast(),
                            );
                        }),
                    ),
                    steps: &[],
                },
                Part {
                    what: "pane",
                    im: has(&["pane"], |ui, _| {
                        ui.app(|ui| ui.pane(|ui| ui.text("Fills it")));
                    }),
                    widgets: has(&["pane"], |ui, doc, at, _| {
                        let app = ui.app(doc, at);
                        let pane = ui.pane(doc, app);
                        ui.label(doc, pane, "Fills it");
                    }),
                    markup: has(&["pane"], |ui, doc, at, _| {
                        ui! { ui, doc, at; [] app() { pane() { label("Fills it") } } };
                    }),
                    c: has(
                        &["pane"],
                        c!(|ui, v| {
                            ruin_ui_app(
                                ui,
                                Some(c!(|ui, v| {
                                    ruin_ui_pane(
                                        ui,
                                        Some(c!(|ui, _v| {
                                            ruin_ui_text(ui, str("Fills it"));
                                        })),
                                        v.cast(),
                                    );
                                })),
                                v.cast(),
                            );
                        }),
                    ),
                    steps: &[],
                },
            ],
        },
    ]
}

fn docks() -> Row {
    Row {
        name: "Docking",
        about: "a `DockLayout` of stacks of tabs in splits, and floating windows over them: a tab dragged to a \
                stack's middle joins it, to an edge splits it, along tabs goes between them, and off the dock floats. \
                Panels keep their state when moved, and the layout saves as a line of text. What each panel may do, a \
                lock, and tabs' menus with the app's own items",
        next: "windows outside the app's window",
        parts: vec![
            Part {
                what: "dock",
                im: has(&["dock"], |ui, v| {
                    ui.dock("dock", &mut v.layout, |ui, name| {
                        ui.text(name);
                    });
                }),
                widgets: has(&["dock"], |ui, doc, at, v| {
                    ui.dock(doc, at, &v.layout, |ui, doc, at, name| {
                        ui.label(doc, at, name);
                    });
                }),
                markup: has(&["dock"], |ui, doc, at, v| {
                    ui! { ui, doc, at; []
                        dock(v.layout) {
                            "A" => { label("A") }
                            name => { label(name) }
                        }
                    };
                }),
                c: has(
                    &["dock"],
                    c!(|ui, v| {
                        ruin_ui_dock(ui, str("dock"), (*v).layout, Some(c_panel), v.cast());
                    }),
                ),
                steps: &[
                    Step::Click(".ru-dock-tab:1"),
                    Step::Drag(".ru-splitter", 60.0, 0.0),
                    Step::Drag(".ru-dock-tab", 480.0, 150.0),
                ],
            },
            Part {
                what: "tabs' menus and closing",
                im: has(&["dock_with"], im_dock_with),
                widgets: has(&["dock_with"], |ui, doc, at, v| {
                    v.layout.update(|l| l.set_defaults(closable()));
                    ui.dock_with(doc, at, &v.layout, hooks(v), |ui, doc, at, name| {
                        ui.label(doc, at, name);
                    });
                }),
                markup: has(&["dock", "hooks"], |ui, doc, at, v| {
                    v.layout.update(|l| l.set_defaults(closable()));
                    let hooks = hooks(v);
                    ui! { ui, doc, at; [] dock(v.layout, hooks = hooks) { name => { label(name) } } };
                }),
                c: has(
                    &["dock_with"],
                    c!(|ui, v| {
                        let options = RuinDockOptions {
                            defaults: RuinDockPanelOptions {
                                name: str(""),
                                flags: RUIN_DOCK_DEFAULT | RUIN_DOCK_CLOSABLE,
                                groups: str(""),
                            },
                            panels: std::ptr::null(),
                            panel_count: 0,
                            locked: false,
                            no_tab_menu: false,
                            hidden_actions: 0,
                            tab_menu: Some(c_tab_menu),
                            may_close: Some(c_may_close),
                        };
                        ruin_ui_dock_with(
                            ui,
                            str("dock"),
                            (*v).layout,
                            &raw const options,
                            Some(c_panel),
                            v.cast(),
                        );
                    }),
                ),
                steps: &[
                    Step::RightClick(".ru-dock-tab"),
                    Step::Click("Count"),
                    Step::Click(".ru-dock-close:1"),
                ],
            },
        ],
    }
}

fn bars() -> Vec<Row> {
    vec![
        Row {
            name: "Toolbar, icon buttons",
            about: "`icon` before a tool gives it one: text, a glyph or inline SVG",
            next: "",
            parts: vec![
                Part {
                    what: "toolbar",
                    im: has(&["toolbar", "tool", "tool_separator"], |ui, v| {
                        ui.toolbar(|ui| {
                            if ui.tool("Grid", Selected::when(v.on)).clicked() {
                                v.on = !v.on;
                            }
                            ui.tool_separator();
                            ui.tool("Snap", Selected::No);
                        });
                    }),
                    widgets: has(&["toolbar", "tool", "tool_separator"], |ui, doc, at, v| {
                        let bar = ui.toolbar(doc, at);
                        let (on, set) = (v.on.clone(), v.on.clone());
                        ui.tool(doc, bar, "Grid", move || on.get(), move |_| set.update(|v| *v = !*v));
                        ui.tool_separator(doc, bar);
                        ui.tool(doc, bar, "Snap", || false, |_| {});
                    }),
                    markup: has(&["toolbar", "tool", "tool_separator"], |ui, doc, at, v| {
                        let on = &v.on;
                        ui! { ui, doc, at; [on]
                            toolbar() {
                                tool("Grid", on.get()) => on.update(|v| *v = !*v)
                                tool_separator()
                                tool("Snap", false)
                            }
                        };
                    }),
                    c: has(
                        &["toolbar", "tool", "tool_separator"],
                        c!(|ui, v| {
                            ruin_ui_toolbar(
                                ui,
                                Some(c!(|ui, v| {
                                    if ruin_ui_tool(ui, str("Grid"), (*v).on.into()).clicked {
                                        (*v).on = !(*v).on;
                                    }
                                    ruin_ui_tool_separator(ui);
                                    ruin_ui_tool(ui, str("Snap"), RUIN_SELECTED_NO);
                                })),
                                v.cast(),
                            );
                        }),
                    ),
                    steps: &[Step::Click("Grid"), Step::Key(Key::Space)],
                },
                Part {
                    what: "icon",
                    im: has(&["icon"], |ui, _| {
                        ui.icon(ICON).tool("Add", Selected::No);
                    }),
                    widgets: has(&["icon"], |ui, doc, at, _| {
                        ui.icon(ICON).tool(doc, at, "Add", || false, |_| {});
                    }),
                    markup: has(&["tool", "icon"], |ui, doc, at, _| {
                        ui! { ui, doc, at; [] tool("Add", false, icon = ICON) };
                    }),
                    c: has(
                        &["icon"],
                        c!(|ui, _v| {
                            ruin_ui_icon(ui, str(ICON));
                            ruin_ui_tool(ui, str("Add"), RUIN_SELECTED_NO);
                        }),
                    ),
                    steps: &[],
                },
            ],
        },
        Row {
            name: "Status bar",
            about: "",
            next: "",
            parts: vec![Part {
                what: "status bar",
                im: has(&["status_bar"], |ui, _| {
                    ui.status_bar(|ui| ui.text("Ready"));
                }),
                widgets: has(&["status_bar"], |ui, doc, at, _| {
                    let bar = ui.status_bar(doc, at);
                    ui.label(doc, bar, "Ready");
                }),
                markup: has(&["status_bar"], |ui, doc, at, _| {
                    ui! { ui, doc, at; [] status_bar() { label("Ready") } };
                }),
                c: has(
                    &["status_bar"],
                    c!(|ui, v| {
                        ruin_ui_status_bar(
                            ui,
                            Some(c!(|ui, _v| {
                                ruin_ui_text(ui, str("Ready"));
                            })),
                            v.cast(),
                        );
                    }),
                ),
                steps: &[],
            }],
        },
    ]
}
