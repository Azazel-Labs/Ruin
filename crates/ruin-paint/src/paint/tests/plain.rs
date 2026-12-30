//! The short way to draw a plain box or text against the long one.

use super::*;
use crate::paint::plain::THE_LONG_WAY;

/// The tree, the styles and the layout, `width` wide, of `body` styled by `css`.
fn page(body: &str, css: &str, width: f32, engine: &mut TextEngine) -> (Tree, Atoms, Styles, LayoutResult) {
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
    let index = RuleIndex::new(&sheets, (width, 400.0));
    let styles = compute(
        CascadeInput {
            tree: &m.tree,
            atoms: &mut atoms,
            sheets: &sheets,
            index: &index,
            source: SourceId(0),
            viewport: (width, 400.0),
            fonts: None,
        },
        &mut diags,
    );
    assert!(diags.is_empty(), "{diags:?}");
    let viewport = Viewport {
        width,
        height: 400.0,
        auto_height: false,
    };
    let layout = crate::layout::layout(&m.tree, &atoms, &styles, engine, viewport);
    (m.tree, atoms, styles, layout)
}

/// The list and index of `body` styled by `css` and 300 pixels wide, changed in place to what it is `width` wide and
/// styled by `then`, with what's plain in it drawn the short way and then the long one, when it can be; and the list
/// made anew. `colors_alone`: it's only styled in other colors.
fn patched_both_ways(
    body: &str,
    css: &str,
    then: &str,
    width: f32,
    colors_alone: bool,
) -> ([Option<(DisplayList, PaintIndex)>; 2], DisplayList) {
    let mut engine = TextEngine::new();
    let (tree, atoms, styles, layout) = page(body, css, 300.0, &mut engine);
    let (tree2, atoms2, styles2, layout2) = page(body, then, width, &mut engine);
    let mut nodes: Vec<NodeId> = layout2.boxes.iter().map(|b| b.node).collect();
    nodes.sort_unstable();
    let texts: Vec<usize> = (0..layout2.texts.len()).collect();
    let view = (width, 400.0);
    let patched = [false, true].map(|long| {
        let (mut list, mut index) =
            build_indexed(&tree, &atoms, &styles, &layout, &mut engine, (300.0, 400.0), &NO_MEDIA);
        THE_LONG_WAY.set(long);
        let same = patch(
            &mut list,
            &mut index,
            &nodes,
            if colors_alone { &nodes } else { &[] },
            &[],
            &[],
            if colors_alone { &[] } else { &texts },
            &tree2,
            &atoms2,
            &styles2,
            &layout2,
            &mut engine,
            view,
            &NO_MEDIA,
        );
        THE_LONG_WAY.set(false);
        same.map(|_| (list, index))
    });
    let (fresh, _) = build_indexed(&tree2, &atoms2, &styles2, &layout2, &mut engine, view, &NO_MEDIA);
    (patched, fresh)
}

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
    let mut engine = TextEngine::new();
    let (tree, atoms, styles, layout) = page(body, css, 300.0, &mut engine);
    let (list, index) = build_indexed(&tree, &atoms, &styles, &layout, &mut engine, (300.0, 400.0), &NO_MEDIA);
    let media = media(&tree, &layout, &list, &index);
    [false, true].map(|long| {
        THE_LONG_WAY.set(long);
        let built = build_indexed(&tree, &atoms, &styles, &layout, &mut engine, (300.0, 400.0), &media);
        THE_LONG_WAY.set(false);
        built
    })
}

