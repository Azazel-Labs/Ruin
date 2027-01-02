//! A window whose title bar is the page's own: HTML and CSS draw all of it, `window-drag: move` is what the window is
//! dragged by (a double click maximizes it, a right click opens the system's menu on Windows), and three buttons
//! minimize, maximize and close it.
//!
//! `cargo run -p ruin --features window --example window_title_bar`

use ruin::document::{Document, EventKind};
use ruin::window::{AppFrame, FrameFn, Options, run_app};

const PAGE: &str = r#"<html><head><style>
html, body { margin: 0; height: 100% }
body { display: flex; flex-direction: column; background: #f6f1e7; color: #2b2620; font-size: 14px;
       box-shadow: inset 0 0 0 1px #cbbfa8 }
.bar { display: flex; align-items: center; height: 40px; padding-left: 14px;
       background: #2b2620; color: #f6f1e7; window-drag: move }
.bar svg { width: 16px; height: 16px; fill: none; stroke: #e2a94f; stroke-width: 2 }
.bar .name { flex: 1; margin-left: 10px; font-weight: 600 }
.bar button { width: 46px; height: 40px; padding: 0; border: 0; border-radius: 0; background: transparent;
              color: inherit; window-drag: none }
.bar button svg { width: 10px; height: 10px; stroke: currentColor; stroke-width: 1 }
.bar button:hover { background: #4a4238 }
.bar #close:hover { background: #c4392b }
.maximized #maximize .fill, #maximize .back { display: none }
.maximized #maximize .back { display: inline }
main { flex: 1; padding: 28px 32px }
h1 { margin: 0 0 8px; font-size: 24px }
</style></head><body id="page">
<div class="bar">
  <svg viewBox="0 0 16 16"><path d="M2 13 L6 5 L9 10 L11 7 L14 13 Z"/></svg>
  <span class="name">Trail notes</span>
  <button id="minimize" aria-label="Minimize"><svg viewBox="0 0 10 10"><path d="M0 5.5 H10"/></svg></button>
  <button id="maximize" aria-label="Maximize"><svg viewBox="0 0 10 10"><path class="fill" d="M.5 .5 H9.5 V9.5 H.5 Z"/>
    <path class="back" d="M.5 2.5 H7.5 V9.5 H.5 Z M2.5 2.5 V.5 H9.5 V7.5 H7.5"/></svg></button>
  <button id="close" aria-label="Close"><svg viewBox="0 0 10 10"><path d="M0 0 L10 10 M10 0 L0 10"/></svg></button>
</div>
<main><h1>Ridge loop</h1><p>Nine miles, water at the second saddle, best before the fog comes up.</p></main>
</body></html>"#;

fn frame(doc: &mut Document, window: &mut AppFrame<'_>) {
    let clicked: Vec<_> = doc
        .events()
        .iter()
        .filter(|e| matches!(e.kind, EventKind::Activated))
        .map(|e| Some(e.node))
        .collect();
    if clicked.contains(&doc.element_by_id("minimize")) {
        window.set_minimized(true);
    }
    if clicked.contains(&doc.element_by_id("maximize")) {
        window.set_maximized(!window.is_maximized());
    }
    if clicked.contains(&doc.element_by_id("close")) {
        window.close();
    }
    // The user maximizes it by its title bar and the system's shortcuts too.
    if let Some(page) = doc.element_by_id("page") {
        doc.set_class(page, "maximized", window.is_maximized());
    }
}

fn main() -> Result<(), String> {
    let options = Options {
        size: (640.0, 400.0),
        decorations: false,
        event_driven: true,
        ..Options::default()
    };
    run_app(
        "Trail notes",
        Document::from_html("title-bar.html", PAGE),
        options,
        Box::new(|doc: &mut Document, _: &mut AppFrame<'_>| {
            doc.set_event_log(true);
            Box::new(frame) as FrameFn
        }),
    )
}
