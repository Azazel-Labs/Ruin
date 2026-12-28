//! The accessibility tree as elements for a browser's page: how a screen reader reads a Ruin page that's drawn into a
//! `<canvas>`, which to it is a picture.
//!
//! An [`AccessMirror`] says, as JSON, which elements to make and what changed in them since, and the script
//! [`AccessMirror::SCRIPT`] keeps them in the page: a layer over the canvas, unseen, with an element where Ruin draws
//! each thing. The browser hands them to the screen reader as it does its own page's, live regions with them. What the
//! reader asks (a click, the focus) comes back from the script for [`Document::access_action`].

use std::fmt::Write as _;

use crate::document::{
    AccessNode, AccessRevision, AccessStates, AccessTree, Actions, Document, Live, Relevant, Role, TablePlace, Toggled,
    User,
};
use crate::dom::NodeId;

use super::format_number;
use super::name::{collapse, push_words};

/// Keeps a browser's elements as the page's accessibility tree is: see the module's description on
/// [`AccessMirror::SCRIPT`].
#[derive(Debug, Default)]
pub struct AccessMirror {
    sent: Option<(AccessTree, AccessRevision)>,
}

impl AccessMirror {
    /// The browser's side, a JavaScript module: `new AccessMirror(layer, act)` keeps elements in `layer`, an element
    /// laid over the canvas, by each of [`AccessMirror::update`]'s changes given to its `apply`, and calls
    /// `act(node, action, value)` for what the screen reader asks.
    pub const SCRIPT: &'static str = include_str!("mirror.js");

    /// The next update is of the whole page: what it's for has no elements yet.
    pub fn reset(&mut self) {
        self.sent = None;
    }

    /// Whether [`AccessMirror::update`] has something to look at.
    pub fn is_stale(&self, doc: &Document) -> bool {
        self.sent.as_ref().is_none_or(|(_, at)| *at != doc.access_revision())
    }

    /// Whether `user`'s focus is elsewhere than in the last update: a screen reader is waiting for that one.
    pub fn focus_moved(&self, doc: &Document, user: User) -> bool {
        let sent = self.sent.as_ref().and_then(|(t, _)| t.focus());
        doc.focused(user) != sent
    }

    /// What changed since the last update for `user`, as JSON for the script's `apply`; `None` when nothing it shows
    /// did. The first is the whole page.
    ///
    /// It's `{"full":bool,"focus":id,"removed":[id…],"nodes":[…]}`, ids being strings. Each node, after the one it's
    /// in, has its `id`, the ids `in` it, its place `at` (`[x,y,width,height]`, from its nearest parent that has one,
    /// or null), its `role` (or null), the `text` in it (or null), its other attributes `attrs`, whether it takes a
    /// `click`, and whether it's a text `field`.
    pub fn update(&mut self, doc: &Document, user: User) -> Option<String> {
        if !self.is_stale(doc) {
            return None;
        }
        let revision = doc.access_revision();
        let tree = doc.access_tree(user).selects_apart(doc);
        // Another page's nodes have the same ids, and are none of the same things.
        let before = self.sent.take().filter(|(_, at)| at.same_document(revision));
        let before = before.as_ref().map(|(t, _)| t);
        let mut nodes = String::new();
        let (mut old, mut new) = (String::new(), String::new());
        for n in tree.iter() {
            let origin = place(&tree, n);
            new.clear();
            if let Some(before) = before
                && let Some(was) = before.get(n.node)
            {
                let origin_was = place(before, was);
                if was == n && origin_was == origin && !goes_by_others(before, &tree, n) {
                    continue;
                }
                old.clear();
                write_node(&mut old, before, was, origin_was);
                write_node(&mut new, &tree, n, origin);
                if old == new {
                    continue;
                }
            } else {
                write_node(&mut new, &tree, n, origin);
            }
            if !nodes.is_empty() {
                nodes.push(',');
            }
            nodes.push_str(&new);
        }
        let mut removed = String::new();
        for n in before
            .iter()
            .flat_map(|t| t.iter())
            .filter(|n| tree.get(n.node).is_none())
        {
            let _ = write!(
                removed,
                "{}\"{}\"",
                if removed.is_empty() { "" } else { "," },
                n.node.to_bits()
            );
        }
        let moved = before.is_none_or(|t| t.focus() != tree.focus());
        let out = (moved || !nodes.is_empty() || !removed.is_empty()).then(|| {
            let focus = tree
                .focus()
                .map_or_else(|| "null".into(), |n| format!("\"{}\"", n.to_bits()));
            let full = before.is_none();
            format!("{{\"full\":{full},\"focus\":{focus},\"removed\":[{removed}],\"nodes\":[{nodes}]}}")
        });
        self.sent = Some((tree, revision));
        out
    }
}

