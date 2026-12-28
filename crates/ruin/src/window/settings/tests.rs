use std::path::PathBuf;

use super::Settings;
#[cfg(any(windows, target_os = "macos"))]
use super::Watch;
use crate::document::{ColorScheme, Contrast, Document, MediaPreferences, Platform, SystemAccent};
use crate::style::values::Color;
use crate::window::{Input, Options, Page};

#[test]
fn a_page_follows_the_users_settings() {
    let page = |html: &str, options| Page::new(PathBuf::from("no-such-page"), options, Document::from_html("p", html));
    let native = "<link rel='stylesheet' href='ruin:native'><p>Hi</p>";
    let accent = SystemAccent::both(Color::from_hex(0x7a3b00));
    let now = Settings {
        accent: Some(accent),
        text_scale: Some(1.25),
        reduced_motion: Some(true),
        scheme: Some(ColorScheme::Dark),
        more_contrast: Some(true),
    };
    for (html, options, still, dark) in [
        (native, Options::default(), true, true),
        // Any page can be still, but only one that says it can be dark is.
        ("<p>Hi</p>", Options::default(), true, false),
        (
            native,
            Options {
                media_preferences: Some(MediaPreferences::default()),
                ..Options::default()
            },
            false,
            false,
        ),
    ] {
        let mut page = page(html, options);
        page.doc.load_links_with(|_| Err(String::new()));
        page.input(Input::Settings(now));
        page.follow_scheme();
        assert_eq!(page.doc.system_accent(), accent);
        assert_eq!(page.doc.env_variables().text_scale, 1.25);
        let follows = page.doc.media_preferences();
        assert_eq!(follows.reduced_motion, still, "{html}");
        assert_eq!(follows.color_scheme == ColorScheme::Dark, dark, "{html}");
        assert_eq!(follows.contrast == Contrast::More, still, "{html}");
    }
    // A preview of another system keeps that system's accent.
    let mut other = page(native, Options::default());
    let platform = Platform::ALL.into_iter().find(|p| Some(*p) != Platform::here());
    other.doc.set_platform(platform);
    let usual = other.doc.system_accent();
    other.input(Input::Settings(now));
    assert_eq!(other.doc.system_accent(), usual);
}

#[test]
fn what_an_app_sets_itself_stays_when_the_system_says_otherwise() {
    let mut page = Page::new(
        PathBuf::from("no-such-page"),
        Options::default(),
        Document::from_html("p", "<p>Hi</p>"),
    );
    let tell = |page: &mut Page, on| {
        page.input(Input::Settings(Settings {
            reduced_motion: Some(on),
            more_contrast: Some(on),
            ..Settings::default()
        }));
        page.follow_scheme();
        let now = page.doc.media_preferences();
        (now.reduced_motion, now.contrast)
    };
    // A game with a setting of its own, on before the system says that its own is off.
    page.doc.set_media_preferences(MediaPreferences {
        reduced_motion: true,
        ..MediaPreferences::default()
    });
    assert_eq!(tell(&mut page, false), (true, Contrast::NoPreference));
    assert_eq!(tell(&mut page, true), (true, Contrast::More));
    // The contrast it left alone goes on following the system.
    assert_eq!(tell(&mut page, false), (true, Contrast::NoPreference));
}

#[cfg(windows)]
#[test]
fn windows_tells_its_settings_once_until_one_changes() {
    let watch = Watch::new(|| ()).expect("every Windows Ruin runs on has them");
    let now = watch.news().expect("not read yet");
    assert!(now.accent.is_some());
    assert!(now.text_scale.is_some_and(|s| (1.0..=2.25).contains(&s)));
    assert!(now.reduced_motion.is_some());
    assert_eq!(watch.news(), None);
}

/// A Mac's are read as the window opens, and again once it's back in front.
#[cfg(target_os = "macos")]
#[test]
fn a_macs_settings_are_read_again_once_its_window_is_back() {
    let watch = Watch::new(|| ()).expect("every Mac has them");
    let now = watch.news().expect("not read yet");
    assert!(now.accent.is_some() && now.reduced_motion.is_some());
    assert_eq!(watch.news(), None);
    watch.back();
    assert_eq!(watch.news(), Some(now));
}

#[cfg(target_os = "linux")]
#[test]
fn a_linux_desktop_with_no_accent_picked_has_the_usual_one() {
    use super::portal::accent;
    let picked = SystemAccent::both(Color::rgba(1.0, 0.5, 0.0, 1.0));
    assert_eq!(accent((1.0, 0.5, 0.0)), Some(picked));
    assert_eq!(accent((-1.0, -1.0, -1.0)), None);
}
