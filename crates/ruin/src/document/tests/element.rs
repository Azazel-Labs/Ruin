//! [`ElementRef`] and [`ElementMut`]: elements by name.

use super::*;
use crate::{Change, SetError};

const MENU: &str = "<button id=play>Play</button><button id=quit>Quit</button>\
     <ul id=shop><li data-key=sword>Sword</li><li data-key=potion>Potion</li></ul>\
     <ul id=bag><li data-key=potion>Mine</li></ul>";

#[test]
fn a_reference_goes_on_after_the_page_is_loaded_again() {
    let (play, potion) = (ElementRef::id("play"), ElementRef::row("shop", "potion"));
    let mut doc = Document::from_html("menu.html", MENU);
    assert_eq!(
        (play.of(&mut doc).text(), potion.of(&mut doc).text()),
        ("Play".into(), "Potion".into())
    );

    // The other way round, so each place in the page holds the other.
    let turned = "<button id=quit>Quit</button><button id=play>Play</button>\
         <ul id=shop><li data-key=potion>Potion</li><li data-key=sword>Sword</li></ul>";
    let mut again = Document::from_html("menu.html", turned);
    again.keep_state_from(&doc);
    assert_eq!(play.of(&mut again).set_text("Resume"), Change::Changed);
    assert_eq!(again.element("quit").text(), "Quit");
    assert_eq!(potion.of(&mut again).text(), "Potion");
    // And with the old page, while that's still there.
    assert_eq!(play.of(&mut doc).text(), "Play");
}

#[test]
fn a_reference_follows_its_name() {
    let mut doc = Document::from_html("menu.html", MENU);
    let (play, potion) = (ElementRef::id("play"), ElementRef::row("shop", "potion"));
    let first = play.find(&doc).unwrap();
    assert_eq!(play.find(&doc), Some(first));

    // Another element has the name now.
    doc.set_attr(first, "id", Some("old"));
    assert!(!play.of(&mut doc).exists());
    doc.element("quit").set_attr("id", Some("play"));
    assert_eq!(play.of(&mut doc).text(), "Quit");

    // The row that's in the other list isn't the one that's asked for.
    let row = potion.find(&doc).unwrap();
    let bag = doc.element_by_id("bag").unwrap();
    doc.move_node(row, bag, None).unwrap();
    assert_eq!(potion.find(&doc), None);
    let shop = doc.element_by_id("shop").unwrap();
    doc.move_node(row, shop, None).unwrap();
    assert_eq!(potion.find(&doc), Some(row));

    // One taken away and made anew.
    potion.of(&mut doc).remove().unwrap();
    assert_eq!(potion.of(&mut doc).set_text("x"), Change::Failed(SetError::Gone));
    doc.element("shop").append_html("<li data-key=potion>New</li>").unwrap();
    assert_eq!(potion.of(&mut doc).text(), "New");
}

#[test]
fn an_element_does_what_the_document_does() {
    let mut doc = Document::from_html("menu.html", MENU);
    let play = doc.element_by_id("play").unwrap();
    let mut e = doc.element("play");
    assert_eq!(e.set_class("on", true), Change::Changed);
    assert_eq!(e.set_class("on", true), Change::Unchanged);
    assert!(e.has_class("on") && !e.has_class("o"));
    assert!(e.set_style("widht", Some("1px")).failed());
    assert_eq!(
        (e.node(), e.id(), e.attr("class")),
        (Some(play), Some("play"), Some("on"))
    );
    assert_eq!(e.children().count(), 0);
    let shop = doc.element("shop");
    assert_eq!(shop.children().count(), 2);
    assert_eq!(shop.text(), "SwordPotion");
    assert_eq!(doc.element(play).text(), "Play");
    assert_eq!(doc.element(Some(play)).text(), "Play");
    assert_eq!(
        doc.row_by_key("bag", "potion").map(|n| doc.text_content(n)),
        Some("Mine".into())
    );
}

#[test]
fn an_element_that_is_gone_fails_and_never_panics() {
    let mut doc = Document::from_html("menu.html", MENU);
    let play = doc.element_by_id("play").unwrap();
    doc.remove(play).unwrap();
    let mut e = doc.element(play);
    assert!(!e.exists());
    assert_eq!(e.set_text("x"), Change::Failed(SetError::Gone));
    assert_eq!(e.focus(User::FIRST), Change::Failed(SetError::Gone));
    assert_eq!(
        (e.text(), e.rect(), e.parent(), e.value()),
        (String::new(), None, None, None)
    );
    assert_eq!(e.append_html("<b>x</b>"), Err(EditError::Stale));
    assert_eq!(format!("{e:?}"), "ElementMut(gone)");
    assert_eq!(e.remove(), Err(EditError::Stale));
    assert!(!doc.element(None).exists());
    assert!(!doc.element("nothing").exists());
}

#[test]
fn a_reference_can_be_shared() {
    fn shared<T: Send + Sync + Clone + Eq + std::hash::Hash>(_: &T) {}
    let row = ElementRef::row("shop", 3);
    shared(&row);
    assert_eq!(row, ElementRef::row("shop", "3"));
    assert_ne!(row, ElementRef::id("shop"));
    assert_eq!(format!("{row:?}"), "ElementRef::row(\"shop\", \"3\")");
}
