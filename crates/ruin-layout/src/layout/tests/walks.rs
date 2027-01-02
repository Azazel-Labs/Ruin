//! Ordinary boxes read out the short way against the whole of `Walk::collect` (see `layout::walk::plain`).

use super::*;
use crate::layout::walk::plain::{PLAIN, THE_LONG_WAY};

const BODY: &str = r#"<header class="bar"><b class="x">Title</b><button class="y">Menu</button></header>
<main><ul><li class="a">One <em class="x">two <i class="y">three</i></em> four</li><li class="b">Five</li>
    <li class="c"><p>Six</p><ol><li>Seven</li></ol></li></ul>
    <section class="grid"><div class="a">1</div><div class="b"><span class="x">2</span></div><div class="c">
        <div class="y">3</div></div></section>
    <p class="d">Text with <span class="x">a box <span class="y">in a box</span></span> and <img class="z"> more of it</p>
    <div class="empty"></div><input class="z" value="Typed"></main>
<footer class="d">The end <span class="z">of it</span></footer>"#;

const BASE: &str = ".bar { display: flex; gap: 4px } .grid { display: grid; grid-template-columns: 1fr 1fr 1fr }
    .y { padding: 1px 3px; border: 1px solid } img { width: 9px; height: 7px }";

const RULES: &[&str] = &[
    "",
    ".x { position: relative }",
    ".x { position: relative; z-index: 1 } .y { position: relative; z-index: -1 }",
    ".b { position: relative; z-index: 0 } .c { position: relative } .a { position: relative; z-index: 2 }",
    ".a { z-index: 3 } .b { z-index: -2 } .c { will-change: z-index }",
    ".x, .y { z-index: 1 }",
    ".y { position: absolute; margin: 3px }",
    ".y { position: absolute } .x { opacity: 0.5 } main { position: relative }",
    ".y { position: fixed } .c { transform: scale(2) }",
    ".c { opacity: 0.5 } .y { position: relative; z-index: 4 } .x { position: relative }",
    ".x { display: inline-block } .y { position: relative }",
    ".grid .a { order: 2 } .grid .c { order: -1 } .bar .y { order: -1 }",
    ".b { float: left }",
    "main { overflow: hidden; height: 60px } .d { margin-bottom: 90px }",
    ".c { overflow: auto; height: 20px } .y { position: absolute; z-index: 2 }",
    "main { columns: 2 }",
    ".grid { column-rule: 1px solid; gap: 3px }",
    ".grid { display: table } .a, .b, .c { display: table-cell }",
    ".bar { writing-mode: vertical-rl }",
    ".d { display: none } li { list-style: none }",
    "ul { list-style-position: inside } li { position: relative; margin: 0 0 2.3px 1.7px }",
    "body { display: flex; flex-direction: column } main { z-index: 1 } footer { z-index: -1 }",
];

#[test]
fn ordinary_boxes_read_out_as_the_whole_walk_has_them() {
    let mut engine = TextEngine::new();
    let mut plain = 0;
    for (i, rules) in RULES.iter().enumerate() {
        for (j, more) in RULES.iter().enumerate() {
            // Each by itself, and some of the pairs.
            if i > 0 && j > 0 && (i * 7 + j) % 5 != 0 {
                continue;
            }
            let css = format!("{BASE} {rules} {more}");
            for (width, auto_height) in [(300.0, false), (140.0, true)] {
                let viewport = Viewport {
                    auto_height,
                    ..fixed(width, 200.0)
                };
                let (tree, atoms, styles) = styled(BODY, &css, viewport);
                PLAIN.set(0);
                let mut lay_out = |long| {
                    THE_LONG_WAY.set(long);
                    let laid = Layouter::default().layout(&tree, &atoms, &styles, &mut engine, viewport, None);
                    THE_LONG_WAY.set(false);
                    laid
                };
                let short = lay_out(false);
                let n = PLAIN.get();
                let long = lay_out(true);
                assert_eq!(PLAIN.get(), n, "the long way is long");
                assert_same_layout(&short, &long, &css);
                assert!(i + j > 0 || n > 10, "{n} boxes were plain");
                plain += n;
            }
        }
    }
    assert!(plain > 1000, "{plain} boxes were plain");
}
