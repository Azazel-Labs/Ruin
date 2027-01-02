//! What each scene shows, the same for every library.

use std::fmt::Write as _;

use crate::Frames;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    /// The dashboard, with nothing changing.
    Idle,
    /// The pointer moving from button to button across a grid with hover styles, one button per frame.
    Hover,
    /// A table of numbers that all change every frame.
    LiveNumbers,
    /// The dashboard switching between light and dark themes every frame.
    Restyle,
    /// The dashboard's window changing width every frame.
    Resize,
    /// From nothing to the dashboard's first frame: parsing, fonts, layout, everything. An app starts once, so
    /// this is held to [`STARTUP_BUDGET_US`] rather than raced; every other scene sets each library up first.
    Startup,
    /// A grid of animated spinners (a turning arc that grows and shrinks, and a pulsing dot), a frame of time
    /// apart.
    Spinners,
    /// A list of 10,000 rows in a scrolling box, scrolled further every frame.
    Scrolling,
    /// A list of 1,000,000 rows, scrolled as the 10,000-row one is, with rows only for what's in view: a
    /// virtual list in Ruin, a list clipper in Dear ImGui, `show_rows` in egui.
    LongList,
    /// A feed of 200 rows in a scrolling box: each frame a new row comes in at the top and the oldest leaves
    /// at the bottom. Ruin adds and removes elements; the others keep the rows' text in a ring.
    Feed,
    /// Startup with the dashboard's styles written in `style` attributes instead of a style sheet. Ruin's
    /// only (the others have no style sheets to begin with), and run only when asked for by key.
    InlineStartup,
    /// A grid of cards that each draw a registered lightning effect, a frame of time apart; every 30 frames a
    /// row's cards take a class whose effect inputs transition. Ruin's only, run only when asked for by key.
    Effects,
    /// The playground's animation stress page (`examples/stress.html`), run as the playground runs it: 4,800
    /// tiles, each turning, changing color and breathing, a frame of time apart, with the animation events read
    /// each frame. Ruin's only, run only when asked for by key.
    Stress,
    /// The game HUD sample (`examples/rust/hud_demo.rs`) at its ×16 stress level, run as the playground runs it:
    /// about 4,600 elements, of which the app moves or changes some 2,500 a frame (foes, nameplates, radar
    /// blips and bars placed with `set_translate`, texts and classes), with about 1,200 animating. Ruin's
    /// only, run only when asked for by key.
    Hud,
    /// Parsing a big application style sheet ([`crate::app_sheet`]) alone, as `ruin::style::parse_sheet` does
    /// for each `<style>` and linked sheet. Ruin's only, run only when asked for by key.
    ParseSheet,
    /// From nothing to the first frame of a small panel that links the big sheet: parsing it, the panel's
    /// cascade, layout, paint and upload. Ruin's only, run only when asked for by key.
    ParseFrame,
    /// [`PANELS`] small panels opened and updated once, each linking the same big sheet, as an app that builds
    /// many documents does. Ruin's only, run only when asked for by key.
    ParseMany,
    /// From nothing to the first frame of a table: [`TABLE_ROWS`] rows of [`TABLE_COLUMNS`] numbers, its lines shared by
    /// the cells beside them (`border-collapse: collapse`). Ruin's only, run only when asked for by key.
    TableStart,
    /// The same table with one cell's number changing every frame. Ruin's only, run only when asked for by key.
    TableCell,
    /// [`Scene::TableStart`]'s cells in a grid with automatic columns, to compare tables with. Ruin's only, run only
    /// when asked for by key.
    GridStart,
    /// [`Scene::TableCell`]'s change in that grid. Ruin's only, run only when asked for by key.
    GridCell,
    /// A level editor's viewport ([`crate::gizmos`]): [`crate::gizmos::POINTS`] handles, a gizmo and lines, drawn again
    /// each frame while one handle is dragged. Ruin's only, run only when asked for by key.
    Gizmos,
    /// [`LAYERS`] see-through cards, each kept in a layer of its own, under a clock and with one card's number changing
    /// every frame: what a host does before it draws, up to asking which layers it may keep
    /// (`RenderCore::passes_changed`). Ruin's only, run only when asked for by key.
    Layers,
    /// [`Scene::Hover`] while its frames are recorded, as the inspector's Record does: each frame's costs are counted
    /// and it's recorded, by a recorder that's full from the first. Ruin's only, run only when asked for by key.
    HoverRecorded,
    /// The pointer on a card of the dashboard, then off the page, in turn: what comes under it and leaves holds all that
    /// the page does, and no rule styles any of it by that. Ruin's only, run only when asked for by key.
    HoverPage,
    /// A document of [`SECTIONS`] sections of text in a scrolling box, scrolled as the list of rows is, with
    /// `content-visibility: auto` on each section (`skips`) or without. Ruin's only, run only when asked for by key.
    Document { skips: bool },
    /// From nothing to the first frame of that document. Ruin's only, run only when asked for by key.
    OpenDocument { skips: bool },
}

