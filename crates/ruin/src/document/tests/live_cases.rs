//! Pages and changes that were once drawn live unlike a fresh page, or ended the app: each now draws what a fresh page
//! does after every change. They were found by random changes ([`super::random_changes`] makes more).
//!
//! A case is a page, then changes, separated by tabs: `id|style|declarations`, `id|text|new text`, `id|remove`,
//! `id|move|to|before which child`, `id|add|markup`, `id|class|names`, `|width|pixels`, `|bar|pixels` (scrollbars that
//! take room) and `|update`. `RUIN_CASES=FILE` tries a file's lines instead.

use super::random_changes::unlike_fresh;
use super::*;

/// How many pixels are unlike a fresh page's after the first change that draws any so, or 0.
fn wrong(case: &str) -> usize {
    let mut parts = case.split('\t');
    let mut doc = Document::from_html("case.html", parts.next().unwrap());
    let mut size = Viewport {
        width: 420.0,
        height: 500.0,
        auto_height: false,
    };
    let first = unlike_fresh(&mut doc, size);
    if first > 0 {
        return first;
    }
    for change in parts.chain(["|update"]) {
        let p: Vec<&str> = change.splitn(3, '|').collect();
        let node = |id: &str| doc.element_by_id(id).unwrap_or_else(|| panic!("no {id:?} in {case}"));
        match (p[1], p.get(2).copied().unwrap_or("")) {
            ("style", v) => {
                let n = node(p[0]);
                doc.set_attr(n, "style", Some(v));
            }
            ("class", v) => {
                let n = node(p[0]);
                doc.set_attr(n, "class", Some(v));
            }
            ("text", v) => {
                let n = node(p[0]);
                doc.set_text(n, v);
            }
            ("remove", _) => {
                let n = node(p[0]);
                doc.remove(n).unwrap();
            }
            ("add", v) => {
                let n = node(p[0]);
                doc.insert_html(n, None, v).unwrap();
            }
            ("move", v) => {
                let (to, at) = v.split_once('|').unwrap();
                let (n, to) = (node(p[0]), node(to));
                let before = doc.tree().children(to).nth(at.parse().unwrap()).filter(|&k| k != n);
                doc.move_node(n, to, before).unwrap();
            }
            ("width", v) => size.width = v.parse().unwrap(),
            ("bar", v) => {
                doc.set_scrollbar_width(v.parse().unwrap());
            }
            ("update", _) => {
                let count = unlike_fresh(&mut doc, size);
                if count > 0 {
                    return count;
                }
            }
            (other, _) => panic!("{other:?} isn't a change"),
        }
    }
    0
}

