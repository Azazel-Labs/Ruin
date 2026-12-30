use crate::Modifiers;
use crate::document::{
    AccessAction, AccessNode, Actions, Document, EventKind, FocusFrom, Key, KeyOutcome, Live, Role, TablePlace,
    Toggled, User, Viewport,
};

fn viewport() -> Viewport {
    Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    }
}

fn doc(html: &str) -> Document {
    let mut d = Document::from_html("access.html", html);
    d.update(viewport());
    d
}

#[test]
fn snapshot_shows_roles_names_and_states() {
    let d = doc(r##"<html><head><title>Settings</title></head><body>
        <h1>Audio</h1>
        <p>Pick what you hear.</p>
        <label>Music <input type=checkbox id=music checked></label>
        <label for=vol>Volume</label><input type=range id=vol min=0 max=10 value=4>
        <button>Save</button>
        <img src="x.png" alt="Speaker">
        <div><span>plain</span></div>
        <div aria-hidden="true"><button>Hidden</button></div>
        <a href="#help">Help</a>
        </body></html>"##);
    let t = d.access_tree(User::FIRST);
    assert_eq!(
        t.snapshot(),
        r#"- document "Settings"
  - heading "Audio" [level=1]
  - paragraph
    - text "Pick what you hear."
  - label "Music"
    - text "Music"
    - checkbox "Music" [checked]
  - label "Volume"
  - slider "Volume" [value="4"]
  - button "Save"
  - img "Speaker"
  - text "plain"
  - link "Help"
"#
    );
    let vol = t.find(Role::Slider, "Volume").unwrap();
    let r = vol.range.unwrap();
    assert_eq!((r.value, r.min, r.max, r.step), (4.0, Some(0.0), Some(10.0), Some(1.0)));
    assert!(vol.bounds.is_some());
}

#[test]
fn aria_roles_and_states_override_tags() {
    let d = doc(r#"<body>
        <div role="button" tabindex=0 aria-pressed="true">Mute</div>
        <div role="checkbox" aria-checked="mixed" aria-label="All"></div>
        <span id=hint>Saved every minute</span>
        <input aria-label="Name" aria-describedby="hint" required>
        <div role="none presentation"><b>bold</b></div>
        <div role="alert">Low health</div>
        <div role="tablist"><div role="tab" aria-selected="true">One</div><div role="tab">Two</div></div>
        </body>"#);
    let t = d.access_tree(User::FIRST);
    let mute = t.find(Role::Button, "Mute").unwrap();
    assert_eq!(mute.pressed, Some(Toggled::True));
    assert!(mute.children.is_empty(), "a button's content is its name");
    assert_eq!(t.find(Role::CheckBox, "All").unwrap().checked, Some(Toggled::Mixed));
    let name = t.find(Role::TextInput, "Name").unwrap();
    assert_eq!(name.description, "Saved every minute");
    assert!(name.states.contains(crate::document::AccessStates::REQUIRED));
    assert!(t.find(Role::Strong, "bold").is_some());
    let alert = t.with_role(Role::Alert).next().unwrap();
    assert_eq!(alert.live, Some(Live::Assertive));
    assert_eq!(t.get(alert.children[0]).unwrap().name, "Low health");
    assert_eq!(t.find(Role::Tab, "One").unwrap().selected, Some(true));
}

#[test]
fn actions_click_focus_and_set_values() {
    let mut d = doc(r#"<body>
        <button id=b>Go</button>
        <input id=f aria-label="Name">
        <input id=c type=checkbox aria-label="Agree">
        <input id=r type=range aria-label="Level" min=0 max=10 step=2 value=4>
        <button id=off disabled>Nope</button>
        </body>"#);
    d.set_event_log(true);
    let id = |d: &Document, s| d.element_by_id(s).unwrap();
    let u = User::FIRST;
    let (b, f, c, r, off) = (id(&d, "b"), id(&d, "f"), id(&d, "c"), id(&d, "r"), id(&d, "off"));
    assert_eq!(d.access_action(u, b, AccessAction::Click), KeyOutcome::Activated(b));
    assert_eq!(d.access_action(u, off, AccessAction::Click), KeyOutcome::Ignored);
    assert_eq!(
        d.access_action(u, f, AccessAction::SetValue("Ada")),
        KeyOutcome::Edited(f)
    );
    assert_eq!(d.value(f), Some("Ada"));
    assert_eq!(d.access_action(u, c, AccessAction::Click), KeyOutcome::Edited(c));
    assert_eq!(d.checked(c), Some(true));
    assert_eq!(d.access_action(u, r, AccessAction::Increment), KeyOutcome::Edited(r));
    assert_eq!(d.range(r).map(|r| r.3), Some(6.0));
    assert_eq!(d.access_action(u, f, AccessAction::Focus), KeyOutcome::Focused(f));
    let kinds: Vec<_> = d.events().iter().map(|e| (e.node, e.kind.clone())).collect();
    assert!(kinds.contains(&(b, EventKind::Activated)));
    assert!(kinds.contains(&(f, EventKind::Edited)));
    assert!(kinds.contains(&(r, EventKind::Edited)));
    d.update(viewport());
    let t = d.access_tree(u);
    assert_eq!(t.focus(), Some(f));
    assert_eq!(t.find(Role::TextInput, "Name").unwrap().value.as_deref(), Some("Ada"));
    assert_eq!(t.find(Role::CheckBox, "Agree").unwrap().checked, Some(Toggled::True));
}

#[test]
fn changes_name_what_differs() {
    let mut d = doc(r#"<body><p id=p>One</p><button id=b>Go</button><div id=gone><button>Bye</button></div></body>"#);
    let before = d.access_tree(User::FIRST);
    let p = d.element_by_id("p").unwrap();
    let text = d.tree().node(p).first_child().unwrap();
    d.set_text(text, "Two");
    let gone = d.element_by_id("gone").unwrap();
    d.set_attr(gone, "hidden", Some(""));
    d.update(viewport());
    let after = d.access_tree(User::FIRST);
    let ch = after.changes(&before);
    assert!(ch.changed.contains(&text));
    assert_eq!(ch.removed.len(), 1);
    assert!(!ch.changed.contains(&d.element_by_id("b").unwrap()));
    assert!(after.changes(&after).is_empty());
    // A tree built from a fresh frame is the same as the live one's.
    let mut fresh = Document::from_html(
        "access.html",
        r#"<body><p id=p>Two</p><button id=b>Go</button><div id=gone hidden><button>Bye</button></div></body>"#,
    );
    fresh.update(viewport());
    assert_eq!(fresh.access_tree(User::FIRST).snapshot(), after.snapshot());
}

#[test]
fn selects_report_their_choice_and_open() {
    let mut d = doc(
        r#"<body><label for=s>Mode</label><select id=s><option>Easy</option><option selected>Hard</option></select></body>"#,
    );
    let s = d.element_by_id("s").unwrap();
    let t = d.access_tree(User::FIRST);
    let combo = t.find(Role::ComboBox, "Mode").unwrap();
    assert_eq!(combo.value.as_deref(), Some("Hard"));
    assert_eq!(combo.expanded, Some(false));
    assert_eq!(t.find(Role::ListBoxOption, "Hard").unwrap().selected, Some(true));
    assert_ne!(
        d.access_action(User::FIRST, s, AccessAction::Expand),
        KeyOutcome::Ignored
    );
    d.update(viewport());
    // Open, its options are where they're drawn, the keys are on one, and a reader chooses another.
    let t = d.access_tree(User::FIRST);
    let combo = t.find(Role::ComboBox, "Mode").unwrap();
    assert_eq!(combo.expanded, Some(true));
    let (easy, hard) = (
        t.find(Role::ListBoxOption, "Easy").unwrap(),
        t.find(Role::ListBoxOption, "Hard").unwrap(),
    );
    assert_eq!(combo.active_descendant, Some(hard.node));
    assert!(easy.bounds.unwrap().y < hard.bounds.unwrap().y);
    let easy = easy.node;
    let revision = d.access_revision();
    d.focus(User::FIRST, Some(s), FocusFrom::Keyboard);
    d.key_down(User::FIRST, Key::Up, Modifiers::NONE);
    d.update(viewport());
    assert_ne!(d.access_revision(), revision);
    let combo = d.access_tree(User::FIRST).get(s).unwrap().clone();
    assert_eq!(combo.active_descendant, Some(easy));
    assert_eq!(
        d.access_action(User::FIRST, easy, AccessAction::Click),
        KeyOutcome::Edited(s)
    );
    d.update(viewport());
    let combo = d.access_tree(User::FIRST).get(s).unwrap().clone();
    assert_eq!((combo.value.as_deref(), combo.expanded), (Some("Easy"), Some(false)));
    assert_eq!(combo.active_descendant, None);
}

#[test]
fn a_reader_chooses_a_list_boxs_options() {
    let mut d = doc(
        r#"<body><select id=s multiple size=3 aria-label=Tags><option selected>Red</option><option>Blue</option><option disabled>None</option></select></body>"#,
    );
    let s = d.element_by_id("s").unwrap();
    let option = |d: &Document, name: &str| {
        let t = d.access_tree(User::FIRST);
        let n = t.find(Role::ListBoxOption, name).unwrap();
        (n.node, n.selected, n.actions.contains(Actions::CLICK))
    };
    let (blue, on, _) = option(&d, "Blue");
    assert_eq!(on, Some(false));
    assert_eq!(
        d.access_action(User::FIRST, blue, AccessAction::Click),
        KeyOutcome::Edited(s)
    );
    d.update(viewport());
    assert_eq!((option(&d, "Red").1, option(&d, "Blue").1), (Some(true), Some(true)));
    let list = d.access_tree(User::FIRST).get(s).unwrap().clone();
    assert_eq!(list.active_descendant, Some(blue));
    d.access_action(User::FIRST, blue, AccessAction::Click);
    assert_eq!(option(&d, "Blue").1, Some(false));
    assert!(!option(&d, "None").2);
}

#[test]
fn owned_elements_are_in_their_owner() {
    let d = doc(r#"<body><button id=open aria-expanded=true>File</button>
        <div role=menu id=menu aria-label=File aria-owns="last first missing"><div role=menuitem>Open</div></div>
        <ul id=away><li id=first role=menuitem>Save</li><li>Stays</li><li id=last role=menuitem>Quit</li></ul></body>"#);
    let t = d.access_tree(User::FIRST);
    assert_eq!(
        t.snapshot(),
        r#"- document
  - button "File" [expanded]
  - menu "File"
    - menuitem "Open"
    - menuitem "Quit"
    - menuitem "Save"
  - list
    - listitem
      - text "Stays"
"#
    );
    // The nodes are in the tree's order, each once.
    let last = d.element_by_id("last").unwrap();
    assert_eq!(t.get(last).unwrap().parent, d.element_by_id("menu"));
    assert_eq!(t.iter().filter(|n| n.node == last).count(), 1);
}

#[test]
fn what_cant_be_owned_stays_where_it_is() {
    // The first owner has it; nothing owns itself, what it's in, or what owns it; and neither a hidden owner nor one
    // with nothing in it owns anything.
    let d = doc(r#"<body>
        <div role=group aria-label=A id=a aria-owns="b a"><p id=in>in A</p></div>
        <div role=group aria-label=B id=b aria-owns="a c"></div>
        <div role=group aria-label=D aria-owns="c"></div>
        <div style="display:none" aria-owns="e"></div>
        <button aria-owns="e">Go</button>
        <div role=group aria-label=C id=c></div><div role=group aria-label=E id=e></div></body>"#);
    assert_eq!(
        d.access_tree(User::FIRST).snapshot(),
        r#"- document
  - group "A"
    - paragraph
      - text "in A"
    - group "B"
      - group "C"
  - group "D"
  - button "Go"
  - group "E"
"#
    );
}

#[test]
fn an_owned_elements_text_names_its_owner() {
    let d = doc(r#"<body><a href="x" id=l aria-owns=more>Read</a><p>Now <span id=more>more</span></p></body>"#);
    let t = d.access_tree(User::FIRST);
    assert_eq!(t.get(d.element_by_id("l").unwrap()).unwrap().name, "Read more");
}

/// What the live regions of a page say after each edit.
struct Heard {
    doc: Document,
    announcer: crate::document::Announcer,
}

impl Heard {
    fn new(html: &str) -> Heard {
        let mut h = Heard {
            doc: doc(html),
            announcer: Default::default(),
        };
        assert!(h.after(|_| {}).is_empty());
        h
    }

    fn after<T>(&mut self, edit: impl FnOnce(&mut Document) -> T) -> Vec<String> {
        edit(&mut self.doc);
        self.doc.update(viewport());
        let said = self.announcer.update(&self.doc.access_tree(User::FIRST));
        said.into_iter()
            .map(|a| format!("{:?}{} {}", a.live, if a.removed { " removed" } else { "" }, a.text))
            .collect()
    }

    fn text(&mut self, id: &str, text: &str) -> Vec<String> {
        self.after(|d| {
            let n = d.element_by_id(id).unwrap();
            d.set_text(n, text);
        })
    }
}

#[test]
fn live_regions_say_what_changed() {
    let mut h = Heard::new(
        r#"<body><p id=plain>a</p><div role=log id=log><p>Anna: hi</p></div>
        <div role=status aria-label=Cart><b id=n>2</b> items</div><p role=alert id=alert></p>
        <div aria-live=polite><span id=x>x</span> <span id=y>y</span> <i aria-live=off id=off>1</i></div>
        <div role=timer><b id=t>10</b></div></body>"#,
    );
    // Nothing changed, or nothing in a live region.
    assert!(h.after(|_| {}).is_empty());
    assert!(h.text("plain", "b").is_empty());
    assert!(h.text("off", "2").is_empty());
    assert!(h.text("t", "9").is_empty());
    // A log says what's added.
    let add = |d: &mut Document| {
        let log = d.element_by_id("log").unwrap();
        d.insert_html(log, None, "<p>Ben: yo</p><p>Anna: bye</p>").unwrap();
    };
    assert_eq!(h.after(add), ["Polite Ben: yo Anna: bye"]);
    // A status is atomic: all of it, with its label.
    assert_eq!(h.text("n", "3"), ["Polite Cart 3 items"]);
    // Another region says only what changed.
    assert_eq!(h.text("y", "why"), ["Polite why"]);
    // One edit, two regions, in the page's order.
    let both = |d: &mut Document| {
        let (n, x) = (d.element_by_id("n").unwrap(), d.element_by_id("x").unwrap());
        d.set_text(n, "4");
        d.set_text(x, "ex");
    };
    assert_eq!(h.after(both), ["Polite Cart 4 items", "Polite ex"]);
    // Text taken out says nothing, unless the region says it does.
    assert!(h.text("x", "").is_empty());
}

#[test]
fn a_live_region_that_comes_later_is_announced() {
    let mut h = Heard::new("<body><div id=toasts></div></body>");
    let toast = |d: &mut Document| {
        let at = d.element_by_id("toasts").unwrap();
        d.insert_html(at, None, "<div role=alert id=low>Low <b>fuel</b></div>")
            .unwrap();
    };
    assert_eq!(h.after(toast), ["Assertive Low fuel"]);
    let gone = |d: &mut Document| {
        let n = d.element_by_id("low").unwrap();
        d.remove(n).unwrap();
    };
    assert!(h.after(gone).is_empty());
}

#[test]
fn relevant_and_busy_choose_what_is_said_and_when() {
    let mut h = Heard::new(
        r#"<body><ul aria-live=polite aria-relevant="removals additions" id=who><li id=a>Anna</li><li id=b>Ben</li></ul>
        <div role=log id=log><p id=line>one</p></div></body>"#,
    );
    let leave = |d: &mut Document| {
        let n = d.element_by_id("a").unwrap();
        d.remove(n).unwrap();
    };
    assert_eq!(h.after(leave), ["Polite removed Anna"]);
    assert!(h.text("b", "Benny").is_empty());
    let busy = |on: Option<&'static str>| {
        move |d: &mut Document| {
            let n = d.element_by_id("log").unwrap();
            d.set_attr(n, "aria-busy", on);
        }
    };
    assert!(h.after(busy(Some("true"))).is_empty());
    assert!(h.text("line", "two").is_empty());
    assert!(h.text("line", "three").is_empty());
    assert_eq!(h.after(busy(None)), ["Polite three"]);
}

#[test]
fn what_isnt_displayed_isnt_in_the_tree() {
    let mut d = doc(r#"<style>.gone { display: none }</style><body><button id=a>A</button>
        <button style="display: none">B</button><div class=gone><button>C</button> text</div>
        <button hidden>D</button><p>E<span class=gone>F</span></p></body>"#);
    let tree = "- document\n  - button \"A\"\n  - paragraph\n    - text \"E\"\n";
    assert_eq!(d.access_tree(User::FIRST).snapshot(), tree);
    let a = d.element_by_id("a").unwrap();
    d.set_attr(a, "class", Some("gone"));
    d.update(viewport());
    assert!(!d.access_tree(User::FIRST).snapshot().contains('A'));
}

#[test]
fn the_revision_changes_with_the_tree() {
    let mut d = doc(
        r#"<body><button id=a aria-describedby=hint>A</button><p id=hint style="display: none">x</p>
        <input type=checkbox id=c aria-label=C style="appearance: none"></body>"#,
    );
    let (a, c, hint) = (
        d.element_by_id("a").unwrap(),
        d.element_by_id("c").unwrap(),
        d.element_by_id("hint").unwrap(),
    );
    let mut at = d.access_revision();
    let mut tree = d.access_tree(User::FIRST);
    d.update(viewport());
    assert_eq!(d.access_revision(), at);
    let edits: [&dyn Fn(&mut Document); 5] = [
        // Neither of these two draws anything again.
        &|d| assert!(d.set_attr(a, "aria-label", Some("B")).changed()),
        &|d| assert!(d.set_text(hint, "y").changed()),
        &|d| assert!(d.set_checked(c, true).changed()),
        &|d| assert!(d.set_indeterminate(c, true).changed()),
        &|d| assert!(d.focus(User::FIRST, Some(a), FocusFrom::Pointer).changed()),
    ];
    for (i, edit) in edits.iter().enumerate() {
        edit(&mut d);
        d.update(viewport());
        let now = d.access_tree(User::FIRST);
        assert!(!now.changes(&tree).is_empty(), "edit {i} changes the tree");
        assert_ne!(d.access_revision(), at, "edit {i}");
        (at, tree) = (d.access_revision(), now);
    }
    // Another document's never matches.
    assert_ne!(
        doc("<body></body>").access_revision(),
        doc("<body></body>").access_revision()
    );
}

#[test]
fn a_fields_text_is_its_lines_and_the_caret() {
    let mut d = doc(
        r#"<style>input, textarea { font-size: 16px } textarea { width: 200px; height: 100px }</style><body>
        <input id=f aria-label=Name value="Añn Lee"><input id=e aria-label=Empty placeholder="Hint">
        <input id=p type=password aria-label=Pin value="123">
        <textarea id=t aria-label=Notes>One two&#10;&#10;three&#10;</textarea><input id=c type=checkbox></body>"#,
    );
    let u = User::FIRST;
    let id = |d: &Document, s: &str| d.element_by_id(s).unwrap();
    let node = |d: &Document, s: &str| -> AccessNode { d.access_tree(u).get(id(d, s)).unwrap().clone() };
    let lines =
        |d: &Document, s: &str| -> Vec<String> { node(d, s).text.unwrap().lines.into_iter().map(|l| l.text).collect() };
    assert_eq!(lines(&d, "f"), ["Añn Lee"]);
    assert_eq!(lines(&d, "e"), [""], "a hint isn't its text");
    assert_eq!(lines(&d, "p"), ["•••"]);
    assert_eq!(lines(&d, "t"), ["One two\n", "\n", "three\n", ""]);
    assert_eq!(node(&d, "c").text, None);

    // Its characters are inside it, one after another.
    let name = node(&d, "f");
    let text = name.text.unwrap();
    assert_eq!(text.selection, None, "nobody edits it");
    let (line, field) = (&text.lines[0], name.bounds.unwrap());
    let drawn = line.bounds.unwrap();
    assert!(drawn.x > field.x && drawn.right() < field.right() && drawn.w > 20.0);
    assert_eq!(line.edges.len(), 8);
    assert!(line.edges.is_sorted_by(|a, b| a < b));
    assert_eq!((line.edges[0], line.edges[7]), (0.0, drawn.w));

    // Text read from the right is where it is, with no such order.
    let hebrew = doc(r#"<body><input id=f dir=rtl value="אבג"></body>"#);
    let line = &node(&hebrew, "f").text.unwrap().lines[0];
    assert!(line.edges.is_empty() && line.bounds.unwrap().w > 5.0);

    // The caret, where a user moves it.
    let (f, t) = (id(&d, "f"), id(&d, "t"));
    d.focus(u, Some(f), FocusFrom::Keyboard);
    d.key_down(u, Key::Home, Modifiers::NONE);
    let before = d.access_revision();
    d.key_down(u, Key::Right, Modifiers::NONE);
    d.key_down(u, Key::Right, Modifiers::NONE);
    d.update(viewport());
    assert_ne!(d.access_revision(), before);
    assert_eq!(node(&d, "f").text.unwrap().selection, Some([(0, 2); 2]));

    // And where a reader does, which gives the field the focus.
    let select = |d: &mut Document, n, to| d.access_action(u, n, AccessAction::Select(to));
    assert_eq!(select(&mut d, t, [(2, 1), (0, 4)]), KeyOutcome::Caret(t));
    assert_eq!(d.focused(u), Some(t));
    assert_eq!(node(&d, "t").text.unwrap().selection, Some([(2, 1), (0, 4)]));
    assert_eq!(d.selected_text(u), Some("two\n\nt"));
    assert_eq!(select(&mut d, t, [(3, 0); 2]), KeyOutcome::Caret(t));
    assert_eq!(node(&d, "t").text.unwrap().selection, Some([(3, 0); 2]));
    // There's no such place, and a check box has none.
    select(&mut d, t, [(9, 0); 2]);
    select(&mut d, t, [(0, 99); 2]);
    assert_eq!(node(&d, "t").text.unwrap().selection, Some([(3, 0); 2]));
    let c = id(&d, "c");
    assert_eq!(select(&mut d, c, [(0, 0); 2]), KeyOutcome::Ignored);
}

#[test]
fn nodes_have_their_language() {
    let mut d = doc(
        r#"<html lang="en"><body><p id=a>One <span lang=" pt-BR ">dois</span></p>
        <button id=b lang="fr">Trois</button><button id=c lang="">?</button></body></html>"#,
    );
    let language = |d: &Document, role, name: &str| {
        let t = d.access_tree(User::FIRST);
        t.find(role, name).unwrap().language.as_deref().map(str::to_owned)
    };
    let said = |s: &str| Some(s.to_owned());
    assert_eq!(d.access_tree(User::FIRST).root().language.as_deref(), Some("en"));
    assert_eq!(language(&d, Role::StaticText, "One"), said("en"));
    assert_eq!(language(&d, Role::StaticText, "dois"), said("pt-BR"));
    assert_eq!(language(&d, Role::Button, "Trois"), said("fr"));
    assert_eq!(language(&d, Role::Button, "?"), None, "it's said to be in none");
    // Another is a change, though nothing is drawn again for it.
    let (before, was) = (d.access_revision(), d.access_tree(User::FIRST));
    let b = d.element_by_id("b").unwrap();
    d.set_attr(b, "lang", Some("de"));
    d.update(viewport());
    assert_ne!(d.access_revision(), before);
    assert_eq!(language(&d, Role::Button, "Trois"), said("de"));
    assert_eq!(d.access_tree(User::FIRST).changes(&was).changed, [b]);
    assert_eq!(
        doc("<body><p>One</p></body>").access_tree(User::FIRST).root().language,
        None
    );
}

/// What a node of a table says of its place, by its name.
fn places(d: &Document) -> Vec<(Role, String, TablePlace)> {
    let t = d.access_tree(User::FIRST);
    let owned = d.owned();
    t.iter()
        .filter_map(|n| Some((n.role, d.content_text(&owned, n.node, 0, false), n.table?)))
        .filter(|n| n.0 != Role::Row)
        .collect()
}

fn cell(row: u32, column: u32, rows: u32, columns: u32) -> TablePlace {
    TablePlace::Cell {
        row,
        column,
        rows,
        columns,
    }
}

#[test]
fn a_tables_cells_say_where_they_are() {
    let d = doc("<body><table><caption>Runs</caption>
        <thead><tr><td></td><th>Mon</th><th>Tue</th></tr></thead>
        <tbody>
        <tr><th>Ann</th><td rowspan=5>a</td><td>b</td></tr>
        <tr><th>Bob</th><td style='visibility: hidden'>c</td><td>d</td></tr>
        <tr style='display: none'><td>no</td></tr>
        </tbody>
        <tfoot><tr><th scope=row colspan=2>All</th><td>e</td></tr></tfoot>
        </table></body>");
    let got = places(&d);
    let got: Vec<_> = got.iter().map(|(r, n, p)| (*r, n.as_str(), *p)).collect();
    use Role::{Cell, ColumnHeader, RowHeader};
    assert_eq!(got[0].0, Role::Table);
    assert_eq!(
        got[0].2,
        TablePlace::Table {
            rows: Some(4),
            columns: Some(4)
        }
    );
    assert_eq!(
        got[1..],
        [
            (Cell, "", cell(1, 1, 1, 1)),
            (ColumnHeader, "Mon", cell(1, 2, 1, 1)),
            (ColumnHeader, "Tue", cell(1, 3, 1, 1)),
            (RowHeader, "Ann", cell(2, 1, 1, 1)),
            (Cell, "a", cell(2, 2, 2, 1)),
            (Cell, "b", cell(2, 3, 1, 1)),
            (RowHeader, "Bob", cell(3, 1, 1, 1)),
            (Cell, "d", cell(3, 4, 1, 1)),
            (RowHeader, "All", cell(4, 1, 1, 2)),
            (Cell, "e", cell(4, 3, 1, 1)),
        ]
    );
    let t = d.access_tree(User::FIRST);
    assert!(t.find(Role::Table, "Runs").is_some());
}

#[test]
fn aria_grids_say_where_their_cells_are() {
    let d = doc(
        r#"<body><div role="grid" aria-label="Log" aria-rowcount="-1" aria-colcount="9">
        <div role="row" aria-rowindex="41" aria-colindex="3"><div role="gridcell">a</div><div role="gridcell" aria-colspan="2">b</div></div>
        <div role="row"><span role="gridcell">c</span><span><i role="gridcell" aria-colindex="8">d</i></span></div>
        </div></body>"#,
    );
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
    let got: Vec<_> = places(&d).into_iter().map(|p| p.2).collect();
    assert_eq!(
        got,
        [
            TablePlace::Table {
                rows: None,
                columns: Some(9)
            },
            cell(41, 3, 1, 1),
            cell(41, 4, 1, 2),
            cell(42, 1, 1, 1),
            cell(42, 8, 1, 1),
        ]
    );
}

#[test]
fn rows_that_a_table_owns_are_its_own() {
    let d = doc(
        r#"<body><div role=table aria-label=Runs aria-owns=more><div role=row><i role=cell>a</i></div></div>
        <div role=row id=more><i role=cell>b</i></div></body>"#,
    );
    let got: Vec<_> = places(&d).into_iter().map(|p| p.2).collect();
    let all = TablePlace::Table {
        rows: Some(2),
        columns: Some(1),
    };
    assert_eq!(got, [all, cell(1, 1, 1, 1), cell(2, 1, 1, 1)]);
}

#[test]
fn a_table_for_layout_alone_is_only_its_content() {
    let d = doc(r#"<body><table role="presentation"><tr><td>Left</td><td>
        <table><tr><td>In</td></tr></table></td></tr></table></body>"#);
    assert_eq!(
        d.access_tree(User::FIRST).snapshot(),
        "- document\n  - text \"Left\"\n  - table\n    - row \"In\"\n      - cell \"In\"\n"
    );
}

#[test]
fn what_has_no_box_is_not_in_the_tree() {
    let d = doc("<body><button hidden>Go</button><p style='display: none'>gone</p><p>here</p></body>");
    assert_eq!(
        d.access_tree(User::FIRST).snapshot(),
        "- document\n  - paragraph\n    - text \"here\"\n"
    );
}

#[test]
fn a_label_with_several_fields_names_each() {
    let d = doc("<body><label>Size <input id=w value=3> by <input id=h value=4></label></body>");
    let tree = d.access_tree(User::FIRST);
    let name = |id: &str| tree.get(d.element_by_id(id).unwrap()).unwrap().name.clone();
    // Another field in the label is its value, as in any name.
    assert_eq!((name("w"), name("h")), ("Size by 4".into(), "Size 3 by".into()));

    // Labels that hold each other's field.
    let d = doc(
        "<body><label for=a>A <button id=b>b</button></label><label for=b>B <button id=a>a</button></label></body>",
    );
    let tree = d.access_tree(User::FIRST);
    let name = |id: &str| tree.get(d.element_by_id(id).unwrap()).unwrap().name.clone();
    assert_eq!((name("a"), name("b")), ("A b".into(), "B a".into()));

    // Many in one take work by how many there are, not by that for each of the levels names are followed for.
    let many = "<fieldset><legend><button>x</button></legend></fieldset>".repeat(60);
    let d = doc(&format!("<body><label>{many}</label></body>"));
    assert_eq!(d.access_tree(User::FIRST).with_role(Role::Button).count(), 60);
}

#[test]
fn owning_ends_before_the_tree_is_too_deep() {
    let depth = |d: &Document| {
        let tree = d.access_tree(User::FIRST);
        let up = |n: &AccessNode| std::iter::successors(n.parent, |&p| tree.get(p).unwrap().parent).count();
        (tree.len(), tree.iter().map(up).max().unwrap())
    };
    let p = |i: usize, owns: usize| format!("<p id=a{i} aria-owns=a{owns}>x</p>");
    // Each owns the next, and each the one before.
    let down: String = (0..3000).map(|i| p(i, i + 1)).collect();
    let up: String = (1..3000).map(|i| p(i, i - 1)).collect();
    // What's owned is deep itself.
    let tall: String = (0..100)
        .map(|i| {
            format!(
                "<ul id=a{i} aria-owns=a{}><li>{}{}</li></ul>",
                i + 1,
                "<ul><li>".repeat(9),
                "</li></ul>".repeat(9)
            )
        })
        .collect();
    for (html, nodes) in [(down, 6001), (up, 5999), (tall, 2001)] {
        let (len, deep) = depth(&doc(&format!("<body>{html}</body>")));
        assert_eq!(len, nodes);
        assert!((60..=130).contains(&deep), "{deep}");
    }
}

#[test]
fn a_hidden_label_that_goes_changes_the_revision() {
    let mut d = doc("<body><button id=b aria-labelledby=h>x</button><p id=h hidden>Hidden label</p></body>");
    let name = |d: &Document| {
        d.access_tree(User::FIRST)
            .with_role(Role::Button)
            .next()
            .unwrap()
            .name
            .clone()
    };
    let (h, first) = (d.element_by_id("h").unwrap(), d.access_revision());
    d.insert_html(h, None, " more").unwrap();
    d.update(viewport());
    assert_eq!(name(&d), "Hidden label more");
    let second = d.access_revision();
    assert_ne!(first, second);
    d.remove(h).unwrap();
    d.update(viewport());
    assert_eq!(name(&d), "x");
    assert_ne!(second, d.access_revision());
}

#[test]
fn every_live_setting_is_in_the_list_of_them() {
    for live in Live::ALL {
        // A new one goes in `Live::ALL` too, which the C API's and the engines' tests go by.
        let place = match live {
            Live::Off => 0,
            Live::Polite => 1,
            Live::Assertive => 2,
        };
        assert_eq!(Live::ALL[place], *live);
    }
    assert_eq!(Live::ALL.len(), 3);
}
