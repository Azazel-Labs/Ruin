use crate::document::input::{Button, Input, KeyEvent, Pointer};
use crate::document::{Document, EventKind, FocusFrom, KeyOutcome, NodeId, Platform, Pointing, User, Viewport};
use crate::layout::Rect;
use crate::style::computed::Visibility;

const U: User = User::FIRST;

const FIELDS: &str = r#"
    <div style="height: 60px"></div>
    <input id="name" value="Ada Lovelace"><br><input id="empty"><br>
    <input id="secret" type="password" value="hunter two"><br>
    <input id="fixed" readonly value="Read me"><br><input id="off" disabled value="Off"><br><p id="p">Words</p>"#;

/// A page, and a mouse and keyboard on it.
struct Desk {
    doc: Document,
}

impl Desk {
    fn new(platform: Platform, head: &str) -> Desk {
        let html = format!("<html><head>{head}</head><body>{FIELDS}</body></html>");
        let mut doc = Document::from_html("menu.html", &html);
        doc.set_event_log(true);
        doc.set_platform(Some(platform));
        doc.load_links_with(|href| Err(href.to_owned()));
        let mut desk = Desk { doc };
        desk.update();
        desk
    }

    fn native(platform: Platform) -> Desk {
        Desk::new(platform, r#"<link rel="stylesheet" href="ruin:native">"#)
    }

    fn update(&mut self) {
        self.doc.update(Viewport {
            width: 500.0,
            height: 600.0,
            auto_height: false,
        });
    }

    fn id(&self, id: &str) -> NodeId {
        self.doc.element_by_id(id).unwrap()
    }

    /// Page point by the `at`th byte of field `name`.
    fn at(&self, name: &str, at: usize) -> (f32, f32) {
        let mark = self.doc.field_mark(self.id(name), at).unwrap();
        (mark.x + 0.5, mark.y + mark.h / 2.0)
    }

    fn press(&mut self, (x, y): (f32, f32), button: Button) -> KeyOutcome {
        let pointer = Pointer::mouse(x, y);
        self.doc.input(U, Input::PointerMove(pointer));
        self.doc.input(U, Input::PointerDown { pointer, button });
        self.update();
        let r = self.doc.input(U, Input::PointerUp { pointer, button });
        self.update();
        r.outcome
    }

    fn right(&mut self, name: &str, at: usize) {
        let at = self.at(name, at);
        self.press(at, Button::Secondary);
    }

    fn key(&mut self, key: &str) -> KeyOutcome {
        let r = self.doc.input(U, Input::Key(KeyEvent::down(key, "")));
        // As a window does, whatever became of the key.
        if key.chars().count() == 1 {
            self.doc.input(U, Input::Text(key));
        }
        self.update();
        r.outcome
    }

    fn shown(&self, tag: &str, action: Option<&str>) -> Option<(NodeId, Rect)> {
        let tree = self.doc.tree();
        let node = tree.descendants(tree.root()).find(|&n| {
            self.doc.tag_name(n) == Some(tag) && action.is_none_or(|a| self.doc.attr(n, "data-action") == Some(a))
        })?;
        let style = self.doc.current()?.styles.get(node)?;
        let r = self.doc.drawn_rect(node)?;
        (style.visibility == Visibility::Visible && r.w > 0.0).then_some((node, r))
    }

    fn menu(&self) -> Option<Rect> {
        self.shown("ruin-edit-menu", None).map(|(_, r)| r)
    }

    /// The menu's items that show, and whether each can be used.
    fn items(&self) -> Vec<(&'static str, bool)> {
        ["cut", "copy", "paste", "select-all"]
            .into_iter()
            .filter_map(|a| {
                let (n, _) = self.shown("ruin-edit-item", Some(a))?;
                Some((a, self.doc.attr(n, "aria-disabled").is_none()))
            })
            .collect()
    }

    /// The item the mouse or the keys are on.
    fn active(&self) -> Option<&'static str> {
        ["cut", "copy", "paste", "select-all"].into_iter().find(|a| {
            let item = self.shown("ruin-edit-item", Some(a));
            item.is_some_and(|(n, _)| self.doc.attr(n, "class").is_some_and(|c| c.contains("active")))
        })
    }

    fn choose(&mut self, action: &str) -> KeyOutcome {
        let (_, r) = self.shown("ruin-edit-item", Some(action)).unwrap();
        self.press((r.x + r.w / 2.0, r.y + r.h / 2.0), Button::Primary)
    }

    fn select(&mut self, name: &str, from: usize, to: usize) {
        let field = self.id(name);
        self.doc.focus(U, Some(field), FocusFrom::Pointer);
        self.doc.select(U, from, to);
        self.update();
    }
}

