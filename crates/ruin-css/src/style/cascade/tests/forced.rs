//! Forced colors: a page's colors give way to the player's theme.
use super::*;
use crate::style::computed::SvgFill;
use crate::style::media::{ContrastTheme, Environment, Preferences};
use crate::style::values::ColorValue;

const THEME: ContrastTheme = ContrastTheme {
    canvas: Color::rgba(0.0, 0.0, 0.2, 1.0),
    canvas_text: Color::rgba(1.0, 1.0, 0.8, 1.0),
    link_text: Color::rgba(0.0, 1.0, 1.0, 1.0),
    gray_text: Color::rgba(0.0, 1.0, 0.0, 1.0),
    highlight: Color::rgba(1.0, 0.0, 1.0, 1.0),
    highlight_text: Color::rgba(0.0, 0.2, 0.0, 1.0),
    button_face: Color::rgba(0.2, 0.0, 0.0, 1.0),
    button_text: Color::rgba(1.0, 0.8, 1.0, 1.0),
};

fn environment() -> Environment {
    Environment {
        preferences: Preferences {
            forced_colors: true,
            ..Preferences::default()
        },
        theme: Some(THEME),
        ..Environment::default()
    }
}

/// `html` with `css`, read with the theme's colors forced on it.
fn forced(html: &str, css: &str) -> Doc {
    let mut atoms = Atoms::default();
    let m = parse(SourceId(0), html, &mut atoms);
    let mut diags = m.diagnostics.clone();
    let mut sheets = Vec::new();
    for (css, origin) in [
        (crate::style::USER_AGENT_CSS, Origin::UserAgent),
        (crate::style::FORCED_CSS, Origin::UserAgent),
        (css, Origin::Author),
    ] {
        let source = SourceId(1 + sheets.len() as u32);
        sheets.push(parse_sheet(css, source, 0, origin, &mut atoms, &mut diags));
    }
    let mut index = RuleIndex::new(&sheets, (800.0, 600.0));
    index.update_media(&sheets, environment());
    let input = CascadeInput {
        tree: &m.tree,
        atoms: &mut atoms,
        sheets: &sheets,
        index: &index,
        source: SourceId(0),
        viewport: (800.0, 600.0),
        fonts: None,
    };
    let styles = compute(input, &mut diags);
    assert!(diags.is_empty(), "{diags:?}");
    Doc {
        tree: m.tree,
        atoms,
        styles,
        diags,
        sheets,
        index,
    }
}

fn background(d: &Doc, id: &str) -> Color {
    let style = d.by_id(id);
    style.background_color.resolve(style.color)
}

#[test]
fn a_pages_own_colors_give_way_to_the_theme() {
    let d = forced(
        "<div id='a'>Text <a id='link' href='x'>link</a><button id='b'>Go</button><b id='c'>c</b></div>",
        "#a { color: #888; background: #eee linear-gradient(red, blue); border: 2px solid #ccc;
              box-shadow: 0 0 4px black; text-shadow: 0 0 4px black }
         #link { color: red } #b { background: green; color: white }",
    );
    let a = d.by_id("a");
    assert_eq!(a.color, THEME.canvas_text);
    assert_eq!(background(&d, "a"), THEME.canvas);
    assert!(a.box_shadow.is_empty() && a.text_shadow.is_empty());
    assert_eq!(a.border_color[0].resolve(a.color), THEME.canvas_text);
    assert_eq!(d.by_id("link").color, THEME.link_text);
    assert_eq!(d.by_id("b").color, THEME.button_text);
    assert_eq!(background(&d, "b"), THEME.button_face);
    assert_eq!(d.by_id("c").color, THEME.canvas_text);
    // What draws nothing still draws nothing.
    assert_eq!(background(&d, "c").a, 0.0);
}

#[test]
fn a_page_may_choose_among_the_themes_colors() {
    let d = forced(
        "<div id='a'></div><div id='b'></div><div id='c'></div><div id='v'></div>",
        "#a { color: HighlightText; background: Highlight; border: 1px solid GrayText }
         #b { background: CanvasText; background: #123 }
         #c { background: rgb(0 0 0 / 40%) }
         #v { --c: Highlight; background: var(--c) }",
    );
    let a = d.by_id("a");
    assert_eq!(a.color, THEME.highlight_text);
    assert_eq!(background(&d, "a"), THEME.highlight);
    assert_eq!(a.border_color[0].resolve(a.color), THEME.gray_text);
    assert_eq!(background(&d, "b"), THEME.canvas, "the declaration that won named none");
    let c = background(&d, "c");
    assert_eq!((c.r, c.b, c.a), (THEME.canvas.r, THEME.canvas.b, 0.4));
    assert_eq!(background(&d, "v"), THEME.highlight);
}

#[test]
fn an_element_can_keep_its_own_colors() {
    let d = forced(
        "<div id='out'><div id='in'><b id='deep'></b></div><i id='keep'></i></div>",
        "#out { color: red }
         #in { forced-color-adjust: none; background: #ff0000 }
         #keep { forced-color-adjust: preserve-parent-color; color: blue }",
    );
    let red = Color::rgba(1.0, 0.0, 0.0, 1.0);
    assert_eq!(d.by_id("out").color, THEME.canvas_text);
    assert_eq!(d.by_id("in").color, red, "as though nothing were forced around it");
    assert_eq!(background(&d, "in"), red);
    assert_eq!(d.by_id("deep").color, red);
    assert_eq!(d.by_id("keep").color, Color::rgba(0.0, 0.0, 1.0, 1.0));
}

#[test]
fn a_drawing_keeps_the_colors_it_inherits_unless_it_says_otherwise() {
    let d = forced(
        "<div id='out'><svg><path id='kept'/></svg><svg class='auto'><path id='given'/><path id='own'/></svg></div>
         <svg class='auto'><path id='plain'/></svg><svg class='auto' id='canvas'><path id='same'/></svg>",
        "#out { fill: red; stroke: blue } .auto { forced-color-adjust: auto } #own { fill: Highlight; stroke: Canvas }
         #canvas { fill: Canvas }",
    );
    let paint = |id: &str| {
        let svg = &d.by_id(id).svg;
        (svg.fill.clone(), svg.stroke.clone())
    };
    let color = |c: Color| SvgFill::Color(ColorValue::Color(c));
    let text = SvgFill::Color(ColorValue::CurrentColor);
    let (red, blue) = (Color::rgba(1.0, 0.0, 0.0, 1.0), Color::rgba(0.0, 0.0, 1.0, 1.0));
    assert_eq!(paint("kept"), (color(red), color(blue)));
    assert_eq!(paint("given"), (text.clone(), text.clone()));
    assert_eq!(paint("own"), (color(THEME.highlight), color(THEME.canvas)));
    assert_eq!(
        paint("plain"),
        (text, SvgFill::None),
        "black, as no one said, may be the page's own color"
    );
    assert_eq!(paint("same").0, color(THEME.canvas));
}

#[test]
fn system_colors_follow_the_scheme_where_none_are_forced() {
    let d = doc(
        "<div id='l'></div><div id='d'></div>",
        "#l { color: CanvasText; background: Canvas } #d { color-scheme: dark; color: canvastext; background: CANVAS }",
    );
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    assert_eq!((d.by_id("l").color, background(&d, "l")), (Color::BLACK, Color::WHITE));
    assert_eq!(d.by_id("d").color, Color::WHITE);
    assert!(background(&d, "d").r < 0.2);
    assert!(matches!(d.by_id("d").background_color, ColorValue::Color(_)));
}
