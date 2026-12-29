//! What's under the pointer, found passing over the boxes it's nowhere near, is what looking into every box finds.

use super::*;
use crate::document::hit::EVERY_BOX;

const PAGE: &str = r#"<html><head><style>
  body { margin: 0; font: 12px/14px sans-serif }
  .grid { display: grid; grid-template-columns: repeat(6, 60px); gap: 6px; padding: 10px }
  .grid > * { width: 50px; height: 22px; background: #ddd }
  .out { white-space: nowrap; width: 12px }
  .down { height: 6px }
  .turn { transform: rotate(40deg) }
  .far { transform: translate(35px, 18px) }
  .own { translate: 10px 20px }
  .clip { overflow: hidden }
  .scroll { overflow: auto }
  .up { writing-mode: vertical-rl }
  .side { writing-mode: sideways-lr }
  .through { pointer-events: none }
  .gone { visibility: hidden }
  .rel { position: relative; left: 14px; top: 9px }
  .deep { transform-style: preserve-3d }
  .deep > b { transform: translateZ(4px) rotateY(20deg); display: block }
  .pad { padding: 8px; box-sizing: border-box }
  .fades { transition: background-color 1s }
  .fades.on { background: #48c }
  .moves { transition: transform 1s }
  .moves.on { transform: translate(60px, 30px) }
  li { display: list-item; list-style: square inside }
  .cut { clip-path: circle(9px) }
  .two { columns: 2; column-gap: 2px }
</style></head><body><div class="grid">
  <button>One</button><p class="out">Past its box</p><p class="down">Two lines of text here</p><div></div>
  <p class="turn">Turned</p><p class="far">Moved</p><p class="own" id="own">Own</p><p class="clip out">Clipped away</p>
  <p class="scroll" id="scroll">Some text that scrolls down and down in its box, a good way</p>
  <p class="up">Upright text</p><p class="side">Side</p><p class="through">Through</p><p class="gone">Gone</p>
  <p class="rel">Relative</p><p class="deep"><b>Deep</b></p><p class="deep">Flat</p><p class="pad">Pad</p>
  <button class="fades" id="fades">Fades</button><button class="moves" id="moves">Moves</button><li>Item</li>
  <p class="cut">Cut</p><p class="two">Text set in two columns</p><p>A <i>link</i> in it</p><p id="pushed">Pushed</p>
  <p><span></span></p><p class="out">מילים בעברית</p><p class="out turn">Out and turned</p><p class="far"></p>
</div></body></html>"#;

/// At points a few pixels apart all over the page, both ways.
fn compare(doc: &Document, when: &str) {
    let mut found = std::collections::HashSet::new();
    for y in (0..220).step_by(5) {
        for x in (0..460).step_by(4) {
            let (x, y) = (x as f32 + 0.5, y as f32 + 0.5);
            let quick = (doc.hit_test(x, y), doc.painted_at(x, y));
            EVERY_BOX.set(true);
            let every = (doc.hit_test(x, y), doc.painted_at(x, y));
            EVERY_BOX.set(false);
            assert_eq!(quick, every, "{when}, at {x}, {y}");
            found.extend(quick.1);
        }
    }
    assert!(found.len() > 24, "{when}: only {} elements", found.len());
}

#[test]
fn passing_over_far_boxes_finds_what_looking_into_every_box_does() {
    let mut doc = Document::from_html("hits.html", PAGE);
    let frame = |doc: &mut Document, time: f64, when: &str| {
        doc.set_time(time);
        let damage = doc.update(Viewport {
            width: 460.0,
            height: 240.0,
            auto_height: false,
        });
        doc.give_back_damage(damage);
        compare(doc, when);
    };
    frame(&mut doc, 0.0, "at rest");
    let [scroll, fades, moves, pushed] =
        ["scroll", "fades", "moves", "pushed"].map(|id| doc.element_by_id(id).unwrap());
    doc.set_class(fades, "on", true);
    frame(&mut doc, 0.1, "a color fades");
    assert!(doc.scroll_to(scroll, (0.0, 30.0)).changed());
    frame(&mut doc, 0.2, "scrolled");
    doc.set_class(moves, "on", true);
    frame(&mut doc, 0.3, "on its way");
    frame(&mut doc, 0.8, "further");
    frame(&mut doc, 3.0, "there");
    doc.set_translate(pushed, Some((40.0, -25.0)));
    frame(&mut doc, 3.1, "moved from code");
    doc.set_translate(pushed, None);
    frame(&mut doc, 3.2, "back");
}
