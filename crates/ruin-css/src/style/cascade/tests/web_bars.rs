//! `::-webkit-scrollbar` on a page of the web's.

use super::*;
use crate::style::computed::{BarBox, BarState};
use crate::style::sheet::{Place, parse_sheet_at};

fn page(html: &str, css: &str, web: bool) -> Doc {
    let mut atoms = Atoms::default();
    let m = parse(SourceId(0), html, &mut atoms);
    let mut diags = m.diagnostics.clone();
    let ua = parse_sheet(
        crate::style::USER_AGENT_CSS,
        SourceId(1),
        0,
        Origin::UserAgent,
        &mut atoms,
        &mut diags,
    );
    let place = Place::default().on_web(web);
    let author = parse_sheet_at(&place, css, SourceId(2), 0, Origin::Author, &mut atoms, &mut diags);
    let sheets = vec![ua, author];
    let index = RuleIndex::new(&sheets, (800.0, 600.0));
    let styles = compute(
        CascadeInput {
            tree: &m.tree,
            atoms: &mut atoms,
            sheets: &sheets,
            index: &index,
            source: SourceId(0),
            viewport: (800.0, 600.0),
            fonts: None,
        },
        &mut diags,
    );
    Doc {
        tree: m.tree,
        atoms,
        styles,
        diags,
        sheets,
        index,
    }
}

fn background(d: &Doc, id: &str, of: BarBox, state: BarState) -> Option<Color> {
    let style = d.by_id(id).web_bars()?.of(true, of, state)?;
    match style.background_color {
        ColorValue::Color(c) => Some(c),
        _ => None,
    }
}

const BOXES: &str = r#"<div id="a" class="list"></div><div id="b" class="list"></div><p id="p"></p>"#;

#[test]
fn rules_style_the_bars_of_what_scrolls() {
    let css = ".list { overflow-y: scroll }
        ::-webkit-scrollbar { width: 8px; height: 6px }
        ::-webkit-scrollbar-thumb { background-color: red }
        .list::-webkit-scrollbar-thumb:hover { background-color: blue }
        #b::-webkit-scrollbar { width: 20px; max-width: 14px }";
    let d = page(BOXES, css, true);
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    let thick = |id: &str| {
        let bars = d.by_id(id).web_bars().unwrap();
        [bars.thickness(true), bars.thickness(false)]
    };
    assert_eq!((thick("a"), thick("b")), ([8.0, 6.0], [14.0, 6.0]));
    assert!(d.by_id("p").web_bars().is_none());
    let (red, blue) = (Color::from_hex(0xff0000), Color::from_hex(0x0000ff));
    assert_eq!(background(&d, "a", BarBox::Thumb, BarState::Rest), Some(red));
    assert_eq!(background(&d, "a", BarBox::Thumb, BarState::Hover), Some(blue));
    assert_eq!(background(&d, "a", BarBox::Thumb, BarState::Active), Some(blue));
    assert_eq!(background(&d, "a", BarBox::Track, BarState::Rest), None);
}

#[test]
fn a_hidden_bar_takes_no_room() {
    let d = page(
        BOXES,
        ".list { overflow: scroll } #a::-webkit-scrollbar { display: none }",
        true,
    );
    let bars = d.by_id("a").web_bars().unwrap();
    assert_eq!(bars.thickness(true), 0.0);
    assert!(bars.of(true, BarBox::Lane, BarState::Rest).is_none());
    assert!(d.by_id("b").web_bars().is_none());
}

#[test]
fn the_standard_properties_win_and_parts_alone_do_nothing() {
    let css = ".list { overflow: scroll } ::-webkit-scrollbar { width: 8px }";
    for own in ["scrollbar-width: thin", "scrollbar-color: red blue"] {
        let d = page(BOXES, &format!("{css} #a {{ {own} }}"), true);
        assert!(d.by_id("a").web_bars().is_none(), "{own}");
        assert!(d.by_id("b").web_bars().is_some(), "{own}");
    }
    let thumb = ".list { overflow: scroll } ::-webkit-scrollbar-thumb { background: red }";
    assert!(page(BOXES, thumb, true).by_id("a").web_bars().is_none());
}

#[test]
fn an_ordinary_page_has_none_and_says_so_once() {
    let css = ".list { overflow: scroll } ::-webkit-scrollbar { width: 8px } ::-webkit-scrollbar-thumb { color: red }";
    let d = page(BOXES, css, false);
    assert!(d.by_id("a").web_bars().is_none());
    let codes: Vec<_> = d.diags.iter().map(|d| d.code).collect();
    assert_eq!(codes, ["unsupported-selector"]);
}

#[test]
fn nested_rules_layers_and_importance_count() {
    let css = "@layer base { .list::-webkit-scrollbar { width: 30px; height: 9px !important } }
        .list { overflow: scroll; &::-webkit-scrollbar { width: 8px; height: 4px } }";
    let d = page(BOXES, css, true);
    assert!(d.diags.is_empty(), "{:?}", d.diags);
    let bars = d.by_id("a").web_bars().unwrap();
    assert_eq!((bars.thickness(true), bars.thickness(false)), (8.0, 9.0));
}

#[test]
fn what_a_bar_cant_have_is_told() {
    let css = ".list { overflow: scroll }
        ::-webkit-scrollbar { width: 8px; opacity: 0.5 }
        ::-webkit-scrollbar-thumb { background-image: url(a.png); background-image: linear-gradient(red, blue) }
        ::-webkit-resizer { color: red }";
    let d = page(BOXES, css, true);
    assert_eq!(d.diags.len(), 3, "{:?}", d.diags);
}

#[test]
fn supports_tells_the_two_kinds_of_page_apart() {
    let css = "@supports selector(::-webkit-scrollbar-thumb) { #p { width: 7px } }";
    for web in [true, false] {
        let d = page(BOXES, css, web);
        let sized = matches!(&d.by_id("p").width, Size::Length(_));
        assert_eq!(sized, web);
        assert!(d.diags.is_empty(), "{:?}", d.diags);
    }
}

#[test]
fn a_class_changes_the_bars() {
    let css = ".list { overflow: scroll } .list::-webkit-scrollbar { width: 8px }
        .wide::-webkit-scrollbar { width: 16px } .far .list::-webkit-scrollbar { width: 4px }";
    let html = r#"<div id="o"><div id="a" class="list"></div></div>"#;
    let mut d = page(html, css, true);
    let thick = |d: &Doc| d.by_id("a").web_bars().unwrap().thickness(true);
    assert_eq!(thick(&d), 8.0);
    assert_eq!(d.add_class("a", "wide"), ["a"]);
    assert_eq!(thick(&d), 16.0);
    assert_eq!(d.add_class("o", "far"), ["a"]);
    assert_eq!(thick(&d), 4.0);
}
