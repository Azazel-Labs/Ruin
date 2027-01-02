//! What edits a value: fields, sliders, combos, colors and text.

use ruin::code::{Answers, Suggesting};
use ruin::components::{CodeOptions, Minimap};
use ruin::document::Key;
use ruin::im::{DragSpec, Selected, SpinSpec};
use ruin::widgets::ui;

#[cfg(not(feature = "code-editor"))]
use super::Way;
use super::{Part, Row, Step, has, no, str};
use crate::ffi::RuinStr;
use crate::immediate_layout::*;
use crate::immediate_spin::*;
use crate::immediate_widgets::*;

/// A code editor's suggestions for when they're asked for.
fn when_asked() -> Suggesting {
    Suggesting {
        as_typed: false,
        ..Suggesting::default()
    }
}

/// A code editor whose app says what changes when something has another name.
fn renames() -> CodeOptions<'static> {
    CodeOptions::new("").answers(Answers {
        renames: true,
        ..Answers::default()
    })
}

/// A code editor that suggests by these, with less around its text than usual.
fn plain(suggesting: &Suggesting) -> CodeOptions<'_> {
    CodeOptions::new("")
        .suggesting(suggesting)
        .minimap(Minimap::Hidden)
        .sticky_lines(2)
}

const ITEMS: [&str; 3] = ["Off", "Low", "High"];
const LEVELS: [(i32, &str); 3] = [(0, "Off"), (1, "Low"), (2, "High")];

/// More than a combo shows without a box to search them.
const MANY: [&str; 12] = [
    "Ash", "Birch", "Cedar", "Elm", "Fir", "Hazel", "Larch", "Maple", "Oak", "Pine", "Rowan", "Yew",
];

fn c_items<const N: usize>(items: [&str; N]) -> [RuinStr; N] {
    items.map(str)
}

fn spin() -> SpinSpec {
    SpinSpec::new(1.0, 0.0, 10.0, 0).unwrap()
}

const C_SPIN: RuinSpinSpec = RuinSpinSpec {
    step: 1.0,
    min: 0.0,
    max: 10.0,
    decimals: 0,
};

/// [`DragSpec::int`], in C.
fn c_int() -> RuinDragSpec {
    let s = DragSpec::int();
    RuinDragSpec {
        speed: s.speed,
        min: s.min,
        max: s.max,
        decimals: u32::from(s.decimals),
    }
}

pub(super) fn rows() -> Vec<Row> {
    let mut rows = numbers();
    rows.extend(choices());
    rows.extend(texts());
    rows
}