/// Whether what's written of `n`, the same in both trees, may differ by what's around it, in it or named by it.
fn goes_by_others(before: &AccessTree, tree: &AccessTree, n: &AccessNode) -> bool {
    let around = |t: &AccessTree| n.parent.and_then(|p| t.get(p)).and_then(|p| p.language.clone());
    let there = |id: &NodeId| before.get(*id).is_some() != tree.get(*id).is_some();
    (n.role.named_by_content() && !n.children.is_empty())
        || n.controls.iter().chain(&n.active_descendant).any(there)
        || around(before) != around(tree)
}

/// Where `n` is, from its nearest parent that's drawn; `None` when it isn't drawn itself.
fn place(tree: &AccessTree, n: &AccessNode) -> Option<[f32; 4]> {
    let b = n.bounds?;
    let up = std::iter::successors(n.parent, |&p| tree.get(p).and_then(|p| p.parent))
        .find_map(|p| tree.get(p).and_then(|p| p.bounds))
        .unwrap_or_default();
    // A tenth of a pixel is less than anyone points at, and keeps what moves a little from being sent.
    let tenth = |v: f32| (v * 10.0).round() / 10.0;
    Some([tenth(b.x - up.x), tenth(b.y - up.y), tenth(b.w), tenth(b.h)])
}

/// The role an element of the mirror has: ARIA's, or none for what ARIA has no role for.
fn role(n: &AccessNode) -> Option<&'static str> {
    match n.role {
        Role::StaticText | Role::Label => None,
        // ARIA lets nothing name a `generic`.
        Role::Generic if n.name.is_empty() && !n.states.contains(AccessStates::FOCUSABLE) => None,
        Role::Generic => Some("group"),
        Role::Canvas => (!n.name.is_empty()).then_some("img"),
        r => Some(r.name()),
    }
}

/// How a node says its name: as text in it, as `aria-label`, or not at all, when what's in it says it.
enum Says {
    Text,
    Label,
    Content,
}

fn says(tree: &AccessTree, n: &AccessNode) -> Says {
    let labelled = matches!(n.role, Role::CheckBox | Role::Switch | Role::RadioButton);
    if n.children.is_empty() {
        return match n.role {
            r if r.named_by_content() && !labelled => Says::Text,
            _ => Says::Label,
        };
    }
    // ARIA has no name for these but what's in them.
    if matches!(
        n.role,
        Role::StaticText | Role::Label | Role::Paragraph | Role::Code | Role::Emphasis | Role::Strong | Role::Term
    ) {
        return Says::Content;
    }
    if n.role.named_by_content() {
        let mut content = String::new();
        add_content(tree, n, &mut content);
        if content == collapse(&n.name) {
            return Says::Content;
        }
    }
    Says::Label
}

fn add_content(tree: &AccessTree, n: &AccessNode, out: &mut String) {
    for c in n.children.iter().filter_map(|&c| tree.get(c)) {
        if c.children.is_empty() {
            push_words(out, &c.name);
        } else {
            add_content(tree, c, out);
        }
    }
}

fn write_node(out: &mut String, tree: &AccessTree, n: &AccessNode, at: Option<[f32; 4]>) {
    let _ = write!(out, "{{\"id\":\"{}\",\"in\":[", n.node.to_bits());
    for (i, c) in n.children.iter().enumerate() {
        let _ = write!(out, "{}\"{}\"", if i > 0 { "," } else { "" }, c.to_bits());
    }
    out.push_str("],\"at\":");
    match at {
        Some([x, y, w, h]) => {
            let _ = write!(out, "[{x},{y},{w},{h}]");
        }
        None => out.push_str("null"),
    }
    let role = role(n);
    let _ = match role {
        Some(r) => write!(out, ",\"role\":\"{r}\""),
        None => write!(out, ",\"role\":null"),
    };
    let field = n.role.is_text_input() || n.role == Role::SpinButton;
    let says = says(tree, n);
    // A field has its value in it, and a closed select its choice, as a custom one does.
    let text = match says {
        Says::Text => Some(n.name.as_str()),
        _ if field || (n.role == Role::ComboBox && n.children.is_empty()) => n.value.as_deref(),
        _ => None,
    };
    out.push_str(",\"text\":");
    match text {
        Some(t) => write_string(out, t),
        None => out.push_str("null"),
    }
    let _ = write!(
        out,
        ",\"click\":{},\"field\":{field},\"attrs\":{{",
        n.actions.contains(Actions::CLICK)
    );
    let mut attrs = Attrs { out, first: true };
    if matches!(says, Says::Label) {
        attrs.text("aria-label", &n.name);
    }
    write_attrs(&mut attrs, tree, n, field);
    out.push_str("}}");
}

