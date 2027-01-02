//! Both ends, compared: after each step the player's page has what the app's has, and draws the same.

use std::io::{Read, Write};
use std::net::TcpStream;

use super::host::plain;
use super::*;
use crate::document::{Button, Document, Input, KeyOutcome, Pointer, User, Viewport};
use crate::dom::{NodeId, NodeKind};

const VIEW: Viewport = Viewport {
    width: 320.0,
    height: 240.0,
    auto_height: false,
};

/// What an end has, for comparing: every element and text that goes, and what's set on it.
fn told(doc: &Document) -> String {
    fn node(doc: &Document, n: NodeId, depth: usize, out: &mut String) {
        for c in doc.tree().children(n) {
            match &doc.tree().node(c).kind {
                NodeKind::Text(t) => out.push_str(&format!("{:depth$}{t:?}\n", "")),
                NodeKind::Element(e) => {
                    let tag = doc.atoms().name(e.tag);
                    if !tag_goes(tag) || doc.attr(c, "data-cast") == Some("none") {
                        continue;
                    }
                    let mut attrs: Vec<String> = e
                        .attrs
                        .iter()
                        .map(|a| (doc.atoms().name(a.name), a.value.as_str()))
                        .filter(|(n, _)| !["class", source::STYLED_BY].contains(n) && attr_goes(n))
                        .map(|(n, v)| format!("{n}={v}"))
                        .collect();
                    attrs.sort();
                    let classes: Vec<&str> = e.classes.iter().map(|&c| doc.atoms().name(c)).collect();
                    out.push_str(&format!(
                        "{:depth$}{tag} {attrs:?} {classes:?} {:?} {:?} {:?} {:?}\n",
                        "",
                        doc.offset(c).filter(|o| *o != Default::default()),
                        thousandths(doc.scroll_offset(c)),
                        doc.checked(c),
                        doc.value(c),
                    ));
                    node(doc, c, depth + 1, out);
                }
                NodeKind::Document => {}
            }
        }
    }
    // Which is as near as it's written.
    fn thousandths((x, y): (f32, f32)) -> (f32, f32) {
        ((x * 1000.0).round(), (y * 1000.0).round())
    }
    let mut out = String::new();
    node(doc, doc.tree().root(), 0, &mut out);
    out
}

/// The app's page and a player of it, with every step written and read on the way.
struct Pair {
    app: Document,
    source: Source,
    screen: Document,
    player: Player,
}

impl Pair {
    fn new(html: &str) -> Pair {
        let mut pair = Pair {
            app: Document::from_html("app.html", html),
            source: Source::new(),
            screen: Document::new(),
            player: Player::new(),
        };
        pair.step().expect("the whole page");
        pair
    }

    fn step(&mut self) -> Option<Step> {
        self.app.update(VIEW);
        let step = self.source.step(&mut self.app);
        self.screen.set_time(self.app.time());
        if let Some(step) = &step {
            let read = Step::from_json(&step.to_json()).unwrap();
            assert_eq!(read.changes, step.changes);
            assert_eq!(self.player.play(&mut self.screen, &read), Ok(()), "{}", step.to_json());
        }
        self.screen.update(VIEW);
        step
    }

    fn compare(&mut self) {
        assert_eq!(told(&self.app), told(&self.screen));
        draws_the_same(&mut self.app, &mut self.screen);
    }

    fn id(&self, id: &str) -> NodeId {
        self.app.element_by_id(id).unwrap()
    }
}

fn pixels(doc: &mut Document) -> Vec<u8> {
    let frame = doc.current().expect("a frame").clone();
    doc.render(&frame, 1.0).pixels
}

fn draws_the_same(a: &mut Document, b: &mut Document) {
    let (a, b) = (pixels(a), pixels(b));
    // A list scrolled by part of a pixel is there to the thousandth of one, which is a shade of a letter's edge at most.
    let wrong = a.iter().zip(&b).filter(|(a, b)| a.abs_diff(**b) > 1).count();
    assert_eq!(wrong, 0, "bytes that differ, of {}", a.len());
}

