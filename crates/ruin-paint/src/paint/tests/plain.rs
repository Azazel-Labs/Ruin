//! The short way to draw a plain box or text against the long one.

use super::*;
use crate::paint::plain::THE_LONG_WAY;

/// The list and index of `body` styled by `css`, with what's plain in it drawn the short way, then the long one.
fn both_ways(body: &str, css: &str) -> [(DisplayList, PaintIndex); 2] {
    both_ways_with(body, css, |_, _, _, _| Media::default())
}

/// [`both_ways`], with what `media` makes of the page's elements, its layout and what it draws with nothing set.
fn both_ways_with(
    body: &str,
    css: &str,
    media: impl Fn(&Tree, &LayoutResult, &DisplayList, &PaintIndex) -> Media,
) -> [(DisplayList, PaintIndex); 2] {
    let mut atoms = Atoms::default();
    let html = format!("<html><body>{body}</body></html>");
    let m = parse(SourceId(0), &html, &mut atoms);
    let mut diags = Vec::new();
    let ua = parse_sheet(
        USER_AGENT_CSS,
        SourceId(1),
        0,
        Origin::UserAgent,
        &mut atoms,
        &mut diags,
    );
    let author = parse_sheet(css, SourceId(2), 0, Origin::Author, &mut atoms, &mut diags);
    let sheets = vec![ua, author];
    let index = RuleIndex::new(&sheets, (300.0, 400.0));
    let styles = compute(
        CascadeInput {
            tree: &m.tree,
            atoms: &mut atoms,
            sheets: &sheets,
            index: &index,
            source: SourceId(0),
            viewport: (300.0, 400.0),
            fonts: None,
        },
        &mut diags,
    );
    assert!(diags.is_empty(), "{diags:?}");
    let mut engine = TextEngine::new();
    let viewport = Viewport {
        width: 300.0,
        height: 400.0,
        auto_height: false,
    };
    let layout = crate::layout::layout(&m.tree, &atoms, &styles, &mut engine, viewport);
    let (list, index) = build_indexed(
        &m.tree,
        &atoms,
        &styles,
        &layout,
        &mut engine,
        (300.0, 400.0),
        &NO_MEDIA,
    );
    let media = media(&m.tree, &layout, &list, &index);
    [false, true].map(|long| {
        THE_LONG_WAY.set(long);
        let built = build_indexed(&m.tree, &atoms, &styles, &layout, &mut engine, (300.0, 400.0), &media);
        THE_LONG_WAY.set(false);
        built
    })
}

/// A card drawn the short way comes to the commands and the index the long way does, and so does what's around it:
/// whatever its style has that the short way isn't for.
#[test]
fn the_short_way_draws_what_the_long_way_does() {
    let card = "<div class=c><p class=t>Total</p><p class=v>1,284</p><button>Open</button></div>";
    let body = format!(
        "<div class=grid>{card}{card}<div class=c><span class=s><b class=b>In</b> a <button>line</button></span></div>\
         <p class=w>A paragraph that takes more lines than one, as it's longer than its box.</p>\
         <svg width=9 height=9><rect width=9 height=9 /></svg><i>Slanted <u>and</u> <s>not</s></i></div>"
    );
    let base = format!(
        "{BASE} .grid {{ display: grid; grid-template-columns: 1fr 1fr; gap: 7px }} \
         .c {{ background: #eee; border: 1px solid #999; border-radius: 6px; padding: 5px }}"
    );
    let extras = [
        "",
        ".c { border: 2px solid black }",
        ".c { border: 3px solid black } .t { background: white; margin: 0 }",
        ".c { border: 4px double #369; border-left: 2px dashed red }",
        ".c { border-color: transparent }",
        ".c { border-width: 0 0 4px }",
        ".c { border: 12px solid black; border-left-width: 1.5px }",
        ".c { border: 6px groove #369; border-top-style: outset }",
        ".c { border: 6px solid black; border-top-color: rgb(0 0 0 / 0.4) }",
        ".c { background: transparent; border: none }",
        ".c { background: rgb(0 0 0 / 0.4) }",
        ".c { box-shadow: 1px 2px 3px black }",
        ".c { background: linear-gradient(red, blue) }",
        ".c { corner-shape: bevel }",
        ".c { border: 2px solid black; corner-shape: squircle scoop; overflow: hidden }",
        ".c { opacity: 0.5 }",
        ".s { opacity: 0.5 }",
        ".c { overflow: hidden }",
        ".c { overflow-y: scroll; height: 20px }",
        ".c { transform: rotate(3deg) }",
        ".c { transform-style: preserve-3d; transform: rotateY(9deg) }",
        ".c { translate: 3px 4px }",
        ".c { filter: blur(2px) }",
        ".c { backdrop-filter: blur(2px) }",
        ".c { clip-path: circle(20px) }",
        ".c { mask: linear-gradient(black, transparent) }",
        ".c { mix-blend-mode: multiply }",
        ".c { isolation: isolate }",
        ".c { outline: 2px solid red }",
        ".c { visibility: hidden } .t { visibility: visible }",
        ".c { position: relative } .t { position: absolute; top: 3px }",
        ".grid { column-rule: 1px solid red }",
        ".c { background-clip: content-box }",
        ".t { text-align: right }",
        ".t { color: transparent }",
        ".t { text-decoration: underline }",
        ".t { text-shadow: 1px 1px red }",
        ".t { text-emphasis: dot }",
        ".t { -webkit-text-stroke: 1px red }",
        ".t { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; width: 9px }",
        ".t { writing-mode: vertical-rl }",
        ".v { font-style: italic }",
        ".grid { display: table } .c { display: table-cell }",
        "button { color: transparent }",
        "button { text-decoration: underline }",
        "body { background: #fee }",
        "html { background: #fee } body { background: #eef; border: 2px solid black }",
    ];
    for css in extras {
        let css = format!("{base} {css}");
        let [(list, index), (long_list, long_index)] = both_ways(&body, &css);
        assert_eq!(list.cmds, long_list.cmds, "{css}");
        assert_eq!(list.glyphs, long_list.glyphs, "{css}");
        same_index(&index, &long_index, &css);
    }
}

