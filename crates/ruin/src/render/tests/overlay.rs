use super::*;
use crate::Toward;
use crate::document::{Button, Input, KeyEvent, Modifiers, Pointer, RenderNote};
use crate::render::capture::CaptureFile;

const PAGE: &str = r#"<style>body { margin: 0 } #glow { position: absolute; top: 0; width: 40px; height: 40px;
    box-shadow: 0 0 20px red; background: teal }</style><div id="glow"></div><p>Text</p>"#;

fn viewport() -> Viewport {
    Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    }
}

/// Runs frame `i` at 60 a second (a sixth of a second late when `late`), the glow moved; `rebuilt`, the host
/// says its renderer built it again for the glow. Then the overlay's sync, with costs when it wants them, and
/// its document's update, checked against a fresh frame of it.
fn frame(page: &mut Document, overlay: &mut PerfOverlay, i: u32, late: bool, rebuilt: bool) {
    let glow = page.element_by_id("glow").unwrap();
    page.set_time(f64::from(i) / 60.0 + if late { 1.0 / 6.0 } else { 0.0 });
    page.set_attr(glow, "style", Some(&format!("left: {}px", i * 3)));
    page.update(viewport());
    if rebuilt {
        page.note_render(RenderNote {
            path: "rebuilt",
            fallback: Some(RenderFallback::PassChanged.name()),
            element: Some(glow),
            ..RenderNote::default()
        });
    }
    let costs = overlay.count_costs(page, 1.0);
    overlay.sync(page, costs.as_ref(), CostSource::List);
    lay_out(overlay);
}

/// Lays the overlay's document out over the view, as a host does before drawing it, and checks what its update
/// made against the document drawn afresh.
fn lay_out(overlay: &mut PerfOverlay) {
    let Some(doc) = overlay.document_mut() else { return };
    let damage = doc.update(viewport());
    doc.give_back_damage(damage);
    let live = doc.current().unwrap().display_list.clone();
    assert_eq!(
        live,
        doc.frame(viewport()).display_list,
        "the overlay's update matches a fresh frame"
    );
}

fn shown() -> (Document, PerfOverlay) {
    let mut page = Document::from_html("page.html", PAGE);
    page.update(viewport());
    let mut overlay = PerfOverlay::new();
    overlay.set_shown(true);
    (page, overlay)
}

fn text(overlay: &PerfOverlay, id: &str) -> String {
    let doc = overlay.document().unwrap();
    let tree = doc.tree();
    tree.children(doc.element_by_id(id).unwrap())
        .filter_map(|c| tree.get(c)?.text())
        .collect()
}

/// The class of the bar `back` frames before the newest.
fn bar_class(overlay: &PerfOverlay, back: usize) -> String {
    let doc = overlay.document().unwrap();
    let graph = doc.element_by_id("graph").unwrap();
    let bars: Vec<_> = doc
        .tree()
        .children(graph)
        .filter(|&c| doc.tree().element(c).is_some())
        .skip(1)
        .collect();
    let n = overlay.recorder().frames().len();
    // The bars fill from the first, going round.
    let bar = bars[(n - 1 - back) % bars.len()];
    doc.attr(bar, "class").unwrap_or_default().to_string()
}

fn key(key: &'static str, code: &'static str, down: bool, repeat: bool, mods: Modifiers) -> Input<'static> {
    let mut e = KeyEvent::down(key, code).with_mods(mods);
    e.down = down;
    e.repeat = repeat;
    Input::Key(e)
}

fn click(overlay: &mut PerfOverlay, x: f32, y: f32) -> bool {
    let p = Pointer::mouse(x, y);
    let down = overlay.input(Input::PointerDown {
        pointer: p,
        button: Button::Primary,
    });
    let up = overlay.input(Input::PointerUp {
        pointer: p,
        button: Button::Primary,
    });
    lay_out(overlay);
    down && up
}

/// The middle of element `id` of the overlay's document.
fn center(overlay: &PerfOverlay, id: &str) -> (f32, f32) {
    let doc = overlay.document().unwrap();
    let r = doc.element_rect(doc.element_by_id(id).unwrap()).unwrap();
    (r.x + r.w / 2.0, r.y + r.h / 2.0)
}