#[test]
fn a_right_click_in_a_field_opens_the_systems_menu_there() {
    for platform in Platform::ALL {
        let mut d = Desk::native(platform);
        let name = platform.name();
        d.select("name", 0, 3);
        d.right("name", 1);
        let (at, menu) = (d.at("name", 1), d.menu().unwrap_or_else(|| panic!("{name}: no menu")));
        assert!(
            (menu.x - at.0).abs() <= 1.0 && (menu.y - at.1).abs() <= 1.0,
            "{name}: {at:?} {menu:?}"
        );
        assert_eq!(d.doc.selected_text(U), Some("Ada"), "{name}: what's selected stays");
        let all = ["cut", "copy", "paste", "select-all"].map(|a| (a, true));
        assert_eq!(d.items(), all, "{name}");
        assert_eq!(d.shown("ruin-handle", None), None, "{name}: nothing to drag");
        let rows = all.map(|(a, _)| d.shown("ruin-edit-item", Some(a)).unwrap().1);
        assert!(rows.is_sorted_by(|a, b| a.bottom() <= b.y), "{name}: a list {rows:?}");
        assert_eq!(d.choose("copy"), KeyOutcome::Copied(d.id("name")), "{name}");
        assert_eq!((d.menu(), d.doc.selected_text(U)), (None, Some("Ada")), "{name}");
        d.right("name", 1);
        assert_eq!(d.choose("cut"), KeyOutcome::Cut(d.id("name")), "{name}");
        assert_eq!(d.doc.value(d.id("name")), Some(" Lovelace"), "{name}");
        d.right("name", 3);
        assert_eq!(d.choose("paste"), KeyOutcome::Paste(d.id("name")), "{name}");
        assert_eq!(d.menu(), None, "{name}");
        d.right("name", 3);
        d.choose("select-all");
        assert_eq!((d.menu(), d.doc.selected_text(U)), (None, Some(" Lovelace")), "{name}");
    }
}

/// A click away from what's selected is about where it is, and what can't be done there is off.
#[test]
fn it_moves_the_caret_or_selects_the_word_first() {
    let mut d = Desk::native(Platform::Linux);
    d.select("name", 0, 3);
    d.right("name", 6);
    assert_eq!(d.doc.selection(U).unwrap().range(), 6..6);
    let off = [("cut", false), ("copy", false), ("paste", true), ("select-all", true)];
    assert_eq!(d.items(), off);
    // One that's off does nothing, and the menu stays.
    d.choose("cut");
    assert!(d.menu().is_some());
    // Windows leaves it out, and a Mac selects the word.
    let mut d = Desk::native(Platform::Windows);
    d.right("name", 6);
    assert_eq!(d.items(), [("paste", true), ("select-all", true)]);
    let mut d = Desk::native(Platform::MacOs);
    d.right("name", 6);
    assert_eq!(d.doc.selected_text(U), Some("Lovelace"));
    d.right("empty", 0);
    assert_eq!(d.doc.selection(U).map(|e| e.field), Some(d.id("empty")));
    assert_eq!(d.items().iter().filter(|i| i.1).count(), 1, "only Paste");
}

#[test]
fn passwords_and_readonly_fields_keep_what_they_have() {
    for platform in Platform::ALL {
        let mut d = Desk::native(platform);
        d.select("secret", 0, 10);
        d.right("secret", 2);
        assert_eq!(d.items()[0].0, "paste", "{}: {:?}", platform.name(), d.items());
        d.key("Escape");
        d.select("fixed", 0, 4);
        d.right("fixed", 1);
        let can: Vec<_> = d.items().into_iter().filter(|i| i.1).map(|i| i.0).collect();
        assert_eq!(can, ["copy", "select-all"], "{}", platform.name());
        let at = d.doc.drawn_rect(d.id("off")).unwrap();
        d.press((at.x + 10.0, at.y + at.h / 2.0), Button::Secondary);
        assert_eq!(d.menu(), None, "{}: a disabled field has none", platform.name());
    }
}

/// Only a page with the native style has one, and only its fields.
#[test]
fn a_page_without_the_native_style_has_none() {
    let mut d = Desk::new(Platform::Windows, "");
    d.select("name", 0, 3);
    d.right("name", 1);
    assert_eq!(d.menu(), None);
    assert_eq!(d.doc.selected_text(U), Some("Ada"));
    let mut d = Desk::native(Platform::Windows);
    let at = d.doc.drawn_rect(d.id("p")).unwrap();
    d.press((at.x + 5.0, at.y + at.h / 2.0), Button::Secondary);
    assert_eq!(d.menu(), None);
}