/// What a card's or its text's style may have besides a background, a border and round corners.
const STYLES: &[&str] = &[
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
    ".c { contain: paint }",
    ".c { content-visibility: hidden }",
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

/// A page of cards and other things around them, and its styles.
fn cards() -> (String, String) {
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
    (body, base)
}

/// A card drawn the short way comes to the commands and the index the long way does, and so does what's around it:
/// whatever its style has that the short way isn't for.
#[test]
fn the_short_way_draws_what_the_long_way_does() {
    let (body, base) = cards();
    for css in STYLES {
        let css = format!("{base} {css}");
        let [(list, index), (long_list, long_index)] = both_ways(&body, &css);
        assert_eq!(list.cmds, long_list.cmds, "{css}");
        assert_eq!(list.glyphs, long_list.glyphs, "{css}");
        same_index(&index, &long_index, &css);
    }
}

/// That `list`, changed in place, draws what `fresh`, made anew, does, wherever its glyphs are kept.
fn as_anew(list: &DisplayList, fresh: &DisplayList, what: &str) {
    assert_eq!(list.cmds.len(), fresh.cmds.len(), "{what}: as many commands as anew");
    for (at, (a, b)) in list.cmds.iter().zip(&fresh.cmds).enumerate() {
        let mut b = b.clone();
        if let (Cmd::Glyphs { glyphs: g, .. }, Cmd::Glyphs { glyphs: h, .. }) = (a, &mut b) {
            let letters = (&list.glyphs[g.range()], &fresh.glyphs[h.range()]);
            assert_eq!(letters.0, letters.1, "{what}: the letters of command {at} as anew");
            *h = *g;
        }
        assert_eq!(a, &b, "{what}: command {at} as anew");
    }
}

/// A page resized, or styled another way, changes in place to the same commands and index the short way and the long one,
/// and one resized to the commands a new list of it has.
#[test]
fn the_short_way_changes_what_the_long_way_does() {
    let (body, base) = cards();
    let mut changed = 0;
    let mut same = |from: &str, to: &str, width: f32| {
        let what = format!("{from} to {to} at {width}");
        let ([short, long], fresh) =
            patched_both_ways(&body, &format!("{base} {from}"), &format!("{base} {to}"), width, false);
        assert_eq!(short.is_some(), long.is_some(), "{what}: whether it changes in place");
        let (Some((list, index)), Some((long_list, long_index))) = (short, long) else {
            return;
        };
        changed += 1;
        assert_eq!(list.cmds, long_list.cmds, "{what}");
        assert_eq!(list.glyphs, long_list.glyphs, "{what}");
        same_index(&index, &long_index, &what);
        // (One styled another way may draw in another order, which a document has built again.)
        if from != to {
            return;
        }
        as_anew(&list, &fresh, &what);
    };
    let more = [
        ".c { perspective: 90px } .t { transform: rotateY(20deg) }",
        ".t { transform: perspective(90px) rotateY(20deg) }",
    ];
    for css in STYLES.iter().copied().chain(more) {
        same(css, css, 340.0);
        same(css, "", 300.0);
        same("", css, 340.0);
    }
    assert!(changed > STYLES.len() * 2, "{changed} changed in place");
}

/// A page restyled in its colors alone changes in place to the same commands the short way and the long one, and to those
/// a new list of it has.
#[test]
fn the_short_way_recolors_what_the_long_way_does() {
    let (body, base) = cards();
    let colors = [
        ".c { background-color: #123; border-color: red }",
        ".c { background-color: transparent }",
        ".c { border-color: transparent }",
        ".c { border-color: red blue rgb(0 9 0 / 0.5) transparent }",
        ".t { background-color: #fed }",
        "body { background-color: #eef }",
    ];
    for css in STYLES {
        for color in colors {
            let what = format!("{css} to {color}");
            let (from, to) = (format!("{base} {css}"), format!("{base} {css} {color}"));
            let ([short, long], fresh) = patched_both_ways(&body, &from, &to, 300.0, true);
            assert_eq!(short.is_some(), long.is_some(), "{what}: whether it changes in place");
            let (Some((list, index)), Some((long_list, long_index))) = (short, long) else {
                continue;
            };
            assert_eq!(list.cmds, long_list.cmds, "{what}");
            same_index(&index, &long_index, &what);
            as_anew(&list, &fresh, &what);
        }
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