#[test]
fn a_hidden_overlay_keeps_nothing_counts_nothing_and_takes_no_input() {
    let mut page = Document::from_html("page.html", PAGE);
    page.update(viewport());
    let mut overlay = PerfOverlay::new();
    for i in 0..3 {
        frame(&mut page, &mut overlay, i, false, false);
        assert!(!overlay.wants_costs(&page));
    }
    assert!(overlay.document().is_none());
    assert!(overlay.recorder().frames().is_empty());
    assert!(!overlay.input(Input::PointerDown {
        pointer: Pointer::mouse(20.0, 20.0),
        button: Button::Primary,
    }));
}

#[test]
fn a_hidden_overlay_lets_go_of_what_counts_its_costs() {
    let (mut page, mut overlay) = shown();
    frame(&mut page, &mut overlay, 0, false, false);
    assert!(overlay.counter.core.is_some());
    overlay.set_shown(false);
    assert!(overlay.counter.core.is_none());
    assert_eq!(overlay.count_costs(&mut page, 1.0), None);
}

#[test]
fn a_shown_overlay_records_every_frame_and_counts_costs_a_few_times_a_second() {
    let (mut page, mut overlay) = shown();
    assert!(
        overlay.document().unwrap().diagnostics().is_empty(),
        "{:?}",
        overlay.document().unwrap().diagnostics()
    );
    for i in 0..60 {
        frame(&mut page, &mut overlay, i, false, false);
    }
    let frames = overlay.recorder().frames();
    assert_eq!(frames.len(), 60);
    // A second of frames: counted at the first, then every half second.
    let counted: Vec<usize> = (0..60).filter(|&i| !frames[i].elements.is_empty()).collect();
    assert_eq!(counted, [0, 30]);
    // The costliest is the glow, with its share and what draws it.
    assert!(
        text(&overlay, "costly-0").starts_with("Costliest at frame"),
        "{}",
        text(&overlay, "costly-0")
    );
    assert!(
        text(&overlay, "costly-1").contains("div#glow"),
        "{}",
        text(&overlay, "costly-1")
    );
    // The numbers: 60 frames a second, each a sixtieth of a second after the last.
    let head = text(&overlay, "head");
    assert!(head.starts_with("60 fps · 16.7 ms"), "{head}");
    // Each frame counted, with the interval at zero.
    overlay.set_cost_interval(std::time::Duration::ZERO);
    frame(&mut page, &mut overlay, 60, false, false);
    assert!(!overlay.recorder().frames().back().unwrap().elements.is_empty());
    // Only the last frames are kept.
    for i in 61..200 {
        frame(&mut page, &mut overlay, i, false, false);
    }
    assert_eq!(overlay.recorder().frames().len(), OVERLAY_FRAMES);
    // Hidden, it lets go of them.
    overlay.set_shown(false);
    assert!(overlay.recorder().frames().is_empty() && overlay.document().is_none());
}

#[test]
fn rebuilt_and_late_frames_are_marked_and_the_last_rebuild_says_why() {
    let (mut page, mut overlay) = shown();
    for i in 0..10 {
        frame(&mut page, &mut overlay, i, false, i == 8);
    }
    frame(&mut page, &mut overlay, 10, true, false);
    for i in 11..30 {
        frame(&mut page, &mut overlay, i, true, false);
    }
    assert_eq!(bar_class(&overlay, 21), "rebuilt");
    assert_eq!(bar_class(&overlay, 20), "");
    // Ten frames' time late: a hitch.
    assert_eq!(bar_class(&overlay, 19), "hitch");
    assert_eq!(bar_class(&overlay, 18), "");
    // The rebuilt frame was counted sooner than the half second, so its costliest elements are known.
    let rebuilt = &overlay.recorder().frames()[8];
    assert!(rebuilt.rebuilt.is_some() && !rebuilt.elements.is_empty());
    let why = text(&overlay, "rebuild");
    assert!(why.starts_with("Rebuilt ") && why.contains("(frame "), "{why}");
    assert!(
        why.contains(RenderFallback::PassChanged.why()) && why.ends_with("for div#glow"),
        "{why}"
    );
}

