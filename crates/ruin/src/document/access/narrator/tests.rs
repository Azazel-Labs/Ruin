use crate::document::{Document, Key, Modifiers, Narrator, Toward, User, Viewport};

const USER: User = User::FIRST;

fn viewport() -> Viewport {
    Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    }
}

/// A page, and what's said of it.
struct Heard {
    doc: Document,
    narrator: Narrator,
}

impl Heard {
    fn new(html: &str) -> Heard {
        let mut doc = Document::from_html("voice.html", html);
        doc.update(viewport());
        let narrator = Narrator::default();
        Heard { doc, narrator }
    }

    fn after(&mut self, does: impl FnOnce(&mut Document)) -> Vec<String> {
        does(&mut self.doc);
        self.doc.update(viewport());
        texts(self.narrator.update(&self.doc, USER))
    }

    fn tab(&mut self) -> Vec<String> {
        self.after(|d| {
            d.focus_next(USER, Toward::Next);
        })
    }

    fn key(&mut self, key: Key) -> Vec<String> {
        self.after(|d| {
            d.key_down(USER, key, Modifiers::NONE);
            d.key_up(USER, key);
        })
    }

    fn types(&mut self, text: &str) -> Vec<String> {
        self.after(|d| {
            d.insert_text(USER, text);
        })
    }
}

/// Each line, with `!` before one that interrupts.
fn texts(said: &[super::Spoken]) -> Vec<String> {
    said.iter()
        .map(|s| format!("{}{}", if s.interrupts { "!" } else { "" }, s.text))
        .collect()
}

#[test]
fn a_page_is_called_by_its_title_and_the_focus_by_what_it_is() {
    let mut h = Heard::new(
        r#"<title>Settings</title><body>
        <button title="Starts a new game">Play</button>
        <label><input type=checkbox checked> Subtitles</label>
        <input type=range aria-label=Music value=70>
        <button disabled>Not here</button>
        <button aria-expanded=false>More</button>
        <a href="/help">Help</a>"#,
    );
    assert_eq!(h.after(|_| {}), ["!Settings"]);
    // Nothing changed, so nothing is said.
    assert!(h.after(|_| {}).is_empty());
    assert_eq!(h.tab(), ["!Play, button, Starts a new game"]);
    assert_eq!(h.tab(), ["!Subtitles, check box, checked"]);
    assert_eq!(h.tab(), ["!Music, slider, 70"]);
    assert_eq!(h.tab(), ["!More, button, collapsed"]);
    assert_eq!(h.tab(), ["!Help, link"]);
}

#[test]
fn what_the_focus_is_in_is_said_on_the_way_in_only() {
    let mut h = Heard::new(
        r#"<body><fieldset><legend>Sound</legend><button>Mute</button><button>Test</button></fieldset>
        <div role=dialog aria-label="Quit?" aria-description="You'll lose your progress."><button>Yes</button></div>
        <button>Back</button>"#,
    );
    h.after(|_| {});
    assert_eq!(h.tab(), ["!Sound, group, Mute, button"]);
    assert_eq!(h.tab(), ["!Test, button"]);
    assert_eq!(h.tab(), ["!Quit? dialog, You'll lose your progress. Yes, button"]);
    assert_eq!(h.tab(), ["!Back, button"]);
    // Asked where they are, it's said whole.
    h.after(|d| {
        d.focus_next(USER, Toward::Previous);
    });
    assert_eq!(
        texts(h.narrator.read_focus(&h.doc, USER)),
        ["!Quit? dialog, You'll lose your progress. Yes, button"]
    );
}

#[test]
fn what_the_user_changes_is_said_without_its_name_again() {
    let mut h = Heard::new(
        r#"<body><input type=checkbox aria-label=Subtitles><input type=range aria-label=Music value=70 step=5>
        <button role=switch aria-checked=false aria-label=Vibration id=s>x</button>"#,
    );
    h.after(|_| {});
    h.tab();
    assert_eq!(h.key(Key::Space), ["!checked"]);
    assert_eq!(h.key(Key::Space), ["!not checked"]);
    h.tab();
    assert_eq!(h.key(Key::Right), ["!75"]);
    h.tab();
    let on = |d: &mut Document| {
        let s = d.element_by_id("s").unwrap();
        d.set_attr(s, "aria-checked", Some("true"));
    };
    assert_eq!(h.after(on), ["!on"]);
}