pub const SCENES: &[Scene] = &[
    Scene::Idle,
    Scene::Hover,
    Scene::LiveNumbers,
    Scene::Restyle,
    Scene::Resize,
    Scene::Startup,
    Scene::Spinners,
    Scene::Scrolling,
    Scene::LongList,
    Scene::Feed,
];

/// Scenes run only when asked for by key, and only in Ruin: they measure Ruin against itself.
pub const RUIN_ONLY: &[Scene] = &[
    Scene::InlineStartup,
    Scene::Effects,
    Scene::Stress,
    Scene::Hud,
    Scene::ParseSheet,
    Scene::ParseFrame,
    Scene::ParseMany,
    Scene::TableStart,
    Scene::TableCell,
    Scene::GridStart,
    Scene::GridCell,
    Scene::Gizmos,
    Scene::Layers,
    Scene::HoverRecorded,
    Scene::HoverPage,
    Scene::Document { skips: true },
    Scene::Document { skips: false },
    Scene::OpenDocument { skips: true },
    Scene::OpenDocument { skips: false },
];

impl Scene {
    pub fn key(self) -> &'static str {
        match self {
            Scene::Idle => "idle",
            Scene::Hover => "hover",
            Scene::LiveNumbers => "live-numbers",
            Scene::Restyle => "restyle",
            Scene::Resize => "resize",
            Scene::Startup => "startup",
            Scene::Spinners => "spinners",
            Scene::Scrolling => "scrolling",
            Scene::LongList => "long-list",
            Scene::Feed => "feed",
            Scene::InlineStartup => "inline-startup",
            Scene::Effects => "effects",
            Scene::Stress => "stress",
            Scene::Hud => "hud",
            Scene::ParseSheet => "parse-sheet",
            Scene::ParseFrame => "parse-frame",
            Scene::ParseMany => "parse-many",
            Scene::TableStart => "table-start",
            Scene::TableCell => "table-cell",
            Scene::GridStart => "grid-start",
            Scene::GridCell => "grid-cell",
            Scene::Gizmos => "gizmos",
            Scene::Layers => "layers",
            Scene::HoverRecorded => "hover-recorded",
            Scene::HoverPage => "hover-page",
            Scene::Document { skips: true } => "document",
            Scene::Document { skips: false } => "document-whole",
            Scene::OpenDocument { skips: true } => "open-document",
            Scene::OpenDocument { skips: false } => "open-document-whole",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Scene::Idle => "Idle",
            Scene::Hover => "Hover",
            Scene::LiveNumbers => "Live numbers",
            Scene::Restyle => "Restyle",
            Scene::Resize => "Resize",
            Scene::Startup => "Startup",
            Scene::Spinners => "Spinners",
            Scene::Scrolling => "Scrolling",
            Scene::LongList => "Long list",
            Scene::Feed => "Feed",
            Scene::InlineStartup => "Inline startup",
            Scene::Effects => "Effects",
            Scene::Stress => "Stress",
            Scene::Hud => "HUD x16",
            Scene::ParseSheet => "Parse sheet",
            Scene::ParseFrame => "Parse frame",
            Scene::ParseMany => "Parse many",
            Scene::TableStart => "Table start",
            Scene::TableCell => "Table cell",
            Scene::GridStart => "Grid start",
            Scene::GridCell => "Grid cell",
            Scene::Gizmos => "Gizmos",
            Scene::Layers => "Layers",
            Scene::HoverRecorded => "Hover recorded",
            Scene::HoverPage => "Hover page",
            Scene::Document { skips: true } => "Document",
            Scene::Document { skips: false } => "Document whole",
            Scene::OpenDocument { skips: true } => "Open document",
            Scene::OpenDocument { skips: false } => "Open document whole",
        }
    }

    /// How many of the scene's first frames the video shows (`--video`), and how many a second: enough to see
    /// what changes, slow enough to follow (the themes and widths that switch every frame are shown at two a
    /// second).
    pub fn video_plan(self) -> (usize, u32) {
        match self {
            Scene::Idle
            | Scene::Startup
            | Scene::InlineStartup
            | Scene::ParseSheet
            | Scene::ParseFrame
            | Scene::ParseMany
            | Scene::TableStart
            | Scene::GridStart
            | Scene::OpenDocument { .. } => (1, 1),
            Scene::Restyle | Scene::Resize => (4, 2),
            Scene::LiveNumbers | Scene::TableCell | Scene::GridCell | Scene::Layers => (6, 3),
            Scene::Feed => (20, 10),
            Scene::Hover
            | Scene::HoverRecorded
            | Scene::HoverPage
            | Scene::Scrolling
            | Scene::LongList
            | Scene::Spinners
            | Scene::Effects
            | Scene::Stress
            | Scene::Hud
            | Scene::Gizmos
            | Scene::Document { .. } => (60, 30),
        }
    }

    pub fn frames(self) -> Frames {
        match self {
            Scene::Startup
            | Scene::InlineStartup
            | Scene::ParseFrame
            | Scene::TableStart
            | Scene::GridStart
            | Scene::OpenDocument { .. } => Frames { warmup: 2, timed: 20 },
            Scene::ParseSheet => Frames { warmup: 3, timed: 30 },
            Scene::ParseMany => Frames { warmup: 1, timed: 10 },
            _ => Frames { warmup: 30, timed: 300 },
        }
    }
}