fn numbers() -> Vec<Row> {
    vec![
        Row {
            name: "Drag field (min, max, step, format)",
            about: "Shift ×10, Alt ×0.1, a click or Enter to type, Escape cancels",
            next: "",
            parts: vec![
                Part {
                    what: "drag",
                    im: has(&["drag"], |ui, v| {
                        ui.drag("Speed", &mut v.amount, DragSpec::default());
                    }),
                    widgets: has(&["drag"], |ui, doc, at, v| {
                        ui.drag(doc, at, "Speed", &v.amount, DragSpec::default());
                    }),
                    markup: has(&["drag"], |ui, doc, at, v| {
                        ui! { ui, doc, at; [] drag("Speed", v.amount, DragSpec::default()) };
                    }),
                    c: has(
                        &["drag", "drag_defaults"],
                        c!(|ui, v| {
                            ruin_ui_drag(ui, str("Speed"), &raw mut (*v).amount, ruin_ui_drag_defaults());
                        }),
                    ),
                    steps: &[
                        Step::Drag(".ru-drag", 30.0, 0.0),
                        Step::Click(".ru-drag"),
                        Step::Type("7.25"),
                        Step::Key(Key::Enter),
                        Step::Click(".ru-drag"),
                        Step::Type("9"),
                        Step::Key(Key::Escape),
                    ],
                },
                Part {
                    what: "whole number",
                    im: has(&["drag_int"], |ui, v| {
                        ui.drag_int("Count", &mut v.choice, DragSpec::int());
                    }),
                    widgets: has(&["drag_int"], |ui, doc, at, v| {
                        ui.drag_int(doc, at, "Count", &v.choice, DragSpec::int());
                    }),
                    markup: has(&["drag_int"], |ui, doc, at, v| {
                        ui! { ui, doc, at; [] drag_int("Count", v.choice, DragSpec::int()) };
                    }),
                    c: has(
                        &["drag_int"],
                        c!(|ui, v| {
                            ruin_ui_drag_int(ui, str("Count"), &raw mut (*v).choice, c_int());
                        }),
                    ),
                    steps: &[Step::Drag(".ru-drag", 30.0, 0.0)],
                },
            ],
        },
        Row {
            name: "Vector fields, colored axes",
            about: "",
            next: "",
            parts: vec![
                Part {
                    what: "vec2",
                    im: has(&["vec2"], |ui, v| {
                        ui.vec2("At", &mut v.two, DragSpec::default());
                    }),
                    widgets: has(&["vec2"], |ui, doc, at, v| {
                        ui.vec2(doc, at, "At", &v.two, DragSpec::default());
                    }),
                    markup: has(&["vec2"], |ui, doc, at, v| {
                        ui! { ui, doc, at; [] vec2("At", v.two, DragSpec::default()) };
                    }),
                    c: has(
                        &["vec2"],
                        c!(|ui, v| {
                            let at = (&raw mut (*v).two).cast();
                            ruin_ui_vec2(ui, str("At"), at, ruin_ui_drag_defaults());
                        }),
                    ),
                    steps: &[Step::Drag(".ru-drag:1", 30.0, 0.0)],
                },
                Part {
                    what: "vec3",
                    im: has(&["vec3"], |ui, v| {
                        ui.vec3("At", &mut v.three, DragSpec::default());
                    }),
                    widgets: has(&["vec3"], |ui, doc, at, v| {
                        ui.vec3(doc, at, "At", &v.three, DragSpec::default());
                    }),
                    markup: has(&["vec3"], |ui, doc, at, v| {
                        ui! { ui, doc, at; [] vec3("At", v.three, DragSpec::default()) };
                    }),
                    c: has(
                        &["vec3"],
                        c!(|ui, v| {
                            let at = (&raw mut (*v).three).cast();
                            ruin_ui_vec3(ui, str("At"), at, ruin_ui_drag_defaults());
                        }),
                    ),
                    steps: &[Step::Drag(".ru-drag:2", 30.0, 0.0)],
                },
                Part {
                    what: "vec4",
                    im: has(&["vec4"], |ui, v| {
                        ui.vec4("At", &mut v.four, DragSpec::default());
                    }),
                    widgets: has(&["vec4"], |ui, doc, at, v| {
                        ui.vec4(doc, at, "At", &v.four, DragSpec::default());
                    }),
                    markup: has(&["vec4"], |ui, doc, at, v| {
                        ui! { ui, doc, at; [] vec4("At", v.four, DragSpec::default()) };
                    }),
                    c: has(
                        &["vec4"],
                        c!(|ui, v| {
                            let at = (&raw mut (*v).four).cast();
                            ruin_ui_vec4(ui, str("At"), at, ruin_ui_drag_defaults());
                        }),
                    ),
                    steps: &[Step::Drag(".ru-drag:3", -30.0, 0.0)],
                },
            ],
        },
        Row {
            name: "Slider",
            about: "the arrow keys, Page Up and Down, Home and End step it",
            next: "",
            parts: vec![Part {
                what: "slider",
                im: has(&["slider"], |ui, v| {
                    ui.slider("Volume", &mut v.amount, 0.0..=1.0);
                }),
                widgets: has(&["slider"], |ui, doc, at, v| {
                    ui.slider(doc, at, "Volume", &v.amount, 0.0..=1.0);
                }),
                markup: has(&["slider"], |ui, doc, at, v| {
                    ui! { ui, doc, at; [] slider("Volume", v.amount, 0.0..=1.0) };
                }),
                c: has(
                    &["slider"],
                    c!(|ui, v| {
                        ruin_ui_slider(ui, str("Volume"), &raw mut (*v).amount, 0.0, 1.0);
                    }),
                ),
                steps: &[
                    Step::Drag(".ru-track", 30.0, 0.0),
                    Step::Key(Key::Right),
                    Step::Key(Key::Down),
                    Step::Key(Key::PageUp),
                    Step::Key(Key::End),
                    Step::Key(Key::Home),
                ],
            }],
        },
        Row {
            name: "Spin box (arrows)",
            about: "a checked `SpinSpec`, commit and cancel, and stepping by keys; [behavior](spin.md)",
            next: "repeating while the pointer holds, stepping by the wheel",
            parts: vec![Part {
                what: "spin",
                im: has(&["spin"], |ui, v| {
                    ui.spin("Count", &mut v.number, spin());
                }),
                widgets: has(&["spin"], |ui, doc, at, v| {
                    ui.spin(doc, at, "Count", &v.number, spin());
                }),
                markup: has(&["spin"], |ui, doc, at, v| {
                    ui! { ui, doc, at; [] spin("Count", v.number, spin()) };
                }),
                c: has(
                    &["spin", "spin_defaults"],
                    c!(|ui, v| {
                        ruin_ui_spin(ui, str("Count"), &raw mut (*v).number, C_SPIN);
                    }),
                ),
                steps: &[
                    Step::Click(".ru-spin-up"),
                    Step::Click(".ru-spin-down"),
                    Step::Click(".ru-input"),
                    Step::Key(Key::Up),
                ],
            }],
        },
        Row {
            name: "Color swatch and picker (HSV, alpha, hex)",
            about: "a chip and its hex code, opening a square of saturation and value, hue and opacity strips, the \
                    channels as drag fields and the hex code to type",
            next: "eyedropper, saved colors",
            parts: vec![
                Part {
                    what: "color with opacity",
                    im: has(&["color"], |ui, v| {
                        ui.color("Fog", &mut v.four);
                    }),
                    widgets: has(&["color"], |ui, doc, at, v| {
                        ui.color(doc, at, "Fog", &v.four);
                    }),
                    markup: has(&["color"], |ui, doc, at, v| {
                        ui! { ui, doc, at; [] color("Fog", v.four) };
                    }),
                    c: has(
                        &["color"],
                        c!(|ui, v| {
                            ruin_ui_color(ui, str("Fog"), (&raw mut (*v).four).cast());
                        }),
                    ),
                    steps: &[
                        Step::Click(".ru-swatch"),
                        Step::Drag(".ru-sv", 20.0, 10.0),
                        Step::Drag(".ru-strip:1", -20.0, 0.0),
                        Step::Key(Key::Escape),
                        Step::Click(".ru-swatch"),
                        Step::Click(".ru-swatch"),
                    ],
                },
                Part {
                    what: "color",
                    im: has(&["color3"], |ui, v| {
                        ui.color3("Fog", &mut v.three);
                    }),
                    widgets: has(&["color3"], |ui, doc, at, v| {
                        ui.color3(doc, at, "Fog", &v.three);
                    }),
                    markup: has(&["color3"], |ui, doc, at, v| {
                        ui! { ui, doc, at; [] color3("Fog", v.three) };
                    }),
                    c: has(
                        &["color3"],
                        c!(|ui, v| {
                            ruin_ui_color3(ui, str("Fog"), (&raw mut (*v).three).cast());
                        }),
                    ),
                    steps: &[Step::Click(".ru-swatch"), Step::Drag(".ru-strip", 20.0, 0.0)],
                },
            ],
        },
    ]
}

