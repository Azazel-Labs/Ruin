use super::*;
use crate::paint::tests::draw_on;
use crate::style::media::{Environment, Screen};

/// A page's list on a grid of `columns` by `rows`, and the engine it was laid out with.
fn list(body: &str, css: &str, columns: usize, rows: usize) -> (DisplayList, TextEngine) {
    let environment = Environment {
        viewport: (columns as f32 * CELL.0, rows as f32 * CELL.1),
        screen: Screen {
            grid: true,
            ..Screen::default()
        },
        ..Environment::default()
    };
    let (list, _, engine) = draw_on(body, css, environment);
    (list, engine)
}

/// The cells of a page, on a dark terminal.
fn cells(body: &str, css: &str, columns: usize, rows: usize) -> Cells {
    let (list, mut engine) = list(body, css, columns, rows);
    let mut p = Painter::new();
    p.set_backdrop([12, 12, 12]);
    p.paint(&list, &mut engine, (columns, rows), 0).clone()
}

/// The screen's text, its last blank rows left out.
fn text(c: &Cells) -> Vec<String> {
    let mut rows: Vec<String> = (0..c.rows).map(|r| c.text(r)).collect();
    while rows.last().is_some_and(String::is_empty) {
        rows.pop();
    }
    rows
}

fn screen(body: &str, css: &str, columns: usize, rows: usize) -> Vec<String> {
    text(&cells(body, css, columns, rows))
}

#[test]
fn text_is_where_it_was_laid_out() {
    assert_eq!(
        screen("<p>Hello there, wide world</p>", "p { margin: 0 }", 12, 4),
        ["Hello there,", "wide world"]
    );
    // Sizes a screen has are one size here, and a little line height is none.
    assert_eq!(
        screen(
            "<h2>Title</h2><p>One<br>two</p>",
            "h2, p { margin: 0 } p { font-size: 13px; line-height: 1.5 }",
            12,
            4
        ),
        ["Title", "One", "two"]
    );
}

#[test]
fn borders_are_lines() {
    let css = "div { width: 6ch; border: 1px solid #888 }";
    assert_eq!(
        screen("<div>Hi</div>", css, 12, 4),
        ["┌──────┐", "│Hi    │", "└──────┘"]
    );
    let round = format!("{css} div {{ border-radius: 8px }}");
    assert_eq!(screen("<div>Hi</div>", &round, 12, 4)[0], "╭──────╮");
    let thick = format!("{css} div {{ border-width: 4px }}");
    assert_eq!(screen("<div>Hi</div>", &thick, 12, 4)[2], "┗━━━━━━┛");
    let double = format!("{css} div {{ border: 3px double #888 }}");
    assert_eq!(
        screen("<div>Hi</div>", &double, 12, 4),
        ["╔══════╗", "║Hi    ║", "╚══════╝"]
    );
    let side = "div { width: 6ch; border-left: 3px solid #888; border-bottom: 1px dashed #888 }";
    assert_eq!(screen("<div>Hi</div>", side, 12, 4), ["┃Hi", "┗╌╌╌╌╌╌"]);
}

#[test]
fn a_rule_is_a_line_too() {
    let css = "hr { margin: 0 } i { display: block; height: 1px; background: #888 }";
    assert_eq!(screen("a<hr>b<i></i>c", css, 4, 6), ["a", "────", "b", "────", "c"]);
}

#[test]
fn colors_and_attributes() {
    let c = cells(
        "<b>b</b><i>i</i><u>u</u><s>s</s><em>漢</em>",
        "body { background: #102030; color: #ffcc00 } b { background: #f00; color: #fff }",
        8,
        2,
    );
    let row = c.row(0);
    assert!(
        row[0].bold && row[0].color == [255; 3] && row[0].background == Some([255, 0, 0]),
        "{:?}",
        row[0]
    );
    assert!(row[1].italic && row[1].color == [255, 204, 0] && row[1].background == Some([16, 32, 48]));
    assert_eq!((row[2].underline, row[3].strike), (Underline::Single, true));
    assert_eq!((row[4].char, row[4].width, row[5].width), ('漢', 2, 0));
    assert_eq!(row[7].background, Some([16, 32, 48]));
    // See-through is the terminal's own.
    assert_eq!(cells("x", "", 2, 1).row(0)[1].background, None);
}