const CASES: &[&str] = &[
    // What was removed was the text beside a block, or what the page made for it.
    "<style>.a::before { content: 'b' }</style><div id=a class=a><p></p></div>\ta|class|",
    "<style>.a::after { content: 'b' }</style><div id=a class=a><p>x</p></div>\ta|class|\ta|class|a",
    "<style>[class]::before { content: '4'; padding: 4px } [hidden]{display:none}</style><div id=a class=a><p>t7</p><span hidden>x</span></div>\ta|class|",
    "<div id=a><div>one</div><button id=b>two</button></div>\tb|remove\ta|style|padding:4px\t|update",
    "<div id=a><div>one</div><button id=b>two</button></div>\tb|remove\ta|style|color:red\t|update",
    "<p>tex<span id=s><div id=b>tex</div></span>longer</p>\tb|remove\t|update",
    "<div>tex <a href=x><div id=b>tex</div></a> longer</div>\tb|remove\t|update",
    // Moved out of what's then removed, or into what it was in.
    "<div id=e0 style='display:flex'><div id=e2>one <b id=e3><span id=e4>some longer words that wrap</span></b></div></div>\te4|move|e0|1\te2|remove\t|update",
    "<body><div id=e0 style='display:flex'><div id=e2>one <b id=e3><div id=e6><b id=e7 style='writing-mode:vertical-rl'><canvas width=20 height=10></canvas></b></div></b></div></div>\te3|move|e0|2\te2|move|e3|0\t|update",
    "<body><div id=e0 style='display:flex'><div id=e2>one <div id=e3><div id=e6><b id=e7 style='writing-mode:vertical-rl'><b style='display:inline-block'>w</b></b></div></div></div></div>\te3|move|e0|2\te2|move|e3|0\t|update",
    // The block that made an inline element a box is gone from it.
    "<div>one <span><div id=e4>card</div></span> and <b id=e11 style='display:inline-flex'></b></div>\te4|move|e11|0\t|update",
    "<div>one <span><div id=e4>card</div></span> and <b id=e11 style='display:inline-block'></b></div>\te4|move|e11|0\t|update",
    // Text alone in a box that starts or stops clipping.
    "<div><div id=a style='display:inline-block;aspect-ratio:1'><span>g</span></div></div>\ta|style|display:inline-block;aspect-ratio:1;overflow:hidden\t|update\ta|style|display:inline-block;aspect-ratio:1",
    "<div id=e1 style='display:flex'>one wide wide<div id=e7>o<b id=e8 style='display:inline-block'>some longer words that wrap</b> wide wide   </div>  </div>\te7|style|display:flex\t|update\te8|style|display:inline-block;overflow:hidden;max-width:70px",
    "<div id=e1>wide wide<div id=e3>o  <b id=e15 style='display:inline-block'>one  some longer words that wrap   </b> wide wide </div></div>\te3|style|display:inline-flex\t|update\te15|style|display:inline-block;overflow:hidden;max-width:70px",
    "<table style='border:1px solid'><tr><td id=c style='overflow:auto;height:20px'><button>98.6%</button></td></tr><tr><td>second</td></tr></table>below\tc|style|aspect-ratio:2\t|update",
    "<div style='display:flex;flex-direction:column;align-items:start'><div id=c style='aspect-ratio:2'><button>98.6%</button></div><p>x</p></div>below\tc|style|aspect-ratio:2;overflow:hidden\t|update",
    "<div id=a>Open</div><p>below</p>\t|bar|15\t|update\ta|style|overflow:hidden;scrollbar-gutter:stable both-edges\t|update",
    "<div><button id=a>Open</button></div><textarea>x</textarea><p>below</p>\t|bar|15\t|update\ta|style|overflow:scroll\t|update",
    "<section id=a><span>x<input type=range><input></span></section><p>below</p>\t|bar|15\t|update\ta|style|overflow:scroll\t|update\t|width|300\t|update",
    "<div>one <b id=b style='display:inline-block;overflow:hidden'>g<canvas width=20 height=10 style='height:80%'></canvas></b></div>\tb|style|display:inline-block;aspect-ratio:2\t|update",
    "<div>one <b id=b style='display:inline-block;aspect-ratio:2'>g<canvas width=20 height=10 style='height:80%'></canvas></b></div>\tb|style|display:inline-block;aspect-ratio:2;overflow:hidden\t|update",
    "<div id=e3 style='display:flex'>one <b id=e4 style='contain:inline-size'>one <b id=e11 style='display:inline-block;overflow:hidden'><span id=e12>a much longer text than it had before</span></b> wide wide </b> wide wide one wide wide</div>\te11|style|display:inline-block;width:max-content\t|update",
    // A button whose text wraps, or is fitted to it, gets wider with more room.
    "<div style='display:flex;height:80px'><div style='height:100%'>lead <button style='display:block'><span id=sp>text</span></button> after</div></div><p>below</p>\tsp|text|one two three four five six seven\t|update\t|width|200\t|update\t|width|420\t|update",
    "<div style='display:flex;height:80px;width:80%'><div style='height:100%'>lead <button style='display:block'><span id=sp>text</span></button> after</div></div><p>below</p>\tsp|text|one two three four five six seven\t|update\t|width|200\t|update\t|width|420\t|update",
    "<div style='display:grid;grid-template-rows:80px'><div><p>lead</p><button style='display:block'>one two three four five six seven</button></div></div>\t|width|200\t|update\t|width|420\t|update",
    "<div style='display:grid;grid-template-rows:80px'><div><p>lead</p><button style='display:block;text-fit:shrink'>one two three four five six seven</button></div></div>\t|width|200\t|update\t|width|420\t|update",
    "<div style='display:grid;grid-template-rows:80px'><div><p>lead</p><button style='display:block;text-wrap:balance'>one two three four five six seven eight</button></div></div>\t|width|150\t|update\t|width|200\t|update\t|width|420\t|update",
    // Text that was beside a float isn't any more.
    "<div style='display:grid;align-items:baseline;grid-template-columns:auto 1fr'>base<div id=e1><div id=e2><div id=e3 style='float:left'><table><tr><td id=sp>text</td></tr></table></div>beside</div>beside</div></div>\tsp|text|x y\t|update",
    "<body><div id=e0 style='display:grid;align-items:baseline;grid-template-columns:auto 1fr;'><i>base</i><div id=e1 style='font-size:24px'><div id=e2 style='float:left;writing-mode:vertical-rl'><div id=e3 style='float:left;vertical-align:middle'><table><tr><td id=e4 style='position:relative;top:10%'><div id=e5 style='height:100%;overflow:auto;'><span id=sp>text</span></div></td><td id=e6 style='height:70px'>q</td></tr></table></div>beside</div>beside</div></div><p>below</p>\te2|style|max-height:40px\t|update\te6|style|writing-mode:vertical-rl\t|update\tsp|text|x y\t|update",
    "<div style='display:flex;align-items:baseline'>base<div style='width:60px'><div id=f style='float:left;width:30px;height:12px'></div>beside<br>it</div></div>\tf|style|display:none\t|update\tf|style|float:left;width:30px;height:12px\t|update",
    // How wide a table with a column in percentages can be goes by whether it's in a flex or grid container.
    "<div style='display:grid;justify-items:start'><div id=w style='width:300px'><table><tr><td><table style='background:teal'><tr><td style='width:20%'>one</td><td>two three</td></tr></table></td></tr></table></div></div>\tw|style|color:red\t|update\tw|style|width:300px\t|update",
    "<div style='float:left;display:grid'><div id=w><table><tr><td><table style='background:teal'><tr><td style='width:20%'>one</td><td>two three</td></tr></table></td></tr></table></div></div>\tw|style|position:absolute\t|update\tw|style|color:red\t|update",
    "<body><div id=e3 style='display:grid'><div id=e4 style='writing-mode:vertical-rl'><table id=e5 style='height:60px;'><table id=e6><td id=e7 style='height:50%;'></td></table></table></div></div> afterbeside</body>\te5|style|overflow:auto\t|update",
    "<body><div id=e0 style='float:left;'>lead <b id=e1 style='display:inline-table;'><i id=e2 style='display:table-cell;vertical-align:top'><div id=e3 style='display:grid;align-items:baseline;grid-template-columns:auto 1fr;'><i>base</i><div id=e4 style='writing-mode:vertical-rl'><table id=e5 style='height:60px;'><tr><td><table id=e6 style='height:100%;position:relative;top:10%'><tr><td id=e7 style='height:50%;'><span id=sp>text</span></td><td>two<br>x</td></tr></table></td></tr></table></div></div></i></b> after</div>beside<p>below</p>\te5|style|overflow:auto\t|update",
    // An inline element that scrolls has a box while it has text, for what's positioned in it.
    "<style>.tip::before{content:'';position:absolute}.on{overflow:auto}</style><span><b id=t class=tip>hello</b></span>\tt|class|tip on\t|update\tt|text|\t|update\tt|text|hello again\t|update",
    "<style>b::before{content:'';position:absolute}b{overflow:hidden}</style><p><b id=t>one</b> <b id=u></b></p>\tt|text|\tu|text|two\t|update\tt|text|three\tu|text|\t|update",
    // A box that starts to hold what's fixed in it.
    "<style>.x{transform:translate(0,0);overflow:hidden}</style><div style='position:absolute;width:2px;height:0'><div id=t><span style='position:fixed'>e</span></div></div>\tt|class|x\t|update\tt|class|\t|update",
    "<style>.x{will-change:transform;overflow:clip}</style><div style='position:absolute;width:2px;height:0'><div id=t><span style='position:fixed'>e</span></div></div>\tt|class|x\t|update\tt|class|\t|update",
    // Rows lined up by their first lines, as the lines move.
    "<div style='display:flex;align-items:baseline'>base<button id=b style='height:60px;width:80px'>one</button></div>\tb|text|one two three four\t|update\tb|text|x\t|update\tb|style|height:90px;width:80px\t|update",
    "<div style='display:grid;align-items:baseline;grid-template-columns:auto 1fr'>base<button id=b style='height:60px;width:80px'>one</button></div>\tb|text|one two three four\t|update\tb|text|x\t|update\tb|style|height:90px;width:80px\t|update",
    "<div style='display:grid;align-items:baseline;grid-template-columns:auto 1fr'><b id=a>base</b><div><div id=f style='float:left'>text</div>beside</div></div>\ta|text|a much longer text than it had\t|update\t|width|120\t|update\tf|text|x\t|update\t|width|420\t|update\tf|style|float:left;height:50px\t|update",
    "<div style='display:grid;align-items:baseline;grid-template-columns:50% 1fr;float:left'><b id=a style='font-size:30px'>X</b><div><i id=f style='float:left;width:30px;height:20px'></i>one two three</div></div>\tf|style|float:left;width:90px;height:20px\t|update\ta|text|wider than it was\t|update\t|width|90\t|update\t|width|420\t|update",
    // What's added to something hidden, or moved into it, isn't on the page yet.
    "<div id=e1></div><section id=e12 style='display:none'>office</section><p>below</p>\te12|add|<li>50%</li>\t|update\te1|text|50%\t|update\te12|style|\t|update",
    "<div id=e1></div><section id=e12 style='display:none'><p>x</p></section><ul><li id=l>one</li><li>two</li></ul>\tl|move|e12|0\t|update\te1|text|50%\t|update\te12|style|\t|update\tl|text|changed\t|update",
];

#[test]
fn live_pages_that_went_wrong_draw_as_fresh_ones() {
    let file = std::env::var("RUIN_CASES")
        .ok()
        .map(|f| std::fs::read_to_string(f).unwrap());
    let cases: Vec<&str> = match &file {
        Some(f) => f.lines().filter(|l| !l.is_empty()).collect(),
        None => CASES.to_vec(),
    };
    let mut found = Vec::new();
    for case in cases {
        match std::panic::catch_unwind(|| wrong(case)) {
            Ok(0) => {}
            Ok(n) => found.push(format!("{n} pixels: {case}")),
            Err(_) => found.push(format!("a panic: {case}")),
        }
    }
    assert!(found.is_empty(), "{} wrong\n{}", found.len(), found.join("\n"));
}
