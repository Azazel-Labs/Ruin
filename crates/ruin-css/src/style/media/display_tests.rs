use super::*;
use crate::style::token::tokenize;

fn matches(text: &str, env: Environment) -> bool {
    let q = QueryList::parse(&tokenize(text));
    assert_eq!(q.invalid, 0, "{text}");
    assert!(!q.unknown, "{text}");
    q.matches(env)
}

#[test]
fn display_features_describe_an_8_bit_srgb_screen_that_scrolls_and_updates_fast() {
    let env = Environment::from((800.0, 600.0));
    for (text, expected) in [
        ("(color)", true),
        ("(color: 8)", true),
        ("(min-color: 8)", true),
        ("(min-color: 9)", false),
        ("(color > 7)", true),
        ("(color-index)", false),
        ("(color-index: 0)", true),
        ("(min-color-index: 1)", false),
        ("(monochrome)", false),
        ("(monochrome: 0)", true),
        ("(max-monochrome: 0)", true),
        ("(grid)", false),
        ("(grid: 0)", true),
        ("(grid: 1)", false),
        ("(color-gamut)", true),
        ("(color-gamut: srgb)", true),
        ("(color-gamut: p3)", false),
        ("(color-gamut: rec2020)", false),
        ("(dynamic-range: standard)", true),
        ("(dynamic-range: high)", false),
        ("(overflow-block: scroll)", true),
        ("(overflow-block: paged)", false),
        ("(overflow-block: none)", false),
        ("(overflow-inline: scroll)", true),
        ("(overflow-inline: none)", false),
        ("(scripting: enabled)", true),
        ("(scripting: none)", false),
        ("(scripting: initial-only)", false),
        ("(update: fast)", true),
        ("(update: slow)", false),
        ("(update)", true),
        ("(shape)", true),
        ("(shape: rect)", true),
        ("(shape: round)", false),
        ("(display-mode)", true),
        ("(display-mode: standalone)", true),
        ("(display-mode: browser)", false),
        ("(forced-colors)", false),
        ("(forced-colors: none)", true),
        ("(prefers-contrast)", false),
        ("(prefers-contrast: no-preference)", true),
        ("(color-gamut: srgb) and (dynamic-range: standard)", true),
    ] {
        assert_eq!(matches(text, env), expected, "{text}");
    }
    for text in [
        "(min-color-gamut: srgb)",
        "(color: 8px)",
        "(grid: 2)",
        "(color-gamut: wide)",
        "(min-shape: round)",
        "(shape: square)",
    ] {
        let q = QueryList::parse(&tokenize(text));
        assert!(q.unknown || q.invalid > 0, "{text}");
        assert!(!q.matches(env), "{text}");
    }
}

#[test]
fn a_host_says_how_often_its_screen_updates_and_whether_its_round() {
    let on = |update, round| Environment {
        screen: Screen {
            update,
            round,
            ..Screen::default()
        },
        ..Environment::from((225.0, 225.0))
    };
    for (update, word) in [
        (UpdateRate::None, "none"),
        (UpdateRate::Slow, "slow"),
        (UpdateRate::Fast, "fast"),
    ] {
        for asked in ["none", "slow", "fast"] {
            assert_eq!(
                matches(&format!("(update: {asked})"), on(update, true)),
                asked == word,
                "{word}: {asked}"
            );
        }
        assert_eq!(matches("(update)", on(update, true)), word != "none");
    }
    assert!(matches("(shape: round) and (update: slow)", on(UpdateRate::Slow, true)));
    assert!(!matches("(shape: rect)", on(UpdateRate::Slow, true)));
}

#[test]
fn a_screen_without_colors_says_how_many_grays_it_has() {
    let env = Environment {
        screen: Screen {
            monochrome: 2,
            ..Screen::default()
        },
        ..Environment::from((800.0, 480.0))
    };
    for (text, expected) in [
        ("(monochrome)", true),
        ("(monochrome: 2)", true),
        ("(min-monochrome: 3)", false),
        ("(color)", false),
        ("(color: 0)", true),
        ("(color-gamut)", false),
        ("(color-gamut: srgb)", false),
        ("not (color)", true),
    ] {
        assert_eq!(matches(text, env), expected, "{text}");
    }
}

#[test]
fn a_terminal_is_a_grid() {
    let terminal = Environment {
        screen: Screen {
            grid: true,
            ..Screen::default()
        },
        ..Environment::from((640.0, 384.0))
    };
    for (text, expected) in [
        ("(grid)", true),
        ("(grid: 1)", true),
        ("(grid: 0)", false),
        ("not (grid)", false),
    ] {
        assert_eq!(matches(text, terminal), expected, "{text}");
    }
}