/// The longest a start from nothing to the first frame may take: two frames at 60 Hz.
pub const STARTUP_BUDGET_US: f64 = 33_000.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Library {
    Ruin,
    /// Ruin's immediate mode, `ruin-im`.
    RuinIm,
    DearImGui,
    Egui,
}

impl Library {
    pub const ALL: [Library; 4] = [Library::Ruin, Library::RuinIm, Library::DearImGui, Library::Egui];

    pub fn key(self) -> &'static str {
        match self {
            Library::Ruin => "ruin",
            Library::RuinIm => "ruin-im",
            Library::DearImGui => "dear-imgui",
            Library::Egui => "egui",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Library::Ruin => "Ruin",
            Library::RuinIm => "Ruin im",
            Library::DearImGui => "Dear ImGui",
            Library::Egui => "egui",
        }
    }
}

/// The window width every scene starts at, and the one the resize scene alternates with.
pub const WIDTH: f32 = 1600.0;
pub const NARROW: f32 = 1400.0;

/// The dashboard: cards of a label, a value and a button, in a grid. 1,500 cards make about 10,500 nodes in
/// Ruin (an element and a text per label, value and button, and the card).
pub const CARDS: usize = 1500;
pub const CARD_COLUMNS: usize = 10;
/// The window height that shows the whole dashboard, in every library.
pub const DASHBOARD_HEIGHT: f32 = 12_000.0;

/// How many panels the many-documents scene opens, and the size each is laid out at.
pub const PANELS: usize = 30;
pub const PANEL: (f32, f32) = (480.0, 640.0);

/// The hover grid.
pub const BUTTONS: usize = 1000;
pub const BUTTON_COLUMNS: usize = 40;
pub const BUTTONS_HEIGHT: f32 = 1000.0;

/// The live table.
pub const NUMBERS: usize = 1000;
pub const NUMBER_COLUMNS: usize = 20;
pub const NUMBERS_HEIGHT: f32 = 1400.0;