fn same_index(short: &PaintIndex, long: &PaintIndex, what: &str) {
    let (short, long) = (format!("{short:#?}"), format!("{long:#?}"));
    if let Some((n, (a, b))) = short.lines().zip(long.lines()).enumerate().find(|(_, (a, b))| a != b) {
        panic!("{what}: line {n} of the index is {a}, not {b}");
    }
}

/// So it does where a plain box isn't drawn as its style alone says: the host moves or hides it, it shows what left the
/// page, or a view transition draws it elsewhere, or as one of a pair.
#[test]
fn the_short_way_leaves_alone_what_is_set_on_a_box() {
    let body = "<div class=\"c\"><p>One</p></div><div class=\"c\"><p>Two</p></div><div class=\"c\"><p>Three</p></div>";
    let css = format!("{BASE} .c {{ background: #eee; border: 1px solid #999; border-radius: 6px; padding: 5px }}");
    let card = |tree: &Tree, layout: &LayoutResult| {
        let bordered = |b: &&BoxLayout| b.border != [0.0; 4];
        let b = layout.boxes.iter().filter(bordered).nth(1).expect("the second card");
        assert!(tree.element(b.node).is_some());
        b.node
    };
    type Set = fn(NodeId, &LayoutResult, &DisplayList, &PaintIndex, &mut Media);
    let view = |node: NodeId, layout: &LayoutResult| ViewTransition {
        overlay: layout.boxes.last().expect("a box").node,
        driven: Vec::new(),
        pairs: Vec::new(),
        pictures: Default::default(),
        fading: Vec::new(),
        shown: vec![node],
        page: false,
    };
    let sets: [(&str, Set); 4] = [
        ("moved with its anchor", |n, _, _, _, m| {
            m.follow.insert(n, (3.0, 4.0));
        }),
        ("hidden", |n, _, _, _, m| {
            m.hidden.insert(n);
        }),
        ("showing what left", |n, layout, list, index, m| {
            let first = layout
                .boxes
                .iter()
                .find(|b| b.border != [0.0; 4])
                .expect("the first card");
            let picture = Snapshot::of(list, index, layout, Some(first.node), &[], (0.0, 0.0)).expect("a picture");
            m.leaving.insert(n, Arc::new(picture));
        }),
        ("nothing set", |_, _, _, _, _| ()),
    ];
    let compare = |what: &str, media: &dyn Fn(&Tree, &LayoutResult, &DisplayList, &PaintIndex) -> Media| {
        let [(list, index), (long_list, long_index)] = both_ways_with(body, &css, media);
        assert_eq!(list.cmds, long_list.cmds, "{what}");
        assert_eq!(list.glyphs, long_list.glyphs, "{what}");
        same_index(&index, &long_index, what);
        list.cmds
    };
    let plain = compare("a plain page", &|_, _, _, _| Media::default());
    for (what, set) in sets {
        let drawn = compare(what, &|tree, layout, list, index| {
            let mut media = Media::default();
            set(card(tree, layout), layout, list, index, &mut media);
            media
        });
        assert_eq!(drawn == plain, what == "nothing set", "{what}: what's set shows");
    }
    let elsewhere = compare("shown elsewhere", &|tree, layout, _, _| Media {
        view_transition: Some(Arc::new(view(card(tree, layout), layout))),
        ..Media::default()
    });
    assert_ne!(elsewhere, plain, "a card shown elsewhere isn't drawn here");
    let paired = compare("one of a pair", &|tree, layout, _, _| Media {
        view_transition: Some(Arc::new(ViewTransition {
            pairs: vec![card(tree, layout)],
            shown: Vec::new(),
            ..view(card(tree, layout), layout)
        })),
        ..Media::default()
    });
    assert_ne!(paired, plain, "a pair is drawn in a layer of its own");
}