#[test]
fn host_contrast_forced_colors_and_display_mode_answer_queries() {
    for (contrast, more, less, custom) in [
        (Contrast::NoPreference, false, false, false),
        (Contrast::More, true, false, false),
        (Contrast::Less, false, true, false),
        (Contrast::Custom, false, false, true),
    ] {
        let env = Environment {
            preferences: Preferences {
                contrast,
                ..Preferences::default()
            },
            ..Environment::from((800.0, 600.0))
        };
        assert_eq!(matches("(prefers-contrast)", env), contrast != Contrast::NoPreference);
        assert_eq!(matches("(prefers-contrast: more)", env), more);
        assert_eq!(matches("(prefers-contrast: less)", env), less);
        assert_eq!(matches("(prefers-contrast: custom)", env), custom);
    }
    let forced = Environment {
        preferences: Preferences {
            forced_colors: true,
            ..Preferences::default()
        },
        ..Environment::from((800.0, 600.0))
    };
    assert!(matches("(forced-colors)", forced));
    assert!(matches("(forced-colors: active)", forced));
    assert!(!matches("(forced-colors: none)", forced));
    for (mode, text) in [
        (DisplayMode::Browser, "browser"),
        (DisplayMode::MinimalUi, "minimal-ui"),
        (DisplayMode::Standalone, "standalone"),
        (DisplayMode::Fullscreen, "fullscreen"),
        (DisplayMode::PictureInPicture, "picture-in-picture"),
        (DisplayMode::WindowControlsOverlay, "window-controls-overlay"),
    ] {
        let env = Environment {
            screen: Screen {
                display_mode: mode,
                ..Screen::default()
            },
            ..Environment::from((800.0, 600.0))
        };
        assert!(matches(&format!("(display-mode: {text})"), env), "{text}");
        let others = ["browser", "minimal-ui", "standalone", "fullscreen"]
            .iter()
            .filter(|o| **o != text && matches(&format!("(display-mode: {o})"), env))
            .count();
        assert_eq!(others, 0, "{text}");
    }
}

#[test]
fn device_size_is_the_hosts_screen_or_else_the_viewport() {
    let viewport = Environment::from((800.0, 600.0));
    for (text, expected) in [
        ("(device-width: 800px)", true),
        ("(min-device-width: 801px)", false),
        ("(device-height <= 600px)", true),
        ("(device-aspect-ratio: 4/3)", true),
        ("(min-device-aspect-ratio: 16/9)", false),
        ("(device-width)", true),
    ] {
        assert_eq!(matches(text, viewport), expected, "{text}");
    }
    let screen = Environment {
        screen: Screen {
            size: Some((1920.0, 1080.0)),
            ..Screen::default()
        },
        ..viewport
    };
    for (text, expected) in [
        ("(device-width: 1920px)", true),
        ("(width: 800px)", true),
        ("(min-device-width: 1000px)", true),
        ("(device-height: 1080px)", true),
        ("(device-aspect-ratio: 16/9)", true),
        ("(800px < device-width < 2000px)", true),
    ] {
        assert_eq!(matches(text, screen), expected, "{text}");
    }
}

#[test]
fn env_variables_read_the_hosts_insets_and_rects() {
    let mut v = Variables::default();
    assert_eq!(v.get("safe-area-inset-top"), Some(EnvValue::Px(0.0)));
    assert_eq!(v.get("keyboard-inset-height"), Some(EnvValue::Px(0.0)));
    assert_eq!(v.get("preferred-text-scale"), Some(EnvValue::Number(1.0)));
    assert_eq!(v.get("titlebar-area-x"), None);
    assert_eq!(v.get("unknown"), None);
    v.safe_area_inset = EdgeInsets {
        top: 1.0,
        right: 2.0,
        bottom: 3.0,
        left: 4.0,
    };
    v.safe_area_max_inset.bottom = 30.0;
    v.titlebar_area = Some(EnvRect {
        x: 80.0,
        y: 0.0,
        width: 600.0,
        height: 32.0,
    });
    v.keyboard = EnvRect {
        x: 0.0,
        y: 500.0,
        width: 800.0,
        height: 100.0,
    };
    for (name, value) in [
        ("safe-area-inset-top", 1.0),
        ("safe-area-inset-right", 2.0),
        ("safe-area-inset-bottom", 3.0),
        ("safe-area-inset-left", 4.0),
        ("safe-area-max-inset-bottom", 30.0),
        ("titlebar-area-x", 80.0),
        ("titlebar-area-width", 600.0),
        ("titlebar-area-height", 32.0),
        ("keyboard-inset-top", 500.0),
        ("keyboard-inset-bottom", 600.0),
        ("keyboard-inset-right", 800.0),
        ("keyboard-inset-height", 100.0),
    ] {
        assert_eq!(v.get(name), Some(EnvValue::Px(value)), "{name}");
    }
    v.text_scale = 1.3;
    assert_eq!(v.get("preferred-text-scale").unwrap().to_string(), "1.3");
    assert_eq!(v.get("keyboard-inset-top").unwrap().to_string(), "500px");
}

#[test]
fn a_screen_brighter_than_white_has_a_high_dynamic_range() {
    for high in [false, true] {
        let env = Environment {
            screen: Screen {
                high_dynamic_range: high,
                ..Screen::default()
            },
            ..Environment::from((800.0, 480.0))
        };
        assert_eq!(matches("(dynamic-range: high)", env), high);
        assert!(matches("(dynamic-range) and (dynamic-range: standard)", env));
    }
}