#[test]
fn typing_is_said_by_the_letter_and_a_passwords_letters_never_are() {
    let mut h =
        Heard::new(r#"<body><input aria-label=Name placeholder="Your name"><input type=password aria-label=Code>"#);
    h.after(|_| {});
    assert_eq!(h.tab(), ["!Name, edit, Your name"]);
    assert_eq!(h.types("A"), ["!A"]);
    assert_eq!(h.types("d"), ["!d"]);
    assert_eq!(h.types(" "), ["!space"]);
    assert_eq!(h.types("a."), ["!a."]);
    // A deleted letter is said too, and so is what the caret comes to.
    assert_eq!(h.key(Key::Backspace), ["!dot"]);
    assert_eq!(h.key(Key::Left), ["!a"]);
    assert_eq!(h.key(Key::Home), ["!Ad"]);
    assert_eq!(h.tab(), ["!Code, password edit, blank"]);
    assert_eq!(h.types("x"), ["!hidden character"]);
    let whole = texts(h.narrator.read_focus(&h.doc, USER));
    assert_eq!(whole, ["!Code, password edit, hidden character"]);
}

#[test]
fn the_page_announces_itself_after_what_the_user_did() {
    let mut h =
        Heard::new(r#"<body><p role=status id=saved>Not saved</p><p role=alert id=alert></p><button>Save</button>"#);
    // What's there as the page opens isn't news.
    assert!(h.after(|_| {}).is_empty());
    let set = |id: &'static str, text: &'static str| {
        move |d: &mut Document| {
            let n = d.element_by_id(id).unwrap();
            d.set_text(n, text);
        }
    };
    assert_eq!(h.after(set("saved", "Saved")), ["Saved"]);
    assert_eq!(h.after(set("alert", "Low health")), ["!Low health"]);
    let both = |d: &mut Document| {
        d.focus_next(USER, Toward::Next);
        set("saved", "Saving")(d);
    };
    assert_eq!(h.after(both), ["!Save, button", "Saving"]);
}

#[test]
fn items_say_their_place_and_the_arrow_keys_item_is_the_one_said() {
    let mut h = Heard::new(
        r#"<body><div role=listbox aria-label=Weapons tabindex=0 aria-activedescendant=a id=list>
        <div role=option id=a aria-selected=true>Sword</div><div role=option id=b>Bow</div></div>"#,
    );
    h.after(|_| {});
    assert_eq!(h.tab(), ["!Weapons, list, Sword, selected, 1 of 2"]);
    let next = |d: &mut Document| {
        let l = d.element_by_id("list").unwrap();
        d.set_attr(l, "aria-activedescendant", Some("b"));
    };
    assert_eq!(h.after(next), ["!Bow, 2 of 2"]);
}

#[test]
fn the_pointer_is_followed_when_asked() {
    let mut h = Heard::new("<body><button id=a>Play</button><button id=b>Quit</button>");
    let over = |id: &'static str| {
        move |d: &mut Document| {
            let n = d.element_by_id(id);
            d.set_hovered(USER, n);
        }
    };
    assert!(h.after(over("a")).is_empty());
    assert!(h.narrator.set_follows_pointer(true).changed());
    assert!(!h.narrator.set_follows_pointer(true).changed());
    assert_eq!(h.after(|_| {}), ["!Play, button"]);
    assert!(h.after(|_| {}).is_empty());
    assert_eq!(h.after(over("b")), ["!Quit, button"]);
}

#[test]
fn the_words_can_be_another_languages_and_each_line_says_its_own() {
    let mut h = Heard::new(
        r#"<html lang=de><title>Spiel</title><body><h1>Los</h1><button>Start</button><button lang=en>Exit</button>"#,
    );
    assert!(h.narrator.set_word("button", "Schaltfläche").changed());
    assert!(!h.narrator.set_word("button", "Schaltfläche").changed());
    assert!(
        h.narrator
            .set_word("heading level {1}", "Überschrift Ebene {1}")
            .changed()
    );
    assert!(h.narrator.set_word("buton", "Schaltfläche").failed());
    h.after(|_| {});
    assert_eq!(h.tab(), ["!Start, Schaltfläche"]);
    h.after(|d| {
        d.focus_next(USER, Toward::Next);
    });
    let line = &h.narrator.read_focus(&h.doc, USER)[0];
    assert_eq!(
        (line.text.as_str(), line.language.as_deref()),
        ("Exit, Schaltfläche", Some("en"))
    );
    assert_eq!(
        texts(h.narrator.read_page(&h.doc, USER)),
        [
            "!Spiel",
            "Los, Überschrift Ebene 1",
            "Start, Schaltfläche",
            "Exit, Schaltfläche"
        ]
    );
}

#[test]
fn another_page_is_read_from_its_title() {
    let mut h = Heard::new("<title>Menu</title><body><button>Play</button>");
    h.after(|_| {});
    h.tab();
    let mut doc = Document::from_html("two.html", "<title>Game</title><body><p role=status>Loading</p>");
    doc.update(viewport());
    assert_eq!(texts(h.narrator.update(&doc, USER)), ["!Game"]);
}
