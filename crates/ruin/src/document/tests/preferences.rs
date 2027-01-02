use super::*;
use crate::style::transition::AnimatedValue;
use crate::style::values::{Color, ColorValue};

fn check(doc: &mut Document, expected: f32) {
    doc.update(viewport());
    let c = doc.element_by_id("c").unwrap();
    assert_eq!(doc.element_rect(c).unwrap().w, expected);
    let live = doc.current().unwrap().display_list.clone();
    let boxes: Vec<_> = doc
        .current()
        .unwrap()
        .layout
        .boxes
        .iter()
        .map(|b| (b.node, b.rect))
        .collect();
    let fresh = doc.frame(viewport());
    assert_eq!(live, fresh.display_list);
    assert_eq!(
        boxes,
        fresh.layout.boxes.iter().map(|b| (b.node, b.rect)).collect::<Vec<_>>()
    );
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}

#[test]
fn preferences_restyle_attributes_layers_generated_content_and_animations() {
    let mut d = Document::from_html(
        "preferences.html",
        r"
        <style media='(prefers-color-scheme:dark)'>@layer base, theme;</style>
        <style>@layer theme, base;
            @layer base {#c {width:20px;height:10px;animation:fade 2s infinite}}
            @layer theme {#c {width:40px}}
            @media (prefers-color-scheme:dark) {
                #c::before {content:'Dark';color:white}
                @media (prefers-reduced-motion:no-preference) {@keyframes fade {from {opacity:.2} to {opacity:1}}}
            }
        </style><div id='c'></div>",
    );
    check(&mut d, 20.0);
    assert!(d.transitions().is_empty());
    d.set_media_preferences(MediaPreferences {
        color_scheme: ColorScheme::Dark,
        reduced_motion: false,
        ..MediaPreferences::default()
    });
    // An aside frame uses the new environment without poisoning the retained index.
    let c = d.element_by_id("c").unwrap();
    let aside = d.frame(viewport());
    assert_eq!(aside.layout.box_of(c).unwrap().rect.w, 40.0);
    assert!(
        d.transitions().is_empty(),
        "aside frames do not start the animation lifecycle"
    );
    check(&mut d, 40.0);
    assert_eq!(d.transitions()[0].at(0.0), AnimatedValue::Opacity(0.2));
    d.set_media_preferences(MediaPreferences {
        reduced_motion: true,
        ..d.media_preferences()
    });
    check(&mut d, 40.0);
    assert!(d.transitions().is_empty());
    d.set_media_preferences(MediaPreferences::default());
    check(&mut d, 20.0);
}

#[test]
fn preference_changes_start_css_transitions_and_survive_reload() {
    const HTML: &str = "<style>#c {width:20px;height:20px;opacity:.2;transition:opacity 2s linear} @media (prefers-color-scheme:dark) {#c {opacity:1}}</style><div id='c'></div>";
    let mut d = Document::from_html("transition.html", HTML);
    check(&mut d, 20.0);
    let preferences = MediaPreferences {
        color_scheme: ColorScheme::Dark,
        reduced_motion: true,
        ..MediaPreferences::default()
    };
    d.set_media_preferences(preferences);
    check(&mut d, 20.0);
    assert_eq!(
        d.transitions().len(),
        1,
        "reduced motion does not suppress an author's unconditioned transition"
    );
    assert_eq!(d.transitions()[0].at(0.0), AnimatedValue::Opacity(0.2));
    d.set_time(1.0);
    check(&mut d, 20.0);
    assert_eq!(d.transitions()[0].at(1.0), AnimatedValue::Opacity(0.6));
    let mut reload = Document::from_html("transition.html", HTML);
    reload.keep_state_from(&d);
    assert_eq!(reload.media_preferences(), preferences);
    check(&mut reload, 20.0);
    assert_eq!(
        reload
            .current()
            .unwrap()
            .styles
            .get(reload.element_by_id("c").unwrap())
            .unwrap()
            .opacity,
        1.0
    );
}

#[test]
fn unused_preferences_do_not_damage_a_page_and_links_share_the_environment() {
    let mut d = Document::from_html(
        "links.html",
        "<style>#c {width:20px;height:10px}</style><link rel='stylesheet' href='dark.css' media='(prefers-color-scheme:dark)'><div id='c'></div>",
    );
    d.load_links_with(|name| Ok((name.into(), "#c {width:50px}".into())));
    check(&mut d, 20.0);
    d.set_media_preferences(MediaPreferences {
        reduced_motion: true,
        ..MediaPreferences::default()
    });
    assert_eq!(d.update(viewport()), Damage::None);
    d.set_media_preferences(MediaPreferences {
        color_scheme: ColorScheme::Dark,
        ..d.media_preferences()
    });
    check(&mut d, 50.0);
    d.set_media_preferences(d.media_preferences());
    assert_eq!(d.update(viewport()), Damage::None);
}

#[test]
fn preference_changes_match_serial_and_worker_layout() {
    let html = format!(
        "<style>.row {{width:50px}} @media (prefers-color-scheme:dark) {{.row {{width:80px;color:white}} .row::before {{content:'Dark'}}}}</style>{}",
        "<div class='row'>Preferences</div>".repeat(800)
    );
    let mut serial = Document::from_html("workers.html", &html);
    serial.set_jobs(Pool::serial());
    let mut parallel = Document::from_html("workers.html", &html);
    parallel.set_jobs(Pool::new(crate::jobs::Scoped(4)));
    for color_scheme in [ColorScheme::Light, ColorScheme::Dark, ColorScheme::Light] {
        let preferences = MediaPreferences {
            color_scheme,
            reduced_motion: true,
            ..MediaPreferences::default()
        };
        serial.set_media_preferences(preferences);
        parallel.set_media_preferences(preferences);
        serial.update(viewport());
        parallel.update(viewport());
        let live = parallel.current().unwrap().display_list.clone();
        assert_eq!(live, serial.current().unwrap().display_list);
        assert_eq!(live, parallel.frame(viewport()).display_list);
    }
}

#[test]
fn color_scheme_and_env_changes_restyle_to_match_a_fresh_frame() {
    let mut d = Document::from_html(
        "environment.html",
        r"<style>
            :root {color-scheme: light dark}
            #c {width:env(safe-area-inset-left, 20px);height:10px;background:light-dark(#fff, #000)}
            #k {height:env(keyboard-inset-height);width:env(titlebar-area-width, 5px);color:light-dark(red, blue)}
            #o {color-scheme: only light; background:light-dark(#0f0, #f00);width:10px;height:10px}
            input {accent-color: light-dark(#0a0, #ff0)}
        </style><div id='c'></div><div id='k'>text</div><div id='o'></div>
        <input type='checkbox' checked><input type='range'>",
    );
    check(&mut d, 0.0);
    let background = |d: &Document, id: &str| {
        let node = d.element_by_id(id).unwrap();
        d.current().unwrap().styles.get(node).unwrap().background_color
    };
    assert_eq!(background(&d, "c"), ColorValue::Color(Color::WHITE));
    d.set_media_preferences(MediaPreferences {
        color_scheme: ColorScheme::Dark,
        ..MediaPreferences::default()
    });
    check(&mut d, 0.0);
    assert_eq!(background(&d, "c"), ColorValue::Color(Color::BLACK));
    assert_eq!(background(&d, "o"), ColorValue::Color(Color::rgba(0.0, 1.0, 0.0, 1.0)));
    let mut variables = EnvVariables::default();
    variables.safe_area_inset.left = 33.0;
    variables.keyboard.height = 120.0;
    variables.titlebar_area = Some(EnvRect {
        x: 0.0,
        y: 0.0,
        width: 640.0,
        height: 28.0,
    });
    d.set_env_variables(variables);
    check(&mut d, 33.0);
    let k = d.element_by_id("k").unwrap();
    assert_eq!(d.element_rect(k).unwrap().h, 120.0);
    assert_eq!(d.element_rect(k).unwrap().w, 640.0);
    d.set_media_preferences(MediaPreferences::default());
    variables.titlebar_area = None;
    d.set_env_variables(variables);
    check(&mut d, 33.0);
    assert_eq!(d.element_rect(k).unwrap().w, 5.0);
    let mut next = Document::from_html(
        "environment.html",
        "<div id='c' style='width:env(safe-area-inset-left)'></div>",
    );
    next.keep_state_from(&d);
    assert_eq!(next.env_variables(), variables);
    check(&mut next, 33.0);
    d.set_env_variables(EnvVariables::default());
    check(&mut d, 0.0);
}

#[test]
fn screen_and_contrast_preferences_answer_media_queries() {
    let mut d = Document::from_html(
        "screen.html",
        r"<style>
            #c {width:10px;height:10px}
            @media (display-mode: fullscreen) {#c {width:20px}}
            @media (min-device-width: 1500px) and (prefers-contrast: more) {#c {width:30px}}
            @media (forced-colors: active) {#c {width:40px}}
            @media (color-gamut: srgb) and (dynamic-range: standard) and (color: 8) and (update: fast) {#c {height:12px}}
        </style><div id='c'></div>",
    );
    check(&mut d, 10.0);
    d.set_media_screen(MediaScreen {
        display_mode: DisplayMode::Fullscreen,
        ..MediaScreen::default()
    });
    check(&mut d, 20.0);
    d.set_media_screen(MediaScreen {
        size: Some((1920.0, 1080.0)),
        ..d.media_screen()
    });
    d.set_media_preferences(MediaPreferences {
        contrast: Contrast::More,
        ..MediaPreferences::default()
    });
    check(&mut d, 30.0);
    d.set_media_preferences(MediaPreferences {
        forced_colors: true,
        ..d.media_preferences()
    });
    check(&mut d, 40.0);
    let c = d.element_by_id("c").unwrap();
    assert_eq!(d.element_rect(c).unwrap().h, 12.0);
}

/// Only a page on a character grid has the styles for one, and it can come and go.
#[test]
fn a_grids_own_styles_come_with_the_grid() {
    let html = "<body><div id='c'>text</div></body>";
    let left = |d: &mut Document| {
        d.update(viewport());
        let c = d.element_by_id("c").unwrap();
        let live = d.element_rect(c).unwrap();
        assert_eq!(d.frame(viewport()).layout.box_of(c).unwrap().rect.x, live.x);
        live.x
    };
    let mut d = Document::from_html("grid.html", html);
    let sheets = d.sheets.len();
    assert_eq!(left(&mut d), 8.0);
    for _ in 0..2 {
        d.set_media_screen(MediaScreen {
            grid: true,
            ..MediaScreen::default()
        });
        assert_eq!((left(&mut d), d.sheets.len()), (0.0, sheets + 1));
        d.set_media_screen(MediaScreen::default());
        assert_eq!(left(&mut d), 8.0);
    }
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
}

#[test]
fn accent_color_tints_controls_and_their_marks_stand_out() {
    let mut d = Document::from_html(
        "accent.html",
        r"<style>#y {accent-color: #ff0} #b {accent-color: #003}</style>
        <input type='checkbox' id='y' checked><input type='checkbox' id='b' checked>
        <input type='radio' id='plain' checked><input type='range' id='c' style='accent-color: #0a0'>",
    );
    d.update(viewport());
    assert!(d.diagnostics().is_empty(), "{:?}", d.diagnostics());
    let live = d.current().unwrap().display_list.clone();
    assert_eq!(live, d.frame(viewport()).display_list);
    let styles = &d.current().unwrap().styles;
    let own = |id: &str| styles.get(d.element_by_id(id).unwrap()).unwrap();
    // A control's parts: its check mark, or a range's track, fill and thumb, all through the tree.
    let parts = |id: &str| {
        let node = d.element_by_id(id).unwrap();
        d.tree()
            .descendants(node)
            .skip(1)
            .filter_map(|n| styles.get(n))
            .collect::<Vec<_>>()
    };
    let yellow = ColorValue::Color(Color::from_hex(0xffff00));
    assert_eq!(own("y").background_color, yellow);
    assert_eq!(parts("y")[0].border_color[2], ColorValue::Color(Color::BLACK));
    assert_eq!(parts("b")[0].border_color[2], ColorValue::Color(Color::WHITE));
    let accent = ColorValue::Color(crate::style::computed::DEFAULT_ACCENT);
    assert_eq!(own("plain").background_color, accent);
    assert_eq!(parts("plain")[0].background_color, ColorValue::Color(Color::WHITE));
    let green = ColorValue::Color(Color::from_hex(0x00aa00));
    assert!(parts("c").iter().any(|s| s.background_color == green));
}