#[test]
fn a_page_or_an_app_turns_it_off_or_shows_its_own() {
    let css = r#"<link rel="stylesheet" href="ruin:native"><style>ruin-edit-menu.context { display: none }</style>"#;
    let mut d = Desk::new(Platform::Windows, css);
    d.right("name", 6);
    assert_eq!(d.menu(), None);
    assert!(!d.doc.close_edit_menu(U), "none takes the keys either");
    // The app hears of the click before the menu would show.
    let mut d = Desk::native(Platform::Windows);
    let (x, y) = d.at("name", 2);
    let pointer = Pointer::mouse(x, y);
    let button = Button::Secondary;
    d.doc.input(U, Input::PointerDown { pointer, button });
    assert!((d.doc.events().iter()).any(|e| matches!(e.kind, EventKind::ContextMenu { .. })));
    assert!(d.doc.close_edit_menu(U));
    d.update();
    assert_eq!(d.menu(), None);
    d.right("name", 2);
    assert!(d.menu().is_some());
    d.doc.set_edit_menu(false);
    d.update();
    assert_eq!(d.menu(), None);
    d.right("name", 2);
    assert_eq!((d.menu(), d.doc.edit_menu()), (None, false));
    // Live reload keeps that.
    let mut next = Desk::native(Platform::Windows);
    next.doc.keep_state_from(&d.doc);
    assert!(!next.doc.edit_menu());
}

#[test]
fn the_keys_open_it_and_choose() {
    let mut d = Desk::native(Platform::Linux);
    d.select("name", 4, 4);
    d.key("ContextMenu");
    let (caret, menu) = (d.doc.field_mark(d.id("name"), 4).unwrap(), d.menu().unwrap());
    assert!(
        (menu.y - caret.bottom()).abs() <= 1.0,
        "under the caret: {caret:?} {menu:?}"
    );
    assert_eq!(d.active(), Some("paste"), "past what's off");
    d.key("ArrowDown");
    assert_eq!(d.active(), Some("select-all"));
    d.key("ArrowDown");
    assert_eq!(d.active(), Some("paste"), "round again");
    d.key("ArrowUp");
    d.key("Enter");
    assert_eq!((d.menu(), d.doc.selected_text(U)), (None, Some("Ada Lovelace")));
    // Space chooses, and types nothing over what's selected.
    d.key("ContextMenu");
    assert_eq!(d.active(), Some("cut"));
    d.key("ArrowDown");
    assert_eq!(d.key(" "), KeyOutcome::Copied(d.id("name")));
    assert_eq!(d.doc.value(d.id("name")), Some("Ada Lovelace"));
    d.key(" ");
    assert_eq!(d.doc.value(d.id("name")), Some(" "), "the next one is the field's");
    // Escape closes it, and the field is still being edited.
    d.key("ContextMenu");
    assert!(d.menu().is_some());
    d.key("Escape");
    assert_eq!((d.menu(), d.doc.focused(U)), (None, Some(d.id("name"))));
}

#[test]
fn the_mouse_picks_and_anything_else_closes_it() {
    let mut d = Desk::native(Platform::MacOs);
    d.right("name", 6);
    let (_, r) = d.shown("ruin-edit-item", Some("copy")).unwrap();
    d.doc.input(U, Input::PointerMove(Pointer::mouse(r.x + 5.0, r.y + 5.0)));
    d.update();
    assert_eq!(d.active(), Some("copy"));
    d.key("ArrowDown");
    assert_eq!(d.active(), Some("paste"), "the keys go on from there");
    // Elsewhere, another right click, the wheel, and another window.
    d.press((480.0, 590.0), Button::Primary);
    assert_eq!(d.menu(), None);
    d.right("name", 6);
    let first = d.menu().unwrap();
    d.press((480.0, 590.0), Button::Secondary);
    assert_eq!(d.menu(), None);
    d.right("name", 1);
    assert!(d.menu().unwrap().x < first.x);
    d.doc.input(U, Input::Wheel { dx: 0.0, dy: 10.0 });
    d.update();
    assert_eq!(d.menu(), None);
    d.right("name", 1);
    d.doc.input(U, Input::Blur);
    d.update();
    assert_eq!(d.menu(), None);
}