fn choices() -> Vec<Row> {
    vec![Row {
        name: "Combo, searchable",
        about: "a search box past 9 items; the arrow keys, Home, End and typing go to an option, Enter chooses it",
        next: "",
        parts: vec![
            Part {
                what: "combo",
                im: has(&["combo"], |ui, v| {
                    ui.combo("Quality", &mut v.at, &ITEMS);
                }),
                widgets: has(&["combo"], |ui, doc, at, v| {
                    ui.combo(doc, at, "Quality", &v.at, &ITEMS);
                }),
                markup: has(&["combo"], |ui, doc, at, v| {
                    ui! { ui, doc, at; [] combo("Quality", v.at, ITEMS) };
                }),
                c: has(
                    &["combo"],
                    c!(|ui, v| {
                        let items = c_items(ITEMS);
                        ruin_ui_combo(ui, str("Quality"), &raw mut (*v).at, items.as_ptr(), items.len());
                    }),
                ),
                steps: &[
                    Step::Click(".ru-value"),
                    Step::Click("High"),
                    Step::Click(".ru-value"),
                    Step::Key(Key::Escape),
                    Step::Key(Key::Down),
                    Step::Wait(1),
                    Step::Key(Key::Up),
                    Step::Wait(1),
                    Step::Key(Key::Enter),
                    Step::Type("h"),
                    Step::Wait(1),
                    Step::Key(Key::Home),
                    Step::Key(Key::Tab),
                ],
            },
            Part {
                what: "combo to search",
                im: has(&["combo"], |ui, v| {
                    ui.combo("Tree", &mut v.at, &MANY);
                }),
                widgets: has(&["combo"], |ui, doc, at, v| {
                    ui.combo(doc, at, "Tree", &v.at, &MANY);
                }),
                markup: has(&["combo"], |ui, doc, at, v| {
                    ui! { ui, doc, at; [] combo("Tree", v.at, MANY) };
                }),
                c: has(
                    &["combo"],
                    c!(|ui, v| {
                        let items = c_items(MANY);
                        ruin_ui_combo(ui, str("Tree"), &raw mut (*v).at, items.as_ptr(), items.len());
                    }),
                ),
                steps: &[
                    Step::Click(".ru-value"),
                    Step::Type("ow"),
                    Step::Click("Rowan"),
                    Step::Type("ma"),
                    Step::Wait(1),
                    Step::Key(Key::Enter),
                    Step::Key(Key::Enter),
                    Step::Wait(1),
                    Step::Key(Key::Down),
                    Step::Wait(1),
                    Step::Key(Key::End),
                    Step::Key(Key::Escape),
                ],
            },
            Part {
                what: "combo of an enum",
                im: has(&["combo_enum"], |ui, v| {
                    ui.combo_enum("Quality", &mut v.choice, &LEVELS);
                }),
                widgets: has(&["combo_enum"], |ui, doc, at, v| {
                    ui.combo_enum(doc, at, "Quality", &v.choice, &LEVELS);
                }),
                markup: has(&["combo_enum"], |ui, doc, at, v| {
                    ui! { ui, doc, at; [] combo_enum("Quality", v.choice, &LEVELS) };
                }),
                c: no("C's enums are numbers: `ruin_ui_combo` takes the index"),
                steps: &[Step::Click(".ru-value"), Step::Click("Low")],
            },
            Part {
                what: "combo of any widgets",
                im: has(&["combo_with", "option"], |ui, v| {
                    ui.combo_with("Quality", ITEMS[v.at], |ui| {
                        for (i, item) in ITEMS.iter().enumerate() {
                            if ui.option(item, Selected::when(i == v.at)).clicked() {
                                v.at = i;
                            }
                        }
                    });
                }),
                widgets: has(&["combo_with", "option"], |ui, doc, at, v| {
                    let current = v.at.clone();
                    let popup = ui.combo_with(doc, at, "Quality", move || ITEMS[current.get()]);
                    for (i, item) in ITEMS.iter().enumerate() {
                        let (is, set) = (v.at.clone(), v.at.clone());
                        ui.option(doc, popup, item, move || is.get() == i, move |_| set.set(i));
                    }
                }),
                markup: has(&["combo_with", "option"], |ui, doc, at, v| {
                    let current = &v.at;
                    ui! { ui, doc, at; [current]
                        combo_with("Quality", ITEMS[current.get()]) {
                            option(ITEMS[0], current.get() == 0) => current.set(0)
                            option(ITEMS[1], current.get() == 1) => current.set(1)
                            option(ITEMS[2], current.get() == 2) => current.set(2)
                        }
                    };
                }),
                c: has(
                    &["combo_with", "option"],
                    c!(|ui, v| {
                        ruin_ui_combo_with(
                            ui,
                            str("Quality"),
                            str(ITEMS[(*v).at]),
                            Some(c!(|ui, v| {
                                for (i, item) in ITEMS.iter().enumerate() {
                                    if ruin_ui_option(ui, str(item), u32::from(i == (*v).at)).clicked {
                                        (*v).at = i;
                                    }
                                }
                            })),
                            v.cast(),
                        );
                    }),
                ),
                steps: &[Step::Click(".ru-value"), Step::Click("High")],
            },
        ],
    }]
}

