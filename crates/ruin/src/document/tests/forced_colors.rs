//! Forced colors over a live page: turned on and off, and with another theme, it's as a page opened that way.
use super::*;
use crate::Change;
use crate::document::{ContrastTheme, UserSettings};
use crate::style::values::Color;

const PAGE: &str = r##"<style>
    @property --p { syntax: "<color>"; inherits: true; initial-value: red }
    body { background: #eef; color: #223 }
    .card { background: #fff; border: 1px solid #ccc; box-shadow: 0 1px 3px black; transition: background-color 1s }
    .go { background: #0a5; color: white }
    .own { forced-color-adjust: none; background: #a00; color: white }
    .p { background: var(--p); transition: --p 1s }
    @keyframes glow { from { background-color: red } to { background-color: Highlight } }
    .glow { animation: glow 2s linear infinite }
    ::selection { background: yellow }
</style>
<div class="card" id="c">Text <a href="x">link</a> <button class="go">Go</button> <button disabled>No</button></div>
<input value="typed"><input placeholder="hint"><input type="checkbox" checked><input type="radio"><input type="range">
<select><option>One</option><option>Two</option></select><textarea>More</textarea>
<div class="own">Own <b>colors</b></div><div class="p" id="p">p</div><div class="glow">g</div><mark>marked</mark>
<svg width="20" height="20"><path d="M0 0H20V20Z" fill="red"/></svg>"##;

fn other() -> ContrastTheme {
    ContrastTheme {
        canvas: Color::from_hex(0x2d3236),
        highlight: Color::from_hex(0xa1bfde),
        ..ContrastTheme::DARK
    }
}

fn force(doc: &mut Document, on: bool) {
    let now = MediaPreferences {
        forced_colors: on,
        ..doc.media_preferences()
    };
    assert_eq!(doc.set_media_preferences(now), Change::Changed);
}

fn fill_behind(doc: &Document, id: &str) -> Color {
    let node = doc.element_by_id(id).unwrap();
    let style = doc.current().unwrap().styles.get(node).unwrap();
    style.background_color.resolve(style.color)
}

#[test]
fn forcing_colors_on_a_live_page_is_as_opening_it_so() {
    let mut doc = Document::from_html("forced.html", PAGE);
    let before = step(&mut doc, |_| ());
    assert_ne!(before, Damage::None);
    let plain = doc.current().unwrap().display_list.clone();
    step(&mut doc, |d| force(d, true));
    assert_eq!(fill_behind(&doc, "c"), ContrastTheme::LIGHT.canvas);
    step(&mut doc, |d| d.set_contrast_theme(Some(other())));
    assert_eq!(fill_behind(&doc, "c"), other().canvas);
    step(&mut doc, |d| {
        let p = d.element_by_id("p").unwrap();
        d.set_class(p, "card", true)
    });
    step(&mut doc, |d| {
        let p = d.element_by_id("p").unwrap();
        d.set_class(p, "card", false)
    });
    step(&mut doc, |d| d.set_contrast_theme(None));
    step(&mut doc, |d| force(d, false));
    assert_eq!(doc.current().unwrap().display_list, plain);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}

#[test]
fn the_players_contrast_theme_reaches_the_page_and_a_games_own_stays() {
    let mut doc = Document::from_html("forced.html", PAGE);
    let mut now = UserSettings {
        forced_colors: Some(true),
        contrast_theme: Some(other()),
        ..UserSettings::default()
    };
    assert_eq!(doc.set_user_settings(now), Change::Changed);
    assert_eq!(doc.set_user_settings(now), Change::Unchanged);
    doc.update(viewport());
    assert_eq!(fill_behind(&doc, "c"), other().canvas);
    let mut again = Document::from_html("forced.html", PAGE);
    again.keep_state_from(&doc);
    again.update(viewport());
    assert_eq!(fill_behind(&again, "c"), other().canvas);
    now.forced_colors = Some(false);
    assert_eq!(doc.set_user_settings(now), Change::Changed);
    doc.update(viewport());
    assert_eq!(fill_behind(&doc, "c"), Color::WHITE);
    // A game that has its own menu for it.
    assert_eq!(doc.set_contrast_theme(Some(ContrastTheme::DARK)), Change::Changed);
    now.contrast_theme = Some(ContrastTheme::LIGHT);
    doc.set_user_settings(now);
    assert_eq!(doc.contrast_theme(), Some(ContrastTheme::DARK));
}

#[test]
fn a_window_of_its_own_is_in_the_themes_color_and_a_page_over_a_game_stays_see_through() {
    for (on_canvas, color) in [(true, other().canvas), (false, Color::TRANSPARENT)] {
        let mut doc = Document::from_html("bare.html", "<html id='h'><p>Hi</p></html>");
        doc.set_on_canvas(on_canvas);
        doc.set_contrast_theme(Some(other()));
        force(&mut doc, true);
        step(&mut doc, |_| ());
        assert_eq!(fill_behind(&doc, "h"), color);
    }
}
