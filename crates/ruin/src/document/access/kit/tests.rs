
use super::*;
use crate::layout::Viewport;

fn doc(html: &str) -> Document {
    let mut d = Document::from_html("t.html", html);
    d.update(Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    });
    d
}

#[test]
fn the_tree_becomes_accesskit_nodes() {
    let d = doc(r#"<title>Settings</title><body><h2>Sound</h2>
            <label for="v">Volume</label><input type="range" id="v" min="0" max="10" value="4">
            <input type="checkbox" id="m" aria-label="Mute" checked><button>Save</button></body>"#);
    let tree = d.access_tree(User::FIRST);
    let update = tree.to_accesskit(ak::Affine::scale(2.0));
    assert_eq!(update.tree.as_ref().unwrap().root, accesskit_id(tree.root().node));
    assert_eq!(update.nodes.len(), tree.len());
    let node = |role: ak::Role| update.nodes.iter().map(|(_, n)| n).find(|n| n.role() == role).unwrap();
    assert_eq!(node(ak::Role::Document).label(), Some("Settings"));
    assert_eq!(node(ak::Role::Document).transform(), Some(&ak::Affine::scale(2.0)));
    assert_eq!(node(ak::Role::Heading).level(), Some(2));
    let slider = node(ak::Role::Slider);
    assert_eq!(
        (slider.label(), slider.numeric_value(), slider.max_numeric_value()),
        (Some("Volume"), Some(4.0), Some(10.0))
    );
    assert!(slider.supports_action(ak::Action::Increment));
    assert_eq!(node(ak::Role::CheckBox).toggled(), Some(ak::Toggled::True));
    let button = node(ak::Role::Button);
    assert!(button.supports_action(ak::Action::Click) && button.bounds().is_some());
    // Every child named is a node in the update.
    let ids: Vec<_> = update.nodes.iter().map(|(id, _)| *id).collect();
    assert!(
        update
            .nodes
            .iter()
            .all(|(_, n)| n.children().iter().all(|c| ids.contains(c)))
    );
}

#[test]
fn changes_and_actions_go_both_ways() {
    let mut d = doc(r#"<body><input type="checkbox" id="m" aria-label="Mute"><button>Save</button></body>"#);
    let before = d.access_tree(User::FIRST);
    let m = d.element_by_id("m").unwrap();
    let click = ak::ActionRequest {
        action: ak::Action::Click,
        target_tree: ak::TreeId::ROOT,
        target_node: accesskit_id(m),
        data: None,
    };
    assert_ne!(d.accesskit_action(User::FIRST, &click), KeyOutcome::Ignored);
    d.update(Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    });
    let after = d.access_tree(User::FIRST);
    let update = after.accesskit_changes(&before, ak::Affine::IDENTITY);
    assert!(update.tree.is_none());
    let (_, n) = update
        .nodes
        .iter()
        .find(|(id, _)| *id == accesskit_id(m))
        .expect("the checkbox changed");
    assert_eq!(n.toggled(), Some(ak::Toggled::True));
    // A node that's gone is ignored, not a panic.
    let gone = ak::ActionRequest {
        target_node: ak::NodeId(u64::MAX),
        ..click
    };
    assert_eq!(d.accesskit_action(User::FIRST, &gone), KeyOutcome::Ignored);
}

#[test]
fn a_fields_text_is_runs_with_the_caret_in_them() {
    let long = "word ".repeat(60);
    let mut d = doc(&format!(
        "<style>input {{ font-size: 16px }}</style><body><input id=a value='Hi you'><input id=b value='{long}'></body>"
    ));
    let u = User::FIRST;
    let (a, b) = (d.element_by_id("a").unwrap(), d.element_by_id("b").unwrap());
    let field = |d: &Document, id| {
        let nodes = d.access_tree(u).to_accesskit(ak::Affine::IDENTITY).nodes;
        let of = |id: ak::NodeId| nodes.iter().find(|(n, _)| *n == id).unwrap().1.clone();
        let field = of(accesskit_id(id));
        let runs: Vec<_> = field.children().iter().map(|&r| (r, of(r))).collect();
        (field, runs)
    };
    let (kit, runs) = field(&d, a);
    assert!(kit.supports_action(ak::Action::SetTextSelection));
    assert_eq!(kit.text_selection(), None);
    let [(first, run)] = &runs[..] else {
        panic!("a line is a run")
    };
    assert_eq!((run.role(), run.value()), (ak::Role::TextRun, Some("Hi you")));
    assert_eq!(
        (run.character_lengths(), run.word_starts()),
        (&[1_u8; 6][..], &[0_u8, 3][..])
    );
    assert_eq!(run.character_positions().unwrap().len(), 6);
    assert!(run.bounds().unwrap().x1 > run.bounds().unwrap().x0);

    // A long line's runs are linked, and a place in the second counts from its start.
    let (_, runs) = field(&d, b);
    assert_eq!(runs.len(), 2);
    assert_eq!(runs[0].1.next_on_line(), Some(runs[1].0));
    assert_eq!(runs[1].1.previous_on_line(), Some(runs[0].0));
    assert_ne!(runs[0].0, *first);
    let place = |node, character_index| ak::TextPosition { node, character_index };
    let to = ak::TextSelection {
        anchor: place(runs[0].0, 5),
        focus: place(runs[1].0, 10),
    };
    let request = ak::ActionRequest {
        action: ak::Action::SetTextSelection,
        target_tree: ak::TreeId::ROOT,
        target_node: accesskit_id(b),
        data: Some(ak::ActionData::SetTextSelection(to)),
    };
    assert_eq!(d.accesskit_action(u, &request), KeyOutcome::Caret(b));
    assert_eq!(field(&d, b).0.text_selection(), Some(&to));
    assert_eq!(d.selected_text(u).map(|s| s.len()), Some(205));

    // A place in another field's text isn't in this one's.
    let request = ak::ActionRequest {
        target_node: accesskit_id(a),
        ..request
    };
    assert_eq!(d.accesskit_action(u, &request), KeyOutcome::Ignored);
}
