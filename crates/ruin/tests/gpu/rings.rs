//! Borders and box shadows are drawn as a ring around the inside they leave untouched: what's drawn matches the
//! CPU renderer, whatever the corners (round dials, which leave the square inside their circle, too), the sides'
//! widths and styles, the shadow's spread and offset, and moved by a scroll.

use ruin::document::{Document, Viewport};

use crate::common::*;

const HTML: &str = r#"<style>
body { margin: 0; background: #eee }
#scroll { position: absolute; left: 0; top: 0; width: 300px; height: 200px; overflow: auto }
#scroll > div { position: relative; margin: 10px; display: inline-block; vertical-align: top; background: #fffa }
.a { width: 80px; height: 50px; border: 3px solid #36c; border-radius: 4px }
.b { width: 70px; height: 60px; border-style: solid dashed dotted double; border-color: #c33 #3a3 #33c #aa3;
     border-width: 1px 6px 9px 4px; border-radius: 30px 4px 18px 0 }
.c { width: 60px; height: 40px; border: 2px solid black; border-radius: 50% }
.d { width: 90px; height: 30px; box-shadow: 3px 5px 7px 2px #000a; border-radius: 9px }
.e { width: 50px; height: 50px; box-shadow: -4px 0 12px -3px #c0c, 0 0 0 4px #0c0; border-radius: 25px 3px }
.f { width: 30px; height: 4px; border: 1.5px solid #f80; box-shadow: 0 0 2px #000 }
.g { width: 63px; height: 63px; border: 5px solid #fa0; border-radius: 50%; box-shadow: 0 0 14px 3px #036c,
     inset 0 0 6px #000 }
.h { width: 90px; height: 41px; border-radius: 50%; box-shadow: 2px 1px 9px #000c, inset 0 0 3px 2px #c0c }
.i { width: 70px; height: 52px; border: 7px double #333; border-radius: 26px 8px 40px 15px; box-shadow: 0 0 5px #000 }
#tall { height: 400px }
</style><div id="scroll"><div class="a"></div><div class="b"></div><div class="c"></div><div class="d"></div>
<div class="e"></div><div class="f"></div><div class="g"></div><div class="h"></div><div class="i"></div>
<div id="tall"></div></div>"#;

#[test]
fn rings_draw_what_whole_quads_do() {
    let Some(mut gpu) = gpu() else { return };
    let vp = Viewport {
        width: 300.0,
        height: 200.0,
        auto_height: false,
    };
    for scale in [1.0, 1.5] {
        let mut doc = Document::from_html("rings.html", HTML);
        doc.update(vp);
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        compare("rings", &mut doc, &mut gpu, vp, scale);
        // Scrolled, the boxes are moved by a transform, and their rings with them.
        let scroll = doc.element_by_id("scroll").unwrap();
        assert!(doc.scroll_to(scroll, (0.0, 37.5)).changed());
        compare("rings-scrolled", &mut doc, &mut gpu, vp, scale);
    }
}
