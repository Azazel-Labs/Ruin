use super::*;
use crate::components::{self, Kit};
use crate::document::{FocusFrom, Key, KeyboardMode, Modifiers, User, Viewport};
use crate::hash::FastSet;

fn page(html: &str) -> Document {
    let mut doc = Document::from_html("page.html", html);
    update(&mut doc);
    doc
}

fn update(doc: &mut Document) {
    doc.update(Viewport {
        width: 400.0,
        height: 400.0,
        auto_height: false,
    });
}

/// Every word in capitals between marks.
fn shout(doc: &mut Document) {
    for word in Document::words() {
        assert!(!matches!(doc.set_word(word, &loud(word)), Change::Failed(_)), "{word}");
    }
}

fn loud(word: &str) -> String {
    format!("«{}»", word.to_uppercase())
}

#[test]
fn a_word_is_listed_once_and_one_that_isnt_is_refused() {
    let mut seen = FastSet::default();
    for word in WORDS {
        assert!(seen.insert(*word), "{word} twice");
    }
    let mut doc = page("<p>Hi</p>");
    assert_eq!(doc.set_word("Clsoe", "Schließen"), Change::Failed(SetError::Invalid));
    assert_eq!(doc.set_word("Close", "Close"), Change::Unchanged);
    assert_eq!(doc.set_word("Close", "Schließen"), Change::Changed);
    assert_eq!(doc.set_word("Close", "Schließen"), Change::Unchanged);
    assert_eq!(doc.set_word("Close", "Close"), Change::Changed);
}

#[test]
fn values_go_where_the_word_says() {
    assert_eq!(filled("{1} of {2}", [3, 9]), "3 of 9");
    assert_eq!(filled("{2} 個中 {1}", [3, 9]), "9 個中 3");
    assert_eq!(filled("{3} {x} {0} {", [3]), "{3} {x} {0} {");
    // What's filled in isn't read again.
    assert_eq!(filled("{1} {2}", ["{2}", "b"]), "{2} b");
}

#[test]
fn a_components_own_words_are_the_pages_languages() {
    let mut doc = page("<div id=\"a\"></div>");
    let a = doc.element_by_id("a").unwrap();
    let mut kit = Kit::new(&mut doc, a).unwrap();
    // Made before the words were given, and after.
    for (c, ..) in components::OWN_WORDS {
        kit.insert(&mut doc, a, None, c).unwrap();
    }
    shout(&mut doc);
    for (c, ..) in components::OWN_WORDS {
        kit.insert(&mut doc, a, None, c).unwrap();
    }
    let attrs = ["title", "aria-label", "placeholder", "alt"];
    let mut found = 0;
    for n in doc.tree().descendants(a).collect::<Vec<_>>() {
        for attr in attrs {
            if let Some(v) = doc.attr(n, attr) {
                assert!(v.starts_with('«'), "{attr}=\"{v}\" is still English");
                found += 1;
            }
        }
    }
    assert_eq!(found, 2 * components::OWN_WORDS.len());
    // A component that comes with another word is in the list too.
    let markup = include_str!("../../components/controls.rs");
    let written: usize = attrs.iter().map(|a| markup.matches(&format!(" {a}=\"")).count()).sum();
    assert_eq!(written, components::OWN_WORDS.len());
}

#[test]
fn what_the_page_says_instead_stays() {
    let mut doc = page("<div id=\"a\"></div>");
    let a = doc.element_by_id("a").unwrap();
    let mut kit = Kit::new(&mut doc, a).unwrap();
    let close = kit.insert(&mut doc, a, None, &components::DOCK_CLOSE).unwrap().node;
    let own = kit.insert(&mut doc, a, None, &components::DOCK_CLOSE).unwrap().node;
    doc.set_attr(own, "title", Some("Bye"));
    doc.set_word("Close", "Schließen");
    assert_eq!(doc.attr(close, "title"), Some("Schließen"));
    assert_eq!(doc.attr(own, "title"), Some("Bye"));
    // Another word came to the same place: it's the one that counts, though both say the same for a while.
    let pin = kit.insert(&mut doc, a, None, &components::DOCK_PIN).unwrap().node;
    doc.set_attr_word(pin, "title", "Dock");
    doc.set_word("Dock", "X");
    doc.set_word("Auto-hide", "X");
    doc.set_word("Auto-hide", "Y");
    doc.set_word("Dock", "Z");
    assert_eq!(doc.attr(pin, "title"), Some("Z"));
}

