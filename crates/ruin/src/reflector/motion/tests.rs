use super::*;
use crate::document::{Damage, FocusFrom, Input, Key, User, Viewport};
use crate::reflector::{InspectorPanel, PageUpdate};

fn viewport() -> Viewport {
    Viewport {
        width: 800.0,
        height: 600.0,
        auto_height: false,
    }
}

#[test]
fn transition_history_is_lazy_keeps_applied_sources_and_resets_with_selection() {
    let mut page = Document::from_html("history.html", "<div id=a></div><div id=b></div>");
    page.set_stylesheet(
        "history.css",
        "#a{opacity:0;transition:opacity 2s linear}#a.on{opacity:1}",
    );
    page.update(viewport());
    let node = page.element_by_id("a").unwrap();
    let (mut overlay, mut panel) = InspectorPanel::create(&mut page);
    panel.select(Some(node));
    panel.sync(&mut overlay, &page, PageUpdate::Changed, 0.0);
    assert!(panel.reflector.motion.motion.capture.is_none());
    toggle(&mut overlay);
    panel.sync(&mut overlay, &page, PageUpdate::Unchanged, 0.0);
    assert!(
        panel
            .reflector
            .motion
            .text
            .peek()
            .contains("Waiting for an applied update")
    );
    page.update(viewport());
    panel.sync(&mut overlay, &page, PageUpdate::Unchanged, 0.0);
    assert!(
        !panel
            .reflector
            .motion
            .text
            .peek()
            .contains("Waiting for an applied update")
    );
    page.set_class(node, "on", true);
    page.update(viewport());
    panel.sync(&mut overlay, &page, PageUpdate::Unchanged, 0.0);
    let text = panel.reflector.motion.text.peek();
    for expected in [
        "Before opacity",
        "After opacity",
        "opacity:0",
        "opacity:1",
        "history.css:1:",
        "Timing transition-duration",
        "Retained endpoints",
    ] {
        assert!(text.contains(expected), "missing {expected}: {text}");
    }
    page.set_stylesheet("history.css", "#a{opacity:.7}");
    panel.sync(&mut overlay, &page, PageUpdate::Changed, 0.0);
    assert!(!panel.reflector.motion.text.peek().contains("opacity:.7"));
    toggle(&mut overlay);
    panel.sync(&mut overlay, &page, PageUpdate::Unchanged, 0.0);
    assert!(panel.reflector.motion.motion.capture.is_none());
    toggle(&mut overlay);
    panel.sync(&mut overlay, &page, PageUpdate::Unchanged, 0.0);
    assert!(
        panel
            .reflector
            .motion
            .motion
            .capture
            .as_ref()
            .unwrap()
            .snapshot()
            .records
            .is_empty()
    );
    panel.select(page.element_by_id("b"));
    panel.sync(&mut overlay, &page, PageUpdate::Unchanged, 0.0);
    assert!(
        panel
            .reflector
            .motion
            .motion
            .capture
            .as_ref()
            .unwrap()
            .is_for(&page, page.element_by_id("b").unwrap())
    );
    panel.select(None);
    panel.sync(&mut overlay, &page, PageUpdate::Unchanged, 0.0);
    assert!(panel.reflector.motion.motion.capture.is_none());
}

#[test]
fn motion_displays_independent_border_side_clocks() {
    let mut page = Document::from_html(
        "borders.html",
        "<style>#a{width:30px;height:20px;border:4px solid black;transition:border-top-color 1s linear,border-left-color 2s linear}#a.on{border-color:white}</style><div id='a'></div>",
    );
    page.update(viewport());
    let node = page.element_by_id("a").unwrap();
    page.set_class(node, "on", true);
    page.update(viewport());
    let (mut overlay, mut panel) = InspectorPanel::create(&mut page);
    panel.select(Some(node));
    panel.sync(&mut overlay, &page, PageUpdate::Changed, 0.0);
    toggle(&mut overlay);
    page.set_time(0.5);
    assert_eq!(page.update(viewport()), Damage::None);
    panel.sync(&mut overlay, &page, PageUpdate::Unchanged, 0.0);
    let text = panel.reflector.motion.text.peek();
    assert!(
        text.contains("border-top-color") && text.contains("border-left-color"),
        "{text}"
    );
    let report = page.inspect_motion(node).unwrap();
    assert_eq!(report.tracks.len(), 2);
    assert_eq!(report.tracks[0].track.duration, 1.0);
    assert_eq!(report.tracks[1].track.duration, 2.0);
    assert_ne!(report.tracks[0].sampled, report.tracks[1].sampled);
    page.set_time(1.5);
    page.update(viewport());
    panel.sync(&mut overlay, &page, PageUpdate::Unchanged, 0.0);
    let text = panel.reflector.motion.text.peek();
    assert!(
        !text.contains("border-top-color") && text.contains("border-left-color"),
        "{text}"
    );
}

