//! Random changes to a live page (classes that place, float, pull, size and hide its boxes, the host's moves, text,
//! attributes, the window's width): each live frame draws what a fresh one does. One that doesn't says the fewest changes that show it.
//!
//! The changes come from a number, the seed, so that a run finds what the last one did. A test run tries a few, and the
//! checks before a release thousands: `RUIN_SEEDS=0..5000 cargo test -p ruin --lib random_changes`.

use super::*;

const CSS: &str = "body { margin: 6px; font-size: 14px; background: #eef }
    .abs { position: absolute } .rel { position: relative; top: 4px; left: 6px } .fix { position: fixed }
    .fl { float: left } .fr { float: right } .none { display: none }
    .blk { display: block } .con { display: contents } .ib { display: inline-block } .flex { display: flex }
    .grid { display: grid; grid-template-columns: auto auto } .col { display: flex; flex-direction: column }
    .wide { letter-spacing: 2px } .big { font-size: 20px } .pad { padding: 5px } .w60 { width: 60px }
    .tall { height: 60px } .h100 { height: 100% } .h60 { height: 60% } .mh { min-height: 50% } .xh { max-height: 40% }
    .bb { box-sizing: border-box; height: 50px; padding: 6px } .cen { text-align: center }
    .top5 { top: 5px } .r5 { right: 5px } .t10 { top: 10% } .vt { vertical-align: top } .z1 { z-index: 1 }
    .up { margin-top: -25px } .dn { margin-bottom: -1.5em } .lf { margin-left: -30% } .fade { transition: opacity 1s }
    .ab { align-items: baseline } .lb { align-items: last baseline } .ls { baseline-source: last }
    .oh { overflow: hidden } .op { opacity: .5 } .tr { transform: rotate(5deg) }
    [data-k] { background: #fc8 } [data-k='2'][title] { color: #c00 } :is([data-k], [lang]) b { color: #06c }
    [title] > [data-k] { letter-spacing: 1px } [lang]::before { content: '>' }
    [class~='abs'] { outline: 1px solid #0a0 } [hidden] { display: none } :not([data-k])[lang] { color: #080 }
    .box { border: 1px solid #88a; margin: 3px; background: #fff } .pic { width: 20px; background: #c33 }
    td, th { border: 1px solid #888 } .down { writing-mode: vertical-rl }
    .rtl { direction: rtl } .bo { unicode-bidi: bidi-override } .pt { unicode-bidi: plaintext }
    .crisp { -ruin-box-rendering: crisp-edges; margin-left: 1.3px } .part { width: 33.3%; padding: 1.6px; border: 1.7px solid }";
const PAGE: &str =
    "<div class='box flex' id='e0'><div id='e1'>one</div><div id='e2'>word<b id='e3' class='abs'>q</b> on</div>
    <div id='e4'>two<br>lines</div></div>
    <div class='box flex' id='e5'><div id='e6'>pic <svg id='e7' class='h100' width='20' viewBox='0 0 2 1'
      style='width:20px'><rect width='2' height='1' fill='#00c'/></svg> end</div><div id='e8'>two<br>lines</div></div>
    <div class='box' id='e9'>text <span id='e10'>one <i id='e11' class='abs'>two</i> three</span> <canvas id='e12'
      width='14' height='10' style='background:#c80'></canvas> <b id='e13' class='ib pic h60'>x</b> last</div>
    <table id='e14'><tr id='e15'><td id='e16'>cell <span id='e17'>in <i id='e18'>it</i></span></td>
      <th id='e19' rowspan=2>head <b id='e20' class='ib h100'>b</b></th></tr>
      <tr><td id='e21'>c <u id='e22'>u</u></td></tr></table>
    <div class='box grid' id='e23'><p id='e24'>para <button id='e25'>Go</button> <em id='e26' class='rel'>em</em></p>
      <div id='e27'>last</div></div>
    <div class='box' id='e28'>before <div id='e29'>a block</div> after</div>
    <div class='box flex' id='e30'><div id='e31'>one <b id='e32' class='ib h100'><span class='flex' id='e33'><span>two <i
      id='e34' class='ib h100'>three <u id='e35'>in</u></i> on</span></span></b> end</div><div id='e36'>last</div></div>
    <p class='box' id='e37'>Name: <span dir='rtl' class='pad' id='e38'><b class='box' id='e39'><br></b></span> <bdi class='pad'
      id='e40'>bdi <i class='pad' id='e41'>two<br></i></bdi><bdo dir='rtl' id='e42'>bdo <u id='e43'>x<br></u></bdo></p>
    <a id='e44'><strong id='e45'><div id='e46'>A block in two</div></strong></a>";
const ELEMENTS: usize = 47;
const CLASSES: [&str; 44] = [
    "abs", "rel", "fix", "fl", "fr", "blk", "con", "ib", "none", "flex", "grid", "col", "wide", "big", "tall", "h100",
    "h60", "mh", "xh", "pad", "bb", "w60", "cen", "top5", "r5", "t10", "oh", "op", "tr", "z1", "up", "dn", "lf",
    "fade", "box", "down", "rtl", "bo", "pt", "crisp", "part", "ab", "lb", "ls",
];
/// The elements that hold text alone, whose text can change.
const TEXTS: [usize; 14] = [1, 8, 11, 18, 21, 22, 26, 27, 29, 35, 36, 41, 43, 46];
const WORDS: [&str; 6] = [
    "Hi",
    "A longer text that wraps in a narrow box, surely",
    "tail ",
    "12345",
    "two words",
    "שלום, Ruin!",
];
const ATTRS: [(&str, Option<&str>); 12] = [
    ("data-k", Some("1")),
    ("data-k", Some("2")),
    ("data-k", None),
    ("title", Some("")),
    ("title", None),
    ("lang", Some("ja")),
    ("lang", None),
    ("hidden", Some("")),
    ("hidden", None),
    ("dir", Some("rtl")),
    ("dir", Some("ltr")),
    ("dir", None),
];

#[derive(Clone, Debug)]
enum Op {
    Class(usize, &'static str, bool),
    Text(usize, &'static str),
    Attr(usize, &'static str, Option<&'static str>),
    /// Moves it, as the host does, or puts it back.
    Move(usize, bool),
    Width(f32),
    /// Moves the window to a screen with so many pixels per CSS pixel.
    Screen(f32),
    /// Lays it out between updates.
    LayOut,
    Update,
}

/// Numbers that look random, the same ones each time (xorshift).
struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % n
    }

    fn of<T: Copy>(&mut self, all: &[T]) -> T {
        all[self.below(all.len())]
    }
}

fn changes(seed: u64) -> Vec<Op> {
    let mut r = Random(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut ops = vec![Op::Update];
    for _ in 0..12 {
        for _ in 0..1 + r.below(2) {
            ops.push(match r.below(14) {
                0..=6 => Op::Class(r.below(ELEMENTS), r.of(&CLASSES), r.below(3) > 0),
                7 | 8 => Op::Text(r.of(&TEXTS), r.of(&WORDS)),
                9 | 10 => {
                    let (name, value) = r.of(&ATTRS);
                    Op::Attr(r.below(ELEMENTS), name, value)
                }
                11 => Op::Move(r.below(ELEMENTS), r.below(3) > 0),
                12 => Op::Screen(r.of(&[1.0, 1.5, 2.0])),
                _ => Op::Width(r.of(&[300.0, 220.0, 420.0])),
            });
        }
        ops.push(Op::Update);
    }
    ops
}

/// Lays `doc` out and draws it, live, and says how many pixels are other than a fresh frame's.
pub(super) fn unlike_fresh(doc: &mut Document, size: Viewport) -> usize {
    doc.update(size);
    let live = doc.current().unwrap().clone();
    let fresh = doc.frame(size);
    if live.display_list == fresh.display_list {
        return 0;
    }
    // The same picture can be drawn from two lists, and edges may round otherwise.
    let (a, b) = (doc.render(&live, 1.0).pixels, doc.render(&fresh, 1.0).pixels);
    let unlike = |(a, b): &(&[u8], &[u8])| a.iter().zip(*b).any(|(a, b)| a.abs_diff(*b) > 8);
    let count = a.chunks(4).zip(b.chunks(4)).filter(unlike).count();
    if a.len() != b.len() {
        count.max(1)
    } else if count > 3 {
        count
    } else {
        0
    }
}

/// The first update in `ops` after which the live page draws other than a fresh one, and by how many pixels.
fn differs(ops: &[Op]) -> Option<(usize, usize)> {
    let mut doc = Document::from_html("random.html", &format!("<style>{CSS}</style>{PAGE}"));
    let mut size = Viewport {
        width: 300.0,
        height: 700.0,
        auto_height: false,
    };
    let element = |doc: &Document, i: usize| doc.element_by_id(&format!("e{i}"));
    for (at, op) in ops.iter().enumerate() {
        match *op {
            Op::Class(i, class, on) => {
                if let Some(n) = element(&doc, i) {
                    doc.set_class(n, class, on);
                }
            }
            Op::Text(i, text) => {
                if let Some(n) = element(&doc, i) {
                    doc.set_text(n, text);
                }
            }
            Op::Attr(i, name, value) => {
                if let Some(n) = element(&doc, i) {
                    doc.set_attr(n, name, value);
                }
            }
            Op::Move(i, on) => {
                if let Some(n) = element(&doc, i) {
                    doc.set_translate(n, on.then_some((9.0, 12.0)));
                }
            }
            Op::Width(w) => size.width = w,
            Op::Screen(dppx) => {
                doc.set_media_resolution(MediaResolution::dppx(dppx).unwrap());
            }
            Op::LayOut => _ = doc.lay_out_now(),
            Op::Update => {
                let count = unlike_fresh(&mut doc, size);
                if count > 0 {
                    return Some((at, count));
                }
            }
        }
    }
    None
}

/// `ops`, which differ, without those that they differ without too.
fn fewest(mut ops: Vec<Op>) -> Vec<Op> {
    let mut i = 0;
    while i + 1 < ops.len() {
        let mut fewer = ops.clone();
        fewer.remove(i);
        if differs(&fewer).is_some() {
            // One that was needed may not be any more.
            (ops, i) = (fewer, 0);
        } else {
            i += 1;
        }
    }
    ops
}

#[test]
fn a_live_page_draws_as_a_fresh_one_after_random_changes() {
    try_seeds(changes);
}

/// The same changes, each laid out by itself before the update.
#[test]
fn so_does_one_laid_out_between_its_updates() {
    let early = |op: Op| match op {
        Op::Update => vec![op],
        _ => vec![op, Op::LayOut],
    };
    try_seeds(|seed| changes(seed).into_iter().flat_map(early).collect());
}

fn try_seeds(changes: impl Fn(u64) -> Vec<Op>) {
    let asked = std::env::var("RUIN_SEEDS").unwrap_or_else(|_| "0..40".to_string());
    let (from, to) = asked.split_once("..").expect("RUIN_SEEDS is FROM..TO");
    let seeds = from.parse::<u64>().unwrap()..to.parse().unwrap();
    let mut wrong = Vec::new();
    for seed in seeds {
        let mut ops = changes(seed);
        let Some((at, _)) = differs(&ops) else { continue };
        ops.truncate(at + 1);
        let ops = fewest(ops);
        let (_, pixels) = differs(&ops).unwrap();
        wrong.push(format!(
            "seed {seed}: {pixels} pixels unlike a fresh frame's after {ops:?}"
        ));
        if wrong.len() == 5 {
            break;
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// What's drawn apart from the block it's in, as it's over the block after, is drawn with it once the host moves it: a
/// float, or anything where a negative margin has blocks overlap.
#[test]
fn a_block_the_host_starts_to_move_takes_what_is_in_it() {
    for (css, over) in [
        ("#in { float: left }", "a float"),
        (
            "#in { display: inline-block } #b { margin-top: -20px }",
            "an inline block",
        ),
        (
            "#in { position: relative } #b { margin-top: -20px }",
            "a positioned box",
        ),
    ] {
        let mut doc = Document::from_html(
            "moved.html",
            &format!(
                "<style>#in {{ width: 30px; height: 40px; background: #c00 }} #a {{ height: 40px; background: #08c }}
                 #b {{ height: 40px; background: #fc0 }} {css}</style><div id='a'><div id='in'></div></div><div id='b'></div>"
            ),
        );
        let size = Viewport {
            width: 200.0,
            height: 200.0,
            auto_height: false,
        };
        assert_eq!(unlike_fresh(&mut doc, size), 0);
        let a = doc.element_by_id("a").unwrap();
        for offset in [Some((50.0, 30.0)), Some((60.0, 20.0)), None, Some((5.0, 10.0))] {
            doc.set_translate(a, offset);
            assert_eq!(unlike_fresh(&mut doc, size), 0, "{over}, moved by {offset:?}");
        }
    }
}

/// An inline element with nothing in it but a float or a positioned box has a line of its own once it has an edge that
/// shows, and none without.
#[test]
fn an_inline_element_around_a_float_gets_and_loses_its_edges() {
    let mut wrong = Vec::new();
    for out in ["fix", "abs", "fr", "fl"] {
        for class in CLASSES {
            // The last with the element around it without a box, so that it's in the page's own.
            for (of, around) in [(44, false), (45, false), (45, true)] {
                let ops = [
                    Op::Class(44, "con", around),
                    Op::Class(46, out, true),
                    Op::Update,
                    Op::Class(of, class, true),
                    Op::Update,
                    Op::Class(of, class, false),
                    Op::Update,
                ];
                if let Some((at, pixels)) = differs(&ops) {
                    wrong.push(format!(
                        "{pixels} pixels unlike a fresh frame's after {:?}",
                        &ops[..=at]
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