#[test]
fn a_frozen_overlay_steps_back_through_its_frames_and_goes_live_again() {
    let (mut page, mut overlay) = shown();
    for i in 0..20 {
        frame(&mut page, &mut overlay, i, false, i == 5 || i == 12);
    }
    overlay.freeze();
    assert_eq!(overlay.pinned().unwrap().frame, overlay.recorder().frames()[19].frame);
    // Frozen, it records nothing and counts nothing.
    frame(&mut page, &mut overlay, 20, false, false);
    assert!(!overlay.wants_costs(&page));
    assert_eq!(overlay.recorder().frames().len(), 20);
    assert_eq!(bar_class(&overlay, 0), "at");
    overlay.step(-1);
    lay_out(&mut overlay);
    let frames = overlay.recorder().frames();
    assert_eq!(overlay.pinned().unwrap().frame, frames[18].frame);
    assert!(text(&overlay, "head").starts_with(&format!("Frame {} · ", frames[18].frame)));
    assert_eq!(text(&overlay, "status"), "Frozen on 19 of 20: click a bar for another");
    // Back to the frame built again before it, and the one before that, which has its costs.
    let (x, y) = center(&overlay, "back-rebuilt");
    assert!(click(&mut overlay, x, y));
    overlay.sync(&page, None, CostSource::List);
    lay_out(&mut overlay);
    assert_eq!(overlay.pinned().unwrap().frame, overlay.recorder().frames()[12].frame);
    assert!(
        text(&overlay, "rebuild").starts_with("Built again: "),
        "{}",
        text(&overlay, "rebuild")
    );
    assert_eq!(bar_class(&overlay, 7), "rebuilt at");
    assert_eq!(bar_class(&overlay, 1), "");
    overlay.step_rebuilt(Toward::Previous);
    overlay.sync(&page, None, CostSource::List);
    assert_eq!(overlay.pinned().unwrap().frame, overlay.recorder().frames()[5].frame);
    // Its button goes on to the next one, and back again.
    lay_out(&mut overlay);
    let (x, y) = center(&overlay, "forward-rebuilt");
    assert!(click(&mut overlay, x, y));
    assert_eq!(overlay.pinned().unwrap().frame, overlay.recorder().frames()[12].frame);
    overlay.step_rebuilt(Toward::Previous);
    overlay.sync(&page, None, CostSource::List);
    // A frame between counts shows the nearest counted before it.
    overlay.step(2);
    overlay.sync(&page, None, CostSource::List);
    let costly = text(&overlay, "costly-0");
    assert!(
        costly.starts_with("Costliest as of frame") && costly.ends_with("before it"),
        "{costly}"
    );
    // Live again, it records after the frames it has.
    overlay.live();
    frame(&mut page, &mut overlay, 21, false, false);
    assert!(overlay.pinned().is_none());
    assert_eq!(overlay.recorder().frames().len(), 21);
    assert!(!text(&overlay, "head").starts_with("Frame"));
    assert_eq!(text(&overlay, "freeze"), "Freeze");
}

#[test]
fn its_buttons_and_graph_take_clicks_and_the_page_keeps_the_rest() {
    let (mut page, mut overlay) = shown();
    for i in 0..12 {
        frame(&mut page, &mut overlay, i, false, i == 3);
    }
    // Off the overlay, the page has it.
    assert!(!click(&mut overlay, 390.0, 290.0));
    let (x, y) = center(&overlay, "freeze");
    assert!(click(&mut overlay, x, y));
    assert!(overlay.is_frozen());
    overlay.sync(&page, None, CostSource::List);
    lay_out(&mut overlay);
    assert_eq!(text(&overlay, "freeze"), "Live");
    // A click on the graph shows the frame under it: the fourth bar is the fourth frame.
    let doc = overlay.document().unwrap();
    let graph = doc.element_rect(doc.element_by_id("graph").unwrap()).unwrap();
    assert!(click(&mut overlay, graph.x + 3.0 * 2.0 + 1.0, graph.y + graph.h - 2.0));
    assert_eq!(overlay.pinned().unwrap().frame, overlay.recorder().frames()[3].frame);
    let (x, y) = center(&overlay, "forward");
    assert!(click(&mut overlay, x, y));
    assert_eq!(overlay.pinned().unwrap().frame, overlay.recorder().frames()[4].frame);
    let (x, y) = center(&overlay, "back-rebuilt");
    assert!(click(&mut overlay, x, y));
    assert_eq!(overlay.pinned().unwrap().frame, overlay.recorder().frames()[3].frame);
    let (x, y) = center(&overlay, "freeze");
    assert!(click(&mut overlay, x, y));
    assert!(!overlay.is_frozen());
}