/// The scrolling list: ROWS rows in a box LIST_HEIGHT pixels tall, in a window as tall.
pub const ROWS: usize = 10_000;
pub const LIST_HEIGHT: f32 = 600.0;

/// How far the list is scrolled at frame `i`: 37 pixels a frame, starting over every 40,000.
pub fn scroll_offset(i: usize) -> f32 {
    ((i + 1) * 37 % 40_000) as f32
}

pub fn row_label(i: usize) -> String {
    format!("Row {i}")
}

/// The long list's rows.
pub const LONG_ROWS: usize = 1_000_000;

/// The feed's rows.
pub const FEED_ROWS: usize = 200;

/// [`row_label`], written into `out`.
pub fn row_label_into(i: usize, out: &mut String) {
    out.clear();
    let _ = write!(out, "Row {i}");
}

/// [`value`], written into `out`.
pub fn value_into(i: usize, out: &mut String) {
    out.clear();
    let _ = write!(out, "{}", (i * 7919) % 10_000);
}

/// The spinner grid: each spinner is SPINNER pixels square.
pub const SPINNERS: usize = 100;
pub const SPINNER_COLUMNS: usize = 10;
pub const SPINNER: f32 = 48.0;
pub const SPINNER_GAP: f32 = 8.0;
pub const SPINNERS_HEIGHT: f32 = 600.0;
/// The playground's animation stress page, in the releases that have it (see [`crate::compat`]).
#[cfg(ruin_stress_page)]
pub const STRESS_HTML: &str = include_str!("../../examples/stress.html");
/// The playground's pane, which the stress page is laid out in (it's drawn as tall as it is).
pub const STRESS_PANE: (f32, f32) = (900.0, 700.0);
/// The arc's radius and width, and the dot's radius at rest.
pub const ARC_RADIUS: f32 = 18.0;
pub const ARC_WIDTH: f32 = 4.0;
pub const DOT_RADIUS: f32 = 4.0;

/// The time of frame `i`, in seconds.
/// The effects grid: cards in rows of EFFECT_COLUMNS, each drawing lightning around itself.
pub const EFFECT_CARDS: usize = 48;
pub const EFFECT_COLUMNS: usize = 6;
pub const EFFECTS_HEIGHT: f32 = 900.0;

