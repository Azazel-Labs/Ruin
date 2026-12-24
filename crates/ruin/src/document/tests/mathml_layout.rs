//! Where a formula's parts go, by what the built-in math font's table says (its em is 1000 units, so at 100px an em
//! of 0.068 is 6.8px). conform/math compares many more with what Chrome does.

use crate::document::{Document, Viewport};
use crate::layout::Rect;

const VIEW: Viewport = Viewport {
    width: 1000.0,
    height: 1000.0,
    auto_height: false,
};

/// The boxes of the elements named `ids` in a page of `math`, set at 100px.
fn rects<const N: usize>(math: &str, ids: [&str; N]) -> [Rect; N] {
    let page = format!(
        "<html><head><style>body {{ margin: 0 }} math {{ font-size: 100px; display: block math }}</style></head>\
         <body>{math}</body></html>"
    );
    let mut doc = Document::from_html("math.html", &page);
    let frame = doc.frame(VIEW);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert!(frame.diagnostics.is_empty(), "{:?}", frame.diagnostics);
    ids.map(|id| {
        let n = doc.element_by_id(id).unwrap_or_else(|| panic!("no #{id}"));
        frame
            .layout
            .box_of(n)
            .unwrap_or_else(|| panic!("no box for #{id}"))
            .rect
    })
}

fn close(a: f32, b: f32) -> bool {
    // Boxes are snapped to whole pixels.
    (a - b).abs() <= 1.0
}

#[test]
fn a_row_sits_on_one_baseline() {
    let [a, b, row] = rects(
        r#"<math><mrow id="r"><mspace id="a" width="50px" height="60px" depth="20px"/><mspace id="b" width="30px" height="10px" depth="40px"/></mrow></math>"#,
        ["a", "b", "r"],
    );
    assert!(close(a.y + 60.0, b.y + 10.0), "{a:?} {b:?}");
    assert!(close(b.x, a.x + 50.0));
    assert!(close(row.w, 80.0) && close(row.h, 100.0), "{row:?}");
}

#[test]
fn a_space_that_is_a_character_takes_room() {
    let [a, b] = rects(
        "<math><mi id=\"a\">a</mi><mtext>\u{2009}</mtext><mi id=\"b\">b</mi></math>",
        ["a", "b"],
    );
    assert!(b.x - (a.x + a.w) > 5.0, "{a:?} {b:?}");
}

#[test]
fn padding_after_a_slanted_letter_is_not_counted_twice() {
    let [f, x] = rects(
        r#"<math><mi id="f" style="padding-right: 30px">f</mi><mi>x</mi><mspace id="x" width="5px" height="5px"/></math>"#,
        ["f", "x"],
    );
    let [g, y] = rects(
        r#"<math><mi id="f">g</mi><mi>x</mi><mspace id="x" width="5px" height="5px"/></math>"#,
        ["f", "x"],
    );
    // What's between the end of the first letter and the space is the same second letter.
    assert!(close(x.x - (f.x + f.w), y.x - (g.x + g.w)), "{f:?} {x:?} {g:?} {y:?}");
}

#[test]
fn a_stretched_brace_is_as_tall_as_its_ink() {
    let [brace, base] = rects(
        r#"<math display="block"><mover><mspace id="s" width="700px" height="50px"/><mo id="b">⏞</mo></mover></math>"#,
        ["b", "s"],
    );
    assert!(brace.w >= 699.0 && brace.h < 40.0, "{brace:?}");
    assert!(base.y - (brace.y + brace.h) < 40.0, "{brace:?} {base:?}");
}

#[test]
fn a_fraction_is_centered_with_its_bar_on_the_axis() {
    let [f, n, d] = rects(
        r#"<math display="block"><mfrac id="f"><mspace id="n" width="40px" height="100px"/><mspace id="d" width="100px" height="100px"/></mfrac></math>"#,
        ["f", "n", "d"],
    );
    // A pixel of padding on each side, as browsers have it.
    assert!(close(f.w, 102.0), "{f:?}");
    assert!(close(n.x + 20.0, d.x + 50.0), "{n:?} {d:?}");
    // The bar and the least gap on each side of it are between them.
    let between = d.y - (n.y + n.h);
    assert!(between > 6.8 && between < 60.0, "{between}");
}

#[test]
fn brackets_grow_to_what_they_hold_and_no_further() {
    let [open, inner, plain] = rects(
        r#"<math><mrow><mo id="o">(</mo><mspace id="i" width="20px" height="300px" depth="200px"/><mo>)</mo></mrow><mrow><mo id="p">(</mo><mi>x</mi><mo>)</mo></mrow></math>"#,
        ["o", "i", "p"],
    );
    assert!(open.h >= inner.h - 2.0, "{open:?} {inner:?}");
    assert!(plain.h < 150.0, "{plain:?}");
}

