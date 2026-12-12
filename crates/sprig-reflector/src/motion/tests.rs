use super::*;
use crate::InspectorPanel;
use sprig_document::{Damage, FocusFrom, Input, Key, User, Viewport};

fn viewport() -> Viewport {
    Viewport {
        width: 800.0,
        height: 600.0,
        auto_height: false,
    }
}

fn toggle(overlay: &mut Document) {
    overlay.update(viewport());
    let tree = overlay.tree();
    let button = tree
        .descendants(tree.root())
        .find(|&n| {
            overlay.selector(n).starts_with("button")
                && tree
                    .descendants(n)
                    .filter_map(|n| tree.node(n).text())
                    .collect::<String>()
                    .contains("Motion")
        })
        .expect("Motion collapse button");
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
    panel.sync(&mut overlay, &page, true, 0.0);
    assert!(panel.reflector.motion.last.is_none());
    assert!(panel.reflector.motion.text.peek().is_empty());
    toggle(&mut overlay);
    panel.sync(&mut overlay, &page, false, 0.0);
    let text = panel.reflector.motion.text.peek();
    assert!(text.contains("Animation fade"), "{text}");
    assert!(text.contains("@keyframes live.html:1:"), "{text}");
    assert!(text.contains("sample Opacity(0.0)"), "{text}");
    page.set_time(1.0);
    assert_eq!(page.update(viewport()), Damage::None);
    panel.sync(&mut overlay, &page, false, 0.0);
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
    panel.sync(&mut overlay, &page, false, 0.0);
    assert_eq!(panel.reflector.motion.text.peek(), text);
    assert!(panel.reflector.motion.last.is_none());
    toggle(&mut overlay);
    let mut replacement = Document::from_html("new.html", "<div>New</div>");
    replacement.update(viewport());
    panel.observe(&mut replacement);
    panel.sync(&mut overlay, &replacement, true, 0.0);
    assert_eq!(
        panel.reflector.motion.text.peek(),
        "Select an element to inspect its motion."
    );
}

#[test]
fn debug_values_are_bounded_while_formatting() {
    let large = vec!["é"; 100_000];
    let shown = value(&large);
    assert_eq!(shown.chars().count(), 181);
    assert!(shown.ends_with('…'));
}