fn texts() -> Vec<Row> {
    vec![
        Row {
            name: "Text input, placeholder, search box",
            about: "",
            next: "",
            parts: vec![
                Part {
                    what: "text input",
                    im: has(&["input_text"], |ui, v| {
                        ui.input_text("Name", &mut v.text);
                    }),
                    widgets: has(&["field"], |ui, doc, at, v| {
                        ui.field(doc, at, "Name", &v.text);
                    }),
                    markup: has(&["field"], |ui, doc, at, v| {
                        ui! { ui, doc, at; [] field("Name", v.text) };
                    }),
                    c: has(
                        &["input_text"],
                        c!(|ui, v| {
                            ruin_ui_input_text(ui, str("Name"), (*v).text);
                        }),
                    ),
                    steps: &[Step::Click(".ru-input"), Step::Key(Key::Home), Step::Type("L ")],
                },
                Part {
                    what: "search box",
                    im: has(&["search"], |ui, v| {
                        ui.search("Find a tree", &mut v.text);
                    }),
                    widgets: has(&["search"], |ui, doc, at, v| {
                        ui.search(doc, at, "Find a tree", &v.text);
                    }),
                    markup: has(&["search"], |ui, doc, at, v| {
                        ui! { ui, doc, at; [] search("Find a tree", v.text) };
                    }),
                    c: has(
                        &["search"],
                        c!(|ui, v| {
                            ruin_ui_search(ui, str("Find a tree"), (*v).text);
                        }),
                    ),
                    steps: &[
                        Step::Click(".ru-input"),
                        Step::Key(Key::SelectAll),
                        Step::Key(Key::Backspace),
                    ],
                },
            ],
        },
        Row {
            name: "Multiline text",
            about: "",
            next: "",
            parts: vec![Part {
                what: "multiline text",
                im: has(&["input_text_multiline"], |ui, v| {
                    ui.input_text_multiline("Notes", &mut v.text);
                }),
                widgets: has(&["textarea"], |ui, doc, at, v| {
                    ui.textarea(doc, at, "Notes", &v.text);
                }),
                markup: has(&["textarea"], |ui, doc, at, v| {
                    ui! { ui, doc, at; [] textarea("Notes", v.text) };
                }),
                c: has(
                    &["input_text_multiline"],
                    c!(|ui, v| {
                        ruin_ui_input_text_multiline(ui, str("Notes"), (*v).text);
                    }),
                ),
                steps: &[Step::Click(".ru-input"), Step::Key(Key::Enter), Step::Type("x")],
            }],
        },
        code_editor(),
    ]
}