#[test]
fn motion_displays_independent_radius_corner_clocks() {
    let mut page = Document::from_html(
        "borders.html",
        "<style>#a{width:30px;height:20px;border:4px solid black;transition:border-top-left-radius 1s linear,border-bottom-left-radius 2s linear}#a.on{border-radius:60px}</style><div id='a'></div>",
    );
    page.update(viewport());
    let node = page.element_by_id("a").unwrap();
    page.set_class(node, "on", true);
    page.update(viewport());
    let (mut overlay, mut panel) = InspectorPanel::create(&mut page);
    panel.select(Some(node));
    panel.sync(&mut overlay, &page, PageUpdate::Changed, 0.0);
    toggle(&mut overlay);
    page.set_time(0.5);
    assert_eq!(page.update(viewport()), Damage::None);
    panel.sync(&mut overlay, &page, PageUpdate::Unchanged, 0.0);
    let text = panel.reflector.motion.text.peek();
    assert!(
        text.contains("border-top-left-radius") && text.contains("border-bottom-left-radius"),
        "{text}"
    );
    let report = page.inspect_motion(node).unwrap();
    assert_eq!(report.tracks.len(), 2);
    assert_eq!(report.tracks[0].track.duration, 1.0);
    assert_eq!(report.tracks[1].track.duration, 2.0);
    assert_ne!(report.tracks[0].sampled, report.tracks[1].sampled);
    page.set_time(1.5);
    page.update(viewport());
    panel.sync(&mut overlay, &page, PageUpdate::Unchanged, 0.0);
    let text = panel.reflector.motion.text.peek();
    assert!(
        !text.contains("border-top-left-radius") && text.contains("border-bottom-left-radius"),
        "{text}"
    );
}

/// Shows the Motion tab, or when it's shown, the Properties tab: Motion opens and closes.
fn toggle(overlay: &mut Document) {
    overlay.update(viewport());
    let tree = overlay.tree();
    let tab = |label: &str| {
        tree.descendants(tree.root())
            .find(|&n| {
                overlay.selector(n).starts_with("button")
                    && tree
                        .descendants(n)
                        .filter_map(|n| tree.node(n).text())
                        .collect::<String>()
                        == label
            })
            .unwrap_or_else(|| panic!("{label} tab"))
    };
    let motion = tab("Motion");
    let on = overlay
        .atoms()
        .get("on")
        .is_some_and(|on| tree.element(motion).is_some_and(|e| e.has_class(on)));
    let button = if on { tab("Properties") } else { motion };
    overlay.focus(User::FIRST, Some(button), FocusFrom::Script);
    for down in [true, false] {
        overlay.input(
            User::FIRST,
            Input::Nav {
                key: Key::Enter,
                down,
                shift: false,
            },
        );
    }
}

#[test]
fn motion_is_lazy_and_refreshes_on_clock_only_frames() {
    let mut page = Document::from_html(
        "live.html",
        "<style>div{width:30px;height:20px;animation:fade 2s linear both}@keyframes fade{from{opacity:0}to{opacity:1}}</style><div id=a></div>",
    );
    page.update(viewport());
    let node = page.element_by_id("a").unwrap();
    let (mut overlay, mut panel) = InspectorPanel::create(&mut page);
    panel.select(Some(node));
    panel.sync(&mut overlay, &page, PageUpdate::Changed, 0.0);
    assert!(panel.reflector.motion.last.is_none());
    assert!(panel.reflector.motion.text.peek().is_empty());
    toggle(&mut overlay);
    panel.sync(&mut overlay, &page, PageUpdate::Unchanged, 0.0);
    let text = panel.reflector.motion.text.peek();
    assert!(text.contains("Animation fade"), "{text}");
    assert!(text.contains("@keyframes live.html:1:"), "{text}");
    assert!(text.contains("sample Opacity(0.0)"), "{text}");
    page.set_time(1.0);
    assert_eq!(page.update(viewport()), Damage::None);
    panel.sync(&mut overlay, &page, PageUpdate::Unchanged, 0.0);
    let text = panel.reflector.motion.text.peek();
    assert!(text.contains("sample Opacity(0.5)"), "{text}");
    overlay.update(viewport());
    assert!(overlay.diagnostics().is_empty(), "{:?}", overlay.diagnostics());
    assert_eq!(
        overlay.current().unwrap().display_list.clone(),
        overlay.frame(viewport()).display_list
    );
    toggle(&mut overlay);
    page.set_time(1.5);
    panel.sync(&mut overlay, &page, PageUpdate::Unchanged, 0.0);
    assert_eq!(panel.reflector.motion.text.peek(), text);
    assert!(panel.reflector.motion.last.is_none());
    toggle(&mut overlay);
    let mut replacement = Document::from_html("new.html", "<div>New</div>");
    replacement.update(viewport());
    panel.observe(&mut replacement);
    panel.sync(&mut overlay, &replacement, PageUpdate::Changed, 0.0);
    assert_eq!(
        panel.reflector.motion.text.peek(),
        "Select an element to inspect its motion."
    );
}

#[test]
fn debug_values_are_bounded_while_formatting() {
    let large = vec!["é"; 100_000];
    let shown = crate::outline::motion::value(&large);
    assert_eq!(shown.chars().count(), 181);
    assert!(shown.ends_with('…'));
}
