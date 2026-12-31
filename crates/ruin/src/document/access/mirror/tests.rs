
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
    assert!(
        json.contains(
            r#""role":"document","text":null,"click":false,"field":false,"attrs":{"aria-label":"Set \"up\""}"#
        )
    );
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
