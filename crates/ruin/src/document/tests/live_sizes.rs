//! Boxes that are measured before they're laid out, or made wider without being laid out again, as a live page changes:
//! each live frame draws what a fresh one does. Most were found by changing pages at random (see `random_changes`) and
//! cut down to what shows it.

use super::random_changes::unlike_fresh;
use super::*;

/// Draws `body`, then makes each of `changes` (an element, what of it, and to what) and compares with a fresh frame.
/// The window's width is `width` of any element.
fn same(body: &str, changes: &[(&str, &str, &str)]) {
    let mut doc = Document::from_html("live-sizes.html", body);
    let mut size = Viewport {
        width: 420.0,
        height: 500.0,
        auto_height: false,
    };
    assert_eq!(unlike_fresh(&mut doc, size), 0, "{body} at first");
    for &(id, what, to) in changes {
        let element = |doc: &Document| doc.element_by_id(id).unwrap();
        match what {
            "width" => size.width = to.parse().unwrap(),
            "text" => {
                let n = element(&doc);
                doc.set_text(n, to);
            }
            _ => {
                let n = element(&doc);
                doc.set_attr(n, what, Some(to));
            }
        }
        let pixels = unlike_fresh(&mut doc, size);
        assert_eq!(
            pixels, 0,
            "pixels unlike a fresh frame's: {body} after {id} {what} {to}"
        );
    }
}

/// A box measured before it's laid out (a table's cell, a box in a flexible one, a float in text) isn't left as it was measured.
#[test]
fn boxes_measured_before_they_are_laid_out_draw_as_a_fresh_frame() {
    same(
        "one   <b id=e23><div id=e24 style='display:flex;height:90px'><div id=e26><b id=e27><div id=e28 style='display:inline-flex'>   some longer words that wrap </div></b>   g </div></div></b>",
        &[
            ("e23", "style", "max-width:70px"),
            ("e27", "style", "display:inline-block;overflow:hidden"),
            ("e27", "style", "display:inline-block;height:100%"),
        ],
    );
    same(
        "one   <b id=e17 style='position:absolute'><div id=e18 style='display:grid;grid-template-columns:1fr 60px'>o<div id=e20><b id=e21 style='display:inline-block'>one <b id=e25 style='display:inline-block;padding:3px'>g</b>  </b> a <b id=e29 style='display:block;position:absolute;border:1px solid red;max-height:100%'><div id=e32> some longer words that wrap </div></b> g </div></div></b>",
        &[("e25", "style", "display:inline-block;width:80%")],
    );
    same(
        "one one   <b id=e22 style='display:inline-grid;max-width:70px'><div id=e23 style='display:flex;flex-direction:column'><div id=e26> wide wide <span id=e35>g</span>    <b id=e38><div id=e39 style='display:table'>o  one two  </div></b>  </div></div></b>",
        &[("e35", "text", "b")],
    );
    same(
        "<body id=e0>  <b id=e31 style='float:left'><div id=e35><b id=e36><div id=e37 style='float:left'><div id=e39>o a   </div></div></b>  </div></b>  </body>",
        &[
            ("e36", "style", "width:50%"),
            ("e35", "style", "display:flex;flex-direction:column"),
            ("e0", "width", "300.0"),
        ],
    );
    same(
        "<body id=e0><div id=e1 style='display:flex;height:90px'><div id=e3><b id=e4 style='display:block'><div id=e5 style='display:inline-flex'>one two  some longer words that wrap  </div></b>    </div></div></body>",
        &[("e0", "width", "300.0"), ("e0", "width", "420.0")],
    );
    same(
        "<body id=e0><div id=e1 style='float:left'><div id=e6 style='display:flex;flex-direction:column'><div id=e9>o<b id=e10 style='float:left;width:50%'><div id=e11>wide wide</div></b>  </div></div>    </div></body>",
        &[("e0", "width", "300.0")],
    );
    same(
        "<div id=e4><i id=e7>g</i>  <b id=e19 style='position:absolute'><div id=e20><div id=e22>o<b id=e23 style='float:left;width:80%;direction:rtl'><div id=e24>o</div></b>    </div></div></b>  </div>",
        &[
            ("e20", "style", "display:flex;flex-direction:column"),
            ("e7", "text", "l l l l l l l l"),
        ],
    );
}