/// Writes attributes into a JSON object.
struct Attrs<'a> {
    out: &'a mut String,
    first: bool,
}

impl Attrs<'_> {
    /// `name` as `value`, unless that's empty.
    fn text(&mut self, name: &str, value: &str) {
        if !value.is_empty() {
            self.put(name, value);
        }
    }

    /// `name` as `value`, whatever that is.
    fn put(&mut self, name: &str, value: &str) {
        let _ = write!(self.out, "{}\"{name}\":", if self.first { "" } else { "," });
        self.first = false;
        write_string(self.out, value);
    }

    fn maybe(&mut self, name: &str, value: Option<&str>) {
        self.text(name, value.unwrap_or(""));
    }

    fn flag(&mut self, name: &str, on: bool) {
        self.maybe(name, on.then_some("true"));
    }

    fn truth(&mut self, name: &str, value: Option<bool>) {
        self.maybe(name, value.map(|v| if v { "true" } else { "false" }));
    }

    fn toggled(&mut self, name: &str, value: Option<Toggled>) {
        self.maybe(
            name,
            value.map(|v| match v {
                Toggled::False => "false",
                Toggled::True => "true",
                Toggled::Mixed => "mixed",
            }),
        );
    }

    fn number(&mut self, name: &str, value: Option<f64>) {
        if let Some(v) = value {
            self.text(name, &format_number(v));
        }
    }

    /// The nodes `ids` as the script names their elements: its own prefix goes before each number.
    fn ids(&mut self, name: &str, tree: &AccessTree, ids: impl IntoIterator<Item = NodeId>) {
        let mut list = String::new();
        for id in ids.into_iter().filter(|&n| tree.get(n).is_some()) {
            let _ = write!(list, "{}{}", if list.is_empty() { "" } else { " " }, id.to_bits());
        }
        self.text(name, &list);
    }
}

fn write_attrs(attrs: &mut Attrs<'_>, tree: &AccessTree, n: &AccessNode, field: bool) {
    attrs.text("aria-description", &n.description);
    attrs.maybe("aria-roledescription", n.role_description.as_deref());
    // A browser has it from what's around it, too: what isn't there says that nothing tells.
    let around = n.parent.and_then(|p| tree.get(p)).map(|p| &p.language);
    if around.map_or(n.language.is_some(), |l| *l != n.language) {
        attrs.put("lang", n.language.as_deref().unwrap_or(""));
    }
    attrs.maybe("aria-keyshortcuts", n.key_shortcuts.as_deref());
    attrs.maybe("aria-current", n.current.as_deref());
    attrs.maybe("aria-haspopup", n.has_popup.as_deref());
    attrs.maybe("aria-orientation", n.orientation.as_deref());
    if field {
        attrs.maybe("aria-placeholder", n.placeholder.as_deref());
        attrs.flag("aria-multiline", n.role == Role::MultilineTextInput);
    }
    if let Some(level) = n.level {
        attrs.text("aria-level", &level.to_string());
    }
    if let Some((at, of)) = n.position {
        attrs.text("aria-posinset", &at.to_string());
        attrs.text("aria-setsize", &of.to_string());
    }
    let mut place = |name: &str, n: i64| attrs.text(name, &n.to_string());
    match n.table {
        Some(TablePlace::Table { rows, columns }) => {
            // -1 is how ARIA says that nobody knows.
            for (name, count) in [("aria-rowcount", rows), ("aria-colcount", columns)] {
                place(name, count.map_or(-1, i64::from));
            }
        }
        Some(TablePlace::Row { row }) => place("aria-rowindex", row.into()),
        Some(TablePlace::Cell {
            row,
            column,
            rows,
            columns,
        }) => {
            place("aria-rowindex", row.into());
            place("aria-colindex", column.into());
            for (name, span) in [("aria-rowspan", rows), ("aria-colspan", columns)] {
                if span > 1 {
                    place(name, span.into());
                }
            }
        }
        None => {}
    }
    if let Some(r) = n.range {
        attrs.number("aria-valuenow", Some(r.value));
        attrs.number("aria-valuemin", r.min);
        attrs.number("aria-valuemax", r.max);
        if let Some(v) = &n.value
            && *v != format_number(r.value)
        {
            attrs.text("aria-valuetext", v);
        }
    }
    attrs.toggled("aria-checked", n.checked);
    attrs.toggled("aria-pressed", n.pressed);
    attrs.truth("aria-expanded", n.expanded);
    attrs.truth("aria-selected", n.selected);
    let s = |f: AccessStates| n.states.contains(f);
    attrs.flag("aria-disabled", s(AccessStates::DISABLED));
    attrs.flag("aria-required", s(AccessStates::REQUIRED));
    attrs.flag("aria-invalid", s(AccessStates::INVALID));
    attrs.flag("aria-readonly", s(AccessStates::READ_ONLY));
    attrs.flag("aria-multiselectable", s(AccessStates::MULTISELECTABLE));
    attrs.flag("aria-modal", s(AccessStates::MODAL));
    attrs.flag("aria-busy", s(AccessStates::BUSY));
    // A stop of the browser's own too. Ruin has the Tabs pressed on its page, but a reader's cursor takes the browser's
    // focus away as it reads, and the next Tab goes on from there.
    attrs.maybe("tabindex", s(AccessStates::FOCUSABLE).then_some("0"));
    attrs.maybe(
        "aria-live",
        n.live.map(|l| match l {
            Live::Off => "off",
            Live::Polite => "polite",
            Live::Assertive => "assertive",
        }),
    );
    attrs.truth("aria-atomic", n.atomic);
    if let Some(r) = n.relevant {
        let mut list = String::new();
        for (f, name) in [
            (Relevant::ADDITIONS, "additions"),
            (Relevant::REMOVALS, "removals"),
            (Relevant::TEXT, "text"),
        ] {
            if r.contains(f) {
                push_words(&mut list, name);
            }
        }
        attrs.text("aria-relevant", &list);
    }
    attrs.ids("aria-controls", tree, n.controls.iter().copied());
    attrs.ids("aria-activedescendant", tree, n.active_descendant);
}