#[test]
fn what_a_reader_hears_changes_with_a_word() {
    let mut doc = page(
        "<input id=\"i\"><input type=\"submit\" id=\"s\"><img id=\"p\" src=\"pad:blank/button?label=P1\"><img id=\"k\" \
         src=\"pad:key/Shift+Tab\">",
    );
    let name = |doc: &Document, id: &str| {
        let node = doc.element_by_id(id).unwrap();
        doc.access_tree(User::FIRST).get(node).unwrap().name.clone()
    };
    assert_eq!(name(&doc, "s"), "Submit");
    assert_eq!(name(&doc, "p"), "P1 button");
    let keys = name(&doc, "k");
    assert!(keys.contains("keys"), "{keys}");
    let before = doc.access_revision();
    doc.set_word("Submit", "Absenden");
    doc.set_word("{1} button", "Taste {1}");
    doc.set_word("Shift", "Umschalt");
    doc.set_word("{1} keys", "Tasten {1}");
    assert!(doc.access_revision() != before);
    assert_eq!(name(&doc, "s"), "Absenden");
    assert_eq!(name(&doc, "p"), "Taste P1");
    assert_eq!(name(&doc, "k"), "Tasten Umschalt + Tab");
}

#[test]
fn a_narrator_says_the_pages_words_but_its_own_first() {
    use crate::Narrator;
    let mut doc = page("<title>Sound</title><button autofocus>Play</button>");
    doc.set_word("button", "Schaltfläche");
    let mut narrator = Narrator::default();
    let said = |n: &mut Narrator, doc: &Document| {
        n.read_page(doc, User::FIRST)
            .iter()
            .map(|s| s.text.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(said(&mut narrator, &doc).last().unwrap(), "Play, Schaltfläche");
    narrator.set_word("button", "Knopf");
    assert_eq!(said(&mut narrator, &doc).last().unwrap(), "Play, Knopf");
}

#[test]
fn an_open_keyboards_keys_change_with_a_word() {
    let mut doc = page("<input id=\"i\" enterkeyhint=\"search\">");
    let input = doc.element_by_id("i").unwrap();
    doc.set_keyboard_mode(User::FIRST, KeyboardMode::OnScreen);
    doc.focus(User::FIRST, Some(input), FocusFrom::Keyboard);
    doc.key_down(User::FIRST, Key::Enter, Modifiers::NONE);
    update(&mut doc);
    assert!(doc.keyboard_open(User::FIRST));
    let keys = |doc: &Document| {
        let tree = doc.tree();
        let keys = tree
            .descendants(tree.root())
            .filter(|&n| doc.attr(n, "data-key").is_some());
        keys.map(|n| {
            tree.descendants(n)
                .filter_map(|n| tree.get(n)?.text())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
    };
    let before = keys(&doc);
    for word in ["Search", "Back", "space", "Shift"] {
        assert!(before.iter().any(|k| k == word), "{word} in {before:?}");
    }
    shout(&mut doc);
    let after = keys(&doc);
    for word in ["Search", "Back", "space", "Shift"] {
        assert!(after.contains(&loud(word)), "{word} in {after:?}");
    }
    // One opened after says them from the start.
    doc.key_down(User::FIRST, Key::Escape, Modifiers::NONE);
    update(&mut doc);
    doc.key_down(User::FIRST, Key::Enter, Modifiers::NONE);
    update(&mut doc);
    assert!(keys(&doc).contains(&loud("Back")));
}