/// An inline block that gets or loses `overflow` sits on the line by its own last line, or by its bottom edge.
#[test]
fn an_inline_block_that_changes_overflow_draws_as_a_fresh_frame() {
    same(
        "<div id=e4>o<b id=e5 style='display:inline-block;overflow:hidden'><div id=e6 style='display:inline-flex'>  </div></b>    </div>",
        &[("e5", "style", "display:inline-block")],
    );
    same(
        "<div id=e4>o<b id=e5 style='display:inline-block;overflow:hidden'><div id=e6>    </div></b>  </div>",
        &[
            ("e6", "style", "display:inline-flex"),
            ("e5", "style", "display:inline-block"),
        ],
    );
    same(
        "<div id=e3>o<b id=e4 style='display:inline-block;overflow:hidden'><div id=e5 style='display:inline-flex'></div></b>  </div>",
        &[("e4", "style", "display:inline-block")],
    );
}

/// A box a wider window only made wider, with a share of its width in an inset or an inline table in it.
#[test]
fn boxes_made_wider_and_changed_draw_as_a_fresh_frame() {
    same(
        "<body id=e0><b id=e8 style='position:absolute;width:80%'><div id=e11><b id=e12 style='display:inline-block;position:relative;left:5%'>a</b>  </div></b>    </body>",
        &[("e0", "width", "180.0")],
    );
    same(
        "<body id=e0>  <b id=e16 style='position:absolute;height:100%;width:80%'><div id=e19><b id=e20 style='display:inline-table'><span id=e21>g</span></b>    </div></b>    </body>",
        &[("e0", "width", "180.0"), ("e21", "text", "l l l l l l l l")],
    );
    same(
        "<body id=e0><div id=e1 style='display:flex;flex-direction:column'><div id=e3><div id=e7><b id=e8 style='display:inline-table'><span id=e13>w</span>  </b>  </div>  </div></div></body>",
        &[("e0", "width", "300.0"), ("e13", "text", "l l l l l l l l")],
    );
}

