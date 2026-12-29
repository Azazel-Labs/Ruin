//! Menus.

use ruin::document::Key;
use ruin::widgets::ui;

use super::{Part, Row, Step, has, str};
use crate::immediate_captions::*;
use crate::immediate_layout::*;
use crate::immediate_toasts::*;
use crate::immediate_widgets::*;

pub(super) fn rows() -> Vec<Row> {
    vec![
        Row {
            name: "Menu bar, menus, submenus",
            about: "arrows, Home and End, Enter, Escape a level at a time, Tab out, and typing a label's start; [menu \
                    behavior](menus.md)",
            next: "",
            parts: vec![Part {
                what: "menu bar",
                im: has(&["menu_bar", "menu", "menu_item", "menu_check"], |ui, v| {
                    ui.menu_bar(|ui| {
                        ui.menu("File", |ui| {
                            if ui.menu_item("Save", "Ctrl+S").clicked() {
                                v.clicks += 1;
                            }
                            ui.menu("Recent", |ui| {
                                if ui.menu_item("Cave", "").clicked() {
                                    v.clicks += 10;
                                }
                            });
                        });
                        ui.menu("View", |ui| {
                            ui.menu_check("Grid", "G", &mut v.on);
                        });
                    });
                }),
                widgets: has(&["menu_bar", "menu", "menu_item", "menu_check"], |ui, doc, at, v| {
                    let bar = ui.menu_bar(doc, at);
                    let file = ui.menu(doc, bar, "File");
                    let clicks = v.clicks.clone();
                    ui.menu_item(doc, file, "Save", "Ctrl+S", move |_| clicks.update(|c| *c += 1));
                    let recent = ui.menu(doc, file, "Recent");
                    let clicks = v.clicks.clone();
                    ui.menu_item(doc, recent, "Cave", "", move |_| clicks.update(|c| *c += 10));
                    let view = ui.menu(doc, bar, "View");
                    ui.menu_check(doc, view, "Grid", "G", &v.on);
                }),
                markup: has(&["menu_bar", "menu", "menu_item", "menu_check"], |ui, doc, at, v| {
                    let clicks = &v.clicks;
                    ui! { ui, doc, at; [clicks]
                        menu_bar() {
                            menu("File") {
                                menu_item("Save", "Ctrl+S") => clicks.update(|c| *c += 1)
                                menu("Recent") { menu_item("Cave", "") => clicks.update(|c| *c += 10) }
                            }
                            menu("View") { menu_check("Grid", "G", v.on) }
                        }
                    };
                }),
                c: has(
                    &["menu_bar", "menu", "menu_item", "menu_check"],
                    c!(|ui, v| {
                        ruin_ui_menu_bar(
                            ui,
                            Some(c!(|ui, v| {
                                ruin_ui_menu(
                                    ui,
                                    str("File"),
                                    Some(c!(|ui, v| {
                                        if ruin_ui_menu_item(ui, str("Save"), str("Ctrl+S")).clicked {
                                            (*v).clicks += 1;
                                        }
                                        ruin_ui_menu(
                                            ui,
                                            str("Recent"),
                                            Some(c!(|ui, v| {
                                                if ruin_ui_menu_item(ui, str("Cave"), str("")).clicked {
                                                    (*v).clicks += 10;
                                                }
                                            })),
                                            v.cast(),
                                        );
                                    })),
                                    v.cast(),
                                );
                                ruin_ui_menu(
                                    ui,
                                    str("View"),
                                    Some(c!(|ui, v| {
                                        ruin_ui_menu_check(ui, str("Grid"), str("G"), &raw mut (*v).on);
                                    })),
                                    v.cast(),
                                );
                            })),
                            v.cast(),
                        );
                    }),
                ),
                steps: &[
                    Step::Click("File"),
                    Step::Click("Save"),
                    Step::Click("File"),
                    Step::Hover("View"),
                    Step::Click("Grid"),
                    Step::Click("File"),
                    Step::Key(Key::Down),
                    Step::Key(Key::Down),
                    Step::Key(Key::Right),
                    Step::Key(Key::Enter),
                    Step::Click("File"),
                    Step::Key(Key::Escape),
                ],
            }],
        },
        Row {
            name: "Context menu",
            about: "a right click, the Context Menu key or Shift+F10; the menu's keys, and the focus goes back after",
            next: "",
            parts: vec![Part {
                what: "context menu",
                im: has(&["context_menu"], |ui, v| {
                    let on = ui.button("Crate").node();
                    ui.context_menu(on, |ui| {
                        if ui.menu_item("Delete", "Del").clicked() {
                            v.clicks += 1;
                        }
                    });
                }),
                widgets: has(&["context_menu"], |ui, doc, at, v| {
                    let on = ui.button(doc, at, "Crate", |_| {});
                    let popup = ui.context_menu(doc, at, on);
                    let clicks = v.clicks.clone();
                    ui.menu_item(doc, popup, "Delete", "Del", move |_| clicks.update(|c| *c += 1));
                }),
                markup: has(&["context_menu"], |ui, doc, at, v| {
                    let clicks = &v.clicks;
                    ui! { ui, doc, at; [clicks]
                        on @ button("Crate")
                        context_menu(on) {
                            menu_item("Delete", "Del") => clicks.update(|c| *c += 1)
                        }
                    };
                }),
                c: has(
                    &["context_menu"],
                    c!(|ui, v| {
                        let on = ruin_ui_button(ui, str("Crate")).node;
                        ruin_ui_context_menu(
                            ui,
                            on,
                            Some(c!(|ui, v| {
                                if ruin_ui_menu_item(ui, str("Delete"), str("Del")).clicked {
                                    (*v).clicks += 1;
                                }
                            })),
                            v.cast(),
                        );
                    }),
                ),
                steps: &[
                    Step::RightClick("Crate"),
                    Step::Click("Delete"),
                    Step::RightClick("Crate"),
                    Step::Key(Key::Escape),
                    Step::Key(Key::ContextMenu),
                    Step::Key(Key::Enter),
                ],
            }],
        },
        Row {
            name: "Toasts",
            about: "short messages in the corner that go by themselves, or stay until closed; the pointer or the focus on them stops their time",
            next: "",
            parts: vec![Part {
                what: "toasts",
                im: has(&["toasts"], |ui, v| ui.toasts(&mut v.toasts)),
                widgets: has(&["toasts"], |ui, doc, at, v| {
                    ui.toasts(doc, at, &v.toasts);
                }),
                markup: has(&["toasts"], |ui, doc, at, v| {
                    ui! { ui, doc, at; [] toasts(v.toasts) };
                }),
                c: has(
                    &["toasts"],
                    c!(|ui, v| {
                        ruin_ui_toasts(ui, (*v).toasts);
                    }),
                ),
                steps: &[
                    Step::Seconds(3.0),
                    Step::Hover("Saved"),
                    Step::Seconds(10.0),
                    Step::Click(".ru-toast-close:1"),
                    Step::Seconds(10.0),
                ],
            }],
        },
        Row {
            name: "Captions",
            about: "what's said and heard, at the bottom, with who speaks: at the player's size and background, beside a signed video's image",
            next: "",
            parts: vec![Part {
                what: "captions",
                im: has(&["captions"], |ui, v| ui.captions(&mut v.captions)),
                widgets: has(&["captions"], |ui, doc, at, v| {
                    ui.captions(doc, at, &v.captions);
                }),
                markup: has(&["captions"], |ui, doc, at, v| {
                    ui! { ui, doc, at; [] captions(v.captions) };
                }),
                c: has(
                    &["captions"],
                    c!(|ui, v| {
                        ruin_ui_captions(ui, (*v).captions);
                    }),
                ),
                steps: &[Step::Seconds(1.0), Step::Seconds(10.0)],
            }],
        },
    ]
}
