use crate::document::{AccessAction, Document, EventKind, KeyOutcome, Role, TablePlace, Toggled, User, Viewport};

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
    assert_eq!(alert.live, Some(crate::document::Live::Assertive));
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
    assert_eq!(
        d.access_tree(User::FIRST)
            .find(Role::ComboBox, "Mode")
            .unwrap()
            .expanded,
        Some(true)
    );
}

/// What a node of a table says of its place, by its name.
fn places(d: &Document) -> Vec<(Role, String, TablePlace)> {
    let t = d.access_tree(User::FIRST);
    t.iter()
        .filter_map(|n| Some((n.role, d.content_text(n.node, 0, false), n.table?)))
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
