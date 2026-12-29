use super::*;
use crate::Change;
use crate::document::{Contrast, EnvVariables, MediaPreferences, SystemAccent, UserSettings};
use crate::style::values::Color;

const NATIVE: &str = "<link rel='stylesheet' href='ruin:native'><p>Hi</p>";

fn page(html: &str) -> Document {
    let mut doc = Document::from_html("p", html);
    doc.load_links_with(|href| Err(href.to_owned()));
    doc
}

fn less_motion(on: bool) -> UserSettings {
    UserSettings {
        reduced_motion: Some(on),
        contrast: Some(if on { Contrast::More } else { Contrast::NoPreference }),
        ..UserSettings::default()
    }
}

#[test]
fn every_page_follows_the_users_settings_and_one_with_the_native_style_goes_dark() {
    let accent = SystemAccent::both(Color::from_hex(0x7a3b00));
    let now = UserSettings {
        reduced_motion: Some(true),
        contrast: Some(Contrast::More),
        color_scheme: Some(ColorScheme::Dark),
        accent: Some(accent),
        forced_colors: Some(true),
        contrast_theme: Some(ContrastTheme::DARK),
        text_scale: Some(1.25),
    };
    for (html, dark) in [(NATIVE, true), ("<p>Hi</p>", false)] {
        let mut doc = page(html);
        assert_eq!(doc.set_user_settings(now), Change::Changed);
        assert_eq!(doc.set_user_settings(now), Change::Unchanged);
        let follows = doc.media_preferences();
        assert!(follows.reduced_motion);
        assert_eq!(follows.contrast, Contrast::More);
        assert!(follows.forced_colors);
        assert_eq!(doc.contrast_theme(), Some(ContrastTheme::DARK));
        assert_eq!(follows.color_scheme == ColorScheme::Dark, dark, "{html}");
        assert_eq!(doc.system_accent(), accent);
        assert_eq!(doc.env_variables().text_scale, 1.25);
        // What the system has no word of stays.
        assert_eq!(doc.set_user_settings(UserSettings::default()), Change::Unchanged);
        assert_eq!(doc.media_preferences(), follows);
    }
    // The dark waits for the native style, over a reload too.
    let mut late = page("<p>Hi</p>");
    late.set_user_settings(now);
    let mut again = page("<p>Hi</p>");
    again.keep_state_from(&late);
    again.use_native_style();
    again.update(viewport());
    assert_eq!(again.media_preferences().color_scheme, ColorScheme::Dark);
}

#[test]
fn a_preview_of_another_system_keeps_that_systems_accent() {
    let mut doc = page(NATIVE);
    doc.set_platform(Platform::ALL.into_iter().find(|p| Some(*p) != Platform::here()));
    let usual = doc.system_accent();
    doc.set_user_settings(UserSettings {
        accent: Some(SystemAccent::both(Color::from_hex(0x7a3b00))),
        ..UserSettings::default()
    });
    assert_eq!(doc.system_accent(), usual);
}

#[test]
fn what_a_game_sets_itself_stays_when_the_system_says_otherwise() {
    let mut doc = page("<p>Hi</p>");
    let tell = |doc: &mut Document, on| {
        doc.set_user_settings(less_motion(on));
        let now = doc.media_preferences();
        (now.reduced_motion, now.contrast)
    };
    // A game with a switch of its own, on before the system says that its own is off.
    doc.set_media_preferences(MediaPreferences {
        reduced_motion: true,
        ..MediaPreferences::default()
    });
    assert_eq!(tell(&mut doc, false), (true, Contrast::NoPreference));
    assert_eq!(tell(&mut doc, true), (true, Contrast::More));
    // The contrast it left alone goes on following the system.
    assert_eq!(tell(&mut doc, false), (true, Contrast::NoPreference));
    // And its own text size, over a reload too.
    doc.set_env_variables(EnvVariables {
        text_scale: 2.0,
        ..doc.env_variables()
    });
    let mut again = page("<p>Hi</p>");
    again.keep_state_from(&doc);
    again.set_user_settings(UserSettings {
        text_scale: Some(1.5),
        ..less_motion(true)
    });
    assert_eq!(again.env_variables().text_scale, 2.0);
    assert_eq!(tell(&mut again, true), (true, Contrast::More));
}

#[test]
fn a_page_told_that_the_user_wants_less_motion_matches_a_fresh_frame() {
    let html = "<style>#c { width: 20px; height: 10px; background: red }
        @media (prefers-reduced-motion: reduce) { #c { width: 40px } }
        @media (prefers-contrast: more) { #c { background: black } }</style><div id='c'></div>";
    let mut doc = page(html);
    let c = doc.element_by_id("c").unwrap();
    for (on, width) in [(false, 20.0), (true, 40.0), (false, 20.0)] {
        doc.set_user_settings(less_motion(on));
        doc.update(viewport());
        assert_eq!(doc.element_rect(c).unwrap().w, width);
        let live = doc.current().unwrap().display_list.clone();
        assert_eq!(live, doc.frame(viewport()).display_list);
    }
}