fn code_editor() -> Row {
    Row {
        name: "Code editor",
        about: "VS Code's keys, grammars and themes, several cursors, undo, find, folding, suggestions, sticky lines and a minimap, and what the app knows: problems, hovers, definitions and renames; optional (`code-editor`)",
        next: "a client for language servers and a diff view",
        parts: vec![
            Part {
                what: "code editor",
                im: has(&["code_editor"], |ui, v| {
                    ui.code_editor("Source", &mut v.text, CodeOptions::new(""));
                }),
                widgets: has(&["code_editor"], |ui, doc, at, v| {
                    ui.code_editor(doc, at, "Source", &v.text, CodeOptions::new(""));
                }),
                markup: has(&["code_editor"], |ui, doc, at, v| {
                    ui! { ui, doc, at; [] code_editor("Source", v.text, CodeOptions::new("")) };
                }),
                #[cfg(feature = "code-editor")]
                c: has(
                    &["code_editor"],
                    c!(|ui, v| {
                        let options = crate::code_editor::RuinCodeOptions {
                            language: str(""),
                            theme: str(""),
                            read_only: false,
                            suggesting: std::ptr::null(),
                            answers: 0,
                            no_minimap: false,
                            no_sticky_scroll: false,
                            sticky_lines: 0,
                        };
                        crate::code_editor::ruin_ui_code_editor(ui, str("Source"), (*v).text, options);
                    }),
                ),
                #[cfg(not(feature = "code-editor"))]
                c: Way::Off(&["code_editor"]),
                steps: &[
                    Step::Click(".ru-code"),
                    Step::Key(Key::Enter),
                    Step::Type("(x"),
                    Step::Key(Key::SelectAll),
                    Step::Key(Key::Backspace),
                    // The word that's there already is suggested, and Enter takes it.
                    Step::Type("apple "),
                    Step::Type("a"),
                    Step::Type("p"),
                    Step::Key(Key::Enter),
                ],
            },
            Part {
                what: "what a code editor suggests and has around its text",
                im: has(&["code_editor"], |ui, v| {
                    ui.code_editor("Source", &mut v.text, plain(&when_asked()));
                }),
                widgets: has(&["code_editor"], |ui, doc, at, v| {
                    ui.code_editor(doc, at, "Source", &v.text, plain(&when_asked()));
                }),
                markup: has(&["code_editor"], |ui, doc, at, v| {
                    ui! { ui, doc, at; [] code_editor("Source", v.text, plain(&when_asked())) };
                }),
                #[cfg(feature = "code-editor")]
                c: has(
                    &["code_editor"],
                    c!(|ui, v| {
                        let when_asked = crate::code_suggestions::RuinCodeSuggesting {
                            flags: crate::code_suggestions::RUIN_SUGGEST_WHEN_ASKED,
                            characters: str(""),
                        };
                        let options = crate::code_editor::RuinCodeOptions {
                            language: str(""),
                            theme: str(""),
                            read_only: false,
                            suggesting: &raw const when_asked,
                            answers: 0,
                            no_minimap: true,
                            no_sticky_scroll: false,
                            sticky_lines: 2,
                        };
                        crate::code_editor::ruin_ui_code_editor(ui, str("Source"), (*v).text, options);
                    }),
                ),
                #[cfg(not(feature = "code-editor"))]
                c: Way::Off(&["code_editor"]),
                // No list opens by itself, so Enter breaks the line.
                steps: &[
                    Step::Click(".ru-code"),
                    Step::Type("apple "),
                    Step::Type("a"),
                    Step::Type("p"),
                    Step::Key(Key::Enter),
                ],
            },
            Part {
                what: "what an app answers about a code editor's text",
                im: has(&["code_editor"], |ui, v| {
                    ui.code_editor("Source", &mut v.text, renames());
                }),
                widgets: has(&["code_editor"], |ui, doc, at, v| {
                    ui.code_editor(doc, at, "Source", &v.text, renames());
                }),
                markup: has(&["code_editor"], |ui, doc, at, v| {
                    ui! { ui, doc, at; [] code_editor("Source", v.text, renames()) };
                }),
                #[cfg(feature = "code-editor")]
                c: has(
                    &["code_editor"],
                    c!(|ui, v| {
                        let options = crate::code_editor::RuinCodeOptions {
                            language: str(""),
                            theme: str(""),
                            read_only: false,
                            suggesting: std::ptr::null(),
                            answers: crate::code_answers::RUIN_CODE_ANSWERS_RENAMES,
                            no_minimap: false,
                            no_sticky_scroll: false,
                            sticky_lines: 0,
                        };
                        crate::code_editor::ruin_ui_code_editor(ui, str("Source"), (*v).text, options);
                    }),
                ),
                #[cfg(not(feature = "code-editor"))]
                c: Way::Off(&["code_editor"]),
                // The field for the new name opens only when the app answers.
                steps: &[
                    Step::Click(".ru-code"),
                    Step::Type("apple"),
                    Step::Named("F2"),
                    Step::Type("pear"),
                ],
            },
        ],
    }
}
