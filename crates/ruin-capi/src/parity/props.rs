//! Property grids.

use ruin::document::Key;
use ruin::im::{DragSpec, Prop};
use ruin::widgets::{self, ui};

use std::ffi::c_void;

use super::{CValues, Part, Row, Step, has, no, str};
use crate::ffi::RuinStr;
use crate::immediate::RuinUi;
use crate::immediate_layout::*;
use crate::immediate_list::*;
use crate::immediate_props::*;
use crate::immediate_widgets::*;

const START: f32 = 0.5;

/// Takes a list's first two items out, and adds one.
const REMOVE_TWO: Step = Step::Both(
    &Step::Both(&Step::Click(".ru-remove"), &Step::Click(".ru-remove")),
    &ADD,
);

/// Adds an item to a list. It takes the focus too, which a retained row keeps wherever its item goes, and which in
/// immediate mode, where an item is known by its place, stays there.
const ADD: Step = Step::Click(".ru-tool");

/// A row of a C program's named `name`, with nothing else said of it.
const fn c_prop(name: &str) -> RuinProp {
    RuinProp {
        name: str(name),
        tip: RuinStr::EMPTY,
        when: std::ptr::null_mut(),
        has_default: false,
        modified: false,
        disabled: false,
        mixed: false,
    }
}

/// A C program's list of `v`'s flags: it does to its array what the user asked for.
unsafe fn c_flags(ui: *mut RuinUi, v: *mut CValues, value: RuinItemBuild, rows: RuinItemBuild) {
    // SAFETY: the parity test gives its own live builder and values, which outlive the call.
    unsafe {
        let mut edit = RuinListEdit::default();
        let (prop, count) = (c_prop("Flags"), (*v).flag_count);
        ruin_ui_prop_list(ui, &raw const prop, count, value, rows, v.cast(), &raw mut edit);
        let flags = (&raw mut (*v).flags).cast();
        let count = &raw mut (*v).flag_count;
        ruin_list_edit_apply(
            &raw const edit,
            flags,
            count,
            (*v).flags.len(),
            size_of::<bool>(),
            std::ptr::null(),
        );
    }
}

/// A checkbox for one of [`c_flags`].
unsafe extern "C" fn c_flag(ui: *mut RuinUi, item: usize, v: *mut c_void) {
    // SAFETY: `c_flags` passes its own values, with a flag for each item.
    unsafe {
        let v = v.cast::<CValues>();
        ruin_ui_checkbox(ui, str(""), &raw mut (*v).flags[item]);
    }
}

/// What's beside the number of one of [`c_flags`] with a row of its own.
unsafe extern "C" fn c_text(ui: *mut RuinUi, _: usize, _: *mut c_void) {
    // SAFETY: the builder is the one this callback is given.
    unsafe {
        ruin_ui_text(ui, str("a flag"));
    }
}

/// The row of its own.
unsafe extern "C" fn c_up(ui: *mut RuinUi, item: usize, v: *mut c_void) {
    // SAFETY: `c_flags` passes its own values, with a flag for each item, which outlives the call.
    unsafe {
        let v = v.cast::<CValues>();
        let flag = &raw mut (*v).flags[item];
        ruin_ui_prop(ui, str("Up"), Some(c_check), flag.cast());
    }
}

unsafe extern "C" fn c_check(ui: *mut RuinUi, flag: *mut c_void) {
    // SAFETY: `c_up` passes a flag of its own.
    unsafe {
        ruin_ui_checkbox(ui, str(""), flag.cast());
    }
}

pub(super) fn rows() -> Vec<Row> {
    let mut parts = grids();
    parts.extend(kinds());
    parts.extend(richer());
    vec![Row {
        name: "[Property grid](properties.md), inspector",
        about: "one divider for every row, a search, and only what's changed; rows with a default, a checkbox, rows of \
                their own or no name",
        next: "headers that stay in view (sticky isn't supported), reflection through `ruin::reflector`",
        parts,
    }]
}

