//! Tests of captions: how long they stay, how the player wants them, and what a screen reader is told.

use super::tests_tools::{mounted, update};
use super::*;
use crate::Change;

fn frame(doc: &mut Document, cx: &mut Context, captions: &mut Captions) {
    cx.frame(doc, |ui| ui.captions(captions));
    assert!(cx.problems().is_empty(), "{:?}", cx.problems());
    update(doc);
}

/// The elements with `class`, in the page's order.
fn named(doc: &Document, class: &str) -> Vec<NodeId> {
    let tree = doc.tree();
    let has = |n: &NodeId| {
        let class = doc.atoms().get(class);
        class.is_some_and(|c| tree.element(*n).is_some_and(|e| e.has_class(c)))
    };
    tree.descendants(tree.root()).filter(has).collect()
}

/// What each caption says, the oldest first, with who says it.
fn shown(doc: &Document) -> Vec<String> {
    let tree = doc.tree();
    let text = |n: &NodeId| -> String { tree.descendants(*n).filter_map(|c| tree.get(c)?.text()).collect() };
    named(doc, "ru-caption").iter().map(text).collect()
}

fn height(doc: &Document, class: &str) -> f32 {
    doc.drawn_rect(named(doc, class)[0]).unwrap().h
}

#[test]
fn a_caption_goes_once_it_was_read_unless_it_stays_or_the_game_is_paused() {
    let (mut doc, mut cx) = mounted();
    let mut captions = Captions::new();
    captions.show(Caption::new("The bridge is out. We'll have to go round.").speaker("Mara"));
    captions.show("[thunder]");
    let wind = captions.show(Caption::new("[wind howls]").stays());
    frame(&mut doc, &mut cx, &mut captions);
    let mara = "MaraThe bridge is out. We'll have to go round.";
    assert_eq!(shown(&doc), [mara, "[thunder]", "[wind howls]"]);
    assert_eq!(doc.next_frame_at(), Some(2.0));
    doc.set_time(2.0);
    frame(&mut doc, &mut cx, &mut captions);
    assert_eq!(shown(&doc), [mara, "[wind howls]"]);
    // A pause menu is open for a minute.
    assert_eq!(captions.set_paused(true), Change::Changed);
    assert_eq!(captions.set_paused(true), Change::Unchanged);
    frame(&mut doc, &mut cx, &mut captions);
    doc.set_time(62.0);
    frame(&mut doc, &mut cx, &mut captions);
    assert_eq!((shown(&doc).len(), doc.next_frame_at()), (2, None));
    captions.set_paused(false);
    frame(&mut doc, &mut cx, &mut captions);
    let at = doc.next_frame_at().unwrap();
    assert!((at - 62.8).abs() < 1e-6, "{at}");
    doc.set_time(at);
    frame(&mut doc, &mut cx, &mut captions);
    assert_eq!((shown(&doc).len(), doc.next_frame_at()), (1, None));
    assert!(captions.dismiss(wind) && !captions.dismiss(wind));
    frame(&mut doc, &mut cx, &mut captions);
    assert!(shown(&doc).is_empty());
}

#[test]
fn captions_are_how_the_player_wants_them() {
    let (mut doc, mut cx) = mounted();
    let mut captions = Captions::new();
    captions.show(Caption::new("Run!").speaker("Mara").stays());
    frame(&mut doc, &mut cx, &mut captions);
    let medium = height(&doc, "ru-caption");
    assert!(doc.drawn_rect(named(&doc, "ru-caption-speaker")[0]).is_some());
    for (size, times) in CaptionSize::ALL.into_iter().zip([0.75, 1.0, 1.5, 2.0]) {
        captions.set_size(size);
        frame(&mut doc, &mut cx, &mut captions);
        let now = height(&doc, "ru-caption");
        assert!(
            (now - medium * times).abs() < 2.0,
            "{size:?}: {now} and {medium} at the usual size"
        );
    }
    captions.set_size(CaptionSize::Medium);
    // As big as the player set their system's text, too.
    doc.set_env_variables(crate::document::EnvVariables {
        text_scale: 2.0,
        ..doc.env_variables()
    });
    frame(&mut doc, &mut cx, &mut captions);
    let now = height(&doc, "ru-caption");
    assert!((now - medium * 2.0).abs() < 2.0, "{now} and {medium}");
    captions.set_speakers(false);
    captions.set_background(2.0);
    assert_eq!(captions.background(), 1.0);
    assert_eq!(captions.set_background(f32::NAN), Change::Unchanged);
    captions.set_signs(Some("interpreter"));
    frame(&mut doc, &mut cx, &mut captions);
    let speaker = named(&doc, "ru-caption-speaker")[0];
    assert!(doc.drawn_rect(speaker).is_none_or(|r| r.w == 0.0));
    let signs = named(&doc, "ru-caption-signs")[0];
    assert_eq!(doc.attr(signs, "src"), Some("interpreter"));
    assert_eq!(doc.attr(signs, "hidden"), None);
    let whole = named(&doc, "ru-captions")[0];
    assert_eq!(doc.attr(whole, "style"), Some("--ru-caption-background: 1"));
}
