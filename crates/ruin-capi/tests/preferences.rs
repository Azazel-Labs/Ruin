//! Host preference mutation, validation and reload through the C boundary.
#![allow(unsafe_code)]
use ruin_capi::ffi::RUIN_UNCHANGED;
use ruin_capi::ffi::{RUIN_CHANGE_FAILED, RUIN_CHANGED, ruin_last_status};
use ruin_capi::{document::*, ffi::*, preferences::*};

#[test]
fn a_page_can_tell_a_round_screen_and_one_thats_seldom_drawn() {
    use ruin_capi::environment::*;
    let html = "<style>p { width: 10px } @media (shape: round) { p { width: 20px } }
        @media (update: slow) { p { width: 30px } }</style><p id=p>Hi</p>";
    // SAFETY: the document is live until it's freed, and the strings are as long as they say.
    unsafe {
        let d = ruin_document_from_html(RuinStr::of(html));
        let p = ruin_document_element(d, RuinStr::of("p"));
        let width = |update, round| {
            assert_ne!(
                ruin_document_set_screen_kind(
                    d,
                    update,
                    if round {
                        RUIN_SCREEN_SHAPE_ROUND
                    } else {
                        RUIN_SCREEN_SHAPE_RECT
                    }
                ),
                RUIN_CHANGE_FAILED
            );
            ruin_document_update(d, 200, 200, 1.0);
            let mut rect = RuinRect::default();
            assert_eq!(ruin_document_element_rect(d, p, &mut rect), RUIN_OK);
            rect.width
        };
        assert_eq!(width(RUIN_UPDATE_FAST, false), 10.0);
        assert_eq!(width(RUIN_UPDATE_FAST, true), 20.0);
        assert_eq!(width(RUIN_UPDATE_SLOW, true), 30.0);
        assert_eq!(
            ruin_document_set_screen_kind(d, 9, RUIN_SCREEN_SHAPE_ROUND),
            RUIN_CHANGE_FAILED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        // The rest of the screen is as it was.
        assert_eq!(ruin_document_media_screen(d), RuinMediaScreen::default());
        ruin_document_free(d);
    }
}

#[test]
fn c_preferences_restyle_validate_and_survive_reload() {
    // SAFETY: documents remain live until freed; all C literals and output rectangles are valid.
    unsafe {
        let html = "<style>#c {width:10px;height:10px} @media (prefers-color-scheme:dark) {#c {width:30px}} @media (prefers-reduced-motion:reduce) {#c {height:40px}} @media (prefers-contrast:more) and (forced-colors) {#c {margin-left:5px}}</style><div id='c'></div>";
        let d = ruin_document_from_html(RuinStr::of(html));
        let next = ruin_document_from_html(RuinStr::of(html));
        assert!(!d.is_null() && !next.is_null());
        assert_eq!(ruin_document_media_preferences(d), RuinMediaPreferences::default());
        let c = ruin_document_element(d, RuinStr::of("c"));
        let mut rect = RuinRect::default();
        ruin_document_update(d, 800, 600, 1.0);
        assert_eq!(ruin_document_element_rect(d, c, &mut rect), RUIN_OK);
        assert_eq!((rect.width, rect.height), (10.0, 10.0));
        let preferences = RuinMediaPreferences {
            color_scheme: RUIN_COLOR_SCHEME_DARK,
            reduced_motion: true,
            contrast: RUIN_CONTRAST_MORE,
            forced_colors: true,
        };
        assert_eq!(ruin_document_set_media_preferences(d, preferences), RUIN_CHANGED);
        ruin_document_update(d, 800, 600, 1.0);
        assert_eq!(ruin_document_element_rect(d, c, &mut rect), RUIN_OK);
        assert_eq!((rect.x, rect.width, rect.height), (5.0, 30.0, 40.0));
        assert_eq!(
            ruin_document_set_media_preferences(
                d,
                RuinMediaPreferences {
                    color_scheme: 99,
                    ..RuinMediaPreferences::default()
                }
            ),
            RUIN_CHANGE_FAILED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(
            ruin_document_set_media_preferences(
                d,
                RuinMediaPreferences {
                    contrast: 9,
                    ..RuinMediaPreferences::default()
                }
            ),
            RUIN_CHANGE_FAILED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(ruin_document_media_preferences(d), preferences);
        assert_eq!(ruin_document_keep_state_from(next, d), RUIN_OK);
        assert_eq!(ruin_document_media_preferences(next), preferences);
        ruin_document_update(next, 800, 600, 1.0);
        let nc = ruin_document_element(next, RuinStr::of("c"));
        assert_eq!(ruin_document_element_rect(next, nc, &mut rect), RUIN_OK);
        assert_eq!((rect.width, rect.height), (30.0, 40.0));
        assert_eq!(
            ruin_document_set_media_preferences(d, RuinMediaPreferences::default()),
            RUIN_CHANGED
        );
        ruin_document_update(d, 800, 600, 1.0);
        assert_eq!(ruin_document_element_rect(d, c, &mut rect), RUIN_OK);
        assert_eq!((rect.width, rect.height), (10.0, 10.0));
        assert_eq!(
            ruin_document_set_media_preferences(std::ptr::null_mut(), preferences),
            RUIN_CHANGE_FAILED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_NULL);
        assert_eq!(
            ruin_document_media_preferences(std::ptr::null_mut()),
            RuinMediaPreferences::default()
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_NULL);
        ruin_document_free(d);
        ruin_document_free(next);
    }
}

#[test]
fn c_system_accent_restyles_validates_and_survives_reload() {
    // SAFETY: documents remain live until freed; all C literals are valid.
    unsafe {
        let html = "<style>#c {width:10px;height:10px;background:AccentColor}</style><div id='c'></div>";
        let d = ruin_document_from_html(RuinStr::of(html));
        let next = ruin_document_from_html(RuinStr::of(html));
        ruin_document_update(d, 100, 100, 1.0);
        assert_eq!(ruin_document_set_system_accent(d, 0x11_2233, 0x44_5566), RUIN_CHANGED);
        assert!(ruin_document_update(d, 100, 100, 1.0) != RUIN_DAMAGE_NONE);
        assert_eq!(ruin_document_set_system_accent(d, 0x100_0000, 0), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(
            ruin_document_set_system_accent(std::ptr::null_mut(), 0, 0),
            RUIN_CHANGE_FAILED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_NULL);
        assert_eq!(ruin_document_keep_state_from(next, d), RUIN_OK);
        ruin_document_free(d);
        ruin_document_free(next);
    }
}

#[test]
fn c_screen_and_env_variables_restyle_validate_and_survive_reload() {
    use ruin_capi::environment::*;
    // SAFETY: documents remain live until freed; all C literals and output rectangles are valid.
    unsafe {
        let html = "<style>#c {width:env(safe-area-inset-left, 7px);height:env(titlebar-area-height, 9px)} @media (display-mode: fullscreen) and (min-device-width: 1000px) {#c {margin-left:3px}}</style><div id='c'></div>";
        let d = ruin_document_from_html(RuinStr::of(html));
        let next = ruin_document_from_html(RuinStr::of(html));
        assert!(!d.is_null() && !next.is_null());
        assert_eq!(ruin_document_media_screen(d), RuinMediaScreen::default());
        let unset = RuinEnvVariables {
            text_scale: 1.0,
            ..RuinEnvVariables::default()
        };
        assert_eq!(ruin_document_env_variables(d), unset);
        // Zeroed variables stand for the usual text size.
        assert_eq!(
            ruin_document_set_env_variables(d, RuinEnvVariables::default()),
            RUIN_UNCHANGED
        );
        assert_eq!(ruin_document_env_variables(d), unset);
        let c = ruin_document_element(d, RuinStr::of("c"));
        let mut rect = RuinRect::default();
        ruin_document_update(d, 800, 600, 1.0);
        assert_eq!(ruin_document_element_rect(d, c, &mut rect), RUIN_OK);
        assert_eq!((rect.x, rect.width, rect.height), (0.0, 0.0, 9.0));
        let screen = RuinMediaScreen {
            display_mode: RUIN_DISPLAY_MODE_FULLSCREEN,
            width: 1920.0,
            height: 1080.0,
        };
        let variables = RuinEnvVariables {
            safe_area_inset: RuinEdgeInsets {
                left: 20.0,
                ..RuinEdgeInsets::default()
            },
            has_titlebar_area: true,
            titlebar_area: RuinRect {
                x: 0.0,
                y: 0.0,
                width: 700.0,
                height: 30.0,
            },
            text_scale: 1.5,
            ..RuinEnvVariables::default()
        };
        assert_eq!(ruin_document_set_media_screen(d, screen), RUIN_CHANGED);
        assert_eq!(ruin_document_set_env_variables(d, variables), RUIN_CHANGED);
        ruin_document_update(d, 800, 600, 1.0);
        assert_eq!(ruin_document_element_rect(d, c, &mut rect), RUIN_OK);
        assert_eq!((rect.x, rect.width, rect.height), (3.0, 20.0, 30.0));
        let bad = RuinMediaScreen {
            display_mode: 99,
            ..screen
        };
        assert_eq!(ruin_document_set_media_screen(d, bad), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        let bad = RuinMediaScreen { width: -1.0, ..screen };
        assert_eq!(ruin_document_set_media_screen(d, bad), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        let mut bad = variables;
        bad.keyboard.height = f32::NAN;
        assert_eq!(ruin_document_set_env_variables(d, bad), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        let mut bad = variables;
        bad.text_scale = -1.0;
        assert_eq!(ruin_document_set_env_variables(d, bad), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(ruin_document_media_screen(d), screen);
        assert_eq!(ruin_document_env_variables(d), variables);
        assert_eq!(ruin_document_keep_state_from(next, d), RUIN_OK);
        assert_eq!(ruin_document_media_screen(next), screen);
        assert_eq!(ruin_document_env_variables(next), variables);
        assert_eq!(
            ruin_document_set_env_variables(std::ptr::null_mut(), variables),
            RUIN_CHANGE_FAILED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_NULL);
        assert_eq!(
            ruin_document_env_variables(std::ptr::null_mut()),
            RuinEnvVariables::default()
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_NULL);
        ruin_document_free(d);
        ruin_document_free(next);
    }
}

#[test]
fn a_page_follows_the_users_settings_and_what_the_game_sets_stays() {
    // SAFETY: the document is live until it's freed, and the markup is as long as it says.
    unsafe {
        let d = ruin_document_from_html(RuinStr::of("<p>Hi</p>"));
        // A game's own switch, whatever the system of who runs this says.
        for reduced_motion in [true, false] {
            let own = RuinMediaPreferences {
                reduced_motion,
                contrast: RUIN_CONTRAST_CUSTOM,
                ..ruin_document_media_preferences(d)
            };
            assert_ne!(ruin_document_set_media_preferences(d, own), RUIN_CHANGE_FAILED);
            for _ in 0..3 {
                assert_ne!(ruin_document_follow_user_settings(d), RUIN_CHANGE_FAILED);
            }
            let now = ruin_document_media_preferences(d);
            assert_eq!(now.contrast, RUIN_CONTRAST_CUSTOM);
            assert!(now.reduced_motion || !reduced_motion);
        }
        assert_eq!(
            ruin_document_follow_user_settings(std::ptr::null_mut()),
            RUIN_CHANGE_FAILED
        );
        assert_eq!(ruin_last_status(), RUIN_ERROR_NULL);
        ruin_document_free(d);
    }
}

#[test]
fn a_contrast_themes_colors_are_forced_on_the_page_and_survive_reload() {
    // SAFETY: documents remain live until freed; all C literals are valid.
    unsafe {
        let html = "<style>main { height: 9px; background: #123 }</style><main></main>";
        let d = ruin_document_from_html(RuinStr::of(html));
        let next = ruin_document_from_html(RuinStr::of(html));
        let corner = |d| {
            ruin_document_update(d, 2, 2, 1.0);
            let mut image = RuinImage {
                width: 0,
                height: 0,
                pixels: std::ptr::null_mut(),
                len: 0,
            };
            assert_eq!(ruin_document_render_cpu(d, &mut image), RUIN_OK);
            let pixel: [u8; 3] = std::array::from_fn(|i| *image.pixels.add(i));
            ruin_image_free(&mut image);
            pixel
        };
        let theme = RuinContrastTheme {
            canvas: 0x20_2020,
            canvas_text: 0xff_ffff,
            ..RuinContrastTheme::default()
        };
        assert_eq!(ruin_document_set_contrast_theme(d, &theme), RUIN_CHANGED);
        assert_eq!(ruin_document_set_contrast_theme(d, &theme), RUIN_UNCHANGED);
        assert_eq!(corner(d), [0x11, 0x22, 0x33], "nothing is forced yet");
        let forced = RuinMediaPreferences {
            forced_colors: true,
            ..RuinMediaPreferences::default()
        };
        assert_eq!(ruin_document_set_media_preferences(d, forced), RUIN_CHANGED);
        assert_eq!(corner(d), [0x20; 3]);
        assert_eq!(ruin_document_keep_state_from(next, d), RUIN_OK);
        assert_eq!(corner(next), [0x20; 3]);
        let wrong = RuinContrastTheme {
            highlight: 0x100_0000,
            ..theme
        };
        assert_eq!(ruin_document_set_contrast_theme(d, &wrong), RUIN_CHANGE_FAILED);
        assert_eq!(ruin_last_status(), RUIN_ERROR_RANGE);
        assert_eq!(ruin_document_set_contrast_theme(d, std::ptr::null()), RUIN_CHANGED);
        assert_eq!(corner(d), [0xff; 3]);
        ruin_document_free(d);
        ruin_document_free(next);
    }
}