/// Text beside a card with a percent height, and beside a float, as what's in it changes.
#[test]
fn text_beside_cards_and_floats_draws_as_a_fresh_frame() {
    same(
        "<style>body{margin:8px;font-size:16px;background:white}.row{display:flex;height:90px}.card{display:inline-block;height:100%;width:80px;background:gold}</style><div class='row'><div>Now: <b class='card'><div id='x'>ok</div></b></div></div>",
        &[("x", "text", "a longer status")],
    );
    same(
        "<style>body{margin:8px;font-size:16px;background:white}.row{display:flex;height:90px}.card{display:inline-block;height:100%;width:80px;background:gold}</style><div class='row'><div>Now: <b class='card'><div id='x'>a longer status</div></b></div></div>",
        &[("x", "text", "ok")],
    );
    same(
        "<style>body{margin:8px;font-size:16px;background:white}.row{display:flex;height:90px}.card{display:inline-block;height:100%;width:80px;background:gold}</style><div class='row'><div>Now: <b class='card'><div><span id='x'>ok</span></div></b></div></div>",
        &[("x", "text", "a longer status")],
    );
    same(
        "<style>body{margin:8px;font-size:16px;background:white}.row{display:flex;height:90px}.card{display:inline-block;height:100%;width:80px;background:gold}</style><div class='row' style='width:300px'><div style='flex:1'>Now: <b class='card'><div id='x'>ok</div></b></div></div>",
        &[("x", "text", "a longer status")],
    );
    same(
        "<style>body{margin:8px;font-size:16px;background:white}.row{display:flex;height:90px}.card{display:inline-block;height:100%;width:80px;background:gold}</style><div class='row' style='display:grid'><div>Now: <b class='card'><p id='x'>ok</p></b></div></div>",
        &[("x", "text", "a longer status")],
    );
    same(
        "<style>body{margin:8px;font-size:16px;background:white}.row{display:flex;height:90px}.card{display:inline-block;height:100%;width:80px;background:gold}</style><div class='row' style='display:grid'><div>Now: <button class='card'><div id='x'>ok</div></button></div></div>",
        &[("x", "text", "a longer status")],
    );
    same(
        "<style>body{margin:8px;font-size:16px;background:white}.row{display:flex;height:90px}.card{display:inline-block;height:100%;width:80px;background:gold}</style><div style='height:90px'>Now: <b class='card'><div id='x'>ok</div></b></div>",
        &[("x", "text", "a longer status")],
    );
    same(
        "<style>body{margin:8px;font-size:16px;background:white}.row{display:flex;height:90px}.card{display:inline-block;height:100%;width:80px;background:gold}</style><div class='row'><div>Now: <b class='card'><div id='x'>ok</div></b></div></div>",
        &[("x", "text", "fine")],
    );
    same(
        "<div style='float:left'>Inbox <span id='x'>xy</span></div><p>below</p>",
        &[("x", "text", "")],
    );
    same(
        "<div style='float:left'>Inbox <span id='x'>xy</span></div><p>below</p>",
        &[("x", "text", "much longer")],
    );
    same(
        "<div style='float:left' id='x'>Inbox</div><p>below</p>",
        &[("x", "text", "much longer")],
    );
    same(
        "<body><img style='float:left;width:20px;height:20px'><div style='float:left'>a <span id='x'>xy</span></div>text beside it",
        &[("x", "text", "much longer")],
    );
    same(
        "<div style='float:left'><div>Inbox <span id='x'>xy</span></div></div><p>below</p>",
        &[("x", "text", "much longer")],
    );
}

/// An inline block's last line is where the text beside it sits, whatever else is in that text.
#[test]
fn text_sits_on_the_last_line_of_an_inline_block_with_boxes_in_it() {
    let size = Viewport {
        width: 420.0,
        height: 500.0,
        auto_height: false,
    };
    let picture = |inside: &str| {
        let html = format!("<div>o<b style='display:inline-block'>{inside}</b></div>");
        let mut doc = Document::from_html("live-sizes.html", &html);
        let frame = doc.frame(size);
        doc.render(&frame, 1.0).pixels
    };
    let plain = picture("a<br>b");
    assert!(plain == picture("<i style='display:inline-block;font-style:normal'>a</i><br>b"));
    assert!(plain == picture("a<br>b<i style='position:absolute'></i>"));
}

/// A block with `overflow` in an inline block stands on the line by its bottom margin edge, not by the text in it.
#[test]
fn text_sits_by_the_edge_of_a_block_with_overflow_in_an_inline_block() {
    let size = Viewport {
        width: 420.0,
        height: 500.0,
        auto_height: false,
    };
    let picture = |outer: &str, inner: &str| {
        let html = format!(
            "<div>o<b style='display:inline-block;padding-bottom:20px;{outer}'><i style='width:30px;height:30px;overflow:hidden;{inner}'>a</i></b></div>"
        );
        let mut doc = Document::from_html("live-sizes.html", &html);
        let frame = doc.frame(size);
        doc.render(&frame, 1.0).pixels
    };
    for (height, margin) in [("30px", ""), ("50px", ";margin-bottom:20px")] {
        let block = picture("", &format!("display:block{margin}"));
        // An inline block's bottom margin edge is on the baseline.
        let inline = picture(&format!("height:{height}"), &format!("display:inline-block{margin}"));
        assert!(block == inline, "{height}");
    }
    // A flex or grid container isn't a block: the text in it is what's lined up.
    for display in ["flex", "grid", "inline-flex", "inline-grid"] {
        let shown = picture("", &format!("display:{display};overflow:visible"));
        assert!(picture("", &format!("display:{display}")) == shown, "{display}");
    }
}