#[test]
fn a_bracket_that_isnt_stretchy_keeps_its_size() {
    let [o] = rects(
        r#"<math><mrow><mo id="o" stretchy="false">(</mo><mspace width="20px" height="300px" depth="200px"/></mrow></math>"#,
        ["o"],
    );
    assert!(o.h < 150.0, "{o:?}");
}

#[test]
fn operators_have_their_spaces_between_things_and_not_before_one() {
    let row = |s: &str| {
        let [a, b] = rects(
            &format!(r#"<math><mrow>{s}<mo id="a">-</mo><mspace id="b" width="10px" height="10px"/></mrow></math>"#),
            ["a", "b"],
        );
        b.x - (a.x + a.w)
    };
    // A medium space: four eighteenths of an em.
    assert!(close(
        row(r#"<mspace width="10px" height="10px"/><mi>a</mi>"#),
        400.0 / 18.0
    ));
    assert!(close(row(""), 0.0));
}

#[test]
fn scripts_go_beside_and_are_smaller() {
    let [x, sub, sup] = rects(
        r#"<math><msubsup><mi id="x">x</mi><mi id="i">x</mi><mi id="n">x</mi></msubsup></math>"#,
        ["x", "i", "n"],
    );
    assert!(sub.x >= x.x + x.w - 1.0 && sup.x >= x.x + x.w - 1.0);
    assert!(sup.y < x.y && sub.y + sub.h > x.y + x.h, "{x:?} {sub:?} {sup:?}");
    assert!((sub.h / x.h - 0.7).abs() < 0.05, "{} of {}", sub.h, x.h);
}

#[test]
fn a_sums_limits_go_over_and_under_it_on_a_line_of_its_own_and_beside_it_in_text() {
    let sum = |attr: &str| {
        rects(
            &format!(
                r#"<math {attr}><munderover><mo id="s">&#x2211;</mo><mn id="lo">0</mn><mi id="hi">n</mi></munderover></math>"#
            ),
            ["s", "lo", "hi"],
        )
    };
    let [s, lo, hi] = sum(r#"displaystyle="true""#);
    assert!(lo.y >= s.y + s.h && hi.y + hi.h <= s.y, "{s:?} {lo:?} {hi:?}");
    let [t, lo, hi] = sum("");
    assert!(lo.x >= t.x + t.w - 1.0 && hi.x >= t.x + t.w - 1.0);
    assert!(s.h > t.h * 1.2, "{} and {}", s.h, t.h);
}

#[test]
fn a_root_covers_what_is_under_it() {
    let [r, x, n] = rects(
        r#"<math><mroot id="r"><mspace id="x" width="200px" height="150px" depth="50px"/><mn id="n">3</mn></mroot></math>"#,
        ["r", "x", "n"],
    );
    assert!(r.y < x.y && r.y + r.h >= x.y + x.h, "{r:?} {x:?}");
    assert!(close(r.x + r.w, x.x + x.w));
    assert!(n.x + n.w < x.x, "{n:?}");
}

#[test]
fn a_tables_columns_are_as_wide_as_their_widest() {
    let [a, b, c, d] = rects(
        r#"<math><mtable>
            <mtr><mtd id="a"><mspace width="50px" height="20px"/></mtd><mtd id="b"><mspace width="10px" height="20px"/></mtd></mtr>
            <mtr><mtd id="c"><mspace width="20px" height="60px"/></mtd><mtd id="d"><mspace width="90px" height="20px"/></mtd></mtr>
        </mtable></math>"#,
        ["a", "b", "c", "d"],
    );
    assert!(close(a.w, c.w) && close(b.w, d.w), "{a:?} {b:?} {c:?} {d:?}");
    assert!(close(b.x, a.x + a.w) && close(c.y, a.y + a.h));
    assert!(close(c.h, d.h) && d.w > b.h);
}

#[test]
fn an_accent_goes_over_and_an_arrow_as_wide_as_what_it_is_on() {
    let [base, arrow] = rects(
        r#"<math><mover><mspace id="b" width="300px" height="50px"/><mo id="a">&#x2192;</mo></mover></math>"#,
        ["b", "a"],
    );
    // As near as the arrow's parts, which overlap by so much and no more, can be joined.
    assert!(arrow.w >= 299.0 && arrow.w < 320.0, "{arrow:?}");
    assert!(arrow.y + arrow.h <= base.y + 1.0);
}

#[test]
fn a_formula_is_on_its_lines_baseline() {
    let page = r#"<html><head><style>body { margin: 0; font-size: 20px }</style></head><body>
        <p>a <b id="b" style="display: inline-block; width: 10px; height: 10px"></b> <math><mspace id="m" width="10px" height="10px" depth="30px"/></math></p>
        </body></html>"#;
    let mut doc = Document::from_html("math.html", page);
    let frame = doc.frame(VIEW);
    let rect = |id| frame.layout.box_of(doc.element_by_id(id).unwrap()).unwrap().rect;
    let (b, m) = (rect("b"), rect("m"));
    assert!(close(b.y + 10.0, m.y + 10.0), "{b:?} {m:?}");
}