/// `s` as a JSON string.
fn write_string(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if c < ' ' => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::{AccessAction, Viewport};

    const SIZE: Viewport = Viewport {
        width: 400.0,
        height: 300.0,
        auto_height: false,
    };

    fn doc(html: &str) -> Document {
        let mut d = Document::from_html("t.html", html);
        d.update(SIZE);
        d
    }

    /// The node for element `id` in an update.
    fn node<'a>(d: &Document, update: &'a str, id: &str) -> Option<&'a str> {
        let at = update.find(&format!("{{\"id\":\"{}\"", d.element_by_id(id).unwrap().to_bits()))?;
        let end = update[at..].find("}}").unwrap();
        Some(&update[at..at + end + 2])
    }

    #[test]
    fn elements_have_the_page_s_roles_names_and_states() {
        let d = doc(
            r#"<title>Set "up"</title><body style="margin:0"><h2 id=h>Sound <b>on</b></h2>
            <div style="position:absolute;left:10px;top:100px;width:200px;height:50px" role=group aria-label=Levels id=g>
            <input type=range id=v aria-label=Volume min=0 max=10 value=4 aria-valuetext="four"
                style="position:absolute;left:5px;top:7px;width:100px;height:20px;margin:0"></div>
            <button id=b disabled aria-controls="g nothing">Save</button>
            <input type=checkbox id=c aria-label=Mute checked>
            <input id=t aria-label=Name value="A\b" placeholder="Yours"><p role=status id=s>Idle</p>
            <span id=plain>x</span></body>"#,
        );
        let json = AccessMirror::default().update(&d, User::FIRST).unwrap();
        assert!(json.starts_with(r#"{"full":true,"focus":null,"removed":[],"nodes":[{"id":""#));
        assert!(json.contains(
            r#""role":"document","text":null,"click":false,"field":false,"attrs":{"aria-label":"Set \"up\""}"#
        ));
        let n = |id| node(&d, &json, id).unwrap();
        // What's in a heading says its name.
        assert!(
            n("h").ends_with(r#""role":"heading","text":null,"click":false,"field":false,"attrs":{"aria-level":"2"}}"#)
        );
        // A place is from what it's in.
        assert!(n("g").contains(r#""at":[10,100,200,50]"#), "{}", n("g"));
        assert!(n("v").contains(r#""at":[5,7,100,20]"#), "{}", n("v"));
        assert!(n("v").contains(
            r#""attrs":{"aria-label":"Volume","aria-valuenow":"4","aria-valuemin":"0","aria-valuemax":"10","aria-valuetext":"four","tabindex":"0"}"#
        ), "{}", n("v"));
        let g = d.element_by_id("g").unwrap().to_bits();
        assert!(n("b").ends_with(&format!(
            r#""role":"button","text":"Save","click":false,"field":false,"attrs":{{"aria-disabled":"true","aria-controls":"{g}"}}}}"#
        )), "{}", n("b"));
        assert!(n("c").contains(r#""click":true"#) && n("c").contains(r#""aria-label":"Mute","aria-checked":"true""#));
        assert!(n("t").contains(r#""role":"textbox","text":"A\\b","click":false,"field":true"#));
        assert!(n("t").contains(r#""aria-placeholder":"Yours""#));
        assert!(n("s").contains(r#""aria-live":"polite","aria-atomic":"true""#));
        assert!(node(&d, &json, "plain").is_none(), "a span is only its text");
    }

    #[test]
    fn a_select_is_its_value_and_a_list_while_its_open() {
        let mut d = doc(
            "<body><label>Size <select id=s><option id=a>Small<option id=b selected>Large</select></label><p id=p>x</p></body>",
        );
        let mut m = AccessMirror::default();
        let json = m.update(&d, User::FIRST).unwrap();
        let select = node(&d, &json, "s").unwrap();
        assert!(select.contains(r#""in":[]"#) && select.contains(r#""role":"combobox","text":"Large""#));
        assert!(node(&d, &json, "a").is_none(), "a closed one's options aren't read");

        let [s, a, b] = ["s", "a", "b"].map(|id| d.element_by_id(id).unwrap());
        d.access_action(User::FIRST, s, AccessAction::Expand);
        d.update(SIZE);
        let json = m.update(&d, User::FIRST).unwrap();
        let list = d.picker_of(s).unwrap().to_bits();
        let select = node(&d, &json, "s").unwrap();
        assert!(select.contains(&format!(
            r#""aria-controls":"{list}","aria-activedescendant":"{}""#,
            b.to_bits()
        )));
        assert!(json.contains(&format!(
            r#"{{"id":"{list}","in":["{}","{}"],"#,
            a.to_bits(),
            b.to_bits()
        )));
        assert!(
            node(&d, &json, "a")
                .unwrap()
                .contains(r#""role":"option","text":"Small""#)
        );

        d.access_action(User::FIRST, a, AccessAction::Click);
        d.update(SIZE);
        let json = m.update(&d, User::FIRST).unwrap();
        assert!(node(&d, &json, "s").unwrap().contains(r#""text":"Small""#));
        assert!(json.contains(&format!(r#""{list}""#)) && json.contains(r#""removed":[""#));
    }

    #[test]
    fn only_what_changed_is_sent() {
        let mut d = doc(
            r#"<body><div id=list style="height:40px;overflow:auto;position:relative">
            <div role=group aria-label=One id=a><button id=x>X</button></div>
            <div role=group aria-label=Two id=b style="height:200px"><button id=y>Y</button></div></div>
            <button id=z>Z</button></body>"#,
        );
        let mut m = AccessMirror::default();
        assert!(m.is_stale(&d));
        m.update(&d, User::FIRST).unwrap();
        d.update(SIZE);
        assert!(!m.is_stale(&d) && m.update(&d, User::FIRST).is_none());
        let id = |d: &Document, id: &str| d.element_by_id(id).unwrap();
        // A new color draws again, and changes nothing here.
        let z = id(&d, "z");
        d.set_attr(z, "style", Some("color: red"));
        d.update(SIZE);
        assert!(m.is_stale(&d) && m.update(&d, User::FIRST).is_none());
        // Scrolled: the groups moved, and what's in them moved with them.
        let list = id(&d, "list");
        d.scroll_to(list, (0.0, 15.0));
        d.update(SIZE);
        let json = m.update(&d, User::FIRST).unwrap();
        assert!(node(&d, &json, "a").is_some() && node(&d, &json, "b").is_some());
        assert!(node(&d, &json, "x").is_none() && node(&d, &json, "z").is_none());
        // The focus, and what goes.
        assert!(!m.focus_moved(&d, User::FIRST));
        d.focus(User::FIRST, Some(z), crate::document::FocusFrom::Keyboard);
        assert!(m.focus_moved(&d, User::FIRST));
        let y = id(&d, "y");
        d.remove(y).unwrap();
        d.update(SIZE);
        let json = m.update(&d, User::FIRST).unwrap();
        let start = format!(
            r#"{{"full":false,"focus":"{}","removed":["{}"],"nodes":["#,
            z.to_bits(),
            y.to_bits()
        );
        assert!(json.starts_with(&start), "{json}");
        assert!(node(&d, &json, "b").unwrap().contains(r#""in":[]"#));
        assert!(!m.focus_moved(&d, User::FIRST));
        // Another page is whole again.
        let other = doc("<body>Hello</body>");
        assert!(m.update(&other, User::FIRST).unwrap().starts_with(r#"{"full":true"#));
    }

    #[test]
    fn a_tables_parts_say_where_they_are() {
        let d = doc(
            "<body><table id=t><tr id=r><th id=h colspan=2>Runs</th></tr><tr><td>1</td><td id=c>2</td></tr></table>
            <div role=grid id=g aria-rowcount=-1><div role=row><div role=gridcell>a</div></div></div></body>",
        );
        let json = AccessMirror::default().update(&d, User::FIRST).unwrap();
        for (id, attrs) in [
            ("t", r#""aria-rowcount":"2","aria-colcount":"2""#),
            ("r", r#""aria-rowindex":"1""#),
            ("h", r#""aria-rowindex":"1","aria-colindex":"1","aria-colspan":"2""#),
            ("c", r#""aria-rowindex":"2","aria-colindex":"2"}"#),
            ("g", r#""aria-rowcount":"-1","aria-colcount":"1""#),
        ] {
            let n = node(&d, &json, id).unwrap();
            assert!(n.contains(attrs), "{id}: {n}");
        }
    }

    #[test]
    fn a_language_is_said_where_it_changes() {
        let mut d = doc(
            "<html lang=en><body><h1 id=h>One</h1><div role=group aria-label=Deux lang=fr id=g><button id=b>Trois</button>
            <button id=u lang=''>?</button></div></body></html>",
        );
        let mut mirror = AccessMirror::default();
        let json = mirror.update(&d, User::FIRST).unwrap();
        assert_eq!(json.matches("\"lang\":").count(), 3);
        assert!(json.contains(r#""role":"document","text":null,"click":false,"field":false,"attrs":{"lang":"en"}"#));
        assert!(node(&d, &json, "g").unwrap().contains(r#""lang":"fr""#));
        assert!(node(&d, &json, "u").unwrap().contains(r#""lang":"""#));
        // What's in the group has its language still, and isn't sent.
        let g = d.element_by_id("g").unwrap();
        d.set_attr(g, "lang", Some("de"));
        let json = mirror.update(&d, User::FIRST).unwrap();
        assert!(node(&d, &json, "g").unwrap().contains(r#""lang":"de""#));
        assert_eq!(node(&d, &json, "b"), None);
        // One that said the same as what was around it says it once that differs.
        let b = d.element_by_id("b").unwrap();
        d.set_attr(b, "lang", Some("de"));
        assert_eq!(mirror.update(&d, User::FIRST), None);
        d.set_attr(g, "lang", Some("es"));
        let json = mirror.update(&d, User::FIRST).unwrap();
        assert!(node(&d, &json, "b").unwrap().contains(r#""lang":"de""#));
    }

    #[test]
    fn what_goes_by_others_is_sent_as_they_change() {
        let mut d = doc(
            "<body><button id=b aria-controls=c>B</button><h2 id=h>One <a href=x id=a>two</a></h2>\
            <p id=x>t</p></body>",
        );
        let mut mirror = AccessMirror::default();
        mirror.update(&d, User::FIRST).unwrap();
        let x = d.element_by_id("x").unwrap();
        d.insert_html(x, None, "<span role=group aria-label=C id=c>c</span>")
            .unwrap();
        d.update(SIZE);
        let json = mirror.update(&d, User::FIRST).unwrap();
        assert!(node(&d, &json, "b").unwrap().contains("aria-controls"), "{json}");
        // The heading's own name stays, and what's in it no longer says it.
        let (h, a) = (d.element_by_id("h").unwrap(), d.element_by_id("a").unwrap());
        d.set_attr(h, "aria-label", Some("One two"));
        mirror.update(&d, User::FIRST);
        d.set_text(a, "three");
        d.update(SIZE);
        let json = mirror.update(&d, User::FIRST).unwrap();
        assert!(
            node(&d, &json, "h").unwrap().contains(r#""aria-label":"One two""#),
            "{json}"
        );
    }
}