#[test]
fn its_hotkey_shows_and_hides_it_and_takes_its_repeats_and_release() {
    let mut overlay = PerfOverlay::new();
    let ctrl_shift = Modifiers::SHIFT | Modifiers::CTRL;
    // No hotkey until one's set.
    assert!(!overlay.input(key("F3", "F3", true, false, Modifiers::NONE)));
    overlay.set_hotkey(Some("Ctrl+Shift+P")).unwrap();
    // Without its modifiers, or with others, it's the page's.
    assert!(!overlay.input(key("p", "KeyP", true, false, Modifiers::NONE)));
    assert!(!overlay.input(key(
        "P",
        "KeyP",
        true,
        false,
        Modifiers::SHIFT | Modifiers::CTRL | Modifiers::ALT
    )));
    assert!(overlay.input(key("P", "KeyP", true, false, ctrl_shift)));
    assert!(overlay.is_shown());
    assert!(overlay.input(key("P", "KeyP", true, true, ctrl_shift)));
    assert!(overlay.input(key("P", "KeyP", false, false, Modifiers::NONE)));
    assert!(overlay.is_shown());
    assert!(!overlay.input(key("p", "KeyP", false, false, Modifiers::NONE)));
    // A key named by its code, on any layout.
    overlay.set_hotkey(Some("Backquote")).unwrap();
    assert!(overlay.input(key("ё", "Backquote", true, false, Modifiers::NONE)));
    assert!(!overlay.is_shown());
    assert!(overlay.set_hotkey(Some("Hyper+P")).failed());
    assert!(overlay.set_hotkey(Some("Ctrl+")).failed());
}

#[test]
fn its_frames_save_as_a_recording_the_inspector_opens() {
    let (mut page, mut overlay) = shown();
    for i in 0..8 {
        frame(&mut page, &mut overlay, i, false, i == 2);
    }
    let recording = overlay.recording();
    match CaptureFile::load(&recording.save()).unwrap() {
        CaptureFile::Recording(r) => assert_eq!(r, recording),
        _ => panic!("a recording"),
    }
    assert_eq!(recording.frames().len(), 8);
    assert!(recording.frames()[2].rebuilt.is_some());
}

#[test]
fn its_corner_and_budget_move_it_and_its_line() {
    let (mut page, mut overlay) = shown();
    overlay.set_corner(OverlayCorner::BottomRight);
    overlay.set_budget(std::time::Duration::from_millis(10));
    frame(&mut page, &mut overlay, 0, false, false);
    frame(&mut page, &mut overlay, 1, false, false);
    let doc = overlay.document().unwrap();
    let r = doc.element_rect(doc.element_by_id("perf").unwrap()).unwrap();
    assert_eq!((r.x + r.w, r.y + r.h), (392.0, 292.0));
    assert_eq!(text(&overlay, "line-ms"), "line 10.0 ms");
    // A sixtieth of a second is over a 10 ms budget by more than a quarter: slow.
    assert_eq!(bar_class(&overlay, 0), "slow");
}

#[test]
fn stepping_to_a_rebuild_it_does_not_keep_says_so() {
    let (mut page, mut overlay) = shown();
    for i in 0..4 {
        frame(&mut page, &mut overlay, i, false, false);
    }
    overlay.step_rebuilt(Toward::Previous);
    lay_out(&mut overlay);
    assert_eq!(overlay.pinned().unwrap().frame, overlay.recorder().frames()[3].frame);
    assert_eq!(text(&overlay, "status"), "None built again before it, of the 4 kept");
    assert_eq!(text(&overlay, "rebuild"), "Not built again: paint patch");
    // Stepping on says what's shown again.
    overlay.step(-1);
    lay_out(&mut overlay);
    assert_eq!(text(&overlay, "status"), "Frozen on 3 of 4: click a bar for another");
}

#[test]
fn a_host_with_no_files_takes_what_is_saved() {
    let mut page = Document::from_html("game.html", "<body><p>0</p></body>");
    let mut overlay = PerfOverlay::new();
    overlay.set_saves_to_host(true);
    overlay.set_shown(true);
    page.update(Viewport {
        width: 640.0,
        height: 360.0,
        auto_height: false,
    });
    overlay.sync(&page, None, CostSource::List);
    let path = overlay.save().unwrap();
    let saved = overlay.take_save().expect("the host's to keep");
    assert_eq!(path.to_str(), Some(saved.name.as_str()));
    assert_eq!(Recording::load(&saved.bytes).unwrap().frames().len(), 1);
    assert_eq!(overlay.take_save(), None);
}