fn grids() -> Vec<Part> {
    vec![
        Part {
            what: "property grid",
            im: has(&["props", "prop", "prop_group"], |ui, v| {
                ui.props(|ui| {
                    ui.prop_group("Light", |ui| {
                        ui.prop("Shadows", |ui| ui.checkbox("", &mut v.on));
                        ui.prop("Speed", |ui| ui.drag("", &mut v.amount, DragSpec::default()));
                    });
                });
            }),
            widgets: has(&["props", "prop", "prop_group"], |ui, doc, at, v| {
                let grid = ui.props(doc, at);
                let open = ui.var(true);
                let rows = ui.prop_group(doc, grid, "Light", &open);
                let row = ui.prop(doc, rows, "Shadows");
                ui.checkbox(doc, row, "", &v.on);
                let row = ui.prop(doc, rows, "Speed");
                ui.drag(doc, row, "", &v.amount, DragSpec::default());
            }),
            markup: has(&["props", "prop", "prop_group"], |ui, doc, at, v| {
                let open = ui.var(true);
                ui! { ui, doc, at; []
                    props() {
                        prop_group("Light", open) {
                            prop("Shadows") { checkbox("", v.on) }
                            prop("Speed") { drag("", v.amount, DragSpec::default()) }
                        }
                    }
                };
            }),
            c: has(
                &["props", "prop", "prop_group"],
                c!(|ui, v| {
                    ruin_ui_props(
                        ui,
                        Some(c!(|ui, v| {
                            ruin_ui_prop_group(
                                ui,
                                str("Light"),
                                Some(c!(|ui, v| {
                                    ruin_ui_prop(
                                        ui,
                                        str("Shadows"),
                                        Some(c!(|ui, v| {
                                            ruin_ui_checkbox(ui, str(""), &raw mut (*v).on);
                                        })),
                                        v.cast(),
                                    );
                                    ruin_ui_prop(
                                        ui,
                                        str("Speed"),
                                        Some(c!(|ui, v| {
                                            ruin_ui_drag(ui, str(""), &raw mut (*v).amount, ruin_ui_drag_defaults());
                                        })),
                                        v.cast(),
                                    );
                                })),
                                v.cast(),
                            );
                        })),
                        v.cast(),
                    );
                }),
            ),
            steps: &[
                Step::Click(".ru-check"),
                Step::Drag(".ru-drag", 30.0, 0.0),
                Step::Click("Light"),
                Step::Click("Light"),
            ],
        },
        Part {
            what: "grid with a search, and rows with a default",
            im: has(&["props_with", "props_bar", "prop_or"], |ui, v| {
                ui.props_bar(&mut v.view);
                ui.props_with(&mut v.view, |ui| {
                    ui.prop_or("Speed", &mut v.amount, &START, |ui, x| {
                        ui.drag("", x, DragSpec::default())
                    });
                    ui.prop("Shadows", |ui| ui.checkbox("", &mut v.on));
                });
            }),
            widgets: has(&["props_with", "props_bar", "prop_or"], |ui, doc, at, v| {
                ui.props_bar(doc, at, &v.view);
                let grid = ui.props_with(doc, at, &v.view);
                let row = ui.prop_or(doc, grid, "Speed", &v.amount, START);
                ui.drag(doc, row, "", &v.amount, DragSpec::default());
                let row = ui.prop(doc, grid, "Shadows");
                ui.checkbox(doc, row, "", &v.on);
            }),
            markup: has(&["props_with", "props_bar", "prop_or"], |ui, doc, at, v| {
                ui! { ui, doc, at; []
                    props_bar(v.view)
                    props_with(v.view) {
                        prop_or("Speed", v.amount, START) { drag("", v.amount, DragSpec::default()) }
                        prop("Shadows") { checkbox("", v.on) }
                    }
                };
            }),
            c: has(
                &["props_view", "props_bar", "prop_row"],
                c!(|ui, v| {
                    ruin_ui_props_bar(ui, &raw mut (*v).view);
                    ruin_ui_props_view(
                        ui,
                        &raw mut (*v).view,
                        Some(c!(|ui, v| {
                            let prop = RuinProp {
                                has_default: true,
                                modified: (*v).amount != START,
                                ..c_prop("Speed")
                            };
                            let mut reset = false;
                            ruin_ui_prop_row(
                                ui,
                                &raw const prop,
                                Some(c!(|ui, v| {
                                    ruin_ui_drag(ui, str(""), &raw mut (*v).amount, ruin_ui_drag_defaults());
                                })),
                                v.cast(),
                                &raw mut reset,
                            );
                            if reset {
                                (*v).amount = START;
                            }
                            ruin_ui_prop(
                                ui,
                                str("Shadows"),
                                Some(c!(|ui, v| {
                                    ruin_ui_checkbox(ui, str(""), &raw mut (*v).on);
                                })),
                                v.cast(),
                            );
                        })),
                        v.cast(),
                    );
                }),
            ),
            steps: &[
                Step::Drag(".ru-drag", 30.0, 0.0),
                Step::Click(".ru-reset"),
                Step::Click(".ru-input"),
                Step::Type("sha"),
                Step::Drag(".ru-divide", 40.0, 0.0),
                Step::Click(".ru-tool"),
            ],
        },
        Part {
            what: "group closed at first",
            im: has(&["prop_group_closed"], |ui, _| {
                ui.props(|ui| {
                    ui.prop_group_closed("More", |ui| ui.prop("Name", |ui| ui.text("Ada")));
                });
            }),
            widgets: has(&["prop_group"], |ui, doc, at, v| {
                let grid = ui.props(doc, at);
                let rows = ui.prop_group(doc, grid, "More", &v.open);
                let row = ui.prop(doc, rows, "Name");
                ui.label(doc, row, "Ada");
            }),
            markup: has(&["prop_group"], |ui, doc, at, v| {
                ui! { ui, doc, at; [] props() { prop_group("More", v.open) { prop("Name") { label("Ada") } } } };
            }),
            c: has(
                &["prop_group_closed"],
                c!(|ui, v| {
                    ruin_ui_props(
                        ui,
                        Some(c!(|ui, v| {
                            ruin_ui_prop_group_closed(
                                ui,
                                str("More"),
                                Some(c!(|ui, v| {
                                    ruin_ui_prop(
                                        ui,
                                        str("Name"),
                                        Some(c!(|ui, _v| {
                                            ruin_ui_text(ui, str("Ada"));
                                        })),
                                        v.cast(),
                                    );
                                })),
                                v.cast(),
                            );
                        })),
                        v.cast(),
                    );
                }),
            ),
            steps: &[Step::Click("More"), Step::Key(Key::Enter)],
        },
    ]
}