pub fn effects_html() -> String {
    let mut html = format!(
        r#"<html><head><style>{THEME}
        .grid {{ display: grid; grid-template-columns: repeat({EFFECT_COLUMNS}, 120px); gap: 40px; padding: 30px }}
        .card {{ height: 60px; border-radius: 8px; background: #1c2040; effect: lightning; --lightning-reach: 12px;
                 transition: --lightning-reach 0.4s ease-out, --lightning-color 0.4s linear }}
        .card.hot {{ --lightning-reach: 20px; --lightning-color: #fc6 }}
        </style></head><body><div class="grid">"#
    );
    for _ in 0..EFFECT_CARDS {
        html.push_str(r#"<div class="card"></div>"#);
    }
    html.push_str("</div></body></html>");
    html
}

pub fn spinner_time(i: usize) -> f64 {
    (i + 1) as f64 / 60.0
}

/// A spinner at `t` seconds: the arc's start angle (radians, clockwise from the top, as y grows down), how much of
/// the circle it covers, and the dot's radius. The animation repeats every second.
pub fn spinner(t: f64) -> (f32, f32, f32) {
    let p = t.rem_euclid(1.0) as f32;
    let tri = if p < 0.5 { p * 2.0 } else { 2.0 - p * 2.0 };
    let start = -std::f32::consts::FRAC_PI_2 + p * std::f32::consts::TAU;
    (start, 0.08 + (0.75 - 0.08) * tri, DOT_RADIUS * (1.0 + 0.75 * tri))
}

/// The spinner as a Lottie animation, the same as [`spinner`] draws.
/// (ThorVG's runner reads the same file.)
pub const SPINNER_JSON: &str = include_str!("../assets/spinner.json");

/// The spinner grid in Ruin.
pub fn spinners_html() -> String {
    let mut html = format!(
        r#"<html><head><style>{THEME}
        .grid {{ display: grid; grid-template-columns: repeat({SPINNER_COLUMNS}, {SPINNER}px); gap: {SPINNER_GAP}px;
                 padding: {SPINNER_GAP}px }}
        lottie {{ width: {SPINNER}px; height: {SPINNER}px }}
        </style></head><body><div class="grid">"#
    );
    for _ in 0..SPINNERS {
        html.push_str(r#"<lottie src="spinner.json" loop></lottie>"#);
    }
    html.push_str("</div></body></html>");
    html
}

/// Where spinner `k`'s center is, for the immediate-mode libraries.
pub fn spinner_center(k: usize) -> (f32, f32) {
    let step = SPINNER + SPINNER_GAP;
    let (col, row) = ((k % SPINNER_COLUMNS) as f32, (k / SPINNER_COLUMNS) as f32);
    (
        SPINNER_GAP + col * step + SPINNER / 2.0,
        SPINNER_GAP + row * step + SPINNER / 2.0,
    )
}

pub fn label(i: usize) -> String {
    format!("Metric {i}")
}

pub fn value(i: usize) -> String {
    format!("{}", (i * 7919) % 10_000)
}

pub fn button_label(i: usize) -> String {
    format!("B{i}")
}

/// Number `i` of the live table at `frame`, written into `out`.
pub fn live_number(i: usize, frame: usize, out: &mut String) {
    out.clear();
    let v = ((i * 7919 + frame * 104_729) % 100_000) as f64 / 100.0;
    let _ = write!(out, "{v:.2}");
}

const THEME: &str = r#"
    :root { --bg: #f4f5f7; --panel: #ffffff; --text: #1c2030; --muted: #667085; --line: #dde0e8; --accent: #5b5bd6 }
    .dark { --bg: #12141a; --panel: #1b1e27; --text: #e8eaf0; --muted: #8a90a0; --line: #2a2f3c; --accent: #7c5cff }
    body { margin: 0; background: var(--bg); color: var(--text); font-size: 13px }
"#;

/// The dashboard in Ruin.
pub fn dashboard_html() -> String {
    let mut html = format!(
        r#"<html><head><style>{THEME}
        .grid {{ display: grid; grid-template-columns: repeat({CARD_COLUMNS}, 1fr); gap: 8px; padding: 8px }}
        .card {{ background: var(--panel); border: 1px solid var(--line); border-radius: 6px; padding: 8px }}
        .label {{ margin: 0; color: var(--muted); font-size: 11px }}
        .value {{ margin: 2px 0 6px; font-size: 18px; font-weight: 700 }}
        button {{ padding: 2px 8px; border: 1px solid var(--line); border-radius: 4px; background: var(--panel);
                  color: var(--text); font-size: 11px }}
        </style></head><body><div class="grid">"#
    );
    for i in 0..CARDS {
        let _ = write!(
            html,
            r#"<div class="card"><p class="label">{}</p><p class="value">{}</p><button>Open</button></div>"#,
            label(i),
            value(i)
        );
    }
    html.push_str("</div></body></html>");
    html
}

/// The dashboard in Ruin with every style in a `style` attribute, as a page made without a style sheet is.
pub fn inline_dashboard_html() -> String {
    let mut html = format!(
        r#"<html><head><style>{THEME}</style></head><body><div style="display: grid;
        grid-template-columns: repeat({CARD_COLUMNS}, 1fr); gap: 8px; padding: 8px">"#
    );
    for i in 0..CARDS {
        let _ = write!(
            html,
            concat!(
                r#"<div style="background: var(--panel); border: 1px solid var(--line); border-radius: 6px; padding: 8px">"#,
                r#"<p style="margin: 0; color: var(--muted); font-size: 11px">{}</p>"#,
                r#"<p style="margin: 2px 0 6px; font-size: 18px; font-weight: 700">{}</p>"#,
                r#"<button style="padding: 2px 8px; border: 1px solid var(--line); border-radius: 4px; "#,
                r#"background: var(--panel); color: var(--text); font-size: 11px">Open</button></div>"#
            ),
            label(i),
            value(i)
        );
    }
    html.push_str("</div></body></html>");
    html
}

/// The hover grid in Ruin.
pub fn buttons_html() -> String {
    let mut html = format!(
        r#"<html><head><style>{THEME}
        .grid {{ display: grid; grid-template-columns: repeat({BUTTON_COLUMNS}, 1fr); gap: 4px; padding: 8px }}
        button {{ padding: 4px 0; border: 1px solid var(--line); border-radius: 4px; background: var(--panel);
                  color: var(--text); font-size: 11px }}
        button:hover {{ background: #dde3ff; border-color: var(--accent) }}
        </style></head><body><div class="grid">"#
    );
    for i in 0..BUTTONS {
        let _ = write!(html, "<button>{}</button>", button_label(i));
    }
    html.push_str("</div></body></html>");
    html
}

/// The scrolling list in Ruin.
pub fn rows_html() -> String {
    let mut html = format!(
        r#"<html><head><style>{THEME}
        .list {{ height: {LIST_HEIGHT}px; overflow-y: scroll }}
        .row {{ display: flex; justify-content: space-between; padding: 2px 8px; border-bottom: 1px solid var(--line) }}
        </style></head><body><div class="list">"#
    );
    for i in 0..ROWS {
        let _ = write!(
            html,
            r#"<div class="row"><span>{}</span><span>{}</span></div>"#,
            row_label(i),
            value(i)
        );
    }
    html.push_str("</div></body></html>");
    html
}

/// The long list and the feed in Ruin: one row, the template their virtual lists make the rest from.
pub fn long_list_html() -> String {
    format!(
        r#"<html><head><style>{THEME}
        .list {{ height: {LIST_HEIGHT}px; overflow-y: scroll }}
        .row {{ display: flex; justify-content: space-between; padding: 2px 8px; border-bottom: 1px solid var(--line) }}
        </style></head><body><div class="list"><div class="row"><span>Row</span><span>0</span></div></div></body></html>"#
    )
}

/// The feed in Ruin before virtual lists could take rows in and out (0.43): every item is a row in the page,
/// newest first, which the scene adds to and takes from with element edits.
#[cfg(all(ruin_insert_clone, not(ruin_list_edits)))]
pub fn feed_html() -> String {
    let mut html = format!(
        r#"<html><head><style>{THEME}
        .list {{ height: {LIST_HEIGHT}px; overflow-y: scroll }}
        .row {{ display: flex; justify-content: space-between; padding: 2px 8px; border-bottom: 1px solid var(--line) }}
        </style></head><body><div class="list">"#
    );
    for i in (0..FEED_ROWS).rev() {
        let _ = write!(
            html,
            r#"<div class="row"><span>{}</span><span>{}</span></div>"#,
            row_label(i),
            value(i)
        );
    }
    html.push_str("</div></body></html>");
    html
}

/// The long document's sections, each a heading and one to five paragraphs.
pub const SECTIONS: usize = 1000;

/// The long document: `skips` leaves out the sections away from the view (`content-visibility`), none of them as tall as
/// the guess at how tall they are.
pub fn document_html(skips: bool) -> String {
    let auto = if skips {
        "content-visibility: auto; contain-intrinsic-size: 200px;"
    } else {
        ""
    };
    let mut html = format!(
        r#"<html><head><style>{THEME}
        .page {{ height: {LIST_HEIGHT}px; overflow-y: scroll }}
        section {{ {auto} padding: 8px 16px; border-bottom: 1px solid var(--line) }}
        h2 {{ margin: 0 0 6px; font-size: 18px }}
        p {{ margin: 0 0 8px; max-width: 640px; line-height: 1.5 }}
        </style></head><body><div class="page">"#
    );
    for i in 0..SECTIONS {
        let _ = write!(html, "<section><h2>Section {i}</h2>");
        for k in 0..1 + (i * 7919) % 5 {
            let _ = write!(
                html,
                "<p>Paragraph {k} of it says that metric {} was {} when it was read, <b>more</b> than the one before \
                 and less than the one after, as far as anyone who looked at both of them could tell.</p>",
                label(i),
                value(i + k)
            );
        }
        html.push_str("</section>");
    }
    html.push_str("</div></body></html>");
    html
}

/// The live table in Ruin.
pub fn numbers_html() -> String {
    let mut html = format!(
        r#"<html><head><style>{THEME}
        .grid {{ display: grid; grid-template-columns: repeat({NUMBER_COLUMNS}, 1fr); gap: 2px 8px; padding: 8px;
                 font-size: 12px }}
        .n {{ text-align: right }}
        </style></head><body><div class="grid">"#
    );
    let mut v = String::new();
    for i in 0..NUMBERS {
        live_number(i, 0, &mut v);
        let _ = write!(html, r#"<span class="n">{v}</span>"#);
    }
    html.push_str("</div></body></html>");
    html
}

/// The table of the table scenes.
pub const TABLE_ROWS: usize = 200;
pub const TABLE_COLUMNS: usize = 8;
pub const TABLE_HEIGHT: f32 = 6000.0;

const TABLE_CELL: &str = "padding: 4px 8px; text-align: right";

pub fn table_html() -> String {
    let mut html = format!(
        r#"<html><head><style>{THEME}
        table {{ border-collapse: collapse; margin: 8px }}
        td {{ {TABLE_CELL}; border: 1px solid var(--line) }}
        </style></head><body><table><tbody>"#
    );
    let mut v = String::new();
    for row in 0..TABLE_ROWS {
        html.push_str("<tr>");
        for column in 0..TABLE_COLUMNS {
            live_number(row * TABLE_COLUMNS + column, 0, &mut v);
            let _ = write!(html, "<td>{v}</td>");
        }
        html.push_str("</tr>");
    }
    html.push_str("</tbody></table></body></html>");
    html
}

/// The layers scene's cards, each isolated and see-through as a whole, so it's drawn into a layer of its own.
pub const LAYERS: usize = 200;

/// Number `i` of the layers scene at frame `frame`, always five digits long, as a clock's or a score's text keeps its
/// length: one that grows may have the page's records made again.
pub fn five_digits(i: usize, frame: usize, out: &mut String) {
    out.clear();
    let _ = write!(out, "{}", 10_000 + (i * 7919 + frame * 104_729) % 90_000);
}

/// A clock over a grid of [`LAYERS`] of the dashboard's cards, each a layer.
pub fn layers_html() -> String {
    let mut html = format!(
        r#"<html><head><style>{THEME}
        #clock {{ margin: 8px; width: 200px }}
        .grid {{ display: grid; grid-template-columns: repeat({CARD_COLUMNS}, 1fr); gap: 8px; padding: 8px }}
        .card {{ background: var(--panel); border: 1px solid var(--line); border-radius: 6px; padding: 8px;
                 isolation: isolate; opacity: 0.8 }}
        .label {{ margin: 0; color: var(--muted); font-size: 11px }}
        .value {{ margin: 2px 0 6px; font-size: 18px; font-weight: 700 }}
        </style></head><body><p id="clock">10000</p><div class="grid">"#
    );
    let mut v = String::new();
    for i in 0..LAYERS {
        five_digits(i, 0, &mut v);
        let _ = write!(
            html,
            r#"<div class="card"><p class="label">{}</p><p class="value">{v}</p></div>"#,
            label(i)
        );
    }
    html.push_str("</div></body></html>");
    html
}

/// [`table_html`]'s cells in a grid, each with the line below and to the right of it.
pub fn grid_html() -> String {
    let mut html = format!(
        r#"<html><head><style>{THEME}
        .grid {{ display: grid; grid-template-columns: repeat({TABLE_COLUMNS}, auto); width: max-content; margin: 8px;
                 border: 1px solid var(--line); border-width: 1px 0 0 1px }}
        .cell {{ {TABLE_CELL}; border: 1px solid var(--line); border-width: 0 1px 1px 0 }}
        </style></head><body><div class="grid">"#
    );
    let mut v = String::new();
    for i in 0..TABLE_ROWS * TABLE_COLUMNS {
        live_number(i, 0, &mut v);
        let _ = write!(html, r#"<span class="cell">{v}</span>"#);
    }
    html.push_str("</div></body></html>");
    html
}