#[test]
fn what_is_drawn_over_text_hides_it() {
    let css = "div { position: absolute; left: 2ch; top: 0; width: 3ch; height: 1lh; background: #246 }";
    let body = "abcdefg<div>x</div>";
    assert_eq!(screen(body, css, 8, 1), ["abx  fg"]);
    // Half see-through, it's still there, dimmed.
    let half = format!("{css} div {{ background: rgba(0, 0, 0, 0.5) }}");
    let c = cells("abcdefg<div></div>", &format!("body {{ color: #fff }} {half}"), 8, 1);
    assert_eq!(c.text(0), "abcdefg");
    assert!(c.row(0)[3].color[0] < 200 && c.row(0)[0].color[0] == 255);
    // Faded out, neither shows.
    let gone = format!("{css} div {{ opacity: 0 }}");
    assert_eq!(screen(body, &gone, 8, 1), ["abcdefg"]);
}

#[test]
fn a_bar_is_filled_to_an_eighth_of_a_cell() {
    let css = "div { width: 4ch; height: 1lh; background: #333 } i { display: block; height: 1lh; width: 33px; \
               width: 45%; background: #0f0 }";
    let c = cells("<div><i></i></div>", css, 4, 1);
    // 45% of 32 pixels is a cell and three quarters.
    assert_eq!(c.text(0).trim_start(), "▊");
    assert_eq!(
        (c.row(0)[0].background, c.row(0)[1].color),
        (Some([0, 255, 0]), [0, 255, 0])
    );
    assert_eq!(c.row(0)[2].background, Some([51; 3]));
}

/// A painter that drew other frames draws the next one as a new one does.
#[test]
fn a_frame_after_others_is_a_fresh_one() {
    let css = "body { background: linear-gradient(#123, #456); color: #fff } div { border: 1px solid #888 }";
    let pages = [
        "<div>one</div><p>two</p>",
        "<div>one</div><p>ten</p>",
        "<div>one more</div><p>漢字</p>",
        "<div style='opacity: 0.5'>one more</div><p>漢字</p>",
        "<p>gone</p>",
    ];
    let mut kept = Painter::new();
    for body in pages {
        let (list, mut engine) = list(body, css, 20, 8);
        let now = kept.paint(&list, &mut engine, (20, 8), 0).clone();
        assert_eq!(now, *Painter::new().paint(&list, &mut engine, (20, 8), 0), "{body}");
    }
}

#[test]
fn big_letters_are_drawn_sharp() {
    let css = "p { margin: 0; font: bold 64px/64px sans-serif; color: #ff8000 } body { background: #101820 }";
    let c = cells("<p>LOH</p>", css, 20, 4);
    let mut covered = 0;
    for cell in &c.cells {
        // Each cell is of those two colors alone, and no mix of them.
        let of = [(cell.char != ' ').then_some(cell.color), cell.background];
        for color in of.into_iter().flatten() {
            assert!([[255, 128, 0], [16, 24, 32]].contains(&color), "{cell:?}");
        }
        assert!(" ▀▌▘▝▖▗▚".contains(cell.char), "{cell:?}");
        covered += usize::from(cell.char != ' ');
    }
    assert!(covered > 15, "{:?}", text(&c));
    // Fading, it's a picture as any other is.
    let c = cells(
        "<p>LOH</p>",
        &css.replace("margin: 0;", "margin: 0; opacity: 0.4;"),
        20,
        4,
    );
    assert!(c.cells.iter().any(|c| c.char != ' '), "{:?}", text(&c));
}
