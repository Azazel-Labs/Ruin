//! Text, buttons, and the boxes things go in.

use ruin::widgets::{px, ui};

use super::{Part, Row, Step, has, str};
use crate::immediate_layout::*;
use crate::immediate_widgets::*;

const ITEMS: [&str; 3] = ["Low", "High", "Full"];

pub(super) fn rows() -> Vec<Row> {
    vec![
        Row {
            name: "Text",
            about: "",
            next: "",
            parts: vec![Part {
                what: "text",
                im: has(&["text"], |ui, v| {
                    ui.text("Hello");
                    ui.text(format_args!("{} clicks", v.clicks));
                }),
                widgets: has(&["text", "text_with", "label"], |ui, doc, at, v| {
                    ui.label(doc, at, "Hello");
                    let clicks = v.clicks.clone();
                    ui.text(doc, at, move || format!("{} clicks", clicks.get()));
                }),
                markup: has(&["text", "label"], |ui, doc, at, v| {
                    let clicks = &v.clicks;
                    ui! { ui, doc, at; [clicks]
                        label("Hello")
                        text("{} clicks", clicks.get())
                    };
                }),
                c: has(
                    &["text"],
                    c!(|ui, v| {
                        ruin_ui_text(ui, str("Hello"));
                        ruin_ui_text(ui, str(&format!("{} clicks", (*v).clicks)));
                    }),
                ),
                steps: &[],
            }],
        },
        Row {
            name: "Button",
            about: "",
            next: "",
            parts: vec![Part {
                what: "button",
                im: has(&["button"], |ui, v| {
                    if ui.button("Save").clicked() {
                        v.clicks += 1;
                    }
                }),
                widgets: has(&["button"], |ui, doc, at, v| {
                    let clicks = v.clicks.clone();
                    ui.button(doc, at, "Save", move |_| clicks.update(|c| *c += 1));
                }),
                markup: has(&["button"], |ui, doc, at, v| {
                    let clicks = &v.clicks;
                    ui! { ui, doc, at; [clicks]
                        button("Save") => clicks.update(|c| *c += 1)
                    };
                }),
                c: has(
                    &["button"],
                    c!(|ui, v| {
                        if ruin_ui_button(ui, str("Save")).clicked {
                            (*v).clicks += 1;
                        }
                    }),
                ),
                steps: &[
                    Step::Click("Save"),
                    Step::Key(ruin::document::Key::Enter),
                    Step::Key(ruin::document::Key::Space),
                ],
            }],
        },
        Row {
            name: "The page's own classes, on any widget",
            about: "`ui!` names them after a widget's arguments: `button(\"Save\", class = \"big\", class:busy = saving.get())`",
            next: "",
            parts: vec![Part {
                what: "the page's own classes",
                im: has(&["class"], |ui, v| {
                    ui.class("big wide");
                    if v.on {
                        ui.class("lit");
                    }
                    ui.checkbox("Lamp", &mut v.on);
                }),
                widgets: has(&["class", "class_when"], |ui, doc, at, v| {
                    let on = v.on.clone();
                    ui.class("big wide").class_when("lit", move || on.get());
                    ui.checkbox(doc, at, "Lamp", &v.on);
                }),
                markup: has(&["class"], |ui, doc, at, v| {
                    let on = &v.on;
                    ui! { ui, doc, at; [on] checkbox("Lamp", on, class = "big wide", class:lit = on.get()) };
                }),
                c: has(
                    &["class"],
                    c!(|ui, v| {
                        ruin_ui_class(ui, str("big wide"));
                        if (*v).on {
                            ruin_ui_class(ui, str("lit"));
                        }
                        ruin_ui_checkbox(ui, str("Lamp"), &raw mut (*v).on);
                    }),
                ),
                steps: &[Step::Click("Lamp"), Step::Click("Lamp")],
            }],
        },
        Row {
            name: "Checkbox, toggle, radio group",
            about: "",
            next: "",
            parts: vec![
                Part {
                    what: "checkbox",
                    im: has(&["checkbox"], |ui, v| {
                        ui.checkbox("Shadows", &mut v.on);
                    }),
                    widgets: has(&["checkbox"], |ui, doc, at, v| {
                        ui.checkbox(doc, at, "Shadows", &v.on);
                    }),
                    markup: has(&["checkbox"], |ui, doc, at, v| {
                        ui! { ui, doc, at; [] checkbox("Shadows", v.on) };
                    }),
                    c: has(
                        &["checkbox"],
                        c!(|ui, v| {
                            ruin_ui_checkbox(ui, str("Shadows"), &raw mut (*v).on);
                        }),
                    ),
                    steps: &[Step::Click("Shadows"), Step::Key(ruin::document::Key::Space)],
                },
                Part {
                    what: "toggle",
                    im: has(&["toggle"], |ui, v| {
                        ui.toggle("Shadows", &mut v.on);
                    }),
                    widgets: has(&["toggle"], |ui, doc, at, v| {
                        ui.toggle(doc, at, "Shadows", &v.on);
                    }),
                    markup: has(&["toggle"], |ui, doc, at, v| {
                        ui! { ui, doc, at; [] toggle("Shadows", v.on) };
                    }),
                    c: has(
                        &["toggle"],
                        c!(|ui, v| {
                            ruin_ui_toggle(ui, str("Shadows"), &raw mut (*v).on);
                        }),
                    ),
                    steps: &[Step::Click("Shadows"), Step::Key(ruin::document::Key::Space)],
                },
                Part {
                    what: "radio",
                    im: has(&["radio"], |ui, v| {
                        for (label, n) in RADIOS {
                            ui.radio(label, &mut v.choice, n);
                        }
                    }),
                    widgets: has(&["radio"], |ui, doc, at, v| {
                        for (label, n) in RADIOS {
                            ui.radio(doc, at, label, &v.choice, n);
                        }
                    }),
                    markup: has(&["radio"], |ui, doc, at, v| {
                        ui! { ui, doc, at; []
                            radio("Low", v.choice, 1)
                            radio("High", v.choice, 2)
                        };
                    }),
                    c: has(
                        &["radio"],
                        c!(|ui, v| {
                            for (label, n) in RADIOS {
                                ruin_ui_radio(ui, str(label), &raw mut (*v).choice, n);
                            }
                        }),
                    ),
                    steps: &[Step::Click("Low"), Step::Click("High")],
                },
            ],
        },
        Row {
            name: "Progress bar",
            about: "",
            next: "",
            parts: vec![Part {
                what: "progress",
                im: has(&["progress"], |ui, v| {
                    ui.progress(v.amount);
                }),
                widgets: has(&["progress"], |ui, doc, at, v| {
                    let amount = v.amount.clone();
                    ui.progress(doc, at, move || amount.get());
                }),
                markup: has(&["progress"], |ui, doc, at, v| {
                    let amount = &v.amount;
                    ui! { ui, doc, at; [amount] progress(amount.get()) };
                }),
                c: has(
                    &["progress"],
                    c!(|ui, v| {
                        ruin_ui_progress(ui, (*v).amount);
                    }),
                ),
                steps: &[],
            }],
        },
        Row {
            name: "Plot",
            about: "",
            next: "",
            parts: vec![Part {
                what: "plot",
                im: has(&["plot_lines"], |ui, v| {
                    ui.plot_lines("Frames", &v.four);
                }),
                widgets: has(&["plot"], |ui, doc, at, v| {
                    let points = ui.var(v.four.peek().to_vec());
                    ui.plot(doc, at, "Frames", &points);
                }),
                markup: has(&["plot"], |ui, doc, at, v| {
                    let points = ui.var(v.four.peek().to_vec());
                    ui! { ui, doc, at; [] plot("Frames", points) };
                }),
                c: has(
                    &["plot_lines"],
                    c!(|ui, v| {
                        ruin_ui_plot_lines(ui, str("Frames"), (&raw const (*v).four).cast(), 4);
                    }),
                ),
                steps: &[],
            }],
        },
        Row {
            name: "Markup in a widget's place",
            about: "",
            next: "",
            parts: vec![Part {
                what: "html",
                im: has(&["html"], |ui, _| {
                    ui.html(MARKUP);
                }),
                widgets: has(&["html"], |ui, doc, at, _| {
                    ui.html(doc, at, MARKUP);
                }),
                markup: has(&["html"], |ui, doc, at, _| {
                    ui! { ui, doc, at; [] html(MARKUP) };
                }),
                c: has(
                    &["html"],
                    c!(|ui, _v| {
                        ruin_ui_html(ui, str(MARKUP));
                    }),
                ),
                steps: &[],
            }],
        },
        Row {
            name: "Elements of the page's own",
            about: "any tag, with a style that follows the app's values",
            next: "",
            parts: vec![
                Part {
                    what: "a list of the page's own",
                    im: has(&["element"], |ui, _| {
                        ui.class("bag").element("ul", |ui| {
                            for t in ["One", "Two"] {
                                ui.element("li", |ui| ui.text(t));
                            }
                        });
                    }),
                    widgets: has(&["element"], |ui, doc, at, _| {
                        let list = ui.element(doc, at, r#"<ul class="bag"></ul>"#);
                        for t in ["One", "Two"] {
                            let item = ui.element(doc, list, "<li></li>");
                            ui.label(doc, item, t);
                        }
                    }),
                    markup: has(&[], |ui, doc, at, _| {
                        ui! { ui, doc, at; []
                            ul.bag {
                                li { label("One") }
                                li { label("Two") }
                            }
                        };
                    }),
                    c: has(
                        &["element"],
                        c!(|ui, v| {
                            ruin_ui_class(ui, str("bag"));
                            ruin_ui_element(
                                ui,
                                str("ul"),
                                Some(c!(|ui, v| {
                                    ruin_ui_element(
                                        ui,
                                        str("li"),
                                        Some(c!(|ui, _v| {
                                            ruin_ui_text(ui, str("One"));
                                        })),
                                        v.cast(),
                                    );
                                    ruin_ui_element(
                                        ui,
                                        str("li"),
                                        Some(c!(|ui, _v| {
                                            ruin_ui_text(ui, str("Two"));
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
                    what: "a card that's clicked, as wide as the clicks make it",
                    im: has(&["element", "style"], |ui, v| {
                        let width = format!("width: {}px", 100 + 20 * v.clicks);
                        let (card, ()) = ui.class("card").style(&width).element("button", |ui| {
                            ui.text("Sword");
                            ui.text("12 gold");
                        });
                        if card.clicked() {
                            v.clicks += 1;
                        }
                    }),
                    widgets: has(&["element"], |ui, doc, at, v| {
                        let card = ui.element(doc, at, r#"<button class="card"></button>"#);
                        let clicks = v.clicks.clone();
                        ui.bind_attr(doc, card, "style", move || {
                            Some(format!("width: {}px", 100 + 20 * clicks.get()))
                        });
                        let clicks = v.clicks.clone();
                        ui.on_click(card, move |_| clicks.update(|c| *c += 1));
                        ui.label(doc, card, "Sword");
                        ui.label(doc, card, "12 gold");
                    }),
                    markup: has(&[], |ui, doc, at, v| {
                        let clicks = &v.clicks;
                        ui! { ui, doc, at; [clicks]
                            button.card(style:width = px((100 + 20 * clicks.get()) as f32)) {
                                label("Sword")
                                label("12 gold")
                            } => clicks.update(|c| *c += 1)
                        };
                    }),
                    c: has(
                        &["element", "style"],
                        c!(|ui, v| {
                            ruin_ui_class(ui, str("card"));
                            ruin_ui_style(ui, str(&format!("width: {}px", 100 + 20 * (*v).clicks)));
                            let card = ruin_ui_element(
                                ui,
                                str("button"),
                                Some(c!(|ui, _v| {
                                    ruin_ui_text(ui, str("Sword"));
                                    ruin_ui_text(ui, str("12 gold"));
                                })),
                                v.cast(),
                            );
                            if card.clicked {
                                (*v).clicks += 1;
                            }
                        }),
                    ),
                    steps: &[
                        Step::Click("Sword"),
                        Step::Click("12 gold"),
                        Step::Key(ruin::document::Key::Enter),
                        Step::Key(ruin::document::Key::Space),
                    ],
                },
            ],
        },
        Row {
            name: "Rows, groups, grids, lines and gaps",
            about: "",
            next: "",
            parts: vec![
                Part {
                    what: "row, group and separator",
                    im: has(&["row", "group", "separator"], |ui, _| {
                        ui.row(|ui| {
                            ui.text("One");
                            ui.text("Two");
                        });
                        ui.separator();
                        ui.group(|ui| ui.text("Three"));
                    }),
                    widgets: has(&["row", "group", "separator"], |ui, doc, at, _| {
                        let row = ui.row(doc, at);
                        ui.label(doc, row, "One");
                        ui.label(doc, row, "Two");
                        ui.separator(doc, at);
                        let group = ui.group(doc, at);
                        ui.label(doc, group, "Three");
                    }),
                    markup: has(&["row", "group", "separator"], |ui, doc, at, _| {
                        ui! { ui, doc, at; []
                            row() { label("One") label("Two") }
                            separator()
                            group() { label("Three") }
                        };
                    }),
                    c: has(
                        &["row", "group", "separator"],
                        c!(|ui, v| {
                            ruin_ui_row(
                                ui,
                                Some(c!(|ui, _v| {
                                    ruin_ui_text(ui, str("One"));
                                    ruin_ui_text(ui, str("Two"));
                                })),
                                v.cast(),
                            );
                            ruin_ui_separator(ui);
                            ruin_ui_group(
                                ui,
                                Some(c!(|ui, _v| {
                                    ruin_ui_text(ui, str("Three"));
                                })),
                                v.cast(),
                            );
                        }),
                    ),
                    steps: &[],
                },
                Part {
                    what: "grid",
                    im: has(&["grid"], |ui, _| {
                        ui.grid(2, |ui| {
                            for t in ["One", "Two", "Three"] {
                                ui.text(t);
                            }
                        });
                    }),
                    widgets: has(&["grid"], |ui, doc, at, _| {
                        let grid = ui.grid(doc, at);
                        doc.set_attr(grid, "style", Some(TWO_COLUMNS));
                        for t in ["One", "Two", "Three"] {
                            ui.label(doc, grid, t);
                        }
                    }),
                    markup: has(&["grid"], |ui, doc, at, _| {
                        ui! { ui, doc, at; [] two @ grid() { label("One") label("Two") label("Three") } };
                        doc.set_attr(two, "style", Some(TWO_COLUMNS));
                    }),
                    c: has(
                        &["grid"],
                        c!(|ui, v| {
                            ruin_ui_grid(
                                ui,
                                2,
                                Some(c!(|ui, _v| {
                                    for t in ["One", "Two", "Three"] {
                                        ruin_ui_text(ui, str(t));
                                    }
                                })),
                                v.cast(),
                            );
                        }),
                    ),
                    steps: &[],
                },
                Part {
                    what: "space",
                    im: has(&["space"], |ui, _| {
                        ui.space(12.0);
                        ui.text("Under");
                    }),
                    widgets: has(&["space"], |ui, doc, at, _| {
                        let space = ui.space(doc, at);
                        doc.set_attr(space, "style", Some("height: 12px"));
                        ui.label(doc, at, "Under");
                    }),
                    markup: has(&["space"], |ui, doc, at, _| {
                        ui! { ui, doc, at; [] gap @ space() label("Under") };
                        doc.set_attr(gap, "style", Some("height: 12px"));
                    }),
                    c: has(
                        &["space"],
                        c!(|ui, _v| {
                            ruin_ui_space(ui, 12.0);
                            ruin_ui_text(ui, str("Under"));
                        }),
                    ),
                    steps: &[],
                },
            ],
        },
        Row {
            name: "Window",
            about: "",
            next: "",
            parts: vec![Part {
                what: "window",
                im: has(&["window"], |ui, v| {
                    ui.window("Scene", |ui| ui.checkbox("Shadows", &mut v.on));
                }),
                widgets: has(&["window"], |ui, doc, at, v| {
                    let body = ui.window(doc, at, "Scene");
                    ui.checkbox(doc, body, "Shadows", &v.on);
                }),
                markup: has(&["window"], |ui, doc, at, v| {
                    ui! { ui, doc, at; [] window("Scene") { checkbox("Shadows", v.on) } };
                }),
                c: has(
                    &["window"],
                    c!(|ui, v| {
                        ruin_ui_window(
                            ui,
                            str("Scene"),
                            Some(c!(|ui, v| {
                                ruin_ui_checkbox(ui, str("Shadows"), &raw mut (*v).on);
                            })),
                            v.cast(),
                        );
                    }),
                ),
                steps: &[Step::Click("Shadows")],
            }],
        },
        Row {
            name: "Modal window",
            about: "over a page that waits for it: the focus stays in it and goes back after, and Escape or its button closes it",
            next: "",
            parts: vec![Part {
                what: "modal",
                im: has(&["modal"], |ui, v| {
                    v.on |= ui.button("Ask").clicked();
                    let done = ui.modal("Settings", &mut v.on, |ui| {
                        ui.combo("Quality", &mut v.at, &ITEMS);
                        ui.button("Done").clicked()
                    });
                    v.on &= done != Some(true);
                }),
                widgets: has(&["modal"], |ui, doc, at, v| {
                    let (ask, done) = (v.on.clone(), v.on.clone());
                    ui.button(doc, at, "Ask", move |_| ask.set(true));
                    let body = ui.modal(doc, at, "Settings", &v.on);
                    ui.combo(doc, body, "Quality", &v.at, &ITEMS);
                    ui.button(doc, body, "Done", move |_| done.set(false));
                }),
                markup: has(&["modal"], |ui, doc, at, v| {
                    let (ask, done) = (v.on.clone(), v.on.clone());
                    ui! { ui, doc, at; []
                        button("Ask") => ask.set(true)
                        modal("Settings", v.on) {
                            combo("Quality", v.at, ITEMS)
                            button("Done") => done.set(false)
                        }
                    };
                }),
                c: has(
                    &["modal"],
                    c!(|ui, v| {
                        (*v).on |= ruin_ui_button(ui, str("Ask")).clicked;
                        ruin_ui_modal(
                            ui,
                            str("Settings"),
                            &raw mut (*v).on,
                            Some(c!(|ui, v| {
                                let items = ITEMS.map(str);
                                ruin_ui_combo(ui, str("Quality"), &raw mut (*v).at, items.as_ptr(), items.len());
                                if ruin_ui_button(ui, str("Done")).clicked {
                                    (*v).on = false;
                                }
                            })),
                            v.cast(),
                        );
                    }),
                ),
                steps: &[
                    Step::Click("Ask"),
                    // Escape closes the picker's list, and then the window.
                    Step::Click(".ru-value"),
                    Step::Key(ruin::document::Key::Escape),
                    Step::Key(ruin::document::Key::Escape),
                    Step::Click("Ask"),
                    Step::Click(".ru-close"),
                    Step::Click("Ask"),
                    Step::Click("Done"),
                ],
            }],
        },
        Row {
            name: "Collapsing header",
            about: "",
            next: "",
            parts: vec![
                Part {
                    what: "collapsing",
                    im: has(&["collapsing"], |ui, _| {
                        ui.collapsing("More", |ui| ui.text("Inside"));
                    }),
                    widgets: has(&["collapse"], |ui, doc, at, v| {
                        let body = ui.collapse(doc, at, "More", &v.open);
                        ui.label(doc, body, "Inside");
                    }),
                    markup: has(&["collapse"], |ui, doc, at, v| {
                        ui! { ui, doc, at; [] collapse("More", v.open) { label("Inside") } };
                    }),
                    c: has(
                        &["collapsing"],
                        c!(|ui, v| {
                            ruin_ui_collapsing(
                                ui,
                                str("More"),
                                Some(c!(|ui, _v| {
                                    ruin_ui_text(ui, str("Inside"));
                                })),
                                v.cast(),
                            );
                        }),
                    ),
                    steps: &[Step::Click("More"), Step::Key(ruin::document::Key::Enter)],
                },
                Part {
                    what: "tree node",
                    im: has(&["tree_node"], |ui, _| {
                        ui.tree_node("More", |ui| ui.text("Inside"));
                    }),
                    widgets: has(&["tree"], |ui, doc, at, v| {
                        let body = ui.tree(doc, at, "More", &v.open);
                        ui.label(doc, body, "Inside");
                    }),
                    markup: has(&["tree"], |ui, doc, at, v| {
                        ui! { ui, doc, at; [] tree("More", v.open) { label("Inside") } };
                    }),
                    c: has(
                        &["tree_node"],
                        c!(|ui, v| {
                            ruin_ui_tree_node(
                                ui,
                                str("More"),
                                Some(c!(|ui, _v| {
                                    ruin_ui_text(ui, str("Inside"));
                                })),
                                v.cast(),
                            );
                        }),
                    ),
                    steps: &[Step::Click("More"), Step::Key(ruin::document::Key::Enter)],
                },
            ],
        },
        Row {
            name: "Tooltip",
            about: "after half a second of hover",
            next: "the core's `title`",
            parts: vec![Part {
                what: "tooltip",
                im: has(&["tooltip"], |ui, _| {
                    let save = ui.button("Save");
                    ui.tooltip(&save, "Writes the file");
                }),
                widgets: has(&["tooltip"], |ui, doc, at, _| {
                    let save = ui.button(doc, at, "Save", |_| {});
                    ui.tooltip(doc, at, save, "Writes the file");
                }),
                markup: has(&["tooltip"], |ui, doc, at, _| {
                    ui! { ui, doc, at; []
                        save @ button("Save")
                        tooltip(save, "Writes the file")
                    };
                }),
                c: has(
                    &["tooltip"],
                    c!(|ui, _v| {
                        let save = ruin_ui_button(ui, str("Save"));
                        ruin_ui_tooltip(ui, save.node, str("Writes the file"));
                    }),
                ),
                steps: &[Step::Hover("Save"), Step::Wait(40)],
            }],
        },
    ]
}

const RADIOS: [(&str, i32); 2] = [("Low", 1), ("High", 2)];
/// What immediate mode gives a grid of two columns: the retained one takes its columns from a style.
const TWO_COLUMNS: &str = "grid-template-columns: repeat(2, 1fr)";
const MARKUP: &str = "<p>Some <b>markup</b></p>";