/// The same numbers each time.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, below: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 33) as usize % below
    }
}

/// What's added above a list's view moves the view at the app's end alone, which tells the other where it is: that one
/// doesn't move it once more.
#[test]
fn what_is_added_above_a_view_moves_it_once() {
    let rows: String = (0..20).map(|i| format!("<p>Row {i}</p>")).collect();
    let mut pair = Pair::new(&format!(
        "<style>p {{ margin: 0; height: 20px }} #list {{ height: 60px; overflow: auto }}</style><div id=list>{rows}</div>"
    ));
    let list = pair.id("list");
    pair.app.scroll_to(list, (0.0, 45.0));
    for k in 0..6 {
        let first = pair.app.tree().children(list).next();
        pair.app.insert_html(list, first, "<p>New</p>").unwrap();
        pair.step();
        assert_eq!(pair.app.scroll_offset(list).1, 65.0 + 20.0 * k as f32);
        pair.compare();
    }
}

const PAGE: &str = r#"<html><head><title>Bar</title><style>
body { margin: 0; font-size: 12px; color: #222; background: #eee }
.a { background: #cde } .b { padding: 2px; border: 1px solid teal } .c { display: inline-block; opacity: 0.6 }
.list { height: 60px; overflow: auto; width: 120px }
.b::before { content: "* " } li { margin-left: 20px }
</style></head><body><div id="root"><div class="a">One</div><div class="b">Two <b>three</b></div>
<ul class="list"><li>x</li><li>y</li><li>z</li></ul><input value="Ada"><input type="checkbox"></div></body></html>"#;

/// Whatever the app does to its page, in whatever order, the other end has the same, and so does someone who comes in the
/// middle of it.
#[test]
fn both_ends_stay_the_same() {
    for seed in 1..=12 {
        let mut dice = Dice(seed * 7919);
        let mut pair = Pair::new(PAGE);
        let mut late: Option<(Document, Player)> = None;
        pair.compare();
        for round in 0..40 {
            for _ in 0..=dice.roll(6) {
                let doc = &mut pair.app;
                let root = doc.element_by_id("root").unwrap();
                let all: Vec<NodeId> = doc
                    .tree()
                    .descendants(root)
                    .filter(|&n| {
                        let inside = std::iter::once(n).chain(doc.tree().ancestors(n));
                        !inside
                            .into_iter()
                            .any(|a| doc.tag_name(a).is_some_and(|t| t.starts_with("ruin-")))
                    })
                    .collect();
                let elements: Vec<NodeId> = all
                    .iter()
                    .copied()
                    .filter(|&n| doc.tag_name(n).is_some_and(|t| !matches!(t, "input")))
                    .collect();
                let any = all[dice.roll(all.len())];
                let into = elements[dice.roll(elements.len())];
                let children: Vec<NodeId> = doc.tree().children(into).collect();
                let before = children.get(dice.roll(children.len() + 1)).copied();
                match dice.roll(13) {
                    0 | 1 => {
                        let tag = ["div", "span", "p", "ul"][dice.roll(4)];
                        let class = ["a", "b", "c", "list"][dice.roll(4)];
                        let made = doc.create_element(into, before, tag, &[("class", class)]).unwrap();
                        doc.create_text(made, None, &format!("new {round}")).unwrap();
                    }
                    2 => {
                        _ = doc.create_text(into, before, "text").unwrap();
                    }
                    3..=5 => _ = doc.move_node(any, into, before),
                    6 if any != root => doc.remove(any).unwrap(),
                    7 => _ = doc.set_class(into, ["a", "b", "c"][dice.roll(3)], dice.roll(2) == 0),
                    8 => {
                        let at = (dice.roll(20) as f32 - 10.0, dice.roll(80) as f32 / 8.0);
                        doc.set_translate(into, (dice.roll(3) > 0).then_some(at));
                    }
                    // A list without what stays here is shorter there, and scrolls less: one or the other.
                    9 if seed % 2 == 0 => _ = doc.scroll_to(into, (0.0, dice.roll(50) as f32)),
                    10 => {
                        doc.set_text(any, &format!("said {round}"));
                    }
                    11 if seed % 2 == 1 => {
                        let value = ["none", "part"][dice.roll(2)];
                        if into != root {
                            doc.set_attr(into, "data-cast", (dice.roll(2) == 0).then_some(value));
                        }
                    }
                    _ => {
                        let field = all.iter().find(|&&n| doc.is_text_field(n)).copied();
                        if let Some(field) = field {
                            doc.set_value(field, &format!("typed {round}"));
                        }
                        let check = all.iter().find(|&&n| doc.checked(n).is_some()).copied();
                        if let Some(check) = check {
                            doc.set_checked(check, dice.roll(2) == 0);
                        }
                    }
                }
            }
            let step = pair.step();
            assert_eq!(told(&pair.app), told(&pair.screen), "seed {seed}, round {round}");
            if let Some((doc, player)) = &mut late {
                if let Some(step) = &step {
                    player.play(doc, step).unwrap();
                }
                doc.update(VIEW);
                assert_eq!(told(&pair.app), told(doc), "seed {seed}, round {round}, late");
            }
            if round == 15 {
                let (mut doc, mut player) = (Document::new(), Player::new());
                player.play(&mut doc, &pair.source.whole(&pair.app)).unwrap();
                doc.update(VIEW);
                assert_eq!(told(&pair.app), told(&doc));
                late = Some((doc, player));
            }
        }
        // What stays here isn't drawn there: drawn the same without it.
        let kept: Vec<NodeId> = pair
            .app
            .tree()
            .descendants(pair.app.tree().root())
            .filter(|&n| pair.app.attr(n, "data-cast") == Some("none"))
            .collect();
        for n in kept {
            _ = pair.app.remove(n);
        }
        pair.step();
        pair.compare();
    }
}

#[test]
fn a_moved_row_is_one_change() {
    let mut pair = Pair::new("<body><ul id=l><li>1</li><li>2</li><li>3</li><li>4</li><li>5</li></ul></body>");
    let list = pair.id("l");
    let rows: Vec<NodeId> = pair.app.tree().children(list).collect();
    pair.app.move_node(rows[4], list, Some(rows[0])).unwrap();
    assert!(matches!(pair.step().unwrap().changes[..], [Change::Move { .. }]));
    pair.app.move_node(rows[4], list, None).unwrap();
    assert!(matches!(
        pair.step().unwrap().changes[..],
        [Change::Move { before: 0, .. }]
    ));
    pair.compare();
}

/// Someone who comes late sees the animations where everyone else does: started, waiting, paused, ended, and those of
/// `::before`.
#[test]
fn who_comes_late_has_the_animations_where_they_are() {
    let mut pair = Pair::new(
        r#"<head><style>
        body { margin: 0 } div { width: 20px; height: 10px; background: navy }
        @keyframes go { to { transform: translate(200px, 0) } }
        @keyframes fade { from { opacity: 0.1 } }
        #a { animation: go 3s linear infinite } #b { animation: go 1s 1.5s both, fade 2s infinite alternate }
        #c { animation: go 2s linear infinite; } #d { animation: fade 0.5s 1 } #c.p { animation-play-state: paused }
        #e::before { content: "e"; animation: go 1.7s ease-in infinite; display: block }
        </style></head><body><div id=a></div><div id=b></div><div id=c></div><div id=d></div><div id=e></div></body>"#,
    );
    pair.app.set_time(0.7);
    let c = pair.id("c");
    pair.app.set_class(c, "p", true);
    pair.step();
    pair.app.set_time(1.9);
    pair.step();
    let whole = Step::from_json(&pair.source.whole(&pair.app).to_json()).unwrap();
    let (mut late, mut player) = (Document::new(), Player::new());
    // Its clock is its own.
    late.set_time(100.0);
    player.play(&mut late, &whole).unwrap();
    late.update(VIEW);
    draws_the_same(&mut pair.app, &mut late);
    for t in [2.0, 2.7, 4.1] {
        pair.app.set_time(t);
        late.set_time(100.0 + t - 1.9);
        if let Some(step) = pair.step() {
            player.play(&mut late, &step).unwrap();
        }
        late.update(VIEW);
        draws_the_same(&mut pair.app, &mut late);
    }
    // One started again starts again there.
    let a = pair.id("a");
    pair.app.restart_animations(a);
    let step = pair.step().unwrap();
    assert!(matches!(step.changes[..], [Change::Restart { .. }]));
    pair.app.set_time(4.6);
    pair.step();
    draws_the_same(&mut pair.app, &mut pair.screen);
}

#[test]
fn what_stays_here_never_goes() {
    let mut pair = Pair::new(
        r#"<body><p data-cast="none">secret-chat</p><input id=p type="password" value="secret-1">
        <button onclick="secret-2()" data-on-activated="secret-3()">Go</button><b id=b>open</b></body>"#,
    );
    let (p, b) = (pair.id("p"), pair.id("b"));
    pair.app.set_value(p, "secret-4");
    let mut sent = pair.source.whole(&pair.app).to_json();
    sent += &pair.step().map_or(String::new(), |s| s.to_json());
    pair.app.set_attr(p, "value", Some("secret-5"));
    sent += &pair.step().map_or(String::new(), |s| s.to_json());
    // Kept from here on: it goes away there.
    pair.app.set_attr(b, "data-cast", Some("none"));
    let step = pair.step().unwrap();
    assert!(matches!(step.changes[..], [Change::Remove { .. }]), "{step:?}");
    let text = pair.app.tree().children(b).next().unwrap();
    pair.app.set_text(text, "secret-6");
    assert!(pair.step().is_none());
    sent += &pair.source.whole(&pair.app).to_json();
    assert!(!sent.contains("secret"), "{sent}");
}

/// Showing it here, with the button many pages have, shows it to nobody else.
#[test]
fn a_shown_password_stays_here() {
    let page = r#"<body><div id=d><input id=p type="password" value="secret-1"></div><input id=n value="Ada"></body>"#;
    let mut pair = Pair::new(page);
    let (d, p, n) = (pair.id("d"), pair.id("p"), pair.id("n"));
    let mut sent = pair.source.whole(&pair.app).to_json();
    pair.app.set_value(p, "secret-2");
    pair.app.set_attr(p, "type", Some("text"));
    let step = pair.step().unwrap().to_json();
    assert!(step.contains(r#""type","text""#), "{step}");
    sent += &step;
    pair.app.set_value(p, "secret-3");
    pair.app.set_attr(p, "value", Some("secret-4"));
    // A copy of it, and what's typed there.
    let body = pair.app.body().unwrap();
    let copy = pair.app.insert_clone(body, None, d).unwrap();
    let copied = pair.app.tree().children(copy).next().unwrap();
    pair.app.set_value(copied, "secret-5");
    pair.app.set_attr(n, "type", Some("search"));
    pair.app.set_value(n, "Grace");
    sent += &pair.step().unwrap().to_json();
    sent += &pair.source.whole(&pair.app).to_json();
    // The page is read again while it shows.
    let mut again = Document::from_html("p.html", &page.replace("password", "text"));
    again.keep_state_from(&pair.app);
    let mut whole = Source::new();
    whole.step(&mut again);
    let read_again = whole.whole(&again).to_json();
    assert!(read_again.contains("\"text\""), "{read_again}");
    sent += &read_again;
    assert!(!sent.contains("secret"), "{sent}");
    assert!(sent.contains("Grace"), "{sent}");
}

/// A player keeps to it as well, whoever made the stream.
#[test]
fn a_player_takes_no_handlers() {
    let step = r#"{"step":1,"time":0,"whole":true,"changes":[
        ["element",1,0,0,"script",["onclick","x()","class","k","data-on-activated","quit()"]],["later",1,2],
        ["attr",1,"onclick","y()"]]}"#;
    let (mut doc, mut player) = (Document::new(), Player::new());
    player.play(&mut doc, &Step::from_json(step).unwrap()).unwrap();
    let made = player.node(1).unwrap();
    assert_eq!(doc.tag_name(made), Some("div"));
    assert_eq!(doc.tree().element(made).unwrap().attrs.len(), 1);
}

#[test]
fn a_missed_step_is_noticed() {
    let mut pair = Pair::new("<body><p id=p class=x>Hi</p></body>");
    let p = pair.id("p");
    pair.app.set_class(p, "y", true);
    pair.app.update(VIEW);
    let lost = pair.source.step(&mut pair.app).unwrap();
    pair.app.set_class(p, "z", true);
    pair.app.update(VIEW);
    let next = pair.source.step(&mut pair.app).unwrap();
    assert_eq!(next.number, lost.number + 1);
    assert_eq!(pair.player.play(&mut pair.screen, &next), Err(Missed));
    assert_eq!(pair.player.play(&mut pair.screen, &lost), Err(Missed));
    pair.player
        .play(&mut pair.screen, &pair.source.whole(&pair.app))
        .unwrap();
    pair.screen.update(VIEW);
    pair.compare();
}

/// A list of changes too long to keep, or another page, is no trouble.
#[test]
fn far_behind_and_another_page() {
    let mut pair = Pair::new("<body><p id=p>Hi</p><p id=q>Ho</p></body>");
    let (p, q) = (pair.id("p"), pair.id("q"));
    pair.app.set_class(p, "first", true);
    for i in 0..20_000 {
        pair.app.set_class(if i % 2 == 0 { p } else { q }, "k", i % 4 < 2);
    }
    pair.step();
    pair.compare();
    pair.app = Document::from_html(
        "next.html",
        "<style media='(min-width: 10px)'>p { color: red }</style><p>Next</p>",
    );
    assert!(pair.step().unwrap().whole);
    pair.compare();
    pair.app.set_stylesheet("more.css", "p { background: gold }");
    pair.step();
    pair.compare();
}

/// Sheets that import others go as they are, each in its place, with their addresses the page's.
#[test]
fn imported_sheets_go_too() {
    let mut pair = Pair::new(
        "<style>@layer low; @import 'ui/a.css' layer(high); @import 'ui/b.css' layer(low) (min-width: 10px);
         @import 'ui/c.css' print; p { margin: 0 }</style><p>One</p>",
    );
    pair.app.load_links_with(|address| {
        let css = match address {
            "ui/a.css" => "@import 'd.css' layer; p { color: red }",
            "ui/b.css" => "p { color: blue; background: gold }",
            "ui/c.css" => "p { color: green }",
            "ui/d.css" => "p { padding: 5px; color: teal; border-image: url(e.png) 1 }",
            other => return Err(format!("no {other}")),
        };
        Ok((address.into(), css.into()))
    });
    pair.step();
    pair.compare();
    assert_eq!(pair.app.wanted_images(), ["ui/e.png"]);
    assert_eq!(pair.screen.wanted_images(), ["ui/e.png"]);
    pair.app.set_stylesheet("ui/a.css", "p { background: teal }");
    pair.step();
    pair.compare();
}

/// Styles that belong to one component of a front end reach its elements at the other end too, and no others.
#[test]
fn a_components_own_styles_go_too() {
    let mut pair = Pair::new(
        "<style>p { margin: 0 }</style><body><div id=a><p id=b>One</p><p id=c>Two</p></div><p>Three</p></body>",
    );
    let [a, b, c] = ["a", "b", "c"].map(|id| pair.id(id));
    let css = "p { background: gold } div { padding: 5px }";
    pair.app.set_component_stylesheet("Boat", "boat.my", css);
    pair.app.set_component_stylesheet("Yard", "yard.my", "p { color: red }");
    pair.app.set_styled_by(b, &["Boat", "Yard"]);
    pair.step();
    pair.compare();
    pair.app.set_styled_by(a, &["Boat"]);
    pair.app.set_styled_by(b, &[]);
    pair.app.set_styled_by(c, &["Yard"]);
    pair.step();
    pair.compare();
    pair.app.set_component_stylesheet("Yard", "yard.my", "");
    pair.step();
    pair.compare();
}

/// What's clicked and typed at the other end is the app's to answer.
#[test]
fn asks_come_back() {
    let mut pair = Pair::new(
        r#"<body style="margin:0"><button id=b style="display:block;width:100px;height:30px">Buy</button>
        <button id=off disabled>Off</button><input id=f value="a" maxlength=3><input id=c type=checkbox></body>"#,
    );
    pair.app.set_event_log(true);
    pair.app.update(VIEW);
    let (pointer, button) = (Pointer::mouse(20.0, 10.0), Button::Primary);
    for input in [
        Input::PointerMove(pointer),
        Input::PointerDown { pointer, button },
        Input::PointerUp { pointer, button },
    ] {
        pair.screen.input(User::FIRST, input);
    }
    let asks = pair.player.asks(&pair.screen);
    let b = pair.source.id(pair.id("b")).unwrap();
    assert_eq!(asks, [Ask::Activate { id: b }]);
    let read = Ask::from_json(&asks[0].to_json()).unwrap();
    let done = pair.source.answer(&mut pair.app, User::FIRST, &read);
    assert_eq!(done, KeyOutcome::Activated(pair.id("b")));
    assert_eq!(pair.app.events().len(), 1);

    let ask = |pair: &mut Pair, id: &str, value: Option<&str>| {
        let id = pair.source.id(pair.id(id)).unwrap();
        let ask = match value {
            Some(v) => Ask::Value { id, value: v.into() },
            None => Ask::Activate { id },
        };
        pair.source.answer(&mut pair.app, User::FIRST, &ask)
    };
    assert_eq!(ask(&mut pair, "off", None), KeyOutcome::Ignored);
    ask(&mut pair, "f", Some("bcd"));
    ask(&mut pair, "c", None);
    pair.step();
    pair.compare();
    assert_eq!(pair.app.value(pair.id("f")), Some("bcd"));
    assert_eq!(pair.app.checked(pair.id("c")), Some(true));
    // One the app didn't take is said again, so that the other end shows what the app has.
    let f = pair.id("f");
    pair.app.set_attr(f, "disabled", Some(""));
    pair.step();
    ask(&mut pair, "f", Some("no"));
    let step = pair.step().unwrap();
    assert!(
        matches!(&step.changes[..], [Change::Value { value, .. }] if value == "bcd"),
        "{step:?}"
    );
    let nobody = Ask::Activate { id: 9999 };
    assert_eq!(
        pair.source.answer(&mut pair.app, User::FIRST, &nobody),
        KeyOutcome::Ignored
    );
}

/// What's typed on while the app answers isn't taken back.
#[test]
fn an_old_answer_leaves_what_was_typed_since() {
    let mut pair = Pair::new("<body><input id=f></body>");
    let id = pair.source.id(pair.id("f")).unwrap();
    let there = pair.player.node(id).unwrap();
    assert!(
        pair.screen
            .focus(User::FIRST, Some(there), crate::document::FocusFrom::Keyboard)
            .changed()
    );
    let mut asks = Vec::new();
    for c in ["a", "b", "c"] {
        pair.screen.input(User::FIRST, Input::Text(c));
        asks.extend(pair.player.asks(&pair.screen));
        pair.screen.update(VIEW);
    }
    assert_eq!(asks.len(), 3);
    for (i, ask) in asks.iter().enumerate() {
        pair.source.answer(&mut pair.app, User::FIRST, ask);
        assert_eq!(pair.app.value(pair.id("f")), Some(&"abc"[..=i]));
        pair.step();
        assert_eq!(pair.screen.value(there), Some("abc"));
    }
    // The app's own word is.
    let f = pair.id("f");
    pair.app.set_value(f, "Z");
    pair.step();
    assert_eq!(pair.screen.value(there), Some("Z"));
}

/// A browser on the host, as far as HTTP goes.
fn ask_for(host: &mut Host, doc: &mut Document, request: &str) -> String {
    let mut stream = TcpStream::connect(host.address().unwrap()).unwrap();
    stream.write_all(request.as_bytes()).unwrap();
    stream.set_nonblocking(true).unwrap();
    read_from(host, doc, &mut stream, |_| false)
}

fn read_from(host: &mut Host, doc: &mut Document, stream: &mut TcpStream, enough: impl Fn(&str) -> bool) -> String {
    let mut got = Vec::new();
    let mut some = [0; 65536];
    for _ in 0..2000 {
        doc.update(VIEW);
        host.frame(doc);
        match stream.read(&mut some) {
            Ok(0) => break,
            Ok(n) => got.extend_from_slice(&some[..n]),
            Err(_) => std::thread::sleep(std::time::Duration::from_millis(1)),
        }
        if enough(&String::from_utf8_lossy(&got)) {
            break;
        }
    }
    String::from_utf8_lossy(&got).into_owned()
}

fn get(host: &Host, path: &str) -> String {
    let port = host.address().unwrap().port();
    format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n")
}

#[test]
fn the_host_has_the_page_and_only_that() {
    let mut doc = Document::from_html("p.html", "<body><button id=b>Go</button></body>");
    doc.set_event_log(true);
    let mut host = Host::here(0).unwrap();
    assert!(host.address().unwrap().ip().is_loopback());
    host.add_file("img/a b.png", "image/png", *b"picture");
    host.add_folder(concat!(env!("CARGO_MANIFEST_DIR"), "/src")).unwrap();
    for (path, has) in [
        ("/", "200 OK"),
        ("/ruin/page", "/ruin/player.js"),
        ("/ruin/player.js", "class RuinPlayer"),
        ("/img/a%20b.png", "picture"),
        ("/lib.rs", "404"),
        ("/../Cargo.toml", "404"),
        ("/..%2ffonts/InterVariable.ttf", "404"),
        ("/none.png", "404"),
        ("/%5C%5C192.0.2.1%5Cshare%5Cx.png", "404"),
        ("/%2F%2F192.0.2.1/share/x.png", "404"),
        ("/C:/x.png", "404"),
    ] {
        let request = get(&host, path);
        let got = ask_for(&mut host, &mut doc, &request);
        assert!(got.contains(has), "{path}: {got}");
    }
    // A site whose name leads here isn't this page.
    let got = ask_for(
        &mut host,
        &mut doc,
        "GET /ruin/stream HTTP/1.1\r\nHost: evil.example\r\n\r\n",
    );
    assert!(got.starts_with("HTTP/1.1 403"), "{got}");

    // Nobody can press anything until the app says so, and then only its own page.
    let port = host.address().unwrap().port();
    let post = |origin: &str, id: u32| {
        let body = format!("[\"activate\",{id}]");
        format!(
            "POST /ruin/ask HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: {origin}\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        )
    };
    let mut watcher = TcpStream::connect(host.address().unwrap()).unwrap();
    watcher.write_all(get(&host, "/ruin/stream").as_bytes()).unwrap();
    watcher.set_nonblocking(true).unwrap();
    let got = read_from(&mut host, &mut doc, &mut watcher, |t| {
        t.contains("\"whole\":true") && t.ends_with("\n\n")
    });
    assert!(got.contains("[\"element\"") && !got.contains("event: asks"), "{got}");
    assert_eq!(host.viewers(), 1);
    let id = host.source().id(doc.element_by_id("b").unwrap()).unwrap();
    let mine = format!("http://127.0.0.1:{port}");
    let got = ask_for(&mut host, &mut doc, &post(&mine, id));
    assert!(got.starts_with("HTTP/1.1 403"), "{got}");
    host.allow_asks(Some(User::FIRST));
    let got = ask_for(&mut host, &mut doc, &post("https://evil.example", id));
    assert!(got.starts_with("HTTP/1.1 403"), "{got}");
    let got = ask_for(&mut host, &mut doc, &post(&mine, id));
    assert!(got.starts_with("HTTP/1.1 204"), "{got}");
    // Leaving is noticed.
    drop(watcher);
    for _ in 0..200 {
        host.frame(&mut doc);
        std::thread::sleep(std::time::Duration::from_millis(1));
        if host.viewers() == 0 {
            return;
        }
    }
    panic!("a viewer who left is still there");
}

/// Refused by its name, so nothing is opened to find out.
#[test]
fn only_a_plain_name_is_looked_for() {
    for name in ["x.png", "img/a b.png", "img/..a/x..png", "img//x.png"] {
        assert!(plain(name), "{name}");
    }
    for name in [
        r"\\192.0.2.1\share\x.png",
        "//192.0.2.1/share/x.png",
        r"/\192.0.2.1\share\x.png",
        r"\\?\C:\x.png",
        r"\\.\pipe\x.png",
        "C:/x.png",
        r"C:\x.png",
        "C:x.png",
        "x.txt:y.png",
        "/x.png",
        r"\x.png",
        "../x.png",
        "img/../../x.png",
        r"img\..\..\x.png",
    ] {
        assert!(!plain(name), "{name}");
    }
}

#[test]
fn another_computer_needs_the_code() {
    assert!(Host::network(0, "short").is_err());
    assert!(Host::network(0, "has a space").is_err());
    let mut doc = Document::from_html("p.html", "<body>Hi</body>");
    // Heard here alone, so that no firewall asks.
    let mut host = Host::at("127.0.0.1:0".parse().unwrap(), Some("correct-horse".into())).unwrap();
    assert!(host.url().ends_with("/?code=correct-horse"));
    for (path, has) in [
        ("/", "403"),
        ("/ruin/stream", "403"),
        ("/?code=correct-hors", "403"),
        ("/ruin/page?delay=2&code=correct-horse", "HttpOnly; SameSite=Strict"),
    ] {
        let request = get(&host, path);
        let got = ask_for(&mut host, &mut doc, &request);
        assert!(got.contains(has), "{path}: {got}");
    }
    let port = host.address().unwrap().port();
    let with = format!("GET / HTTP/1.1\r\nHost: pc:{port}\r\nCookie: a=b; ruin-cast-{port}=correct-horse\r\n\r\n");
    assert!(ask_for(&mut host, &mut doc, &with).contains("200 OK"));
}

/// A viewer who takes nothing for a while doesn't hold up the app or pile up steps, and has the right page in the end.
#[test]
fn a_slow_viewer_catches_up() {
    let mut doc = Document::from_html("p.html", "<body><p id=p>Hi</p></body>");
    let mut host = Host::here(0).unwrap();
    host.set_rate(1000.0);
    let mut stream = TcpStream::connect(host.address().unwrap()).unwrap();
    stream.write_all(get(&host, "/ruin/stream").as_bytes()).unwrap();
    stream.set_nonblocking(true).unwrap();
    let p = doc.element_by_id("p").unwrap();
    for i in 0..60 {
        doc.set_attr(p, "title", Some(&format!("{i} {}", "long ".repeat(60_000))));
        doc.update(VIEW);
        host.frame(&mut doc);
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    doc.set_attr(p, "title", Some("the end"));
    let got = read_from(&mut host, &mut doc, &mut stream, |t| {
        t.ends_with("\n\n") && t.rsplit("data: ").next().is_some_and(|l| l.contains("the end"))
    });
    let (mut screen, mut player) = (Document::new(), Player::new());
    let mut wholes = 0;
    let mut steps = 0;
    for line in got.lines().filter_map(|l| l.strip_prefix("data: ")) {
        let step = Step::from_json(line).unwrap();
        wholes += usize::from(step.whole);
        steps += 1;
        player.play(&mut screen, &step).unwrap();
    }
    assert!(wholes >= 2 && steps < 60, "{wholes} whole pages in {steps} steps");
    assert_eq!(told(&doc), told(&screen));
}

/// Pressing `Tab` or hovering changes nothing that goes, so it sends nothing.
#[test]
fn hover_and_focus_send_nothing() {
    let mut pair = Pair::new("<body><button id=b>Go</button><input id=f></body>");
    let (b, f) = (pair.id("b"), pair.id("f"));
    pair.app.set_state(b, crate::dom::ElementState::HOVER, true);
    pair.app.activate(User::FIRST, f);
    assert_eq!(pair.step(), None);
}