/// Near the view's edges it opens the other way, and stays in view.
#[test]
fn it_opens_where_theres_room() {
    let head = r#"<link rel="stylesheet" href="ruin:native"><style>#name { position: absolute; right: 0; bottom: 0; width: 60px }</style>"#;
    for platform in Platform::ALL {
        let mut d = Desk::new(platform, head);
        d.right("name", 1);
        let (at, menu) = (d.at("name", 1), d.menu().unwrap());
        let inside = menu.x >= 0.0 && menu.y >= 0.0 && menu.right() <= 500.0 && menu.bottom() <= 600.0;
        assert!(
            inside && menu.bottom() <= at.1 + 1.0,
            "{}: {at:?} {menu:?}",
            platform.name()
        );
    }
}

/// A page in another language says the menu's words, and `:lang()` picks them.
#[test]
fn a_page_has_its_own_words_for_it() {
    let head = r#"<link rel="stylesheet" href="ruin:native"><style>
        html:lang(de) { --ruin-edit-cut: "Ausschneiden"; --ruin-edit-paste: 'Einfügen'; --ruin-edit-ctrl: "Strg" }
        </style>"#;
    let words = |d: &Desk| {
        ["cut", "copy", "paste", "select-all"].map(|a| {
            let (n, _) = d.shown("ruin-edit-item", Some(a)).unwrap();
            let text = d.doc.tree().children(n).find_map(|c| d.doc.tree().get(c)?.text());
            text.unwrap().to_owned()
        })
    };
    let mut d = Desk::new(Platform::Windows, head);
    d.select("name", 0, 3);
    d.right("name", 1);
    assert_eq!(words(&d), ["Cut", "Copy", "Paste", "Select all"]);
    let width = d.menu().unwrap().w;
    let html = d.doc.page_element();
    d.doc.set_attr(html, "lang", Some("de"));
    d.key("Escape");
    d.right("name", 1);
    assert_eq!(words(&d), ["Ausschneiden", "Copy", "Einfügen", "Select all"]);
    assert!(d.menu().unwrap().w > width, "as wide as its words");
    let mut d = Desk::native(Platform::MacOs);
    d.select("name", 0, 3);
    d.right("name", 1);
    assert_eq!(words(&d), ["Cut", "Copy", "Paste", "Select All"]);
    // The words Ruin was given change an open menu, and the page's own custom properties win.
    for (word, to) in [("Copy", "Copier"), ("Select all", "Tout sélectionner")] {
        assert_eq!(d.doc.set_word(word, to), crate::Change::Changed);
    }
    d.update();
    assert_eq!(words(&d), ["Cut", "Copier", "Paste", "Tout sélectionner"]);
    let html = d.doc.page_element();
    d.doc.set_attr(html, "style", Some("--ruin-edit-copy: 'Kopieren'"));
    d.key("Escape");
    d.right("name", 1);
    assert_eq!(words(&d), ["Cut", "Kopieren", "Paste", "Tout sélectionner"]);
}

/// Keys can come faster than frames: what's chosen before the menu is first laid out is done, and the field, which
/// would submit on Enter, never sees it.
#[test]
fn keys_work_it_before_its_first_frame() {
    let mut d = Desk::native(Platform::Windows);
    let keys = |d: &mut Desk, keys: &[&str]| {
        let down = |k: &&str| d.doc.input(U, Input::Key(KeyEvent::down(k, ""))).outcome;
        keys.iter().map(down).last().unwrap()
    };
    let name = d.id("name");
    d.select("name", 0, 3);
    assert_eq!(
        keys(&mut d, &["ContextMenu", "ArrowDown", "Enter"]),
        KeyOutcome::Copied(name)
    );
    assert_eq!(keys(&mut d, &["ContextMenu", "End", "Enter"]), KeyOutcome::Caret(name));
    assert_eq!(d.doc.selection(U).unwrap().range(), 0..12);
    assert_eq!(keys(&mut d, &["ContextMenu", "End", "Enter"]), KeyOutcome::Paste(name));
    assert_eq!(keys(&mut d, &["ContextMenu", "Escape"]), KeyOutcome::Pressed);
    d.update();
    assert!(d.menu().is_none());
}

/// A field an engine draws in its own world isn't where the page has it, so a menu there would open in the wrong place.
#[test]
fn an_aimed_right_click_opens_none_and_closes_the_one_that_is() {
    let mut d = Desk::native(Platform::Windows);
    let name = d.id("name");
    let aim = |d: &mut Desk| {
        for pointing in [Pointing::Press(Button::Secondary), Pointing::Release(Button::Secondary)] {
            d.doc.point_on(U, Some(name), (0.5, 0.5), pointing);
        }
        d.update();
    };
    aim(&mut d);
    assert_eq!(d.menu(), None);
    d.right("name", 1);
    assert!(d.menu().is_some());
    aim(&mut d);
    assert_eq!(d.menu(), None);
}
