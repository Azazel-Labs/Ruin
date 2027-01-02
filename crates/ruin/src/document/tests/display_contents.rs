//! `display: contents`: an element with no box, whose children are laid out as if they were in the element around it.

use super::*;
use crate::style::computed::Display;

const CSS: &str = "body { margin: 6px; font-size: 14px }
    .c { display: contents } .pos { position: absolute; float: left } .own { color: #c00; text-decoration: underline }
    .grid { display: grid; grid-template-columns: 60px 1fr auto; gap: 4px }
    .flex { display: flex; gap: 6px; flex-wrap: wrap } .col { columns: 2 } .b { border: 1px solid #38c; margin: 2px }
    .let::first-letter { font-size: 26px; color: #080 } .line::first-line { color: #a0a; letter-spacing: 1px }
    .gen::before { content: counter(n) ': '; counter-increment: n } .gen::after { content: ' end' }
    .bare::before { content: 'A'; display: contents } .bare::after { content: 'Z'; display: contents }
    .count { counter-increment: n } .fl { float: left } .none { display: none } .op { opacity: .5 }
    .abs { position: absolute; right: 4px } .ib { display: inline-block; padding: 3px } .ord { order: -1 }
    .abs, .rel { background: #fd8 } .rel { position: relative; top: 3px } td { border: 1px solid #aaa }";
const PAGE: &str = "<div id=a class='b'><div id=b class='c'>one <span id=c>two <i id=d class='c'>three</i></span> four
      <div id=e>block</div> tail</div> after</div>
    <div id=f class='grid b'><div id=g class='c'><p id=h>x</p><p id=i>y</p></div>words<div id=j class='c'>more
      <b id=k>bold</b></div><p id=l>z</p></div>
    <div id=m class='flex b'><section id=n class='c'><article id=o class='c'><p id=p>p</p></article>loose</section>text
      <p id=q>q</p></div>
    <table id=r><tbody id=s class='c'><tr id=t><td id=u>u</td><td id=v>v</td></tr></tbody><tr id=w class='c'><td id=x>x
      </td>stray</tr></table>
    <div id=y class='col b let line'><div id=z class='c'><p id=aa>A paragraph of a few words, for lines.</p></div>and
      <em id=bb class='c'>some <u id=cc>more</u></em></div>";
const IDS: [&str; 29] = [
    "a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p", "q", "r", "s", "t", "u", "v", "w",
    "x", "y", "z", "aa", "bb", "cc",
];

#[derive(Clone, Copy, Debug)]
enum Op {
    Text(usize, &'static str),
    Move(usize, usize),
    Class(usize, &'static str),
}

/// Whether the live page after each of `ops` is as a fresh one.
fn follows(ops: &[Op]) -> bool {
    let mut doc = Document::from_html("contents.html", &format!("<style>{CSS}</style>{PAGE}"));
    let find = |doc: &Document, i: usize| doc.element_by_id(IDS[i]);
    ops.iter().all(|&op| {
        let (Op::Text(i, _) | Op::Move(i, _) | Op::Class(i, _)) = op;
        let Some(node) = find(&doc, i) else { return true };
        match op {
            Op::Text(_, text) => _ = doc.set_text(node, text),
            Op::Class(_, class) => _ = doc.set_attr(node, "class", Some(class)),
            Op::Move(_, to) => {
                let to = find(&doc, to).filter(|&t| t != node && !doc.tree.ancestors(t).any(|a| a == node));
                let Some(to) = to else { return true };
                let at = doc.tree.children(to).next().filter(|&a| a != node);
                _ = doc.move_node(node, to, at);
            }
        }
        doc.update(viewport());
        let live = doc.current().unwrap();
        let live = (live.layout.size, live.display_list.clone());
        let fresh = doc.frame(viewport());
        live == (fresh.layout.size, fresh.display_list)
    })
}

/// Whatever changes after whatever else, the page is as a fresh one: classes and texts picked at random, but always the
/// same. One that isn't says the fewest changes that show it.
#[test]
fn elements_with_no_box_follow_any_changes() {
    const CLASSES: [&str; 26] = [
        "",
        "c",
        "c",
        "c",
        "c own",
        "c pos",
        "c gen",
        "c count",
        "c let",
        "c line",
        "c bare",
        "c none",
        "c op",
        "own",
        "gen",
        "let",
        "line",
        "bare",
        "flex",
        "grid",
        "fl",
        "none",
        "abs",
        "ib rel",
        "ord count",
        "op col",
    ];
    const TEXTS: [&str; 13] = ["d", "e", "h", "i", "k", "l", "p", "q", "u", "v", "x", "aa", "cc"];
    let mut seed = 7u32;
    let mut pick = |n: usize| {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 16) as usize % n
    };
    let mut wrong = Vec::new();
    for _ in 0..std::env::var("RUIN_RUNS").map_or(12, |n| n.parse().unwrap()) {
        let mut ops: Vec<Op> = (0..25)
            .map(|_| {
                let i = pick(IDS.len());
                match pick(8) {
                    0 if TEXTS.contains(&IDS[i]) => {
                        Op::Text(i, ["one", "words that need more lines than one of them", ""][pick(3)])
                    }
                    1 => Op::Move(i, pick(IDS.len())),
                    _ => Op::Class(i, CLASSES[pick(CLASSES.len())]),
                }
            })
            .collect();
        if follows(&ops) {
            continue;
        }
        let mut i = 0;
        while i < ops.len() {
            let op = ops.remove(i);
            if follows(&ops) {
                ops.insert(i, op);
                i += 1;
            }
        }
        let named = |i: &usize| IDS[*i];
        let said = ops.iter().map(|op| match op {
            Op::Text(i, text) => format!("{} says {text:?}", named(i)),
            Op::Move(i, to) => format!("{} moves to {}", named(i), named(to)),
            Op::Class(i, class) => format!("{} is {class:?}", named(i)),
        });
        wrong.push(said.collect::<Vec<_>>().join(", "));
    }
    assert!(wrong.is_empty(), "not as a fresh page after\n{}", wrong.join("\n"));
}

fn page(css: &str, html: &str) -> Document {
    let mut doc = Document::from_html(
        "contents.html",
        &format!("<style>body {{ margin: 0 }} {css}</style>{html}"),
    );
    doc.update(viewport());
    doc
}

fn rect(doc: &Document, id: &str) -> Option<Rect> {
    doc.element_rect(doc.element_by_id(id).unwrap())
}

/// Its children are cells of the grid around it, and it has no box: nothing it has of its own is drawn.
#[test]
fn what_is_in_it_is_laid_out_around_it() {
    let css = ".g { display: grid; grid-template-columns: 50px 70px; grid-auto-rows: 20px }
        .c { display: contents } .c { background: red; padding: 30px; border: 9px solid red; opacity: 0 }";
    let doc = page(
        css,
        "<div class='g'><p id='a' class='c'><b id='b'>b</b><b id='c'>c</b></p><b id='d'>d</b></div>",
    );
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(rect(&doc, "a"), None);
    let at = |id| rect(&doc, id).map(|r| (r.x, r.y, r.w, r.h));
    assert_eq!(at("b"), Some((0.0, 0.0, 50.0, 20.0)));
    assert_eq!(at("c"), Some((50.0, 0.0, 70.0, 20.0)));
    assert_eq!(at("d"), Some((0.0, 20.0, 50.0, 20.0)));
    let cells = "<div class=g><b>b</b><b>c</b><b>d</b></div>";
    let list = |doc: &Document| doc.current().unwrap().display_list.clone();
    assert_eq!(list(&doc), list(&page(css, cells)));
}

/// Text in it is in the line around it, and has what it inherits from it.
#[test]
fn its_text_has_its_style() {
    let one = page(
        "",
        "<p id=p>one <span style='letter-spacing: 5px; color: #08f'>two</span> three</p>",
    );
    let two = page(".c { display: contents }", "<p id=p>one <div class=c></div></p>");
    assert_eq!(rect(&two, "p").unwrap().h, rect(&one, "p").unwrap().h);
    let list = |s: &str| page("", s).current().unwrap().display_list.clone();
    assert_eq!(
        list("<p>one <span style='letter-spacing: 5px; color: #08f; display: contents'>two</span> three</p>"),
        one.current().unwrap().display_list
    );
}

/// What isn't a box around its content is hidden instead: images, fields and line breaks. A page's root and what's in the
/// top layer keep a box.
#[test]
fn some_elements_are_hidden_or_keep_a_box() {
    let html = "<html id=root><body id=body><img id=i><input id=n><canvas id=v></canvas><svg id=s></svg><b id=b>b</b>
        <div id=o popover>over</div></body></html>";
    let mut doc = page("* { display: contents }", html);
    let of = |doc: &Document, id: &str| {
        let styles = &doc.current().unwrap().styles;
        styles.get(doc.element_by_id(id).unwrap()).map(|s| s.display)
    };
    for id in ["i", "n", "v", "s"] {
        assert_eq!(of(&doc, id), Some(Display::None), "{id}");
    }
    assert_eq!(of(&doc, "root"), Some(Display::Block));
    assert_eq!(of(&doc, "b"), Some(Display::Contents));
    let o = doc.element_by_id("o").unwrap();
    _ = doc.show_popover(User::FIRST, o, None);
    doc.update(viewport());
    assert_eq!(of(&doc, "o"), Some(Display::Block));
}

/// An svg's group hands on what it holds without its own transform and opacity.
#[test]
fn an_svg_group_leaves_what_it_draws() {
    let list = |g: &str| {
        let doc = page(
            "",
            &format!("<svg width=40 height=40><g {g}><rect width=9 height=9 fill='#0a0'/></g></svg>"),
        );
        doc.current().unwrap().display_list.clone()
    };
    assert_eq!(
        list("style='display: contents' transform='translate(9 9)' opacity='.5'"),
        list("")
    );
    assert_ne!(list("transform='translate(9 9)'"), list(""));
}

/// A click on its text is a click on it, and a screen reader still finds a button in it, where its words are.
#[test]
fn it_is_clicked_and_read() {
    let doc = page(
        "",
        "<p>Say <button id=b style='display: contents'>yes please</button> now</p>",
    );
    let b = doc.element_by_id("b").unwrap();
    let tree = doc.access_tree(User::FIRST);
    let r = tree.find(Role::Button, "yes please").unwrap().bounds.unwrap();
    assert!(r.x > 10.0 && r.w > 30.0 && r.h > 10.0, "{r:?}");
    let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
    assert_eq!(doc.hit_test(x, y), Some(b));
    assert_ne!(doc.hit_test(2.0, y), Some(b));
}

/// What a rule gives the box that it takes away is reported; what another gives it isn't, as a page may take it away at
/// some widths alone.
#[test]
fn a_box_it_has_not_is_reported() {
    let said = |css: &str| {
        let doc = page(css, "<div><div class='a'>text</div></div>");
        (doc.current().unwrap().diagnostics.iter())
            .map(|d| (d.code, d.span.start))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        said(".a { display: contents; padding: 0; border: none; color: red }"),
        []
    );
    assert_eq!(
        said(".a { padding: 9px } @media (width > 1px) { .a { display: contents } }"),
        []
    );
    let all = said(".a { display: contents; padding: 9px; grid-column: 2 }");
    assert_eq!(all.len(), 2, "{all:?}");
    assert!(all.iter().all(|d| d.0 == "inapplicable-property"));
}

/// A counter changed on it changes nothing, and those made in it go on after it.
#[test]
fn counters_pass_it_by() {
    let css = "i { counter-increment: n } i::before { content: counter(n) } .c { display: contents }";
    let doc = page(
        css,
        "<p><b class=c style='counter-increment: n 9'><i></i></b><b class=c><i></i></b><i></i></p>",
    );
    let texts = &doc.current().unwrap().layout.texts;
    assert_eq!(texts.iter().map(|t| &*t.content.text).collect::<String>(), "123");
}

/// A template is a definition and doesn't show, but what's in a shadow root written in markup does, where it is.
#[test]
fn a_shadow_root_in_markup_shows() {
    let texts = |html: &str| {
        let doc = page("", html);
        let texts = &doc.current().unwrap().layout.texts;
        texts.iter().map(|t| &*t.content.text).collect::<Vec<_>>().join("|")
    };
    let html = "<div><template name=x-a><p>no</p></template><template shadowrootmode=open><p>yes</p></template></div>";
    assert_eq!(texts(html), "yes");
}