fn kinds() -> Vec<Part> {
    vec![
        Part {
            what: "row as wide as the grid",
            im: has(&["prop_wide"], |ui, _| {
                ui.props(|ui| ui.prop_wide(|ui| ui.text("A note")));
            }),
            widgets: has(&["prop_wide"], |ui, doc, at, _| {
                let grid = ui.props(doc, at);
                let row = ui.prop_wide(doc, grid);
                ui.label(doc, row, "A note");
            }),
            markup: has(&["prop_wide"], |ui, doc, at, _| {
                ui! { ui, doc, at; [] props() { prop_wide() { label("A note") } } };
            }),
            c: has(
                &["prop_wide"],
                c!(|ui, v| {
                    ruin_ui_props(
                        ui,
                        Some(c!(|ui, v| {
                            ruin_ui_prop_wide(
                                ui,
                                Some(c!(|ui, _v| {
                                    ruin_ui_text(ui, str("A note"));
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
            what: "row with a checkbox",
            im: has(&["prop_row"], |ui, v| {
                ui.props(|ui| {
                    ui.prop_row(Prop::new("Fog").when(&mut v.on), |ui| {
                        ui.drag("", &mut v.amount, DragSpec::default())
                    });
                });
            }),
            widgets: has(&["prop_when"], |ui, doc, at, v| {
                let grid = ui.props(doc, at);
                let row = ui.prop_when(doc, grid, "Fog", &v.on);
                ui.drag(doc, row, "", &v.amount, DragSpec::default());
            }),
            markup: has(&["prop_when"], |ui, doc, at, v| {
                ui! { ui, doc, at; []
                    props() { prop_when("Fog", v.on) { drag("", v.amount, DragSpec::default()) } }
                };
            }),
            c: has(
                &["prop_row"],
                c!(|ui, v| {
                    ruin_ui_props(
                        ui,
                        Some(c!(|ui, v| {
                            let prop = RuinProp {
                                when: &raw mut (*v).on,
                                ..c_prop("Fog")
                            };
                            ruin_ui_prop_row(
                                ui,
                                &raw const prop,
                                Some(c!(|ui, v| {
                                    ruin_ui_drag(ui, str(""), &raw mut (*v).amount, ruin_ui_drag_defaults());
                                })),
                                v.cast(),
                                std::ptr::null_mut(),
                            );
                        })),
                        v.cast(),
                    );
                }),
            ),
            steps: &[Step::Click("Fog"), Step::Drag(".ru-drag", 30.0, 0.0)],
        },
        Part {
            what: "row with rows of its own",
            im: has(&["prop_node"], |ui, v| {
                ui.props(|ui| {
                    ui.prop_node(
                        "Body",
                        v,
                        |ui, _| ui.text("2 parts"),
                        |ui, v| ui.prop("Mass", |ui| ui.drag("", &mut v.amount, DragSpec::default())),
                    );
                });
            }),
            widgets: has(&["prop_node"], |ui, doc, at, v| {
                let grid = ui.props(doc, at);
                let (value, rows) = ui.prop_node(doc, grid, "Body", &v.open);
                ui.label(doc, value, "2 parts");
                let row = ui.prop(doc, rows, "Mass");
                ui.drag(doc, row, "", &v.amount, DragSpec::default());
            }),
            markup: has(&["prop_node"], |ui, doc, at, v| {
                ui! { ui, doc, at; []
                    props() {
                        prop_node("Body", v.open) {
                            value() { label("2 parts") }
                            rows() { prop("Mass") { drag("", v.amount, DragSpec::default()) } }
                        }
                    }
                };
            }),
            c: has(
                &["prop_node"],
                c!(|ui, v| {
                    ruin_ui_props(
                        ui,
                        Some(c!(|ui, v| {
                            let prop = c_prop("Body");
                            ruin_ui_prop_node(
                                ui,
                                &raw const prop,
                                Some(c!(|ui, _v| {
                                    ruin_ui_text(ui, str("2 parts"));
                                })),
                                Some(c!(|ui, v| {
                                    ruin_ui_prop(
                                        ui,
                                        str("Mass"),
                                        Some(c!(|ui, v| {
                                            ruin_ui_drag(ui, str(""), &raw mut (*v).amount, ruin_ui_drag_defaults());
                                        })),
                                        v.cast(),
                                    );
                                })),
                                v.cast(),
                                std::ptr::null_mut(),
                            );
                        })),
                        v.cast(),
                    );
                }),
            ),
            steps: &[
                Step::Click("Body"),
                Step::Drag(".ru-drag", 30.0, 0.0),
                Step::Click("Body"),
            ],
        },
    ]
}

/// Rows with more to them than a name, and those made of a list or a type.
fn richer() -> Vec<Part> {
    vec![
        Part {
            what: "row with a tip, turned off, or whose objects differ",
            im: has(&["prop_row"], |ui, v| {
                ui.checkbox("Usable", &mut v.on);
                ui.props(|ui| {
                    let prop = Prop::new("Speed").tip("In meters a second").enabled(v.on).mixed(!v.on);
                    ui.prop_row(prop, |ui| ui.drag("", &mut v.amount, DragSpec::default()));
                });
            }),
            widgets: has(&["prop"], |ui, doc, at, v| {
                ui.checkbox(doc, at, "Usable", &v.on);
                let grid = ui.props(doc, at);
                let (on, one) = (v.on.clone(), v.on.clone());
                let prop = widgets::Prop::new("Speed")
                    .tip("In meters a second")
                    .enabled(move || on.get())
                    .mixed(move || !one.get());
                let row = ui.prop(doc, grid, prop);
                ui.drag(doc, row, "", &v.amount, DragSpec::default());
            }),
            markup: has(&["prop", "tip", "enabled", "mixed"], |ui, doc, at, v| {
                let on = &v.on;
                ui! { ui, doc, at; [on]
                    checkbox("Usable", on)
                    props() {
                        prop("Speed", tip = "In meters a second", enabled = on.get(), mixed = !on.get()) {
                            drag("", v.amount, DragSpec::default())
                        }
                    }
                };
            }),
            c: has(
                &["prop_row"],
                c!(|ui, v| {
                    ruin_ui_checkbox(ui, str("Usable"), &raw mut (*v).on);
                    ruin_ui_props(
                        ui,
                        Some(c!(|ui, v| {
                            let prop = RuinProp {
                                tip: str("In meters a second"),
                                disabled: !(*v).on,
                                mixed: !(*v).on,
                                ..c_prop("Speed")
                            };
                            ruin_ui_prop_row(
                                ui,
                                &raw const prop,
                                Some(c!(|ui, v| {
                                    ruin_ui_drag(ui, str(""), &raw mut (*v).amount, ruin_ui_drag_defaults());
                                })),
                                v.cast(),
                                std::ptr::null_mut(),
                            );
                        })),
                        v.cast(),
                    );
                }),
            ),
            steps: &[
                Step::Click("Usable"),
                Step::Drag(".ru-drag", 30.0, 0.0),
                Step::Hover("Speed"),
                Step::Seconds(1.0),
                Step::Click("Usable"),
            ],
        },
        Part {
            what: "row for several objects",
            im: has(&["prop_many"], |ui, v| {
                let [a, b] = &mut v.two;
                ui.props(|ui| {
                    ui.prop_many("Speed", &mut [a, b], |ui, x| ui.drag("", x, DragSpec::default()));
                });
            }),
            widgets: has(&["prop_many"], |ui, doc, at, v| {
                let two = apart(ui, doc, v);
                let grid = ui.props(doc, at);
                if let Some((row, x)) = ui.prop_many(doc, grid, "Speed", &two) {
                    ui.drag(doc, row, "", &x, DragSpec::default());
                }
            }),
            markup: has(&["prop_many"], |ui, doc, at, v| {
                let [a, b] = apart(ui, doc, v);
                ui! { ui, doc, at; []
                    props() {
                        prop_many("Speed", [a, b]) { x => { drag("", x, DragSpec::default()) } }
                    }
                };
            }),
            c: has(
                &["prop_row"],
                c!(|ui, v| {
                    ruin_ui_props(
                        ui,
                        Some(c!(|ui, v| {
                            let two = (*v).two;
                            let prop = RuinProp {
                                mixed: two[0] != two[1],
                                ..c_prop("Speed")
                            };
                            ruin_ui_prop_row(
                                ui,
                                &raw const prop,
                                Some(c!(|ui, v| {
                                    let mut x = (*v).two[0];
                                    if ruin_ui_drag(ui, str(""), &raw mut x, ruin_ui_drag_defaults()).changed {
                                        (*v).two = [x, x];
                                    }
                                })),
                                v.cast(),
                                std::ptr::null_mut(),
                            );
                        })),
                        v.cast(),
                    );
                }),
            ),
            steps: &[Step::Drag(".ru-drag", 30.0, 0.0)],
        },
        Part {
            what: "list whose items are added, moved and removed",
            im: has(&["prop_list"], |ui, v| {
                ui.props(|ui| {
                    ui.prop_list("Flags", &mut v.flags, || false, |ui, on| ui.checkbox("", on));
                });
            }),
            widgets: has(&["prop_list"], |ui, doc, at, v| {
                let grid = ui.props(doc, at);
                ui.prop_list(
                    doc,
                    grid,
                    "Flags",
                    &v.flags,
                    || false,
                    |ui, doc, at, on| {
                        ui.checkbox(doc, at, "", &on);
                    },
                );
            }),
            markup: has(&["prop_list"], |ui, doc, at, v| {
                ui! { ui, doc, at; []
                    props() {
                        prop_list("Flags", v.flags, || false) { on => { checkbox("", on) } }
                    }
                };
            }),
            c: has(
                &["prop_list"],
                c!(|ui, v| {
                    ruin_ui_props(ui, Some(c!(|ui, v| { c_flags(ui, v, Some(c_flag), None) })), v.cast());
                }),
            ),
            steps: &[
                Step::Click(".ru-arrow"),
                Step::Click(".ru-check"),
                Step::Both(&Step::Drag(".ru-grab", 0.0, 30.0), &ADD),
                REMOVE_TWO,
            ],
        },
        Part {
            what: "list whose items have rows of their own",
            im: has(&["prop_list_nodes"], |ui, v| {
                ui.props(|ui| {
                    ui.prop_list_nodes(
                        "Flags",
                        &mut v.flags,
                        || false,
                        |ui, _| ui.text("a flag"),
                        |ui, on| ui.prop("Up", |ui| ui.checkbox("", on)).changed(),
                    );
                });
            }),
            widgets: has(&["prop_list_nodes"], |ui, doc, at, v| {
                let grid = ui.props(doc, at);
                ui.prop_list_nodes(
                    doc,
                    grid,
                    "Flags",
                    &v.flags,
                    || false,
                    |ui, doc, at, _| _ = ui.label(doc, at, "a flag"),
                    |ui, doc, rows, on| {
                        let row = ui.prop(doc, rows, "Up");
                        ui.checkbox(doc, row, "", &on);
                    },
                );
            }),
            markup: has(&["prop_list"], |ui, doc, at, v| {
                ui! { ui, doc, at; []
                    props() {
                        prop_list("Flags", v.flags, || false) {
                            on => {
                                value() { label("a flag") }
                                rows() { prop("Up") { checkbox("", on) } }
                            }
                        }
                    }
                };
            }),
            c: has(
                &["prop_list"],
                c!(|ui, v| {
                    ruin_ui_props(
                        ui,
                        Some(c!(|ui, v| { c_flags(ui, v, Some(c_text), Some(c_up)) })),
                        v.cast(),
                    );
                }),
            ),
            steps: &[
                Step::Click("Flags"),
                Step::Click("0"),
                Step::Click(".ru-check"),
                // Closed first: what's open stays at its place in immediate mode too.
                Step::Click("0"),
                REMOVE_TWO,
            ],
        },
        Part {
            what: "rows made of a Rust type",
            im: has(&["inspect", "inspect_as", "inspect_or", "inspect_rows"], |ui, v| {
                ui.props(|ui| {
                    ui.inspect("Shadows", &mut v.on);
                    ui.inspect("Position", &mut v.three);
                });
            }),
            widgets: no("to come: each field needs a `Var`, which `#[derive(Bind)]` could make"),
            markup: no("to come, with the widgets"),
            c: no("a C struct doesn't say what its fields are: build a row for each"),
            steps: &[Step::Click(".ru-check")],
        },
    ]
}

/// The two values that immediate mode's row for several objects edits, each a [`widgets::Var`] as an app has them.
fn apart(ui: &mut widgets::Ui, doc: &mut ruin::document::Document, v: &super::Vars) -> [widgets::Var<f32>; 2] {
    let two = v.two.peek().map(|x| ui.var(x));
    let (all, [a, b]) = (v.two.clone(), two.clone());
    ui.effect(doc, move |_| all.set([a.get(), b.get()]));
    two
}
